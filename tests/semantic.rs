use contrato_simples::{
    parse,
    symbol_table::SymbolTable,
    verify::{verify_program, SemanticError},
};

fn verify(source: &str) -> Result<(), Vec<SemanticError>> {
    let program = parse(source).expect("teste deve usar sintaxe válida");
    verify_program(&program)
}

#[test]
fn accepts_imported_library_calls_recursion_and_nested_scopes() {
    let source = r#"biblioteca Matematica {
  funcao fatorial(n: numero) -> numero {
    se n <= 1 {
      retornar 1;
    } senao {
      retornar n * fatorial(n - 1);
    }
  }
}

contrato Cofre {
  importar Matematica;
  variavel saldo: numero = 0;
  variavel dono: endereco = "0x1111111111111111111111111111111111111111";

  funcao depositar(valor: numero) {
    exigir valor > 0;
    saldo = saldo + valor;
  }

  funcao total(n: numero) -> numero {
    variavel resultado: numero = 0;
    enquanto resultado < n {
      variavel passo: numero = 1;
      resultado = resultado + passo;
    }
    retornar Matematica.fatorial(resultado);
  }

  funcao eh_dono(destino: endereco) -> logico {
    retornar destino == "0x1111111111111111111111111111111111111111";
  }
}
"#;

    assert!(verify(source).is_ok());
}

#[test]
fn cli_does_not_emit_ast_json_for_semantically_invalid_program() {
    let path = std::env::temp_dir().join(format!(
        "contrato-simples-invalid-semantic-{}.contrato",
        std::process::id()
    ));
    std::fs::write(&path, "contrato C { funcao executar() { exigir 1; } }\n").unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_contrato-simples"))
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("esperado logico"));
}

#[test]
fn validates_imports_modules_and_duplicate_declarations() {
    let source = r#"biblioteca Math {
  funcao f() {}
}
biblioteca Math {
  funcao f() {}
}
contrato C {
  importar Missing;
  importar Missing;
  variavel saldo: numero = 0;
  variavel saldo: numero = 1;
  funcao f() {}
  funcao f() {}
}
"#;
    let errors = verify(source).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.mensagem.as_str())
        .collect::<Vec<_>>();
    assert!(messages
        .iter()
        .any(|message| message.contains("módulo 'Math'")));
    assert!(messages
        .iter()
        .any(|message| message.contains("biblioteca 'Missing' não foi declarada")));
    assert!(messages
        .iter()
        .any(|message| message.contains("importada mais de uma vez")));
    assert!(messages
        .iter()
        .any(|message| message.contains("'saldo' já foi declarado")));
    assert!(messages
        .iter()
        .any(|message| message.contains("função 'f' declarada mais de uma vez")));
}

#[test]
fn only_imported_library_modules_can_be_called_qualifiably() {
    let source = r#"contrato Outro {
  funcao calcular() -> numero {
    retornar 1;
  }
}
contrato C {
  importar Outro;
  funcao executar() -> numero {
    retornar Outro.calcular();
  }
}
"#;
    let errors = verify(source).unwrap_err();
    assert!(errors.iter().any(|error| {
        error
            .mensagem
            .contains("biblioteca 'Outro' não foi declarada")
    }));
    assert!(errors
        .iter()
        .any(|error| error.mensagem.contains("módulo 'Outro' não foi importado")));
}

#[test]
fn rejects_duplicate_parameters_and_locals_in_the_same_scope() {
    let source = r#"contrato C {
  funcao executar(x: numero, x: logico) {
    variavel valor: numero = 0;
    variavel valor: numero = 1;
    exigir verdadeiro;
  }
}
"#;
    let errors = verify(source).unwrap_err();
    assert_eq!(errors.len(), 2);
    assert!(errors
        .iter()
        .all(|error| error.mensagem.contains("já foi declarado")));
}

