use contrato_simples::{
    ast::Type,
    middle::{
        analyze,
        ir::{ExprKindIR, Mutabilidade, Operacao, TipoErro},
        passes, Severidade,
    },
    parse,
};

fn analyze_source(source: &str) -> contrato_simples::middle::Analise {
    analyze(&parse(source).unwrap()).unwrap()
}
fn failure(source: &str, needle: &str) {
    let errors = analyze(&parse(source).unwrap()).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.severidade == Severidade::Erro && e.mensagem.contains(needle)),
        "{errors:?}"
    );
}
fn contract(body: &str) -> String {
    format!(
        r#"contrato Cofre {{
    variavel saldo: numero = 100;
    variavel dono: endereco = "0x1111111111111111111111111111111111111111";
    funcao executar(enviar: logico) {{ {body} }}
}}"#
    )
}

#[test]
fn typed_ir_covers_full_pipeline_and_mutability() {
    let result = analyze_source(
        r#"contrato C {
        variavel total: numero = 0;
        funcao literal() -> numero { retornar 1; }
        funcao ler() -> numero { retornar total; }
        funcao alterar(n: numero) { total = total + n; }
    }"#,
    );
    assert_eq!(
        result.ir.passes_aplicados,
        vec![
            passes::TIPAGEM,
            passes::MAQUINA_DE_ESTADOS,
            passes::CHECKS_EFFECTS_INTERACTIONS,
            passes::REENTRANCIA,
            passes::TRATAMENTO_DE_ERROS
        ]
    );
    let fs = &result.ir.contratos[0].funcoes;
    assert_eq!(fs[0].mutabilidade, Mutabilidade::Pura);
    assert_eq!(fs[1].mutabilidade, Mutabilidade::Leitura);
    assert_eq!(fs[2].mutabilidade, Mutabilidade::Escrita);
    assert_eq!(
        result.ir.contratos[0].variaveis[0].inicial.tipo,
        Some(Type::Numero)
    );
}

#[test]
fn caller_and_local_shadowing_have_distinct_resolved_ids() {
    let result = analyze_source(
        r#"contrato C {
        variavel x: numero = 1;
        funcao f(x: numero) -> numero {
            se verdadeiro { variavel x: numero = 2; exigir x > 0; }
            retornar x;
        }
    }"#,
    );
    let c = &result.ir.contratos[0];
    let f = &c.funcoes[0];
    assert_ne!(c.variaveis[0].id, f.parametros[0].id);
    let Operacao::Se { entao, .. } = &f.instrucoes[0].operacao else {
        panic!()
    };
    let Operacao::Declarar { simbolo, .. } = &entao[0].operacao else {
        panic!()
    };
    assert_ne!(*simbolo, f.parametros[0].id);
    let Operacao::Retornar { valor: Some(value) } = &f.instrucoes[1].operacao else {
        panic!()
    };
    assert!(matches!(value.kind,ExprKindIR::Referencia{simbolo} if simbolo==f.parametros[0].id));
}

#[test]
fn permits_local_arithmetic_before_checks_because_locals_are_not_storage() {
    analyze_source(&contract(
        "variavel n: numero = saldo + 1; n = n + 1; exigir n > 0;",
    ));
}

#[test]
fn rejects_state_effect_after_transfer_and_check_after_effect() {
    failure(
        &contract("transferir 1 para dono; saldo = saldo - 1;"),
        "efeito ocorre após",
    );
    failure(
        &contract("saldo = saldo - 1; exigir saldo > 0;"),
        "verificação deve vir antes",
    );
}

#[test]
fn checks_separate_paths_then_merges_at_following_instruction() {
    analyze_source(&contract(
        "se enviar { transferir 1 para dono; } senao { saldo = saldo + 1; }",
    ));
    failure(
        &contract(
            "se enviar { transferir 1 para dono; } senao { saldo = saldo + 1; } saldo = saldo + 2;",
        ),
        "efeito ocorre após",
    );
}

#[test]
fn terminated_branch_does_not_contaminate_following_path() {
    analyze_source(&contract(
        "se enviar { transferir 1 para dono; retornar; } saldo = saldo + 1;",
    ));
}

