//! Geração determinística de fonte Solidity a partir da IR final validada.
//! O gerador não executa transações nem produz ABI/bytecode.

mod errors;
mod names;
mod types;

use std::fmt;

use crate::{
    ast::{BinaryOp, Span, Type, UnaryOp},
    middle::{
        ir::{
            BibliotecaIR, ContratoIR, ExprIR, ExprKindIR, FuncaoIR, Instrucao, Mutabilidade,
            Operacao, ProgramIR, TipoErro,
        },
        validate,
    },
};

/// Erro da fronteira de emissão, sempre associado ao trecho do programa-fonte.
#[derive(Debug, Clone, PartialEq)]
pub struct BackendError {
    pub origem: Span,
    pub mensagem: String,
}

impl BackendError {
    fn new(origem: &Span, mensagem: impl Into<String>) -> Self {
        Self {
            origem: origem.clone(),
            mensagem: mensagem.into(),
        }
    }
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "erro [solidity] {}:{}: {}",
            self.origem.linha, self.origem.coluna, self.mensagem
        )
    }
}

/// Valida novamente a IR e emite um único arquivo com bibliotecas e contratos.
/// Em caso de falha, nenhuma fonte parcial é devolvida.
pub fn emit(program: &ProgramIR) -> Result<String, Vec<BackendError>> {
    validate::validate(program).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| {
                BackendError::new(
                    &error.origem,
                    format!("IR inválida para emissão: {}", error.mensagem),
                )
            })
            .collect::<Vec<_>>()
    })?;
    let expected = [
        "tipagem",
        "maquina_de_estados",
        "checks_effects_interactions",
        "reentrancia",
        "tratamento_de_erros",
    ];
    if !program
        .passes_aplicados
        .iter()
        .map(String::as_str)
        .eq(expected)
    {
        return Err(vec![BackendError::new(
            &program.origem,
            "a emissão exige a IR final, com todos os passes aplicados em ordem",
        )]);
    }
    let mut emitter = Emitter::default();
    emitter.line("// SPDX-License-Identifier: MIT");
    emitter.line("pragma solidity 0.8.20;");
    emitter.line("");
    for library in &program.bibliotecas {
        emitter.library(library).map_err(|error| vec![error])?;
    }
    for contract in &program.contratos {
        emitter.contract(contract).map_err(|error| vec![error])?;
    }
    Ok(emitter.output)
}

#[derive(Default)]
struct Emitter {
    output: String,
    indent: usize,
    transfer_id: u32,
    transition_policies: Vec<(String, String, u32)>,
}

impl Emitter {
    /// Escreve uma linha com quatro espaços por nível de indentação.
    fn line(&mut self, text: &str) {
        if !text.is_empty() {
            self.output.push_str(&"    ".repeat(self.indent));
            self.output.push_str(text);
        }
        self.output.push('\n');
    }

    fn library(&mut self, library: &BibliotecaIR) -> Result<(), BackendError> {
        self.transition_policies.clear();
        self.line(&format!("library {} {{", names::library(&library.nome)));
        self.indent += 1;
        let mut used_errors = Vec::new();
        for function in &library.funcoes {
            collect_errors(&function.instrucoes, &mut used_errors);
        }
        for error in used_errors {
            self.line(errors::declaration(error));
        }
        for function in &library.funcoes {
            self.implementation(function, &library.nome)?;
        }
        self.indent -= 1;
        self.line("}");
        self.line("");
        Ok(())
    }

