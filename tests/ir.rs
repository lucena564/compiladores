use contrato_simples::{
    ast::Type,
    middle::{
        analyze,
        ir::{ExprKindIR, Mutabilidade, Operacao},
        validate::validate,
    },
    parse,
};
fn ir() -> contrato_simples::middle::ir::ProgramIR {
    analyze(
        &parse(
            r#"contrato C {
      variavel x: numero = 1;
      funcao ler() -> numero { retornar x; }
      funcao f(n: numero) { exigir n > 0; x = n; }
    }"#,
        )
        .unwrap(),
    )
    .unwrap()
    .ir
}
#[test]
fn validates_canonical_ir_and_detects_wrong_version_or_stage_order() {
    let value = ir();
    assert!(validate(&value).is_ok());
    let mut bad = value.clone();
    bad.versao_ir = 999;
    assert!(validate(&bad).is_err());
    let mut bad = value;
    bad.passes_aplicados.swap(0, 1);
    assert!(validate(&bad).is_err());
}
#[test]
fn refuses_omitted_or_repeated_passes() {
    for stages in [vec![], vec!["tipagem".into(), "tipagem".into()]] {
        let mut bad = ir();
        bad.passes_aplicados = stages;
        assert!(validate(&bad).is_err());
    }
}
#[test]
fn catches_forged_operand_type_and_missing_reference() {
    let mut bad = ir();
    let Operacao::Retornar { valor: Some(e) } =
        &mut bad.contratos[0].funcoes[0].instrucoes[0].operacao
    else {
        panic!()
    };
    e.tipo = Some(Type::Texto);
    assert!(validate(&bad).is_err());
    let mut bad = ir();
    let Operacao::Retornar { valor: Some(e) } =
        &mut bad.contratos[0].funcoes[0].instrucoes[0].operacao
    else {
        panic!()
    };
    e.kind = ExprKindIR::Referencia { simbolo: u32::MAX };
    assert!(validate(&bad).is_err());
}
#[test]
fn catches_duplicate_symbol_ids_and_wrong_scope_binding() {
    let mut bad = ir();
    bad.contratos[0].funcoes[1].parametros[0].id = bad.contratos[0].variaveis[0].id;
    assert!(validate(&bad).is_err());
    let mut bad = ir();
    let id = bad.contratos[0].funcoes[1].parametros[0].id;
    let Operacao::Retornar { valor: Some(e) } =
        &mut bad.contratos[0].funcoes[0].instrucoes[0].operacao
    else {
        panic!()
    };
    e.kind = ExprKindIR::Referencia { simbolo: id };
    assert!(validate(&bad).is_err());
}
#[test]
fn catches_mutability_and_lock_metadata_tampering() {
    let mut bad = ir();
    bad.contratos[0].funcoes[1].mutabilidade = Mutabilidade::Pura;
    assert!(validate(&bad).is_err());
    let mut bad = ir();
    bad.contratos[0].trava_reentrancia = true;
    assert!(validate(&bad).is_err());
    let mut bad = ir();
    bad.contratos[0].funcoes[1].protegida_contra_reentrancia = true;
    assert!(validate(&bad).is_err());
}
#[test]
fn catches_error_code_and_catalog_tampering() {
    let mut bad = ir();
    bad.contratos[0].funcoes[1].instrucoes[0]
        .erro
        .as_mut()
        .unwrap()
        .codigo = 0;
    assert!(validate(&bad).is_err());
    let mut bad = ir();
    bad.contratos[0].erros.clear();
    assert!(validate(&bad).is_err());
}
#[test]
fn catches_injected_flags_on_user_operations() {
    let mut bad = ir();
    bad.contratos[0].funcoes[1].instrucoes[0].injetada = true;
    assert!(validate(&bad).is_err());
}
#[test]
fn catches_guard_removal_and_delivery_policy_changes() {
    let source = r#"contrato C { estados { Aberto; Encerrado; }
       regra Encerrado de Aberto por dono;
       variavel dono: endereco = "0x1111111111111111111111111111111111111111";
       funcao fechar() quando Aberto somente dono { mudar para Encerrado; }
    }"#;
    let valid = analyze(&parse(source).unwrap()).unwrap().ir;
    let mut bad = valid.clone();
    bad.contratos[0].funcoes[0].instrucoes.remove(0);
    assert!(validate(&bad).is_err());
    let mut bad = valid;
    bad.contratos[0].funcoes[0].somente = None;
    assert!(validate(&bad).is_err());
}
#[test]
fn catches_forged_call_target_arity_and_result_type() {
    let source="contrato C { funcao id(n: numero) -> numero { retornar n; } funcao f() -> numero { retornar id(1); } }";
    let valid = analyze(&parse(source).unwrap()).unwrap().ir;
    for change in 0..3 {
        let mut bad = valid.clone();
        let Operacao::Retornar { valor: Some(e) } =
            &mut bad.contratos[0].funcoes[1].instrucoes[0].operacao
        else {
            panic!()
        };
        let ExprKindIR::Chamada { modulo, args, .. } = &mut e.kind else {
            panic!()
        };
        match change {
            0 => *modulo = "Desconhecido".into(),
            1 => args.clear(),
            _ => e.tipo = Some(Type::Logico),
        }
        assert!(validate(&bad).is_err());
    }
}
#[test]
fn canonical_validation_rechecks_cei_after_forged_reordering() {
    let valid = analyze(
        &parse(
            r#"contrato C {
        variavel x: numero = 1;
        variavel destino: endereco = "0x1111111111111111111111111111111111111111";
        funcao f() { x = 0; transferir 1 para destino; }
    }"#,
        )
        .unwrap(),
    )
    .unwrap()
    .ir;
    let mut bad = valid;
    bad.contratos[0].funcoes[0].instrucoes.swap(0, 1);
    assert!(validate(&bad).is_err());
}
