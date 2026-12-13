//! Nomes gerados não compartilham o espaço de nomes do programa-fonte.

/// Codifica nomes de forma injetiva: `_` dobra e bytes não alfanuméricos viram hex.
pub fn encode(name: &str) -> String {
    let mut encoded = String::new();
    for byte in name.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => encoded.push(byte as char),
            b'_' => encoded.push_str("__"),
            _ => encoded.push_str(&format!("_x{byte:02x}_")),
        }
    }
    encoded
}

pub fn contract(name: &str) -> String {
    format!("CS_Contract_{}", encode(name))
}

pub fn library(name: &str) -> String {
    format!("CS_Library_{}", encode(name))
}

pub fn function(name: &str) -> String {
    format!("cs_fn_{}", encode(name))
}

pub fn implementation(name: &str) -> String {
    format!("cs_body_{}", encode(name))
}

pub fn symbol(id: u32) -> String {
    format!("cs_v{id}")
}

pub fn state(name: &str) -> String {
    format!("cs_state_{}", encode(name))
}
