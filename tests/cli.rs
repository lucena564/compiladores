use std::{
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);

struct SourceFile(PathBuf);

impl SourceFile {
    fn new(source: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "contrato-cli-{}-{}.contrato",
            std::process::id(),
            NEXT_FILE.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::write(&path, source).unwrap();
        Self(path)
    }
}

impl Drop for SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_contrato-simples"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn help_succeeds_and_unknown_options_fail_without_program_output() {
    let help = run(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--sol"));
    for args in [
        &[][..],
        &["--desconhecido"][..],
        &["--ir"][..],
        &["--sol", "--ir"][..],
    ] {
        let output = run(args);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Uso:"));
    }
}

#[test]
fn every_current_example_supports_ast_ir_and_solidity_modes() {
    for file in [
        "contador",
        "cadastro",
        "exemplo",
        "cofre",
        "entrega_parcial",
        "cofre_avancado",
    ] {
        let path = format!("{}/examples/{file}.contrato", env!("CARGO_MANIFEST_DIR"));
        for mode in [None, Some("--ir"), Some("--sol")] {
            let output = match mode {
                None => run(&[&path]),
                Some(flag) => run(&[flag, &path]),
            };
            assert!(
                output.status.success(),
                "{file} {mode:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            if mode == Some("--sol") {
                assert!(String::from_utf8_lossy(&output.stdout).contains("pragma solidity 0.8.20;"));
            } else {
                let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
                assert!(json[if mode.is_some() {
                    "versao_ir"
                } else {
                    "versao_ast"
                }]
                .is_number());
            }
        }
    }
}

#[test]
fn invalid_syntax_and_types_never_emit_partial_output_in_any_mode() {
    for source in ["contrato {", "contrato C { funcao f() { exigir 1; } }"] {
        let file = SourceFile::new(source);
        let path = file.0.to_str().unwrap();
        for args in [vec![path], vec!["--ir", path], vec!["--sol", path]] {
            let output = run(&args);
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
            assert!(!output.stderr.is_empty());
        }
    }
}

#[test]
fn security_examples_fail_in_middle_end_and_solidity_modes() {
    for (file, expected) in [
        ("reentrancia", "checks_effects_interactions"),
        ("estado_inalcancavel", "maquina_de_estados"),
    ] {
        let path = format!(
            "{}/examples/invalidos/{file}.contrato",
            env!("CARGO_MANIFEST_DIR")
        );
        // A AST é saída de front-end: análise de segurança só em --ir/--sol.
        assert!(run(&[&path]).status.success());
        for mode in ["--ir", "--sol"] {
            let output = run(&[mode, &path]);
            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
            assert!(String::from_utf8_lossy(&output.stderr).contains(expected));
        }
    }
}
