# Referência do pipeline e da geração Solidity

Este é o inventário das funções escritas à mão em `src/main.rs`, `src/middle/`
e `src/backend/`. A referência complementar do parser, AST e semântica está em
[referencia-frontend.md](referencia-frontend.md). Os nomes iguais em módulos
diferentes são apresentados com seu módulo ou tipo para distingui-los.

## 1. A CLI e suas duas funções

A CLI tem três modos: AST semanticamente validada por padrão, IR final com
`--ir` e fonte Solidity com `--sol`. Nenhum desses modos executa transações.
O caminho do arquivo é argumento da CLI; os parâmetros declarados em uma
`funcao` pertencem ao programa-fonte e não são argumentos dessa CLI.

| Função | Entrada e saída | O que chama e quais decisões toma |
|---|---|---|
| `main` | Argumentos do processo, indiretamente → `ExitCode` | Chama `run`; em `Ok` devolve sucesso; em `Err` imprime a mensagem em stderr e devolve falha. |
| `run` | Lê `env::args`, sem parâmetro Rust → `Result<(), String>` | Reconhece modo/caminho, lê arquivo UTF-8 com `fs::read_to_string`, chama `parse`, executa a análise apropriada e só imprime a saída completa quando tudo deu certo. |

Dentro de `run`, as decisões são:

1. `--help`/`-h` sozinho imprime a ajuda e termina com sucesso.
2. Um caminho sem opção escolhe AST; `--ir caminho` escolhe IR;
   `--sol caminho` escolhe Solidity. Quantidade/forma diferente de argumentos
   devolve a mensagem de uso como erro.
3. Falha na leitura, no parse ou nas etapas posteriores recebe o caminho do
   arquivo no diagnóstico e retorna antes de imprimir uma saída de sucesso.
4. No modo AST, `verify_program` valida o `Program` e
   `serde_json::to_string_pretty` serializa a AST.
5. Nos modos IR/Solidity, `middle::analyze` executa o pipeline; avisos aparecem
   em stderr; IR é serializada em JSON e Solidity passa por `backend::emit`.
6. `println!` imprime o resultado final em stdout. Redirecionar esse stdout com
   `>` é tarefa do shell e pode criar arquivo vazio antes de uma falha do
   compilador; é preciso conferir o código de saída.

## 2. Visão do caminho de dados

```text
arquivo .contrato -> fs::read_to_string
  -> parse -> Program / AST v3
     | modo AST
     +-> verify_program -> JSON da AST
     |
     | modos IR / Solidity
     +-> middle::analyze
         -> lower::lower -> verify_program -> ProgramIR / IR v2
         -> check_ir
         -> state_machine::run -> check_ir
         -> cei::run           -> check_ir
         -> reentrancy::run    -> check_ir
         -> errors::run        -> check_ir
            | modo IR
            +-> JSON da IR
            | modo Solidity
            +-> backend::emit -> valida IR final -> fonte Solidity
```

AST v3 e IR v2 são versões de **formatos diferentes**: o número da IR não precisa
ser o mesmo da AST. `tipagem` é registrado no rebaixamento; os quatro passes
seguintes são executados na ordem de `passes::PIPELINE`.

## 3. Estruturas e funções de `middle/ir.rs`

A IR mantém expressões e controle de fluxo estruturados, mas acrescenta tipos e
identidades dos símbolos. Duas variáveis chamadas `saldo` em escopos distintos
recebem `SymbolId` diferentes; o backend não precisa adivinhar qual delas um
nome significa. A IR também mantém `Span` para ligar falhas ao fonte original.

