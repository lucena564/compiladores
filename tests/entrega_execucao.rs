use std::collections::HashMap;

use contrato_simples::{
    ast::{Comparator, Type, Value},
    middle::{
        analyze,
        ir::{CondicaoIR, ContratoIR, Instrucao, Operacao, Operando, TipoErro},
    },
    parse,
};

const CONTRATO: &str = include_str!("../examples/entrega_parcial.contrato");
const TRANSPORTADORA: &str = "0x1111111111111111111111111111111111111111";
const CLIENTE: &str = "0x2222222222222222222222222222222222222222";

#[derive(Debug, PartialEq, Eq)]
enum Rejeicao {
    Chamador,
    Verificacao(TipoErro),
}

#[derive(Clone)]
struct Registro<'a> {
    estado: &'a str,
    numeros: HashMap<&'a str, u64>,
}

// Executa somente o subconjunto da IR usado no exemplo de entrega.
struct Execucao<'a> {
    ir: &'a ContratoIR,
    registro: Registro<'a>,
}

impl<'a> Execucao<'a> {
    fn nova(ir: &'a ContratoIR) -> Self {
        let numeros = ir
            .variaveis
            .iter()
            .filter(|v| v.tipo == Type::Numero)
            .map(|v| {
                let Value::Numero(valor) = &v.inicial.valor else {
                    panic!("esperada inicialização numérica literal em {}", v.nome);
                };
                (v.nome.as_str(), valor.parse().unwrap())
            })
            .collect();
        Self {
            ir,
            registro: Registro {
                estado: &ir.estados[0].nome,
                numeros,
            },
        }
    }

    fn chamar(&mut self, nome: &str, chamador: &str, argumentos: &[u64]) -> Result<(), Rejeicao> {
        let funcao = self.ir.funcoes.iter().find(|f| f.nome == nome).unwrap();
        if let Some(nome) = &funcao.somente {
            let endereco = self.ir.variavel(nome).unwrap();
            assert_eq!(endereco.tipo, Type::Endereco);
            let Value::Texto(autorizado) = &endereco.inicial.valor else {
                panic!("esperado endereço literal em {nome}");
            };
            if chamador != autorizado {
                return Err(Rejeicao::Chamador);
            }
        }

        assert_eq!(funcao.parametros.len(), argumentos.len());
        let parametros = funcao
            .parametros
            .iter()
            .zip(argumentos)
            .map(|(p, &valor)| {
                assert_eq!(p.tipo, Type::Numero);
                (p.nome.as_str(), valor)
            })
            .collect();

        let mut proximo = self.registro.clone();
        proximo.executar(&funcao.instrucoes, &parametros)?;
        self.registro = proximo;
        Ok(())
    }

    fn conferir(&self, estado: &str, pendentes: u64) {
        assert_eq!(self.registro.estado, estado);
        assert_eq!(self.registro.numeros["unidades_pendentes"], pendentes);
    }
}

impl<'a> Registro<'a> {
    fn executar(
        &mut self,
        passos: &'a [Instrucao],
        parametros: &HashMap<&str, u64>,
    ) -> Result<(), Rejeicao> {
        for passo in passos {
            let rejeitar = || Rejeicao::Verificacao(passo.erro.unwrap().tipo);
            match &passo.operacao {
                Operacao::ExigirEstado { estado } => {
                    if self.estado != estado {
                        return Err(rejeitar());
                    }
                }
                Operacao::Exigir { condicao } => {
                    if !self.comparar(condicao, parametros) {
                        return Err(rejeitar());
                    }
                }
                Operacao::Subtrair { destino, valor } => {
                    let valor = self.numero(valor, parametros);
                    let saldo = self.numeros.get_mut(destino.as_str()).unwrap();
                    *saldo = saldo.checked_sub(valor).expect("subtração sem saldo");
                }
                Operacao::Se {
                    condicao,
                    entao,
                    senao,
                } => {
                    let ramo = if self.comparar(condicao, parametros) {
                        entao
                    } else {
                        senao
                    };
                    self.executar(ramo, parametros)?;
                }
                Operacao::MudarEstado { estado } => self.estado = estado,
                operacao => panic!("operação fora do escopo do teste: {operacao:?}"),
            }
        }
        Ok(())
    }

