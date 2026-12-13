use crate::ast::Type;

/// Tipo de storage ou valor simples no Solidity 0.8.20.
pub fn solidity_type(kind: &Type) -> &'static str {
    match kind {
        Type::Numero => "uint256",
        Type::Texto => "string",
        Type::Logico => "bool",
        Type::Endereco => "address",
    }
}

/// Textos são tipos de referência e precisam de localização em parâmetros/locais.
pub fn memory_type(kind: &Type) -> String {
    if *kind == Type::Texto {
        "string memory".into()
    } else {
        solidity_type(kind).into()
    }
}

/// Uma string Solidity ASCII com escapes de bytes preserva qualquer texto UTF-8.
pub fn string_literal(value: &str) -> String {
    let mut result = String::from("\"");
    for byte in value.bytes() {
        match byte {
            b'\"' => result.push_str("\\\""),
            b'\\' => result.push_str("\\\\"),
            b'\n' => result.push_str("\\n"),
            b'\r' => result.push_str("\\r"),
            b'\t' => result.push_str("\\t"),
            0x20..=0x7e => result.push(byte as char),
            _ => result.push_str(&format!("\\x{byte:02x}")),
        }
    }
    result.push('"');
    result
}
