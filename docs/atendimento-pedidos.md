# Origem dos pedidos e mudanças realizadas

## Histórico conferido no GitHub

A branch de partida desta correção é `v3_Reformulada`, em
[`ee93367`](https://github.com/lucena564/compiladores/commit/ee933676675694b807d3090c08d5f82e9d3e4df7),
do Matheus; a nova branch é `codex/revisao-v3-e-guia`.

| Autor e origem | Contribuição observada |
|---|---|
| Antônio Lucena — `c025b0e` | Commit inicial do projeto |
| Antonio Lucena — `9bb405e` e `8cf4b32` em `middle-end` | Implementação dos passes semânticos/de segurança e guia de teste manual |
| Antônio Lucena — [`10320f5`, PR #1](https://github.com/lucena564/compiladores/pull/1) | Incorporação do middle-end e documentação à `main`; portanto essa parte já estava na principal |
| Júlio César — `a53979c`, `5a67969`, `bc2a456` | Tabela de símbolos, verificação e testes iniciais |
| Gabriel Wamat — [`93f24c8`](https://github.com/lucena564/compiladores/commit/93f24c889ec65454f5ba4d423eec0509033c280d) em `main` | Regras de entrega, parâmetros, autorização, transições condicionais e exemplos |
| Matheus — `809539b` e `ee93367` em `v3_Reformulada` | Handoff do backend e nova AST v3, com expressões, bibliotecas, escopos e controle de fluxo |

`v3_Reformulada` divergiu antes do commit de Gabriel: tinha a nova linguagem,
mas não suas regras de entrega. A solução foi portar explicitamente essas
regras para a AST/IR atuais; não substituir a nova linguagem pelo parser antigo.
Os históricos continuam distintos, e esta branch tem como ancestral direto a
branch indicada pelo usuário.

O PR #1 não tinha comentários de revisão associados retornados pelo GitHub;
os avisos concretos localizados estavam nos documentos e no isolamento do
middle-end. O usuário confirmou que `v3_Reformulada` era a branch correta.
Não atribuímos ao professor um texto externo que não foi fornecido: os pedidos
recuperados são os comportamentos implementados na `main` e as perguntas
registradas no handoff do colega.

## Matriz de atendimento

| Pedido/impedimento encontrado | Resolução | Evidência |
|---|---|---|
| Middle-end v2 incompatível com AST v3 e desativado | IR v2 nova, expressões tipadas, símbolos por ID, chamadas resolvidas, blocos e API `analyze(&Program)` | `tests/middle.rs`, `tests/ir.rs` e CLI `--ir` |
| Regras da entrega ausentes na v3 | Estados, `quando`, `somente`, política global e `mudar para` na sintaxe com chaves | `examples/entrega_parcial.contrato`; regressões em `tests/semantic.rs` e `tests/middle.rs` |
| Aceite só após entrega e pelo cliente, inclusive dentro de `se` | Política verificada recursivamente e conservada na IR; conferida também no ponto da transição no Solidity | Testes de atalho, autorização, imutabilidade do cliente e IR adulterada; execução EVM da entrega |
| Estados protegidos como iniciais e alteração do cliente | Rejeição semântica; identificação do símbolo global evita confundir sombreação local | Teste `delivery_policy_survives_migration_to_v3_including_nested_branches` |
| CEI linear insuficiente para condições, laços e chamadas | Análise por caminhos e ponto fixo dos efeitos transitivos; iterações posteriores consideradas | 19 testes de middle-end, incluindo branches, loops e recursão |
| Múltiplas transições ocultas em helpers/recursão/laços | Contagens transitivas saturadas 0/1/2 e rejeição de transição repetível em laço | Teste `transition_limit_includes_helpers_recursion_and_loop_calls` |
| Funções com retorno faltando e comandos após retorno | Retorno exigido em todos os caminhos e detecção de código inalcançável | Regressões em `tests/semantic.rs` |
| Tipo numérico indefinido/negativos e literais forjados | `numero` definido como uint256; rejeição de negação, fora do intervalo e decimal não canônico | Testes semânticos e de fronteira do backend |
| Inicializadores com ordem/ciclos/chamadas | Somente variáveis globais anteriores e expressões sem chamadas; construtor preserva ordem | Teste `initializers_only_read_previously_initialized_state_and_do_not_call_functions` |
| Segurança dependente de flags da IR | Validação canônica reconstrói e verifica programa, reaplica passes e confere tipos/IDs/metadados | 10 testes de IR adulterada |
| Backend inexistente e perguntas abertas de tradução | Emissor de fonte Solidity 0.8.20 e decisões explícitas em documento separado | `src/backend/`, `docs/decisoes-solidity.md` e testes de compilação real |
| Visibilidade, nomes, tipos, textos e endereços | Storage privado, wrappers públicos, corpos internos, nomes codificados e IDs, escapes por bytes e conversões de endereço | Testes backend e compilação de seis exemplos |
| Contabilidade confundida com fundos e envio sem entrada de Ether | `receive` para contratos com interação, quantidade em wei, check de saldo EVM e retorno de `.call` conferido | Testes EVM de financiamento, saldo insuficiente e destinatário que falha |
| Trava só nas funções que transferem | Trava compartilhada em todas as entradas públicas de escrita, recusa também de reentrância em leitura/puras | Testes EVM de reentrada na mesma função e em outras entradas |
| Chamadas internas versus mutex | Wrappers adquirem trava e corpos internos compõem funções sem readquiri-la; guardas permanecem no corpo | Teste EVM de chamada interna legítima, persistência e liberação da trava |
| Exemplos antigos em sintaxe YAML | Exemplos válidos e inválidos migrados para chaves; carteira e entrega recuperadas | Teste CLI nos três modos e EVM/solc para todos os seis exemplos válidos |
| Documentação só faria sentido depois das correções | Guia final separado do README, com execução, linguagem, árvore de chamadas, condições e todas as funções | `docs/guia-apresentacao.md` e referências incorporadas |

## Decisões que estavam abertas no handoff

O handoff alertava que suas decisões em aberto não eram funcionalidades
previamente aprovadas. A implementação agora escolhe e registra os comportamentos
em [decisoes-solidity.md](decisoes-solidity.md): versão exata 0.8.20, MIT, storage
privado, wrappers públicos, inicialização ordenada, receive condicionado às
interações, quantidade em wei, .call com falha observável, nomes codificados,
trava compartilhada, erros customizados e panics aritméticos nativos.

A compilação normal termina em fonte `.sol`; ABI, bytecode e transações só são
usados nas ferramentas locais de validação. Não houve implantação em blockchain
externa, integração com carteiras reais, alteração da `main` nem merge automático.

Os documentos de etapas anteriores e `src/beckend/backend.txt` permanecem como
registros históricos; seus banners apontam para o guia atual. O README não foi
reescrito, conforme a preferência do usuário.

## Validação final

| Suíte | Resultado |
|---|---|
| Front-end | 10 testes passaram |
| Semântica | 18 testes passaram |
| IR | 10 testes passaram |
| Middle-end | 19 testes passaram |
| Backend Rust | 9 testes passaram; 1 opcional de solc ignorado na execução padrão e executado separadamente com sucesso |
| CLI | 4 testes passaram |
| Total Rust padrão | 70 passaram, 0 falharam, 1 opcional ignorado |
| Compilação e EVM locais | 47 verificações passaram; os seis exemplos válidos compilam em solc 0.8.20 |
| Exemplo completo do guia | Gerou Solidity e compilou com solc 0.8.20 |
| Formatação e espaços | `cargo fmt --all -- --check` e `git diff --check` |
| Documentação | Inventário de 123 funções/métodos de `src`, 80 funções/métodos em testes Rust e 7 funções JavaScript, além dos auxiliares Solidity |

A validação EVM inclui uma cópia instrumentada da saída para isolar a rechecagem
pontual de estado protegido; essa instrumentação existe apenas no teste, e o
cenário de múltiplas mudanças já é recusado estaticamente no código-fonte normal.

## Preservação do trabalho local

O checkout original estava em `middle-end`, com alterações não commitadas em
arquivos de AST, gramática, middle-end e documentação, além de arquivos locais
não rastreados. A correção foi construída e testada num clone separado em
`/private/tmp/compiladores-revisao-20261213`, sem incluir nem sobrescrever essas
alterações. O resultado publicável está na nova branch; para estudar sem afetar
o checkout original, use o clone separado sugerido no guia.
