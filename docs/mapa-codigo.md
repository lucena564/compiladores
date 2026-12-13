# Mapa do código: onde está cada regra e cada função
Linhas verificadas na versão `594408a58bf6bcfbffc0f3de7336ec0756a7d81c` da branch `revisao-v3-e-guia`; os links apontam para esse commit fixo, e não para uma branch que possa mudar de linhas.
**No Cursor:** pressione **⌘P**, cole o endereço `arquivo:linha` de uma tabela e pressione Enter; por exemplo, `src/verify.rs:457`. O link “código” abre a mesma linha no GitHub.
Há dois endereços diferentes: o **início da função** serve para ler sua implementação inteira; a **linha da condição/chamada** mostra exatamente onde uma regra é aplicada. As seções1–7 apontam condições e chamadas; o índice final aponta todas as declarações.
A linha indicada aqui pertence ao código Rust do compilador; uma linha informada no diagnóstico de um `.contrato` vem do `Span` do programa analisado, e não é este número do Rust.
## Percurso rápido para abrir durante a apresentação
```text
src/main.rs:74                    main chama run
src/main.rs:28                    leitura do .contrato
src/main.rs:29                    chamada parse
src/lib.rs:455                    parser Pest recebe texto
src/main.rs:42                    chamada middle::analyze
src/middle/mod.rs:83              chamada lower::lower
src/middle/lower.rs:15            chamada verify_program
src/verify.rs:457                 variável de atribuição existe?
src/verify.rs:464                 valor tem o tipo do destino?
src/middle/passes/mod.rs:13       ordem dos passes
src/middle/mod.rs:96              validação após cada passe
src/main.rs:57                    chamada backend::emit
src/backend/mod.rs:50            nova validação da IR no backend
src/backend/mod.rs:272           instrução da IR vira Solidity
src/main.rs:69                    fonte Solidity impressa
```

## 1. Entrada, argumentos e caminho completo
| Pergunta para localizar | Cursor / GitHub | Função ou regra | O que olhar |
|---|---|---|---|
| Onde a execução começa? | `src/main.rs:73` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L73) | `main` | Entrada do executável; a próxima linha chama run. |
| Onde main chama run? | `src/main.rs:74` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L74) | `main` | Sucesso vira ExitCode::SUCCESS; falha imprime o diagnóstico. |
| Onde os argumentos são lidos? | `src/main.rs:17` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L17) | `run` | Ignora o nome do binário e coleta os argumentos restantes. |
| Onde é reconhecido --sol? | `src/main.rs:25` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L25) | `run` | Seleciona Mode::Solidity; a linha26 rejeita combinações inválidas. |
| Onde o arquivo é aberto? | `src/main.rs:28` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L28) | `run` | Carrega o fonte UTF-8 ou devolve erro com caminho. |
| Onde o parser é chamado? | `src/main.rs:29` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L29) | `run` | Entrega o texto à biblioteca, antes de escolher as etapas posteriores. |
| Onde o modo AST só faz semântica? | `src/main.rs:32` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L32) | `run` | AST não percorre os passes avançados de segurança. |
| Onde começam os passes para --sol/--ir? | `src/main.rs:42` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L42) | `run` | Recebe a AST e solicita a IR final analisada. |
| Onde os avisos são impressos? | `src/main.rs:50` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L50) | `run` | Avisos vão ao stderr e não contaminam o JSON/fonte de stdout. |
| Onde a IR vira JSON? | `src/main.rs:54` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L54) | `run` | Esse ramo atende --ir, sem chamar o backend. |
| Onde é chamado o gerador Solidity? | `src/main.rs:57` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L57) | `run` | Só atende Mode::Solidity, depois de analyze retornar sucesso. |
| Onde o Solidity aparece no terminal? | `src/main.rs:69` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L69) | `run` | Só imprime a saída completa depois de terminar o modo selecionado. |
| Onde o processo falha? | `src/main.rs:77` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L77) | `main` | Imprime mensagem; linha78 devolve ExitCode::FAILURE. |

