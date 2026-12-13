use std::{
    collections::{HashMap, HashSet},
    fmt,
};

use crate::{
    ast::{
        BinaryOp, Contract, Expr, ExprKind, Function, Library, Program, RegraDeTransicao, Span,
        State, Stmt, StmtKind, Type, UnaryOp, VERSAO_AST,
    },
    symbol_table::{function_key, FunctionSig, FunctionSignatures, SymbolTable},
};

const UINT256_MAX: &str =
    "115792089237316195423570985008687907853269984665640564039457584007913129639935";

#[derive(Debug, Clone, PartialEq)]
pub struct SemanticError {
    pub origem: Span,
    pub mensagem: String,
}

impl SemanticError {
    fn new(origem: &Span, mensagem: impl Into<String>) -> Self {
        Self {
            origem: origem.clone(),
            mensagem: mensagem.into(),
        }
    }
}

impl fmt::Display for SemanticError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}: {}",
            self.origem.linha, self.origem.coluna, self.mensagem
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModuleKind {
    Library,
    Contract,
}

struct ModuleContext<'a> {
    nome: &'a str,
    kind: ModuleKind,
    imports: &'a HashSet<String>,
    libraries: &'a HashSet<String>,
    function_signatures: &'a FunctionSignatures,
    states: &'a [State],
    policies: &'a [RegraDeTransicao],
}

