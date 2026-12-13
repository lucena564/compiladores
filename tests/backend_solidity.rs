use contrato_simples::{backend, middle, parse};

fn generated(source: &str) -> String {
    let program = parse(source).expect("a entrada do teste deve ter sintaxe válida");
    let analysis = middle::analyze(&program).expect("a entrada deve passar pelo middle-end");
    backend::emit(&analysis.ir).expect("a IR final deve ser emitível")
}

#[test]
fn emits_deterministic_solidity_from_final_ir() {
    let source = include_str!("../examples/contador.contrato");
    let first = generated(source);
    assert_eq!(first, generated(source));
    assert!(first.starts_with("// SPDX-License-Identifier: MIT\npragma solidity 0.8.20;\n"));
    assert!(first.contains("contract CS_Contract_Contador {"));
    assert!(first.contains("constructor() {"));
    assert!(first.contains("function cs_fn_incrementar() public {"));
    assert!(first.contains("function cs_body_incrementar() internal {"));
    assert!(!first.contains("receive()"));
}

#[test]
fn preserves_scopes_text_bytes_and_solidity_reserved_names() {
    let source = r#"contrato contract {
  variavel string: texto = "Olá # mundo\n\"sim\"\\";
  funcao public(x: texto) -> texto {
    variavel y: texto = x;
    se verdadeiro {
      variavel y: logico = falso;
      exigir nao y;
    }
    retornar y;
  }
}"#;
    let result = generated(source);
    assert!(result.contains("contract CS_Contract_contract"));
    assert!(result.contains("function cs_fn_public(string memory cs_v"));
    assert!(result.contains("returns (string memory)"));
    assert!(result.contains("Ol\\xc3\\xa1 # mundo\\n\\\"sim\\\"\\\\"));
    assert!(result.contains("string memory cs_v"));
    assert!(result.contains("bool cs_v"));
}

#[test]
fn uses_integer_arithmetic_and_parenthesized_precedence() {
    let result = generated("contrato C { funcao f() -> numero { retornar (1 + 2) * 3 / 2; } }");
    assert!(result.contains("(((uint256(1) + uint256(2)) * uint256(3)) / uint256(2))"));
    assert!(result.contains("public pure returns (uint256)"));
}

#[test]
fn emits_libraries_recursion_control_flow_and_calls() {
    let result = generated(include_str!("../examples/cofre_avancado.contrato"));
    assert!(result.contains("library CS_Library_Matematica"));
    assert!(result.contains("cs_body_fatorial("));
    assert!(result.contains("CS_Library_Matematica.cs_body_calcular__taxa("));
    assert!(result.contains("while ("));
    assert!(result.contains("} else {"));
    assert!(result.contains(" && "));
    assert!(result.contains(" || "));
}

#[test]
fn transfers_evaluate_arguments_once_check_ether_and_observe_failure() {
    let result = generated(
        r#"contrato C {
  funcao enviar(valor: numero, destino: endereco) { transferir valor para destino; }
  funcao ler() -> numero { retornar 7; }
}"#,
    );
    assert!(result.contains("receive() external payable"));
    assert!(result.contains("address(this).balance < cs_amount0"));
    assert!(result.contains("revert CS_SaldoInsuficiente(address(this).balance, cs_amount0)"));
    assert!(result.contains("payable(cs_destination0).call{value: cs_amount0}(\"\")"));
    assert!(result.contains("if (!cs_success0) revert CS_TransferenciaFalhou"));
    assert!(result.contains("modifier cs_non_reentrant()"));
    assert!(result.contains("public cs_non_reentrant"));
    assert!(result.contains("function cs_fn_ler() public view returns (uint256)"));
    assert!(result.contains("function cs_body_ler() internal pure returns (uint256)"));
}

#[test]
fn shared_lock_protects_every_public_entry_and_preserves_internal_calls() {
    let result = generated(
        r#"contrato C {
  variavel total: numero = 0;
  funcao aumentar() { total = total + 1; }
  funcao enviar(destino: endereco) { aumentar(); transferir 1 para destino; }
  funcao consultar() -> numero { retornar total; }
}"#,
    );
    assert!(result.contains("function cs_fn_aumentar() public cs_non_reentrant"));
    assert!(result.contains("function cs_fn_enviar(address cs_v"));
    assert!(result.contains("cs_body_aumentar();"));
    assert_eq!(result.matches("cs_locked = true;").count(), 1);
    assert!(result.contains("function cs_fn_consultar() public view"));
}

