use contrato_simples::{
    ast::{Type, Value},
    middle::{analyze, ir::Operacao, passes::MAQUINA_DE_ESTADOS, validate},
    parse,
};

const ENTREGA: &str = include_str!("../examples/entrega_parcial.contrato");

#[test]
fn entrega_parcial_preserva_autorizacao_e_transicao_condicional_na_ir() {
    let ir = analyze(&parse(ENTREGA).unwrap()).unwrap().ir;
    let [envio, entrega, aceite] = ir.funcoes.as_slice() else {
        panic!("esperadas três etapas");
    };

    assert_eq!(envio.somente.as_deref(), Some("transportadora"));
    assert_eq!(entrega.somente.as_deref(), Some("transportadora"));
    assert_eq!(aceite.somente.as_deref(), Some("cliente"));
    assert_eq!(aceite.quando.as_deref(), Some("Entregue"));
    assert_eq!(ir.regras_de_transicao[0].destino, "Aceito");

    let [parametro] = entrega.parametros.as_slice() else {
        panic!("esperado um parâmetro");
    };
    assert_eq!(parametro.nome, "unidades");
    assert_eq!(parametro.tipo, Type::Numero);

    let [guarda, minimo, maximo, subtracao, bloco] = entrega.instrucoes.as_slice() else {
        panic!("esperados guarda, verificações, subtração e bloco condicional");
    };
    assert!(matches!(&guarda.operacao, Operacao::ExigirEstado { estado } if estado == "Enviado"));
    assert!(matches!(minimo.operacao, Operacao::Exigir { .. }));
    assert!(matches!(maximo.operacao, Operacao::Exigir { .. }));
    assert!(matches!(
        &subtracao.operacao,
        Operacao::Subtrair { destino, valor } if destino == "unidades_pendentes"
            && valor.valor == Value::Referencia("unidades".into())
            && valor.tipo == Type::Numero
    ));

    let Operacao::Se { entao, senao, .. } = &bloco.operacao else {
        panic!("esperado bloco condicional");
    };
    assert!(matches!(
        entao.as_slice(),
        [passo] if matches!(&passo.operacao, Operacao::MudarEstado { estado } if estado == "Entregue")
    ));
    assert!(senao.is_empty());
}

#[test]
fn rejeita_atalho_para_aceito_dentro_de_um_se() {
    let fonte = ENTREGA.replace("mudar para Entregue", "mudar para Aceito");
    let linha = fonte
        .lines()
        .position(|l| l.trim() == "- mudar para Aceito")
        .unwrap()
        + 1;
    let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();

    for trecho in ["exige quando: Entregue", "exige somente: cliente"] {
        assert!(
            erros.iter().any(|erro| erro.passe == MAQUINA_DE_ESTADOS
                && erro.linha == linha
                && erro.mensagem.contains(trecho)),
            "{erros:?}"
        );
    }
}

#[test]
fn rejeita_aceite_sem_o_cliente_correto() {
    for autorizacao in ["", "    somente: transportadora\n"] {
        let fonte = ENTREGA.replace("    somente: cliente\n", autorizacao);
        let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();
        assert!(erros
            .iter()
            .any(|e| e.mensagem.contains("exige somente: cliente")));
    }
}

#[test]
fn rejeita_regra_com_chamador_invalido_ou_estado_desconhecido() {
    for (original, alterado, esperado) in [
        (
            "chamador cliente",
            "chamador unidades_pendentes",
            "deve ser uma variável endereco",
        ),
        (
            "origem Entregue",
            "origem Desconhecido",
            "'Desconhecido' da regra de transição não declarado",
        ),
    ] {
        let fonte = ENTREGA.replace(original, alterado);
        let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();
        assert!(
            erros.iter().any(|e| e.mensagem.contains(esperado)),
            "{erros:?}"
        );
    }
    let fonte = ENTREGA.replace("somente: cliente", "somente: unidades_pendentes");
    let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();
    assert!(erros.iter().any(|e| e
        .mensagem
        .contains("'somente' exige uma variável do contrato do tipo endereco")));
}

#[test]
fn rejeita_aceito_como_estado_inicial_e_alteracao_do_cliente() {
    let fonte = ENTREGA
        .replace("  - AguardandoEnvio\n", "  - Aceito\n  - AguardandoEnvio\n")
        .replace("  - Entregue\n  - Aceito\n", "  - Entregue\n");
    let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();
    assert!(erros.iter().any(|e| e
        .mensagem
        .contains("é protegido e não pode ser o estado inicial")));

    let fonte = ENTREGA.replace(
        "      - mudar para Enviado",
        "      - definir cliente como transportadora\n      - mudar para Enviado",
    );
    let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();
    assert!(erros.iter().any(|e| e
        .mensagem
        .contains("chamador 'cliente' da regra de transição não pode ser alterado")));
}

#[test]
fn valida_politica_tambem_na_ir() {
    let mut ir = analyze(&parse(ENTREGA).unwrap()).unwrap().ir;
    ir.funcoes.last_mut().unwrap().somente = Some("transportadora".into());
    let anomalias = validate::validate(&ir).err().unwrap();
    assert!(anomalias
        .iter()
        .any(|a| a.mensagem.contains("exige somente: cliente")));
}

#[test]
fn analisa_efeitos_e_interacoes_por_caminho() {
    const FONTE: &str = r#"contrato: Controle
variaveis:
  total: numero = 0
  conta: endereco = "0x1111111111111111111111111111111111111111"
funcoes:
  executar:
    parametros:
      - enviar: logico
    passos:
      - se enviar:
        - transferir 1 para conta
      senao:
        - somar 1 em total
"#;
    let ir = analyze(&parse(FONTE).unwrap()).unwrap().ir;
    assert!(ir.funcoes[0].protegida_contra_reentrancia);

    let fonte = format!("{FONTE}      - somar 2 em total\n");
    let erros = analyze(&parse(&fonte).unwrap()).unwrap_err();
    assert!(erros
        .iter()
        .any(|e| e.mensagem.contains("ocorre após a interação externa")));
}
