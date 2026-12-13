# Minha parte no Contrato Simples: primeira entrega, evolução e localização do código

Este é um guia da **parte de Antonio Lucena**, com os pontos necessários para apresentar sua entrega e explicar a revisão atual. O foco original foi o **middle-end**: receber a AST, verificar suas regras, produzir uma IR tipada, executar passes de estados/segurança, validar a IR e organizar os diagnósticos. Na revisão atual, adaptamos essa parte à AST v3 e implementamos também o backend Solidity e seus testes.

A base do parser não foi criada toda por mim: o front-end inicial foi contribuição de Gabriel, a tabela de símbolos/verificação inicial veio de Júlio, e a AST v3 com expressões, bibliotecas e escopos foi contribuição de Matheus. Minha entrega acrescentou recursos e integrou essas partes, e a revisão que fizemos adaptou/fortaleceu o pipeline e completou a geração de Solidity. Um arquivo conter mudanças minhas não significa que todas as linhas dele sejam de minha autoria.

**Como usar as localizações:** no Cursor, pressione **⌘P**, cole, por exemplo, `src/middle/mod.rs:82`, e aperte Enter. O texto `arquivo:linha` das tabelas indica o ponto exato; o link correspondente abre um permalink do GitHub. Os links “primeira entrega” usam o commit `10320f5`; os links “atual” usam `594408a`. As linhas são desses snapshots: se o código mudar depois, procure também o nome da função.

Para localizar qualquer outra regra no projeto, consulte o [mapa exato do código](mapa-codigo.md); a explicação geral está no [guia completo](guia-apresentacao.md).

## 1. Como apresentar minha responsabilidade

Uma abertura fiel ao histórico:

> Minha parte inicial foi o middle-end do compilador: a partir da AST, organizei uma representação intermediária tipada e passes para máquina de estados, ordem Checks-Effects-Interactions, marcação de reentrância e tratamento de erros, validando a IR após cada passo; depois adaptei essa arquitetura à linguagem reformulada e integrei a geração de Solidity.

A sua fronteira principal é:

```text
AST produzida pelo front-end
    ↓
minha parte original: análise semântica integrada + lowering + passes + validação
    ↓
IR validada
    ↓
parte acrescentada na revisão: geração Solidity + testes de compilação/execução
```

Não apresente a execução de `cargo run` como execução do contrato: nossa CLI analisa e gera texto. A execução dos contratos Solidity ocorre em testes separados, numa EVM local simulada.

## 2. Linha do tempo e autoria evidenciada

| Momento | Autor registrado e evidência | Papel no trabalho |
|---|---|---|
| 04/10 — `a5f54b9` | Gabriel, implementação do front-end | Parser/AST inicial que minha parte recebe como entrada |
| 07/10 — `a53979c`, `5a67969`, `bc2a456` | Júlio, tabela de símbolos/verificação/testes | Infraestrutura anterior que estendi e utilizei |
| 16/11 — `9bb405e` | Antonio, “implement middle-end with semantic and security passes” | Minha primeira entrega de código: tipos IR, lowering, quatro passes, validador e integração `--ir`; também extensão da linguagem para os novos comandos |
| 16/11 — `8cf4b32` | Antonio, guia manual do middle-end | Minha documentação de demonstração e teste |
| 16/11 — `10320f5`, PR #1 | Antônio, integração por squash à `main` | É o snapshot da minha primeira entrega já na principal; reúne os dois commits anteriores |
| 06/12 — `93f24c8` | Gabriel, regras de entrega/exemplos | Acrescentou autorização, parâmetros e política de aceite; recuperei esses comportamentos na revisão v3 |
| 08–09/12 — `809539b`, `ee93367` | Matheus, handoff e validação AST v3 | Introduziu a linguagem reformulada e deixou o middle-end v2 incompatível/isolado |
| 12/12 — `19b114a` | Gabriel, mensagens da CLI | Contribuição posterior da `main`, não autoria minha; não é ancestral da nossa revisão |
| 13/12 — `0925a78` | Antonio, pipeline v3 + entrega + Solidity | Revisão atual que fizemos: middle-end reconstruído, políticas recuperadas, backend e testes reais |
| 13/12 — `594408a` | Antonio, nome da branch na documentação | Atualiza o nome para `revisao-v3-e-guia`; não muda a semântica do compilador |

Os commits `9bb405e` e `8cf4b32` aparecem na branch antiga `middle-end`; a `main` recebeu seu conteúdo como um commit squash, `10320f5`. Não são três entregas de funcionalidade distintas. Registros `stash` guardam trabalho local e não são entregas publicadas.

A revisão parte de `ee93367`, da branch de Matheus. Ela não faz merge textual de toda a `main`: porta os comportamentos relevantes de entrega para a nova AST. O commit `19b114a` de Gabriel é posterior e não foi incorporado por ancestralidade; isso não impede que os três modos da nossa CLI estejam implementados na revisão.

## 3. Minha primeira entrega: o que existia e o que acrescentei

Antes do meu middle-end, já havia reconhecimento sintático, construção da AST e uma tabela/verificação básica. Minha entrega acrescentou:

- Sintaxe e AST para estados, `quando`, `subtrair`, `exigir`, `transferir` e `mudar para`.
- Correção da ordem das palavras reservadas `retornar`/`retorna` na gramática PEG.
- Registro/consulta de estados na tabela de símbolos e regras de tipos para os comandos novos.
- Validação do formato literal de endereço e rejeição de uma variável `texto` como se fosse `endereco`.
- `src/middle/`: IR própria, lowering, pipeline, quatro passes e VerifyIR após as etapas.
- Opção `--ir` na CLI, exemplos válidos/inválidos e 20 testes específicos do middle-end.
- Documentação técnica e um roteiro de teste manual.

### A linguagem da primeira entrega

Era a versão com aparência de YAML:

```text
contrato: Cofre
estados:
  - Aberto
  - Encerrado
variaveis:
  saldo: numero = 1000
funcoes:
  debitar:
    quando: Aberto
    passos:
      - exigir saldo maior ou igual a 100
      - subtrair 100 de saldo
```

Nessa versão, não havia expressões aritméticas gerais, parâmetros, variáveis locais, bibliotecas ou controle de fluxo geral. Cada função era uma lista linear de passos. Esse texto é histórico e **não deve ser passado ao parser atual**, que usa chaves e expressões.

### Pipeline original

```text
main::run (--ir)
    → parse
    → middle::analyze
        → verify_ir na AST
        → lower::lower
        → check_ir
        → state_machine::run → check_ir
        → cei::run           → check_ir
        → reentrancy::run    → check_ir
        → errors::run        → check_ir
    → JSON da ContratoIR
```

`verify_ir` tinha esse nome, mas verificava a AST recebida; não era o mesmo que o validador estrutural da IR, que ficava em `middle::validate`. A integração de tipagem era parte do meu pipeline, embora a verificação inicial já existisse antes.

### Estruturas originais que criei para o middle-end

| Estrutura | Conteúdo e razão |
|---|---|
| `ContratoIR` | Raiz de um contrato: versão IR1, estados, variáveis, funções, erros, trava e passes aplicados |
| `Operando` | Valor junto com tipo já resolvido, para o futuro backend não consultar novamente a tabela |
| `FuncaoIR` | Guarda, retorno, mutabilidade, flag de proteção e instruções |
| `Instrucao` | Operação, categoria CEI, marca injetada, erro e origem |
| `Categoria` | Ordem Verificacao → Efeito → Interacao → Retorno |
| `CondicaoIR` | Condição lógica simples ou comparação com operandos tipados |
| `ErroLocal` / `ErroIR` | Ponto de falha com código e catálogo das classes/assinaturas de erro |
| `Span` preservado | Posição no fonte para relacionar falhas ao comando que as provocou |

### O que cada passe original fazia

**Máquina de estados.** Montava arestas a partir de `mudar para`, limitava a uma transição por função, avisava transição redundante, fazia BFS a partir do primeiro estado para rejeitar inalcançáveis e injetava `ExigirEstado` no início de funções com `quando`.

**CEI.** Percorria a lista linear lembrando o último efeito, a primeira interação e o retorno: rejeitava verificação após efeito/interação, efeito após interação e instruções após retorno. Calculava `pure`/`view`/escrita olhando as operações e referências.

**Reentrância.** Marcava somente funções que transferiam e ligava a trava no contrato se existisse uma marcada. Também avisava transferência de zero e transferência de variável já alterada. Ainda era uma marca para um futuro backend: não havia Solidity executável para materializar o mutex.

**Erros.** Injetava `destino >= valor` antes de `subtrair`. A verificação podia subir antes de efeitos não relacionados; se já houvesse condição equivalente sem alteração intermediária, evitava duplicá-la. Depois associava classes e códigos únicos aos pontos de falha e criava catálogo apenas do que fosse usado.

**VerifyIR.** Conferia estrutura e invariantes dependentes do estágio: nomes, tipos, referências, guardas injetadas, ordem CEI, flags e catálogo/códigos. Uma falha após um passe apontava defeito interno do compilador.

### Onde abrir a primeira entrega, sem confundir com o arquivo atual