| Tipo | Conteúdo essencial |
|---|---|
| `ProgramIR` | Versão, bibliotecas, contratos, passes já aplicados e origem. |
| `BibliotecaIR` | Nome, funções e origem de biblioteca. |
| `ContratoIR` | Nome, imports, estados, regras, variáveis/funções, catálogo de erros e necessidade de trava. |
| `EstadoIR` | Nome e origem; primeiro estado é o inicial. |
| `RegraTransicaoIR` | Destino, origem exigida e `SymbolId` do endereço autorizador. |
| `VariavelIR` | ID único, nome original, tipo e expressão inicial tipada. |
| `ParametroIR` | ID único, nome original e tipo de parâmetro. |
| `FuncaoIR` | Assinatura, guardas, mutabilidade, proteção contra reentrância e instruções. |
| `ExprIR` | Expressão, origem e tipo opcional; `None` representa chamada sem retorno usada como comando. |
| `ExprKindIR` | Número/texto/lógico, referência por ID, unária/binária ou chamada com módulo resolvido. |
| `Instrucao` | Operação, origem, marca de injeção e erro local opcional. |
| `Operacao` | Declaração local, atribuição, controle de fluxo, verificação, transferência, retorno, chamada e operações de estado/autorização. |
| `Mutabilidade` | `Pura`, `Leitura` ou `Escrita`, calculada pela análise de efeitos. |
| `TipoErro` | Estado inválido, chamador não autorizado, condição não atendida, saldo insuficiente, transferência falhou e chamada reentrante. |
| `ErroLocal` | Tipo de erro e código numérico associado a um ponto de falha. |

| Função/método | Entrada → saída | Comportamento |
|---|---|---|
| `ProgramIR::passou` | Nome do passe → `bool` | Procura o nome em `passes_aplicados`; permite ao validador exigir garantias compatíveis com a etapa. |
| `Instrucao::nova` | Operação e origem → instrução | Cria instrução não injetada, sem erro associado; os passes posteriores enriquecem metadados. |
| `Instrucao::injetada` | Operação e origem → instrução | Usa `nova`, mas marca `injetada = true`; distingue guarda criada pelo compilador de comando do usuário. |
| `Operacao::expressoes` | `&self` → referências às expressões diretas | Devolve inicializador, valor, condição, argumentos de transferência, retorno ou chamada; não percorre sozinho os corpos dos blocos. |
| `visitar` | Instruções e callback mutável → `()` | Aplica callback a cada instrução e recursa em `Se`/`Enquanto`, visitando também comandos aninhados na ordem da fonte. |

## 4. Todas as funções de `middle/lower.rs`

`Scope` associa nome a `(SymbolId, Type)`. `Signatures` associa
`(módulo, função)` aos tipos dos parâmetros e ao retorno. `Lowerer` mantém a
próxima identidade disponível e as assinaturas; as variáveis não são mais
representadas somente pelo texto de seu nome.

| Função/método | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `lower::lower` | `&Program` → `Result<ProgramIR, Vec<Diagnostico>>` | Chama `verify_program`, converte falhas para diagnósticos do passe `tipagem`, coleta assinaturas, cria `Lowerer` e chama `program`; não rebaixa AST semanticamente inválida. |
| `Lowerer::id` | Estado mutável do rebaixador → `SymbolId` | Devolve o próximo número e incrementa o contador; IDs são únicos no programa rebaixado. |
| `Lowerer::lookup` | Pilha de escopos, nome e origem → ID/tipo ou diagnóstico | Busca do mapa mais interno ao mais externo; ausência gera erro de `rebaixamento` associado ao span. |
| `Lowerer::expr` | Expressão AST, módulo, escopos e tipo esperado opcional → `ExprIR` ou erro | Rebaixa recursivamente literais/referências/operações/chamadas; resolve nomes para IDs, chamadas para módulo explícito e literal contextual para endereço; chama `lookup` e a si mesma. |
| `Lowerer::block` | Comandos, módulo, escopos, retorno e opção de aninhamento → instruções ou erro | Abre escopo se solicitado, chama `stmt` para cada comando e fecha o escopo; preserva ordem e estrutura. |
| `Lowerer::stmt` | Comando AST, módulo, escopos e retorno → instrução ou erro | Converte cada `StmtKind` na operação correspondente; declaração local ganha ID após seu inicializador; atribuição resolve destino; blocos chamam `block`, expressões chamam `expr`, resultado usa `Instrucao::nova`. |
| `Lowerer::function` | Função AST, módulo e símbolos globais → `FuncaoIR` ou erro | Cria raiz+escopo de parâmetros, atribui IDs, resolve `somente` exclusivamente nos globais, rebaixa corpo com `block`; inicia mutabilidade conservadora `Escrita` e proteção falsa. |
| `Lowerer::program` | `&Program` → `ProgramIR` ou diagnóstico | Rebaixa bibliotecas e contratos, inicializadores em ordem, estados e políticas, resolve o chamador das regras e constrói IR v2 com `tipagem` já registrado. |