#[test]
fn loops_consider_effects_of_later_iterations() {
    failure(
        &contract("enquanto enviar { saldo = saldo - 1; transferir 1 para dono; }"),
        "efeito ocorre após",
    );
    analyze_source(&contract(
        "variavel n: numero = 0; enquanto n < 3 { n = n + 1; } exigir n == 3;",
    ));
}

#[test]
fn propagates_effects_through_calls_and_recursive_fixed_point() {
    let result = analyze_source(
        r#"contrato C {
        variavel saldo: numero = 0;
        funcao chamar(n: numero) { se n > 0 { alterar(n - 1); } }
        funcao alterar(n: numero) { saldo = saldo + 1; chamar(n); }
        funcao consultar() -> numero { retornar saldo; }
        funcao ler_indireto() -> numero { retornar consultar(); }
    }"#,
    );
    let fs = &result.ir.contratos[0].funcoes;
    assert_eq!(fs[0].mutabilidade, Mutabilidade::Escrita);
    assert_eq!(fs[1].mutabilidade, Mutabilidade::Escrita);
    assert_eq!(fs[3].mutabilidade, Mutabilidade::Leitura);
}

#[test]
fn effectful_call_after_transfer_is_rejected() {
    let source = r#"contrato C {
        variavel x: numero = 0;
        variavel destino: endereco = "0x1111111111111111111111111111111111111111";
        funcao alterar() { x = 1; }
        funcao enviar() { transferir 1 para destino; alterar(); }
    }"#;
    failure(source, "efeito ocorre após");
}

#[test]
fn effectful_calls_are_only_allowed_as_isolated_commands() {
    for usage in [
        "variavel n: numero = alterar();",
        "exigir alterar() > 0;",
        "retornar alterar();",
    ] {
        let source=format!("contrato C {{ variavel x: numero = 0; funcao alterar() -> numero {{ x = x + 1; retornar x; }} funcao f() -> numero {{ {usage} {} }} }}",if usage.starts_with("retornar"){""}else{"retornar 0;"});
        failure(&source, "comando isolado");
    }
}

#[test]
fn library_calls_are_qualified_and_address_literals_typed_contextually() {
    let result = analyze_source(
        r#"biblioteca Math { funcao soma(x: numero, y: numero) -> numero { retornar x + y; } }
    contrato C {
        importar Math;
        variavel dono: endereco = "0x1111111111111111111111111111111111111111";
        funcao f() -> numero { exigir dono == "0x1111111111111111111111111111111111111111"; retornar Math.soma(1,2); }
    }"#,
    );
    let f = &result.ir.contratos[0].funcoes[0];
    let Operacao::Retornar { valor: Some(value) } = &f.instrucoes[1].operacao else {
        panic!()
    };
    assert!(
        matches!(&value.kind,ExprKindIR::Chamada{modulo,funcao,..} if modulo=="Math"&&funcao=="soma")
    );
    let Operacao::Exigir { condicao } = &f.instrucoes[0].operacao else {
        panic!()
    };
    let ExprKindIR::Binaria { direita, .. } = &condicao.kind else {
        panic!()
    };
    assert_eq!(direita.tipo, Some(Type::Endereco));
}

const ENTREGA: &str = r#"contrato Entrega {
    estados { Aguardando; Enviado; Entregue; Aceito; }
    regra Aceito de Entregue por cliente;
    variavel transportadora: endereco = "0x1111111111111111111111111111111111111111";
    variavel cliente: endereco = "0x2222222222222222222222222222222222222222";
    variavel pendentes: numero = 100;
    funcao enviar() quando Aguardando somente transportadora { mudar para Enviado; }
    funcao entregar(n: numero) quando Enviado somente transportadora {
        exigir n > 0;
        exigir n <= pendentes;
        pendentes = pendentes - n;
        se pendentes == 0 { mudar para Entregue; }
    }
    funcao aceitar() quando Entregue somente cliente { mudar para Aceito; }
}"#;

#[test]
fn injects_state_and_authorization_guards_and_preserves_delivery_policy() {
    let result = analyze_source(ENTREGA);
    let c = &result.ir.contratos[0];
    let aceitar = &c.funcoes[2];
    assert!(aceitar.instrucoes[0].injetada && aceitar.instrucoes[1].injetada);
    assert!(
        matches!(&aceitar.instrucoes[0].operacao,Operacao::ExigirEstado{estado} if estado=="Entregue")
    );
    assert!(
        matches!(&aceitar.instrucoes[1].operacao,Operacao::ExigirChamador{simbolo} if *simbolo==c.variaveis[1].id)
    );
    assert_eq!(c.regras_de_transicao[0].chamador, c.variaveis[1].id);
    assert!(c.erros.contains(&TipoErro::EstadoInvalido));
    assert!(c.erros.contains(&TipoErro::ChamadorNaoAutorizado));
}

