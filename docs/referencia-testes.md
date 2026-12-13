# Referência dos testes: entradas, chamadas e resultado esperado

Este documento explica todas as funções dos testes Rust e os helpers JavaScript
da validação Solidity/EVM. O funcionamento dos algoritmos do compilador fica
nas referências de front-end e pipeline.
Para começar pela linguagem e pelos algoritmos, leia
[referencia-frontend.md](referencia-frontend.md).

## Como cada teste decide se o compilador está correto

Há dois padrões principais:

1. **Entrada válida:** a função do compilador deve devolver `Ok`; o teste usa
   `unwrap` e inspeciona partes da AST ou do resultado com `assert_eq!` e
   `matches!`. A prova do teste está no resultado comparado, não apenas no fato
   de o programa terminar sem erro.
2. **Entrada inválida:** o resultado deve ser `Err`; o teste usa `unwrap_err` ou
   `expect_err` e procura a mensagem esperada. Nos testes da CLI também se exige
   código de saída diferente de zero e ausência de JSON em stdout.

Testes do parser podem aprovar um texto que o verificador rejeitará: cada suíte
verifica uma responsabilidade diferente. Um arquivo com `exigir 1;` segue a
sintaxe da linguagem, mas sua condição não é lógica, portanto a semântica deve
rejeitá-lo.

## Suítes e funções


As funções marcadas `#[test]` são encontradas e executadas pelo Cargo. Uma
asserção falsa ou um `unwrap` sobre erro faz o teste falhar. `include_str!`
embute exemplos na compilação dos testes, e `replace` cria entradas alteradas
sem modificar o arquivo original do exemplo.

```sh
cargo test --locked --test frontend
cargo test --locked --test semantic
```

### Funções de teste em `tests/frontend.rs`

| Teste | O que demonstra |
|---|---|
| `parses_program_with_library_contract_and_nested_control_flow` | AST com biblioteca, contrato, import, parâmetros, `se`/`senao`, `enquanto` e retorno. |
| `expressions_preserve_precedence_and_qualified_calls` | Nós de comparação/multiplicação e chamada qualificada conservam sua estrutura. |
| `parses_local_variables_unary_logic_transfer_calls_and_empty_return` | Locais, precedência aritmética, unários/lógicos, transferência, chamada como comando e retorno vazio. |
| `counter_preserves_tree_order_and_source_spans` | Ordem de funções/comandos e correspondência entre span e trecho do contador. |
| `accepts_types_literals_comments_and_line_endings` | Tipos/literais, Unicode/escapes, comentários, CRLF e ausência de quebra final. |
| `rejects_malformed_documents_with_location` | Várias entradas sintaticamente inválidas produzem mensagem do Pest com localização. |
| `parser_builds_syntax_tree_without_semantic_validation` | `parse` constrói AST de referência inexistente sem tentar fazer a verificação de nomes. |
| `accepts_empty_program_and_large_integer_literal` | A gramática aceita programa vazio e literal grande; regras semânticas vêm depois. |
| `cli_reports_invalid_file_without_json_output` | Executa o binário com arquivo inexistente; espera falha, stdout vazio e diagnóstico em stderr. |
| `ast_can_be_deserialized_from_json` | Serializar e desserializar `Program` conserva a AST. |

### Funções de `tests/semantic.rs`

O auxiliar privado `verify(source)` chama `parse`, exige sintaxe válida e passa
seu resultado a `verify_program`; assim os testes abaixo isolam regras
semânticas, sem confundir falha de sintaxe com falha de tipos.