`Lowerer::expr` recebe o tipo esperado nas inicializações, atribuições,
argumentos, transferências e retornos. Isso preserva a diferença entre texto
comum e um texto literal usado como endereço. Em igualdade, se um lado é
endereço, o outro é rebaixado novamente com esse contexto. Uma chamada sem
qualificador usa o módulo atual; uma qualificada já leva o módulo que o
verificador aprovou. O backend receberá essa decisão pronta.

## 5. Orquestração em `middle/mod.rs` e `passes/mod.rs`

| Função/método | Entrada → saída | Chamadas e condições |
|---|---|---|
| `Diagnostico::erro` | Passe, origem e mensagem → diagnóstico | Delega a `novo` com severidade `Erro`. |
| `Diagnostico::aviso` | Passe, origem e mensagem → diagnóstico | Delega a `novo` com severidade `Aviso`. |
| `Diagnostico::novo` | Severidade, passe, origem e mensagem → diagnóstico | Copia linha/coluna e textos; não decide se o pipeline continua. |
| `Diagnostico::fmt` | Diagnóstico e formatador → `fmt::Result` | Implementa `Display`: severidade, passe, linha, coluna e mensagem. |
| `middle::analyze` | `&Program` → `Analise` ou diagnósticos | Chama `lower`, valida a IR, executa cada passe; para quando há erro; em sucesso registra o passe e valida novamente; devolve IR final e avisos. |
| `middle::check_ir` | IR e nome da etapa → sucesso ou diagnósticos | Chama `validate::validate`; converte anomalias em erro `verificacao_ir` com a etapa que produziu a IR inválida. |

`passes/mod.rs` define constantes com nomes dos passes, o tipo de função
`Passe` e o array `PIPELINE`; não possui funções escritas à mão. Cada passe
recebe a IR por valor e uma lista mutável de diagnósticos e devolve a IR. O
registro só ocorre após o passe não produzir erros; avisos não interrompem a
compilação. Uma anomalia no validador indica quebra de contrato interno entre
etapas, distinta de um erro de tipos detectado na entrada.

## 6. Passes e validação: todas as funções

### `passes/state_machine.rs`: estados e políticas globais

| Função | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `state_machine::verificar` | `&ProgramIR` → diagnósticos | Percorre contratos, valida guardas/políticas/IDs de autorizador, visita transições e escritas, usa resumos de `transicoes`, rejeita mais de uma mudança por caminho e mudanças em laço, monta grafo e faz BFS para detectar estados inalcançáveis. |
| `state_machine::add` | Duas contagens `u8` → contagem | Soma com saturação e limita a `2`, que significa duas ou mais mudanças. |
| `count_expr` | Expressão e resumos de transições → contagem | Soma mudanças de funções chamadas e argumentos; recursa em unárias/binárias; literais/referências não mudam estado. |
| `count_paths` | Bloco, resumos e contagem inicial → contagem de continuação/retorno | Mantém separadamente caminhos que continuam e que retornaram; soma transições/expressões, combina os ramos pelo máximo e trata laço com transição como repetível. |
| `count_block` | Bloco e resumos → contagem | Chama `count_paths` com zero e pega o máximo entre caminhos que continuam ou retornaram. |
| `state_machine::transicoes` | IR → resumos de contagem por função | Recalcula `count_block` até estabilizar; os valores só crescem de 0 para 1 e 2, incluindo chamadas transitivas e recursão. |
| `state_machine::run` | IR e diagnósticos mutáveis → IR | Acrescenta diagnósticos de `verificar` e injeta `ExigirEstado`/`ExigirChamador` no início de cada função de contrato com metadados correspondentes. |

