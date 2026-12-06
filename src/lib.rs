pub mod ast;
pub mod middle;
pub mod symbol_table;
pub mod verify;

use ast::*;
use pest::{iterators::Pair, Parser};
use pest_derive::Parser;

// pest_derive gera o parser e o enum Rule a partir de grammar.pest.
#[derive(Parser)]
#[grammar = "grammar.pest"]
struct LanguageParser;

/// Converte a posição do Pest em um intervalo de bytes relativo à entrada original.
fn span(pair: &Pair<'_, Rule>, original_len: usize) -> Span {
    let s = pair.as_span();
    let (linha, coluna) = s.start_pos().line_col();
    Span {
        inicio: s.start().min(original_len),
        fim: s.end().min(original_len),
        linha,
        coluna,
    }
}

fn kind(pair: Pair<'_, Rule>) -> Type {
    match pair.as_str() {
        "numero" => Type::Numero,
        "texto" => Type::Texto,
        "logico" => Type::Logico,
        "endereco" => Type::Endereco,
        _ => unreachable!("tipo garantido pela gramática"),
    }
}

// O tipo do par preserva a distinção sintática entre literal e referência.
fn value(pair: Pair<'_, Rule>) -> Value {
    match pair.as_rule() {
        Rule::number => Value::Numero(pair.as_str().to_owned()),
        Rule::boolean => Value::Logico(pair.as_str() == "verdadeiro"),
        Rule::identifier => Value::Referencia(pair.as_str().to_owned()),
        Rule::string => Value::Texto(
            serde_json::from_str(pair.as_str()).expect("escapes garantidos pela gramática"),
        ),
        _ => unreachable!("valor garantido pela gramática"),
    }
}

fn comparator(pair: Pair<'_, Rule>) -> Comparator {
    match pair.as_str() {
        "igual a" => Comparator::Igual,
        "diferente de" => Comparator::Diferente,
        "maior que" => Comparator::Maior,
        "menor que" => Comparator::Menor,
        "maior ou igual a" => Comparator::MaiorOuIgual,
        "menor ou igual a" => Comparator::MenorOuIgual,
        _ => unreachable!("comparador garantido pela gramática"),
    }
}

fn operands_name(operands: &mut pest::iterators::Pairs<'_, Rule>) -> String {
    operands.next().unwrap().as_str().to_owned()
}

/// Constrói o comando da AST a partir da regra reconhecida e de seus pares filhos.
fn condition(pair: Pair<'_, Rule>) -> Condition {
    let mut parts = pair.into_inner();
    let esquerda = value(parts.next().unwrap());
    match parts.next() {
        Some(operador) => Condition::Comparacao {
            esquerda,
            operador: comparator(operador),
            direita: value(parts.next().unwrap()),
        },
        None => Condition::Valor { valor: esquerda },
    }
}

fn action(pair: Pair<'_, Rule>, len: usize) -> Result<Action, String> {
    let origem = span(&pair, len);
    let corpo = pair
        .into_inner()
        .next()
        .unwrap()
        .into_inner()
        .next()
        .unwrap();
    let comando = match corpo.as_rule() {
        Rule::if_block => {
            let mut partes = corpo.into_inner();
            let condicao = condition(partes.next().unwrap());
            let mut entao = Vec::new();
            let mut senao = Vec::new();
            for parte in partes {
                if parte.as_rule() == Rule::else_block {
                    senao = parte
                        .into_inner()
                        .map(|p| action(p, len))
                        .collect::<Result<_, _>>()?;
                } else {
                    entao.push(action(parte, len)?);
                }
            }
            Command::Se {
                condicao,
                entao,
                senao,
            }
        }
        Rule::while_block => {
            return Err(format!(
                "{}:{}: enquanto ainda não tem suporte na análise do contrato",
                origem.linha, origem.coluna
            ))
        }
        _ => command(corpo),
    };
    Ok(Action { comando, origem })
}