## 2. Gramática, parser e construção da AST
| Pergunta para localizar | Cursor / GitHub | Função ou regra | O que olhar |
|---|---|---|---|
| Onde o Pest é integrado? | `src/lib.rs:14` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L14) | `LanguageParser / derive` | As linhas14–16 associam o parser gerado à gramática. |
| Onde o arquivo de gramática é escolhido? | `src/lib.rs:15` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L15) | `LanguageParser` | É entrada do gerador durante a compilação Rust, não a cada arquivo analisado. |
| Onde o parser gerado recebe nosso fonte? | `src/lib.rs:455` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L455) | `parse` | Usa Rule::program; linha456 converte falha em erro de sintaxe. |
| Onde se decide biblioteca ou contrato? | `src/lib.rs:463` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L463) | `parse` | Linhas464/465 chamam os respectivos construtores da AST. |
| Onde o documento deve terminar sem sobras? | `src/grammar.pest:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L6) | `program` | SOI/EOI delimitam todo o documento; aceita módulos na ordem do arquivo. |
| Onde está a ordem dos membros de contrato? | `src/grammar.pest:10` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L10) | `contract` | Imports → estados → regras → variáveis → funções. |
| Onde a linguagem declara estados? | `src/grammar.pest:12` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L12) | `states` | Exige pelo menos um estado se o bloco estados existe. |
| Onde está a sintaxe da política global? | `src/grammar.pest:14` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L14) | `transition_rule` | Reconhece regra Destino de Origem por chamador;. |
| Onde estão assinatura e guardas de função? | `src/grammar.pest:20` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L20) | `function` | Parâmetros, retorno opcional, quando opcional, somente opcional e bloco. |
| Onde o parâmetro exige nome e tipo? | `src/grammar.pest:24` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L24) | `param` | Cada parâmetro tem identificador, dois-pontos e tipo. |
| Onde é reconhecida uma atribuição? | `src/grammar.pest:42` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L42) | `assign_stmt` | O ! impede confundir = de atribuição com == de comparação. |
| Onde está a sintaxe de exigir? | `src/grammar.pest:45` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L45) | `require_stmt` | Reconhece uma expressão seguida de ;, sem decidir seu tipo. |
| Onde está a sintaxe de transferir? | `src/grammar.pest:46` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L46) | `transfer_stmt` | Expressão de valor, palavra para, expressão de destino e ;. |
| Onde é definida a precedência? | `src/grammar.pest:53` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L53) | `logic_or → unary` | Camadas53–59 dão prioridade; não é uma sequência de ifs no verificador. |
| Onde chamadas aceitam módulo e argumentos? | `src/grammar.pest:71` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L71) | `call` | f(args) ou Modulo.f(args); arg_list está na linha72. |
| Onde estão os quatro tipos da linguagem? | `src/grammar.pest:84` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L84) | `kind` | A regra léxica reconhece numero, texto, logico e endereco. |
| Onde zeros à esquerda são rejeitados na sintaxe? | `src/grammar.pest:86` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L86) | `number` | Aceita 0 isolado ou número iniciado em1–9. |
| Onde nomes são restritos e palavras reservadas rejeitadas? | `src/grammar.pest:91` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L91) | `identifier` | Primeiro caractere ASCII_ALPHA ou _, restante ident_char; lista reservada na116. |
| Onde se preservam linha/coluna do trecho? | `src/lib.rs:45` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L45) | `span` | O Span guarda bytes e linha/coluna da origem para diagnósticos. |
| Onde expressões agrupam à esquerda? | `src/lib.rs:104` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L104) | `expression` | Cada operação nova usa a árvore anterior como operando esquerdo. |
| Onde um símbolo + vira BinaryOp::Soma? | `src/lib.rs:66` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L66) | `binary_op` | Converte o texto do operador; tipos só são conferidos depois. |
| Onde um texto perde aspas e decodifica escapes? | `src/lib.rs:180` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L180) | `expression` | A gramática já garantiu os escapes aceitos. |
| Onde um bloco chama o parser de cada comando? | `src/lib.rs:205` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L205) | `parse_block` | Cada pair de comando vira Stmt. |
| Onde a atribuição vira nó AST? | `src/lib.rs:229` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L229) | `parse_stmt` | Guarda destino e expressão; não consulta tabela de símbolos aqui. |
| Onde os estados são acrescentados à AST? | `src/lib.rs:382` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L382) | `parse_contract` | Preserva nome e posição de cada estado. |
| Onde as funções do contrato são construídas? | `src/lib.rs:437` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L437) | `parse_contract` | Cada function sintática é convertida em Function. |

## 3. Regras semânticas: a condição exata, não só o início da função
| Pergunta para localizar | Cursor / GitHub | Função ou regra | O que olhar |
|---|---|---|---|
| Onde se confere a versão da AST? | `src/verify.rs:60` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L60) | `verify_program` | Se diferir de VERSAO_AST, registra erro. |
| Onde assinaturas são coletadas antes dos corpos? | `src/verify.rs:89` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L89) | `verify_program` | Permite referência a funções declaradas depois e recursão. |
| Onde módulos sem nome são rejeitados? | `src/verify.rs:117` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L117) | `register_module` | Validação também protege AST construída programaticamente. |
| Onde se rejeita módulo repetido? | `src/verify.rs:120` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L120) | `register_module` | Inserção falha no conjunto se o nome já estava registrado. |
| Onde se rejeita função duplicada? | `src/verify.rs:151` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L151) | `collect_function_signatures` | O conjunto de nomes é local ao módulo; não há sobrecarga. |
| Onde se rejeita import repetido? | `src/verify.rs:207` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L207) | `verify_contract` | Um contrato não importa duas vezes a mesma biblioteca. |
| Onde se verifica se a biblioteca importada existe? | `src/verify.rs:213` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L213) | `verify_contract` | A biblioteca deve estar declarada no mesmo programa. |
| Onde a variável não pode ter o nome de uma função? | `src/verify.rs:237` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L237) | `verify_contract` | Confere colisão entre variáveis persistentes e funções do contrato. |
| Onde inicializador global não pode chamar função? | `src/verify.rs:248` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L248) | `verify_contract` | Rejeita chamadas em qualquer nível da expressão do inicializador. |
| Onde se verifica o inicializador antes de registrar a variável? | `src/verify.rs:254` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L254) | `verify_contract` | Só as variáveis anteriores já estão na tabela; a linha258 registra a atual. |
| Onde uma global é inserida na tabela? | `src/verify.rs:258` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L258) | `verify_contract` | A tabela rejeita duplicidade de nome no escopo atual. |
| Onde se rejeita estado declarado duas vezes? | `src/verify.rs:265` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L265) | `verify_contract` | Mantém os estados num conjunto para conferir duplicatas. |
| Onde origem/destino de política precisam existir? | `src/verify.rs:275` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L275) | `verify_contract` | Ambos devem pertencer aos estados declarados. |
| Onde o chamador da política precisa ser endereço global? | `src/verify.rs:282` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L282) | `verify_contract` | Compara o tipo com Type::Endereco. |
| Onde se rejeita mais de uma regra para o mesmo destino? | `src/verify.rs:291` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L291) | `verify_contract` | Elimina políticas concorrentes para um destino. |
| Onde um estado protegido não pode ser inicial? | `src/verify.rs:297` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L297) | `verify_contract` | A condição continua até300 e compara primeiro estado com destino da política. |
| Onde cada função do contrato é verificada? | `src/verify.rs:313` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L313) | `verify_contract` | Passa símbolos globais e o contexto de imports/estados/políticas. |
| Onde bibliotecas são impedidas de ter guardas de contrato? | `src/verify.rs:323` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L323) | `verify_function` | Biblioteca não tem estado persistente nem autorização por dono global. |
| Onde o estado de quando precisa estar declarado? | `src/verify.rs:332` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L332) | `verify_function` | A referência em function.quando é procurada na lista de estados. |
| Onde somente exige endereço global? | `src/verify.rs:340` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L340) | `verify_function` | Consulta os símbolos do módulo, antes do escopo dos parâmetros. |
| Onde cada função ganha seu escopo? | `src/verify.rs:348` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L348) | `verify_function` | A linha347 clona os símbolos globais; parâmetros entram neste novo escopo. |
| Onde parâmetro duplicado é rejeitado? | `src/verify.rs:351` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L351) | `verify_function` | insert recusa nome já declarado naquele mesmo escopo. |
| Onde o corpo da função é analisado? | `src/verify.rs:356` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L356) | `verify_function` | nested_scope=false faz corpo principal e parâmetros compartilharem escopo. |
| Onde se exige retorno em todos os caminhos? | `src/verify.rs:364` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L364) | `verify_function` | Só é exigido quando function.retorna é Some. |
| Onde dois ramos contam como retorno garantido? | `src/verify.rs:393` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L393) | `statement_returns` | As duas partes do se/senao precisam garantir retorno. |
| Onde código após retorno é marcado inalcançável? | `src/verify.rs:415` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L415) | `check_block` | Mesmo assim o comando é conferido para acumular diagnósticos. |
| Onde cada comando do bloco é verificado? | `src/verify.rs:421` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L421) | `check_block` | O erro retornado pelo comando é acumulado na lista. |
| Onde bloco interno fecha seu escopo? | `src/verify.rs:427` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L427) | `check_block` | O push correspondente ocorre em411 quando nested_scope é true. |
| Onde o inicializador local é tipado? | `src/verify.rs:444` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L444) | `check_stmt / VarLocal` | Confere antes de declarar o nome local na linha446. |
| Onde é proibido alterar o chamador de uma política? | `src/verify.rs:450` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L450) | `check_stmt / Atribuir` | Só bloqueia escrita no símbolo global protegido, não num local homônimo. |
| Onde atribuir exige variável existente? | `src/verify.rs:457` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L457) | `check_stmt / Atribuir` | Se lookup devolver None, o else retorna erro de identificador não declarado. |
| Onde se obtém o tipo declarado do destino? | `src/verify.rs:463` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L463) | `check_stmt / Atribuir` | Esse tipo é a expectativa para o valor atribuído. |
| Onde se compara o valor atribuído com o tipo do destino? | `src/verify.rs:464` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L464) | `check_stmt / Atribuir` | Essa chamada faz a checagem de compatibilidade da atribuição. |
| Onde se exige condição lógica no se? | `src/verify.rs:471` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L471) | `check_stmt / Se` | Em seguida474/476 verificam os dois blocos em escopos próprios. |
| Onde se exige condição lógica no enquanto? | `src/verify.rs:481` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L481) | `check_stmt / Enquanto` | A linha484 verifica o corpo; não executa as iterações. |
| Onde se exige condição lógica no exigir? | `src/verify.rs:488` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L488) | `check_stmt / Exigir` | Aqui se confere tipo; se a condição é verdadeira só se saberá na execução. |
| Onde uma biblioteca não pode transferir? | `src/verify.rs:492` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L492) | `check_stmt / Transferir` | A biblioteca não possui envio de Ether nesta linguagem. |
| Onde o valor de transferir precisa ser número? | `src/verify.rs:498` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L498) | `check_stmt / Transferir` | A linha499 exige Type::Endereco para o destino. |
| Onde o destino de transferir precisa ser endereço? | `src/verify.rs:499` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L499) | `check_stmt / Transferir` | Literal de texto é validado contextualmente por check_expr_as. |
| Onde mudar para exige estado existente? | `src/verify.rs:503` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L503) | `check_stmt / MudarEstado` | Rejeita referência a estado não declarado. |
| Onde uma transição protegida exige quando correto? | `src/verify.rs:510` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L510) | `check_stmt / MudarEstado` | Compara guarda declarada com origem exigida na regra global. |
| Onde a transição protegida exige somente correto? | `src/verify.rs:519` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L519) | `check_stmt / MudarEstado` | Compara autorização declarada com chamador exigido na regra global. |
| Onde o tipo de retornar é conferido? | `src/verify.rs:533` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L533) | `check_stmt / Retornar` | Valor é verificado usando o tipo de retorno declarado na função. |
| Onde falta de valor no retorno é erro? | `src/verify.rs:536` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L536) | `check_stmt / Retornar` | A função declara retorno, mas o comando retornar não tem expressão. |
| Onde retornar valor em função sem retorno é erro? | `src/verify.rs:540` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L540) | `check_stmt / Retornar` | A assinatura não declara tipo de retorno. |
| Onde expressão isolada precisa ser chamada? | `src/verify.rs:549` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L549) | `check_stmt / ExprStmt` | Só ExprKind::Chamada pode aparecer como comando isolado. |
| Onde texto esperado como endereço valida formato? | `src/verify.rs:565` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L565) | `check_expr_as` | O if interno566 chama is_address_literal. |
| Onde acontece a comparação final de tipos? | `src/verify.rs:576` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L576) | `check_expr_as` | Se forem diferentes, gera type_mismatch na linha577. |
| Onde literal numérico é conferido? | `src/verify.rs:589` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L589) | `check_expr` | Não avalia operações aritméticas; confere o próprio literal. |
| Onde uma referência usada na expressão procura seu tipo? | `src/verify.rs:599` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L599) | `check_expr` | Identificador ausente produz erro de resolução de nome. |
| Onde número negativo é rejeitado? | `src/verify.rs:608` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L608) | `check_expr / Unaria` | numero representa uint256 não negativo. |
| Onde nao exige lógico? | `src/verify.rs:614` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L614) | `check_expr / Unaria` | A linha612 seleciona Type::Logico; esta chamada aplica a exigência ao operando. |
| Onde soma/subtração/multiplicação/divisão exigem números? | `src/verify.rs:625` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L625) | `check_expr / Binaria` | Os tipos dos dois operandos foram calculados em623/624. |
| Onde e/ou exigem lógicos? | `src/verify.rs:631` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L631) | `check_expr / Binaria` | O resultado também é lógico. |
| Onde maior/menor exigem números? | `src/verify.rs:637` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L637) | `check_expr / Binaria` | O resultado da comparação é lógico, na linha638. |
| Onde igualdade exige tipos compatíveis? | `src/verify.rs:654` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L654) | `check_expr / Binaria` | Antes há ajuste contextual de literal de endereço nas linhas643–653. |
| Onde comparação direta de texto é rejeitada? | `src/verify.rs:664` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L664) | `check_expr / Binaria` | É uma restrição explícita desta versão da linguagem. |
| Onde função sem retorno não pode servir de valor? | `src/verify.rs:673` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L673) | `check_expr` | A assinatura de uma chamada usada como expressão precisa ter retorno. |
| Onde uma chamada qualificada exige biblioteca importada? | `src/verify.rs:700` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L700) | `check_call` | A condição também confere existência da biblioteca e importação no contrato. |
| Onde é verificada a existência da função chamada? | `src/verify.rs:714` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L714) | `check_call` | A chave de módulo/função foi formada em713. |
| Onde se confere a quantidade de argumentos? | `src/verify.rs:721` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L721) | `check_call` | Compara com o número de parâmetros da assinatura. |
| Onde cada argumento é verificado contra o tipo do parâmetro? | `src/verify.rs:732` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L732) | `check_call` | Percorre args.zip(parametros), na linha731. |
| Onde um operador exige o mesmo tipo esperado dos dois lados? | `src/verify.rs:743` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L743) | `require_type_pair` | Erro se o tipo de qualquer operando divergir. |
| Onde números vazios, inválidos ou com zero à esquerda falham? | `src/verify.rs:778` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L778) | `fits_uint256` | A condição778–780 exige decimal canônico. |
| Onde é verificado o limite uint256? | `src/verify.rs:790` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L790) | `fits_uint256` | Compara comprimento decimal e, em igualdade, ordem lexicográfica com UINT256_MAX. |
| Onde estão 0x, tamanho42 e dígitos hexadecimais? | `src/verify.rs:795` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L795) | `is_address_literal` | As linhas795–799 fazem a verificação completa. |

## 4. Tabela de símbolos: estrutura, escopos e consulta
| Pergunta para localizar | Cursor / GitHub | Função ou regra | O que olhar |
|---|---|---|---|
| Onde a tabela é uma pilha de HashMaps? | `src/symbol_table.rs:26` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L26) | `SymbolTable` | Cada mapa representa um escopo; não existe apenas uma lista de globais. |
| Onde o escopo raiz é criado? | `src/symbol_table.rs:32` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L32) | `Default::default` | A tabela sempre começa com um mapa raiz. |
| Onde se entra num escopo? | `src/symbol_table.rs:43` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L43) | `SymbolTable::push_scope` | Adiciona um mapa vazio ao topo da pilha. |
| Onde o escopo raiz não pode ser removido? | `src/symbol_table.rs:48` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L48) | `SymbolTable::pop_scope` | Devolve false em vez de remover o último escopo. |
| Onde se detecta nome duplicado no mesmo escopo? | `src/symbol_table.rs:61` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L61) | `SymbolTable::insert` | Se já existir, retorna SymbolError; a inserção efetiva está em67. |
| Onde uma declaração entra no mapa? | `src/symbol_table.rs:67` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L67) | `SymbolTable::insert` | Armazena nome e Symbol com tipo declarado. |
| Onde a busca dá preferência ao nome mais interno? | `src/symbol_table.rs:72` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L72) | `SymbolTable::lookup` | Procura do topo da pilha até a raiz, implementando sombreação. |
| Onde uma consulta de símbolo devolve apenas o tipo? | `src/symbol_table.rs:76` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L76) | `SymbolTable::lookup_type` | Mapeia Symbol para seu campo tipo. |
| Onde escrita global é distinguida de local homônimo? | `src/symbol_table.rs:96` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L96) | `SymbolTable::is_global` | O escopo da declaração encontrada precisa ter índice0. |
| Onde é formada a chave Modulo.funcao? | `src/symbol_table.rs:101` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L101) | `function_key` | A chave é usada na coleta e resolução das assinaturas. |

### Um trecho concreto: atribuição
Abra `src/verify.rs:449` e acompanhe:

```text
449  entra no caso StmtKind::Atribuir
450  se o destino global é chamador de política, proíbe alteração
457  procura destino na tabela de símbolos
458  se não encontrou, começa a devolver erro
463  lê o tipo da variável encontrada
464  confere a expressão usando esse tipo como esperado
```
Em `src/verify.rs:575`, a checagem continua: calcula o tipo real com `check_expr`; em576 compara com o tipo esperado; em577 devolve erro se forem diferentes. Se a expressão for `saldo - 100`, a regra numérica da subtração é aplicada em625, depois de verificar os operandos em623/624.

## 5. Mapa exato do middle-end

Linhas conferidas no commit `594408a58bf6bcfbffc0f3de7336ec0756a7d81c`; no Cursor, pressione **⌘P**, cole o valor `arquivo:linha` da tabela e pressione Enter. O link “código” abre a mesma linha na versão fixa do GitHub.

### Orquestração do middle-end

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Chamada do lowering | `src/middle/mod.rs:83` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L83) | `analyze` | `lower::lower(program)?`: a AST precisa passar pela verificação/conversão antes dos passes. |
| Primeira conferência da IR | `src/middle/mod.rs:84` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L84) | `analyze` | `check_ir(&ir, passes::TIPAGEM)?` logo após criar a IR. |
| Ordem oficial dos passes | `src/middle/passes/mod.rs:13` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/mod.rs#L13) | `PIPELINE` | A constante lista máquina de estados, CEI, reentrância e erros, nessa ordem. |
| Executar cada passe | `src/middle/mod.rs:88` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L88) | `analyze` | `ir = passe(ir, &mut diagnosticos)` recebe a IR e devolve a modificada. |
| Interromper ao encontrar erro | `src/middle/mod.rs:89` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L89) | `analyze` | Procura `Severidade::Erro` nos diagnósticos e retorna `Err` na linha 93. |
| Registrar e conferir etapa | `src/middle/mod.rs:95` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L95) | `analyze` | Registra `passes_aplicados`; linha 96 chama `check_ir` novamente. |
| Converter defeito interno em diagnóstico | `src/middle/mod.rs:108` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L108) | `check_ir` | Chama `validate::validate`; o `map_err` identifica qual passe deixou a IR inválida. |
| Linha e coluna do diagnóstico | `src/middle/mod.rs:53` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L53) | `Diagnostico::novo` | Copia linha/coluna do Span; `Display::fmt` formata a mensagem na linha 68. |

### Conversão AST → IR

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Semântica antes do lowering | `src/middle/lower.rs:15` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L15) | `lower` | Chama `verify_program` e converte cada erro para passe `tipagem`; o `?` impede continuar se falhar. |
| Assinaturas para chamadas | `src/middle/lower.rs:21` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L21) | `lower` | Coleta módulo/função, tipos dos parâmetros e retorno antes de converter corpos. |
| Começo da conversão | `src/middle/lower.rs:42` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L42) | `lower` | `lowerer.program(program)` inicia a construção da ProgramIR. |
| ID único dos símbolos | `src/middle/lower.rs:46` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L46) | `Lowerer::id` | Usa e incrementa `next_id`; nomes iguais em escopos diferentes ganham IDs diferentes. |
| Procurar do escopo interno ao externo | `src/middle/lower.rs:55` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L55) | `Lowerer::lookup` | `iter().rev().find_map(...)`; `ok_or_else` gera erro de símbolo não resolvido na linha 60. |
| Endereço literal recebe tipo contextual | `src/middle/lower.rs:79` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L79) | `Lowerer::expr` | Texto vira Endereco quando `expected == Some(&Type::Endereco)`; formato já foi verificado antes. |
| Nome vira referência resolvida | `src/middle/lower.rs:87` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L87) | `Lowerer::expr` | Lookup devolve ID e tipo; constrói `ExprKindIR::Referencia` na linha 88. |
| Tipo de expressões binárias | `src/middle/lower.rs:116` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L116) | `Lowerer::expr` | Aritmética resulta Numero; demais operadores binários resultam Logico, depois da AST aprovada. |
| Resolver função chamada | `src/middle/lower.rs:138` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L138) | `Lowerer::expr` | Usa módulo explícito ou módulo atual; assinatura ausente gera erro no `else` da linha 141. |
| Tipar argumentos da chamada | `src/middle/lower.rs:148` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L148) | `Lowerer::expr` | Combina argumentos com tipos esperados e converte cada expressão na linha 151. |
| Abrir e fechar escopo de bloco | `src/middle/lower.rs:177` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L177) | `Lowerer::block` | `if nested` abre escopo; após converter comandos, fecha-o na linha 185. |
| Declarar variável local na IR | `src/middle/lower.rs:202` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L202) | `Lowerer::stmt` | Converte inicializador antes de inserir a variável; gera ID e registra no escopo atual. |
| Resolver destino e valor da atribuição | `src/middle/lower.rs:215` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L215) | `Lowerer::stmt` | Busca ID/tipo do destino; converte valor esperando esse tipo na linha 218. |
| Converter condicionais e laços | `src/middle/lower.rs:226` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L226) | `Lowerer::stmt` | Condição recebe expectativa Logico; entao/senao e corpo são convertidos em escopos internos. |
| Converter transferência tipada | `src/middle/lower.rs:238` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L238) | `Lowerer::stmt` | Valor esperado Numero, destino esperado Endereco. |
| Parâmetros compartilham escopo do corpo | `src/middle/lower.rs:262` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L262) | `Lowerer::function` | Cria escopo global + escopo da função; registra parâmetros e chama block com nested=false na linha 287. |
| Autorização resolve somente variável global | `src/middle/lower.rs:277` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L277) | `Lowerer::function` | Lookup de `somente` recebe apenas globals, portanto um parâmetro homônimo não troca o dono. |
| Inicialização global em ordem | `src/middle/lower.rs:310` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L310) | `Lowerer::program` | Converte o inicializador usando só globals anteriores e depois registra o novo ID na linha 312. |
| Chamador da política vira ID | `src/middle/lower.rs:328` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L328) | `Lowerer::program` | Resolve o nome global de chamador e preserva o ID em RegraTransicaoIR. |
| Versão e estágio inicial da IR | `src/middle/lower.rs:357` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L357) | `Lowerer::program` | Cria ProgramIR, usa VERSAO_IR e registra apenas `tipagem` neste momento. |

### Máquina de estados e política de entrega

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Construir conjuntos de estados e globais | `src/middle/passes/state_machine.rs:17` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L17) | `verificar` | Prepara nomes de estados e mapa ID→tipo das variáveis persistentes. |
| Estados da regra precisam existir | `src/middle/passes/state_machine.rs:29` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L29) | `verificar` | `if !states.contains(...)` confere origem e destino da política. |
| Chamador da regra precisa ser endereço global | `src/middle/passes/state_machine.rs:36` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L36) | `verificar` | Compara o tipo do ID de chamador a Endereco. |
| Destino protegido não pode ser inicial | `src/middle/passes/state_machine.rs:42` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L42) | `verificar` | Compara o primeiro estado declarado com o destino protegido. |
| Guarda quando precisa existir | `src/middle/passes/state_machine.rs:55` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L55) | `verificar` | `if !states.contains(state.as_str())` rejeita a guarda desconhecida. |
| Somente precisa ser endereço global | `src/middle/passes/state_machine.rs:60` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L60) | `verificar` | Consulta o ID em globals e exige Endereco. |
| Estado de mudar para precisa existir | `src/middle/passes/state_machine.rs:69` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L69) | `verificar` | Visita inclusive instruções dentro de condicionais e laços. |
| Exigir origem correta para destino protegido | `src/middle/passes/state_machine.rs:77` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L77) | `verificar` | `f.quando` precisa ser igual a `rule.estado_origem`. |
| Exigir chamador correto para destino protegido | `src/middle/passes/state_machine.rs:86` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L86) | `verificar` | `f.somente` precisa apontar ao mesmo ID da política. |
| Construir arestas de transição | `src/middle/passes/state_machine.rs:96` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L96) | `verificar` | Com guarda cria aresta da origem declarada; sem guarda cria arestas a partir de todos os estados. |
| Proibir alterar cliente da política | `src/middle/passes/state_machine.rs:105` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L105) | `verificar` | Escrita cujo destino é ID de chamador protegido gera erro. |
| No máximo uma transição por caminho | `src/middle/passes/state_machine.rs:114` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L114) | `verificar` | Resumo transitivo maior que 1 gera erro; inclui helpers e iterações. |
| Proibir transição repetível em laço | `src/middle/passes/state_machine.rs:123` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L123) | `verificar` | Conta transições no corpo e condição, inclusive dentro de chamadas. |
| Busca em largura a partir do inicial | `src/middle/passes/state_machine.rs:132` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L132) | `verificar` | Inicializa reached/queue e percorre vizinhos no while da linha 135. |
| Estado inalcançável é erro | `src/middle/passes/state_machine.rs:143` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L143) | `verificar` | Estado declarado fora do conjunto reached é rejeitado. |
| Contagem limitada a 0/1/2 | `src/middle/passes/state_machine.rs:159` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L159) | `add` | Soma saturada limitada a 2, representando duas ou mais transições. |
| Somar transições de chamadas | `src/middle/passes/state_machine.rs:167` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L167) | `count_expr` | Consulta resumo da função chamada e soma efeitos dos argumentos. |
| Separar caminhos e retornos | `src/middle/passes/state_machine.rs:194` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L194) | `count_paths` | Trata mudança, retorno, dois ramos de Se e Enquanto; retorno encerra o caminho corrente. |
| Resumo transitivo até estabilizar | `src/middle/passes/state_machine.rs:220` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L220) | `transicoes` | Recalcula contagens dos corpos e só termina em `if !changed` na linha 241. |
| Injetar guarda de estado | `src/middle/passes/state_machine.rs:252` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L252) | `run` | Cria ExigirEstado com `Instrucao::injetada` se houver quando. |
| Injetar autorização | `src/middle/passes/state_machine.rs:260` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L260) | `run` | Cria ExigirChamador se houver somente; guardas vão antes do corpo na linha 266. |

### CEI, efeitos e mutabilidade

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Classificação pura/leitura/escrita | `src/middle/passes/cei.rs:24` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L24) | `Efeitos::mutabilidade` | Escreve/interage → Escrita; só lê → Leitura; nenhum desses → Pura. |
| Ler referência global conta como leitura | `src/middle/passes/cei.rs:37` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L37) | `expressoes` | Verifica o ID no conjunto globals; variável local não é storage. |
| Propagar efeitos da função chamada | `src/middle/passes/cei.rs:53` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L53) | `expressoes` | Une os efeitos do resumo da função aos efeitos dos argumentos. |
| Atribuição só é efeito persistente se destino é global | `src/middle/passes/cei.rs:68` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L68) | `bloco` | `globals.contains(destino)` distingue local e storage; mudança de estado sempre escreve. |
| Resumo transitivo das funções | `src/middle/passes/cei.rs:101` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L101) | `resumos` | Loop recalcula corpos; se nenhum resumo mudou, sai na linha 117. |
| Guardas contam como leitura/verificação | `src/middle/passes/cei.rs:105` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L105) | `resumos` | quando/somente adicionam leitura e verificação ao resumo da função. |
| Proibir verificação após efeito/interação | `src/middle/passes/cei.rs:132` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L132) | `aplicar` | Condição exata: `e.verifica && (path.efeito \|\| path.interacao)`. |
| Proibir escrita após interação | `src/middle/passes/cei.rs:139` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L139) | `aplicar` | Condição exata: `e.escreve && path.interacao`. |
| Argumentos não podem esconder chamada mutante | `src/middle/passes/cei.rs:164` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L164) | `check_expr` | Passa allow_top_effect=false ao verificar cada argumento. |
| Chamada mutante só pode ser comando isolado | `src/middle/passes/cei.rs:170` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L170) | `check_expr` | Rejeita escreve/interage quando allow_top_effect é falso. |
| Código após todos os caminhos retornarem | `src/middle/passes/cei.rs:195` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L195) | `check_block` | Lista paths vazia significa que não restou caminho que alcance a instrução. |
| Só Chamar permite efeito no nível superior | `src/middle/passes/cei.rs:204` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L204) | `check_block` | `matches!(i.operacao, Operacao::Chamar { .. })` controla allow_top_effect. |
| Analisar entao e senao separadamente | `src/middle/passes/cei.rs:212` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L212) | `check_block` | Os dois blocos recebem o mesmo estado de entrada e seus caminhos são reunidos depois. |
| Considerar próximas iterações do laço | `src/middle/passes/cei.rs:231` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L231) | `check_block` | headers cresce só com estados abstratos novos; reavalia a condição na linha 239. |
| Retorno remove o caminho corrente | `src/middle/passes/cei.rs:247` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L247) | `check_block` | Retornar não adiciona o caminho a after. |
| Atualizar estado abstrato de cada comando | `src/middle/passes/cei.rs:249` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L249) | `check_block` | Define escreve/verifica/interage, chama aplicar na linha 270 e continua o caminho. |
| Unir caminhos equivalentes | `src/middle/passes/cei.rs:275` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L275) | `check_block` | Remove estados abstratos repetidos para limitar o conjunto de caminhos. |
| Conferir CEI de todas as funções | `src/middle/passes/cei.rs:300` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L300) | `verificar` | Chama check_block com Caminho::default para cada função. |
| Salvar mutabilidade calculada na IR | `src/middle/passes/cei.rs:320` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L320) | `run` | Consulta resumo e grava o resultado de mutabilidade. |

### Reentrância e erros

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Contrato precisa de trava se pode interagir | `src/middle/passes/reentrancy.rs:10` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L10) | `run` | `any` procura resumo transitivo com interage=true. |
| Todas as funções de escrita recebem marca de proteção | `src/middle/passes/reentrancy.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L16) | `run` | Condição: contrato tem trava e função possui Mutabilidade::Escrita. |
| Avisar transferência zero | `src/middle/passes/reentrancy.rs:20` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L20) | `run` | Literal numérico zero gera Aviso, não Erro. |
| Escolher classe de erro por instrução | `src/middle/passes/errors.rs:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L6) | `number` | Match associa Exigir, ExigirEstado, ExigirChamador e Transferir às classes de erro. |
| Atribuir código de erro determinístico | `src/middle/passes/errors.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L16) | `number` | Incrementa next e grava ErroLocal; recursão em blocos começa na linha 24. |
| Adicionar erro de reentrada ao catálogo | `src/middle/passes/errors.rs:44` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L44) | `run` | Se contrato usa trava, inclui ChamadaReentrante. |
| Gravar apenas catálogo utilizado | `src/middle/passes/errors.rs:50` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L50) | `run` | BTreeSet dos erros usados vira c.erros, em ordem determinística. |