O grafo contém estados como nós. Uma transição em função com `quando A` cria
aresta de `A` ao destino; sem guarda cria arestas a partir de todos os estados.
A busca em largura começa no primeiro estado, usa `VecDeque` como fila e
`HashSet` para não visitar duas vezes o mesmo nó. Estado sem caminho a partir do
inicial é rejeitado. Essa é alcançabilidade **estrutural**: a análise não calcula
valores para provar se toda condição escrita no programa poderá ser verdadeira.

A validação de regras confere origem/destino existentes, autorizador global do
tipo endereço, destino protegido diferente do inicial e metadados da função que
muda para um destino protegido. Uma escrita no ID do autorizador global também
é rejeitada. O passe não transforma um `se` do usuário em autorização: exige a
assinatura `quando ... somente ...` para não depender de reconhecer comparações
arbitrárias como prova de acesso.

A regra de transição por caminho permite uma mudança em cada ramo alternativo
de um `se`; duas mudanças sequenciais no mesmo caminho são rejeitadas. As
contagens incluem helpers chamados e recursão, por ponto fixo de valores 0/1/2.
Caminhos que já retornaram não são somados às instruções posteriores. Uma
mudança direta ou por chamada em `enquanto` é rejeitada porque o número de
iterações não está provado.

### `passes/cei.rs`: efeitos transitivos e ordem dos comandos

`Efeitos` tem quatro propriedades booleanas: lê storage, escreve storage,
interage externamente e verifica condições. `Resumos` associa módulo/função a
seus efeitos. `Caminho` registra se o caminho já escreveu ou interagiu.
Variáveis locais não são consideradas storage por terem IDs distintos.

| Função/método | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `Efeitos::unir` | Outro conjunto → atualiza `self` | Faz OU lógico de cada propriedade; usado para acumular efeitos dos filhos, blocos e funções chamadas. |
| `Efeitos::mutabilidade` | Efeitos → `Mutabilidade` | Escrita ou interação resulta `Escrita`; caso contrário leitura resulta `Leitura`; sem ambas resulta `Pura`. |
| `cei::expressoes` | Expressão IR, IDs globais e resumos → efeitos | Referência global lê estado; unária/binária combinam filhos; chamada combina argumentos e resumo da função chamada; literais não têm efeito. |
| `cei::bloco` | Bloco, globais e resumos → efeitos | Combina expressões diretas e operações, recursando em ramos/laços; atribuição global e transição escrevem, guardas leem/verificam, transferência interage. |
| `cei::resumos` | IR → mapa de efeitos | Coleta globais/funções e recalcula `bloco` repetidamente até não mudar mais; inclui guardas declaradas; propagação por ponto fixo trata chamadas transitivas e recursivas. |
| `cei::erro` | Origem, mensagem e diagnósticos → `()` | Acrescenta um diagnóstico do passe `checks_effects_interactions`. |
| `cei::aplicar` | Efeitos, caminho mutável, origem e diagnósticos → `()` | Rejeita verificação depois de escrita/interação e escrita depois de interação; depois atualiza os dois bits do caminho. |
| `cei::check_expr` | Expressão, permissão de chamada com efeito, globais, resumos, caminho e diagnósticos → `()` | Analisa argumentos/filhos; chamada que escreve ou transfere só pode estar no topo de comando isolado; aplica seu resumo ao caminho. |
| `cei::check_block` | Instruções, globais, resumos, caminhos de entrada e diagnósticos → caminhos de saída | Percorre instruções, separa ramos, elimina caminhos que retornaram, calcula ponto fixo do laço e aplica efeitos; rejeita comando após todos os caminhos terminarem. |
| `cei::verificar` | IR → diagnósticos | Obtém `resumos`, reúne IDs globais e chama `check_block` em cada função, iniciando com caminho vazio. |
| `cei::run` | IR e diagnósticos → IR | Acrescenta resultados de `verificar`, calcula resumos e grava a mutabilidade de cada função; não reordena os comandos do usuário. |

