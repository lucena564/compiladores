use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Span {
    pub inicio: usize,
    pub fim: usize,
    pub linha: usize,
    pub coluna: usize,
}

/// Raiz da AST. Cada vetor preserva a ordem das declarações no código-fonte.
#[derive(Debug, Serialize, PartialEq)]
pub struct Contract {
    pub versao_ast: u32,
    pub nome: String,
    pub estados: Vec<State>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regras_de_transicao: Vec<RegraDeTransicao>,
    pub variaveis: Vec<Variable>,
    pub funcoes: Vec<Function>,
    // span para localizar erros nas etapas seguintes
    pub origem: Span,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct State {
    pub nome: String,
    pub origem: Span,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Type {
    Numero,
    Texto,
    Logico,
    Endereco,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct RegraDeTransicao {
    pub destino: String,
    pub estado_origem: String,
    pub chamador: String,
    pub origem: Span,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Parametro {
    pub nome: String,
    pub tipo: Type,
    pub origem: Span,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Variable {
    pub nome: String,
    pub tipo: Type,
    pub inicial: Value,
    pub origem: Span,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Function {
    pub nome: String,
    /// Estado exigido para executar a função (`quando:`).
    pub quando: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub somente: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parametros: Vec<Parametro>,
    pub retorna: Option<Type>,
    pub passos: Vec<Action>,
    pub origem: Span,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Action {
    pub comando: Command,
    /// Intervalo do passo associado ao comando.
    pub origem: Span,
}

/// Operações da linguagem e seus operandos sintáticos. A variante identifica
/// o comando e os campos distinguem os papéis dos operandos.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "operacao", rename_all = "snake_case")]
pub enum Command {
    Definir {
        destino: String,
        valor: Value,
    },
    Somar {
        destino: String,
        valor: Value,
    },
    Subtrair {
        destino: String,
        valor: Value,
    },
    Exigir {
        condicao: Condition,
    },
    Se {
        condicao: Condition,
        entao: Vec<Action>,
        senao: Vec<Action>,
    },
    Transferir {
        valor: Value,
        destino: Value,
    },
    MudarEstado {
        estado: String,
    },
    Retornar {
        valor: Value,
    },
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "forma", rename_all = "snake_case")]
pub enum Condition {
    /// Teste de um único valor, cujo tipo deve ser lógico.
    Valor { valor: Value },
    Comparacao {
        esquerda: Value,
        operador: Comparator,
        direita: Value,
    },
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Comparator {
    Igual,
    Diferente,
    Maior,
    Menor,
    MaiorOuIgual,
    MenorOuIgual,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "categoria", content = "conteudo", rename_all = "snake_case")]
pub enum Value {
    Numero(String),
    Texto(String),
    Logico(bool),
    Referencia(String),
}
