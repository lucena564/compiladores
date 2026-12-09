use std::{env, fs, process::ExitCode};

const USO: &str =
    "Uso: contrato-simples <arquivo.contrato>\nA saída é a AST v3 em JSON. O modo --ir ainda não está disponível.";

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let path = match args.as_slice() {
        [path] if !path.starts_with("--") => path,
        [flag, _] if flag == "--ir" => {
            return Err(
                "o modo --ir está indisponível: o middle-end legado ainda depende da AST v2".into(),
            )
        }
        _ => return Err(USO.into()),
    };
    let source = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let ast = contrato_simples::parse(&source).map_err(|e| format!("{path}: {e}"))?;
    contrato_simples::verify::verify_program(&ast).map_err(|diagnosticos| {
        diagnosticos
            .iter()
            .map(|diagnostico| format!("{path}: {diagnostico}"))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let json = serde_json::to_string_pretty(&ast);
    println!("{}", json.map_err(|e| e.to_string())?);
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
