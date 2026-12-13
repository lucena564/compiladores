# Decisões de tradução para Solidity

Este documento descreve o backend implementado em `src/backend/`, não uma etapa
de implantação: `backend::emit` recebe a IR final e devolve o texto de um arquivo
`.sol`; não envia transações, não implanta contratos e não calcula ABI/bytecode.

## Entrada e fronteira de validação

`emit(&ProgramIR) -> Result<String, Vec<BackendError>>` chama novamente
`middle::validate::validate` e exige os cinco passes, na ordem: tipagem, máquina de
estados, CEI, reentrância e tratamento de erros. Uma IR parcial, uma versão
incorreta ou metadados incompatíveis produzem diagnóstico com posição no fonte;
nenhum pedaço de Solidity é devolvido em caso de falha.

Bibliotecas e contratos aparecem no mesmo arquivo, na ordem de seus vetores na
IR; símbolos já têm IDs, expressões já têm tipos e chamadas já têm módulo de
destino, portanto o emissor não relê o `.contrato`, não consulta a tabela de
símbolos e não interpreta a AST.

## Tipos, nomes e literais

| Origem/IR | Solidity emitido | Decisão |
|---|---|---|
| `numero` | `uint256` | Inteiro não negativo de 256 bits; limite literal validado antes da emissão |
| `logico` | `bool` | `verdadeiro`/`falso` viram `true`/`false` |
| `texto` | `string` | Parâmetros, retornos e locais usam `string memory` |
| `endereco` | `address` | Conversão `payable(...)` apenas no ponto de transferência |
| Literal numérico | `uint256(N)` | Garante divisão inteira inclusive quando ambos os operandos são literais |
| Literal de endereço | `address(bytes20(hex"..."))` | Preserva exatamente os 20 bytes, sem depender do checksum do texto Solidity |
| Literal de texto | String ASCII com escapes | UTF-8 não ASCII usa `\xNN` por byte; aspas, barras e quebras são escapadas |
| Variável/parâmetro/local | `cs_v<ID>` | IDs resolvidos preservam sombreação e evitam nomes reservados |
| Contrato | `CS_Contract_<nome codificado>` | Prefixo exclusivo para contratos |
| Biblioteca | `CS_Library_<nome codificado>` | Prefixo exclusivo para bibliotecas |
| Função pública | `cs_fn_<nome codificado>` | Esta é a função que o consumidor do Solidity chama |
| Corpo interno | `cs_body_<nome codificado>` | Chamadas entre funções da origem apontam para este corpo |
| Estado | `CS_State.cs_state_<nome codificado>` | Enum separado dos dados persistentes |

Os nomes codificados mantêm letras e dígitos, dobram `_` e codificam outros bytes
como `_xNN_`; a transformação é determinística, evita colisões e impede que um
nome se transforme em código Solidity. Os nomes da linguagem permanecem na IR.

O cabeçalho é `// SPDX-License-Identifier: MIT` e `pragma solidity 0.8.20;`,
fixando a versão-alvo em vez de aceitar atualizações silenciosas de compilador.

## Storage e inicialização

Variáveis de contrato são `private`; a linguagem expõe consultas por funções,
sem criar getters públicos implicitamente. O construtor primeiro inicializa o
estado de ciclo de vida com o primeiro estado declarado e depois atribui os
valores das variáveis na ordem de declaração. A análise anterior impede chamadas
em inicializadores e referências para variáveis que ainda não foram inicializadas.
Bibliotecas não possuem variáveis persistentes.

Quando existem estados, o emissor cria `enum CS_State` e
`CS_State private cs_current_state`; a atribuição do estado inicial é explícita.
Mais de 256 estados é rejeitado, pois o enum Solidity tem esse limite.

## Funções e mutabilidade

Funções de contratos têm uma entrada `public` e um corpo `internal`; funções de
bibliotecas são `internal`. Não há funções de aplicação `payable`, nem herança,
eventos, parâmetros de construtor ou política de proprietário implícita. O corpo
interno usa a mutabilidade da IR: `Pura -> pure`, `Leitura -> view`,
`Escrita -> sem modificador`.