### Validação canônica e estrutura IR

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Raiz, versão e estágio da IR | `src/middle/ir.rs:9` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L9) | `ProgramIR` | Campos incluem versao_ir, bibliotecas, contratos e passes_aplicados; versão atual definida na linha 5. |
| Expressão carrega tipo resolvido | `src/middle/ir.rs:86` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L86) | `ExprIR` | Campos kind, tipo e origem. |
| Instrução do usuário versus injetada | `src/middle/ir.rs:123` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L123) | `Instrucao::nova / injetada` | nova usa injetada=false; injetada muda para true na linha 133. |
| Visitar blocos internos recursivamente | `src/middle/ir.rs:214` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L214) | `visitar` | Aplica callback e entra em entao/senao/corpo de laço. |
| Rejeitar ID duplicado | `src/middle/validate.rs:28` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L28) | `Rebuild::insert` | Inserir ID já existente em names produz Anomalia. |
| Rejeitar referência a ID inexistente | `src/middle/validate.rs:33` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L33) | `Rebuild::name` | Match exige ID registrado; None registra erro na linha 36. |
| Guarda interna precisa da marca injetada | `src/middle/validate.rs:122` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L122) | `Rebuild::block` | ExigirEstado/ExigirChamador sem injetada=true gera erro. |
| Usuário não pode forjar outra operação injetada | `src/middle/validate.rs:130` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L130) | `Rebuild::block` | Operação comum com injetada=true é recusada. |
| Reconstruir variáveis, parâmetros e locais | `src/middle/validate.rs:212` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L212) | `Rebuild::program` | Registra todos os IDs antes de reconstruir referências; forma canônica depois confere vínculos/escopos. |
| Conferir versão da IR | `src/middle/validate.rs:297` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L297) | `validate` | `ir.versao_ir != VERSAO_IR` gera erro. |
| Conferir prefixo válido do pipeline | `src/middle/validate.rs:303` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L303) | `validate` | Rejeita lista vazia, longa demais ou nomes fora de ordem. |
| Reconstruir AST e impedir prosseguir com anomalias | `src/middle/validate.rs:316` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L316) | `validate` | `r.program(ir)` seguido por teste de r.errors na linha 317. |
| Refazer semântica e lowering | `src/middle/validate.rs:320` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L320) | `validate` | Chama lower::lower sobre AST reconstruída; lower chama verify_program novamente. |
| Refazer somente passes declarados | `src/middle/validate.rs:336` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L336) | `validate` | Usa ir.passou para decidir até onde reproduzir; chama pass na linha 341. |
| Erro encontrado na reprodução invalida IR | `src/middle/validate.rs:344` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L344) | `validate` | Filtra Severidade::Erro e retorna falhas quando conjunto não está vazio na linha 354. |
| Comparação canônica final | `src/middle/validate.rs:359` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L359) | `validate` | `if &expected != ir` detecta tipos, IDs/escopos, chamadas, guardas, flags e catálogo divergentes. |