pub fn verify_program(program: &Program) -> Result<(), Vec<SemanticError>> {
    let mut errors = Vec::new();
    if program.versao_ast != VERSAO_AST {
        errors.push(SemanticError::new(
            &program.origem,
            format!(
                "versão de AST incompatível: esperada {}, recebida {}",
                VERSAO_AST, program.versao_ast
            ),
        ));
    }

    let mut module_names = HashSet::new();
    for library in &program.bibliotecas {
        register_module(
            &library.nome,
            &library.origem,
            &mut module_names,
            &mut errors,
        );
    }
    for contract in &program.contratos {
        register_module(
            &contract.nome,
            &contract.origem,
            &mut module_names,
            &mut errors,
        );
    }

    let function_signatures =
        collect_function_signatures(&program.bibliotecas, &program.contratos, &mut errors);

    let libraries = program
        .bibliotecas
        .iter()
        .map(|library| library.nome.clone())
        .collect::<HashSet<_>>();

    for library in &program.bibliotecas {
        verify_library(library, &function_signatures, &mut errors);
    }
    for contract in &program.contratos {
        verify_contract(contract, &libraries, &function_signatures, &mut errors);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn register_module(
    nome: &str,
    origem: &Span,
    module_names: &mut HashSet<String>,
    errors: &mut Vec<SemanticError>,
) {
    if nome.is_empty() {
        errors.push(SemanticError::new(origem, "módulo deve possuir um nome"));
    }
    if !module_names.insert(nome.to_owned()) {
        errors.push(SemanticError::new(
            origem,
            format!("módulo '{nome}' declarado mais de uma vez"),
        ));
    }
}

fn collect_function_signatures(
    libraries: &[Library],
    contracts: &[Contract],
    errors: &mut Vec<SemanticError>,
) -> FunctionSignatures {
    let mut signatures = HashMap::new();
    for (module, functions) in libraries
        .iter()
        .map(|library| (library.nome.as_str(), &library.funcoes))
        .chain(
            contracts
                .iter()
                .map(|contract| (contract.nome.as_str(), &contract.funcoes)),
        )
    {
        let mut names = HashSet::new();
        for function in functions {
            if function.nome.is_empty() {
                errors.push(SemanticError::new(
                    &function.origem,
                    "função deve possuir um nome",
                ));
            }
            if !names.insert(function.nome.as_str()) {
                errors.push(SemanticError::new(
                    &function.origem,
                    format!(
                        "função '{}' declarada mais de uma vez no módulo '{module}'",
                        function.nome
                    ),
                ));
                continue;
            }
            signatures.insert(
                function_key(module, &function.nome),
                FunctionSig {
                    parametros: function
                        .parametros
                        .iter()
                        .map(|parameter| parameter.tipo.clone())
                        .collect(),
                    retorna: function.retorna.clone(),
                },
            );
        }
    }
    signatures
}

fn verify_library(
    library: &Library,
    signatures: &FunctionSignatures,
    errors: &mut Vec<SemanticError>,
) {
    let imports = HashSet::new();
    let libraries = HashSet::new();
    let symbols = SymbolTable::new();
    let context = ModuleContext {
        nome: &library.nome,
        kind: ModuleKind::Library,
        imports: &imports,
        libraries: &libraries,
        function_signatures: signatures,
        states: &[],
        policies: &[],
    };
    for function in &library.funcoes {
        verify_function(function, &symbols, &context, errors);
    }
}

fn verify_contract(
    contract: &Contract,
    libraries: &HashSet<String>,
    signatures: &FunctionSignatures,
    errors: &mut Vec<SemanticError>,
) {
    let mut imports = HashSet::new();
    for import in &contract.imports {
        if !imports.insert(import.clone()) {
            errors.push(SemanticError::new(
                &contract.origem,
                format!("biblioteca '{import}' importada mais de uma vez"),
            ));
        }
        if !libraries.contains(import) {
            errors.push(SemanticError::new(
                &contract.origem,
                format!("biblioteca '{import}' não foi declarada no programa"),
            ));
        }
    }

    let mut symbols = SymbolTable::new();
    let function_names = contract
        .funcoes
        .iter()
        .map(|function| function.nome.as_str())
        .collect::<HashSet<_>>();
    let context = ModuleContext {
        nome: &contract.nome,
        kind: ModuleKind::Contract,
        imports: &imports,
        libraries,
        function_signatures: signatures,
        states: &contract.estados,
        policies: &contract.regras_de_transicao,
    };
    for variable in &contract.variaveis {
        if function_names.contains(variable.nome.as_str()) {
            errors.push(SemanticError::new(
                &variable.origem,
                format!(
                    "variável '{}' colide com o nome de uma função do contrato",
                    variable.nome
                ),
            ));
        }
        // Inicializadores só enxergam declarações anteriores: sem ciclos nem
        // leituras de valores que ainda não foram inicializados no construtor.
        if contains_call(&variable.inicial) {
            errors.push(SemanticError::new(
                &variable.origem,
                "inicializador de variável de estado não pode chamar funções",
            ));
        } else if let Err(error) =
            check_expr_as(&variable.inicial, &variable.tipo, &symbols, &context)
        {
            errors.push(error);
        }
        if let Err(error) = symbols.insert(&variable.nome, variable.tipo.clone()) {
            errors.push(SemanticError::new(&variable.origem, error.mensagem));
        }
    }

    let mut states = HashSet::new();
    for state in &contract.estados {
        if !states.insert(state.nome.as_str()) {
            errors.push(SemanticError::new(
                &state.origem,
                format!("estado '{}' declarado mais de uma vez", state.nome),
            ));
        }
    }
    let mut destinations = HashSet::new();
    for policy in &contract.regras_de_transicao {
        for state in [&policy.destino, &policy.estado_origem] {
            if !states.contains(state.as_str()) {
                errors.push(SemanticError::new(
                    &policy.origem,
                    format!("estado '{state}' da regra de transição não declarado"),
                ));
            }
        }
        if symbols.lookup_type(&policy.chamador) != Some(&Type::Endereco) {
            errors.push(SemanticError::new(
                &policy.origem,
                format!(
                    "chamador '{}' deve ser uma variável endereco do contrato",
                    policy.chamador
                ),
            ));
        }
        if !destinations.insert(policy.destino.as_str()) {
            errors.push(SemanticError::new(
                &policy.origem,
                format!("mais de uma regra para o destino '{}'", policy.destino),
            ));
        }
        if contract
            .estados
            .first()
            .is_some_and(|s| s.nome == policy.destino)
        {
            errors.push(SemanticError::new(
                &policy.origem,
                format!(
                    "estado '{}' é protegido e não pode ser o estado inicial",
                    policy.destino
                ),
            ));
        }
    }

    for function in &contract.funcoes {
        verify_function(function, &symbols, &context, errors);
    }
}

fn verify_function(
    function: &Function,
    module_symbols: &SymbolTable,
    context: &ModuleContext<'_>,
    errors: &mut Vec<SemanticError>,
) {
    if context.kind == ModuleKind::Library
        && (function.quando.is_some() || function.somente.is_some())
    {
        errors.push(SemanticError::new(
            &function.origem,
            "biblioteca não possui estado nem autorização de contrato",
        ));
    }
    if let Some(state) = &function.quando {
        if !context.states.iter().any(|s| &s.nome == state) {
            errors.push(SemanticError::new(
                &function.origem,
                format!("estado '{state}' não foi declarado"),
            ));
        }
    }
    if let Some(caller) = &function.somente {
        if module_symbols.lookup_type(caller) != Some(&Type::Endereco) {
            errors.push(SemanticError::new(
                &function.origem,
                "'somente' exige uma variável do contrato do tipo endereco",
            ));
        }
    }
    let mut symbols = module_symbols.clone();
    symbols.push_scope();

    for parameter in &function.parametros {
        if let Err(error) = symbols.insert(&parameter.nome, parameter.tipo.clone()) {
            errors.push(SemanticError::new(&parameter.origem, error.mensagem));
        }
    }

    check_block(
        &function.corpo,
        &mut symbols,
        function,
        context,
        false,
        errors,
    );
    if function.retorna.is_some() && !block_returns(&function.corpo) {
        errors.push(SemanticError::new(
            &function.origem,
            format!(
                "função '{}' deve retornar um valor em todos os caminhos",
                function.nome
            ),
        ));
    }
}

fn contains_call(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Chamada { .. } => true,
        ExprKind::Unaria { expr, .. } => contains_call(expr),
        ExprKind::Binaria {
            esquerda, direita, ..
        } => contains_call(esquerda) || contains_call(direita),
        _ => false,
    }
}

fn statement_returns(stmt: &Stmt) -> bool {
    match &stmt.kind {
        StmtKind::Retornar { .. } => true,
        StmtKind::Se {
            entao,
            senao: Some(senao),
            ..
        } => block_returns(entao) && block_returns(senao),
        _ => false,
    }
}

fn block_returns(statements: &[Stmt]) -> bool {
    statements.iter().any(statement_returns)
}

fn check_block(
    statements: &[Stmt],
    symbols: &mut SymbolTable,
    function: &Function,
    context: &ModuleContext<'_>,
    nested_scope: bool,
    errors: &mut Vec<SemanticError>,
) {
    if nested_scope {
        symbols.push_scope();
    }
    let mut terminated = false;
    for statement in statements {
        if terminated {
            errors.push(SemanticError::new(
                &statement.origem,
                "comando inalcançável após retorno em todos os caminhos",
            ));
        }
        if let Err(error) = check_stmt(statement, symbols, function, context, errors) {
            errors.push(error);
        }
        terminated |= statement_returns(statement);
    }
    if nested_scope {
        symbols.pop_scope();
    }
}

fn check_stmt(
    statement: &Stmt,
    symbols: &mut SymbolTable,
    function: &Function,
    context: &ModuleContext<'_>,
    errors: &mut Vec<SemanticError>,
) -> Result<(), SemanticError> {
    match &statement.kind {
        StmtKind::VarLocal {
            nome,
            tipo,
            inicial,
        } => {
            check_expr_as(inicial, tipo, symbols, context)?;
            symbols
                .insert(nome, tipo.clone())
                .map_err(|error| SemanticError::new(&statement.origem, error.mensagem))
        }
        StmtKind::Atribuir { destino, valor } => {
            if symbols.is_global(destino) && context.policies.iter().any(|p| &p.chamador == destino)
            {
                return Err(SemanticError::new(
                    &statement.origem,
                    format!("chamador '{destino}' da regra de transição não pode ser alterado"),
                ));
            }
            let Some(symbol) = symbols.lookup(destino) else {
                return Err(SemanticError::new(
                    &statement.origem,
                    format!("identificador '{destino}' não foi declarado"),
                ));
            };
            let expected = symbol.tipo.clone();
            check_expr_as(valor, &expected, symbols, context).map(|_| ())
        }
        StmtKind::Se {
            condicao,
            entao,
            senao,
        } => {
            if let Err(error) = check_expr_as(condicao, &Type::Logico, symbols, context) {
                errors.push(error);
            }
            check_block(entao, symbols, function, context, true, errors);
            if let Some(senao) = senao {
                check_block(senao, symbols, function, context, true, errors);
            }
            Ok(())
        }
        StmtKind::Enquanto { condicao, corpo } => {
            if let Err(error) = check_expr_as(condicao, &Type::Logico, symbols, context) {
                errors.push(error);
            }
            check_block(corpo, symbols, function, context, true, errors);
            Ok(())
        }
        StmtKind::Exigir { condicao } => {
            check_expr_as(condicao, &Type::Logico, symbols, context)?;
            Ok(())
        }
        StmtKind::Transferir { valor, destino } => {
            if context.kind == ModuleKind::Library {
                return Err(SemanticError::new(
                    &statement.origem,
                    "bibliotecas são puras e não podem transferir valores",
                ));
            }
            check_expr_as(valor, &Type::Numero, symbols, context)?;
            check_expr_as(destino, &Type::Endereco, symbols, context)?;
            Ok(())
        }
        StmtKind::MudarEstado { estado } => {
            if !context.states.iter().any(|s| &s.nome == estado) {
                return Err(SemanticError::new(
                    &statement.origem,
                    format!("estado '{estado}' não foi declarado"),
                ));
            }
            for policy in context.policies.iter().filter(|p| &p.destino == estado) {
                if function.quando.as_ref() != Some(&policy.estado_origem) {
                    errors.push(SemanticError::new(
                        &statement.origem,
                        format!(
                            "transição para '{estado}' exige quando: {}",
                            policy.estado_origem
                        ),
                    ));
                }
                if function.somente.as_ref() != Some(&policy.chamador) {
                    errors.push(SemanticError::new(
                        &statement.origem,
                        format!(
                            "transição para '{estado}' exige somente: {}",
                            policy.chamador
                        ),
                    ));
                }
            }
            Ok(())
        }
        StmtKind::Retornar { valor } => match (&function.retorna, valor) {
            (Some(expected), Some(value)) => {
                check_expr_as(value, expected, symbols, context)?;
                Ok(())
            }
            (Some(_), None) => Err(SemanticError::new(
                &statement.origem,
                format!("função '{}' exige um valor de retorno", function.nome),
            )),
            (None, Some(_)) => Err(SemanticError::new(
                &statement.origem,
                format!(
                    "função '{}' não declara tipo de retorno e não pode retornar valor",
                    function.nome
                ),
            )),
            (None, None) => Ok(()),
        },
        StmtKind::ExprStmt { expr } => match expr.kind {
            ExprKind::Chamada { .. } => check_call(expr, symbols, context).map(|_| ()),
            _ => Err(SemanticError::new(
                &statement.origem,
                "uma expressão isolada como comando deve ser uma chamada de função",
            )),
        },
    }
}

fn check_expr_as(
    expression: &Expr,
    expected: &Type,
    symbols: &SymbolTable,
    context: &ModuleContext<'_>,
) -> Result<Type, SemanticError> {
    if let (Type::Endereco, ExprKind::Texto(text)) = (expected, &expression.kind) {
        if !is_address_literal(text) {
            return Err(SemanticError::new(
                &expression.origem,
                format!("literal de endereço inválido: '{text}'"),
            ));
        }
        return Ok(Type::Endereco);
    }

    let actual = check_expr(expression, symbols, context)?;
    if &actual != expected {
        return Err(type_mismatch(&expression.origem, expected, &actual));
    }
    Ok(actual)
}

fn check_expr(
    expression: &Expr,
    symbols: &SymbolTable,
    context: &ModuleContext<'_>,
) -> Result<Type, SemanticError> {
    match &expression.kind {
        ExprKind::Numero(value) => {
            if !fits_uint256(value) {
                return Err(SemanticError::new(
                    &expression.origem,
                    format!("literal numérico '{value}' excede o limite de uint256"),
                ));
            }
            Ok(Type::Numero)
        }
        ExprKind::Texto(_) => Ok(Type::Texto),
        ExprKind::Logico(_) => Ok(Type::Logico),
        ExprKind::Identificador(name) => symbols.lookup_type(name).cloned().ok_or_else(|| {
            SemanticError::new(
                &expression.origem,
                format!("identificador '{name}' não foi declarado"),
            )
        }),
        ExprKind::Unaria { op, expr } => {
            let expected =
                match op {
                    UnaryOp::Neg => return Err(SemanticError::new(
                        &expression.origem,
                        "negação numérica não é permitida: numero representa uint256 não negativo",
                    )),
                    UnaryOp::Nao => Type::Logico,
                };
            check_expr_as(expr, &expected, symbols, context)?;
            Ok(expected)
        }
        ExprKind::Binaria {
            esquerda,
            op,
            direita,
        } => match op {
            BinaryOp::Soma | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                let left = check_expr(esquerda, symbols, context)?;
                let right = check_expr(direita, symbols, context)?;
                require_type_pair(&expression.origem, Type::Numero, &left, &right)?;
                Ok(Type::Numero)
            }
            BinaryOp::E | BinaryOp::Ou => {
                let left = check_expr(esquerda, symbols, context)?;
                let right = check_expr(direita, symbols, context)?;
                require_type_pair(&expression.origem, Type::Logico, &left, &right)?;
                Ok(Type::Logico)
            }
            BinaryOp::Menor | BinaryOp::MenorIgual | BinaryOp::Maior | BinaryOp::MaiorIgual => {
                let left = check_expr(esquerda, symbols, context)?;
                let right = check_expr(direita, symbols, context)?;
                require_type_pair(&expression.origem, Type::Numero, &left, &right)?;
                Ok(Type::Logico)
            }
            BinaryOp::Igual | BinaryOp::Diferente => {
                let left = check_expr(esquerda, symbols, context)?;
                let right = check_expr(direita, symbols, context)?;
                let (left, right) = match (&left, &right) {
                    (Type::Texto, Type::Endereco) => (
                        check_expr_as(esquerda, &Type::Endereco, symbols, context)?,
                        right,
                    ),
                    (Type::Endereco, Type::Texto) => (
                        left,
                        check_expr_as(direita, &Type::Endereco, symbols, context)?,
                    ),
                    _ => (left, right),
                };
                if left != right {
                    return Err(SemanticError::new(
                        &expression.origem,
                        format!(
                            "comparação exige operandos do mesmo tipo; recebeu {} e {}",
                            type_name(&left),
                            type_name(&right)
                        ),
                    ));
                }
                if left == Type::Texto {
                    return Err(SemanticError::new(
                        &expression.origem,
                        "comparação direta de texto não é suportada pelo backend Solidity",
                    ));
                }
                Ok(Type::Logico)
            }
        },
        ExprKind::Chamada { .. } => check_call(expression, symbols, context)?.ok_or_else(|| {
            SemanticError::new(
                &expression.origem,
                "função sem retorno não pode ser usada como expressão",
            )
        }),
    }
}