| O que mostrar | Permalink da primeira entrega | O que observar |
|---|---|---|
| Entrada do pipeline e tipagem | [src/middle/mod.rs:82](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L82) | `analyze` chama `verify_ir` na linha83 e lower na96 |
| Registro/execução dos passes | [src/middle/mod.rs:101](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L101) | Executa passe, procura erro, registra nome e valida novamente |
| IR original | [src/middle/ir.rs:10](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L10) | `ContratoIR`, versão1 e seus metadados |
| Categorias de efeito | [src/middle/ir.rs:92](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L92) | Enum `Categoria` usado pelo CEI |
| Lowering original | [src/middle/lower.rs:11](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/lower.rs#L11) | Cria operandos tipados; `operation` começa na69 |
| Tipo contextual de endereço | [src/middle/lower.rs:136](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/lower.rs#L136) | `operand` transforma literal texto esperado como endereço |
| Limite de transição original | [src/middle/passes/state_machine.rs:27](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/state_machine.rs#L27) | Mais de uma transição direta na função era erro |
| BFS original | [src/middle/passes/state_machine.rs:66](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/state_machine.rs#L66) | Primeiro estado, fila e conjunto de alcançáveis |
| Injeção de guarda original | [src/middle/passes/state_machine.rs:107](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/state_machine.rs#L107) | Se há quando, insere ExigirEstado na posição0 |
| CEI linear original | [src/middle/passes/cei.rs:15](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/cei.rs#L15) | `verify_order` guarda a memória da sequência |
| Verificação depois de efeito | [src/middle/passes/cei.rs:40](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/cei.rs#L40) | Condição do erro para check fora de ordem |
| Escrita depois de transferência | [src/middle/passes/cei.rs:50](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/cei.rs#L50) | Condição do erro de efeito após interação |
| Marcação estreita original | [src/middle/passes/reentrancy.rs:43](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/reentrancy.rs#L43) | Protegida = interage; antes disso avisos por valor alterado/zero |
| Injeção de check de saldo | [src/middle/passes/errors.rs:46](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L46) | `inject_balance_checks` percorre subtrações |
| Eliminar check redundante | [src/middle/passes/errors.rs:68](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L68) | Busca equivalente sem escrita nas variáveis lidas |
| Subir check com segurança | [src/middle/passes/errors.rs:71](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L71) | Recua enquanto não altera variáveis da condição e não atravessa check |
| Validador original | [src/middle/validate.rs:18](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L18) | Entrada `validate`; checagens por contrato/função/instrução/operando |
| 20 testes do meu middle-end | [tests/middle.rs:51](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L51) | Começam nos comandos novos; incluem passes isolados e regressões |
| Roteiro manual que escrevi | [docs/fluxo_teste_parte2.md:1](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/docs/fluxo_teste_parte2.md#L1) | Guia da etapa original; comandos e exemplos eram da sintaxe v2 |

### Catálogo completo das funções da primeira entrega e seu destino atual

Esta tabela permite responder sobre o código antigo sem procurar um helper que já foi substituído. Todas as linhas abaixo são do snapshot original `10320f5`, não do arquivo atual.

**`src/middle/mod.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `Diagnostico::erro` | [src/middle/mod.rs:36](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L36) | Construía diagnóstico Erro via novo; permanece com mesma intenção. |
| `Diagnostico::aviso` | [src/middle/mod.rs:40](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L40) | Construía diagnóstico Aviso; aviso não interrompia pipeline. |
| `Diagnostico::novo` | [src/middle/mod.rs:44](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L44) | Copiava passe, mensagem, linha e coluna; permanece no orquestrador. |
| `Diagnostico::fmt` | [src/middle/mod.rs:61](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L61) | Formatava severidade/passe/posição/mensagem para o terminal. |
| `analyze` | [src/middle/mod.rs:82](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L82) | Chamava verify_ir na AST, lower e quatro passes com check_ir; hoje recebe Program e a tipagem está dentro de lower. |
| `check_ir` | [src/middle/mod.rs:121](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/mod.rs#L121) | Chamava validador e associava regressão ao passe; hoje permanece com IR nova. |

**`src/middle/ir.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `ContratoIR::passou` | [src/middle/ir.rs:25](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L25) | Consultava passes_aplicados; hoje a lista está na raiz ProgramIR. |
| `ContratoIR::variavel` | [src/middle/ir.rs:29](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L29) | Procurava variável por nome; hoje a referência está resolvida por SymbolId e não depende desse helper. |
| `ContratoIR::possui_estado` | [src/middle/ir.rs:33](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L33) | Procurava estado pelo nome; validação atual usa conjuntos/políticas e reconstrução. |
| `Operando::referencia` | [src/middle/ir.rs:60](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L60) | Devolvia nome de referência ou None; operando simples deu lugar a ExprIR e referência por ID. |
| `Instrucao::nova` | [src/middle/ir.rs:110](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L110) | Derivava categoria CEI, marcava instrução do usuário sem erro; hoje categoria não é campo fixo da instrução. |
| `Instrucao::injetada` | [src/middle/ir.rs:120](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L120) | Criava instrução marcada; continua para guardas internas. |
| `Operacao::categoria` | [src/middle/ir.rs:142](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L142) | Classificava Verificacao/Efeito/Interacao/Retorno; análise atual distingue efeitos transitivos por IDs/caminhos. |
| `Operacao::escreve` | [src/middle/ir.rs:155](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L155) | Devolvia nome do destino de atribuição/soma/subtração; análise atual verifica ID global e resumo de chamadas. |
| `Operacao::operandos` | [src/middle/ir.rs:165](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L165) | Operacao::operandos na165 enumerava valores diretos; CondicaoIR::operandos na213 enumerava lados da condição; hoje Operacao::expressoes cobre expressões estruturadas. |
| `Operacao::le_estado` | [src/middle/ir.rs:178](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L178) | Detectava leitura da guarda, aritmética e referências; atual resumos propagam leitura por chamadas. |
| `Operacao::descricao` | [src/middle/ir.rs:185](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L185) | Produzia rótulo curto para mensagem de erro; não existe como método equivalente na IR atual. |
| `CondicaoIR::operandos` | [src/middle/ir.rs:213](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/ir.rs#L213) | Operacao::operandos na165 enumerava valores diretos; CondicaoIR::operandos na213 enumerava lados da condição; hoje Operacao::expressoes cobre expressões estruturadas. |

**`src/middle/lower.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `lower` | [src/middle/lower.rs:11](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/lower.rs#L11) | Convertia um Contract e pressupunha verify_ir prévio; hoje valida entrada publicamente e recebe Program. |
| `operation` | [src/middle/lower.rs:69](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/lower.rs#L69) | Match de Command→Operacao, incluindo Definir→Atribuir; hoje Lowerer::stmt e expr fazem conversão estruturada. |
| `condition` | [src/middle/lower.rs:105](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/lower.rs#L105) | Convertia Condition simples/comparação e escolhia tipo esperado; hoje condição é uma expressão e passa por Lowerer::expr. |
| `operand` | [src/middle/lower.rs:136](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/lower.rs#L136) | Criava Operando com tipo, consultando tabela; literal texto esperado como endereço recebia Endereco; hoje ExprIR resolve tipo/ID e árvores. |

**`src/middle/passes/state_machine.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `run` | [src/middle/passes/state_machine.rs:9](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/state_machine.rs#L9) | Montava grafo, limitava transições diretas, BFS e injeção de guarda; hoje helpers separados contam chamadas/políticas/caminhos. |

**`src/middle/passes/cei.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `run` | [src/middle/passes/cei.rs:7](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/cei.rs#L7) | Para cada função chamava verify_order e mutabilidade; hoje usa resumos transitivos e caminhos. |
| `verify_order` | [src/middle/passes/cei.rs:15](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/cei.rs#L15) | Inspeção linear com último efeito/primeira interação/retorno; substituída por aplicar, check_expr e check_block. |
| `mutabilidade` | [src/middle/passes/cei.rs:69](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/cei.rs#L69) | Inspeção local de categorias/leituras; hoje Efeitos::mutabilidade usa resumo transitivo. |

**`src/middle/passes/reentrancy.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `run` | [src/middle/passes/reentrancy.rs:9](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/reentrancy.rs#L9) | Marcava apenas funções com envio e avisava valores alterados/zero; hoje marca todas entradas de escrita quando contrato interage. |

**`src/middle/passes/errors.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `run` | [src/middle/passes/errors.rs:13](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L13) | Injetava checks de subtração, numerava falhas e montava catálogo; hoje number percorre estrutura e aritmética usa panic nativo. |
| `inject_balance_checks` | [src/middle/passes/errors.rs:46](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L46) | Criava destino>=valor, subia apenas por efeitos não relacionados e evitava redundância; foi retirado na revisão v3. |
| `equivalent` | [src/middle/passes/errors.rs:96](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L96) | Reconhecia condições iguais ou a>=b espelhada b<=a; era usado na eliminação de check redundante e foi retirado. |
| `declaration` | [src/middle/passes/errors.rs:117](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L117) | Criava ErroIR com descrição/parâmetros; hoje catálogo IR contém TipoErro e backend/errors::declaration define assinatura Solidity. |

**`src/middle/validate.rs` na primeira entrega**

| Função antiga | Linha original | Papel e evolução |
|---|---|---|
| `validate` | [src/middle/validate.rs:18](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L18) | Criava Validador e verificava contrato/funções; substituído pela reconstrução e comparação canônica. |
| `Validador::erro` | [src/middle/validate.rs:40](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L40) | Acumulava Anomalia com origem e mensagem; hoje Rebuild::error cumpre papel de acumulação. |
| `Validador::contrato` | [src/middle/validate.rs:47](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L47) | Conferia versão, nomes, variáveis, catálogo/flags e códigos conforme estágio; hoje validate recalcula a representação. |
| `Validador::funcao` | [src/middle/validate.rs:144](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L144) | Conferia guarda no começo, ordem CEI/mutabilidade e proteção; hoje reconstrução e passes conferem essas garantias. |
| `Validador::instrucao` | [src/middle/validate.rs:225](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L225) | Conferia categoria, operandos, destino, tipos e presença de erro por operação; modelo atual usa ExprIR/IDs e comparação canônica. |
| `Validador::operando` | [src/middle/validate.rs:300](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L300) | Conferia valor/tipo e referência à variável; hoje validação reconstrói e exige a expressão/ID canônico. |
| `Validador::tipo` | [src/middle/validate.rs:328](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/validate.rs#L328) | Comparava tipo de Operando com esperado; hoje semântica reconstruída e ExprIR canônica detectam divergências. |

**Total conferido:** 38 funções/métodos originais em `src/middle/`; atualmente são51, com responsabilidades distribuídas em mais helpers porque há expressões, escopos e controle de fluxo.

### Os20 testes específicos que acrescentei na primeira entrega

| Teste original | Onde está no snapshot original |
|---|---|
| `parses_new_commands` | [tests/middle.rs:52](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L52) |
| `keyword_prefixes_are_reserved` | [tests/middle.rs:100](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L100) |
| `full_pipeline_accepts_examples_and_records_passes` | [tests/middle.rs:107](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L107) |
| `rejects_invalid_examples` | [tests/middle.rs:129](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L129) |
| `typing_errors_stop_before_semantic_passes` | [tests/middle.rs:147](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L147) |
| `typing_checks_new_commands` | [tests/middle.rs:161](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L161) |
| `text_variable_is_not_an_address` | [tests/middle.rs:185](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L185) |
| `state_guard_is_injected_first` | [tests/middle.rs:195](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L195) |
| `state_machine_rules` | [tests/middle.rs:213](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L213) |
| `cei_order_is_enforced` | [tests/middle.rs:243](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L243) |
| `mutability_is_inferred` | [tests/middle.rs:286](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L286) |
| `reentrancy_lock_marks_only_interacting_functions` | [tests/middle.rs:301](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L301) |
| `reentrancy_warns_about_altered_transfer_value` | [tests/middle.rs:318](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L318) |
| `balance_check_is_hoisted_before_unrelated_effects` | [tests/middle.rs:334](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L334) |
| `balance_check_stays_after_write_to_same_variable` | [tests/middle.rs:362](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L362) |
| `redundant_balance_check_is_not_injected` | [tests/middle.rs:379](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L379) |
| `every_revert_point_has_unique_error_code` | [tests/middle.rs:395](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L395) |
| `passes_run_in_isolation_on_lowered_ir` | [tests/middle.rs:427](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L427) |
| `validator_detects_regressions` | [tests/middle.rs:441](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L441) |
| `cli_emits_ir_or_semantic_errors` | [tests/middle.rs:475](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/tests/middle.rs#L475) |

Os helpers antigos `ir_of`, `errors_of`, `has_error`, `single_function` e `operations` montavam fontes, executavam o pipeline ou extraíam operações; a revisão usa novos helpers compatíveis com ProgramIR.

## 4. Por que foi necessário mudar minha parte?

A branch de Matheus passou a produzir **Program/AST v3**, com vários módulos, expressões aninhadas, parâmetros, variáveis locais, chamadas, condicionais e laços. Minha IR original recebia um único Contract e trabalhava com uma sequência linear de comandos e valores simples.

Não bastava retirar uma flag de compilação: símbolos/tipos como `Command`, `Value` e `Condition` da AST antiga deixaram de existir. O middle-end antigo estava atrás da feature `legacy-middle`, mas seus tipos não correspondiam à AST nova. Além disso, as regras de entrega de Gabriel tinham ficado fora da linha de desenvolvimento da v3.

A revisão manteve a intenção original — passes pequenos com fronteiras validadas —, mas reconstruiu a representação e a análise para a linguagem atual.

## 5. O que mudou: comparação antes/depois

| Tema | Primeira entrega na main (`10320f5`) | Revisão atual (`594408a`) | Motivo |
|---|---|---|---|
| Entrada | ASTv2 de um Contract | ASTv3 de Program, com bibliotecas/contratos | Integrar a nova linguagem do grupo |
| IR | Versão1, operandos simples e lista linear | Versão2, expressões tipadas e blocos estruturados | Preservar expressões/controle de fluxo |
| Referência a variável | Nome textual | SymbolId único + tipo | Diferenciar global, parâmetro e local homônimos |
| Chamada | Não existia | Módulo/função resolvidos + argumentos tipados | Tipar e propagar efeitos entre funções |
| Estados | Diretos, um por função | Regras/guardas/autorização e contagem por caminho com chamadas | Preservar entrega e impedir mudança oculta em helper |
| CEI | Sequência linear | Caminhos de `se`, iterações de `enquanto` e efeitos transitivos | Uma transferência pode estar num ramo ou numa função chamada |
| Mutabilidade | Inspeção local de comandos | Ponto fixo dos efeitos entre funções, inclusive recursivas | `f` que chama escrita também escreve |
| Trava | Somente função com transferência | Todas entradas públicas de escrita no contrato com interação; leituras/puras checam a trava no backend | Cobrir reentrada entre funções |
| Subtração | Check contábil injetado/hoisted com erro customizado | Expressão aritmética usa checks nativos de Solidity0.8.20 | Não mover checks arbitrariamente através de expressões/caminhos |
| Saldo insuficiente | Significava principalmente subtração que ficaria negativa | Refere-se ao Ether real necessário ao envio | Separar contabilidade da aplicação e saldo EVM |
| Validação IR | Checagens diretas por estágio | Reconstrução, verificação, lowering/passes e comparação canônica | Não confiar em IDs/tipos/flags recebidos |
| Saída | AST ou IR JSON; Solidity era etapa futura | AST JSON, IR JSON ou fonte Solidity | Completar o caminho até o destino |
| Testes | 20 de middle; suíte total37 com testes dos colegas | 19 middle +10IR +18semântica +10frontend +4CLI +9backend padrão +1solc opcional; 47 checks EVM | Casos atuais não são idênticos aos antigos; novas evidências de execução |

Não diga “o check de subtração original continua sendo injetado”: isso mudou. Na revisão, underflow/overflow/divisão por zero usam os panics nativos de Solidity; o erro customizado de saldo verifica Ether antes de transferir. Também não diga que a proteção original já cobria todas as funções: a abrangência foi ampliada agora.

## 6. Caminho atual da minha parte: o que chama o quê

```text
run em main.rs, modo --ir ou --sol
  → parse produz Program/ASTv3 [front-end do grupo com integrações]
  → middle::analyze
      → lower::lower
          → verify_program [semântica base do grupo + correções/integr.]
          → coleta assinaturas
          → Lowerer::program
              → function → block → stmt → expr / lookup / id
      → check_ir → validate
      → state_machine::run → check_ir
      → cei::run           → check_ir
      → reentrancy::run    → check_ir
      → errors::run        → check_ir
  → IR JSON, se --ir
  → backend::emit, se --sol
      → validação final → Emitter → fonte Solidity
```

A chamada que entra no meu pipeline está em `src/main.rs:42`; o ponto inicial da parte central é `src/middle/mod.rs:82`. Os passes são funções do tipo `fn(ProgramIR, &mut Vec<Diagnostico>) -> ProgramIR`: recebem a IR, acumulam mensagens e devolvem a IR; quem decide interromper é `analyze`.

### Seis paradas fundamentais no Cursor

| Ponto | Atual | Explicação |
|---|---|---|
| Entrada do meu pipeline | [src/middle/mod.rs:82](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L82) | `analyze`: chama lower e coordena os passes. |
| Tipagem antes de converter | [src/middle/lower.rs:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L15) | Chama verify_program; erro vira diagnóstico tipagem. |
| Lista e ordem dos passes | [src/middle/passes/mod.rs:13](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/mod.rs#L13) | Array PIPELINE, separado do orquestrador. |
| Parar por erro do passe | [src/middle/mod.rs:89](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L89) | Procura Severidade::Erro e retorna Err. |
| Conferir IR depois de cada passe | [src/middle/mod.rs:96](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L96) | Chama check_ir antes de seguir à próxima etapa. |
| Fronteira do backend acrescentado | [src/backend/mod.rs:49](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L49) | emit só aceita IR final validada e então gera texto. |

## 7. Todas as funções atuais do meu middle-end

As tabelas abaixo são o catálogo completo de `src/middle/`; cada função aparece com sua entrada/saída, chamadas internas e condições importantes. As localizações apontam ao começo da função; na seção de verificações exatas há também a linha dos `if`/`match` que decide cada regra.

### `src/middle/mod.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `erro` · [src/middle/mod.rs:36](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L36) | Passe, Span e mensagem → Diagnostico | Chama novo com Severidade::Erro; não interrompe sozinho o pipeline. |
| `aviso` · [src/middle/mod.rs:40](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L40) | Passe, Span e mensagem → Diagnostico | Chama novo com Severidade::Aviso; o orquestrador permite continuar só com avisos. |
| `novo` · [src/middle/mod.rs:44](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L44) | Severidade, passe, Span e mensagem → Diagnostico | Copia linha/coluna da origem e os textos; centraliza a construção da mensagem. |
| `fmt` · [src/middle/mod.rs:61](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L61) | Diagnóstico e formatador → fmt::Result | Display imprime severidade, passe, linha, coluna e mensagem. |
| `analyze` · [src/middle/mod.rs:82](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L82) | &Program → Result<Analise, Vec<Diagnostico>> | Chama lower, check_ir e cada passe do PIPELINE; para ao encontrar erro; registra nome e valida após sucesso; devolve IR+avisos. |
| `check_ir` · [src/middle/mod.rs:107](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L107) | &ProgramIR e nome da etapa → sucesso/diagnósticos | Chama validate; converte Anomalia para erro verificacao_ir com nome do passe que deixou a IR inconsistente. |

### `src/middle/ir.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `passou` · [src/middle/ir.rs:17](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L17) | Nome do passe → bool | Consulta passes_aplicados; permite validar só garantias das etapas já executadas. |
| `nova` · [src/middle/ir.rs:123](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L123) | Operação e Span → Instrucao | Cria injetada=false e erro=None; usada para instrução que veio do usuário. |
| `injetada` · [src/middle/ir.rs:131](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L131) | Operação e Span → Instrucao | Chama nova e muda injetada=true; usada em guardas produzidas pelo compilador. |
| `expressoes` · [src/middle/ir.rs:184](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L184) | &Operacao → Vec<&ExprIR> | Devolve as expressões diretas da operação; não visita corpos de se/enquanto por conta própria. |
| `visitar` · [src/middle/ir.rs:214](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L214) | Bloco e callback mutável → () | Executa callback em cada instrução e recursa nos ramos/corpo; permite políticas e avisos enxergarem comandos aninhados. |

### `src/middle/lower.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `lower` · [src/middle/lower.rs:14](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L14) | &Program → Result<ProgramIR, Vec<Diagnostico>> | Verifica AST com verify_program; monta assinaturas; cria Lowerer e chama program. Inválido recebe Err, não panic por referência inexistente. |
| `id` · [src/middle/lower.rs:45](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L45) | Contador interno → SymbolId | Devolve o próximo ID e incrementa; identidade única distingue símbolos com mesmo nome. |
| `lookup` · [src/middle/lower.rs:50](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L50) | Pilha de escopos, nome e Span → (ID,tipo) ou erro | Procura do escopo interno ao externo; ausência gera diagnóstico rebaixamento. |
| `expr` · [src/middle/lower.rs:68](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L68) | Expr AST, módulo, escopos, tipo esperado → ExprIR/erro | Converte recursivamente; referência vira ID; chamada ganha módulo explícito; literal de texto vira Endereco no contexto esperado; assinatura ausente gera erro. |
| `block` · [src/middle/lower.rs:169](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L169) | Comandos, escopos, tipo de retorno e nested → instruções/erro | Se nested abre escopo, chama stmt em ordem e fecha escopo; preserva estrutura sem executar o bloco. |
| `stmt` · [src/middle/lower.rs:189](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L189) | Stmt AST e contexto → Instrucao/erro | Declara local após inicializador e cria ID; atribuição resolve destino; blocos chamam block; valores chamam expr; resultado usa Instrucao::nova. |
| `function` · [src/middle/lower.rs:256](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L256) | Function, módulo e globals → FuncaoIR/erro | Cria escopo de parâmetros, resolve somente só nos globais, chama block sem novo escopo; inicia mutabilidade Escrita conservadora e proteção false. |
| `program` · [src/middle/lower.rs:291](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L291) | &Program → ProgramIR/erro | Converte bibliotecas, contratos, globais em ordem, regras e funções; chamador da regra vira ID; cria IRv2 já com tipagem registrada. |

### `src/middle/passes/state_machine.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `verificar` · [src/middle/passes/state_machine.rs:10](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L10) | &ProgramIR → diagnósticos | Valida estados/guardas/políticas, visita transições e escritas, consulta transicoes, rejeita múltiplas mudanças/loops e faz BFS dos estados. |
| `add` · [src/middle/passes/state_machine.rs:158](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L158) | Duas contagens u8 → 0/1/2 | Soma saturada limitada a2; 2 representa duas ou mais mudanças, mantendo análise finita. |
| `count_expr` · [src/middle/passes/state_machine.rs:161](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L161) | ExprIR e resumos de transições → contagem | Soma resumo de função chamada + argumentos e filhos; literais/referências têm zero. |
| `count_paths` · [src/middle/passes/state_machine.rs:184](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L184) | Bloco, resumos e contagem inicial → (continua,retornou) | Mantém caminhos separados; soma mudança; encerra em retorno; usa máximo dos ramos; laço com transição é repetível. |
| `count_block` · [src/middle/passes/state_machine.rs:215](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L215) | Bloco e resumos → contagem máxima | Chama count_paths com zero e seleciona máximo entre caminhos que continuam ou retornaram. |
| `transicoes` · [src/middle/passes/state_machine.rs:220](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L220) | &ProgramIR → mapa função/contagem | Recalcula count_block até estabilizar; valores só crescem de0 a1 a2 e cobrem helpers e recursão. |
| `run` · [src/middle/passes/state_machine.rs:247](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L247) | ProgramIR + lista de diagnósticos → ProgramIR | Chama verificar e insere ExigirEstado/ExigirChamador no começo das funções com quando/somente. |

### `src/middle/passes/cei.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `unir` · [src/middle/passes/cei.rs:17](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L17) | Outro Efeitos → atualiza self | Faz OU lógico de le/escreve/interage/verifica, acumulando os efeitos. |
| `mutabilidade` · [src/middle/passes/cei.rs:23](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L23) | Efeitos → Mutabilidade | Escreve ou interage → Escrita; senão lê → Leitura; senão → Pura. |
| `expressoes` · [src/middle/passes/cei.rs:34](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L34) | ExprIR, IDs globais e resumos → Efeitos | Referência global lê; unárias/binárias acumulam filhos; chamadas acumulam args e resumo da função. |
| `bloco` · [src/middle/passes/cei.rs:61](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L61) | Bloco, IDs globais e resumos → Efeitos | Inspeciona expressões e comandos, recursa em ramos/laços; só atribuição global escreve storage, transferência interage e guardas verificam/leem. |
| `resumos` · [src/middle/passes/cei.rs:87](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L87) | &ProgramIR → mapa módulo/função/Efeitos | Recalcula bloco até nenhum resumo mudar; propagação transitiva trata recursão, sem executar a função. |
| `erro` · [src/middle/passes/cei.rs:128](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L128) | Span, mensagem e lista → () | Acrescenta diagnóstico com passe checks_effects_interactions. |
| `aplicar` · [src/middle/passes/cei.rs:131](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L131) | Efeitos, Caminho mutável e diagnósticos → () | Rejeita verificação após escrita/interação e escrita após interação; depois atualiza os bits do caminho. |
| `check_expr` · [src/middle/passes/cei.rs:149](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L149) | ExprIR, permissão de efeito no topo, resumos/caminho → () | Recursa em args/filhos; chamada que escreve/interage só pode ser topo de comando Chamar; aplica efeitos ao caminho. |
| `check_block` · [src/middle/passes/cei.rs:187](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L187) | Bloco e caminhos de entrada → caminhos de saída | Separa ramos, descarta caminho retornado, fecha ponto fixo de laço e elimina estados duplicados; sinaliza comando inalcançável e ordem CEI inválida. |
| `verificar` · [src/middle/passes/cei.rs:286](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L286) | &ProgramIR → diagnósticos | Obtém resumos/globais e chama check_block com caminho inicialmente vazio para cada função. |
| `run` · [src/middle/passes/cei.rs:310](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L310) | ProgramIR + diagnósticos → ProgramIR | Acrescenta verificar e grava mutabilidade calculada a partir dos resumos; não reordena comandos do usuário. |

### `src/middle/passes/reentrancy.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `run` · [src/middle/passes/reentrancy.rs:7](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L7) | ProgramIR + diagnósticos → ProgramIR | Usa cei::resumos; se alguma função interage ativa trava no contrato e marca todas de escrita; visitar emite aviso para transferência literal zero. |

### `src/middle/passes/errors.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `number` · [src/middle/passes/errors.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L4) | Bloco mutável, contador e tipos usados → () | Associa classes/códigos sequenciais aos checks/guardas/envios e recursa nos blocos; transferência inclui erro de Ether insuficiente no conjunto. |
| `run` · [src/middle/passes/errors.rs:34](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L34) | ProgramIR + diagnósticos → ProgramIR | Usa um contador compartilhado por bibliotecas/contratos; chama number; inclui erro de trava; BTreeSet gera catálogo ordenado sem duplicatas. |

### `src/middle/validate.rs`

| Função e localização atual | Recebe → devolve | Chamadas e verificações |
|---|---|---|
| `error` · [src/middle/validate.rs:21](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L21) | Span e mensagem → () | Guarda Anomalia preservando origem; não interrompe sozinho a reconstrução. |
| `insert` · [src/middle/validate.rs:27](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L27) | SymbolId, nome e Span → () | Registra ID→nome; se ID já estava registrado, acusa duplicata. |
| `name` · [src/middle/validate.rs:32](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L32) | SymbolId e Span → nome | Se ID não existe, registra anomalia e usa nome provisório para continuar inspeção; não aceita referência silenciosamente. |
| `expr` · [src/middle/validate.rs:41](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L41) | ExprIR → Expr AST | Reconstrói filhos recursivamente, referencia nome via name e mantém chamada com módulo explícito. |
| `qualify_calls` · [src/middle/validate.rs:77](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L77) | Expr AST mutável e módulo → () | Remove qualificador nas chamadas do próprio módulo; recursa nos filhos/args para recuperar forma de chamada local aceita. |
| `module_expr` · [src/middle/validate.rs:97](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L97) | ExprIR e módulo → Expr AST | Compõe expr e qualify_calls. |
| `register_body` · [src/middle/validate.rs:102](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L102) | Bloco IR → () | Registra IDs das declarações locais e recursa em se/enquanto antes de reconstruir referências. |
| `block` · [src/middle/validate.rs:115](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L115) | Bloco IR e módulo → Vec<Stmt> | Retira guardas internas para reaplicá-las depois, exigindo marca injetada; rejeita outra operação injetada indevidamente; reconstrói comandos. |
| `function` · [src/middle/validate.rs:190](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L190) | FuncaoIR e módulo → Function AST | Reconstrói assinatura/corpo; somente volta de ID a nome usando name. |
| `program` · [src/middle/validate.rs:209](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L209) | &ProgramIR → Program AST | Registra globais/parâmetros/locais; reconstrói bibliotecas/contratos, expressões, estados e políticas usando os helpers. |
| `validate` · [src/middle/validate.rs:292](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L292) | &ProgramIR → Result<(), Vec<Anomalia>> | Confere versão e prefixo de passes; reconstrói AST, chama lower, reproduz os passes declarados sem analyze e compara a IR inteira. |

**Cobertura deste catálogo:** 51 funções/métodos em `src/middle/`; `passes/mod.rs` contém constantes/tipo/array, sem funções próprias. O comportamento das condições internas está no mapa exato a seguir.

## 8. Onde está exatamente a condição que decide cada regra?

Aqui o link aponta ao `if`, `match` ou chamada relevante, não apenas ao começo da função.

| Pergunta / regra | Arquivo:linha e código | Função | Condição / trecho |
|---|---|---|---|
| Interromper ao encontrar erro | `src/middle/mod.rs:89` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L89) | `analyze` | Procura `Severidade::Erro` nos diagnósticos e retorna `Err` na linha 93. |
| Semântica antes do lowering | `src/middle/lower.rs:15` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L15) | `lower` | Chama `verify_program` e converte cada erro para passe `tipagem`; o `?` impede continuar se falhar. |
| Procurar do escopo interno ao externo | `src/middle/lower.rs:55` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L55) | `Lowerer::lookup` | `iter().rev().find_map(...)`; `ok_or_else` gera erro de símbolo não resolvido na linha 60. |
| Nome vira referência resolvida | `src/middle/lower.rs:87` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L87) | `Lowerer::expr` | Lookup devolve ID e tipo; constrói `ExprKindIR::Referencia` na linha 88. |
| Autorização resolve somente variável global | `src/middle/lower.rs:277` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L277) | `Lowerer::function` | Lookup de `somente` recebe apenas globals, portanto um parâmetro homônimo não troca o dono. |
| Estados da regra precisam existir | `src/middle/passes/state_machine.rs:29` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L29) | `verificar` | `if !states.contains(...)` confere origem e destino da política. |
| Destino protegido não pode ser inicial | `src/middle/passes/state_machine.rs:42` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L42) | `verificar` | Compara o primeiro estado declarado com o destino protegido. |
| Exigir origem correta para destino protegido | `src/middle/passes/state_machine.rs:77` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L77) | `verificar` | `f.quando` precisa ser igual a `rule.estado_origem`. |
| Exigir chamador correto para destino protegido | `src/middle/passes/state_machine.rs:86` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L86) | `verificar` | `f.somente` precisa apontar ao mesmo ID da política. |
| Proibir alterar cliente da política | `src/middle/passes/state_machine.rs:105` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L105) | `verificar` | Escrita cujo destino é ID de chamador protegido gera erro. |
| No máximo uma transição por caminho | `src/middle/passes/state_machine.rs:114` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L114) | `verificar` | Resumo transitivo maior que 1 gera erro; inclui helpers e iterações. |
| Proibir transição repetível em laço | `src/middle/passes/state_machine.rs:123` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L123) | `verificar` | Conta transições no corpo e condição, inclusive dentro de chamadas. |
| Busca em largura a partir do inicial | `src/middle/passes/state_machine.rs:132` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L132) | `verificar` | Inicializa reached/queue e percorre vizinhos no while da linha 135. |
| Estado inalcançável é erro | `src/middle/passes/state_machine.rs:143` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L143) | `verificar` | Estado declarado fora do conjunto reached é rejeitado. |
| Injetar guarda de estado | `src/middle/passes/state_machine.rs:252` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L252) | `run` | Cria ExigirEstado com `Instrucao::injetada` se houver quando. |
| Injetar autorização | `src/middle/passes/state_machine.rs:260` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L260) | `run` | Cria ExigirChamador se houver somente; guardas vão antes do corpo na linha 266. |
| Classificação pura/leitura/escrita | `src/middle/passes/cei.rs:24` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L24) | `Efeitos::mutabilidade` | Escreve/interage → Escrita; só lê → Leitura; nenhum desses → Pura. |
| Proibir verificação após efeito/interação | `src/middle/passes/cei.rs:132` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L132) | `aplicar` | Condição exata: `e.verifica && (path.efeito \|\| path.interacao)`. |
| Proibir escrita após interação | `src/middle/passes/cei.rs:139` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L139) | `aplicar` | Condição exata: `e.escreve && path.interacao`. |
| Chamada mutante só pode ser comando isolado | `src/middle/passes/cei.rs:170` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L170) | `check_expr` | Rejeita escreve/interage quando allow_top_effect é falso. |
| Analisar entao e senao separadamente | `src/middle/passes/cei.rs:212` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L212) | `check_block` | Os dois blocos recebem o mesmo estado de entrada e seus caminhos são reunidos depois. |
| Considerar próximas iterações do laço | `src/middle/passes/cei.rs:231` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L231) | `check_block` | headers cresce só com estados abstratos novos; reavalia a condição na linha 239. |
| Contrato precisa de trava se pode interagir | `src/middle/passes/reentrancy.rs:10` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L10) | `run` | `any` procura resumo transitivo com interage=true. |
| Todas as funções de escrita recebem marca de proteção | `src/middle/passes/reentrancy.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L16) | `run` | Condição: contrato tem trava e função possui Mutabilidade::Escrita. |
| Avisar transferência zero | `src/middle/passes/reentrancy.rs:20` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L20) | `run` | Literal numérico zero gera Aviso, não Erro. |
| Escolher classe de erro por instrução | `src/middle/passes/errors.rs:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L6) | `number` | Match associa Exigir, ExigirEstado, ExigirChamador e Transferir às classes de erro. |
| Atribuir código de erro determinístico | `src/middle/passes/errors.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L16) | `number` | Incrementa next e grava ErroLocal; recursão em blocos começa na linha 24. |
| Rejeitar ID duplicado | `src/middle/validate.rs:28` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L28) | `Rebuild::insert` | Inserir ID já existente em names produz Anomalia. |
| Rejeitar referência a ID inexistente | `src/middle/validate.rs:33` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L33) | `Rebuild::name` | Match exige ID registrado; None registra erro na linha 36. |
| Guarda interna precisa da marca injetada | `src/middle/validate.rs:122` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L122) | `Rebuild::block` | ExigirEstado/ExigirChamador sem injetada=true gera erro. |
| Conferir versão da IR | `src/middle/validate.rs:297` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L297) | `validate` | `ir.versao_ir != VERSAO_IR` gera erro. |
| Conferir prefixo válido do pipeline | `src/middle/validate.rs:303` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L303) | `validate` | Rejeita lista vazia, longa demais ou nomes fora de ordem. |
| Refazer semântica e lowering | `src/middle/validate.rs:320` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L320) | `validate` | Chama lower::lower sobre AST reconstruída; lower chama verify_program novamente. |
| Refazer somente passes declarados | `src/middle/validate.rs:336` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L336) | `validate` | Usa ir.passou para decidir até onde reproduzir; chama pass na linha 341. |
| Comparação canônica final | `src/middle/validate.rs:359` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L359) | `validate` | `if &expected != ir` detecta tipos, IDs/escopos, chamadas, guardas, flags e catálogo divergentes. |

## 9. Integrações que precisei fazer nos arquivos dos colegas

Esses pontos pertencem à minha revisão, mas usam a arquitetura de parser/AST/verificação do grupo. Saber onde eles estão não exige dizer que eu escrevi todo o front-end.

| Alteração integrada | Atual | O que explicar |
|---|---|---|
| Contrato volta a guardar estados e políticas | [src/ast.rs:35](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L35) | Campos estados/regras_de_transicao adicionados à ASTv3. |
| Tipos de estado e regra | [src/ast.rs:45](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L45) | State; RegraDeTransicao começa na51 com destino/origem/chamador. |
| Função guarda quando/somente | [src/ast.rs:85](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L85) | Campos opcionais preservam os requisitos da assinatura. |
| Comando de transição na AST atual | [src/ast.rs:129](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L129) | StmtKind::MudarEstado. |
| Gramática dos estados e política | [src/grammar.pest:12](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L12) | Estados e regra são construções próprias da sintaxe com chaves. |
| Gramática da assinatura com guardas | [src/grammar.pest:20](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L20) | Retorno opcional, quando opcional e somente opcional, nesta ordem. |
| Gramática de mudar para | [src/grammar.pest:47](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/grammar.pest#L47) | Reconhece palavra mudar, para, identificador e ponto-e-vírgula. |
| Parser extrai guardas | [src/lib.rs:321](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L321) | Ramos Rule::guard e Rule::authorization no parse_function. |
| Parser extrai estados/regras | [src/lib.rs:379](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L379) | parse_contract cria State e RegraDeTransicao a partir dos pares do Pest. |
| Inicializador não chama função | [src/verify.rs:248](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L248) | contains_call encontra chamada em qualquer filho; inicializador só enxerga globais anteriores. |
| Estados sem duplicata | [src/verify.rs:265](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L265) | HashSet rejeita segundo registro de mesmo estado. |
| Chamador da regra é global endereço | [src/verify.rs:282](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L282) | symbols.lookup_type(policy.chamador) precisa ser Endereco. |
| Um destino não recebe duas políticas | [src/verify.rs:291](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L291) | HashSet de destinos impede regra duplicada/conflitante. |
| Destino protegido não inicia contrato | [src/verify.rs:297](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L297) | Compara o primeiro estado com destino da política. |
| Guarda e autorização da função | [src/verify.rs:331](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L331) | Estado deve existir; na340 somente deve ser global Endereco. |
| Retorno em todos os caminhos | [src/verify.rs:364](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L364) | Se retorna.is_some e !block_returns, gera erro. |
| Helper que detecta chamada em inicializador | [src/verify.rs:375](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L375) | contains_call percorre chamadas, unárias e binárias. |
| Helper de retorno por comando | [src/verify.rs:386](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L386) | statement_returns aceita Retornar ou Se com os dois ramos retornando. |
| Helper de retorno por bloco | [src/verify.rs:398](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L398) | block_returns procura comando que garante término do fluxo. |
| Código após retorno garantido | [src/verify.rs:415](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L415) | terminated gera erro e continua a inspeção para acumular diagnósticos. |
| Cliente protegido não muda | [src/verify.rs:450](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L450) | Só proíbe se o destino resolve ao global de uma política, evitando confundir local homônimo. |
| Política de origem/chamador em cada transição | [src/verify.rs:509](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L509) | Confere function.quando na510 e function.somente na519, também em blocos recursivos. |
| Biblioteca não transfere | [src/verify.rs:492](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L492) | Transferir é rejeitado em contexto Library. |
| Escopo principal da função | [src/verify.rs:356](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L356) | check_block com nested_scope=false impede local duplicar parâmetro no mesmo escopo; blocos internos podem sombrear. |
| Distinguir global/local na tabela | [src/symbol_table.rs:90](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L90) | is_global verifica em qual escopo o nome foi encontrado. |
| Domínio uint256 e forma decimal | [src/verify.rs:777](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L777) | fits_uint256 rejeita vazio, não decimal, zero à esquerda e acima do máximo; negação numérica é rejeitada em check_expr. |
| Reconectar middle/backend ao build | [src/lib.rs:1](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L1) | pub mod backend e pub mod middle estão expostos normalmente; não dependem da antiga feature. |
| CLI tem modos AST/IR/Solidity | [src/main.rs:18](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L18) | Match decide a opção; chamada analyze na42 e backend emit na57. |

As funções básicas `verify_program`, `verify_library`, `verify_contract`, `check_expr_as` e `check_call` já faziam parte da semântica v3 de Matheus; a revisão as usa e altera pontos específicos. A tabela de escopos também veio da reformulação; a função `is_global` é um complemento da revisão para proteger o endereço correto.

## 10. Backend que acrescentamos na revisão: da IR à fonte Solidity

O handoff de Matheus apresentava perguntas e propostas, não um backend pronto. Na revisão, definimos e implementamos as escolhas; as decisões estão em `docs/decisoes-solidity.md`.

O novo `backend::emit` recebe somente a IR final. Valida versão, estrutura e lista completa de passes; depois emite bibliotecas/contratos, tipos, storage privado, construtor, wrappers públicos, corpos internos, instruções e erros. Não relê o `.contrato` nem usa o parser durante a emissão. O validador chamado na fronteira reconstrói uma AST técnica para conferir invariantes; isso é diferente de gerar texto consultando novamente o fonte original.

| Parte acrescentada | Atual | O que faz |
|---|---|---|
| Entrada, revalidação e exigência dos passes | [src/backend/mod.rs:49](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L49) | emit: chama validate e exige cinco passes em ordem. |
| Pragma e licença | [src/backend/mod.rs:80](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L80) | Emite MIT e versão exata0.8.20. |
| Bibliotecas | [src/backend/mod.rs:110](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L110) | library emite funções internas e seus erros utilizados. |
| Contrato e construtor | [src/backend/mod.rs:130](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L130) | contract emite enum/storage, inicialização na ordem e funções. |
| Trava compartilhada | [src/backend/mod.rs:170](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L170) | Se c.trava_reentrancia, emite bool, modificador e receive protegido. |
| Entradas públicas e chamadas internas | [src/backend/mod.rs:217](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L217) | wrapper escolhe pure/view/mutex e chama corpo interno; evita readquirir trava em composição legítima. |
| Corpo interno da função | [src/backend/mod.rs:251](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L251) | implementation escolhe mutabilidade e chama instructions. |
| Tradução dos comandos | [src/backend/mod.rs:278](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L278) | instructions usa match e recursa nos blocos se/enquanto. |
| Rechecar política no ponto da mudança | [src/backend/mod.rs:363](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L363) | Mesmo com guarda na entrada, reconfere origem e chamador antes de atribuir estado. |
| Envio com saldo EVM e falha observável | [src/backend/mod.rs:386](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L386) | transfer avalia valor/destino, cria temporários, confere address(this).balance, faz .call e checa booleano. |
| Expressões, literais e chamadas | [src/backend/mod.rs:434](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L434) | expression resolve por nós da IR; parentiza operações e usa tipos já resolvidos. |
| Nomes sem colisões | [src/backend/names.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L4) | encode dobra _ e codifica bytes; demais helpers prefixam contrato/biblioteca/função/estado e ID. |
| Tipos | [src/backend/types.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L4) | numero→uint256, texto→string, logico→bool, endereco→address; memory_type trata string memory. |
| Erros customizados | [src/backend/errors.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L4) | declaration escolhe assinatura de cada classe de erro. |

### Decisões que você precisa saber defender

- **Número:** uint256 não negativo; literais fora do domínio/negação numérica são erro. Soma/subtração/multiplicação/divisão usam a aritmética verificada do Solidity0.8.20.
- **Visibilidade:** variáveis privadas; funções de aplicação públicas por wrapper; corpos e funções de biblioteca internos. Não há getters públicos implícitos para toda variável.
- **Inicialização:** estado inicial é o primeiro; globais são inicializadas no construtor em ordem e só podem ler globais anteriores.
- **Fundos:** `saldo: numero = 1000` é contabilidade, não depósito de Ether. Envio usa wei e confere `address(this).balance`; `receive()` recebe Ether sem alterar automaticamente a contabilidade.
- **Transferência:** `.call` permite observar o sucesso/falha; a falha produz erro e não é ignorada.
- **Reentrância:** uma trava por contrato protege todas as entradas de escrita; entradas de leitura/puras recusam chamada durante trava. Chamadas internas usam o corpo sem adquirir novamente a trava, mantendo guardas.
- **Nomes:** nomes gerados têm prefixos e variáveis usam IDs; isso evita palavras reservadas/colisões no destino. `consultar_saldo` vira `cs_fn_consultar__saldo` porque `_` dobra.
- **Limites:** fonte .sol é a entrega normal; gerar ABI/bytecode e executar transações são etapas de teste externas à CLI. Não houve deploy em rede pública.

### Catálogo completo das26 funções/métodos do backend acrescentado

**`src/backend/mod.rs`**

| Função e localização | Recebe → devolve | Chamadas / condições / tradução |
|---|---|---|
| `BackendError::new` · [src/backend/mod.rs:29](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L29) | Span e mensagem → BackendError | Guarda origem e texto da falha; sem emitir fonte parcial. |
| `BackendError::fmt` · [src/backend/mod.rs:38](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L38) | Erro e formatador → fmt::Result | Imprime erro [solidity], posição e mensagem. |
| `emit` · [src/backend/mod.rs:49](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L49) | &ProgramIR → fonte String ou Vec<BackendError> | Revalida a IR, exige cinco passes em ordem, cria Emitter e chama library/contract; qualquer erro impede devolver saída parcial. |
| `Emitter::line` · [src/backend/mod.rs:102](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L102) | Texto → acumula saída | Aplica indentação de quatro espaços e quebra de linha; é serialização, não execução do contrato. |
| `Emitter::library` · [src/backend/mod.rs:110](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L110) | BibliotecaIR → sucesso/erro | Emite nome e catálogo de erros derivados; chama implementation para cada função interna. |
| `Emitter::contract` · [src/backend/mod.rs:130](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L130) | ContratoIR → sucesso/erro | Rejeita enum maior que256; emite erros, estados, globais privadas, trava/receive quando necessário, construtor em ordem e funções. |
| `Emitter::wrapper` · [src/backend/mod.rs:217](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L217) | FuncaoIR e flag de trava → acumula saída | Emite entrada public; escolhe mutabilidade/mutex; consultas checam trava; chama corpo interno e retorna valor quando houver. |
| `Emitter::implementation` · [src/backend/mod.rs:251](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L251) | FuncaoIR e módulo → sucesso/erro | Emite função internal com mutabilidade da IR e chama instructions para o corpo. |
| `Emitter::instructions` · [src/backend/mod.rs:272](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L272) | Bloco IR e módulo → sucesso/erro | Match traduz cada operação e recursa nos blocos; Exigir exige erro associado; transição protegida reconfere política; transferência delega a transfer. |
| `Emitter::transfer` · [src/backend/mod.rs:386](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L386) | Valor/destino ExprIR e módulo → sucesso/erro | Traduz expressões, gera temporários únicos, checa saldo Ether, faz .call e reverte se falhar. |
| `parameters` · [src/backend/mod.rs:409](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L409) | FuncaoIR → String | Combina tipo memory quando necessário com nomes por ID e junta parâmetros com vírgula. |
| `return_type` · [src/backend/mod.rs:424](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L424) | FuncaoIR → String | Se retorna existe, emite returns(tipo); caso contrário devolve vazio. |
| `expression` · [src/backend/mod.rs:434](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L434) | ExprIR e módulo → String/erro | Converte literais/referências/unárias/binárias/chamadas; confere forma decimal/endereço, rejeita Neg uint256 e parentiza operações. |
| `operator` · [src/backend/mod.rs:504](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L504) | BinaryOp → token Solidity | Mapeia aritmética/comparação e E/Ou para `&&`/`\|\|`, preservando curto-circuito do destino. |
| `collect_errors` · [src/backend/mod.rs:523](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L523) | Bloco e vetor de classes → atualiza vetor | Deriva catálogo das bibliotecas, sem repetir tipos, recursando nos blocos; contempla erros de envio. |

**`src/backend/names.rs`**

| Função e localização | Recebe → devolve | Chamadas / condições / tradução |
|---|---|---|
| `encode` · [src/backend/names.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L4) | Nome → nome codificado | Mantém alfanumérico, dobra _ e codifica outros bytes em hexadecimal para preservar distinção e evitar injeção/colisão. |
| `names::contract` · [src/backend/names.rs:16](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L16) | Nome → String | Prefixo CS_Contract_ mais encode. |
| `names::library` · [src/backend/names.rs:20](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L20) | Nome → String | Prefixo CS_Library_ mais encode. |
| `names::function` · [src/backend/names.rs:24](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L24) | Nome → String | Prefixo cs_fn_ para entrada pública. |
| `names::implementation` · [src/backend/names.rs:28](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L28) | Nome → String | Prefixo cs_body_ para corpo interno. |
| `names::symbol` · [src/backend/names.rs:32](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L32) | ID → String | Gera cs_v<ID>, independente do nome de origem. |
| `names::state` · [src/backend/names.rs:36](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L36) | Nome → String | Prefixo cs_state_ para membro do enum. |

**`src/backend/types.rs`**

| Função e localização | Recebe → devolve | Chamadas / condições / tradução |
|---|---|---|
| `solidity_type` · [src/backend/types.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L4) | Type → token de tipo | Numero/Texto/Logico/Endereco viram uint256/string/bool/address. |
| `memory_type` · [src/backend/types.rs:14](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L14) | Type → String | Acrescenta memory apenas para texto em parâmetro, retorno ou declaração local. |
| `string_literal` · [src/backend/types.rs:23](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L23) | Texto UTF8 → literal Solidity | Escapa aspas/barras/quebras e bytes não ASCII como \xNN, preservando o conteúdo. |

**`src/backend/errors.rs`**

| Função e localização | Recebe → devolve | Chamadas / condições / tradução |
|---|---|---|
| `declaration` · [src/backend/errors.rs:4](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L4) | TipoErro → declaração error | Match define a assinatura Solidity e payload de cada classe de erro customizado. |

## 11. Um exemplo acompanhado ponta a ponta da minha parte

No `cofre.contrato` atual, a função `sacar` exige estado Aberto e dono, exige saldo contábil≥100, incrementa saques, reduz saldo e transfere100wei.

1. O front-end reconhece a função e produz AST; a construção geral do parser é parte do grupo.
2. `lower::lower` chama a semântica: tipos e nomes precisam estar corretos.
3. `Lowerer::program` dá IDs às globais; neste arquivo, saldo é0, saques é1 e dono é2.
4. `Lowerer::function` resolve somente para ID2 e converte as expressões; `stmt` resolve atribuições pelos IDs.
5. Máquina de estados verifica estados/regras e injeta ExigirEstado(Aberto) e ExigirChamador(2) no começo.
6. CEI verifica os caminhos: checks vêm antes das escritas, e estas antes da transferência; calcula Escrita.
7. Reentrância detecta transferência e ativa trava para todas as entradas de escrita desse contrato, incluindo encerrar.
8. Erros numera os pontos e monta catálogo; exigir do usuário recebe código3 porque as duas guardas anteriores foram numeradas primeiro.
9. VerifyIR recalcula e confere todas as garantias, após cada etapa.
10. Backend escreve wrapper `cs_fn_sacar` com modificador e corpo `cs_body_sacar`, guardas, condição, escritas, saldo EVM e .call.
11. O terminal mostra fonte Solidity; a variável de1000 não significa que o contrato já recebeu Ether nem que alguém executou sacar.

Para mostrar exatamente as decisões:

```text
src/middle/lower.rs:215                     atribuição busca ID/tipo
src/middle/passes/state_machine.rs:252      injeção de guarda
src/middle/passes/cei.rs:132                check após efeito é rejeitado
src/middle/passes/cei.rs:139                escrita após envio é rejeitada
src/middle/passes/reentrancy.rs:10          ativa trava do contrato
src/middle/passes/errors.rs:16             numera pontos de falha
src/middle/validate.rs:359                  comparação canônica
src/backend/mod.rs:217                     gera wrapper
src/backend/mod.rs:400                     saldo real do envio
src/backend/mod.rs:401                     chamada externa gerada
```

## 12. Testes da minha entrega e da revisão

### Primeira entrega

O arquivo `tests/middle.rs` tinha20 testes específicos: sintaxe dos comandos novos/palavras reservadas, pipeline completo, rejeição de exemplos, tipagem, guarda injetada, alcance/transições, CEI, mutabilidade, marcação de reentrância e avisos, posicionamento/redundância do check de saldo, códigos únicos, passes isolados, validador e CLI. A suíte total37 incluía também7 testes de front-end e10 de tabela/verificação, anteriores de colegas; não apresente os37 como se fossem todos testes novos seus.

### Revisão atual

O antigo modelo de IR deixou de existir e os testes foram portados para verificar o novo comportamento, não apenas reativados. Os19 testes atuais de middle-end cobrem estrutura tipada/IDs, locais versus storage, ramos, retorno, iterações, chamadas/recursão, restrição de chamada mutante em expressão, políticas, transições, proteção compartilhada e erros.

| O que comprovar | Atual | Teste / grupo |
|---|---|---|
| Pipeline e mutabilidade | [tests/middle.rs:34](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L34) | `typed_ir_covers_full_pipeline_and_mutability` |
| IDs e sombreação | [tests/middle.rs:64](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L64) | `caller_and_local_shadowing_have_distinct_resolved_ids` |
| Local pode vir antes de exigir | [tests/middle.rs:91](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L91) | `permits_local_arithmetic_before_checks_because_locals_are_not_storage` |
| Ordem CEI inválida | [tests/middle.rs:98](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L98) | `rejects_state_effect_after_transfer_and_check_after_effect` |
| Ramos analisados separadamente | [tests/middle.rs:110](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L110) | `checks_separate_paths_then_merges_at_following_instruction` |
| Retorno retira caminho | [tests/middle.rs:123](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L123) | `terminated_branch_does_not_contaminate_following_path` |
| Iterações posteriores | [tests/middle.rs:130](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L130) | `loops_consider_effects_of_later_iterations` |
| Recursão/efeitos transitivos | [tests/middle.rs:141](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L141) | `propagates_effects_through_calls_and_recursive_fixed_point` |
| Helper mutante após envio | [tests/middle.rs:158](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L158) | `effectful_call_after_transfer_is_rejected` |
| Mutação não escondida em expressão | [tests/middle.rs:169](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L169) | `effectful_calls_are_only_allowed_as_isolated_commands` |
| Biblioteca e endereço contextual | [tests/middle.rs:181](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L181) | `library_calls_are_qualified_and_address_literals_typed_contextually` |
| Guardas e política preservadas | [tests/middle.rs:223](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L223) | `injects_state_and_authorization_guards_and_preserves_delivery_policy` |
| Atalho e alteração do cliente | [tests/middle.rs:240](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L240) | `rejects_bypass_inside_nested_conditional_and_mutation_of_policy_owner` |
| Alcance e mudanças repetidas | [tests/middle.rs:255](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L255) | `unreachable_states_and_repeated_transitions_fail_at_state_pass` |
| Trava compartilhada | [tests/middle.rs:265](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L265) | `all_writing_entry_points_share_lock_when_any_function_can_transfer` |
| Aviso não é erro | [tests/middle.rs:291](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L291) | `zero_transfer_is_warning_not_compilation_failure` |
| Códigos únicos entre módulos | [tests/middle.rs:300](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L300) | `error_codes_are_unique_across_modules_and_nested_blocks` |
| AST inválida sem panic | [tests/middle.rs:323](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L323) | `invalid_ast_is_reported_instead_of_panicking_at_lowering_boundary` |
| Contagem transitiva de mudanças | [tests/middle.rs:330](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L330) | `transition_limit_includes_helpers_recursion_and_loop_calls` |
| 10 casos de IR adulterada | [tests/ir.rs:25](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L25) | `Versão, passes, tipo, ID, escopo, mutabilidade, guardas, códigos, catálogo, chamadas e CEI` |
| Regressões semânticas da revisão | [tests/semantic.rs:310](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L310) | `Retorno total, inicializadores, uint256, escopos, bibliotecas e entrega` |
| Emissão Solidity | [tests/backend_solidity.rs:10](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L10) | `9 padrão +1 opcional que exige solc real` |
| Três modos da CLI | [tests/cli.rs:55](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L55) | `Todos os exemplos válidos em AST/IR/Solidity; inválidos não emitem saída parcial` |

Os helpers `analyze_source` (`tests/middle.rs:11`), `failure` (`:14`) e `contract` (`:23`) montam/executam fontes de teste. Uma asserção inspeciona o resultado ou exige erro com mensagem; apenas terminar sem falhar não é suficiente como prova de cada propriedade.

No conjunto validado da revisão, passaram70 testes Rust, com1 teste opcional ignorado por padrão e executado separadamente com sucesso; os47 checks Solidity/EVM incluíram os6 exemplos válidos, persistência do contador, entrega parcial, autorização, guardas, aritmética, falta de fundos, destinatário que reverte e reentrância na mesma função e em outras entradas.

### Comandos para comprovar no terminal

Da raiz do projeto, já na branch `revisao-v3-e-guia`:

```sh
git branch --show-current
cargo run --locked -- --ir examples/cofre.contrato
cargo run --locked -- --ir examples/entrega_parcial.contrato
cargo run --locked -- --sol examples/cofre.contrato
cargo run --locked -- --ir examples/invalidos/reentrancia.contrato
cargo run --locked -- --ir examples/invalidos/estado_inalcancavel.contrato
cargo test --locked --test middle
cargo test --locked --test ir
cargo test --locked --test semantic
cargo test --locked --test backend_solidity
cargo test --locked --test cli
```

Os dois exemplos inválidos devem terminar com erro; isso é a evidência esperada. O modo sem opção gera AST com semântica básica, portanto não é o modo de demonstração dos passes avançados.

Para comparar com minha entrega original sem trocar a branch do trabalho atual:

```sh
git show 10320f5:src/middle/mod.rs
git show 10320f5:src/middle/passes/cei.rs
git show 10320f5:src/middle/passes/errors.rs
git diff 10320f5 HEAD -- src/middle
git show --stat 9bb405e
git show --stat 8cf4b32
```

Para teste real Solidity/EVM (instalação Node separada da compilação Rust):

```sh
npm ci --prefix tools/solidity
npm test --prefix tools/solidity
SOLC_JS="$PWD/tools/solidity/node_modules/solc" cargo test --locked --test backend_solidity generated_examples_compile_with_solc_0820 -- --ignored
```

O script usa Ganache em memória e contas de teste; a palavra deploy nos helpers se refere a essa EVM local, não a rede externa. Um teste instrumenta uma cópia da fonte gerada para isolar a rechecagem de política; a instrumentação não é parte do compilador.

## 13. Roteiro de apresentação de 10 a 15 minutos

| Tempo | O que falar | Onde abrir / mostrar |
|---|---|---|
| 0–1min | Delimitar minha responsabilidade: middle-end entre AST e backend; citar fronteira com colegas | `src/middle/mod.rs:82` e histórico `git show --stat 9bb405e` |
| 1–2min | Mostrar primeira entrega e recursos novos que acrescentei; distinguir ASTv2/IRv1 | Permalink original `src/middle/ir.rs:10` e tabela histórica deste guia |
| 2–3min | Explicar por que a ASTv3 exigiu reconstrução e IDs | `src/middle/ir.rs:86`, `src/middle/lower.rs:87` |
| 3–4min | Seguir a atribuição do cofre: tipo e ID do destino | `src/middle/lower.rs:215`, `src/middle/lower.rs:218` |
| 4–5min | Mostrar pipeline, contrato de cada passe e interrupção em erro | `src/middle/passes/mod.rs:13`, `src/middle/mod.rs:89` |
| 5–7min | Estados, política de entrega, BFS e guarda injetada | `src/middle/passes/state_machine.rs:77`, `src/middle/passes/state_machine.rs:86`, `src/middle/passes/state_machine.rs:132`, `src/middle/passes/state_machine.rs:252` |
| 7–9min | Mostrar os dois if centrais do CEI e explicar caminhos/chamadas/laços | `src/middle/passes/cei.rs:132`, `src/middle/passes/cei.rs:139`, `src/middle/passes/cei.rs:170`, `src/middle/passes/cei.rs:231` |
| 9–10min | Defender ampliação da trava e distinguir marca na IR de mutex no destino | `src/middle/passes/reentrancy.rs:10`, `src/middle/passes/reentrancy.rs:16`, `src/backend/mod.rs:170` |
| 10–11min | Explicar catálogo/códigos e diferença entre saldo contábil/Ether | `src/middle/passes/errors.rs:16`, `src/backend/mod.rs:400` |
| 11–12min | Mostrar VerifyIR e por que não confiar em metadados | `src/middle/validate.rs:320`, `src/middle/validate.rs:359` |
| 12–13min | Gerar Solidity e localizar wrapper, corpo e .call | `cargo run --locked -- --sol examples/cofre.contrato` |
| 13–15min | Rodar um teste válido e um inválido; terminar respondendo perguntas | `cargo test --locked --test middle`; exemplo inválido de reentrância |

Se houver apenas10min, mantenha o foco em pipeline, estado, CEI, trava e validação; deixe detalhes de helpers e backend para as perguntas. Não gaste a maior parte do tempo apresentando o parser que não é a sua contribuição principal.

## 14. Perguntas prováveis do professor: resposta e linha para mostrar

| Pergunta | Resposta curta para falar | Onde comprovar no código atual |
|---|---|---|
| Qual foi sua parte? | Criei o middle-end e sua IR/passes/validação, estendendo a linguagem necessária; na revisão adaptei à ASTv3 e acrescentei geração Solidity. | [src/middle/mod.rs:82](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L82) |
| Por que AST e IR separadas? | AST representa a escrita; IR acrescenta tipos, identidades, chamadas resolvidas e metadados para análise/tradução. | [src/middle/ir.rs:86](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L86) |
| Onde a tipagem ocorre? | lower chama verify_program antes de construir IR; a base da semântica vem do grupo e recebeu integrações/correções minhas. | [src/middle/lower.rs:15](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L15) |
| Onde está a tabela de símbolos nessa etapa? | No lowering Scope associa nome a ID/tipo e lookup busca do interno ao externo; a tabela da semântica tem escopos e é usada antes. | [src/middle/lower.rs:50](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L50) |
| Por que usar ID? | Nomes iguais em escopos diferentes não podem virar a mesma variável no destino. | [src/middle/lower.rs:45](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L45) |
| Onde cada passe é chamado? | analyze percorre PIPELINE e chama passe(ir, diagnosticos). | [src/middle/mod.rs:87](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L87) |
| Erro e aviso são iguais? | Não: qualquer Erro encerra o pipeline; Aviso permite continuar. | [src/middle/mod.rs:89](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L89) |
| O que prova que o estado existe? | Conferimos declaração; a máquina de estados também verifica políticas e alcance. | [src/middle/passes/state_machine.rs:29](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L29) |
| Onde impede aceite por pessoa errada? | A função de transição precisa indicar o autorizador da política; o backend compara msg.sender e revalida no ponto da mudança. | [src/middle/passes/state_machine.rs:86](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L86) |
| Onde calcula estado inalcançável? | BFS a partir do primeiro estado; qualquer estado fora do conjunto alcançado é erro. | [src/middle/passes/state_machine.rs:132](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L132) |
| Uma função chamada pode esconder outra mudança? | A contagem transitiva 0/1/2 considera chamadas e recursão; duas ou mais no mesmo caminho são rejeitadas. | [src/middle/passes/state_machine.rs:220](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L220) |
| Onde está a regra CEI? | Os dois if de aplicar recusam check depois de efeito/interação e escrita depois de interação. | [src/middle/passes/cei.rs:132](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L132) |
| Como trata se? | Analisa os ramos separadamente e reúne seus estados abstratos; não executa a condição. | [src/middle/passes/cei.rs:212](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L212) |
| Como trata enquanto sem rodar para sempre? | Recalcula só os estados abstratos de dois bits até estabilizar; existem no máximo quatro combinações. | [src/middle/passes/cei.rs:231](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L231) |
| Como trata recursão? | Resumos de efeitos crescem por ponto fixo; não simula chamadas ilimitadas. | [src/middle/passes/cei.rs:101](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L101) |
| Local também é efeito? | Atribuição local não é escrita persistente; só conta como tal se ID está no conjunto de globais. | [src/middle/passes/cei.rs:68](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L68) |
| Pode ter chamada mutante numa expressão? | Não; escrita/interação só como comando isolado, evitando ordem de efeitos implícita entre subexpressões. | [src/middle/passes/cei.rs:170](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L170) |
| Como define pure/view? | Sem leitura/escrita persistente é Pura; só leitura é Leitura; escrita/interação é Escrita, incluindo efeitos de funções chamadas. | [src/middle/passes/cei.rs:24](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L24) |
| CEI dispensa mutex? | Não; a revisão também protege outras entradas durante chamada externa com uma trava compartilhada. | [src/middle/passes/reentrancy.rs:10](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L10) |
| Por que wrapper e corpo interno? | Wrapper protege a fronteira pública; chamada interna usa o corpo sem adquirir novamente a trava, mas as guardas continuam valendo. | [src/backend/mod.rs:217](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L217) |
| A IR pode mentir que uma função é pura? | A fronteira recalcula o programa/passes e compara a IR inteira, incluindo metadados. | [src/middle/validate.rs:359](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L359) |
| Onde o erro ganha código? | number incrementa o contador e associa ErroLocal a cada ponto de falha. | [src/middle/passes/errors.rs:16](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L16) |
| Você executa o exigir na compilação? | Não; verifica tipo/ordem e prepara diagnóstico/erro que será disparado se a condição falhar na execução do Solidity. | [src/middle/passes/errors.rs:6](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L6) |
| Saldo=1000 significa Ether no contrato? | Não; é dado contábil. O envio confere o saldo EVM real, em wei. | [src/backend/mod.rs:400](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L400) |
| E se o destinatário reverter? | O booleano da .call é conferido e a operação reverte com TransferenciaFalhou. | [src/backend/mod.rs:402](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L402) |
| Onde está seu check de subtração original? | Na primeira versão estava em inject_balance_checks; na atual não existe esse if no Rust: emitimos a subtração e o Solidity aplica a checagem nativa. | [Original: src/middle/passes/errors.rs:46](https://github.com/lucena564/compiladores/blob/10320f55ac1eb7f081c7d20495bed5f2e8a28cd0/src/middle/passes/errors.rs#L46) · [Operador atual: src/backend/mod.rs:507](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L507) |
| O que demonstra que as regras funcionam? | Há testes de caminhos/chamadas/IDs/IR adulterada e testes reais de compilação/execução local; isso não é prova universal de segurança. | [tests/middle.rs:98](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L98) |
| A saída já é bytecode? | Não; emit devolve fonte Solidity. O solc é chamado separadamente nas ferramentas de teste. | [src/backend/mod.rs:49](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L49) |

## 15. Limites e pontos que não devo atribuir sem evidência

- A lista textual original de solicitações do professor não está no repositório lido. Os requisitos recuperados são os comportamentos codificados pela contribuição de Gabriel e as lacunas/documentos de Matheus; não invente a fala exata do professor.
- As decisões do handoff eram abertas. O backend da revisão escolhe comportamentos explícitos documentados, não uma especificação de Solidity que já estivesse implementada pelo colega.
- O parser atual, a análise semântica geral e a tabela de escopos têm contribuição importante dos colegas; minha exposição deve focar minha fronteira e suas integrações.
- O snapshot atual é `594408a`, não a ponta mais recente de todas as branches do grupo. Não afirmar “incluí todos os commits da main” quando houve portabilidade de comportamentos, não merge de toda a linha.
- Os testes de EVM são locais e cobrem os cenários descritos. Não afirmar auditoria completa, prova geral de ausência de reentrância, término de laços ou custo de gás de qualquer programa.
- A marca `protegida_contra_reentrancia` na IR é calculada para entradas de escrita; a recusa de reentrância em consultas é materializada pelo backend. Isso explica por que uma consulta pode ter proteção no texto mesmo sem aquela flag de escrita.
- Os códigos de erro são determinísticos para a mesma entrada e ordem de visita, mas mudar o programa pode mudar a numeração. Não trate o número3 do exemplo como constante global da linguagem.
- Os arquivos antigos de etapa e `src/beckend/backend.txt` são histórico/planejamento. O módulo Rust executado é `src/backend/`.

## 16. Checklist de preparação pessoal

1. Conseguir abrir `analyze`, a lista PIPELINE e os dois if do CEI sem procurar por todo o projeto.
2. Explicar entrada/saída de cada uma das51 funções do catálogo, distinguindo funções de análise, conversão e emissão.
3. Explicar por que IDs resolvem sombreação e por que a análise propaga efeitos de chamadas.
4. Mostrar a diferença concreta entre a primeira entrega linear e a versão com ramos/laços.
5. Dizer o que acontece em cada erro antes de rodar o exemplo: sintaxe, tipo, estado/política, CEI, IR interna ou runtime Solidity.
6. Explicar o que mudou de propósito: abrangência da trava, checagem de subtração e significado de saldo insuficiente.
7. Separar fatos da minha autoria inicial, integrações sobre código dos colegas e decisões novas da revisão.
8. Ter os comandos do item12 prontos e usar o modo --ir/--sol para demonstrar passes avançados.
9. Conhecer as47 verificações EVM pelo comportamento e não apenas pelo número de testes.
10. Manter um segundo terminal com os permalinks antigos e os comandos git show para responder “como era antes?”.