### Três trechos para abrir e explicar ao professor

**Parada por erro — abra `src/middle/mod.rs:89`:**

```rust
if diagnosticos
    .iter()
    .any(|d| d.severidade == Severidade::Erro)
{
    return Err(diagnosticos);
}
```

O passe já executou, mas a presença de pelo menos um erro impede que a próxima etapa comece; avisos sozinhos permitem continuar.

**Ordem CEI — abra `src/middle/passes/cei.rs:132` e depois `:139`:**

```rust
if e.verifica && (path.efeito || path.interacao) {
    // registra verificação fora de ordem
}
if e.escreve && path.interacao {
    // registra escrita depois de interação externa
}
```

`e` descreve a ação atual; `path` registra o que já ocorreu naquele caminho. Esses são os dois `if` que implementam a restrição de ordem.

**Validação final — abra `src/middle/validate.rs:359`:**

```rust
if &expected != ir {
    // retorna anomalia: IR difere da forma canônica
}
```

`expected` é a IR reconstruída e recalculada; `ir` é a recebida. Comparar ambas permite detectar uma flag ou um tipo alterado sem confiar na informação fornecida pelo chamador.

### Sequência de navegação na apresentação

1. `src/middle/mod.rs:83`: mostrar a chamada do lowering.
2. `src/middle/lower.rs:15`: mostrar que nomes/tipos são verificados antes de converter.
3. `src/middle/lower.rs:215`: seguir uma atribuição e localizar ID/tipo do destino.
4. `src/middle/mod.rs:87`: mostrar o laço que executa os passes; abrir `src/middle/passes/mod.rs:13` para a ordem.
5. `src/middle/passes/state_machine.rs:77`: mostrar a política de origem; `:86`, a de chamador; `:143`, o estado inalcançável.
6. `src/middle/passes/cei.rs:132`: mostrar exatamente onde uma verificação após escrita é recusada; `:139`, onde escrita após transferência é recusada.
7. `src/middle/passes/reentrancy.rs:10`: mostrar a condição que ativa a trava.
8. `src/middle/passes/errors.rs:16`: mostrar a associação de código/classe de erro.
9. `src/middle/mod.rs:96`: voltar ao ponto onde a IR é conferida após o passe.
10. `src/middle/validate.rs:320` e `:359`: mostrar reconstrução e comparação; depois retornar ao `run` da CLI para seguir ao backend.

## 6. Onde o Solidity é escrito, exatamente

Referência conferida no commit `594408a58bf6bcfbffc0f3de7336ec0756a7d81c`; as linhas abaixo apontam para a instrução ou condição relevante, não apenas para o começo do método. No Cursor, pressione **⌘P**, copie o texto `arquivo:linha` do link e pressione Enter; no GitHub, o link abre a linha da mesma versão.

Uma distinção para apresentar: algumas condições são executadas **pelo compilador Rust agora**, enquanto outras linhas Rust **escrevem um `if` no Solidity**, que só será executado quando o contrato rodar numa EVM.

### Entrada, validação e organização da saída

| O que localizar | Abra no Cursor / código da versão | Função | O que está naquele trecho |
|---|---|---|---|
| Validar a IR antes de gerar qualquer texto | [src/backend/mod.rs:50](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L50) | `emit` | Chama `validate::validate(program)`; falha da IR vira `BackendError` e encerra a emissão. |
| Exigir os cinco passes na ordem correta | [src/backend/mod.rs:68](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L68) | `emit` | Compara a sequência com `expected`; se não for igual, devolve erro na linha 74. |
| Emitir a licença | [src/backend/mod.rs:80](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L80) | `emit` | Escreve `// SPDX-License-Identifier: MIT`. |
| Fixar o compilador-alvo | [src/backend/mod.rs:81](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L81) | `emit` | Escreve `pragma solidity 0.8.20;`. |
| Percorrer as bibliotecas | [src/backend/mod.rs:83](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L83) | `emit` | Chama `emitter.library` para cada biblioteca na linha 84. |
| Percorrer os contratos | [src/backend/mod.rs:86](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L86) | `emit` | Chama `emitter.contract` para cada contrato na linha 87. |
| Devolver a fonte completa | [src/backend/mod.rs:89](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L89) | `emit` | Retorna a String `emitter.output`; não chama solc nem uma blockchain. |
| Adicionar indentação e quebra de linha | [src/backend/mod.rs:103](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L103) | `Emitter::line` | Se a linha não está vazia, acrescenta quatro espaços por nível; na linha 107 acrescenta a quebra. |
| Limpar políticas ao emitir biblioteca | [src/backend/mod.rs:111](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L111) | `Emitter::library` | Biblioteca não herda as políticas do contrato anterior. |
| Emitir o cabeçalho da biblioteca | [src/backend/mod.rs:112](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L112) | `Emitter::library` | Converte o nome com `names::library` e abre `library ... {`. |
| Descobrir erros usados por biblioteca | [src/backend/mod.rs:116](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L116) | `Emitter::library` | Chama `collect_errors`; as declarações são escritas na linha 119. |
| Emitir as funções da biblioteca | [src/backend/mod.rs:122](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L122) | `Emitter::library` | Chama `implementation`, sem wrapper público de contrato. |
| Rejeitar mais de 256 estados | [src/backend/mod.rs:131](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L131) | `Emitter::contract` | Condição Rust que impede emitir enum fora do limite de Solidity. |
| Carregar políticas do contrato atual | [src/backend/mod.rs:137](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L137) | `Emitter::contract` | Copia destino, origem e ID do chamador para usar no ponto da transição. |
| Abrir a declaração do contrato | [src/backend/mod.rs:148](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L148) | `Emitter::contract` | Escreve `contract CS_Contract_... {`. |
| Escrever as declarações de erro do contrato | [src/backend/mod.rs:151](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L151) | `Emitter::contract` | Percorre `contract.erros` e chama `errors::declaration`. |
| Gerar enum e variável de estado atual | [src/backend/mod.rs:153](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L153) | `Emitter::contract` | Se há estados, emite o enum na linha 160 e `cs_current_state` na linha 161. |
| Declarar variáveis persistentes privadas | [src/backend/mod.rs:164](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L164) | `Emitter::contract` | Escreve tipo de `types::solidity_type` e nome por ID de `names::symbol`. |
| Decidir se o Solidity precisa da trava | [src/backend/mod.rs:170](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L170) | `Emitter::contract` | Somente se `contract.trava_reentrancia` for verdadeiro gera os auxiliares das linhas 171–186. |
| Criar variável da trava | [src/backend/mod.rs:171](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L171) | `Emitter::contract` | Escreve `bool private cs_locked;`. |
| Gerar teste contra reentrada | [src/backend/mod.rs:175](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L175) | `Emitter::contract` | Escreve o `if (cs_locked) revert CS_ChamadaReentrante();` do modificador. |
| Ativar, executar o corpo e liberar a trava | [src/backend/mod.rs:176](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L176) | `Emitter::contract` | As três linhas 176–178 escrevem `true`, `_` e `false`, respectivamente. |
| Criar entrada para recebimento de Ether | [src/backend/mod.rs:182](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L182) | `Emitter::contract` | Escreve `receive() external payable`; a linha 184 também bloqueia reentrada. |
| Decidir se precisa de construtor | [src/backend/mod.rs:188](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L188) | `Emitter::contract` | Gera construtor se existir variável de estado ou estado do ciclo de vida. |
| Inicializar com o primeiro estado | [src/backend/mod.rs:192](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L192) | `Emitter::contract` | Obtém `estados.first()` e escreve a atribuição nas linhas 193–196. |
| Inicializar variáveis na ordem da IR | [src/backend/mod.rs:198](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L198) | `Emitter::contract` | Traduz cada inicializador em `expression` na linha 199 e atribui ao símbolo na linha 200. |
| Gerar wrapper e corpo de cada função | [src/backend/mod.rs:205](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L205) | `Emitter::contract` | Chama `wrapper` na linha 206 e `implementation` na linha 207. |
| Construir diagnóstico de emissão | [src/backend/mod.rs:31](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L31) | `BackendError::new` | Copia o span do fonte e armazena a mensagem; a formatação do terminal está na linha 41. |