#[test]
fn rejects_bypass_inside_nested_conditional_and_mutation_of_policy_owner() {
    failure(
        &ENTREGA.replace("mudar para Entregue;", "mudar para Aceito;"),
        "exige",
    );
    failure(
        &ENTREGA.replace(
            "mudar para Enviado;",
            "cliente = transportadora; mudar para Enviado;",
        ),
        "não pode ser alterad",
    );
}

#[test]
fn unreachable_states_and_repeated_transitions_fail_at_state_pass() {
    failure(
        "contrato C { estados { Aberto; Fechado; } funcao f() {} }",
        "inalcançável",
    );
    failure("contrato C { estados { Aberto; Fechado; } funcao f() { mudar para Fechado; mudar para Aberto; } }","mais de uma transição");
    failure("contrato C { estados { Aberto; Fechado; } funcao f() { enquanto verdadeiro { mudar para Fechado; } } }","dentro de laço");
}

#[test]
fn all_writing_entry_points_share_lock_when_any_function_can_transfer() {
    let source = r#"contrato C {
        variavel saldo: numero = 10;
        variavel destino: endereco = "0x1111111111111111111111111111111111111111";
        funcao enviar() { saldo = saldo - 1; transferir 1 para destino; }
        funcao alterar() { saldo = 0; }
        funcao indireta() { enviar(); }
        funcao ler() -> numero { retornar saldo; }
    }"#;
    let result = analyze_source(source);
    let c = &result.ir.contratos[0];
    assert!(c.trava_reentrancia);
    assert!(c.funcoes[..3]
        .iter()
        .all(|f| f.protegida_contra_reentrancia));
    assert!(!c.funcoes[3].protegida_contra_reentrancia);
    for error in [
        TipoErro::TransferenciaFalhou,
        TipoErro::SaldoInsuficiente,
        TipoErro::ChamadaReentrante,
    ] {
        assert!(c.erros.contains(&error));
    }
}

#[test]
fn zero_transfer_is_warning_not_compilation_failure() {
    let result = analyze_source(&contract("transferir 0 para dono;"));
    assert!(result
        .avisos
        .iter()
        .any(|d| d.severidade == Severidade::Aviso && d.mensagem.contains("zero")));
}

#[test]
fn error_codes_are_unique_across_modules_and_nested_blocks() {
    let result = analyze_source(
        r#"biblioteca L { funcao positivo(n: numero) -> numero { exigir n > 0; retornar n; } }
    contrato C { importar L; funcao f(n: numero) { exigir n > 0; se n > 1 { exigir n < 10; } } }"#,
    );
    let mut codes = Vec::new();
    for f in result
        .ir
        .bibliotecas
        .iter()
        .flat_map(|l| &l.funcoes)
        .chain(result.ir.contratos.iter().flat_map(|c| &c.funcoes))
    {
        contrato_simples::middle::ir::visitar(&f.instrucoes, &mut |i| {
            if let Some(e) = i.erro {
                codes.push(e.codigo);
            }
        });
    }
    assert_eq!(codes, vec![1, 2, 3]);
}

#[test]
fn invalid_ast_is_reported_instead_of_panicking_at_lowering_boundary() {
    let mut ast = parse("contrato C { funcao f() {} }").unwrap();
    ast.versao_ast = 999;
    assert!(contrato_simples::middle::lower::lower(&ast).is_err());
}

#[test]
fn transition_limit_includes_helpers_recursion_and_loop_calls() {
    failure("contrato C { estados { Aberto; Fechado; } funcao mover() { mudar para Fechado; } funcao f() { mover(); mudar para Aberto; } }","mais de uma transição");
    failure("contrato C { estados { Aberto; Fechado; } funcao mover() { mudar para Fechado; mover(); } }","mais de uma transição");
    failure("contrato C { estados { Aberto; Fechado; } funcao mover() { mudar para Fechado; } funcao f() { enquanto verdadeiro { mover(); } } }","dentro de laço");
}