Chamadas de funções da mesma origem vão para `cs_body_<nome>`; chamadas de
bibliotecas importadas vão para `CS_Library_<módulo>.cs_body_<nome>`. Como as
funções de biblioteca são internas, não há dependência de implantação de uma
biblioteca externa nem link placeholder na fonte.

Os wrappers também seguem a mutabilidade, com uma exceção explícita: quando o
contrato precisa de trava, uma função semanticamente pura ganha um wrapper
`view`, porque esse wrapper lê a trava. O corpo continua `pure`. Assim, a IR
descreve os efeitos do programa e o wrapper acrescenta a defesa da fronteira
pública.

## Proteção compartilhada e chamadas internas

Se existir interação externa, todas as entradas públicas do contrato são
protegidas, inclusive funções que não transferem:

- Entradas de escrita aplicam `cs_non_reentrant`, que verifica a trava, ativa,
  executa o corpo e libera a trava.
- Entradas de leitura/puras verificam a trava e não escrevem nela.
- A função de recebimento também recusa entrada durante uma interação.
- Chamadas internas chamam o corpo diretamente e não tentam adquirir novamente
  a trava, preservando composição e recursão legítimas.

O modificador libera a trava mesmo quando o corpo retorna antes do fim, pela
semântica de modificadores de Solidity; uma reversão desfaz também a mudança da
trava. Guardas de estado e autorização ficam no corpo interno, portanto continuam
valendo quando uma função é chamada por outra função da origem.

Transições com política global também conferem novamente origem e chamador no
ponto exato da mudança de estado; assim, a implementação não depende apenas de
uma guarda executada anteriormente no início da função.

Essa defesa reduz a superfície representada pela linguagem; não constitui uma
prova geral de segurança de contratos EVM ou de código externo.

## Instruções, expressões e falhas

| Nó da IR | Tradução |
|---|---|
| `Declarar` | Declaração local com tipo e valor inicial |
| `Atribuir` | Atribuição ao símbolo resolvido |
| `Se` | `if (...) { ... } else { ... }`, com blocos recursivos |
| `Enquanto` | `while (...) { ... }`, reavaliando a condição em cada iteração |
| `Exigir` | `if (!(condição)) revert CS_CondicaoNaoAtendida(código);` |
| `Retornar` | `return expressão;` ou `return;` |
| `Chamar` | Chamada isolada, inclusive quando a função não devolve valor |
| `MudarEstado` | Rechecagem pontual de política protegida, quando existir, seguida de atribuição ao estado atual |
| `ExigirEstado` | Compara o estado atual e reverte com esperado/atual |
| `ExigirChamador` | Compara `msg.sender` com o endereço autorizado |
| `Transferir` | Avalia valor/destino uma vez, verifica fundos, faz `.call` e trata falha |

Expressões binárias são completamente parentizadas, mantendo a precedência da
AST/IR; `e` e `ou` viram `&&` e `||` com curto-circuito. Aritmética usa as
verificações nativas do Solidity 0.8.20: overflow, underflow e divisão por zero
revertem com os respectivos panics padrão. Não se injeta uma verificação de saldo
contábil que possa ser movida incorretamente através de expressões com efeitos.
A negação numérica é recusada porque `numero` é `uint256`; negação lógica é `!`.

Chamadas transitivamente mutantes são aceitas apenas como comandos isolados,
nunca dentro de expressões ou de argumentos; chamadas usadas em expressões são
puras/de leitura. Isso evita depender de uma ordem não garantida por Solidity
entre subexpressões com efeitos observáveis.

## Transferência e fundos

O valor de `transferir` é medido em **wei**. Uma variável da origem chamada
`saldo` representa apenas contabilidade e não deposita Ether nem equivale a
`address(this).balance`.

Contratos com interações têm `receive() external payable` para receber Ether
com calldata vazia; o recebimento aumenta o saldo EVM, sem alterar variáveis
contábeis da origem. As funções comuns continuam não pagáveis. Não há fallback
nem financiamento automático.

