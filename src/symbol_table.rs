use std::collections::HashMap;

use crate::ast::Type;

#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    pub tipo: Type,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionSig {
    pub parametros: Vec<Type>,
    pub retorna: Option<Type>,
}

pub type FunctionSignatures = HashMap<String, FunctionSig>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolError {
    pub nome: String,
    pub mensagem: String,
}

#[derive(Debug, Clone)]
pub struct SymbolTable {
    scopes: Vec<HashMap<String, Symbol>>,
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    /// Fecha o escopo atual. O escopo raiz não pode ser removido.
    pub fn pop_scope(&mut self) -> bool {
        if self.scopes.len() <= 1 {
            return false;
        }
        self.scopes.pop();
        true
    }

    /// Declara no escopo atual; um nome pode ser sombreado em escopo interno.
    pub fn insert(&mut self, nome: &str, tipo: Type) -> Result<(), SymbolError> {
        let scope = self
            .scopes
            .last_mut()
            .expect("a tabela sempre mantém um escopo raiz");
        if scope.contains_key(nome) {
            return Err(SymbolError {
                nome: nome.to_owned(),
                mensagem: format!("'{nome}' já foi declarado neste escopo"),
            });
        }
        scope.insert(nome.to_owned(), Symbol { tipo });
        Ok(())
    }

    pub fn lookup(&self, nome: &str) -> Option<&Symbol> {
        self.scopes.iter().rev().find_map(|scope| scope.get(nome))
    }

    pub fn lookup_type(&self, nome: &str) -> Option<&Type> {
        self.lookup(nome).map(|symbol| &symbol.tipo)
    }

    pub fn contains_in_current_scope(&self, nome: &str) -> bool {
        self.scopes
            .last()
            .is_some_and(|scope| scope.contains_key(nome))
    }

    pub fn scope_depth(&self) -> usize {
        self.scopes.len()
    }

    /// Distingue uma escrita persistente de uma variável local que sombreia o nome.
    pub fn is_global(&self, nome: &str) -> bool {
        self.scopes
            .iter()
            .enumerate()
            .rev()
            .find(|(_, scope)| scope.contains_key(nome))
            .is_some_and(|(index, _)| index == 0)
    }
}

pub fn function_key(module: &str, function: &str) -> String {
    format!("{module}.{function}")
}
