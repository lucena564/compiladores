//! Uma trava por contrato cobre todas as entradas que alteram estado.
use super::{
    super::{ir::*, Diagnostico},
    cei, REENTRANCIA,
};

pub fn run(mut ir: ProgramIR, diagnostics: &mut Vec<Diagnostico>) -> ProgramIR {
    let summaries = cei::resumos(&ir);
    for c in &mut ir.contratos {
        c.trava_reentrancia = c.funcoes.iter().any(|f| {
            summaries
                .get(&(c.nome.clone(), f.nome.clone()))
                .is_some_and(|e| e.interage)
        });
        for f in &mut c.funcoes {
            f.protegida_contra_reentrancia =
                c.trava_reentrancia && f.mutabilidade == Mutabilidade::Escrita;
            visitar(&f.instrucoes, &mut |i| {
                if let Operacao::Transferir { valor, .. } = &i.operacao {
                    if matches!(&valor.kind,ExprKindIR::Numero(n) if n=="0") {
                        diagnostics.push(Diagnostico::aviso(
                            REENTRANCIA,
                            &i.origem,
                            "transferência de valor zero",
                        ));
                    }
                }
            });
        }
    }
    ir
}
