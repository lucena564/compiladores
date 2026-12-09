use contrato_simples::{
    ast::{BinaryOp, ExprKind, StmtKind, Type, VERSAO_AST},
    parse,
};

const COUNTER: &str = include_str!("../examples/contador.contrato");

const COMPLEX_PROGRAM: &str = r#"biblioteca Matematica {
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

  funcao depositar(valor: numero) {
    exigir valor > 0;
    saldo = saldo + valor;
  }

  funcao somar_ate(limite: numero) -> numero {
    variavel i: numero = 0;
    variavel total: numero = 0;
    enquanto i < limite {
      total = total + i;
      i = i + 1;
    }
    retornar Matematica.fatorial(total);
  }
}
"#;

#[test]
fn parses_program_with_library_contract_and_nested_control_flow() {
    let program = parse(COMPLEX_PROGRAM).unwrap();
    assert_eq!(program.versao_ast, VERSAO_AST);
    assert_eq!(program.bibliotecas.len(), 1);
    assert_eq!(program.contratos.len(), 1);

    let library = &program.bibliotecas[0];
    assert_eq!(library.nome, "Matematica");
    assert_eq!(library.funcoes[0].parametros[0].nome, "n");
    assert!(matches!(
        library.funcoes[0].corpo[0].kind,
        StmtKind::Se { senao: Some(_), .. }
    ));

    let contract = &program.contratos[0];
    assert_eq!(contract.nome, "Cofre");
    assert_eq!(contract.imports, ["Matematica"]);
    assert_eq!(contract.variaveis[0].nome, "saldo");
    assert!(matches!(
        contract.funcoes[0].corpo[0].kind,
        StmtKind::Exigir { .. }
    ));
    assert!(matches!(
        contract.funcoes[1].corpo[2].kind,
        StmtKind::Enquanto { .. }
    ));
    assert!(matches!(
        contract.funcoes[1].corpo[3].kind,
        StmtKind::Retornar { valor: Some(_) }
    ));
}

#[test]
fn expressions_preserve_precedence_and_qualified_calls() {
    let program = parse(COMPLEX_PROGRAM).unwrap();
    let function = &program.bibliotecas[0].funcoes[0];
    let StmtKind::Se {
        condicao,
        senao: Some(senao),
        ..
    } = &function.corpo[0].kind
    else {
        panic!("esperava comando condicional");
    };
    assert!(matches!(
        condicao.kind,
        ExprKind::Binaria {
            op: BinaryOp::MenorIgual,
            ..
        }
    ));
    let StmtKind::Retornar {
        valor: Some(expression),
    } = &senao[0].kind
    else {
        panic!("esperava retorno no bloco senao");
    };
    assert!(matches!(
        expression.kind,
        ExprKind::Binaria {
            op: BinaryOp::Mul,
            ..
        }
    ));

    let call = &program.contratos[0].funcoes[1].corpo[3];
    let StmtKind::Retornar {
        valor: Some(expression),
    } = &call.kind
    else {
        panic!("esperava retorno da chamada qualificada");
    };
    assert!(matches!(
        expression.kind,
        ExprKind::Chamada {
            modulo: Some(ref modulo),
            ref funcao,
            ..
        } if modulo == "Matematica" && funcao == "fatorial"
    ));
}

#[test]
fn parses_local_variables_unary_logic_transfer_calls_and_empty_return() {
    let source = r#"contrato Operacoes {
  funcao executar(x: numero, destino: endereco) {
    variavel local: numero = -(x + 2) * 3 / 4 + 1;
    exigir nao falso ou verdadeiro e x == 1 e x != 2 e x < 3 e x <= 4 e x > 0 e x >= 0;
    transferir local para destino;
    Matematica.fatorial(local);
    retornar;
  }
}
"#;
    let program = parse(source).unwrap();
    let body = &program.contratos[0].funcoes[0].corpo;

    let StmtKind::VarLocal { inicial, .. } = &body[0].kind else {
        panic!("esperava declaração local");
    };
    let ExprKind::Binaria {
        esquerda: division,
        op: BinaryOp::Soma,
        ..
    } = &inicial.kind
    else {
        panic!("esperava soma na raiz da expressão");
    };
    let ExprKind::Binaria {
        esquerda: multiplication,
        op: BinaryOp::Div,
        ..
    } = &division.kind
    else {
        panic!("esperava divisão antes da soma");
    };
    let ExprKind::Binaria {
        esquerda: negation,
        op: BinaryOp::Mul,
        ..
    } = &multiplication.kind
    else {
        panic!("esperava multiplicação antes da divisão");
    };
    assert!(matches!(negation.kind, ExprKind::Unaria { .. }));

    let StmtKind::Exigir { condicao } = &body[1].kind else {
        panic!("esperava exigir");
    };
    assert!(matches!(
        condicao.kind,
        ExprKind::Binaria {
            op: BinaryOp::Ou,
            ..
        }
    ));
    assert!(matches!(body[2].kind, StmtKind::Transferir { .. }));
    assert!(matches!(body[3].kind, StmtKind::ExprStmt { .. }));
    assert!(matches!(body[4].kind, StmtKind::Retornar { valor: None }));
}