### Funções públicas, corpos internos e comandos

| O que localizar | Abra no Cursor / código da versão | Função | O que está naquele trecho |
|---|---|---|---|
| Escolher proteção e mutabilidade do wrapper | [src/backend/mod.rs:218](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L218) | `Emitter::wrapper` | Escrita com trava recebe `cs_non_reentrant`; pura sem trava recebe `pure`; leitura ou pura que lê a trava recebe `view`. |
| Escrever a assinatura pública | [src/backend/mod.rs:225](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L225) | `Emitter::wrapper` | Combina nome, parâmetros, modificador e retorno em `function ... public ...`. |
| Bloquear reentrada em função de leitura/pura | [src/backend/mod.rs:232](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L232) | `Emitter::wrapper` | Se há trava e a função não é de escrita, escreve uma checagem de `cs_locked` na linha 233. |
| Chamar o corpo interno | [src/backend/mod.rs:241](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L241) | `Emitter::wrapper` | Monta `cs_body_nome(args)`; se a função retorna, escreve `return` na linha 243; senão apenas chama na linha 245. |
| Escolher mutabilidade do corpo | [src/backend/mod.rs:252](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L252) | `Emitter::implementation` | Mapeia `Pura` para `pure`, `Leitura` para `view`, `Escrita` para ausência de modificador. |
| Escrever assinatura interna e emitir corpo | [src/backend/mod.rs:258](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L258) | `Emitter::implementation` | Escreve `function ... internal ...`; chama `instructions` na linha 265. |
| Escolher tradução de cada instrução | [src/backend/mod.rs:278](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L278) | `Emitter::instructions` | O `match` diferencia os nós da IR; percorre todos os comandos na linha 277. |
| Declaração local | [src/backend/mod.rs:285](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L285) | `Emitter::instructions` | Traduz o inicializador e escreve declaração com tipo memory quando necessário nas linhas 286–290. |
| Atribuição | [src/backend/mod.rs:292](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L292) | `Emitter::instructions` | Traduz o valor na linha 293 e escreve `cs_vN = valor;` na linha 294. |
| Condicional | [src/backend/mod.rs:302](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L302) | `Emitter::instructions` | Escreve `if`; chama recursivamente `instructions(entao)` na linha 304; se houver ramo alternativo, escreve `else` na linha 309 e o percorre na 311. |
| Laço | [src/backend/mod.rs:318](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L318) | `Emitter::instructions` | Escreve `while`, percorre o corpo na linha 320 e fecha o bloco na 322. |
| Exigir precisa ter um erro associado | [src/backend/mod.rs:326](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L326) | `Emitter::instructions` | Lê `instruction.erro`; ausência produz `BackendError` na linha 329; extrai o código na linha 334. |
| Gerar verificação de exigir | [src/backend/mod.rs:335](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L335) | `Emitter::instructions` | Escreve `if (!(condição)) revert CS_CondicaoNaoAtendida(codigo);`. |
| Encaminhar uma transferência | [src/backend/mod.rs:339](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L339) | `Emitter::instructions` | Chama `self.transfer(valor, destino, module)`. |
| Retornar valor ou retornar vazio | [src/backend/mod.rs:340](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L340) | `Emitter::instructions` | Com valor, traduz e escreve `return valor;` na linha 343; sem valor, escreve `return;` na 345. |
| Chamada isolada | [src/backend/mod.rs:347](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L347) | `Emitter::instructions` | Traduz a chamada e escreve `chamada;` na linha 349. |
| Filtrar política pelo destino da mudança | [src/backend/mod.rs:354](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L354) | `Emitter::instructions` | Seleciona políticas cujo destino seja o estado solicitado; filtro exato na linha 357. |
| Revalidar política no momento da mudança | [src/backend/mod.rs:363](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L363) | `Emitter::instructions` | Escreve teste do estado de origem na linha 363 e do chamador na linha 364, antes da atribuição. |
| Atualizar estado atual | [src/backend/mod.rs:366](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L366) | `Emitter::instructions` | Escreve a atribuição do membro do enum à variável `cs_current_state`. |
| Gerar guarda de estado da função | [src/backend/mod.rs:373](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L373) | `Emitter::instructions` | Traduz `ExigirEstado` para comparação com `cs_current_state` e erro com esperado/atual. |
| Gerar autorização da função | [src/backend/mod.rs:377](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L377) | `Emitter::instructions` | Traduz `ExigirChamador` para comparação de `msg.sender` com o endereço global autorizado. |
| Preparar tipos e nomes dos parâmetros | [src/backend/mod.rs:413](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L413) | `parameters` | Cada parâmetro usa `types::memory_type` e `names::symbol`; junta a lista na linha 421. |
| Preparar tipo de retorno opcional | [src/backend/mod.rs:428](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L428) | `return_type` | Se há tipo, emite `returns (...)`; se não há, devolve string vazia na linha 429. |

### Transferência: avaliar, conferir fundos, chamar e tratar falha

| O que localizar | Abra no Cursor / código da versão | Função | O que está naquele trecho |
|---|---|---|---|
| Traduzir valor e destino uma vez | [src/backend/mod.rs:392](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L392) | `Emitter::transfer` | Chama `expression` para valor na linha 392 e destino na 393. |
| Numerar temporários sem colisões | [src/backend/mod.rs:394](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L394) | `Emitter::transfer` | Obtém `transfer_id` e incrementa o contador na linha 395. |
| Guardar quantidade e destinatário | [src/backend/mod.rs:398](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L398) | `Emitter::transfer` | Escreve `cs_amountN` na linha 398 e `cs_destinationN` na 399. |
| Conferir Ether real disponível | [src/backend/mod.rs:400](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L400) | `Emitter::transfer` | Escreve o teste `address(this).balance < cs_amountN`; não compara com a variável de contabilidade `saldo`. |
| Executar a chamada EVM no Solidity gerado | [src/backend/mod.rs:401](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L401) | `Emitter::transfer` | Escreve `payable(destino).call{value: quantidade}("")`, capturando o booleano de sucesso. |
| Não ignorar falha do destinatário | [src/backend/mod.rs:402](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L402) | `Emitter::transfer` | Escreve `if (!cs_successN) revert CS_TransferenciaFalhou(...)`. |

### Expressões, literais, nomes, tipos e erros

| O que localizar | Abra no Cursor / código da versão | Função | O que está naquele trecho |
|---|---|---|---|
| Rejeitar número vazio, não decimal ou com zero à esquerda | [src/backend/mod.rs:437](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L437) | `expression` | É uma checagem Rust defensiva; erro aparece na linha 441. |
| Escrever literal numérico | [src/backend/mod.rs:446](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L446) | `expression` | Usa `uint256(valor)` para conservar divisão inteira e domínio numérico do destino. |
| Interpretar texto como endereço pelo tipo resolvido | [src/backend/mod.rs:448](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L448) | `expression` | Só entra nesse ramo quando `expr.tipo == Some(Type::Endereco)`. |
| Conferir endereço literal novamente | [src/backend/mod.rs:449](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L449) | `expression` | Exige 42 bytes, prefixo `0x` e 40 dígitos hexadecimais; erro na linha 453. |
| Escrever endereço sem depender de checksum no literal Solidity | [src/backend/mod.rs:458](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L458) | `expression` | Emite `address(bytes20(hex"..."))`. |
| Escrever texto, lógico e referência | [src/backend/mod.rs:460](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L460) | `expression` | Texto vai para `string_literal`; lógico vira `true/false` na linha 461; referência vira nome por ID na 462. |
| Gerar negação lógica e rejeitar negação numérica | [src/backend/mod.rs:466](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L466) | `expression` | Negação lógica vira `!`; a forma numérica cai em erro na linha 470. |
| Preservar agrupamento de expressão binária | [src/backend/mod.rs:480](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L480) | `expression` | Traduz esquerda/direita e parentiza a operação na linha 482. |
| Gerar argumentos de chamada | [src/backend/mod.rs:489](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L489) | `expression` | Traduz recursivamente cada argumento e junta a lista. |
| Distinguir chamada do mesmo módulo de biblioteca | [src/backend/mod.rs:495](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L495) | `expression` | Mesmo módulo chama corpo interno; outro módulo chama biblioteca prefixada na linha 498. |
| Converter operadores aritméticos e comparadores | [src/backend/mod.rs:505](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L505) | `operator` | O match mapeia `Soma` para `+`, `Sub` para `-` e demais operadores nas linhas 506–515. |
| Preservar curto-circuito lógico | [src/backend/mod.rs:516](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L516) | `operator` | `E` vira `&&`; `Ou` vira `\|\|` na linha 517. |
| Reunir erros de biblioteca sem repetir | [src/backend/mod.rs:526](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L526) | `collect_errors` | Insere tipo de erro apenas se ainda não existe; trata transferências na linha 531 e desce pelos blocos nas linhas 538–542. |
| Codificar nomes e impedir colisões | [src/backend/names.rs:7](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L7) | `encode` | Mantém alfanuméricos, dobra `_` na linha 9 e codifica outros bytes na linha 10. |
| Nome do contrato | [src/backend/names.rs:17](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L17) | `contract` | Prefixo `CS_Contract_`. |
| Nome da biblioteca | [src/backend/names.rs:21](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L21) | `library` | Prefixo `CS_Library_`. |
| Nome da entrada pública | [src/backend/names.rs:25](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L25) | `function` | Prefixo `cs_fn_`. |
| Nome do corpo interno | [src/backend/names.rs:29](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L29) | `implementation` | Prefixo `cs_body_`. |
| Nome de variável por ID | [src/backend/names.rs:33](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L33) | `symbol` | Formato `cs_vN`. |
| Nome do membro de estado | [src/backend/names.rs:37](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L37) | `state` | Prefixo `cs_state_`. |
| Converter os quatro tipos | [src/backend/types.rs:5](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L5) | `solidity_type` | `numero → uint256`, `texto → string`, `logico → bool`, `endereco → address` nas linhas 6–9. |
| Adicionar localização memory para texto | [src/backend/types.rs:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L15) | `memory_type` | Se é texto devolve `string memory`; caso contrário usa `solidity_type` na linha 18. |
| Escapar texto UTF-8 | [src/backend/types.rs:26](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L26) | `string_literal` | Trata aspas, barra e quebras; bytes não ASCII viram `\xNN` na linha 33. |
| Declarar EstadoInvalido | [src/backend/errors.rs:6](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L6) | `declaration` | Erro com estado esperado e atual. |
| Declarar ChamadorNaoAutorizado | [src/backend/errors.rs:8](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L8) | `declaration` | Erro com endereço esperado e atual. |
| Declarar CondicaoNaoAtendida | [src/backend/errors.rs:10](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L10) | `declaration` | Erro com código que identifica o ponto de exigir. |
| Declarar SaldoInsuficiente | [src/backend/errors.rs:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L12) | `declaration` | Erro com Ether disponível e necessário. |
| Declarar TransferenciaFalhou | [src/backend/errors.rs:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L15) | `declaration` | Erro com destinatário e valor. |
| Declarar ChamadaReentrante | [src/backend/errors.rs:17](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L17) | `declaration` | Erro sem parâmetros, usado pela trava. |

