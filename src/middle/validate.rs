//! Fronteira de confiança da IR: reconstrói o programa e recalcula as garantias.
//!
//! Não aceita flags fornecidas pelo chamador como prova. Os IDs são conferidos,
//! a AST reconstruída passa pelo verificador, e cada passe declarado é refeito
//! sem chamar `analyze` (evita recursão de validações). A comparação canônica
//! detecta tipos, escopos, chamadas, guardas e metadados adulterados.
use super::{ir::*, lower, passes, Severidade};
use crate::ast::{self, Expr, ExprKind, Function, Program, Stmt, StmtKind};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Anomalia {
    pub origem: ast::Span,
    pub mensagem: String,
}
struct Rebuild {
    names: HashMap<SymbolId, String>,
    errors: Vec<Anomalia>,
}
impl Rebuild {
    fn error(&mut self, origin: &ast::Span, msg: impl Into<String>) {
        self.errors.push(Anomalia {
            origem: origin.clone(),
            mensagem: msg.into(),
        });
    }
    fn insert(&mut self, id: SymbolId, name: &str, origin: &ast::Span) {
        if self.names.insert(id, name.to_owned()).is_some() {
            self.error(origin, format!("ID de símbolo duplicado: {id}"));
        }
    }
    fn name(&mut self, id: SymbolId, origin: &ast::Span) -> String {
        match self.names.get(&id) {
            Some(n) => n.clone(),
            None => {
                self.error(origin, format!("referência a símbolo inexistente: {id}"));
                format!("simbolo_invalido_{id}")
            }
        }
    }
    fn expr(&mut self, e: &ExprIR) -> Expr {
        let kind = match &e.kind {
            ExprKindIR::Numero(n) => ExprKind::Numero(n.clone()),
            ExprKindIR::Texto(t) => ExprKind::Texto(t.clone()),
            ExprKindIR::Logico(b) => ExprKind::Logico(*b),
            ExprKindIR::Referencia { simbolo } => {
                ExprKind::Identificador(self.name(*simbolo, &e.origem))
            }
            ExprKindIR::Unaria { op, expr } => ExprKind::Unaria {
                op: *op,
                expr: Box::new(self.expr(expr)),
            },
            ExprKindIR::Binaria {
                esquerda,
                op,
                direita,
            } => ExprKind::Binaria {
                esquerda: Box::new(self.expr(esquerda)),
                op: *op,
                direita: Box::new(self.expr(direita)),
            },
            ExprKindIR::Chamada {
                modulo,
                funcao,
                args,
            } => ExprKind::Chamada {
                modulo: Some(modulo.clone()),
                funcao: funcao.clone(),
                args: args.iter().map(|e| self.expr(e)).collect(),
            },
        };
        Expr {
            kind,
            origem: e.origem.clone(),
        }
    }
    fn qualify_calls(expr: &mut Expr, module: &str) {
        match &mut expr.kind {
            ExprKind::Chamada { modulo, args, .. } => {
                if modulo.as_deref() == Some(module) {
                    *modulo = None;
                }
                for arg in args {
                    Self::qualify_calls(arg, module);
                }
            }
            ExprKind::Unaria { expr, .. } => Self::qualify_calls(expr, module),
            ExprKind::Binaria {
                esquerda, direita, ..
            } => {
                Self::qualify_calls(esquerda, module);
                Self::qualify_calls(direita, module);
            }
            _ => (),
        }
    }
    fn module_expr(&mut self, e: &ExprIR, module: &str) -> Expr {
        let mut e = self.expr(e);
        Self::qualify_calls(&mut e, module);
        e
    }
    fn register_body(&mut self, body: &[Instrucao]) {
        for i in body {
            match &i.operacao {
                Operacao::Declarar { simbolo, nome, .. } => self.insert(*simbolo, nome, &i.origem),
                Operacao::Se { entao, senao, .. } => {
                    self.register_body(entao);
                    self.register_body(senao);
                }
                Operacao::Enquanto { corpo, .. } => self.register_body(corpo),
                _ => (),
            }
        }
    }
    fn block(&mut self, body: &[Instrucao], module: &str) -> Vec<Stmt> {
        body.iter()
            .filter_map(|i| {
                if matches!(
                    &i.operacao,
                    Operacao::ExigirEstado { .. } | Operacao::ExigirChamador { .. }
                ) {
                    if !i.injetada {
                        self.error(
                            &i.origem,
                            "guarda interna precisa ser marcada como injetada",
                        );
                    }
                    return None;
                }
                if i.injetada {
                    self.error(&i.origem, "operação marcada como injetada não reconhecida");
                }
                let kind = match &i.operacao {
                    Operacao::Declarar {
                        nome,
                        tipo,
                        inicial,
                        ..
                    } => StmtKind::VarLocal {
                        nome: nome.clone(),
                        tipo: tipo.clone(),
                        inicial: self.module_expr(inicial, module),
                    },
                    Operacao::Atribuir { destino, valor } => StmtKind::Atribuir {
                        destino: self.name(*destino, &i.origem),
                        valor: self.module_expr(valor, module),
                    },
                    Operacao::Se {
                        condicao,
                        entao,
                        senao,
                    } => StmtKind::Se {
                        condicao: self.module_expr(condicao, module),
                        entao: self.block(entao, module),
                        senao: if senao.is_empty() {
                            None
                        } else {
                            Some(self.block(senao, module))
                        },
                    },
                    Operacao::Enquanto { condicao, corpo } => StmtKind::Enquanto {
                        condicao: self.module_expr(condicao, module),
                        corpo: self.block(corpo, module),
                    },
                    Operacao::Exigir { condicao } => StmtKind::Exigir {
                        condicao: self.module_expr(condicao, module),
                    },
                    Operacao::Transferir { valor, destino } => StmtKind::Transferir {
                        valor: self.module_expr(valor, module),
                        destino: self.module_expr(destino, module),
                    },
                    Operacao::Retornar { valor } => StmtKind::Retornar {
                        valor: valor.as_ref().map(|e| self.module_expr(e, module)),
                    },
                    Operacao::Chamar { expr } => StmtKind::ExprStmt {
                        expr: self.module_expr(expr, module),
                    },
                    Operacao::MudarEstado { estado } => StmtKind::MudarEstado {
                        estado: estado.clone(),
                    },
                    Operacao::ExigirEstado { .. } | Operacao::ExigirChamador { .. } => return None,
                };
                Some(Stmt {
                    kind,
                    origem: i.origem.clone(),
                })
            })
            .collect()
    }
    fn function(&mut self, f: &FuncaoIR, module: &str) -> Function {
        Function {
            nome: f.nome.clone(),
            parametros: f
                .parametros
                .iter()
                .map(|p| ast::Param {
                    nome: p.nome.clone(),
                    tipo: p.tipo.clone(),
                    origem: p.origem.clone(),
                })
                .collect(),
            retorna: f.retorna.clone(),
            quando: f.quando.clone(),
            somente: f.somente.map(|id| self.name(id, &f.origem)),
            corpo: self.block(&f.instrucoes, module),
            origem: f.origem.clone(),
        }
    }
    fn program(&mut self, p: &ProgramIR) -> Program {
        // Todos os IDs são registrados antes das referências; a reconstrução
        // canônica posterior verifica onde cada ID pode ser utilizado.
        for c in &p.contratos {
            for v in &c.variaveis {
                self.insert(v.id, &v.nome, &v.origem);
            }
        }
        for f in p
            .bibliotecas
            .iter()
            .flat_map(|l| &l.funcoes)
            .chain(p.contratos.iter().flat_map(|c| &c.funcoes))
        {
            for param in &f.parametros {
                self.insert(param.id, &param.nome, &param.origem);
            }
            self.register_body(&f.instrucoes);
        }
        let bibliotecas = p
            .bibliotecas
            .iter()
            .map(|l| ast::Library {
                nome: l.nome.clone(),
                funcoes: l
                    .funcoes
                    .iter()
                    .map(|f| self.function(f, &l.nome))
                    .collect(),
                origem: l.origem.clone(),
            })
            .collect();
        let contratos = p
            .contratos
            .iter()
            .map(|c| ast::Contract {
                nome: c.nome.clone(),
                imports: c.imports.clone(),
                estados: c
                    .estados
                    .iter()
                    .map(|s| ast::State {
                        nome: s.nome.clone(),
                        origem: s.origem.clone(),
                    })
                    .collect(),
                regras_de_transicao: c
                    .regras_de_transicao
                    .iter()
                    .map(|r| ast::RegraDeTransicao {
                        destino: r.destino.clone(),
                        estado_origem: r.estado_origem.clone(),
                        chamador: self.name(r.chamador, &r.origem),
                        origem: r.origem.clone(),
                    })
                    .collect(),
                variaveis: c
                    .variaveis
                    .iter()
                    .map(|v| ast::Variable {
                        nome: v.nome.clone(),
                        tipo: v.tipo.clone(),
                        inicial: self.module_expr(&v.inicial, &c.nome),
                        origem: v.origem.clone(),
                    })
                    .collect(),
                funcoes: c
                    .funcoes
                    .iter()
                    .map(|f| self.function(f, &c.nome))
                    .collect(),
                origem: c.origem.clone(),
            })
            .collect();
        Program {
            versao_ast: ast::VERSAO_AST,
            bibliotecas,
            contratos,
            origem: p.origem.clone(),
        }
    }
}

