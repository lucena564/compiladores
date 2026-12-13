//! Rebaixamento AST → IR com identificação única de símbolos e tipagem explícita.
use super::{ir::*, Diagnostico};
use crate::ast::{self, BinaryOp, Expr, ExprKind, Function, Program, Stmt, StmtKind, Type};
use std::collections::HashMap;

type Scope = HashMap<String, (SymbolId, Type)>;
type Signatures = HashMap<(String, String), (Vec<Type>, Option<Type>)>;
struct Lowerer {
    next_id: SymbolId,
    signatures: Signatures,
}

/// A fronteira pública devolve diagnósticos para ASTs inválidas, sem panics.
pub fn lower(program: &Program) -> Result<ProgramIR, Vec<Diagnostico>> {
    crate::verify::verify_program(program).map_err(|errors| {
        errors
            .into_iter()
            .map(|e| Diagnostico::erro("tipagem", &e.origem, e.mensagem))
            .collect::<Vec<_>>()
    })?;
    let signatures = program
        .bibliotecas
        .iter()
        .map(|l| (&l.nome, &l.funcoes))
        .chain(program.contratos.iter().map(|c| (&c.nome, &c.funcoes)))
        .flat_map(|(m, fs)| {
            fs.iter().map(move |f| {
                (
                    (m.clone(), f.nome.clone()),
                    (
                        f.parametros.iter().map(|p| p.tipo.clone()).collect(),
                        f.retorna.clone(),
                    ),
                )
            })
        })
        .collect();
    let mut lowerer = Lowerer {
        next_id: 0,
        signatures,
    };
    lowerer.program(program).map_err(|e| vec![e])
}
impl Lowerer {
    fn id(&mut self) -> SymbolId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }
    fn lookup(
        scopes: &[Scope],
        name: &str,
        origin: &ast::Span,
    ) -> Result<(SymbolId, Type), Diagnostico> {
        scopes
            .iter()
            .rev()
            .find_map(|s| s.get(name))
            .cloned()
            .ok_or_else(|| {
                Diagnostico::erro(
                    "rebaixamento",
                    origin,
                    format!("símbolo '{name}' não resolvido"),
                )
            })
    }
    fn expr(
        &self,
        e: &Expr,
        module: &str,
        scopes: &[Scope],
        expected: Option<&Type>,
    ) -> Result<ExprIR, Diagnostico> {
        let (kind, tipo) = match &e.kind {
            ExprKind::Numero(n) => (ExprKindIR::Numero(n.clone()), Some(Type::Numero)),
            ExprKind::Texto(t) => (
                ExprKindIR::Texto(t.clone()),
                Some(if expected == Some(&Type::Endereco) {
                    Type::Endereco
                } else {
                    Type::Texto
                }),
            ),
            ExprKind::Logico(b) => (ExprKindIR::Logico(*b), Some(Type::Logico)),
            ExprKind::Identificador(n) => {
                let (id, t) = Self::lookup(scopes, n, &e.origem)?;
                (ExprKindIR::Referencia { simbolo: id }, Some(t))
            }
            ExprKind::Unaria { op, expr } => {
                let v = self.expr(expr, module, scopes, None)?;
                let t = v.tipo.clone();
                (
                    ExprKindIR::Unaria {
                        op: *op,
                        expr: Box::new(v),
                    },
                    t,
                )
            }
            ExprKind::Binaria {
                esquerda,
                op,
                direita,
            } => {
                let mut l = self.expr(esquerda, module, scopes, None)?;
                let mut r = self.expr(direita, module, scopes, None)?;
                if matches!(op, BinaryOp::Igual | BinaryOp::Diferente) {
                    if r.tipo == Some(Type::Endereco) {
                        l = self.expr(esquerda, module, scopes, Some(&Type::Endereco))?;
                    }
                    if l.tipo == Some(Type::Endereco) {
                        r = self.expr(direita, module, scopes, Some(&Type::Endereco))?;
                    }
                }
                let t = if matches!(
                    op,
                    BinaryOp::Soma | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div
                ) {
                    Type::Numero
                } else {
                    Type::Logico
                };
                (
                    ExprKindIR::Binaria {
                        esquerda: Box::new(l),
                        op: *op,
                        direita: Box::new(r),
                    },
                    Some(t),
                )
            }
            ExprKind::Chamada {
                modulo,
                funcao,
                args,
            } => {
                let target = modulo.as_deref().unwrap_or(module);
                let Some((params, result)) =
                    self.signatures.get(&(target.to_owned(), funcao.clone()))
                else {
                    return Err(Diagnostico::erro(
                        "rebaixamento",
                        &e.origem,
                        "assinatura de chamada não resolvida",
                    ));
                };
                let args = args
                    .iter()
                    .zip(params)
                    .map(|(arg, t)| self.expr(arg, module, scopes, Some(t)))
                    .collect::<Result<_, _>>()?;
                (
                    ExprKindIR::Chamada {
                        modulo: target.to_owned(),
                        funcao: funcao.clone(),
                        args,
                    },
                    result.clone(),
                )
            }
        };
        Ok(ExprIR {
            kind,
            tipo,
            origem: e.origem.clone(),
        })
    }
    fn block(
        &mut self,
        body: &[Stmt],
        module: &str,
        scopes: &mut Vec<Scope>,
        ret: Option<&Type>,
        nested: bool,
    ) -> Result<Vec<Instrucao>, Diagnostico> {
        if nested {
            scopes.push(Scope::new());
        }
        let result = body
            .iter()
            .map(|stmt| self.stmt(stmt, module, scopes, ret))
            .collect();
        if nested {
            scopes.pop();
        }
        result
    }
    fn stmt(
        &mut self,
        s: &Stmt,
        module: &str,
        scopes: &mut Vec<Scope>,
        ret: Option<&Type>,
    ) -> Result<Instrucao, Diagnostico> {
        let op = match &s.kind {
            StmtKind::VarLocal {
                nome,
                tipo,
                inicial,
            } => {
                let inicial = self.expr(inicial, module, scopes, Some(tipo))?;
                let id = self.id();
                if let Some(scope) = scopes.last_mut() {
                    scope.insert(nome.clone(), (id, tipo.clone()));
                }
                Operacao::Declarar {
                    simbolo: id,
                    nome: nome.clone(),
                    tipo: tipo.clone(),
                    inicial,
                }
            }
            StmtKind::Atribuir { destino, valor } => {
                let (id, t) = Self::lookup(scopes, destino, &s.origem)?;
                Operacao::Atribuir {
                    destino: id,
                    valor: self.expr(valor, module, scopes, Some(&t))?,
                }
            }
            StmtKind::Se {
                condicao,
                entao,
                senao,
            } => Operacao::Se {
                condicao: self.expr(condicao, module, scopes, Some(&Type::Logico))?,
                entao: self.block(entao, module, scopes, ret, true)?,
                senao: self.block(senao.as_deref().unwrap_or(&[]), module, scopes, ret, true)?,
            },
            StmtKind::Enquanto { condicao, corpo } => Operacao::Enquanto {
                condicao: self.expr(condicao, module, scopes, Some(&Type::Logico))?,
                corpo: self.block(corpo, module, scopes, ret, true)?,
            },
            StmtKind::Exigir { condicao } => Operacao::Exigir {
                condicao: self.expr(condicao, module, scopes, Some(&Type::Logico))?,
            },
            StmtKind::Transferir { valor, destino } => Operacao::Transferir {
                valor: self.expr(valor, module, scopes, Some(&Type::Numero))?,
                destino: self.expr(destino, module, scopes, Some(&Type::Endereco))?,
            },
            StmtKind::Retornar { valor } => Operacao::Retornar {
                valor: valor
                    .as_ref()
                    .map(|e| self.expr(e, module, scopes, ret))
                    .transpose()?,
            },
            StmtKind::ExprStmt { expr } => Operacao::Chamar {
                expr: self.expr(expr, module, scopes, None)?,
            },
            StmtKind::MudarEstado { estado } => Operacao::MudarEstado {
                estado: estado.clone(),
            },
        };
        Ok(Instrucao::nova(op, s.origem.clone()))
    }
    fn function(
        &mut self,
        f: &Function,
        module: &str,
        globals: &Scope,
    ) -> Result<FuncaoIR, Diagnostico> {
        let mut scopes = vec![globals.clone(), Scope::new()];
        let mut parametros = Vec::new();
        for p in &f.parametros {
            let id = self.id();
            scopes[1].insert(p.nome.clone(), (id, p.tipo.clone()));
            parametros.push(ParametroIR {
                id,
                nome: p.nome.clone(),
                tipo: p.tipo.clone(),
                origem: p.origem.clone(),
            });
        }
        let somente = f
            .somente
            .as_ref()
            .map(|n| Self::lookup(&[globals.clone()], n, &f.origem).map(|(id, _)| id))
            .transpose()?;
        Ok(FuncaoIR {
            nome: f.nome.clone(),
            parametros,
            retorna: f.retorna.clone(),
            quando: f.quando.clone(),
            somente,
            mutabilidade: Mutabilidade::Escrita,
            protegida_contra_reentrancia: false,
            instrucoes: self.block(&f.corpo, module, &mut scopes, f.retorna.as_ref(), false)?,
            origem: f.origem.clone(),
        })
    }
    fn program(&mut self, p: &Program) -> Result<ProgramIR, Diagnostico> {
        let mut bibliotecas = Vec::new();
        for l in &p.bibliotecas {
            let funcoes = l
                .funcoes
                .iter()
                .map(|f| self.function(f, &l.nome, &Scope::new()))
                .collect::<Result<_, _>>()?;
            bibliotecas.push(BibliotecaIR {
                nome: l.nome.clone(),
                funcoes,
                origem: l.origem.clone(),
            });
        }
        let mut contratos = Vec::new();
        for c in &p.contratos {
            let mut globals = Scope::new();
            let mut variaveis = Vec::new();
            for v in &c.variaveis {
                let inicial = self.expr(&v.inicial, &c.nome, &[globals.clone()], Some(&v.tipo))?;
                let id = self.id();
                globals.insert(v.nome.clone(), (id, v.tipo.clone()));
                variaveis.push(VariavelIR {
                    id,
                    nome: v.nome.clone(),
                    tipo: v.tipo.clone(),
                    inicial,
                    origem: v.origem.clone(),
                });
            }
            let regras_de_transicao = c
                .regras_de_transicao
                .iter()
                .map(|r| {
                    Ok(RegraTransicaoIR {
                        destino: r.destino.clone(),
                        estado_origem: r.estado_origem.clone(),
                        chamador: Self::lookup(&[globals.clone()], &r.chamador, &r.origem)?.0,
                        origem: r.origem.clone(),
                    })
                })
                .collect::<Result<_, Diagnostico>>()?;
            let funcoes = c
                .funcoes
                .iter()
                .map(|f| self.function(f, &c.nome, &globals))
                .collect::<Result<_, _>>()?;
            contratos.push(ContratoIR {
                nome: c.nome.clone(),
                imports: c.imports.clone(),
                estados: c
                    .estados
                    .iter()
                    .map(|s| EstadoIR {
                        nome: s.nome.clone(),
                        origem: s.origem.clone(),
                    })
                    .collect(),
                regras_de_transicao,
                variaveis,
                funcoes,
                erros: Vec::new(),
                trava_reentrancia: false,
                origem: c.origem.clone(),
            });
        }
        Ok(ProgramIR {
            versao_ir: VERSAO_IR,
            bibliotecas,
            contratos,
            passes_aplicados: vec!["tipagem".into()],
            origem: p.origem.clone(),
        })
    }
}
