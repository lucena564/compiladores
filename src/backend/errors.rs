use crate::middle::ir::TipoErro;

/// As assinaturas são o contrato entre os pontos de falha e o catálogo da IR.
pub fn declaration(error: TipoErro) -> &'static str {
    match error {
        TipoErro::EstadoInvalido => "error CS_EstadoInvalido(uint256 esperado, uint256 atual);",
        TipoErro::ChamadorNaoAutorizado => {
            "error CS_ChamadorNaoAutorizado(address esperado, address atual);"
        }
        TipoErro::CondicaoNaoAtendida => "error CS_CondicaoNaoAtendida(uint256 codigo);",
        TipoErro::SaldoInsuficiente => {
            "error CS_SaldoInsuficiente(uint256 disponivel, uint256 necessario);"
        }
        TipoErro::TransferenciaFalhou => {
            "error CS_TransferenciaFalhou(address destino, uint256 valor);"
        }
        TipoErro::ChamadaReentrante => "error CS_ChamadaReentrante();",
    }
}