fn check_call(
    expression: &Expr,
    symbols: &SymbolTable,
    context: &ModuleContext<'_>,
) -> Result<Option<Type>, SemanticError> {
    let ExprKind::Chamada {
        modulo,
        funcao,
        args,
    } = &expression.kind
    else {
        return Err(SemanticError::new(
            &expression.origem,
            "nó de chamada esperado",
        ));
    };

    let target_module = if let Some(module) = modulo {
        if context.kind != ModuleKind::Contract
            || !context.libraries.contains(module)
            || !context.imports.contains(module)
        {
            return Err(SemanticError::new(
                &expression.origem,
                format!("módulo '{module}' não foi importado neste escopo"),
            ));
        }
        module.as_str()
    } else {
        context.nome
    };
    let key = function_key(target_module, funcao);
    let Some(signature) = context.function_signatures.get(&key) else {
        return Err(SemanticError::new(
            &expression.origem,
            format!("função '{key}' não foi declarada"),
        ));
    };

    if args.len() != signature.parametros.len() {
        return Err(SemanticError::new(
            &expression.origem,
            format!(
                "função '{key}' espera {} argumento(s), recebeu {}",
                signature.parametros.len(),
                args.len()
            ),
        ));
    }
    for (argument, expected) in args.iter().zip(&signature.parametros) {
        check_expr_as(argument, expected, symbols, context)?;
    }
    Ok(signature.retorna.clone())
}