| Teste | O que demonstra |
|---|---|
| `accepts_imported_library_calls_recursion_and_nested_scopes` | Aceita chamadas importadas, recursão, variáveis locais, laço e literal de endereço em comparação. |
| `cli_does_not_emit_ast_json_for_semantically_invalid_program` | Cria arquivo temporário com `exigir 1`, executa a CLI, remove o arquivo e exige falha sem AST em stdout. |
| `validates_imports_modules_and_duplicate_declarations` | Acumula erros de módulos/imports/variáveis/funções duplicados e biblioteca inexistente. |
| `only_imported_library_modules_can_be_called_qualifiably` | Um contrato não pode ser importado e chamado como se fosse biblioteca. |
| `rejects_duplicate_parameters_and_locals_in_the_same_scope` | Rejeita parâmetros repetidos e variáveis locais repetidas no mesmo bloco. |
| `checks_names_types_operators_conditions_and_assignments` | Detecta nome inexistente, inicializador incompatível, condição não lógica e soma com lógico. |
| `checks_function_call_resolution_arity_and_argument_types` | Verifica resolução da função, quantidade de argumentos e tipos dos argumentos. |
| `checks_return_shapes_transfer_types_and_void_call_usage` | Verifica forma/tipo de retornos e valor numérico de transferência. |
| `nested_lexical_scopes_allow_shadowing_but_hide_inner_symbols_after_block` | Permite sombrear em bloco interno e preserva a visibilidade externa. |
| `rejects_numbers_outside_uint256_and_invalid_address_literals` | Rejeita literal numérico acima do máximo e texto inválido em contexto de endereço. |
| `symbol_table_pushes_pops_and_resolves_lexical_shadowing` | Exercita diretamente a pilha, o sombreamento e a preservação da raiz. |
| `requires_return_on_every_path_and_rejects_dead_statements` | Rejeita ausência de retorno, retorno só em um ramo e comandos após retorno total; aceita retorno num ramo seguido de retorno para o caminho restante. |
| `initializers_only_read_previously_initialized_state_and_do_not_call_functions` | Aceita referência a variável anterior; rejeita autorreferência, referência futura e chamada de função no inicializador. |
| `uint256_rejects_negation_and_forged_non_decimal_literals` | Rejeita `-1` pela semântica e AST construída programaticamente com literal vazio, negativo, não decimal, hexadecimal ou com zeros à esquerda. |
| `parameters_share_function_scope_but_nested_blocks_can_shadow_them` | Corpo principal não pode redeclarar parâmetro; bloco interno pode sombrear sem alterar o tipo visível após seu fechamento. |
| `libraries_cannot_use_contract_guards_or_transfer_ether` | Biblioteca não pode declarar `quando`, `somente` nem transferência, mesmo com argumento corretamente tipado. |
| `delivery_policy_survives_migration_to_v3_including_nested_branches` | Aceita o exemplo da entrega e rejeita mudança para `Aceito` sem origem/autorização exigidas, alteração do chamador global, chamador de tipo errado, origem inexistente e destino protegido como inicial. |
| `state_and_authorization_references_must_exist_and_have_the_right_type` | Rejeita guarda/transição para estado ausente, autorização numérica e estados duplicados. |

Os testes são exemplos verificáveis, não uma prova de correção para todos os
programas. O nome de um teste não substitui suas asserções; ao apresentá-lo,
mostre a entrada e o resultado que ele efetivamente confere.


## Roteiro para demonstrar um teste ao professor

```sh
cargo test --locked --test frontend expressions_preserve_precedence_and_qualified_calls -- --exact
cargo test --locked --test semantic checks_function_call_resolution_arity_and_argument_types -- --exact
```

No primeiro comando, mostre o fonte `COMPLEX_PROGRAM`, a chamada de `parse` e as
asserções que inspecionam o operador e a chamada na AST. No segundo, mostre as
chamadas com argumento lógico em lugar de número, argumento ausente e função
inexistente, e depois as mensagens procuradas pelo teste.

`--locked` impede atualizar `Cargo.lock` para resolver dependências diferentes;
`--test` escolhe o arquivo de integração; o nome seguinte filtra o teste;
`-- --exact` encaminha ao executor Rust a exigência de nome exato.

`cargo test` recompila o necessário e executa o compilador dentro dos testes;
ele não publica contrato em blockchain. Os testes que criam arquivos temporários
os removem depois de executar a CLI. As suítes não precisam modificar exemplos
originais para fabricar uma falha.

## Como avaliar cobertura sem exagerar as conclusões

- Parser: a AST tem os nós certos, a precedência é correta e fontes malformados
  são rejeitados com posição.
- Semântica: nomes, escopos, operadores, imports, chamadas e retornos seguem as
  regras implementadas.
- CLI: falhas chegam ao stderr e não são apresentadas como AST bem-sucedida.
- Serialização: a estrutura da AST sobrevive à ida e volta por JSON.

Esses pontos não demonstram, por si, que um Solidity gerado compilou ou executou,
nem que todo contrato possível é seguro; essas propriedades exigem suas próprias
suítes e comandos de validação.

## Middle-end: `tests/middle.rs`

As funções auxiliares são `analyze_source`, que chama `parse` e `analyze` e exige
sucesso; `failure`, que exige erro com determinado trecho; e `contract`, que
monta o texto de um cofre com variáveis e uma função para inserir comandos a
testar. Não são testes separados porque não possuem `#[test]`.