#[test]
fn counter_preserves_tree_order_and_source_spans() {
    let program = parse(COUNTER).unwrap();
    let contract = &program.contratos[0];
    assert_eq!(contract.nome, "Contador");
    assert_eq!(contract.variaveis[0].tipo, Type::Numero);
    assert_eq!(contract.funcoes.len(), 2);

    let StmtKind::Atribuir { destino, valor } = &contract.funcoes[0].corpo[0].kind else {
        panic!("esperava atribuição");
    };
    assert_eq!(destino, "total");
    assert!(matches!(
        valor.kind,
        ExprKind::Binaria {
            op: BinaryOp::Soma,
            ..
        }
    ));
    let origin = &contract.funcoes[0].corpo[0].origem;
    assert_eq!(origin.linha, 5);
    assert!(COUNTER[origin.inicio..origin.fim].contains("total = total + 1;"));
}

#[test]
fn accepts_types_literals_comments_and_line_endings() {
    let ast = parse(include_str!("../examples/cadastro.contrato")).unwrap();
    assert_eq!(ast.contratos[0].variaveis.len(), 3);
    let source = r#"contrato Texto {
  variavel nome: texto = "Olá # mundo\n\"sim\"";
  funcao consultar() -> texto {
    retornar nome;
  }
}
"#;
    let ast = parse(source).unwrap();
    assert!(matches!(
        ast.contratos[0].variaveis[0].inicial.kind,
        ExprKind::Texto(ref text) if text == "Olá # mundo\n\"sim\""
    ));

    for source in [
        COUNTER.replace('\n', "\r\n"),
        COUNTER.trim_end().into(),
        COUNTER.replace("contrato Contador {", "contrato Contador { # exemplo\n"),
    ] {
        let program = parse(&source).unwrap();
        assert_eq!(program.contratos[0].nome, "Contador");
        assert!(program.origem.fim <= source.len());
    }
}

#[test]
fn rejects_malformed_documents_with_location() {
    for source in [
        COUNTER.replace("contrato Contador", "contrato"),
        COUNTER.replace("total: numero", "total numero"),
        COUNTER.replace("numero =", "inteiro ="),
        COUNTER.replace("total = total + 1;", "total := total + 1;"),
        COUNTER.replace("total = total + 1;", "total = total + 01;"),
        COUNTER.replace("total = total + 1;", "total = total + 1.5;"),
        COUNTER.replace("Contador", "1Contrato"),
        COUNTER.replace("incrementar()", "contrato()"),
        format!("{COUNTER}lixo"),
        COUNTER.replace("total: numero = 0;", "total: texto = \"sem fim;"),
        COUNTER.replace("total = total + 1;", "total = total + @;"),
    ] {
        let error = parse(&source).expect_err(&source);
        assert!(error.contains("Erro de sintaxe:"), "{error}");
        assert!(error.contains("-->"), "{error}");
    }
}

#[test]
fn parser_builds_syntax_tree_without_semantic_validation() {
    let source = COUNTER.replace("total = total + 1;", "inexistente = \"texto\";");
    let program = parse(&source).unwrap();
    let StmtKind::Atribuir { destino, valor } = &program.contratos[0].funcoes[0].corpo[0].kind
    else {
        panic!("esperava atribuição");
    };
    assert_eq!(destino, "inexistente");
    assert!(matches!(valor.kind, ExprKind::Texto(ref text) if text == "texto"));
}

#[test]
fn accepts_empty_program_and_large_integer_literal() {
    let program = parse("").unwrap();
    assert!(program.bibliotecas.is_empty());
    assert!(program.contratos.is_empty());

    let source = r#"contrato Grande {
  funcao consultar() -> numero {
    retornar 9999999999999999999999999999999999999999999;
  }
}
"#;
    let program = parse(source).unwrap();
    assert_eq!(program.contratos.len(), 1);
}

#[test]
fn cli_reports_invalid_file_without_json_output() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_contrato-simples"))
        .arg("arquivo-inexistente.contrato")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn ast_can_be_deserialized_from_json() {
    let program = parse(COMPLEX_PROGRAM).unwrap();
    let json = serde_json::to_string(&program).unwrap();
    let decoded: contrato_simples::ast::Program = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, program);
}