## A saída do Cofre: de qual linha veio cada bloco?

No exemplo atual, **`cs_v0 = saldo`, `cs_v1 = saques` e `cs_v2 = dono`**. As declarações no `.contrato` estão nas linhas 4, 5 e 6. O lowering percorre as variáveis na ordem da declaração em [src/middle/lower.rs:309](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L309), pede um ID na linha 311 e registra nome/ID/tipo na 312; o contador é incrementado em [src/middle/lower.rs:47](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L47). Os IDs são específicos deste programa, não nomes fixos para qualquer contrato.

| Bloco visto no Solidity do Cofre | Onde o Rust escreve esse bloco | Origem no `.contrato` / motivo |
|---|---|---|
| Licença e `pragma solidity 0.8.20` | [src/backend/mod.rs:80](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L80) | Cabeçalho automático do backend; pragma está na linha 81. |
| `contract CS_Contract_Cofre` | [src/backend/mod.rs:148](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L148) | [examples/cofre.contrato:2](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L2) — Nome do contrato codificado por `names::contract`. |
| Seis declarações `error CS_...` | [src/backend/mod.rs:151](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L151) | Catálogo calculado no middle-end; assinaturas em `src/backend/errors.rs:6` a `:17`. |
| `enum CS_State { cs_state_Aberto, cs_state_Encerrado }` | [src/backend/mod.rs:160](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L160) | [examples/cofre.contrato:3](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L3) — Estados declarados pelo autor. |
| `CS_State private cs_current_state` | [src/backend/mod.rs:161](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L161) | [examples/cofre.contrato:3](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L3) — Variável de controle criada pelo compilador. |
| `uint256 private cs_v0` | [src/backend/mod.rs:164](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L164) | [examples/cofre.contrato:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L4) — `saldo: numero` gera uint256. |
| `uint256 private cs_v1` | [src/backend/mod.rs:164](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L164) | [examples/cofre.contrato:5](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L5) — `saques: numero` gera uint256. |
| `address private cs_v2` | [src/backend/mod.rs:164](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L164) | [examples/cofre.contrato:6](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L6) — `dono: endereco` gera address. |
| `bool private cs_locked` | [src/backend/mod.rs:171](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L171) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Criada porque este contrato possui transferência externa. |
| Modificador `cs_non_reentrant` | [src/backend/mod.rs:173](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L173) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Proteção automática: testa na 175, ativa na 176, executa `_` na 177, libera na 178. |
| `receive() external payable` | [src/backend/mod.rs:182](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L182) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Entrada automática para receber Ether; isso não aumenta a variável contábil saldo. |
| `constructor()` | [src/backend/mod.rs:190](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L190) | Gerado por haver variáveis e estados. |
| `cs_current_state = CS_State.cs_state_Aberto` | [src/backend/mod.rs:193](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L193) | [examples/cofre.contrato:3](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L3) — O primeiro estado declarado é o inicial. |
| `cs_v0 = uint256(1000)` | [src/backend/mod.rs:200](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L200) | [examples/cofre.contrato:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L4) — Inicializador de saldo; literal produzido em `src/backend/mod.rs:446`. |
| `cs_v1 = uint256(0)` | [src/backend/mod.rs:200](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L200) | [examples/cofre.contrato:5](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L5) — Inicializador de saques. |
| `cs_v2 = address(bytes20(hex"1111..."))` | [src/backend/mod.rs:200](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L200) | [examples/cofre.contrato:6](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L6) — Inicializador de dono; conversão de literal em `src/backend/mod.rs:458`. |
| `function cs_fn_sacar() public cs_non_reentrant` | [src/backend/mod.rs:225](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L225) | [examples/cofre.contrato:8](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L8) — Wrapper da função sacar; escolha da trava na 219. |
| Chamada `cs_body_sacar()` | [src/backend/mod.rs:245](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L245) | [examples/cofre.contrato:8](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L8) — Wrapper encaminha para a implementação interna. |
| `function cs_body_sacar() internal` | [src/backend/mod.rs:258](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L258) | [examples/cofre.contrato:8](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L8) — Corpo real da função sacar. |
| Guarda `cs_current_state != ...Aberto` em sacar | [src/backend/mod.rs:373](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L373) | [examples/cofre.contrato:8](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L8) — Tradução da instrução injetada a partir de `quando Aberto`. |
| Autorização `msg.sender != cs_v2` em sacar | [src/backend/mod.rs:377](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L377) | [examples/cofre.contrato:8](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L8) — Tradução da instrução injetada a partir de `somente dono`. |
| `if (!(cs_v0 >= uint256(100))) revert ... (3)` | [src/backend/mod.rs:335](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L335) | [examples/cofre.contrato:9](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L9) — Comando exigir; operador `>=` mapeado em `src/backend/mod.rs:515`. |
| `cs_v1 = (cs_v1 + uint256(1))` | [src/backend/mod.rs:294](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L294) | [examples/cofre.contrato:10](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L10) — Atribuição; expressão binária montada na 482 e soma mapeada na 506. |
| `cs_v0 = (cs_v0 - uint256(100))` | [src/backend/mod.rs:294](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L294) | [examples/cofre.contrato:11](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L11) — Atribuição; subtração mapeada na 507, com underflow nativo de Solidity. |
| Bloco com `cs_amount0` e `cs_destination0` | [src/backend/mod.rs:398](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L398) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Temporários da transferência; destino na 399. |
| `if (address(this).balance < cs_amount0)` | [src/backend/mod.rs:400](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L400) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Conferência automática de Ether real, separada do saldo contábil. |
| `payable(cs_destination0).call{value: cs_amount0}("")` | [src/backend/mod.rs:401](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L401) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Envio de Ether com captura de sucesso. |
| `if (!cs_success0) revert CS_TransferenciaFalhou(...)` | [src/backend/mod.rs:402](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L402) | [examples/cofre.contrato:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L12) — Tratamento de falha da chamada externa. |
| Wrapper `cs_fn_encerrar` e chamada do corpo | [src/backend/mod.rs:225](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L225) | [examples/cofre.contrato:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L15) — Mesma rotina de wrapper; função de escrita também recebe a trava compartilhada. |
| Corpo `cs_body_encerrar` | [src/backend/mod.rs:258](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L258) | [examples/cofre.contrato:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L15) — Implementação interna da função encerrar. |
| Guardas de estado e dono em encerrar | [src/backend/mod.rs:373](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L373) | [examples/cofre.contrato:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L15) — Estado na 373 e chamador na 377. |
| `cs_current_state = ...Encerrado` | [src/backend/mod.rs:366](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L366) | [examples/cofre.contrato:16](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L16) — Tradução de mudar para Encerrado; este Cofre não declara regra global adicional. |
| Wrapper `cs_fn_consultar__saldo() public view` | [src/backend/mod.rs:225](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L225) | [examples/cofre.contrato:19](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L19) — Retorno e mutabilidade da função; `_` dobra em `src/backend/names.rs:9`. |
| `if (cs_locked) revert ...` na consulta | [src/backend/mod.rs:233](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L233) | [examples/cofre.contrato:19](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L19) — Wrapper de leitura bloqueia reentrada sem escrever na trava. |
| `return cs_body_consultar__saldo()` | [src/backend/mod.rs:243](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L243) | [examples/cofre.contrato:19](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L19) — Wrapper devolve o resultado da implementação interna. |
| Corpo interno `view returns (uint256)` | [src/backend/mod.rs:258](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L258) | [examples/cofre.contrato:19](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L19) — Mutabilidade `view` selecionada na 254; retorno calculado em `return_type`. |
| `return cs_v0` | [src/backend/mod.rs:343](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L343) | [examples/cofre.contrato:20](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/examples/cofre.contrato#L20) — Tradução do retorno de saldo; referência resolve para ID 0. |

### Por que o exigir do Cofre recebeu código 3?

A numeração está em [src/middle/passes/errors.rs:16](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L16): para cada instrução que tem erro, incrementa o contador na linha 17 e armazena o código na 21. A guarda de estado injetada é o ponto 1, a guarda do chamador é o ponto 2, e o `exigir saldo >= 100` escrito pelo autor é o ponto 3. O backend só lê esse código em [src/backend/mod.rs:326](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L326) e o coloca no texto na linha 336; ele não decide que o exigir tem número 3 por conta própria.

### Três trechos para mostrar ao professor

**Verificação que acontece durante a compilação Rust** — abra `src/backend/mod.rs:50`:

```rust
validate::validate(program).map_err(|errors| { /* converte os diagnósticos */ })?;
```

Se a IR é inválida, `?` devolve o erro e a emissão não prossegue.

**Rust escrevendo uma verificação futura em Solidity** — abra `src/backend/mod.rs:400`:

```rust
self.line(&format!("if (address(this).balance < cs_amount{id}) revert CS_SaldoInsuficiente(address(this).balance, cs_amount{id});"));
```

Esse `if` está dentro de um texto: o Rust o escreve, e a EVM avaliará a condição quando a transferência do contrato for executada.

**Proteger a entrada sem impedir chamadas internas** — abra `src/backend/mod.rs:241`:

```rust
let call = format!("{}({arguments})", names::implementation(&function.nome));
```

O wrapper público tem a trava; a chamada escrita aponta ao `cs_body_...` interno. A aquisição da trava é escolhida em `src/backend/mod.rs:219`, e sua execução gerada é definida nas linhas 175–178.

### Sequência prática de navegação no Cursor

1. `examples/cofre.contrato:8` — leia a assinatura de sacar.
2. `src/backend/mod.rs:225` — mostre onde nasce sua entrada pública.
3. `src/backend/mod.rs:219` — mostre por que ela recebe o modificador.
4. `src/backend/mod.rs:258` — mostre onde nasce o corpo interno.
5. `src/backend/mod.rs:373` e `src/backend/mod.rs:377` — mostre as guardas de estado e dono.
6. `src/backend/mod.rs:335` — mostre a geração do exigir.
7. `src/backend/mod.rs:294` — mostre as atribuições de saques e saldo.
8. `src/backend/mod.rs:400`, `:401` e `:402` — mostre os fundos, o envio e a falha.
9. `src/backend/mod.rs:89` — mostre a entrega da String pronta ao chamador.

## 7. Estruturas: onde estão os dados que as funções recebem

Use este índice para apontar a declaração dos campos, sem confundir uma estrutura de dados com uma função que a verifica.


### src/ast.rs

| Estrutura/tipo/constante | Localização exata |
|---|---|
| `const VERSAO_AST` | `src/ast.rs:3` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L3) |
| `struct Span` | `src/ast.rs:7` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L7) |
| `struct Program` | `src/ast.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L16) |
| `struct Library` | `src/ast.rs:25` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L25) |
| `struct Contract` | `src/ast.rs:32` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L32) |
| `struct State` | `src/ast.rs:45` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L45) |
| `struct RegraDeTransicao` | `src/ast.rs:51` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L51) |
| `enum Type` | `src/ast.rs:60` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L60) |
| `struct Variable` | `src/ast.rs:68` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L68) |
| `struct Param` | `src/ast.rs:76` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L76) |
| `struct Function` | `src/ast.rs:83` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L83) |
| `struct Stmt` | `src/ast.rs:97` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L97) |
| `enum StmtKind` | `src/ast.rs:103` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L103) |
| `struct Expr` | `src/ast.rs:141` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L141) |
| `enum ExprKind` | `src/ast.rs:149` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L149) |
| `enum UnaryOp` | `src/ast.rs:172` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L172) |
| `enum BinaryOp` | `src/ast.rs:179` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L179) |

### src/symbol_table.rs

| Estrutura/tipo/constante | Localização exata |
|---|---|
| `struct Symbol` | `src/symbol_table.rs:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L6) |
| `struct FunctionSig` | `src/symbol_table.rs:11` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L11) |
| `type FunctionSignatures` | `src/symbol_table.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L16) |
| `struct SymbolError` | `src/symbol_table.rs:19` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L19) |
| `struct SymbolTable` | `src/symbol_table.rs:25` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L25) |

### src/middle/ir.rs

| Estrutura/tipo/constante | Localização exata |
|---|---|
| `const VERSAO_IR` | `src/middle/ir.rs:5` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L5) |
| `type SymbolId` | `src/middle/ir.rs:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L6) |
| `struct ProgramIR` | `src/middle/ir.rs:9` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L9) |
| `struct BibliotecaIR` | `src/middle/ir.rs:22` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L22) |
| `struct ContratoIR` | `src/middle/ir.rs:28` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L28) |
| `struct EstadoIR` | `src/middle/ir.rs:40` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L40) |
| `struct RegraTransicaoIR` | `src/middle/ir.rs:45` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L45) |
| `struct VariavelIR` | `src/middle/ir.rs:52` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L52) |
| `struct ParametroIR` | `src/middle/ir.rs:60` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L60) |
| `enum Mutabilidade` | `src/middle/ir.rs:68` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L68) |
| `struct FuncaoIR` | `src/middle/ir.rs:74` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L74) |
| `struct ExprIR` | `src/middle/ir.rs:86` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L86) |
| `enum ExprKindIR` | `src/middle/ir.rs:93` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L93) |
| `struct Instrucao` | `src/middle/ir.rs:116` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L116) |
| `enum Operacao` | `src/middle/ir.rs:140` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L140) |
| `enum TipoErro` | `src/middle/ir.rs:199` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L199) |
| `struct ErroLocal` | `src/middle/ir.rs:208` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L208) |