Cada transferência guarda o valor e o destino em temporários próprios, checa
`address(this).balance`, chama `payable(destino).call{value: valor}("")` e reverte
se o booleano de sucesso for falso. A execução do destinatário pode consumir gás
ou reverter; sua falha não é ignorada. Valor zero é permitido e pode disparar o
código do destinatário; endereço zero é sintaticamente válido e não é proibido
automaticamente pela linguagem.

## Catálogo de erros

| Erro | Parâmetros |
|---|---|
| `CS_EstadoInvalido` | estado esperado e estado atual, como `uint256` |
| `CS_ChamadorNaoAutorizado` | endereço esperado e `msg.sender` |
| `CS_CondicaoNaoAtendida` | código único do ponto de verificação |
| `CS_SaldoInsuficiente` | Ether disponível e quantidade necessária |
| `CS_TransferenciaFalhou` | endereço de destino e quantidade |
| `CS_ChamadaReentrante` | sem parâmetros |

Contratos usam o catálogo da IR final; em bibliotecas, que não têm esse campo na
IR, o catálogo deriva dos pontos de falha das instruções. Apenas os erros usados
são declarados. Panics aritméticos pertencem ao runtime Solidity, não a esse
catálogo customizado.

## Validação com o compilador real

Os testes Rust de `tests/backend_solidity.rs` verificam tradução, validação da
fronteira, IDs/escopos, tipos/literais, chamadas, controle de fluxo e proteção.
O teste de compilação real fica explicitamente ignorado por padrão para que
`cargo test --locked` não dependa de Node ou baixe pacotes.

```sh
npm install --prefix /tmp/contrato-solc --no-audit --no-fund solc@0.8.20
SOLC_JS=/tmp/contrato-solc/node_modules/solc \
  cargo test --locked --test backend_solidity generated_examples_compile_with_solc_0820 -- --ignored
```

Esse teste fixa a versão, passa os arquivos gerados à API standard JSON de
`solc-js` e pede bytecode para exercitar também a geração interna do compilador;
nenhum ABI/bytecode vira artefato de entrega e nenhuma transação é enviada.

Há também uma suíte de execução **exclusivamente local**, em
`tools/solidity/validate.mjs`, com dependências fixadas e lockfile:

```sh
cd tools/solidity
npm ci --no-audit --no-fund
npm test
```

Ela invoca o compilador Rust a partir da raiz, compila todos os exemplos válidos
e instancia uma EVM Ganache em memória pelo protocolo EIP-1193; não abre porta,
não usa RPC externo e usa apenas contas de teste descartáveis. Nesse ambiente,
verifica contador, entrega parcial e autorização, falhas de guarda/condição,
panics aritméticos dinâmicos e de literais, curto-circuito, falta de Ether,
destinatário que recusa envio e reentrância contra a própria função e outras
entradas de escrita/leitura/puras.

Um caso marcado como instrumentação modifica **somente uma cópia de teste do
Solidity** para simular estado alterado entre a guarda e a transição: comprova
que a rechecagem pontual reverte independentemente da guarda de entrada; a
linguagem atual já impede estaticamente esse cenário. Não modifica o emissor nem
os exemplos do repositório. O diretório temporário de fixtures é removido ao fim.

Em Node 24 no macOS ARM, Ganache pode avisar que usará sua implementação JavaScript
por falta do binário opcional de µWS; essa alternativa passou a suíte e não usa
sockets. A compilação de exemplos não demonstra que todo programa de tamanho
arbitrário cabe nos limites do compilador/EVM; por exemplo, muitos parâmetros e
locais simultâneos podem exigir um pipeline Solidity diferente por limite de
stack. O comando `--sol` gera fonte; a validação com `solc` é uma etapa separada,
obrigatória antes de qualquer uso fora deste exercício.

## Referências primárias

- [Contratos, funções, modificadores e bibliotecas em Solidity 0.8.20](https://docs.soliditylang.org/en/v0.8.20/contracts.html)
- [Tipos, conversões de endereço e literais em Solidity 0.8.20](https://docs.soliditylang.org/en/v0.8.20/types.html)
- [Gramática e escapes de string em Solidity 0.8.20](https://docs.soliditylang.org/en/v0.8.20/grammar.html)
