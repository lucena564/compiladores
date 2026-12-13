//! Efeitos transitivos por ponto fixo e CEI conservador em todos os caminhos.
use super::{
    super::{ir::*, Diagnostico},
    CHECKS_EFFECTS_INTERACTIONS,
};
use crate::ast::Span;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Efeitos {
    pub le: bool,
    pub escreve: bool,
    pub interage: bool,
    pub verifica: bool,
}
impl Efeitos {
    fn unir(&mut self, outro: Self) {
        self.le |= outro.le;
        self.escreve |= outro.escreve;
        self.interage |= outro.interage;
        self.verifica |= outro.verifica;
    }
    pub fn mutabilidade(self) -> Mutabilidade {
        if self.escreve || self.interage {
            Mutabilidade::Escrita
        } else if self.le {
            Mutabilidade::Leitura
        } else {
            Mutabilidade::Pura
        }
    }
}
pub type Resumos = HashMap<(String, String), Efeitos>;
fn expressoes(e: &ExprIR, globals: &HashSet<SymbolId>, resumos: &Resumos) -> Efeitos {
    let mut result = Efeitos::default();
    match &e.kind {
        ExprKindIR::Referencia { simbolo } => result.le = globals.contains(simbolo),
        ExprKindIR::Unaria { expr, .. } => result.unir(expressoes(expr, globals, resumos)),
        ExprKindIR::Binaria {
            esquerda, direita, ..
        } => {
            result.unir(expressoes(esquerda, globals, resumos));
            result.unir(expressoes(direita, globals, resumos));
        }
        ExprKindIR::Chamada {
            modulo,
            funcao,
            args,
        } => {
            for arg in args {
                result.unir(expressoes(arg, globals, resumos));
            }
            if let Some(efeitos) = resumos.get(&(modulo.clone(), funcao.clone())) {
                result.unir(*efeitos);
            }
        }
        _ => (),
    }
    result
}
fn bloco(body: &[Instrucao], globals: &HashSet<SymbolId>, resumos: &Resumos) -> Efeitos {
    let mut result = Efeitos::default();
    for i in body {
        for e in i.operacao.expressoes() {
            result.unir(expressoes(e, globals, resumos));
        }
        match &i.operacao {
            Operacao::Atribuir { destino, .. } => result.escreve |= globals.contains(destino),
            Operacao::MudarEstado { .. } => result.escreve = true,
            Operacao::Exigir { .. } => result.verifica = true,
            Operacao::ExigirEstado { .. } | Operacao::ExigirChamador { .. } => {
                result.verifica = true;
                result.le = true;
            }
            Operacao::Transferir { .. } => result.interage = true,
            Operacao::Se { entao, senao, .. } => {
                result.unir(bloco(entao, globals, resumos));
                result.unir(bloco(senao, globals, resumos));
            }
            Operacao::Enquanto { corpo, .. } => result.unir(bloco(corpo, globals, resumos)),
            _ => (),
        }
    }
    result
}
/// As quatro propriedades só crescem; chamadas recursivas convergem sem limitar profundidade.
pub fn resumos(ir: &ProgramIR) -> Resumos {
    let globals = ir
        .contratos
        .iter()
        .flat_map(|c| c.variaveis.iter().map(|v| v.id))
        .collect::<HashSet<_>>();
    let functions = ir
        .bibliotecas
        .iter()
        .map(|l| (&l.nome, &l.funcoes))
        .chain(ir.contratos.iter().map(|c| (&c.nome, &c.funcoes)))
        .flat_map(|(m, fs)| fs.iter().map(move |f| (m, f)))
        .collect::<Vec<_>>();
    let mut summaries = Resumos::new();
    loop {
        let mut changed = false;
        for (module, f) in &functions {
            let mut result = bloco(&f.instrucoes, &globals, &summaries);
            if f.quando.is_some() || f.somente.is_some() {
                result.le = true;
                result.verifica = true;
            }
            let slot = summaries
                .entry(((*module).clone(), f.nome.clone()))
                .or_default();
            if *slot != result {
                *slot = result;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    summaries
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Caminho {
    efeito: bool,
    interacao: bool,
}
fn erro(origin: &Span, msg: &str, diagnostics: &mut Vec<Diagnostico>) {
    diagnostics.push(Diagnostico::erro(CHECKS_EFFECTS_INTERACTIONS, origin, msg));
}
fn aplicar(e: Efeitos, path: &mut Caminho, origin: &Span, diagnostics: &mut Vec<Diagnostico>) {
    if e.verifica && (path.efeito || path.interacao) {
        erro(
            origin,
            "a verificação deve vir antes dos efeitos e interações (Checks-Effects-Interactions)",
            diagnostics,
        );
    }
    if e.escreve && path.interacao {
        erro(
            origin,
            "o efeito ocorre após a interação externa (Checks-Effects-Interactions)",
            diagnostics,
        );
    }
    path.efeito |= e.escreve;
    path.interacao |= e.interage;
}
fn check_expr(
    e: &ExprIR,
    allow_top_effect: bool,
    globals: &HashSet<SymbolId>,
    summaries: &Resumos,
    path: &mut Caminho,
    diagnostics: &mut Vec<Diagnostico>,
) {
    match &e.kind {
        ExprKindIR::Chamada {
            modulo,
            funcao,
            args,
        } => {
            for arg in args {
                check_expr(arg, false, globals, summaries, path, diagnostics);
            }
            let effects = summaries
                .get(&(modulo.clone(), funcao.clone()))
                .copied()
                .unwrap_or_default();
            if (effects.escreve || effects.interage) && !allow_top_effect {
                erro(&e.origem,"chamada que altera estado ou transfere deve ser um comando isolado; não pode ocorrer em expressões, argumentos ou condições",diagnostics);
            }
            aplicar(effects, path, &e.origem, diagnostics);
        }
        ExprKindIR::Binaria {
            esquerda, direita, ..
        } => {
            check_expr(esquerda, false, globals, summaries, path, diagnostics);
            check_expr(direita, false, globals, summaries, path, diagnostics);
        }
        ExprKindIR::Unaria { expr, .. } => {
            check_expr(expr, false, globals, summaries, path, diagnostics)
        }
        _ => (),
    }
}
fn check_block(
    body: &[Instrucao],
    globals: &HashSet<SymbolId>,
    summaries: &Resumos,
    mut paths: Vec<Caminho>,
    diagnostics: &mut Vec<Diagnostico>,
) -> Vec<Caminho> {
    for i in body {
        if paths.is_empty() {
            erro(&i.origem, "passo inalcançável após retornar", diagnostics);
            break;
        }
        let mut after = Vec::new();
        for mut path in paths {
            for expression in i.operacao.expressoes() {
                check_expr(
                    expression,
                    matches!(i.operacao, Operacao::Chamar { .. }),
                    globals,
                    summaries,
                    &mut path,
                    diagnostics,
                );
            }
            match &i.operacao {
                Operacao::Se { entao, senao, .. } => {
                    after.extend(check_block(
                        entao,
                        globals,
                        summaries,
                        vec![path],
                        diagnostics,
                    ));
                    after.extend(check_block(
                        senao,
                        globals,
                        summaries,
                        vec![path],
                        diagnostics,
                    ));
                }
                Operacao::Enquanto { corpo, condicao } => {
                    // Zero ou mais iterações: o estado abstrato tem só dois bits,
                    // logo no máximo quatro estados até o ponto fixo do cabeçalho.
                    let mut headers = vec![path];
                    let mut pos = 0;
                    while pos < headers.len() {
                        let header = headers[pos];
                        pos += 1;
                        let ends =
                            check_block(corpo, globals, summaries, vec![header], diagnostics);
                        for mut end in ends {
                            check_expr(condicao, false, globals, summaries, &mut end, diagnostics);
                            if !headers.contains(&end) {
                                headers.push(end);
                            }
                        }
                    }
                    after.extend(headers);
                }
                Operacao::Retornar { .. } => (),
                _ => {
                    let effects = match &i.operacao {
                        Operacao::Atribuir { destino, .. } => Efeitos {
                            escreve: globals.contains(destino),
                            ..Efeitos::default()
                        },
                        Operacao::MudarEstado { .. } => Efeitos {
                            escreve: true,
                            ..Efeitos::default()
                        },
                        Operacao::Exigir { .. }
                        | Operacao::ExigirEstado { .. }
                        | Operacao::ExigirChamador { .. } => Efeitos {
                            verifica: true,
                            ..Efeitos::default()
                        },
                        Operacao::Transferir { .. } => Efeitos {
                            interage: true,
                            ..Efeitos::default()
                        },
                        _ => Efeitos::default(),
                    };
                    aplicar(effects, &mut path, &i.origem, diagnostics);
                    after.push(path);
                }
            }
        }
        let mut unique = Vec::new();
        for p in after {
            if !unique.contains(&p) {
                unique.push(p);
            }
        }
        paths = unique;
    }
    paths
}
/// Mesmo verificador é reutilizado na fronteira pública da IR.
pub fn verificar(ir: &ProgramIR) -> Vec<Diagnostico> {
    let summaries = resumos(ir);
    let globals = ir
        .contratos
        .iter()
        .flat_map(|c| c.variaveis.iter().map(|v| v.id))
        .collect();
    let mut diagnostics = Vec::new();
    for f in ir
        .bibliotecas
        .iter()
        .flat_map(|l| &l.funcoes)
        .chain(ir.contratos.iter().flat_map(|c| &c.funcoes))
    {
        check_block(
            &f.instrucoes,
            &globals,
            &summaries,
            vec![Caminho::default()],
            &mut diagnostics,
        );
    }
    diagnostics
}
pub fn run(mut ir: ProgramIR, diagnostics: &mut Vec<Diagnostico>) -> ProgramIR {
    diagnostics.extend(verificar(&ir));
    let summaries = resumos(&ir);
    for (module, functions) in ir
        .bibliotecas
        .iter_mut()
        .map(|l| (&l.nome, &mut l.funcoes))
        .chain(ir.contratos.iter_mut().map(|c| (&c.nome, &mut c.funcoes)))
    {
        for f in functions {
            f.mutabilidade = summaries
                .get(&(module.clone(), f.nome.clone()))
                .copied()
                .unwrap_or_default()
                .mutabilidade();
        }
    }
    ir
}
