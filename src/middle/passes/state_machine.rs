//! Política de transições e busca em largura a partir do primeiro estado.
use super::{
    super::{ir::*, Diagnostico},
    MAQUINA_DE_ESTADOS,
};
use crate::ast::Type;
use std::collections::{HashSet, VecDeque};

/// Valida também IR construída por clientes, sem confiar no front-end.
pub fn verificar(ir: &ProgramIR) -> Vec<Diagnostico> {
    let mut diagnostics = Vec::new();
    let transitions = transicoes(ir);
    for c in &ir.contratos {
        let mut error = |origin: &crate::ast::Span, msg: String| {
            diagnostics.push(Diagnostico::erro(MAQUINA_DE_ESTADOS, origin, msg))
        };
        let states = c
            .estados
            .iter()
            .map(|s| s.nome.as_str())
            .collect::<HashSet<_>>();
        let globals = c
            .variaveis
            .iter()
            .map(|v| (v.id, &v.tipo))
            .collect::<std::collections::HashMap<_, _>>();
        for rule in &c.regras_de_transicao {
            for state in [&rule.destino, &rule.estado_origem] {
                if !states.contains(state.as_str()) {
                    error(
                        &rule.origem,
                        format!("estado '{state}' da regra de transição não declarado"),
                    );
                }
            }
            if globals.get(&rule.chamador) != Some(&&Type::Endereco) {
                error(
                    &rule.origem,
                    "chamador da regra deve ser uma variável endereco".into(),
                );
            }
            if c.estados.first().is_some_and(|s| s.nome == rule.destino) {
                error(
                    &rule.origem,
                    format!(
                        "estado '{}' é protegido e não pode ser o estado inicial",
                        rule.destino
                    ),
                );
            }
        }
        let mut edges = Vec::new();
        for f in &c.funcoes {
            if let Some(state) = &f.quando {
                if !states.contains(state.as_str()) {
                    error(&f.origem, format!("estado '{state}' não foi declarado"));
                }
            }
            if let Some(id) = f.somente {
                if globals.get(&id) != Some(&&Type::Endereco) {
                    error(
                        &f.origem,
                        "'somente' exige uma variável do contrato do tipo endereco".into(),
                    );
                }
            }
            visitar(&f.instrucoes, &mut |i| match &i.operacao {
                Operacao::MudarEstado { estado } => {
                    if !states.contains(estado.as_str()) {
                        error(&i.origem, format!("estado '{estado}' não foi declarado"));
                    }
                    for rule in c
                        .regras_de_transicao
                        .iter()
                        .filter(|r| r.destino == *estado)
                    {
                        if f.quando.as_ref() != Some(&rule.estado_origem) {
                            error(
                                &i.origem,
                                format!(
                                    "transição para '{}' exige quando {}",
                                    estado, rule.estado_origem
                                ),
                            );
                        }
                        if f.somente != Some(rule.chamador) {
                            error(
                                &i.origem,
                                format!(
                                    "transição para '{}' exige somente o chamador da regra",
                                    estado
                                ),
                            );
                        }
                    }
                    if let Some(origin) = &f.quando {
                        edges.push((origin.clone(), estado.clone()));
                    } else {
                        for origin in &c.estados {
                            edges.push((origin.nome.clone(), estado.clone()));
                        }
                    }
                }
                Operacao::Atribuir { destino, .. } => {
                    if c.regras_de_transicao.iter().any(|r| r.chamador == *destino) {
                        error(
                            &i.origem,
                            "chamador da regra de transição não pode ser alterado".into(),
                        );
                    }
                }
                _ => (),
            });
            if transitions
                .get(&(c.nome.clone(), f.nome.clone()))
                .copied()
                .unwrap_or(0)
                > 1
            {
                error(&f.origem,"mais de uma transição de estado no mesmo caminho da função (incluindo chamadas e iterações)".into());
            }
            visitar(&f.instrucoes, &mut |i| {
                if let Operacao::Enquanto { corpo, condicao } = &i.operacao {
                    if count_block(corpo, &transitions) > 0
                        || count_expr(condicao, &transitions) > 0
                    {
                        error(&i.origem,"transição de estado dentro de laço, direta ou por chamada, pode se repetir".into());
                    }
                }
            });
        }
        if let Some(initial) = c.estados.first() {
            let mut reached = HashSet::from([initial.nome.clone()]);
            let mut queue = VecDeque::from([initial.nome.clone()]);
            while let Some(at) = queue.pop_front() {
                for (_, to) in edges.iter().filter(|(from, _)| *from == at) {
                    if reached.insert(to.clone()) {
                        queue.push_back(to.clone());
                    }
                }
            }
            for state in &c.estados {
                if !reached.contains(&state.nome) {
                    error(
                        &state.origem,
                        format!(
                            "estado '{}' é inalcançável a partir de '{}'",
                            state.nome, initial.nome
                        ),
                    );
                }
            }
        }
    }
    diagnostics
}
type Contagens = std::collections::HashMap<(String, String), u8>;
fn add(a: u8, b: u8) -> u8 {
    a.saturating_add(b).min(2)
}
fn count_expr(e: &ExprIR, summaries: &Contagens) -> u8 {
    match &e.kind {
        ExprKindIR::Chamada {
            modulo,
            funcao,
            args,
        } => args.iter().fold(
            summaries
                .get(&(modulo.clone(), funcao.clone()))
                .copied()
                .unwrap_or(0),
            |count, arg| add(count, count_expr(arg, summaries)),
        ),
        ExprKindIR::Unaria { expr, .. } => count_expr(expr, summaries),
        ExprKindIR::Binaria {
            esquerda, direita, ..
        } => add(
            count_expr(esquerda, summaries),
            count_expr(direita, summaries),
        ),
        _ => 0,
    }
}
fn count_paths(body: &[Instrucao], summaries: &Contagens, start: u8) -> (Option<u8>, Option<u8>) {
    let mut fall = Some(start);
    let mut exited: Option<u8> = None;
    for i in body {
        let Some(mut count) = fall else {
            break;
        };
        for e in i.operacao.expressoes() {
            count = add(count, count_expr(e, summaries));
        }
        match &i.operacao {
            Operacao::MudarEstado { .. } => fall = Some(add(count, 1)),
            Operacao::Retornar { .. } => {
                exited = Some(exited.unwrap_or(0).max(count));
                fall = None;
            }
            Operacao::Se { entao, senao, .. } => {
                let (af, ae) = count_paths(entao, summaries, count);
                let (bf, be) = count_paths(senao, summaries, count);
                fall = af.into_iter().chain(bf).max();
                exited = exited.into_iter().chain(ae).chain(be).max();
            }
            Operacao::Enquanto { corpo, .. } => {
                let iterations = count_block(corpo, summaries);
                fall = Some(if iterations > 0 { 2 } else { count });
            }
            _ => fall = Some(count),
        }
    }
    (fall, exited)
}
fn count_block(body: &[Instrucao], summaries: &Contagens) -> u8 {
    let (fall, exited) = count_paths(body, summaries, 0);
    fall.into_iter().chain(exited).max().unwrap_or(0)
}
/// Resumos 0/1/2 (2 = duas ou mais) convergem mesmo com recursão.
pub fn transicoes(ir: &ProgramIR) -> Contagens {
    let mut summaries = Contagens::new();
    loop {
        let mut changed = false;
        for (module, functions) in ir
            .bibliotecas
            .iter()
            .map(|l| (&l.nome, &l.funcoes))
            .chain(ir.contratos.iter().map(|c| (&c.nome, &c.funcoes)))
        {
            for f in functions {
                let count = count_block(&f.instrucoes, &summaries);
                let slot = summaries
                    .entry((module.clone(), f.nome.clone()))
                    .or_insert(0);
                if count > *slot {
                    *slot = count;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    summaries
}
pub fn run(mut ir: ProgramIR, diagnostics: &mut Vec<Diagnostico>) -> ProgramIR {
    diagnostics.extend(verificar(&ir));
    for c in &mut ir.contratos {
        for f in &mut c.funcoes {
            let mut guards = Vec::new();
            if let Some(state) = &f.quando {
                guards.push(Instrucao::injetada(
                    Operacao::ExigirEstado {
                        estado: state.clone(),
                    },
                    f.origem.clone(),
                ));
            }
            if let Some(id) = f.somente {
                guards.push(Instrucao::injetada(
                    Operacao::ExigirChamador { simbolo: id },
                    f.origem.clone(),
                ));
            }
            guards.append(&mut f.instrucoes);
            f.instrucoes = guards;
        }
    }
    ir
}
