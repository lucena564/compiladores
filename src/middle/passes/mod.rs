//! Passes isolados da IR v3.
pub mod cei;
pub mod errors;
pub mod reentrancy;
pub mod state_machine;
use super::{ir::ProgramIR, Diagnostico};
pub const TIPAGEM: &str = "tipagem";
pub const MAQUINA_DE_ESTADOS: &str = "maquina_de_estados";
pub const CHECKS_EFFECTS_INTERACTIONS: &str = "checks_effects_interactions";
pub const REENTRANCIA: &str = "reentrancia";
pub const TRATAMENTO_DE_ERROS: &str = "tratamento_de_erros";
pub type Passe = fn(ProgramIR, &mut Vec<Diagnostico>) -> ProgramIR;
pub const PIPELINE: [(&str, Passe); 4] = [
    (MAQUINA_DE_ESTADOS, state_machine::run),
    (CHECKS_EFFECTS_INTERACTIONS, cei::run),
    (REENTRANCIA, reentrancy::run),
    (TRATAMENTO_DE_ERROS, errors::run),
];