| Teste | O que confere |
|---|---|
| `typed_ir_covers_full_pipeline_and_mutability` | Registra os cinco passes em ordem, resolve tipo de inicializador e classifica funções pura, de leitura e de escrita. |
| `caller_and_local_shadowing_have_distinct_resolved_ids` | Storage, parâmetro e local homônimos ganham IDs distintos; retorno referencia o parâmetro correto. |
| `permits_local_arithmetic_before_checks_because_locals_are_not_storage` | Calcular/alterar local antes de `exigir` não conta como escrita persistente para CEI. |
| `rejects_state_effect_after_transfer_and_check_after_effect` | Rejeita escrita global após transferência e verificação após escrita global. |
| `checks_separate_paths_then_merges_at_following_instruction` | Aceita efeitos em ramos exclusivos, mas rejeita escrita posterior quando algum caminho já transferiu. |
| `terminated_branch_does_not_contaminate_following_path` | Ramo que transferiu e retornou não torna inválida escrita em outro caminho que continuou. |
| `loops_consider_effects_of_later_iterations` | Rejeita laço cuja próxima iteração escreveria após envio; aceita laço que só altera locais. |
| `propagates_effects_through_calls_and_recursive_fixed_point` | Chamadas recursivas propagam escrita e chamadas indiretas propagam leitura de storage. |
| `effectful_call_after_transfer_is_rejected` | Chamada indireta que escreve após transferência também viola CEI. |
| `effectful_calls_are_only_allowed_as_isolated_commands` | Rejeita chamada que escreve em inicializador local, condição e retorno de outra função. |
| `library_calls_are_qualified_and_address_literals_typed_contextually` | Chamada carrega módulo resolvido e texto em comparação com endereço recebe tipo `Endereco`. |
| `injects_state_and_authorization_guards_and_preserves_delivery_policy` | Guardas são injetadas no início, autorizador usa ID global correto e catálogo inclui erros de estado/autorização. |
| `rejects_bypass_inside_nested_conditional_and_mutation_of_policy_owner` | Regra global se mantém dentro de condicional e seu endereço autorizador não pode ser substituído. |
| `unreachable_states_and_repeated_transitions_fail_at_state_pass` | Rejeita estado inalcançável, mudanças sequenciais e mudança em laço. |
| `all_writing_entry_points_share_lock_when_any_function_can_transfer` | Envio ativa trava de todas as entradas de escrita, inclusive chamada indireta; leitura não recebe flag de escrita; catálogo contém os erros do envio. |
| `zero_transfer_is_warning_not_compilation_failure` | Transferência literal zero produz aviso e não erro fatal. |
| `error_codes_are_unique_across_modules_and_nested_blocks` | Códigos são sequenciais e únicos ao percorrer biblioteca, contrato e bloco interno. |
| `invalid_ast_is_reported_instead_of_panicking_at_lowering_boundary` | Versão de AST adulterada gera `Err` em `lower`, sem panic. |
| `transition_limit_includes_helpers_recursion_and_loop_calls` | Limite de mudanças também inclui helpers, recursão e chamada dentro de laço. |

## Validação estrutural: `tests/ir.rs`

O auxiliar `ir` produz uma IR válida do programa usado como base; os testes
clonam essa estrutura, adulteram um dado e exigem que `validate` detecte a
incoerência. Esse padrão verifica a fronteira pública da IR, que pode ser
construída por outro código Rust sem passar pela CLI.

| Teste | Adulteração que deve ser rejeitada |
|---|---|
| `validates_canonical_ir_and_detects_wrong_version_or_stage_order` | Versão de IR ou ordem dos passes incorreta; também confirma aceitação da IR original. |
| `refuses_omitted_or_repeated_passes` | Lista vazia ou passe repetido. |
| `catches_forged_operand_type_and_missing_reference` | Tipo de expressão falso ou referência a ID inexistente. |
| `catches_duplicate_symbol_ids_and_wrong_scope_binding` | ID duplicado e referência a parâmetro de outra função. |
| `catches_mutability_and_lock_metadata_tampering` | Função de escrita marcada pura e flags de trava/proteção incoerentes. |
| `catches_error_code_and_catalog_tampering` | Código de erro inválido ou catálogo removido. |
| `catches_injected_flags_on_user_operations` | Operação do usuário marcada como se fosse injetada. |
| `catches_guard_removal_and_delivery_policy_changes` | Guarda removida ou autorização da função retirada em destino protegido. |
| `catches_forged_call_target_arity_and_result_type` | Módulo de chamada inexistente, argumentos removidos ou tipo de retorno adulterado. |
| `canonical_validation_rechecks_cei_after_forged_reordering` | Reordenação de IR válida para colocar transferência antes da escrita. |

## Emissão: `tests/backend_solidity.rs`