pub fn validate(ir: &ProgramIR) -> Result<(), Vec<Anomalia>> {
    let mut r = Rebuild {
        names: HashMap::new(),
        errors: Vec::new(),
    };
    if ir.versao_ir != VERSAO_IR {
        r.error(&ir.origem, "versão de IR incompatível");
    }
    let expected_names = std::iter::once(passes::TIPAGEM)
        .chain(passes::PIPELINE.iter().map(|(n, _)| *n))
        .collect::<Vec<_>>();
    if ir.passes_aplicados.is_empty()
        || ir.passes_aplicados.len() > expected_names.len()
        || ir
            .passes_aplicados
            .iter()
            .zip(&expected_names)
            .any(|(a, b)| a != b)
    {
        r.error(
            &ir.origem,
            "lista de passes não é um prefixo válido do pipeline",
        );
    }
    let program = r.program(ir);
    if !r.errors.is_empty() {
        return Err(r.errors);
    }
    let mut expected = match lower::lower(&program) {
        Ok(ir) => ir,
        Err(errors) => {
            return Err(errors
                .into_iter()
                .map(|e| Anomalia {
                    origem: ast::Span {
                        linha: e.linha,
                        coluna: e.coluna,
                        ..ir.origem.clone()
                    },
                    mensagem: e.mensagem,
                })
                .collect())
        }
    };
    for (name, pass) in passes::PIPELINE {
        if !ir.passou(name) {
            break;
        }
        let mut diagnostics = Vec::new();
        expected = pass(expected, &mut diagnostics);
        let failures = diagnostics
            .into_iter()
            .filter(|d| d.severidade == Severidade::Erro)
            .map(|e| Anomalia {
                origem: ast::Span {
                    linha: e.linha,
                    coluna: e.coluna,
                    ..ir.origem.clone()
                },
                mensagem: e.mensagem,
            })
            .collect::<Vec<_>>();
        if !failures.is_empty() {
            return Err(failures);
        }
        expected.passes_aplicados.push(name.to_owned());
    }
    if &expected != ir {
        return Err(vec![Anomalia{origem:ir.origem.clone(),mensagem:"IR difere da forma canônica: confira tipos, IDs/escopos, chamadas, guardas, mutabilidade, trava e catálogo/códigos de erros".into()}]);
    }
    Ok(())
}