#[test]
fn rejects_wrong_ir_version_and_missing_passes_before_emission() {
    let program = parse(include_str!("../examples/contador.contrato")).unwrap();
    let mut ir = middle::analyze(&program).unwrap().ir;
    ir.versao_ir += 1;
    assert!(backend::emit(&ir).is_err());
    let mut ir = middle::analyze(&program).unwrap().ir;
    ir.passes_aplicados.clear();
    assert!(backend::emit(&ir).is_err());
}

#[test]
fn rejects_noncanonical_numbers_in_programmatically_built_ir() {
    let program = parse(include_str!("../examples/contador.contrato")).unwrap();
    let mut ir = middle::analyze(&program).unwrap().ir;
    ir.contratos[0].variaveis[0].inicial.kind =
        contrato_simples::middle::ir::ExprKindIR::Numero("0001".into());
    assert!(backend::emit(&ir).is_err());
}

#[test]
fn protected_transition_rechecks_policy_at_the_point_of_write() {
    let result = generated(include_str!("../examples/entrega_parcial.contrato"));
    let start = result.find("function cs_body_aceitar__entrega(").unwrap();
    let body = &result[start..];
    let condition = "if (cs_current_state != CS_State.cs_state_Entregue)";
    assert_eq!(body.matches(condition).count(), 2);
    assert_eq!(body.matches("if (msg.sender != cs_v").count(), 2);
    let point_check = body.rfind(condition).unwrap();
    let assignment = body
        .find("cs_current_state = CS_State.cs_state_Aceito;")
        .unwrap();
    assert!(point_check < assignment);
}

/// Verificação real, opcional, com a versão exata do compilador; a suíte Rust
/// padrão não baixa npm nem depende de Node. Execute com SOLC_JS definido.
#[test]
#[ignore = "requer Node e SOLC_JS apontando para o pacote solc 0.8.20"]
fn generated_examples_compile_with_solc_0820() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let solc_path =
        std::env::var("SOLC_JS").expect("defina SOLC_JS com o caminho do pacote solc 0.8.20");
    let script = r#"
const solc = require(process.argv[1]);
if (!solc.version().startsWith('0.8.20+')) throw new Error('solc 0.8.20 obrigatório');
let input = ''; process.stdin.setEncoding('utf8');
process.stdin.on('data', data => input += data);
process.stdin.on('end', () => {
  const output = JSON.parse(solc.compile(input));
  const errors = (output.errors || []).filter(error => error.severity === 'error');
  for (const error of errors) process.stderr.write(error.formattedMessage);
  process.exit(errors.length ? 1 : 0);
});
"#;
    let sources = [
        include_str!("../examples/contador.contrato"),
        include_str!("../examples/cadastro.contrato"),
        include_str!("../examples/cofre_avancado.contrato"),
        include_str!("../examples/cofre.contrato"),
        include_str!("../examples/entrega_parcial.contrato"),
        r#"contrato contract {
          variavel mensagem: texto = "Olá\n\"mundo\"";
          variavel destinatario: endereco = "0xabcdefabcdefabcdefabcdefabcdefabcdefabcd";
          funcao string(valor: texto) -> texto { retornar valor; }
          funcao f() -> numero { retornar 1 / 2; }
        }"#,
    ];
    for (index, source) in sources.iter().enumerate() {
        let solidity = generated(source);
        let input = serde_json::json!({
            "language": "Solidity",
            "sources": {"generated.sol": {"content": solidity}},
            "settings": {"outputSelection": {"*": {"*": ["evm.bytecode.object"]}}}
        });
        let mut child = Command::new("node")
            .args(["-e", script, &solc_path])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.to_string().as_bytes())
            .unwrap();
        let result = child.wait_with_output().unwrap();
        assert!(
            result.status.success(),
            "fonte {index}: {}\n{solidity}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}
