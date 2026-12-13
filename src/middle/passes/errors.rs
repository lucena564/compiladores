//! Atribui códigos determinísticos e catálogos somente aos erros utilizados.
use super::super::{ir::*, Diagnostico};
use std::collections::BTreeSet;
fn number(body: &mut [Instrucao], next: &mut u32, used: &mut BTreeSet<TipoErro>) {
    for i in body {
        let kind = match &i.operacao {
            Operacao::Exigir { .. } => Some(TipoErro::CondicaoNaoAtendida),
            Operacao::ExigirEstado { .. } => Some(TipoErro::EstadoInvalido),
            Operacao::ExigirChamador { .. } => Some(TipoErro::ChamadorNaoAutorizado),
            Operacao::Transferir { .. } => {
                used.insert(TipoErro::SaldoInsuficiente);
                Some(TipoErro::TransferenciaFalhou)
            }
            _ => None,
        };
        i.erro = kind.map(|tipo| {
            *next += 1;
            used.insert(tipo);
            ErroLocal {
                tipo,
                codigo: *next,
            }
        });
        match &mut i.operacao {
            Operacao::Se { entao, senao, .. } => {
                number(entao, next, used);
                number(senao, next, used);
            }
            Operacao::Enquanto { corpo, .. } => number(corpo, next, used),
            _ => (),
        }
    }
}
pub fn run(mut ir: ProgramIR, _diagnostics: &mut Vec<Diagnostico>) -> ProgramIR {
    let mut next = 0;
    for l in &mut ir.bibliotecas {
        let mut used = BTreeSet::new();
        for f in &mut l.funcoes {
            number(&mut f.instrucoes, &mut next, &mut used);
        }
    }
    for c in &mut ir.contratos {
        let mut used = BTreeSet::new();
        if c.trava_reentrancia {
            used.insert(TipoErro::ChamadaReentrante);
        }
        for f in &mut c.funcoes {
            number(&mut f.instrucoes, &mut next, &mut used);
        }
        c.erros = used.into_iter().collect();
    }
    ir
}
