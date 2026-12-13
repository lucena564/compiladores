//! IR estruturada da AST v3: expressões tipadas, símbolos resolvidos e metadados.
use crate::ast::{BinaryOp, Span, Type, UnaryOp};
use serde::Serialize;

pub const VERSAO_IR: u32 = 2;
pub type SymbolId = u32;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ProgramIR {
    pub versao_ir: u32,
    pub bibliotecas: Vec<BibliotecaIR>,
    pub contratos: Vec<ContratoIR>,
    pub passes_aplicados: Vec<String>,
    pub origem: Span,
}
impl ProgramIR {
    pub fn passou(&self, nome: &str) -> bool {
        self.passes_aplicados.iter().any(|p| p == nome)
    }
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BibliotecaIR {
    pub nome: String,
    pub funcoes: Vec<FuncaoIR>,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ContratoIR {
    pub nome: String,
    pub imports: Vec<String>,
    pub estados: Vec<EstadoIR>,
    pub regras_de_transicao: Vec<RegraTransicaoIR>,
    pub variaveis: Vec<VariavelIR>,
    pub funcoes: Vec<FuncaoIR>,
    pub erros: Vec<TipoErro>,
    pub trava_reentrancia: bool,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EstadoIR {
    pub nome: String,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RegraTransicaoIR {
    pub destino: String,
    pub estado_origem: String,
    pub chamador: SymbolId,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct VariavelIR {
    pub id: SymbolId,
    pub nome: String,
    pub tipo: Type,
    pub inicial: ExprIR,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ParametroIR {
    pub id: SymbolId,
    pub nome: String,
    pub tipo: Type,
    pub origem: Span,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Mutabilidade {
    Pura,
    Leitura,
    Escrita,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FuncaoIR {
    pub nome: String,
    pub parametros: Vec<ParametroIR>,
    pub retorna: Option<Type>,
    pub quando: Option<String>,
    pub somente: Option<SymbolId>,
    pub mutabilidade: Mutabilidade,
    pub protegida_contra_reentrancia: bool,
    pub instrucoes: Vec<Instrucao>,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ExprIR {
    pub kind: ExprKindIR,
    pub tipo: Option<Type>,
    pub origem: Span,
}
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "categoria", content = "conteudo", rename_all = "snake_case")]
pub enum ExprKindIR {
    Numero(String),
    Texto(String),
    Logico(bool),
    Referencia {
        simbolo: SymbolId,
    },
    Unaria {
        op: UnaryOp,
        expr: Box<ExprIR>,
    },
    Binaria {
        esquerda: Box<ExprIR>,
        op: BinaryOp,
        direita: Box<ExprIR>,
    },
    Chamada {
        modulo: String,
        funcao: String,
        args: Vec<ExprIR>,
    },
}
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Instrucao {
    pub operacao: Operacao,
    pub injetada: bool,
    pub erro: Option<ErroLocal>,
    pub origem: Span,
}
impl Instrucao {
    pub fn nova(operacao: Operacao, origem: Span) -> Self {
        Self {
            operacao,
            origem,
            injetada: false,
            erro: None,
        }
    }
    pub fn injetada(operacao: Operacao, origem: Span) -> Self {
        Self {
            injetada: true,
            ..Self::nova(operacao, origem)
        }
    }
}
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "comando", rename_all = "snake_case")]
pub enum Operacao {
    Declarar {
        simbolo: SymbolId,
        nome: String,
        tipo: Type,
        inicial: ExprIR,
    },
    Atribuir {
        destino: SymbolId,
        valor: ExprIR,
    },
    Se {
        condicao: ExprIR,
        entao: Vec<Instrucao>,
        senao: Vec<Instrucao>,
    },
    Enquanto {
        condicao: ExprIR,
        corpo: Vec<Instrucao>,
    },
    Exigir {
        condicao: ExprIR,
    },
    Transferir {
        valor: ExprIR,
        destino: ExprIR,
    },
    Retornar {
        valor: Option<ExprIR>,
    },
    Chamar {
        expr: ExprIR,
    },
    MudarEstado {
        estado: String,
    },
    ExigirEstado {
        estado: String,
    },
    ExigirChamador {
        simbolo: SymbolId,
    },
}
impl Operacao {
    pub fn expressoes(&self) -> Vec<&ExprIR> {
        match self {
            Self::Declarar { inicial, .. } => vec![inicial],
            Self::Atribuir { valor, .. } => vec![valor],
            Self::Se { condicao, .. }
            | Self::Enquanto { condicao, .. }
            | Self::Exigir { condicao } => vec![condicao],
            Self::Transferir { valor, destino } => vec![valor, destino],
            Self::Retornar { valor } => valor.iter().collect(),
            Self::Chamar { expr } => vec![expr],
            _ => vec![],
        }
    }
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum TipoErro {
    EstadoInvalido,
    ChamadorNaoAutorizado,
    CondicaoNaoAtendida,
    SaldoInsuficiente,
    TransferenciaFalhou,
    ChamadaReentrante,
}
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct ErroLocal {
    pub tipo: TipoErro,
    pub codigo: u32,
}

/// Percorre inclusive os corpos de condicionais e laços na ordem da fonte.
pub fn visitar(instrucoes: &[Instrucao], f: &mut impl FnMut(&Instrucao)) {
    for i in instrucoes {
        f(i);
        match &i.operacao {
            Operacao::Se { entao, senao, .. } => {
                visitar(entao, f);
                visitar(senao, f);
            }
            Operacao::Enquanto { corpo, .. } => visitar(corpo, f),
            _ => (),
        }
    }
}
