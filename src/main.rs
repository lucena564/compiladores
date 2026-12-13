use std::{env, fs, process::ExitCode};

const USO: &str = "Uso: contrato-simples [--ir | --sol] <arquivo.contrato>\n\
Sem opção: AST v3 validada semanticamente em JSON.\n\
--ir: IR v2 após os passes do middle-end, em JSON.\n\
--sol: código Solidity 0.8.20 após análise completa.\n\
A saída vai para stdout; diagnósticos vão para stderr.";

#[derive(Clone, Copy)]
enum Mode {
    Ast,
    Ir,
    Solidity,
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let (mode, path) = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USO}");
            return Ok(());
        }
        [path] if !path.starts_with('-') => (Mode::Ast, path),
        [flag, path] if flag == "--ir" && !path.starts_with('-') => (Mode::Ir, path),
        [flag, path] if flag == "--sol" && !path.starts_with('-') => (Mode::Solidity, path),
        _ => return Err(USO.into()),
    };
    let source = fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let program = contrato_simples::parse(&source).map_err(|error| format!("{path}: {error}"))?;
    let output = match mode {
        Mode::Ast => {
            contrato_simples::verify::verify_program(&program).map_err(|errors| {
                errors
                    .iter()
                    .map(|error| format!("{path}: {error}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            })?;
            serde_json::to_string_pretty(&program).map_err(|error| error.to_string())?
        }
        Mode::Ir | Mode::Solidity => {
            let analysis = contrato_simples::middle::analyze(&program).map_err(|errors| {
                errors
                    .iter()
                    .map(|error| format!("{path}: {error}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            })?;
            for warning in &analysis.avisos {
                eprintln!("{path}: {warning}");
            }
            match mode {
                Mode::Ir => {
                    serde_json::to_string_pretty(&analysis.ir).map_err(|error| error.to_string())?
                }
                Mode::Solidity => {
                    contrato_simples::backend::emit(&analysis.ir).map_err(|errors| {
                        errors
                            .iter()
                            .map(|error| format!("{path}: {error}"))
                            .collect::<Vec<_>>()
                            .join("\n")
                    })?
                }
                Mode::Ast => unreachable!("modo AST tratado separadamente"),
            }
        }
    };
    println!("{output}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