    fn contract(&mut self, contract: &ContratoIR) -> Result<(), BackendError> {
        if contract.estados.len() > 256 {
            return Err(BackendError::new(
                &contract.origem,
                "Solidity aceita no máximo 256 membros em um enum de estados",
            ));
        }
        self.transition_policies = contract
            .regras_de_transicao
            .iter()
            .map(|rule| {
                (
                    rule.destino.clone(),
                    rule.estado_origem.clone(),
                    rule.chamador,
                )
            })
            .collect();
        self.line(&format!("contract {} {{", names::contract(&contract.nome)));
        self.indent += 1;
        for error in &contract.erros {
            self.line(errors::declaration(*error));
        }
        if !contract.estados.is_empty() {
            let states = contract
                .estados
                .iter()
                .map(|state| names::state(&state.nome))
                .collect::<Vec<_>>()
                .join(", ");
            self.line(&format!("enum CS_State {{ {states} }}"));
            self.line("CS_State private cs_current_state;");
        }
        for variable in &contract.variaveis {
            self.line(&format!(
                "{} private {};",
                types::solidity_type(&variable.tipo),
                names::symbol(variable.id)
            ));
        }
        if contract.trava_reentrancia {
            self.line("bool private cs_locked;");
            self.line("");
            self.line("modifier cs_non_reentrant() {");
            self.indent += 1;
            self.line("if (cs_locked) revert CS_ChamadaReentrante();");
            self.line("cs_locked = true;");
            self.line("_;");
            self.line("cs_locked = false;");
            self.indent -= 1;
            self.line("}");
            self.line("");
            self.line("receive() external payable {");
            self.indent += 1;
            self.line("if (cs_locked) revert CS_ChamadaReentrante();");
            self.indent -= 1;
            self.line("}");
        }
        if !contract.variaveis.is_empty() || !contract.estados.is_empty() {
            self.line("");
            self.line("constructor() {");
            self.indent += 1;
            if let Some(initial) = contract.estados.first() {
                self.line(&format!(
                    "cs_current_state = CS_State.{};",
                    names::state(&initial.nome)
                ));
            }
            for variable in &contract.variaveis {
                let initial = expression(&variable.inicial, &contract.nome)?;
                self.line(&format!("{} = {initial};", names::symbol(variable.id)));
            }
            self.indent -= 1;
            self.line("}");
        }
        for function in &contract.funcoes {
            self.wrapper(function, contract.trava_reentrancia);
            self.implementation(function, &contract.nome)?;
        }
        self.indent -= 1;
        self.line("}");
        self.line("");
        Ok(())
    }

    /// A entrada pública recebe a proteção; chamadas internas usam o corpo sem
    /// adquirir novamente a mesma trava, preservando composição e recursão.
    fn wrapper(&mut self, function: &FuncaoIR, locked: bool) {
        let modifier = match (function.mutabilidade, locked) {
            (Mutabilidade::Escrita, true) => " cs_non_reentrant",
            (Mutabilidade::Pura, false) => " pure",
            (Mutabilidade::Pura | Mutabilidade::Leitura, _) => " view",
            _ => "",
        };
        self.line("");
        self.line(&format!(
            "function {}({}) public{modifier}{} {{",
            names::function(&function.nome),
            parameters(function),
            return_type(function)
        ));
        self.indent += 1;
        if locked && function.mutabilidade != Mutabilidade::Escrita {
            self.line("if (cs_locked) revert CS_ChamadaReentrante();");
        }
        let arguments = function
            .parametros
            .iter()
            .map(|parameter| names::symbol(parameter.id))
            .collect::<Vec<_>>()
            .join(", ");
        let call = format!("{}({arguments})", names::implementation(&function.nome));
        if function.retorna.is_some() {
            self.line(&format!("return {call};"));
        } else {
            self.line(&format!("{call};"));
        }
        self.indent -= 1;
        self.line("}");
    }

    fn implementation(&mut self, function: &FuncaoIR, module: &str) -> Result<(), BackendError> {
        let modifier = match function.mutabilidade {
            Mutabilidade::Pura => " pure",
            Mutabilidade::Leitura => " view",
            Mutabilidade::Escrita => "",
        };
        self.line("");
        self.line(&format!(
            "function {}({}) internal{modifier}{} {{",
            names::implementation(&function.nome),
            parameters(function),
            return_type(function)
        ));
        self.indent += 1;
        self.instructions(&function.instrucoes, module)?;
        self.indent -= 1;
        self.line("}");
        Ok(())
    }

