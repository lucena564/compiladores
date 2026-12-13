pub mod ast;
pub mod backend;
pub mod middle;
pub mod symbol_table;
pub mod verify;

use crate::ast::{
    BinaryOp, Contract, Expr, ExprKind, Function, Library, Param, Program, RegraDeTransicao, Span,
    State, Stmt, StmtKind, Type, UnaryOp, Variable, VERSAO_AST,
};
use pest::{iterators::Pair, Parser};
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"]
struct LanguageParser;

fn is_keyword(rule: Rule) -> bool {
    matches!(
        rule,
        Rule::kw_biblioteca
            | Rule::kw_importar
            | Rule::kw_contrato
            | Rule::kw_variavel
            | Rule::kw_funcao
            | Rule::kw_se
            | Rule::kw_senao
            | Rule::kw_enquanto
            | Rule::kw_exigir
            | Rule::kw_transferir
            | Rule::kw_para
            | Rule::kw_retornar
            | Rule::kw_estados
            | Rule::kw_regra
            | Rule::kw_de
            | Rule::kw_por
            | Rule::kw_quando
            | Rule::kw_somente
            | Rule::kw_mudar
    )
}

fn span(pair: &Pair<'_, Rule>, original_len: usize) -> Span {
    let source_span = pair.as_span();
    let (linha, coluna) = source_span.start_pos().line_col();
    Span {
        inicio: source_span.start().min(original_len),
        fim: source_span.end().min(original_len),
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

fn binary_op(pair: Pair<'_, Rule>) -> BinaryOp {
    match pair.as_str() {
        "+" => BinaryOp::Soma,
        "-" => BinaryOp::Sub,
        "*" => BinaryOp::Mul,
        "/" => BinaryOp::Div,
        "==" => BinaryOp::Igual,
        "!=" => BinaryOp::Diferente,
        "<" => BinaryOp::Menor,
        "<=" => BinaryOp::MenorIgual,
        ">" => BinaryOp::Maior,
        ">=" => BinaryOp::MaiorIgual,
        "e" => BinaryOp::E,
        "ou" => BinaryOp::Ou,
        _ => unreachable!("operador garantido pela gramática"),
    }
}

fn expression(pair: Pair<'_, Rule>, original_len: usize) -> Expr {
    let origem = span(&pair, original_len);
    match pair.as_rule() {
        Rule::expr
        | Rule::logic_or
        | Rule::logic_and
        | Rule::equality
        | Rule::comparison
        | Rule::term
        | Rule::factor => {
            let mut parts = pair.into_inner();
            let mut left = expression(parts.next().expect("expressão com operando"), original_len);
            while let Some(operator) = parts.next() {
                let right = expression(parts.next().expect("operando após operador"), original_len);
                let node_origin = Span {
                    inicio: left.origem.inicio,
                    fim: right.origem.fim,
                    linha: left.origem.linha,
                    coluna: left.origem.coluna,
                };
                left = Expr {
                    kind: ExprKind::Binaria {
                        esquerda: Box::new(left),
                        op: binary_op(operator),
                        direita: Box::new(right),
                    },
                    origem: node_origin,
                };
            }
            left.origem = origem;
            left
        }
        Rule::unary => {
            let mut parts = pair.into_inner();
            let first = parts.next().expect("expressão unária com operando");
            if first.as_rule() == Rule::op_unary {
                let operator = match first.as_str() {
                    "-" => UnaryOp::Neg,
                    "nao" => UnaryOp::Nao,
                    _ => unreachable!("operador unário garantido pela gramática"),
                };
                let operand = expression(parts.next().expect("operando unário"), original_len);
                Expr {
                    kind: ExprKind::Unaria {
                        op: operator,
                        expr: Box::new(operand),
                    },
                    origem,
                }
            } else {
                let mut expression = expression(first, original_len);
                expression.origem = origem;
                expression
            }
        }
        Rule::call => {
            let mut identifiers = Vec::new();
            let mut args = Vec::new();
            for part in pair.into_inner() {
                match part.as_rule() {
                    Rule::identifier => identifiers.push(part.as_str().to_owned()),
                    Rule::arg_list => {
                        args = part
                            .into_inner()
                            .map(|arg| expression(arg, original_len))
                            .collect();
                    }
                    _ => unreachable!("parte de chamada garantida pela gramática"),
                }
            }
            let (modulo, funcao) = match identifiers.as_slice() {
                [funcao] => (None, funcao.clone()),
                [modulo, funcao] => (Some(modulo.clone()), funcao.clone()),
                _ => unreachable!("chamada contém nome de função"),
            };
            Expr {
                kind: ExprKind::Chamada {
                    modulo,
                    funcao,
                    args,
                },
                origem,
            }
        }
        Rule::number => Expr {
            kind: ExprKind::Numero(pair.as_str().to_owned()),
            origem,
        },
        Rule::boolean => Expr {
            kind: ExprKind::Logico(pair.as_str() == "verdadeiro"),
            origem,
        },
        Rule::identifier => Expr {
            kind: ExprKind::Identificador(pair.as_str().to_owned()),
            origem,
        },
        Rule::string => Expr {
            kind: ExprKind::Texto(
                serde_json::from_str(pair.as_str())
                    .expect("escapes de texto garantidos pela gramática"),
            ),
            origem,
        },
        _ => unreachable!("expressão garantida pela gramática"),
    }
}

fn parse_param(pair: Pair<'_, Rule>, original_len: usize) -> Param {
    let origem = span(&pair, original_len);
    let mut parts = pair.into_inner();
    Param {
        nome: parts
            .next()
            .expect("parâmetro com nome")
            .as_str()
            .to_owned(),
        tipo: kind(parts.next().expect("parâmetro com tipo")),
        origem,
    }
}

fn parse_block(pair: Pair<'_, Rule>, original_len: usize) -> Vec<Stmt> {
    pair.into_inner()
        .map(|stmt| parse_stmt(stmt, original_len))
        .collect()
}

fn parse_stmt(pair: Pair<'_, Rule>, original_len: usize) -> Stmt {
    let origem = span(&pair, original_len);
    let kind = match pair.as_rule() {
        Rule::var_local => {
            let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
            StmtKind::VarLocal {
                nome: parts
                    .next()
                    .expect("variável local com nome")
                    .as_str()
                    .to_owned(),
                tipo: kind(parts.next().expect("variável local com tipo")),
                inicial: expression(
                    parts.next().expect("variável local inicializada"),
                    original_len,
                ),
            }
        }
        Rule::assign_stmt => {
            let mut parts = pair.into_inner();
            StmtKind::Atribuir {
                destino: parts
                    .next()
                    .expect("atribuição com destino")
                    .as_str()
                    .to_owned(),
                valor: expression(parts.next().expect("atribuição com valor"), original_len),
            }
        }
        Rule::if_stmt => {
            let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
            let condicao = expression(
                parts.next().expect("condicional com condição"),
                original_len,
            );
            let entao = parse_block(parts.next().expect("condicional com bloco"), original_len);
            let senao = parts.next().map(|block| parse_block(block, original_len));
            StmtKind::Se {
                condicao,
                entao,
                senao,
            }
        }
        Rule::while_stmt => {
            let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
            StmtKind::Enquanto {
                condicao: expression(parts.next().expect("laço com condição"), original_len),
                corpo: parse_block(parts.next().expect("laço com bloco"), original_len),
            }
        }
        Rule::require_stmt => StmtKind::Exigir {
            condicao: expression(
                pair.into_inner()
                    .find(|part| !is_keyword(part.as_rule()))
                    .expect("exigir com expressão"),
                original_len,
            ),
        },
        Rule::transfer_stmt => {
            let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
            StmtKind::Transferir {
                valor: expression(parts.next().expect("transferência com valor"), original_len),
                destino: expression(
                    parts.next().expect("transferência com destino"),
                    original_len,
                ),
            }
        }
        Rule::return_stmt => StmtKind::Retornar {
            valor: pair
                .into_inner()
                .find(|part| !is_keyword(part.as_rule()))
                .map(|value| expression(value, original_len)),
        },
        Rule::transition_stmt => StmtKind::MudarEstado {
            estado: pair
                .into_inner()
                .find(|part| part.as_rule() == Rule::identifier)
                .expect("transição com estado")
                .as_str()
                .to_owned(),
        },
        Rule::expr_stmt => StmtKind::ExprStmt {
            expr: expression(
                pair.into_inner().next().expect("expressão como comando"),
                original_len,
            ),
        },
        _ => unreachable!("comando garantido pela gramática"),
    };
    Stmt { kind, origem }
}

fn parse_function(pair: Pair<'_, Rule>, original_len: usize) -> Function {
    let origem = span(&pair, original_len);
    let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
    let nome = parts.next().expect("função com nome").as_str().to_owned();
    let mut parametros = Vec::new();
    let mut retorna = None;
    let mut quando = None;
    let mut somente = None;
    let mut corpo = Vec::new();

    for part in parts {
        match part.as_rule() {
            Rule::param_list => {
                parametros = part
                    .into_inner()
                    .map(|param| parse_param(param, original_len))
                    .collect();
            }
            Rule::kind => retorna = Some(kind(part)),
            Rule::guard => {
                quando = part
                    .into_inner()
                    .find(|p| p.as_rule() == Rule::identifier)
                    .map(|p| p.as_str().to_owned())
            }
            Rule::authorization => {
                somente = part
                    .into_inner()
                    .find(|p| p.as_rule() == Rule::identifier)
                    .map(|p| p.as_str().to_owned())
            }
            Rule::block => corpo = parse_block(part, original_len),
            _ => unreachable!("parte de função garantida pela gramática"),
        }
    }

    Function {
        nome,
        quando,
        somente,
        parametros,
        retorna,
        corpo,
        origem,
    }
}

fn parse_library(pair: Pair<'_, Rule>, original_len: usize) -> Library {
    let origem = span(&pair, original_len);
    let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
    let nome = parts
        .next()
        .expect("biblioteca com nome")
        .as_str()
        .to_owned();
    let funcoes = parts
        .map(|function| parse_function(function, original_len))
        .collect();
    Library {
        nome,
        funcoes,
        origem,
    }
}

fn parse_contract(pair: Pair<'_, Rule>, original_len: usize) -> Contract {
    let origem = span(&pair, original_len);
    let mut parts = pair.into_inner().filter(|part| !is_keyword(part.as_rule()));
    let nome = parts.next().expect("contrato com nome").as_str().to_owned();
    let mut imports = Vec::new();
    let mut estados = Vec::new();
    let mut regras_de_transicao = Vec::new();
    let mut variaveis = Vec::new();
    let mut funcoes = Vec::new();

    for part in parts {
        match part.as_rule() {
            Rule::states => {
                for state in part.into_inner().filter(|p| p.as_rule() == Rule::state) {
                    let origem = span(&state, original_len);
                    estados.push(State {
                        nome: state
                            .into_inner()
                            .next()
                            .expect("estado com nome")
                            .as_str()
                            .to_owned(),
                        origem,
                    });
                }
            }
            Rule::transition_rule => {
                let origem = span(&part, original_len);
                let mut names = part
                    .into_inner()
                    .filter(|p| p.as_rule() == Rule::identifier);
                regras_de_transicao.push(RegraDeTransicao {
                    destino: names.next().expect("regra com destino").as_str().to_owned(),
                    estado_origem: names.next().expect("regra com origem").as_str().to_owned(),
                    chamador: names
                        .next()
                        .expect("regra com chamador")
                        .as_str()
                        .to_owned(),
                    origem,
                });
            }
            Rule::import_stmt => {
                imports.push(
                    part.into_inner()
                        .find(|child| !is_keyword(child.as_rule()))
                        .expect("import com nome")
                        .as_str()
                        .to_owned(),
                );
            }
            Rule::var_decl => {
                let origem = span(&part, original_len);
                let mut declaration = part
                    .into_inner()
                    .filter(|child| !is_keyword(child.as_rule()));
                variaveis.push(Variable {
                    nome: declaration
                        .next()
                        .expect("variável com nome")
                        .as_str()
                        .to_owned(),
                    tipo: kind(declaration.next().expect("variável com tipo")),
                    inicial: expression(
                        declaration.next().expect("variável com inicializador"),
                        original_len,
                    ),
                    origem,
                });
            }
            Rule::function => funcoes.push(parse_function(part, original_len)),
            _ => unreachable!("membro de contrato garantido pela gramática"),
        }
    }

    Contract {
        nome,
        imports,
        estados,
        regras_de_transicao,
        variaveis,
        funcoes,
        origem,
    }
}

/// Reconhece sintaxe e constrói a AST de um programa.
pub fn parse(source: &str) -> Result<Program, String> {
    let mut parsed = LanguageParser::parse(Rule::program, source)
        .map_err(|error| format!("Erro de sintaxe:\n{error}"))?;
    let document = parsed.next().expect("programa reconhecido");
    let origem = span(&document, source.len());
    let mut bibliotecas = Vec::new();
    let mut contratos = Vec::new();

    for item in document.into_inner() {
        match item.as_rule() {
            Rule::library => bibliotecas.push(parse_library(item, source.len())),
            Rule::contract => contratos.push(parse_contract(item, source.len())),
            Rule::EOI => {}
            _ => unreachable!("módulo garantido pela gramática"),
        }
    }

    Ok(Program {
        versao_ast: VERSAO_AST,
        bibliotecas,
        contratos,
        origem,
    })
}