    fn comparar(&self, condicao: &CondicaoIR, parametros: &HashMap<&str, u64>) -> bool {
        let CondicaoIR::Comparacao {
            esquerda,
            operador,
            direita,
        } = condicao
        else {
            panic!("esperada comparação numérica");
        };
        let a = self.numero(esquerda, parametros);
        let b = self.numero(direita, parametros);
        match operador {
            Comparator::Igual => a == b,
            Comparator::Diferente => a != b,
            Comparator::Maior => a > b,
            Comparator::Menor => a < b,
            Comparator::MaiorOuIgual => a >= b,
            Comparator::MenorOuIgual => a <= b,
        }
    }

    fn numero(&self, operando: &Operando, parametros: &HashMap<&str, u64>) -> u64 {
        assert_eq!(operando.tipo, Type::Numero);
        match &operando.valor {
            Value::Numero(valor) => valor.parse().unwrap(),
            Value::Referencia(nome) => *parametros
                .get(nome.as_str())
                .or_else(|| self.numeros.get(nome.as_str()))
                .unwrap(),
            outro => panic!("esperado operando numérico: {outro:?}"),
        }
    }
}

#[test]
fn entrega_80_rejeita_25_e_conclui_com_as_20_restantes() {
    let ir = analyze(&parse(CONTRATO).unwrap()).unwrap().ir;
    let mut execucao = Execucao::nova(&ir);
    execucao.conferir("AguardandoEnvio", 100);

    assert_eq!(
        execucao.chamar("registrar_entrega", TRANSPORTADORA, &[80]),
        Err(Rejeicao::Verificacao(TipoErro::EstadoInvalido))
    );
    execucao.conferir("AguardandoEnvio", 100);

    execucao
        .chamar("registrar_envio", TRANSPORTADORA, &[])
        .unwrap();
    execucao.conferir("Enviado", 100);
    execucao
        .chamar("registrar_entrega", TRANSPORTADORA, &[80])
        .unwrap();
    execucao.conferir("Enviado", 20);

    for unidades in [25, 0] {
        assert_eq!(
            execucao.chamar("registrar_entrega", TRANSPORTADORA, &[unidades]),
            Err(Rejeicao::Verificacao(TipoErro::CondicaoNaoAtendida))
        );
        execucao.conferir("Enviado", 20);
    }
    assert_eq!(
        execucao.chamar("aceitar_entrega", CLIENTE, &[]),
        Err(Rejeicao::Verificacao(TipoErro::EstadoInvalido))
    );
    execucao.conferir("Enviado", 20);

    execucao
        .chamar("registrar_entrega", TRANSPORTADORA, &[20])
        .unwrap();
    execucao.conferir("Entregue", 0);

    assert_eq!(
        execucao.chamar("aceitar_entrega", TRANSPORTADORA, &[]),
        Err(Rejeicao::Chamador)
    );
    execucao.conferir("Entregue", 0);
    execucao.chamar("aceitar_entrega", CLIENTE, &[]).unwrap();
    execucao.conferir("Aceito", 0);
    assert_eq!(
        execucao.chamar("aceitar_entrega", CLIENTE, &[]),
        Err(Rejeicao::Verificacao(TipoErro::EstadoInvalido))
    );
    execucao.conferir("Aceito", 0);
}

#[test]
fn somente_transportadora_registra_envio_e_entrega() {
    let ir = analyze(&parse(CONTRATO).unwrap()).unwrap().ir;
    let mut execucao = Execucao::nova(&ir);

    assert_eq!(
        execucao.chamar("registrar_envio", CLIENTE, &[]),
        Err(Rejeicao::Chamador)
    );
    execucao.conferir("AguardandoEnvio", 100);
    execucao
        .chamar("registrar_envio", TRANSPORTADORA, &[])
        .unwrap();

    assert_eq!(
        execucao.chamar("registrar_entrega", CLIENTE, &[100]),
        Err(Rejeicao::Chamador)
    );
    execucao.conferir("Enviado", 100);
    execucao
        .chamar("registrar_entrega", TRANSPORTADORA, &[100])
        .unwrap();
    execucao.conferir("Entregue", 0);
}