    /// Traduz recursivamente todos os blocos; nenhum nó desconhecido é ignorado.
    fn instructions(
        &mut self,
        instructions: &[Instrucao],
        module: &str,
    ) -> Result<(), BackendError> {
        for instruction in instructions {
            match &instruction.operacao {
                Operacao::Declarar {
                    simbolo,
                    tipo,
                    inicial,
                    ..
                } => {
                    let value = expression(inicial, module)?;
                    self.line(&format!(
                        "{} {} = {value};",
                        types::memory_type(tipo),
                        names::symbol(*simbolo)
                    ));
                }
                Operacao::Atribuir { destino, valor } => {
                    let value = expression(valor, module)?;
                    self.line(&format!("{} = {value};", names::symbol(*destino)));
                }
                Operacao::Se {
                    condicao,
                    entao,
                    senao,
                } => {
                    let condition = expression(condicao, module)?;
                    self.line(&format!("if ({condition}) {{"));
                    self.indent += 1;
                    self.instructions(entao, module)?;
                    self.indent -= 1;
                    if senao.is_empty() {
                        self.line("}");
                    } else {
                        self.line("} else {");
                        self.indent += 1;
                        self.instructions(senao, module)?;
                        self.indent -= 1;
                        self.line("}");
                    }
                }
                Operacao::Enquanto { condicao, corpo } => {
                    let condition = expression(condicao, module)?;
                    self.line(&format!("while ({condition}) {{"));
                    self.indent += 1;
                    self.instructions(corpo, module)?;
                    self.indent -= 1;
                    self.line("}");
                }
                Operacao::Exigir { condicao } => {
                    let condition = expression(condicao, module)?;
                    let code = instruction
                        .erro
                        .ok_or_else(|| {
                            BackendError::new(
                                &instruction.origem,
                                "verificação sem erro associado na IR final",
                            )
                        })?
                        .codigo;
                    self.line(&format!(
                        "if (!({condition})) revert CS_CondicaoNaoAtendida({code});"
                    ));
                }
                Operacao::Transferir { valor, destino } => self.transfer(valor, destino, module)?,
                Operacao::Retornar { valor } => match valor {
                    Some(value) => {
                        let value = expression(value, module)?;
                        self.line(&format!("return {value};"));
                    }
                    None => self.line("return;"),
                },
                Operacao::Chamar { expr } => {
                    let call = expression(expr, module)?;
                    self.line(&format!("{call};"));
                }
                Operacao::MudarEstado { estado } => {
                    // Uma chamada interna anterior pode alterar o estado depois
                    // da guarda de entrada: a política vale no ponto da mudança.
                    let policies = self
                        .transition_policies
                        .iter()
                        .filter(|(destination, _, _)| destination == estado)
                        .cloned()
                        .collect::<Vec<_>>();
                    for (_, origin, caller) in policies {
                        let origin = names::state(&origin);
                        let caller = names::symbol(caller);
                        self.line(&format!("if (cs_current_state != CS_State.{origin}) revert CS_EstadoInvalido(uint256(CS_State.{origin}), uint256(cs_current_state));"));
                        self.line(&format!("if (msg.sender != {caller}) revert CS_ChamadorNaoAutorizado({caller}, msg.sender);"));
                    }
                    self.line(&format!(
                        "cs_current_state = CS_State.{};",
                        names::state(estado)
                    ));
                }
                Operacao::ExigirEstado { estado } => {
                    let state = names::state(estado);
                    self.line(&format!("if (cs_current_state != CS_State.{state}) revert CS_EstadoInvalido(uint256(CS_State.{state}), uint256(cs_current_state));"));
                }
                Operacao::ExigirChamador { simbolo } => {
                    let caller = names::symbol(*simbolo);
                    self.line(&format!("if (msg.sender != {caller}) revert CS_ChamadorNaoAutorizado({caller}, msg.sender);"));
                }
            }
        }
        Ok(())
    }

    /// Avalia valor/destino uma única vez, verifica Ether real e preserva falha
    /// observável da chamada; a variável contábil `saldo` não substitui este check.
    fn transfer(
        &mut self,
        value: &ExprIR,
        destination: &ExprIR,
        module: &str,
    ) -> Result<(), BackendError> {
        let value = expression(value, module)?;
        let destination = expression(destination, module)?;
        let id = self.transfer_id;
        self.transfer_id += 1;
        self.line("{");
        self.indent += 1;
        self.line(&format!("uint256 cs_amount{id} = {value};"));
        self.line(&format!("address cs_destination{id} = {destination};"));
        self.line(&format!("if (address(this).balance < cs_amount{id}) revert CS_SaldoInsuficiente(address(this).balance, cs_amount{id});"));
        self.line(&format!("(bool cs_success{id}, ) = payable(cs_destination{id}).call{{value: cs_amount{id}}}(\"\");"));
        self.line(&format!("if (!cs_success{id}) revert CS_TransferenciaFalhou(cs_destination{id}, cs_amount{id});"));
        self.indent -= 1;
        self.line("}");
        Ok(())
    }
}