O auxiliar `generated` chama `parse`, `middle::analyze` e `backend::emit`,
exigindo sucesso nos três. Os testes de texto não dependem de Node; um teste
separado, marcado `#[ignore]`, invoca um compilador Solidity real.

| Teste | O que confere |
|---|---|
| `emits_deterministic_solidity_from_final_ir` | Mesma entrada gera mesmo texto, pragma/licença corretos, construtor e separação entrada pública/corpo interno; contador não recebe `receive` desnecessário. |
| `preserves_scopes_text_bytes_and_solidity_reserved_names` | Nomes reservados são prefixados, locais homônimos têm nomes por ID e texto UTF-8/escapes é preservado na saída. |
| `uses_integer_arithmetic_and_parenthesized_precedence` | Expressão gerada conserva parênteses, coerção numérica `uint256` e função pura. |
| `emits_libraries_recursion_control_flow_and_calls` | Fonte contém biblioteca, recursão, chamada qualificada, `while`, `else`, `&&` e `||`. |
| `transfers_evaluate_arguments_once_check_ether_and_observe_failure` | Fonte contém recebimento de Ether, temporários, saldo real, `.call`, erro de falha e proteção das entradas. |
| `shared_lock_protects_every_public_entry_and_preserves_internal_calls` | Escritas públicas recebem proteção compartilhada, chamadas legítimas usam implementação interna e leitura continua com `view`. |
| `rejects_wrong_ir_version_and_missing_passes_before_emission` | Backend rejeita IR com versão inválida ou sem passes. |
| `rejects_noncanonical_numbers_in_programmatically_built_ir` | IR adulterada com números não decimais, vazios ou com zeros à esquerda é rejeitada antes de emitir fonte Solidity inválida. |
| `protected_transition_rechecks_policy_at_the_point_of_write` | Confere guardas de entrada e nova verificação de origem/chamador imediatamente antes da transição protegida. |
| `generated_examples_compile_with_solc_0820` | Teste opcional: confere versão exata do pacote `solc`, gera exemplos/casos especiais e exige compilação real sem diagnósticos de severidade `error`. |

O último teste lê `SOLC_JS`, inicia `node` com um pequeno script, envia Standard
JSON pela entrada padrão e confere o código de saída. Ele é ignorado na suíte
padrão para não instalar npm nem exigir Node em todo `cargo test`; rode-o
explicitamente após instalar as ferramentas Solidity descritas no guia geral.

## Interface real: `tests/cli.rs`

`SourceFile::new` cria fonte temporária com PID e contador atômico para evitar
colisões entre testes. `SourceFile::drop`, implementação de `Drop`, remove o
arquivo automaticamente ao sair de escopo. O auxiliar `run` inicia o binário
construído pelo Cargo e captura saída/código de término.

| Teste | O que confere |
|---|---|
| `help_succeeds_and_unknown_options_fail_without_program_output` | Ajuda funciona; opções desconhecidas/argumentos ausentes falham com uso no stderr e stdout vazio. |
| `every_current_example_supports_ast_ir_and_solidity_modes` | Todos os exemplos válidos funcionam em AST, IR e Solidity; JSON tem campo de versão e fonte tem pragma correto. |
| `invalid_syntax_and_types_never_emit_partial_output_in_any_mode` | Fonte inválida sintaticamente ou semanticamente falha sem saída parcial em qualquer modo. |
| `security_examples_fail_in_middle_end_and_solidity_modes` | Exemplos de segurança passam somente pela AST de front-end e são rejeitados no passe correto em `--ir`/`--sol`. |

Essa distinção de modos é intencional: AST aprovada significa que o texto tem
nomes/tipos válidos; só a IR final inclui as análises avançadas que a geração de
Solidity exige.

## Integração Solidity/EVM: `tools/solidity/validate.mjs`

Esse script vai além de procurar pedaços de texto na saída: chama a CLI Rust,
compila Solidity com `solc` 0.8.20 e executa contratos numa EVM em memória do
Ganache. Usa contas de teste determinísticas e provider EIP-1193 local, sem
abrir servidor RPC ou usar carteira/fundos reais. As versões das três
ferramentas (`solc`, `ethers`, `ganache`) estão fixadas em `package.json` e no
lockfile dessa pasta.

```sh
npm --prefix tools/solidity ci
npm --prefix tools/solidity test
```

O primeiro comando instala as dependências; o segundo executa `node validate.mjs`.
O script precisa de `cargo` e `node` no PATH. Ele cria uma pasta temporária para
os fontes `.contrato`, executa os testes e a remove no `finally`, mesmo que
algum teste falhe. Outro `finally` encerra o provider em memória.