## 8. Índice de TODAS as funções e métodos do compilador

Estas linhas são a **declaração da função inteira**; as tabelas anteriores apontam para o `if`, `match`, chamada ou emissão específico dentro dela. Busque pelo nome da função com ⌘F neste mapa; nomes iguais em módulos distintos aparecem com seus respectivos arquivos.


### src/backend/errors.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `declaration` | `src/backend/errors.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L4) |

### src/backend/mod.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `new` | `src/backend/mod.rs:29` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L29) |
| `fmt` | `src/backend/mod.rs:38` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L38) |
| `emit` | `src/backend/mod.rs:49` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L49) |
| `line` | `src/backend/mod.rs:102` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L102) |
| `library` | `src/backend/mod.rs:110` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L110) |
| `contract` | `src/backend/mod.rs:130` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L130) |
| `wrapper` | `src/backend/mod.rs:217` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L217) |
| `implementation` | `src/backend/mod.rs:251` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L251) |
| `instructions` | `src/backend/mod.rs:272` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L272) |
| `transfer` | `src/backend/mod.rs:386` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L386) |
| `parameters` | `src/backend/mod.rs:409` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L409) |
| `return_type` | `src/backend/mod.rs:424` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L424) |
| `expression` | `src/backend/mod.rs:434` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L434) |
| `operator` | `src/backend/mod.rs:504` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L504) |
| `collect_errors` | `src/backend/mod.rs:523` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L523) |

### src/backend/names.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `encode` | `src/backend/names.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L4) |
| `contract` | `src/backend/names.rs:16` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L16) |
| `library` | `src/backend/names.rs:20` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L20) |
| `function` | `src/backend/names.rs:24` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L24) |
| `implementation` | `src/backend/names.rs:28` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L28) |
| `symbol` | `src/backend/names.rs:32` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L32) |
| `state` | `src/backend/names.rs:36` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L36) |

### src/backend/types.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `solidity_type` | `src/backend/types.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L4) |
| `memory_type` | `src/backend/types.rs:14` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L14) |
| `string_literal` | `src/backend/types.rs:23` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L23) |

### src/lib.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `is_keyword` | `src/lib.rs:18` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L18) |
| `span` | `src/lib.rs:43` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L43) |
| `kind` | `src/lib.rs:54` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L54) |
| `binary_op` | `src/lib.rs:64` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L64) |
| `expression` | `src/lib.rs:82` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L82) |
| `parse_param` | `src/lib.rs:189` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L189) |
| `parse_block` | `src/lib.rs:203` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L203) |
| `parse_stmt` | `src/lib.rs:209` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L209) |
| `parse_function` | `src/lib.rs:302` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L302) |
| `parse_library` | `src/lib.rs:349` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L349) |
| `parse_contract` | `src/lib.rs:367` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L367) |
| `parse` | `src/lib.rs:454` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L454) |

### src/main.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `run` | `src/main.rs:16` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L16) |
| `main` | `src/main.rs:73` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L73) |

### src/middle/ir.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `passou` | `src/middle/ir.rs:17` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L17) |
| `nova` | `src/middle/ir.rs:123` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L123) |
| `injetada` | `src/middle/ir.rs:131` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L131) |
| `expressoes` | `src/middle/ir.rs:184` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L184) |
| `visitar` | `src/middle/ir.rs:214` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L214) |

### src/middle/lower.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `lower` | `src/middle/lower.rs:14` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L14) |
| `id` | `src/middle/lower.rs:45` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L45) |
| `lookup` | `src/middle/lower.rs:50` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L50) |
| `expr` | `src/middle/lower.rs:68` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L68) |
| `block` | `src/middle/lower.rs:169` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L169) |
| `stmt` | `src/middle/lower.rs:189` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L189) |
| `function` | `src/middle/lower.rs:256` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L256) |
| `program` | `src/middle/lower.rs:291` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L291) |

### src/middle/mod.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `erro` | `src/middle/mod.rs:36` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L36) |
| `aviso` | `src/middle/mod.rs:40` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L40) |
| `novo` | `src/middle/mod.rs:44` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L44) |
| `fmt` | `src/middle/mod.rs:61` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L61) |
| `analyze` | `src/middle/mod.rs:82` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L82) |
| `check_ir` | `src/middle/mod.rs:107` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L107) |

### src/middle/passes/cei.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `unir` | `src/middle/passes/cei.rs:17` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L17) |
| `mutabilidade` | `src/middle/passes/cei.rs:23` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L23) |
| `expressoes` | `src/middle/passes/cei.rs:34` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L34) |
| `bloco` | `src/middle/passes/cei.rs:61` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L61) |
| `resumos` | `src/middle/passes/cei.rs:87` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L87) |
| `erro` | `src/middle/passes/cei.rs:128` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L128) |
| `aplicar` | `src/middle/passes/cei.rs:131` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L131) |
| `check_expr` | `src/middle/passes/cei.rs:149` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L149) |
| `check_block` | `src/middle/passes/cei.rs:187` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L187) |
| `verificar` | `src/middle/passes/cei.rs:286` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L286) |
| `run` | `src/middle/passes/cei.rs:310` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L310) |

### src/middle/passes/errors.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `number` | `src/middle/passes/errors.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L4) |
| `run` | `src/middle/passes/errors.rs:34` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L34) |

### src/middle/passes/reentrancy.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `run` | `src/middle/passes/reentrancy.rs:7` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L7) |

### src/middle/passes/state_machine.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `verificar` | `src/middle/passes/state_machine.rs:10` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L10) |
| `add` | `src/middle/passes/state_machine.rs:158` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L158) |
| `count_expr` | `src/middle/passes/state_machine.rs:161` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L161) |
| `count_paths` | `src/middle/passes/state_machine.rs:184` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L184) |
| `count_block` | `src/middle/passes/state_machine.rs:215` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L215) |
| `transicoes` | `src/middle/passes/state_machine.rs:220` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L220) |
| `run` | `src/middle/passes/state_machine.rs:247` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L247) |

### src/middle/validate.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `error` | `src/middle/validate.rs:21` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L21) |
| `insert` | `src/middle/validate.rs:27` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L27) |
| `name` | `src/middle/validate.rs:32` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L32) |
| `expr` | `src/middle/validate.rs:41` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L41) |
| `qualify_calls` | `src/middle/validate.rs:77` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L77) |
| `module_expr` | `src/middle/validate.rs:97` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L97) |
| `register_body` | `src/middle/validate.rs:102` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L102) |
| `block` | `src/middle/validate.rs:115` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L115) |
| `function` | `src/middle/validate.rs:190` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L190) |
| `program` | `src/middle/validate.rs:209` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L209) |
| `validate` | `src/middle/validate.rs:292` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L292) |

### src/symbol_table.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `default` | `src/symbol_table.rs:30` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L30) |
| `new` | `src/symbol_table.rs:38` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L38) |
| `push_scope` | `src/symbol_table.rs:42` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L42) |
| `pop_scope` | `src/symbol_table.rs:47` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L47) |
| `insert` | `src/symbol_table.rs:56` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L56) |
| `lookup` | `src/symbol_table.rs:71` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L71) |
| `lookup_type` | `src/symbol_table.rs:75` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L75) |
| `contains_in_current_scope` | `src/symbol_table.rs:79` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L79) |
| `scope_depth` | `src/symbol_table.rs:85` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L85) |
| `is_global` | `src/symbol_table.rs:90` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L90) |
| `function_key` | `src/symbol_table.rs:100` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L100) |