fn parameters(function: &FuncaoIR) -> String {
    function
        .parametros
        .iter()
        .map(|parameter| {
            format!(
                "{} {}",
                types::memory_type(&parameter.tipo),
                names::symbol(parameter.id)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn return_type(function: &FuncaoIR) -> String {
    function
        .retorna
        .as_ref()
        .map(|kind| format!(" returns ({})", types::memory_type(kind)))
        .unwrap_or_default()
}

/// Parênteses preservam agrupamento; literais uint256 evitam que Solidity use
/// divisão racional de constantes em uma expressão que a origem define inteira.
fn expression(expr: &ExprIR, module: &str) -> Result<String, BackendError> {
    Ok(match &expr.kind {
        ExprKindIR::Numero(value) => {
            if value.is_empty()
                || !value.bytes().all(|byte| byte.is_ascii_digit())
                || (value.len() > 1 && value.starts_with('0'))
            {
                return Err(BackendError::new(
                    &expr.origem,
                    "literal numérico deve ser decimal canônico, sem zeros à esquerda",
                ));
            }
            format!("uint256({value})")
        }
        ExprKindIR::Texto(value) if expr.tipo == Some(Type::Endereco) => {
            if value.len() != 42
                || !value.starts_with("0x")
                || !value[2..].bytes().all(|byte| byte.is_ascii_hexdigit())
            {
                return Err(BackendError::new(
                    &expr.origem,
                    "literal de endereço inválido na IR",
                ));
            }
            format!("address(bytes20(hex\"{}\"))", &value[2..])
        }
        ExprKindIR::Texto(value) => types::string_literal(value),
        ExprKindIR::Logico(value) => value.to_string(),
        ExprKindIR::Referencia { simbolo } => names::symbol(*simbolo),
        ExprKindIR::Unaria {
            op: UnaryOp::Nao,
            expr,
        } => format!("(!{})", expression(expr, module)?),
        ExprKindIR::Unaria {
            op: UnaryOp::Neg, ..
        } => {
            return Err(BackendError::new(
                &expr.origem,
                "negação numérica não pode ser traduzida para numero/uint256",
            ))
        }
        ExprKindIR::Binaria {
            esquerda,
            op,
            direita,
        } => {
            let left = expression(esquerda, module)?;
            let right = expression(direita, module)?;
            format!("({left} {} {right})", operator(*op))
        }
        ExprKindIR::Chamada {
            modulo,
            funcao,
            args,
        } => {
            let args = args
                .iter()
                .map(|arg| expression(arg, module))
                .collect::<Result<Vec<_>, _>>()?
                .join(", ");
            let function = names::implementation(funcao);
            if modulo == module {
                format!("{function}({args})")
            } else {
                format!("{}.{function}({args})", names::library(modulo))
            }
        }
    })
}

fn operator(operator: BinaryOp) -> &'static str {
    match operator {
        BinaryOp::Soma => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Igual => "==",
        BinaryOp::Diferente => "!=",
        BinaryOp::Menor => "<",
        BinaryOp::MenorIgual => "<=",
        BinaryOp::Maior => ">",
        BinaryOp::MaiorIgual => ">=",
        BinaryOp::E => "&&",
        BinaryOp::Ou => "||",
    }
}

/// Bibliotecas não têm catálogo próprio na IR: deriva-se o catálogo dos seus
/// pontos de reversão, na ordem em que aparecem no corpo.
fn collect_errors(instructions: &[Instrucao], errors: &mut Vec<TipoErro>) {
    for instruction in instructions {
        if let Some(error) = instruction.erro {
            if !errors.contains(&error.tipo) {
                errors.push(error.tipo);
            }
        }
        match &instruction.operacao {
            Operacao::Transferir { .. } => {
                for error in [TipoErro::SaldoInsuficiente, TipoErro::TransferenciaFalhou] {
                    if !errors.contains(&error) {
                        errors.push(error);
                    }
                }
            }
            Operacao::Se { entao, senao, .. } => {
                collect_errors(entao, errors);
                collect_errors(senao, errors);
            }
            Operacao::Enquanto { corpo, .. } => collect_errors(corpo, errors),
            _ => {}
        }
    }
}