fn require_type_pair(
    span: &Span,
    expected: Type,
    left: &Type,
    right: &Type,
) -> Result<(), SemanticError> {
    if left != &expected || right != &expected {
        return Err(SemanticError::new(
            span,
            format!(
                "operador exige operandos do tipo {}; recebeu {} e {}",
                type_name(&expected),
                type_name(left),
                type_name(right)
            ),
        ));
    }
    Ok(())
}

fn type_mismatch(span: &Span, expected: &Type, actual: &Type) -> SemanticError {
    SemanticError::new(
        span,
        format!(
            "tipo incompatível: esperado {}, recebido {}",
            type_name(expected),
            type_name(actual)
        ),
    )
}

fn type_name(ty: &Type) -> &'static str {
    match ty {
        Type::Numero => "numero",
        Type::Texto => "texto",
        Type::Logico => "logico",
        Type::Endereco => "endereco",
    }
}

fn fits_uint256(value: &str) -> bool {
    if value.is_empty()
        || !value.bytes().all(|c| c.is_ascii_digit())
        || (value.len() > 1 && value.starts_with('0'))
    {
        return false;
    }
    let normalized = value.trim_start_matches('0');
    let normalized = if normalized.is_empty() {
        "0"
    } else {
        normalized
    };
    normalized.len() < UINT256_MAX.len()
        || (normalized.len() == UINT256_MAX.len() && normalized <= UINT256_MAX)
}

fn is_address_literal(text: &str) -> bool {
    text.len() == 42
        && text.starts_with("0x")
        && text[2..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}