/// A ordem dos filhos é definida pela gramática de cada comando.
fn command(pair: Pair<'_, Rule>) -> Command {
    let rule = pair.as_rule();
    let mut operands = pair.into_inner();

    match rule {
        Rule::assign => {
            let destino = operands_name(&mut operands);
            Command::Definir {
                destino,
                valor: value(operands.next().unwrap()),
            }
        }

        Rule::add => {
            // A regra add apresenta o valor antes do identificador de destino.
            let valor = value(operands.next().unwrap());
            Command::Somar {
                destino: operands_name(&mut operands),
                valor,
            }
        }

        Rule::subtract => {
            let valor = value(operands.next().unwrap());
            Command::Subtrair {
                destino: operands_name(&mut operands),
                valor,
            }
        }

        Rule::require => Command::Exigir {
            condicao: condition(operands.next().unwrap()),
        },

        Rule::transfer => {
            let valor = value(operands.next().unwrap());
            Command::Transferir {
                valor,
                destino: value(operands.next().unwrap()),
            }
        }

        Rule::transition => Command::MudarEstado {
            estado: operands_name(&mut operands),
        },

        Rule::return_value => Command::Retornar {
            valor: value(operands.next().unwrap()),
        },

        _ => unreachable!("comando garantido pela gramática"),
    }
}

pub fn parse(source: &str) -> Result<Contract, String> {
    let normalized = if source.ends_with('\n') {
        source.to_owned()
    } else {
        format!("{source}\n")
    };

    // O reconhecimento integral do documento precede a construção da AST.
    let mut parsed = LanguageParser::parse(Rule::document, &normalized)
        .map_err(|e| format!("Erro de sintaxe:\n{e}"))?;
    let document = parsed.next().expect("documento reconhecido");

    let mut contract = Contract {
        versao_ast: 2,
        nome: String::new(),
        estados: Vec::new(),
        regras_de_transicao: Vec::new(),
        variaveis: Vec::new(),
        funcoes: Vec::new(),
        origem: span(&document, source.len()),
    };

    // O par raiz fornece as seções na ordem do código-fonte. Cada seção
    // preenche o campo correspondente de Contract.
    for section in document.into_inner() {
        match section.as_rule() {
            Rule::contract => {
                contract.nome = section.into_inner().next().unwrap().as_str().to_owned();
            }
            Rule::states => {
                for state in section.into_inner() {
                    let origem = span(&state, source.len());
                    contract.estados.push(State {
                        nome: state.into_inner().next().unwrap().as_str().to_owned(),
                        origem,
                    });
                }
            }
            Rule::transition_rules => {
                for regra in section.into_inner() {
                    let origem = span(&regra, source.len());
                    let mut partes = regra.into_inner();
                    contract.regras_de_transicao.push(RegraDeTransicao {
                        destino: operands_name(&mut partes),
                        estado_origem: operands_name(&mut partes),
                        chamador: operands_name(&mut partes),
                        origem,
                    });
                }
            }
            // A ordem dos filhos de variable define o preenchimento de Variable.
            Rule::variables => {
                for variable in section.into_inner() {
                    let origem = span(&variable, source.len());
                    let mut parts = variable.into_inner();
                    contract.variaveis.push(Variable {
                        nome: parts.next().unwrap().as_str().to_owned(),
                        tipo: kind(parts.next().unwrap()),
                        inicial: value(parts.next().unwrap()),
                        origem,
                    });
                }
            }
            Rule::functions => {
                for function in section.into_inner() {
                    let origem = span(&function, source.len());
                    let mut parts = function.into_inner();
                    let mut function = Function {
                        nome: parts.next().unwrap().as_str().to_owned(),
                        quando: None,
                        somente: None,
                        parametros: Vec::new(),
                        retorna: None,
                        passos: Vec::new(),
                        origem,
                    };
                    for part in parts {
                        match part.as_rule() {
                            Rule::guard => {
                                function.quando =
                                    Some(part.into_inner().next().unwrap().as_str().to_owned());
                            }
                            Rule::authorization => {
                                function.somente = Some(operands_name(&mut part.into_inner()));
                            }
                            Rule::parameters => {
                                for parametro in part.into_inner() {
                                    let origem = span(&parametro, source.len());
                                    let mut partes = parametro.into_inner();
                                    function.parametros.push(Parametro {
                                        nome: operands_name(&mut partes),
                                        tipo: kind(partes.next().unwrap()),
                                        origem,
                                    });
                                }
                            }
                            Rule::return_type => {
                                function.retorna = Some(kind(part.into_inner().next().unwrap()));
                            }
                            Rule::action => function.passos.push(action(part, source.len())?),
                            _ => unreachable!("campo de função garantido pela gramática"),
                        }
                    }
                    contract.funcoes.push(function);
                }
            }
            _ => {}
        }
    }
    Ok(contract)
}