Por exemplo, se `executar` chama `sacar`, e `sacar` faz uma transferência,
`executar` também é classificada como função com interação. Uma atribuição
global depois dessa chamada é rejeitada mesmo que não exista `transferir`
escrito diretamente em `executar`.

No `se`, os caminhos dos dois ramos continuam separados até a junção e estados
abstratos repetidos são removidos. No `enquanto`, a análise considera zero ou
mais iterações; aplica o corpo aos estados abstratos descobertos e volta à
condição até estabilizar. Como o caminho tem apenas dois bits, há no máximo
quatro estados abstratos distintos; isso não executa o laço do usuário.

Uma chamada que modifica storage ou envia valor não pode ficar escondida em
`saldo = f() + 1`, argumento ou condição: deve ser um comando isolado. Essa
restrição torna explícita a sequência de efeitos. Chamada pura/de leitura pode
ser parte de expressão se cumprir a tipagem. Um `exigir` feito por função
chamada também entra no resumo e não pode aparecer depois dos efeitos.

CEI é conservador e pode rejeitar um programa que o autor considera seguro;
essa decisão evita depender de avaliar condições e ordenações implícitas de
chamadas para aceitar uma escrita após interação.

### `passes/reentrancy.rs`: abrangência da trava

| Função | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `reentrancy::run` | IR e diagnósticos → IR | Usa `cei::resumos` para descobrir se alguma função do contrato interage, liga a trava nesse contrato, marca todas as funções de escrita como protegidas e usa `visitar` para emitir aviso de transferência literal zero. |

A presença de transferência por chamada indireta também ativa a trava. A
proteção não fica restrita à função que contém o comando de envio: outras
entradas de escrita do mesmo contrato também recebem proteção no backend. Um
aviso de envio de zero informa uma possível intenção errada, mas não interrompe
a análise.

### `passes/errors.rs`: códigos e catálogo de erros

| Função | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `number` | Bloco mutável, próximo código e conjunto de tipos → `()` | Associa erro e código sequencial às verificações/guardas/transferências; percorre ramos/laços recursivamente; transferência inclui também `SaldoInsuficiente` no conjunto de tipos usados. |
| `errors::run` | IR e diagnósticos → IR | Numera funções de bibliotecas e contratos, inclui erro de trava quando necessária e grava catálogo ordenado/deduplicado de cada contrato. |

O contador é compartilhado pelo programa durante esse passe; a ordem fixa da
visita torna os códigos determinísticos. `BTreeSet` evita catálogo duplicado e
mantém uma ordem reproduzível. Os códigos identificam pontos de verificação;
a trava e o saldo real do envio também possuem seus próprios tipos de erro.
Nesta versão, não há uma injeção que antecipe toda subtração do usuário:
aritmética usa as verificações do Solidity 0.8.20 e o envio confere Ether real.

### `middle/validate.rs`: reconstruir para não confiar em flags

O validador não aceita um campo `mutabilidade: Pura` ou uma lista de passes como
prova de que a IR está correta. Ele reconstrói o programa, rebaixa de novo e
reaplica exatamente os passes declarados. A comparação final exige a mesma
forma canônica, incluindo IDs, tipos, guardas, erros e flags.