### src/verify.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `new` | `src/verify.rs:24` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L24) |
| `fmt` | `src/verify.rs:33` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L33) |
| `verify_program` | `src/verify.rs:58` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L58) |
| `register_module` | `src/verify.rs:111` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L111) |
| `collect_function_signatures` | `src/verify.rs:128` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L128) |
| `verify_library` | `src/verify.rs:177` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L177) |
| `verify_contract` | `src/verify.rs:199` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L199) |
| `verify_function` | `src/verify.rs:317` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L317) |
| `contains_call` | `src/verify.rs:375` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L375) |
| `statement_returns` | `src/verify.rs:386` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L386) |
| `block_returns` | `src/verify.rs:398` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L398) |
| `check_block` | `src/verify.rs:402` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L402) |
| `check_stmt` | `src/verify.rs:431` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L431) |
| `check_expr_as` | `src/verify.rs:559` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L559) |
| `check_expr` | `src/verify.rs:582` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L582) |
| `check_call` | `src/verify.rs:682` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L682) |
| `require_type_pair` | `src/verify.rs:737` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L737) |
| `type_mismatch` | `src/verify.rs:757` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L757) |
| `type_name` | `src/verify.rs:768` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L768) |
| `fits_uint256` | `src/verify.rs:777` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L777) |
| `is_address_literal` | `src/verify.rs:794` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L794) |

## 9. Índice exato dos testes Rust e seus helpers


### tests/backend_solidity.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `generated` | `tests/backend_solidity.rs:3` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L3) |
| `emits_deterministic_solidity_from_final_ir` | `tests/backend_solidity.rs:10` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L10) |
| `preserves_scopes_text_bytes_and_solidity_reserved_names` | `tests/backend_solidity.rs:23` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L23) |
| `uses_integer_arithmetic_and_parenthesized_precedence` | `tests/backend_solidity.rs:45` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L45) |
| `emits_libraries_recursion_control_flow_and_calls` | `tests/backend_solidity.rs:52` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L52) |
| `transfers_evaluate_arguments_once_check_ether_and_observe_failure` | `tests/backend_solidity.rs:64` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L64) |
| `shared_lock_protects_every_public_entry_and_preserves_internal_calls` | `tests/backend_solidity.rs:83` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L83) |
| `rejects_wrong_ir_version_and_missing_passes_before_emission` | `tests/backend_solidity.rs:100` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L100) |
| `rejects_noncanonical_numbers_in_programmatically_built_ir` | `tests/backend_solidity.rs:111` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L111) |
| `protected_transition_rechecks_policy_at_the_point_of_write` | `tests/backend_solidity.rs:120` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L120) |
| `generated_examples_compile_with_solc_0820` | `tests/backend_solidity.rs:138` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L138) |

### tests/cli.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `new` | `tests/cli.rs:12` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L12) |
| `drop` | `tests/cli.rs:24` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L24) |
| `run` | `tests/cli.rs:29` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L29) |
| `help_succeeds_and_unknown_options_fail_without_program_output` | `tests/cli.rs:37` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L37) |
| `every_current_example_supports_ast_ir_and_solidity_modes` | `tests/cli.rs:55` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L55) |
| `invalid_syntax_and_types_never_emit_partial_output_in_any_mode` | `tests/cli.rs:91` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L91) |
| `security_examples_fail_in_middle_end_and_solidity_modes` | `tests/cli.rs:105` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L105) |

### tests/frontend.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `parses_program_with_library_contract_and_nested_control_flow` | `tests/frontend.rs:40` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L40) |
| `expressions_preserve_precedence_and_qualified_calls` | `tests/frontend.rs:73` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L73) |
| `parses_local_variables_unary_logic_transfer_calls_and_empty_return` | `tests/frontend.rs:123` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L123) |
| `counter_preserves_tree_order_and_source_spans` | `tests/frontend.rs:182` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L182) |
| `accepts_types_literals_comments_and_line_endings` | `tests/frontend.rs:206` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L206) |
| `rejects_malformed_documents_with_location` | `tests/frontend.rs:234` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L234) |
| `parser_builds_syntax_tree_without_semantic_validation` | `tests/frontend.rs:255` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L255) |
| `accepts_empty_program_and_large_integer_literal` | `tests/frontend.rs:267` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L267) |
| `cli_reports_invalid_file_without_json_output` | `tests/frontend.rs:283` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L283) |
| `ast_can_be_deserialized_from_json` | `tests/frontend.rs:294` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L294) |

### tests/ir.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `ir` | `tests/ir.rs:10` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L10) |
| `validates_canonical_ir_and_detects_wrong_version_or_stage_order` | `tests/ir.rs:25` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L25) |
| `refuses_omitted_or_repeated_passes` | `tests/ir.rs:36` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L36) |
| `catches_forged_operand_type_and_missing_reference` | `tests/ir.rs:44` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L44) |
| `catches_duplicate_symbol_ids_and_wrong_scope_binding` | `tests/ir.rs:63` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L63) |
| `catches_mutability_and_lock_metadata_tampering` | `tests/ir.rs:78` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L78) |
| `catches_error_code_and_catalog_tampering` | `tests/ir.rs:90` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L90) |
| `catches_injected_flags_on_user_operations` | `tests/ir.rs:103` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L103) |
| `catches_guard_removal_and_delivery_policy_changes` | `tests/ir.rs:109` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L109) |
| `catches_forged_call_target_arity_and_result_type` | `tests/ir.rs:124` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L124) |
| `canonical_validation_rechecks_cei_after_forged_reordering` | `tests/ir.rs:146` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L146) |

### tests/middle.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `analyze_source` | `tests/middle.rs:11` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L11) |
| `failure` | `tests/middle.rs:14` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L14) |
| `contract` | `tests/middle.rs:23` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L23) |
| `typed_ir_covers_full_pipeline_and_mutability` | `tests/middle.rs:34` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L34) |
| `caller_and_local_shadowing_have_distinct_resolved_ids` | `tests/middle.rs:64` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L64) |
| `permits_local_arithmetic_before_checks_because_locals_are_not_storage` | `tests/middle.rs:91` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L91) |
| `rejects_state_effect_after_transfer_and_check_after_effect` | `tests/middle.rs:98` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L98) |
| `checks_separate_paths_then_merges_at_following_instruction` | `tests/middle.rs:110` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L110) |
| `terminated_branch_does_not_contaminate_following_path` | `tests/middle.rs:123` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L123) |
| `loops_consider_effects_of_later_iterations` | `tests/middle.rs:130` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L130) |
| `propagates_effects_through_calls_and_recursive_fixed_point` | `tests/middle.rs:141` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L141) |
| `effectful_call_after_transfer_is_rejected` | `tests/middle.rs:158` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L158) |
| `effectful_calls_are_only_allowed_as_isolated_commands` | `tests/middle.rs:169` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L169) |
| `library_calls_are_qualified_and_address_literals_typed_contextually` | `tests/middle.rs:181` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L181) |
| `injects_state_and_authorization_guards_and_preserves_delivery_policy` | `tests/middle.rs:223` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L223) |
| `rejects_bypass_inside_nested_conditional_and_mutation_of_policy_owner` | `tests/middle.rs:240` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L240) |
| `unreachable_states_and_repeated_transitions_fail_at_state_pass` | `tests/middle.rs:255` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L255) |
| `all_writing_entry_points_share_lock_when_any_function_can_transfer` | `tests/middle.rs:265` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L265) |
| `zero_transfer_is_warning_not_compilation_failure` | `tests/middle.rs:291` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L291) |
| `error_codes_are_unique_across_modules_and_nested_blocks` | `tests/middle.rs:300` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L300) |
| `invalid_ast_is_reported_instead_of_panicking_at_lowering_boundary` | `tests/middle.rs:323` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L323) |
| `transition_limit_includes_helpers_recursion_and_loop_calls` | `tests/middle.rs:330` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L330) |

### tests/semantic.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `verify` | `tests/semantic.rs:7` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L7) |
| `accepts_imported_library_calls_recursion_and_nested_scopes` | `tests/semantic.rs:13` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L13) |
| `cli_does_not_emit_ast_json_for_semantically_invalid_program` | `tests/semantic.rs:53` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L53) |
| `validates_imports_modules_and_duplicate_declarations` | `tests/semantic.rs:71` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L71) |
| `only_imported_library_modules_can_be_called_qualifiably` | `tests/semantic.rs:110` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L110) |
| `rejects_duplicate_parameters_and_locals_in_the_same_scope` | `tests/semantic.rs:135` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L135) |
| `checks_names_types_operators_conditions_and_assignments` | `tests/semantic.rs:152` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L152) |
| `checks_function_call_resolution_arity_and_argument_types` | `tests/semantic.rs:185` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L185) |
| `checks_return_shapes_transfer_types_and_void_call_usage` | `tests/semantic.rs:222` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L222) |
| `nested_lexical_scopes_allow_shadowing_but_hide_inner_symbols_after_block` | `tests/semantic.rs:258` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L258) |
| `rejects_numbers_outside_uint256_and_invalid_address_literals` | `tests/semantic.rs:279` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L279) |
| `symbol_table_pushes_pops_and_resolves_lexical_shadowing` | `tests/semantic.rs:296` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L296) |
| `requires_return_on_every_path_and_rejects_dead_statements` | `tests/semantic.rs:310` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L310) |
| `initializers_only_read_previously_initialized_state_and_do_not_call_functions` | `tests/semantic.rs:326` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L326) |
| `uint256_rejects_negation_and_forged_non_decimal_literals` | `tests/semantic.rs:338` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L338) |
| `parameters_share_function_scope_but_nested_blocks_can_shadow_them` | `tests/semantic.rs:349` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L349) |
| `libraries_cannot_use_contract_guards_or_transfer_ether` | `tests/semantic.rs:357` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L357) |
| `delivery_policy_survives_migration_to_v3_including_nested_branches` | `tests/semantic.rs:368` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L368) |
| `state_and_authorization_references_must_exist_and_have_the_right_type` | `tests/semantic.rs:413` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L413) |

## 10. Ferramenta JavaScript que compila e executa os testes Solidity

O código abaixo é **teste**, não um interpretador embutido na CLI Rust; ele compila com solc e executa uma EVM em memória.

| Função | Abrir no Cursor / GitHub |
|---|---|
| `check` | `tools/solidity/validate.mjs:18` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L18) |
| `translate` | `tools/solidity/validate.mjs:24` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L24) |
| `compile` | `tools/solidity/validate.mjs:34` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L34) |
| `deploy` | `tools/solidity/validate.mjs:49` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L49) |
| `revertData` | `tools/solidity/validate.mjs:57` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L57) |
| `expectRevert` | `tools/solidity/validate.mjs:66` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L66) |
| `main` | `tools/solidity/validate.mjs:79` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tools/solidity/validate.mjs#L79) |

## Como manter este mapa correto

As linhas foram conferidas no commit `594408a58bf6bcfbffc0f3de7336ec0756a7d81c`; se o código-fonte mudar, procure a função pelo nome e atualize os endereços locais. Os links GitHub continuam mostrando a versão original conferida. Alterações apenas nos `.md` não mudam as linhas Rust. O `Span` de um diagnóstico continua apontando para o arquivo `.contrato` do usuário, não para o endereço Rust deste mapa.
