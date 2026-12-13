use serde::{Deserialize, Serialize};
/// Disponibiliza a estrutura de dados da AST (Abstract Syntax Tree) do compilador.
pub const VERSAO_AST: u32 = 3;

/// Posição em bytes UTF-8 no texto original; fim exclusivo.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Span {
    pub inicio: usize,
    pub fim: usize,
    pub linha: usize,
    pub coluna: usize,
}

/// Raiz da AST, representando um arquivo de entrada completo.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Program {
    pub versao_ast: u32,
    pub bibliotecas: Vec<Library>,
    pub contratos: Vec<Contract>,
    pub origem: Span,
}

/// Biblioteca de funções sem estado persistente.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Library {
    pub nome: String,
    pub funcoes: Vec<Function>,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Contract {
    pub nome: String,
    pub imports: Vec<String>,
    #[serde(default)]
    pub estados: Vec<State>,
    #[serde(default)]
    pub regras_de_transicao: Vec<RegraDeTransicao>,
    pub variaveis: Vec<Variable>,
    pub funcoes: Vec<Function>,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct State {
    pub nome: String,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RegraDeTransicao {
    pub destino: String,
    pub estado_origem: String,
    pub chamador: String,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    Numero,
    Texto,
    Logico,
    Endereco,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Variable {
    pub nome: String,
    pub tipo: Type,
    pub inicial: Expr,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Param {
    pub nome: String,
    pub tipo: Type,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Function {
    pub nome: String,
    #[serde(default)]
    pub quando: Option<String>,
    #[serde(default)]
    pub somente: Option<String>,
    pub parametros: Vec<Param>,
    pub retorna: Option<Type>,
    pub corpo: Vec<Stmt>,
    pub origem: Span,
}

/// comando statement
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub origem: Span,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub enum StmtKind {
    VarLocal {
        nome: String,
        tipo: Type,
        inicial: Expr,
    },
    Atribuir {
        destino: String,
        valor: Expr,
    },
    Se {
        condicao: Expr,
        entao: Vec<Stmt>,
        senao: Option<Vec<Stmt>>,
    },
    Enquanto {
        condicao: Expr,
        corpo: Vec<Stmt>,
    },
    Exigir {
        condicao: Expr,
    },
    Transferir {
        valor: Expr,
        destino: Expr,
    },
    MudarEstado {
        estado: String,
    },
    Retornar {
        valor: Option<Expr>,
    },
    ExprStmt {
        expr: Expr,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub origem: Span,
}

/// Tipo interno das expressões que produzem valor.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(tag = "categoria", content = "conteudo", rename_all = "snake_case")]
pub enum ExprKind {
    /// Preservado como decimal textual: não impõe limite u64 nem valida uint256.
    Numero(String),
    Texto(String),
    Logico(bool),
    Identificador(String),
    Unaria {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binaria {
        esquerda: Box<Expr>,
        op: BinaryOp,
        direita: Box<Expr>,
    },
    Chamada {
        modulo: Option<String>,
        funcao: String,
        args: Vec<Expr>,
    },
}
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum UnaryOp {
    Neg,
    Nao,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum BinaryOp {
    Soma,
    Sub,
    Mul,
    Div,
    Igual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
    E,
    Ou,
}