#[test]
fn checks_names_types_operators_conditions_and_assignments() {
    let source = r#"contrato C {
  variavel saldo: numero = verdadeiro;
  funcao executar() {
    variavel mensagem: texto = "oi";
    desconhecida = 1;
    exigir 1;
    se mensagem {
      saldo = falso + 1;
    }
    enquanto "texto" {
      exigir verdadeiro;
    }
  }
}
"#;
    let errors = verify(source).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.mensagem.as_str())
        .collect::<Vec<_>>();
    assert!(messages
        .iter()
        .any(|message| message.contains("tipo incompatível")));
    assert!(messages
        .iter()
        .any(|message| message.contains("não foi declarado")));
    assert!(messages
        .iter()
        .any(|message| message.contains("operador exige operandos")));
}

#[test]
fn checks_function_call_resolution_arity_and_argument_types() {
    let source = r#"biblioteca Math {
  funcao fatorial(n: numero) -> numero {
    retornar n;
  }
  funcao sem_retorno() {}
}
contrato C {
  importar Math;
  funcao executar() -> numero {
    Math.fatorial(verdadeiro);
    Math.fatorial();
    Math.desconhecida(1);
    retornar fatorial(1);
  }
}
"#;
    let errors = verify(source).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.mensagem.as_str())
        .collect::<Vec<_>>();
    assert!(messages
        .iter()
        .any(|message| message.contains("esperado numero, recebido logico")));
    assert!(messages
        .iter()
        .any(|message| message.contains("espera 1 argumento(s), recebeu 0")));
    assert!(messages
        .iter()
        .any(|message| message.contains("Math.desconhecida")));
    assert!(messages
        .iter()
        .any(|message| message.contains("C.fatorial")));
}

#[test]
fn checks_return_shapes_transfer_types_and_void_call_usage() {
    let source = r#"contrato C {
  funcao sem_retorno() {}
  funcao retorna_numero() -> numero {
    retornar;
  }
  funcao retorna_texto() -> texto {
    retornar 1;
  }
  funcao executar(destino: numero) {
    transferir falso para destino;
    retornar 1;
    sem_retorno();
  }
}
"#;
    let errors = verify(source).unwrap_err();
    let messages = errors
        .iter()
        .map(|error| error.mensagem.as_str())
        .collect::<Vec<_>>();
    assert!(messages
        .iter()
        .any(|message| message.contains("exige um valor de retorno")));
    assert!(messages
        .iter()
        .any(|message| message.contains("esperado texto, recebido numero")));
    assert!(messages
        .iter()
        .any(|message| message.contains("não declara tipo de retorno")));
    assert!(messages
        .iter()
        .any(|message| message.contains("esperado numero, recebido logico")));
}

#[test]
fn nested_lexical_scopes_allow_shadowing_but_hide_inner_symbols_after_block() {
    let source = r#"contrato C {
  funcao executar() {
    variavel valor: numero = 1;
    se verdadeiro {
      variavel valor: logico = falso;
      exigir valor;
    }
    exigir valor > 0;
    exigir interno;
  }
}
"#;
    let errors = verify(source).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert!(errors[0]
        .mensagem
        .contains("identificador 'interno' não foi declarado"));
}

#[test]
fn rejects_numbers_outside_uint256_and_invalid_address_literals() {
    let source = r#"contrato C {
  variavel grande: numero = 115792089237316195423570985008687907853269984665640564039457584007913129639936;
  variavel dono: endereco = "nao-e-endereco";
  funcao executar() {}
}
"#;
    let errors = verify(source).unwrap_err();
    assert!(errors
        .iter()
        .any(|error| error.mensagem.contains("excede o limite de uint256")));
    assert!(errors
        .iter()
        .any(|error| error.mensagem.contains("literal de endereço inválido")));
}

#[test]
fn symbol_table_pushes_pops_and_resolves_lexical_shadowing() {
    use contrato_simples::ast::Type;

    let mut symbols = SymbolTable::new();
    symbols.insert("x", Type::Numero).unwrap();
    symbols.push_scope();
    symbols.insert("x", Type::Logico).unwrap();
    assert_eq!(symbols.lookup_type("x"), Some(&Type::Logico));
    assert!(symbols.pop_scope());
    assert_eq!(symbols.lookup_type("x"), Some(&Type::Numero));
    assert!(!symbols.pop_scope());
}