### Todas as funções JavaScript nomeadas

| Função | Entrada → saída | Chamadas, condições e falhas |
|---|---|---|
| `check` | Rótulo e condição → `undefined` | Usa `assert.ok`; se aprovada incrementa contador e imprime `ok`; falha interrompe o script com asserção. |
| `translate` | Fonte `.contrato` → texto Solidity | Cria arquivo temporário único e usa `execFileSync` para `cargo run --locked --quiet -- --sol caminho`; diretório de execução é a raiz e falha da CLI vira exceção. |
| `compile` | Fonte Solidity e rótulo → artefatos por contrato | Envia Standard JSON ao `solc` com EVM Shanghai e solicita ABI/bytecode; rejeita qualquer diagnóstico com severidade `error`; devolve os contratos do arquivo gerado. |
| `deploy` | Artefatos compilados, nome e signer → contrato Ethers | Confere se o artefato existe, usa `ContractFactory.deploy`, aguarda `waitForDeployment` e devolve instância conectada à conta local. |
| `revertData` | Erro Ethers/provider → bytes do erro | Procura dados nas formas `error.data`, `error.info.error.data` e `error.error.data`, aceitando string direta ou campo `result`; se nenhum contiver dados, relança o erro original. |
| `expectRevert` | Rótulo, callback da operação, interface, nome de erro e panic opcional → Promise sem valor | Executa callback; exige falha, decodifica com `parseError`, compara nome e eventualmente código numérico de panic; chama `check` para confirmar que a operação reverteu. |
| `main` | Nenhuma → Promise sem valor | Confere versão, compila exemplos, cria EVM/signers, prepara e executa cenários abaixo e encerra o provider no `finally`. |

Os callbacks anônimos de `filter`/`map` selecionam diagnósticos, nomes de
exemplos ou mensagens; os callbacks `() => contrato.funcao.staticCall(...)`
passados a `expectRevert` adiam a execução até o bloco `try` desse helper.
`staticCall` verifica uma execução simulada e seu resultado/erro; operações com
`await (await chamada()).wait()` enviam e confirmam transação na EVM local,
permitindo verificar persistência entre chamadas.

### Cenários executados dentro de `main`

| Grupo | Comportamento exigido |
|---|---|
| Ferramenta e exemplos | Versão `0.8.20` exata e compilação de cada `.contrato` válido na raiz de `examples/`. |
| Persistência | Contador começa em zero e mantém incremento após transação confirmada. |
| Aritmética | Divisão literal é inteira; subtração negativa/overflow revertem com `Panic(0x11)` e divisão por zero com `Panic(0x12)`; inclui operações constantes e curto-circuito que evita avaliar divisão por zero. |
| Condição | `exigir` falso reverte com `CS_CondicaoNaoAtendida`. |
| Saldo de Ether | Envio sem fundos reverte; `receive` permite financiar o contrato com Ether de teste. |
| Destino que falha | Contrato destinatário que rejeita recebimento produz `CS_TransferenciaFalhou`. |
| Estado e autorização | Chamador errado e estado incorreto revertem com erros específicos. |
| Reentrância | Destinatário tenta chamar entrada de envio, escrita, leitura e função constante; todas rejeitam reentrada com `CS_ChamadaReentrante`; chamada interna legítima continua funcionando e a trava é liberada após concluir. |
| Entrega parcial | Não permite registrar antes de enviar, transportadora correta envia, parcial não habilita aceite, quantidade acima do restante falha, só cliente aceita entrega completa e aceite não se repete. |
| Rechecagem no ponto da transição | Instrumenta uma cópia do Solidity para alterar o estado depois da guarda inicial e exige que a política reconferida no momento da mudança rejeite o estado incorreto. |

### Contratos Solidity auxiliares embutidos no script

Esses contratos não são saída do transpilador; são destinatários criados para
provocar os comportamentos que se quer verificar:

- **`Rejector.receive`:** sempre reverte ao receber Ether; testa o tratamento
  de falha do destinatário.
- **`Probe.configure`:** guarda endereço/payload da chamada a tentar e limpa os
  indicadores da tentativa anterior.
- **`Probe.receive`:** marca que recebeu a chamada, tenta reentrar com
  `target.call(payload)` e guarda sucesso/dados do erro; permite inspecionar se
  a trava rejeitou a reentrada sem fazer o próprio probe reverter.

O script termina imprimindo o número de verificações aprovadas. Sucesso nesse
conjunto fornece evidência de compilação e comportamento dos cenários testados;
não prova segurança universal de qualquer contrato que a linguagem aceite.
