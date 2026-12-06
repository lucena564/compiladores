//! Passe Checks-Effects-Interactions: impõe a ordem verificações → efeitos →
//! interações, rejeita passos após `retornar` e calcula a mutabilidade.

use super::{super::ir::*, CHECKS_EFFECTS_INTERACTIONS};
use crate::middle::Diagnostico;

pub fn run(mut ir: ContratoIR, diagnosticos: &mut Vec<Diagnostico>) -> ContratoIR {
    for funcao in &mut ir.funcoes {
        verify_order(funcao, |origem, mensagem| {
            diagnosticos.push(Diagnostico::erro(
                CHECKS_EFFECTS_INTERACTIONS,
                origem,
                mensagem,
            ));
        });
        funcao.mutabilidade = mutabilidade(funcao);
    }
    ir
}

#[derive(Clone, Copy, Default)]
struct Fluxo<'a> {
    ultimo_efeito: Option<&'a Instrucao>,
    primeira_interacao: Option<&'a Instrucao>,
}

pub(in crate::middle) fn verify_order(
    funcao: &FuncaoIR,
    mut erro: impl FnMut(&crate::ast::Span, String),
) {
    percorre(&funcao.instrucoes, Fluxo::default(), &mut erro);
}

fn percorre<'a>(
    instrucoes: &'a [Instrucao],
    inicial: Fluxo<'a>,
    erro: &mut impl FnMut(&crate::ast::Span, String),
) -> Option<Fluxo<'a>> {
    let mut fluxo = Some(inicial);
    for instrucao in instrucoes {
        let Some(mut atual) = fluxo else {
            erro(
                &instrucao.origem,
                format!(
                    "passo '{}' é inalcançável: ocorre após 'retornar'",
                    instrucao.operacao.descricao()
                ),
            );
            continue;
        };
        if instrucao.injetada {
            continue;
        }
        if let Operacao::Se { entao, senao, .. } = &instrucao.operacao {
            let entao = percorre(entao, atual, erro);
            let senao = percorre(senao, atual, erro);
            fluxo = match (entao, senao) {
                (Some(a), Some(b)) => Some(Fluxo {
                    ultimo_efeito: a.ultimo_efeito.or(b.ultimo_efeito),
                    primeira_interacao: a.primeira_interacao.or(b.primeira_interacao),
                }),
                (a, b) => a.or(b),
            };
            continue;
        }
        match instrucao.categoria {
            Categoria::Verificacao => {
                if let Some(anterior) = atual.primeira_interacao.or(atual.ultimo_efeito) {
                    erro(&instrucao.origem, format!(
                        "violação de Checks-Effects-Interactions: a verificação deve vir antes de '{}' (linha {})",
                        anterior.operacao.descricao(), anterior.origem.linha
                    ));
                }
            }
            Categoria::Efeito => {
                if let Some(interacao) = atual.primeira_interacao {
                    erro(&instrucao.origem, format!(
                        "violação de Checks-Effects-Interactions: o efeito '{}' ocorre após a interação externa da linha {}",
                        instrucao.operacao.descricao(), interacao.origem.linha
                    ));
                }
                atual.ultimo_efeito = Some(instrucao);
            }
            Categoria::Interacao => {
                atual.primeira_interacao.get_or_insert(instrucao);
            }
            Categoria::Retorno => {
                fluxo = None;
                continue;
            }
            Categoria::Controle => unreachable!("bloco tratado acima"),
        }
        fluxo = Some(atual);
    }
    fluxo
}

pub fn mutabilidade(funcao: &FuncaoIR) -> Mutabilidade {
    let instrucoes = || funcao.instrucoes.iter().flat_map(Instrucao::em_ordem);
    if instrucoes().any(|i| matches!(i.categoria, Categoria::Efeito | Categoria::Interacao)) {
        Mutabilidade::Escrita
    } else if funcao.somente.is_some()
        || instrucoes().any(|i| {
            matches!(i.operacao, Operacao::ExigirEstado { .. })
                || i.operacao.operandos().iter().any(|operando| {
                    operando
                        .referencia()
                        .is_some_and(|nome| !funcao.parametros.iter().any(|p| p.nome == nome))
                })
        })
    {
        Mutabilidade::Leitura
    } else {
        Mutabilidade::Pura
    }
}