| Função/método | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `Rebuild::error` | Origem e mensagem → `()` | Acrescenta `Anomalia` à lista interna, preservando a origem. |
| `Rebuild::insert` | ID, nome e origem → `()` | Registra nome original de uma identidade; ID já registrado é anomalia. |
| `Rebuild::name` | ID e origem → nome | Resolve ID; se ausente registra anomalia e devolve nome provisório para permitir continuar a inspeção. |
| `Rebuild::expr` | `ExprIR` → `Expr` da AST | Converte recursivamente nós, resolve referência com `name`, conserva origem e usa módulo explícito nas chamadas. |
| `Rebuild::qualify_calls` | Expressão AST mutável e módulo → `()` | Retira o qualificador das chamadas ao próprio módulo, recursando nos argumentos/filhos; recupera a forma de chamada local aceita pela semântica. |
| `Rebuild::module_expr` | Expressão IR e módulo → expressão AST | Chama `expr` e depois `qualify_calls`. |
| `Rebuild::register_body` | Bloco IR → `()` | Registra IDs de declarações locais e recursa em condicionais/laços antes de reconstruir referências. |
| `Rebuild::block` | Bloco IR e módulo → comandos AST | Retira guardas internas para poder reaplicá-las depois, exigindo marca de injeção; rejeita outras operações com marca injetada indevida; reconstrói comandos e filhos. |
| `Rebuild::function` | Função IR e módulo → função AST | Reconstrói assinatura e corpo, convertendo `somente` de ID ao nome de origem. |
| `Rebuild::program` | IR → AST | Registra IDs globais/parâmetros/locais, reconstrói bibliotecas/contratos, estados/regras e inicializadores, usando os métodos anteriores. |
| `validate::validate` | `&ProgramIR` → sucesso ou anomalias | Confere versão e prefixo válido de passes, reconstrói AST, chama `lower`, reaplica passes declarados sem chamar `analyze` e compara toda a IR resultante com a recebida. |

A sequência precisa ser um prefixo não vazio do pipeline: `tipagem` é válido
após rebaixamento, e os cinco nomes completos são exigidos para a emissão.
Passes fora de ordem, duplicados ou inventados são rejeitados.

A reconstrução usa nomes para refazer a semântica, mas a comparação com a IR
canônica impede usar IDs de outra variável com mesmo nome, de outro escopo ou
de outro módulo. Também detecta tipo adulterado, guarda faltante, mutabilidade
incoerente, trava retirada e catálogo/código inválido.

Não há chamada recursiva infinita de validações: `validate` usa `lower` e os
passes diretamente; não chama `analyze`, que é quem dispara `check_ir` entre as
etapas normais. O custo é repetir a análise para conferir o contrato de cada
etapa, uma opção deliberada pela clareza das invariantes no projeto.



## 7. Fronteira e funções do backend

O backend recebe somente IR; não lê o `.contrato` e não consulta a tabela de
símbolos do front-end. Ele gera um texto completo em memória e só o devolve
quando a emissão termina sem erros. Sua versão-alvo é fixa:
`pragma solidity 0.8.20;`, com cabeçalho SPDX MIT.

### `backend/mod.rs`: validação, organização e emissão

| Função/método | Entrada → saída | Chamadas, decisões e erros |
|---|---|---|
| `BackendError::new` | Origem e mensagem → erro | Clona a origem para manter a localização do fonte original. |
| `BackendError::fmt` | Erro e formatador → `fmt::Result` | Formata `erro [solidity] linha:coluna: mensagem`. |
| `backend::emit` | `&ProgramIR` → `Result<String, Vec<BackendError>>` | Revalida a IR, exige exatamente os cinco passes em ordem, cria `Emitter`, escreve cabeçalho e emite bibliotecas/contratos; falha não devolve fonte parcial. |
| `Emitter::line` | Texto de linha → `()` | Acrescenta quatro espaços por nível e uma quebra de linha; linha vazia não ganha espaços. |
| `Emitter::library` | Biblioteca IR → sucesso/erro | Abre `library`, coleta tipos de erro usados com `collect_errors`, emite declarações e implementações internas; fecha bloco. |
| `Emitter::contract` | Contrato IR → sucesso/erro | Rejeita mais de 256 estados, guarda políticas para rechecagem no ponto da transição e emite catálogo de erros, enum/estado, storage, trava/recebimento, construtor e funções; usa `expression`, `wrapper` e `implementation`. |
| `Emitter::wrapper` | Função e indicação de trava do contrato → `()` | Emite entrada pública; aplica trava nas funções de escrita ou checagem de trava nas de leitura; chama implementação interna e devolve seu resultado se existe. |
| `Emitter::implementation` | Função IR e módulo → sucesso/erro | Emite corpo `internal` com parâmetros, retorno e mutabilidade calculada; delega o corpo a `instructions`. |
| `Emitter::instructions` | Sequência de instruções e módulo → sucesso/erro | Traduz toda variante da IR; recursa nos blocos; chama `expression` e `transfer`; verificação sem código de erro na IR final é falha. |
| `Emitter::transfer` | Expressões de valor/destino e módulo → sucesso/erro | Renderiza operandos uma vez, cria temporários únicos, confere Ether real, faz `payable(...).call{value: ...}("")` e reverte se falhar. |
| `parameters` | Função IR → `String` | Une tipo Solidity e nome de ID para cada parâmetro, separados por vírgula; usa `memory_type` e `names::symbol`. |
| `return_type` | Função IR → `String` | Retorno declarado vira ` returns (tipo)`; ausência vira string vazia. |
| `expression` | Expressão IR e módulo → texto Solidity ou erro | Traduz literais, referência por ID, unária/binária e chamada; recursa em filhos e preserva agrupamento com parênteses; rejeita negação numérica, número não decimal canônico ou endereço inválido. |
| `operator` | `BinaryOp` → token Solidity | Mapeia aritméticos/comparações diretamente e `e`/`ou` para `&&`/`||`. |
| `collect_errors` | Instruções e lista de tipos → `()` | Recolhe erros sem duplicar, incluindo blocos aninhados; transferência também exige erros de saldo e falha de envio; usado para bibliotecas que não têm catálogo na raiz da IR. |

### A tradução de cada operação em `Emitter::instructions`

| Operação IR | Código/comportamento Solidity |
|---|---|
| `Declarar` | Declara variável local tipada, usando nome derivado de ID e inicializador. |
| `Atribuir` | Atribui expressão ao nome derivado do ID resolvido. |
| `Se` | `if (...) { ... }` com `else` somente se há instruções nesse ramo. |
| `Enquanto` | `while (...) { ... }` e tradução recursiva do corpo. |
| `Exigir` | `if (!(condicao)) revert CS_CondicaoNaoAtendida(codigo);`. |
| `Transferir` | Delega ao bloco de temporários, saldo real e chamada verificável de `transfer`. |
| `Retornar` | `return expressao;` ou `return;`. |
| `Chamar` | Chamada como comando com `;`, permitindo descartar o retorno. |
| `MudarEstado` | Para destino protegido, reconfere estado atual e `msg.sender` no ponto da mudança; então atribui à variável interna `cs_current_state`. |
| `ExigirEstado` | Compara enum e reverte com estado esperado/atual. |
| `ExigirChamador` | Compara `msg.sender` com o endereço de estado e reverte com esperado/atual. |

### Como `expression` preserva o significado

- Números são conferidos como decimais sem zeros à esquerda e viram
  `uint256(literal)`: isso evita que divisão entre constantes
  seja interpretada pelo Solidity como número racional em lugar de divisão
  inteira da linguagem.
- Texto com tipo `Endereco` vira `address(bytes20(hex"..."))`, depois de conferir
  seu formato; texto comum passa por `types::string_literal`.
- Referências usam `names::symbol(id)`, distinguindo homônimos de escopos.
- Negação lógica vira `!`; negação numérica é rejeitada.
- Binárias recebem parênteses, mantendo a árvore/precedência do fonte.
- Chamada ao módulo atual usa `cs_body_...`; chamada à biblioteca usa seu nome
  gerado e a implementação interna correspondente.

### Entrada pública, corpo interno e proteção

A entrada pública e a implementação interna têm nomes diferentes. Chamadas de
uma função da linguagem a outra usam o corpo interno, evitando adquirir de novo
a mesma trava em uma chamada legítima ou recursiva. As guardas injetadas ficam
no corpo e continuam valendo quando ele é chamado internamente; destinos
protegidos também têm a política reconferida exatamente no ponto da mudança,
para não depender apenas do estado observado no início da função.

Se o contrato precisa de trava, uma entrada de escrita usa
`cs_non_reentrant`; entradas de leitura também rejeitam a chamada enquanto a
trava está ativa. O `receive() external payable` aceita Ether, mas também
rejeita entrada durante trava ativa. Uma variável da aplicação chamada `saldo`
é contabilidade: seu inicializador não deposita Ether; o envio confere
`address(this).balance` separadamente.

### `backend/names.rs`: todos os nomes gerados

| Função | Entrada → saída | Regra |
|---|---|---|
| `names::encode` | Nome → texto codificado | Preserva bytes alfanuméricos, dobra `_` e codifica outros bytes com hexadecimal; faz o mapeamento sem fundir nomes distintos. |
| `names::contract` | Nome original → nome de contrato | Prefixo `CS_Contract_` seguido de `encode`. |
| `names::library` | Nome original → nome de biblioteca | Prefixo `CS_Library_` seguido de `encode`. |
| `names::function` | Nome original → entrada pública | Prefixo `cs_fn_` seguido de `encode`. |
| `names::implementation` | Nome original → corpo interno | Prefixo `cs_body_` seguido de `encode`. |
| `names::symbol` | ID numérico → nome de variável/parâmetro | Formato `cs_vN`, independente do nome original. |
| `names::state` | Nome original → membro do enum | Prefixo `cs_state_` seguido de `encode`. |

Esses prefixos separam identificadores do usuário de auxiliares gerados e
contornam palavras reservadas de Solidity. A distinção de nomes públicos deve
ser considerada ao chamar o contrato gerado: `incrementar` aparece na ABI como
`cs_fn_incrementar`.

### `backend/types.rs` e `backend/errors.rs`

| Função | Entrada → saída | Regra |
|---|---|---|
| `types::solidity_type` | `&Type` → token estático | `numero` → `uint256`, `texto` → `string`, `logico` → `bool`, `endereco` → `address`. |
| `types::memory_type` | `&Type` → `String` | Texto em local/parâmetro/retorno precisa de `string memory`; os demais usam `solidity_type`. |
| `types::string_literal` | Texto UTF-8 → literal Solidity | Escapa aspas/barra, usa escapes de quebra/tabulação e `\xNN` para bytes fora do ASCII imprimível, preservando os bytes UTF-8. |
| `errors::declaration` | `TipoErro` → declaração Solidity | Devolve a assinatura fixa `error ...;` exigida pelos respectivos pontos de reversão. |

| Tipo de erro | Parâmetros emitidos |
|---|---|
| `EstadoInvalido` | `uint256 esperado`, `uint256 atual` |
| `ChamadorNaoAutorizado` | `address esperado`, `address atual` |
| `CondicaoNaoAtendida` | `uint256 codigo` |
| `SaldoInsuficiente` | `uint256 disponivel`, `uint256 necessario` |
| `TransferenciaFalhou` | `address destino`, `uint256 valor` |
| `ChamadaReentrante` | Nenhum |

## 8. O que a fonte gerada representa

Gerar `.sol` produz fonte Solidity, não ABI, bytecode ou implantação. Esses
resultados exigem uma execução separada do compilador Solidity e, para
transações, um ambiente EVM. Operações de `uint256` usam as verificações padrão
do Solidity 0.8.20 para overflow, underflow e divisão por zero; não há avaliação
antecipada de todos os valores possíveis pelo compilador da linguagem.
