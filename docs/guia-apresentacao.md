# Guia completo para executar e apresentar o Contrato Simples

Este guia descreve a implementação corrigida da branch
`codex/revisao-v3-e-guia`, criada a partir de `v3_Reformulada` (`ee93367`),
incluindo as regras de entrega recuperadas da `main` (`93f24c8`). O README não
foi reescrito: este é o material atualizado de estudo e apresentação.

A linguagem atual **tem expressões, parâmetros, variáveis locais, bibliotecas,
condicionais e laços**. A discussão antiga sobre uma linguagem sem expressões
correspondia à AST v2. Agora o front-end produz **AST v3**, o middle-end produz
**IR v2**, e o backend gera **fonte Solidity 0.8.20**.

Os três modos da CLI compilam/analisam o arquivo; eles não executam suas funções
nem enviam transações. A execução de testes EVM, explicada adiante, ocorre numa
rede simulada em memória, com contas de teste.

## Roteiro de estudo

1. Construir um `.contrato`: sintaxe, tipos, parâmetros e regras.
2. Acompanhar o arquivo desde `main` até a saída escolhida.
3. Entender a função de cada fase e cada verificação.
4. Ler o inventário de **todas as funções e métodos escritos à mão**, incluindo
   auxiliares privados, nos apêndices deste arquivo.
5. Executar os exemplos válidos e provocar erros de cada categoria.
6. Mostrar a tradução Solidity e distinguir geração, compilação e execução.

Para leitura em capítulos menores, os mesmos inventários estão em
[front-end](referencia-frontend.md), [pipeline e backend](referencia-pipeline.md)
e [testes](referencia-testes.md). As decisões que fecham as perguntas do colega
estão em [decisoes-solidity.md](decisoes-solidity.md), e a origem de cada pedido
em [atendimento-pedidos.md](atendimento-pedidos.md).

## 1. Preparar e executar o projeto

### Abrir a versão corrigida sem mexer em trabalho local

Em uma pasta na qual ainda não exista `compiladores-estudo`:

```sh
git clone --branch codex/revisao-v3-e-guia --single-branch https://github.com/lucena564/compiladores.git compiladores-estudo
cd compiladores-estudo
```

O Rust estável e o Cargo são necessários; confirme com:

```sh
rustc --version
cargo --version
```

O `Cargo.lock` fixa as dependências Rust. A primeira compilação precisa obter
as dependências; depois, com o cache preenchido, `--offline` permite trabalhar
sem rede. O middle-end é compilado normalmente; a antiga feature
`legacy-middle` é apenas um alias de compatibilidade, sem código desativado.

### Os três modos de saída

Execute os comandos **na raiz do projeto**, onde está `Cargo.toml`:

```sh
cargo run --locked -- examples/contador.contrato
cargo run --locked -- --ir examples/contador.contrato
cargo run --locked -- --sol examples/contador.contrato
cargo run --locked -- --help
```

| Comando | Processamento | Saída de sucesso |
|---|---|---|
| Sem opção | Leitura → parser → AST → verificação semântica | AST v3 em JSON |
| `--ir` | Leitura → parser → AST → tipagem/lowering → passes e validações | IR v2 final em JSON |
| `--sol` | Mesmo caminho de `--ir` → validação de emissão → backend | Fonte `.sol` |

O primeiro `--` pertence ao Cargo e separa os argumentos dele dos argumentos
do nosso programa; `--ir` e `--sol` são recebidos pelo `main.rs` do projeto.

Se você estiver em `examples/`, use `cargo run --locked -- contador.contrato`:
o Cargo encontra o manifesto na pasta superior, mas o caminho passado ao nosso
programa continua relativo à pasta atual. Para evitar confusão na apresentação,
prefira executar tudo da raiz.

O resultado vai para **stdout**, avisos/erros para **stderr**; sucesso encerra com
código `0`, falha com código diferente de zero. A CLI só imprime o resultado
completo depois de concluir o modo escolhido; um erro não produz JSON/Solidity
parcial.

### Salvar uma saída somente quando houver sucesso

```sh
mkdir -p output
if cargo run --locked --quiet -- --sol examples/cofre.contrato > output/cofre.sol.tmp; then
  mv output/cofre.sol.tmp output/cofre.sol
else
  rm -f output/cofre.sol.tmp
fi
```

O redirecionamento simples `> output/cofre.sol` é permitido, mas o shell pode
criar ou esvaziar o arquivo antes de o compilador falhar; o exemplo acima evita
substituir a saída anterior nesse caso. A CLI não possui opção `-o` nem executa
`solc` automaticamente.

## 2. Como construir um arquivo `.contrato`

### Exemplo completo e válido

Salve este texto em `aula.contrato` na raiz do projeto:

```contrato
biblioteca Calculos {
  funcao dobro(n: numero) -> numero {
    retornar n * 2;
  }
}

contrato Aula {
  importar Calculos;
  estados { Aberto; Encerrado; }
  regra Encerrado de Aberto por dono;
  variavel dono: endereco = "0x1111111111111111111111111111111111111111";
  variavel total: numero = 0;

  funcao acrescentar(valor: numero) quando Aberto somente dono {
    exigir valor > 0;
    variavel calculado: numero = Calculos.dobro(valor);
    total = total + calculado;
  }

  funcao consultar() -> numero {
    retornar total;
  }

  funcao encerrar() quando Aberto somente dono {
    mudar para Encerrado;
  }
}
```

Depois rode `cargo run --locked -- --sol aula.contrato`; o endereço usado é um
exemplo de identidade autorizada, não uma conta controlada automaticamente pelo
compilador.

### Estrutura dos módulos

Um arquivo pode conter zero ou mais bibliotecas e contratos; um arquivo vazio
é reconhecido pela gramática, mas não é um exemplo útil de contrato. As
bibliotecas e os contratos podem aparecer em qualquer ordem no arquivo.

Dentro de um contrato, a ordem é:

1. `importar Nome;`, zero ou mais vezes;
2. `estados { ... }`, opcional, com pelo menos um estado quando presente;
3. `regra Destino de Origem por variavel_endereco;`, zero ou mais regras;
4. `variavel nome: tipo = expressao;`, zero ou mais variáveis de estado;
5. `funcao ... { ... }`, zero ou mais funções.

Bibliotecas contêm apenas funções; seus imports não carregam arquivos externos:
a biblioteca importada precisa estar declarada **no mesmo arquivo**. Só contratos
importam bibliotecas, e a chamada importada é qualificada, como
`Calculos.dobro(valor)`; contratos não chamam outros contratos da linguagem.

Chaves delimitam blocos e `;` encerra comandos. A indentação é livre; espaços,
tabs e quebras de linha são ignorados entre tokens. `#` inicia comentário fora
de um texto entre aspas.

### Tipos e valores

| Tipo | Valores e uso |
|---|---|
| `numero` | Inteiros não negativos de `0` até `2^256 - 1`, alvo `uint256` |
| `texto` | Texto UTF-8 entre aspas duplas, alvo `string` |
| `logico` | `verdadeiro` ou `falso`, alvo `bool` |
| `endereco` | Endereço de 20 bytes, escrito como texto `"0x"` seguido de 40 dígitos hexadecimais, alvo `address` |

Não há número decimal, notação exponencial, hexadecimal numérico ou sinal
negativo. O parser reconhece a forma unária `-expressao`, mas a semântica a
rejeita porque `numero` representa `uint256`. Literal com zeros à esquerda,
como `01`, também é inválido.

Texto aceita os escapes `\"`, `\\`, `\n`, `\r` e `\t`; `#` dentro dele é texto,
não comentário. O endereço é validado quando há expectativa de `endereco`
(atribuição, inicializador, argumento, retorno ou comparação com endereço),
sem conversão implícita de uma variável do tipo `texto` para `endereco`.

Identificadores começam com letra ASCII ou `_`, seguidos de letras ASCII,
dígitos ou `_`; distinguem maiúsculas de minúsculas e não podem ser palavras
reservadas. Textos permitem acentos, nomes de variáveis não. Nomes reservados
apenas em Solidity, como `public`, podem ser usados na origem: o backend os
codifica com prefixos para não colidir com palavras ou auxiliares do destino.

### Parâmetros de funções e argumentos de chamadas

```text
funcao calcular(valor: numero, percentual: numero) -> numero {
  retornar valor * percentual / 100;
}
```

- A função pode ter zero ou mais parâmetros nomeados, dos quatro tipos.
- Os parâmetros são separados por vírgula; cada um exige `nome: tipo`.
- `-> tipo` é opcional; sem ele a função não devolve valor.
- Uma chamada como `calcular(200, 5)` precisa passar a quantidade exata de
  argumentos, na ordem declarada e com tipos compatíveis.
- Funções do mesmo módulo podem se chamar por nome, inclusive recursivamente;
  assinaturas são coletadas antes da verificação dos corpos.
- Não há sobrecarga: duas funções com mesmo nome no mesmo módulo são erro,
  mesmo que tenham parâmetros diferentes.
- Parâmetros são dados do contrato, não argumentos da nossa CLI: ela recebe
  apenas o caminho do arquivo e, opcionalmente, `--ir` ou `--sol`.

### Variáveis persistentes e locais

Uma `variavel` no nível do contrato representa **storage persistente** no
Solidity gerado; dentro da função ou de um bloco, representa uma variável local.
O compilador em si não guarda valores entre execuções de `cargo run`.

Inicializadores globais podem usar literais, operadores e variáveis globais
**anteriores**, mas não chamar funções nem referenciar a própria variável ou
uma variável declarada depois. Isso define a ordem do construtor sem ciclos.

Nomes duplicados no mesmo escopo são erro. Um escopo interno pode sombrear um
nome externo, mas parâmetros e variáveis no corpo principal da função dividem
o mesmo escopo; a variável interna deixa de existir ao sair do bloco. Na IR,
IDs distintos diferenciam esses nomes iguais.

### Expressões e precedência

Da maior prioridade para a menor:

1. literais, identificadores, chamadas e parênteses;
2. `nao` (lógico) e a forma sintática `-` (rejeitada semanticamente);
3. `*` e `/`;
4. `+` e `-` binários;
5. `<`, `<=`, `>` e `>=`;
6. `==` e `!=`;
7. `e`;
8. `ou`.

Operadores da mesma camada binária agrupam à esquerda:
`10 - 3 - 2` significa `(10 - 3) - 2`; `1 + 2 * 3` significa `1 + (2 * 3)`.
Parênteses alteram o agrupamento. Aritmética e ordenação exigem números;
`nao`, `e` e `ou` exigem lógicos; igualdade/diferença exigem tipos compatíveis,
mas a comparação direta de `texto` é rejeitada nesta versão.

`e` e `ou` preservam curto-circuito no Solidity. Chamadas que alteram estado ou
transferem só podem ser comandos isolados; não podem aparecer em expressões,
argumentos ou condições. Chamadas puras/de leitura podem produzir valores em
expressões. Essa regra evita depender da ordem de avaliação de subexpressões
com efeitos em Solidity.

### Comandos e suas condições de validade

| Comando | Verificações |
|---|---|
| `variavel x: tipo = expr;` | Inicializador compatível; nome ainda não declarado no escopo atual |
| `x = expr;` | Nome existe; expressão compatível; não altera o endereço imutável de uma política de transição |
| `exigir expr;` | Expressão lógica; deve vir antes de efeitos persistentes/interações no caminho |
| `se expr { ... } senao { ... }` | Condição lógica; cada bloco possui escopo e é analisado recursivamente |
| `enquanto expr { ... }` | Condição lógica; corpo e próximas iterações respeitam regras de fluxo/efeitos |
| `transferir valor para destino;` | Valor numérico e destino endereço; permitido somente em contrato |
| `mudar para Estado;` | Estado declarado; respeita política global e limite de transições por caminho |
| `retornar expr;` | Função tem tipo de retorno e expressão compatível |
| `retornar;` | Função não declara tipo de retorno |
| `f(args);` | Função existe; módulo acessível; aridade/tipos corretos |

Uma função com retorno declarado precisa retornar em todos os caminhos; o
verificador aceita dois ramos que retornam ou um retorno posterior cobrindo o
ramo restante. Um laço pode executar zero vezes, portanto um retorno somente
dentro dele não basta. Comandos depois de um retorno garantido são rejeitados.

### Estados, autorização e política de entrega

`estados { Aberto; Encerrado; }` define um ciclo de vida; o primeiro estado é o
inicial. Ele é diferente dos dados persistentes como `saldo` e `dono`, embora
ambos sejam armazenados no contrato gerado.

Na assinatura, a ordem é parâmetros, retorno opcional, `quando` opcional e
`somente` opcional:

```text
funcao consultar() -> numero quando Aberto somente dono {
  retornar total;
}
```

`quando Aberto` exige o estado atual; `somente dono` compara `msg.sender` com
uma variável **global** do tipo `endereco`. Um parâmetro de nome igual não troca
o endereço usado na autorização.

A regra `regra Aceito de Entregue por cliente;` aplica-se a **toda transição
para Aceito**, inclusive dentro de condicionais: ela exige origem `Entregue` e
autorização de `cliente`. `Aceito` não pode ser o estado inicial, e o endereço
`cliente` da política não pode ser alterado. O backend volta a conferir origem
e chamador imediatamente antes da transição protegida.

Todos os estados devem ser alcançáveis a partir do inicial no grafo estático.
Cada caminho de uma função pode fazer no máximo uma transição, contando as
chamadas transitivas; transições diretas ou indiretas em laços são rejeitadas.
A análise é conservadora e não prova que uma condição será verdadeira nem que
um laço terminará.

## 3. Depois de salvar o arquivo, quem processa?

```text
main
└─ run
   ├─ reconhece modo e caminho
   ├─ fs::read_to_string → String UTF-8
   ├─ parse
   │  ├─ LanguageParser::parse(Rule::program, source) [Pest]
   │  └─ parse_library / parse_contract
   │     └─ parse_function
   │        ├─ parse_param
   │        └─ parse_block → parse_stmt → expression (recursiva)
   │                                  └─ kind / binary_op / span / is_keyword
   ├─ modo AST: verify_program → serialização da AST
   └─ modos IR/Solidity: middle::analyze
      ├─ lower::lower
      │  ├─ verify_program
      │  └─ Lowerer::program → function → block → stmt → expr / lookup / id
      ├─ check_ir → validate [após lowering e após cada passe]
      ├─ state_machine::run [políticas, alcance, transições e guardas]
      ├─ cei::run [efeitos transitivos, caminhos e mutabilidade]
      ├─ reentrancy::run [trava compartilhada e avisos]
      ├─ errors::run [códigos e catálogo]
      ├─ modo IR: serialização da IR
      └─ modo Solidity: backend::emit
         ├─ validate e exigência de todos os passes
         └─ Emitter [bibliotecas, contratos, wrappers, corpos e instruções]
            ├─ expression / operator
            ├─ names::* / types::* / errors::declaration
            └─ String Solidity completa → stdout
```

### Dentro de `verify_program`

1. Confere a versão da AST e registra os nomes de módulos, rejeitando duplicatas.
2. `collect_function_signatures` coleta parâmetros/retornos com chave
   `Modulo.funcao`, permitindo validar chamadas antes de percorrer os corpos.
3. `verify_library` cria contexto sem storage/imports e verifica suas funções.
4. `verify_contract` valida imports, inicializadores e variáveis em ordem,
   estados e políticas, e depois verifica cada função.
5. `verify_function` confere guardas/autorização, clona os símbolos globais,
   abre escopo de parâmetros e chama `check_block`; também exige retorno total.
6. `check_block` percorre os comandos, verifica código inalcançável e gerencia
   a entrada/saída de escopos de blocos internos.
7. `check_stmt` escolhe a regra do comando; `check_expr_as` compara o tipo
   encontrado com o esperado; `check_expr` trata literais, nomes e operadores;
   `check_call` resolve módulo/função e valida cada argumento.

Erros são acumulados onde possível, em vez de parar na primeira função; dentro
de uma expressão, `?` pode encerrar a verificação daquela expressão para evitar
usar um tipo que já é inválido.

### O que diferencia AST e IR?

A AST guarda a estrutura escrita pelo autor: nomes, expressões, comandos e
posições no fonte. A IR acrescenta tipos resolvidos, IDs de símbolos, destino
das chamadas, instruções injetadas, mutabilidade, proteção e erros.

`Span.inicio` e `Span.fim` são posições em bytes UTF-8, com fim exclusivo;
`linha` e `coluna` começam em 1. Esses campos permitem mostrar a origem de um
erro mesmo depois de o programa ter virado estruturas.

O validador não confia apenas em flags da IR: registra IDs, reconstrói um
programa equivalente, verifica sua semântica, refaz o lowering e os passes já
declarados e compara a forma canônica. Ele não relê o arquivo original nem chama
`analyze` recursivamente. Uma falha após um passe identifica regressão interna
do compilador; uma IR forjada pela API pública também é recusada.

### Exemplo rastreado: `total = total + 1;`

No arquivo `examples/contador.contrato`:

1. Pest reconhece `assign_stmt`, identificador `total`, expressão binária e `;`.
2. `parse_stmt` cria `StmtKind::Atribuir`; `expression` cria
   `ExprKind::Binaria` com `Identificador("total")`, `Soma` e `Numero("1")`.
3. A semântica encontra `total` na tabela, exige que a soma tenha dois números
   e que seu resultado seja compatível com a variável de destino.
4. O lowering troca o nome por um ID de símbolo e registra `numero` nos nós.
5. CEI reconhece leitura e escrita persistente; a função é de escrita.
6. Como esse arquivo não transfere, não precisa de trava nem catálogo de erros.
7. O backend usa o símbolo `cs_v0` nesse exemplo e produz uma atribuição
   equivalente a `cs_v0 = (cs_v0 + uint256(1));` dentro do corpo interno.
8. A entrada pública gerada é `cs_fn_incrementar`, que chama esse corpo.
9. Executar a nossa CLI só gera a saída; o teste EVM compila, implanta na rede
   simulada, chama `cs_fn_incrementar` e confere que a consulta mudou de 0 para 1.

## 4. O que cada passe acrescenta?

| Etapa | Condições/transformações |
|---|---|
| Tipagem e lowering | AST válida; expressões tipadas; nomes viram IDs; chamadas ganham módulo explícito |
| Máquina de estados | Regras globais, estados alcançáveis, contagem transitiva de transições e guardas injetadas |
| CEI | Cada caminho respeita verificações → efeitos persistentes → interações; analisa ramos, chamadas e iterações |
| Mutabilidade, no CEI | Sem storage: pura; só leitura: leitura; escreve/interage: escrita; propaga efeitos entre funções até estabilizar |
| Reentrância | Se alguma função interage, todas as entradas públicas de escrita recebem a mesma trava; entradas de leitura/puras a consultam no backend |
| Erros | Códigos determinísticos para pontos de falha e catálogo somente dos erros usados |
| VerifyIR | Recalcula garantias e rejeita estrutura ou metadados inconsistentes após cada etapa |

Uma variável local não é storage persistente; por isso calcular uma taxa local
antes de `exigir` é permitido. Já alterar `saldo` e depois exigir uma condição
viola a regra CEI da linguagem. A condição de `se` é decisão de fluxo, não um
comando `exigir`: pode selecionar a transição depois de atualizar unidades,
como ocorre na entrega parcial.

Chamadas propagam leitura/escrita/interação/verificações. A análise repete a
propagação até nenhum resumo mudar (**ponto fixo**); isso cobre recursão sem
escolher arbitrariamente um limite de profundidade. Nos laços, considera a
possibilidade de zero ou mais iterações e rejeita efeitos após uma interação
ocorrida numa iteração anterior.

## 5. Como a IR vira Solidity?

O backend recebe apenas IR final validada; sua versão não chama Pest nem usa a
tabela de símbolos da origem para decidir o que emitir. O validador da fronteira
pode reconstruir uma AST técnica para conferir invariantes, mas a geração
consome os nós já resolvidos da IR.

O contrato vira `CS_Contract_Nome`; as funções públicas viram `cs_fn_nome`,
as implementações internas `cs_body_nome`, e as variáveis usam `cs_v<ID>`.
Um `_` de origem dobra no nome codificado; por exemplo,
`consultar_saldo` vira `cs_fn_consultar__saldo`.

- `numero`, `texto`, `logico`, `endereco` viram `uint256`, `string`, `bool`, `address`.
- Variáveis globais são privadas; seus valores iniciais são atribuídos no
  construtor em ordem, depois da inicialização explícita do estado atual.
- Funções do contrato possuem wrapper público e corpo interno; bibliotecas
  geram funções internas para composição sem uma biblioteca implantada à parte.
- `se`, `enquanto`, atribuições, chamadas e retornos viram as construções
  correspondentes, preservando blocos e agrupamento das expressões.
- `exigir` e guardas viram verificações que usam `revert` com erro customizado.
- `mudar para` atualiza o enum; uma política protegida é novamente conferida
  naquele ponto.
- Transferências checam o saldo real do contrato, executam `.call{value: ...}`
  e verificam o retorno booleano; falha não é ignorada.
- Aritmética usa as verificações nativas de Solidity 0.8.20: overflow,
  underflow e divisão por zero produzem `Panic`, sem mover checks através de
  expressões ou inventar uma correspondência entre saldo contábil e Ether.

`transferir` usa **wei**. Ter `variavel saldo: numero = 1000` não deposita Ether;
contratos que transferem ganham `receive() external payable` para receber fundos
com calldata vazia, sem alterar automaticamente as variáveis contábeis. As
funções de aplicação continuam não pagáveis.

A trava é compartilhada pelo contrato; wrappers de escrita a adquirem/liberam,
wrappers de leitura/puras recusam entrada quando ela está ativa. Chamadas entre
funções da origem vão diretamente aos corpos internos, preservando composição
e recursão legítimas; guardas continuam dentro dos corpos. Um corpo puro pode
ter wrapper `view` quando o wrapper precisa ler essa trava.

A CLI entrega **fonte Solidity**, não ABI/bytecode ou implantação. A validação
opcional usa `solc` e uma EVM local para testar os artefatos, sem misturar essas
etapas com a interface normal do compilador.

## 6. Demonstração para o professor

### Sequência de exemplos

| Exemplo | O que mostrar |
|---|---|
| `contador.contrato` | AST, tipo numérico, atribuição/soma, retorno, storage |
| `cadastro.contrato` | Texto, lógico, endereço e consulta |
| `exemplo.contrato` | Parâmetro, condição e subtração de créditos |
| `cofre.contrato` | Estados, autorização, checks antes da escrita e transferência |
| `entrega_parcial.contrato` | Política global de aceite e transição condicional |
| `cofre_avancado.contrato` | Biblioteca, chamadas, recursão, expressões, locais e laços |

```sh
cargo run --locked -- --ir examples/entrega_parcial.contrato
cargo run --locked -- --sol examples/cofre_avancado.contrato
cargo run --locked -- --ir examples/invalidos/reentrancia.contrato
cargo run --locked -- --ir examples/invalidos/estado_inalcancavel.contrato
```

Nos dois últimos comandos, a falha é o resultado esperado: o primeiro detecta
escrita depois de interação; o segundo detecta um estado inalcançável. Sem
`--ir`/`--sol`, a AST desses exemplos ainda pode ser emitida, pois a política
avançada pertence ao middle-end, não ao reconhecimento da sintaxe.

### Provocar erros sem alterar os exemplos originais

Copie o exemplo que quer modificar para `aula.contrato` e rode após cada mudança:

| Mudança | Fase e resultado esperado |
|---|---|
| Remover `;` de uma atribuição | Parser: erro de sintaxe com posição |
| Usar `total = falso;` em uma variável numérica | Semântica: tipo incompatível |
| Usar `ausente = 1;` | Semântica: identificador não declarado, erro de resolução de nome |
| Usar `exigir 1;` | Semântica: condição deve ser lógica |
| Declarar função `-> numero` sem retorno | Semântica: exige retorno em todos os caminhos |
| No cofre, mover escrita de `saldo` para depois de `transferir` | CEI: efeito depois de interação |
| Na entrega, mudar `mudar para Entregue` para `mudar para Aceito` | Semântica/política: exige origem Entregue e autorização cliente |
| Retirar a única transição que alcança um estado | Máquina de estados: inalcançável |

### Testes automáticos

```sh
cargo test --locked
cargo test --locked --all-features
cargo fmt --all -- --check
```

`cargo fmt` exige o componente `rustfmt`, instalável com
`rustup component add rustfmt`; ele só verifica formatação, não comportamento.
A divisão exata dos testes, os helpers e cada asserção estão no apêndice de
testes. Há um teste Rust de compilação Solidity ignorado por padrão para que
Node não seja dependência de `cargo test`.

Para a verificação completa com compilador e EVM:

```sh
npm ci --prefix tools/solidity
npm test --prefix tools/solidity
```

O `package-lock.json` fixa `solc` 0.8.20, `ethers` e `ganache`; dependências Node
são apenas ferramentas de teste e não participam do compilador Rust. O script
compila todos os exemplos válidos, executa o contador e a entrega, verifica
panics e erros de autorização/estado/transferência e tenta reentrar nas entradas
públicas durante uma transferência. Não usa RPC externo, sockets, contas reais
nem uma blockchain pública. Em versões recentes de Node, Ganache pode avisar
que usará sua implementação JavaScript de µWS; isso não significa falha dos testes.

Para executar explicitamente o teste Rust opcional usando o pacote já instalado:

```sh
SOLC_JS="$PWD/tools/solidity/node_modules/solc" cargo test --locked --test backend_solidity generated_examples_compile_with_solc_0820 -- --ignored
```

### Respostas que não devem ser confundidas na apresentação

- **Pest:** gerador do parser a partir de `grammar.pest`; o parser gerado
  recebe o código e devolve pares sintáticos ou erro; nosso código monta a AST.
- **Sintaxe correta:** texto segue a gramática; não garante que nomes/tipos
  estejam corretos.
- **Semântica correta:** nomes, escopos, tipos, chamadas, retornos e políticas
  conferidos; não significa que uma condição será verdadeira em execução.
- **IR válida:** estrutura e metadados obedecem ao estágio declarado.
- **Solidity gerado:** texto produzido pelo backend; `solc` é outro compilador,
  exercitado separadamente nos testes.
- **Estado persistente:** dados globais e estado atual do ciclo de vida no
  contrato implantado; não é o JSON da AST nem a tabela de símbolos do compilador.
- **Interpretador:** a CLI não tem; o script de testes executa o Solidity
  compilado numa EVM simulada.
- **Segurança:** os passes garantem regras explícitas do subconjunto modelado;
  não são uma prova geral de segurança de qualquer contrato EVM.

## 7. Limites da versão entregue

Não há arrays, mapas, structs de usuário, herança, eventos, interfaces,
sobrecarga, parâmetros de construtor, tipos assinados, funções de aplicação
pagáveis ou imports de arquivos separados. Comparação direta de texto é
rejeitada. Chamadas com escrita/interação só são comandos isolados. O enum de
estados pode ter no máximo 256 membros no destino Solidity.

A análise de alcance e de laços é conservadora; não resolve valores de todas
as condições, término de laços, custo de gás ou restrições de tamanho/stack de
programas arbitrariamente grandes. Casos não modelados não devem ser anunciados
como provados. A compilação real dos exemplos e os testes EVM dão evidência para
os casos cobertos, não para todos os programas imagináveis.

Documentos das etapas anteriores e `src/beckend/backend.txt` são registros
históricos; esse `.txt` não é módulo Rust nem participa da compilação. O módulo
executável novo é `src/backend/`. O relatório do handoff é preservado como origem
das perguntas, com indicação das decisões implementadas.


## 8. Evidência da versão validada

A verificação final executou 70 testes Rust com sucesso, sem falhas, e deixou
um teste de solc opcional ignorado na execução padrão; esse teste também foi
executado separadamente e passou. A ferramenta Solidity/EVM passou em 47
verificações, incluindo a compilação dos seis exemplos válidos. O exemplo
completo deste guia também gerou Solidity compilável em solc 0.8.20.

O inventário a seguir cobre as 123 funções/métodos escritos à mão em `src/`,
as 80 funções/métodos dos testes Rust e as sete funções nomeadas JavaScript,
além dos contratos auxiliares usados para testar falhas. Código gerado por
`derive`, pelo Pest e dependências externas é explicado pela sua interface,
sem tratá-lo como implementação escrita pelo grupo.


## Apêndice A — Todas as funções do front-end e as estruturas da linguagem

Este guia acompanha `src/grammar.pest`, `src/ast.rs`, `src/lib.rs`,
`src/symbol_table.rs` e `src/verify.rs`: leia nesta ordem para entender como um
texto vira uma estrutura que o compilador consegue analisar. O inventário inclui
funções privadas, métodos auxiliares e os pontos em que erros são produzidos.

### 1. O que entra, o que sai e o que é executado

A entrada é uma string com o conteúdo de um arquivo `.contrato`. A extensão é
uma convenção: o parser recebe texto, não um nome de arquivo. A leitura do disco
fica na CLI; `parse` é uma função da biblioteca e também pode ser chamada por
testes ou por outro programa Rust.

```text
texto do arquivo
  -> LanguageParser::parse(Rule::program, texto)
  -> pares sintáticos do Pest
  -> parse_library / parse_contract
  -> parse_function / parse_param / parse_block / parse_stmt / expression
  -> Program (AST)
  -> verify_program
     -> registro de módulos e assinaturas
     -> verify_library / verify_contract
     -> verify_function
     -> check_block / check_stmt
     -> check_expr_as / check_expr / check_call
  -> sucesso semântico ou lista de SemanticError
```

**Analisar não significa executar o contrato.** Ao verificar `saldo = saldo + 1`,
o compilador confere que `saldo` existe e é numérico; ele não altera um saldo de
uma conta nem executa essa soma como uma transação. Do mesmo modo, verificar uma
chamada recursiva não executa a recursão.

`parse` só garante a estrutura sintática. A existência de um nome, a validade de
um import e o tipo de uma operação são responsabilidades de `verify_program`.
A AST guarda o programa escrito; o verificador consulta a AST e não a transforma
em valores calculados.

### 2. Como escrever a linguagem reconhecida pelo front-end

```text
biblioteca Matematica {
  funcao dobro(n: numero) -> numero {
    retornar n * 2;
  }
}

contrato Contador {
  importar Matematica;
  variavel total: numero = 0;

  funcao incrementar(passo: numero) {
    exigir passo > 0;
    variavel dobro: numero = Matematica.dobro(passo);
    total = total + dobro;
  }

  funcao consultar() -> numero {
    retornar total;
  }
}
```

Neste exemplo, `passo` é um **parâmetro da função da linguagem**; não é um
argumento da linha de comando do compilador. O compilador verifica a declaração
`incrementar(passo: numero)`, mas sua CLI não é um console que chama
`incrementar(3)`.

#### Módulos, declarações e comandos

| Construção | Sintaxe e significado |
|---|---|
| Programa | Sequência de bibliotecas e contratos; a gramática permite zero ou mais módulos. |
| Biblioteca | `biblioteca Nome { funcao ... }`; reúne funções e não declara variáveis de estado. |
| Contrato | `contrato Nome { ... }`; reúne imports, estados opcionais, regras de transição, variáveis de estado e funções. |
| Estados | `estados { Aberto; Encerrado; }`; o primeiro é o inicial. |
| Regra de transição | `regra Aceito de Entregue por cliente;`; toda mudança para `Aceito` exige origem `Entregue` e autorização de `cliente`. |
| Import | `importar Matematica;`; referencia uma biblioteca declarada no mesmo programa, sem carregar arquivo externo. |
| Variável de estado | `variavel saldo: numero = 100;`; fica no nível do contrato. |
| Função | `funcao nome(p: numero, destino: endereco) -> numero { ... }`; lista de parâmetros e tipo de retorno são opcionais. |
| Guarda de estado | `funcao sacar() quando Aberto { ... }`; a função exige o estado declarado. |
| Autorização | `funcao aceitar() quando Entregue somente cliente { ... }`; `cliente` precisa ser variável de estado do tipo `endereco`. |
| Mudança de estado | `mudar para Encerrado;`; o destino precisa existir e respeitar suas regras globais. |
| Variável local | `variavel auxiliar: numero = 1;`; pertence ao bloco em que aparece. |
| Atribuição | `saldo = saldo + auxiliar;`; modifica uma variável já visível. |
| Condicional | `se condicao { ... } senao { ... }`; `senao` é opcional e os blocos podem se aninhar. |
| Laço | `enquanto condicao { ... }`; sua condição deve ser lógica. |
| Verificação | `exigir condicao;`; sua condição também deve ser lógica. |
| Transferência | `transferir valor para destino;`; exige valor numérico e destino do tipo endereço. |
| Retorno | `retornar valor;` ou `retornar;`, conforme a assinatura da função. |
| Chamada local | `dobro(2)`; busca a função no módulo atual. |
| Chamada qualificada | `Matematica.dobro(2)`; só pode referenciar biblioteca importada pelo contrato. |
| Chamada como comando | `registrar();`; o resultado pode ser descartado. Uma expressão qualquer, como `1 + 2;`, é rejeitada semanticamente. |

Dentro de um contrato, a ordem é imports, seção opcional `estados`, regras de
transição, variáveis de estado e funções. Na assinatura da função, o tipo de
retorno, se existir, vem antes de `quando`, que vem antes de `somente`. Bibliotecas e contratos podem aparecer
em qualquer ordem no arquivo. Uma função pode chamar outra declarada mais
adiante porque as assinaturas são coletadas antes de verificar os corpos.

#### Tipos, literais e nomes

- `numero`: literais decimais inteiros, armazenados na AST como `String`; o
  verificador limita literais ao intervalo de `uint256`.
- `texto`: aspas duplas, Unicode e os escapes `\"`, `\\`, `\n`, `\r` e `\t`.
- `logico`: `verdadeiro` e `falso`.
- `endereco`: um literal de texto pode ser aceito neste contexto se começar por
  `0x` e tiver exatamente 40 dígitos hexadecimais depois do prefixo.

A sintaxe do literal numérico é `0` ou um dígito de `1` a `9` seguido de dígitos:
`01` e `1.5` não são números válidos. O sinal `-` é um operador unário separado,
não parte do literal numérico; a gramática reconhece essa operação, mas a
semântica a rejeita porque `numero` representa `uint256`, sem negativos.

Nomes começam com letra ASCII ou `_`, e continuam com letras ASCII, dígitos ou
`_`. Maiúsculas e minúsculas são diferentes. Palavras reservadas completas não
podem ser identificadores; seus prefixos podem fazer parte de um nome, como
`contratoExtra`. Comentários começam por `#` fora de textos e vão até o fim da
linha. Espaços, tabulações e quebras de linha são ignorados entre tokens; a
indentação serve para legibilidade e não define blocos. Os blocos usam `{}` e
comandos simples terminam em `;`.

#### Precedência de expressões

A gramática implementa uma camada para cada prioridade; não depende de uma
tabela de precedência criada em tempo de execução.

| Prioridade, da menor para a maior | Regras do Pest | Operadores |
|---|---|---|
| 1 | `logic_or` | `ou` |
| 2 | `logic_and` | `e` |
| 3 | `equality` | `==`, `!=` |
| 4 | `comparison` | `<`, `<=`, `>`, `>=` |
| 5 | `term` | `+`, `-` binários |
| 6 | `factor` | `*`, `/` |
| 7 | `unary` | `-`, `nao` unários |
| 8 | `primary`, `call` | Literais, nomes, chamadas e expressões entre parênteses |

Assim, `1 + 2 * 3` vira uma soma cujo lado direito é uma multiplicação, e
`(1 + 2) * 3` coloca a multiplicação na raiz. Operações binárias do mesmo nível
são construídas da esquerda para a direita: `a - b - c` vira `(a - b) - c`.
Operadores unários são recursivos: `nao nao ativo` aplica duas negações.

A gramática reconhece sequências como `1 < 2 < 3`, mas a tipagem rejeita o
resultado: a primeira comparação produz lógico e a segunda exige números.

### 3. Como o Pest foi integrado

`Cargo.toml` inclui `pest` e `pest_derive`. Em `src/lib.rs`, a combinação
`#[derive(Parser)]`, `#[grammar = "grammar.pest"]` e `struct LanguageParser`
faz a macro gerar o parser e o enum `Rule` durante a compilação do projeto.
Depois, em tempo de execução, `LanguageParser::parse` recebe a regra inicial e
o texto a analisar.

Um `Pair<Rule>` é um trecho reconhecido, com sua regra, seu texto, sua posição
e seus filhos. Por exemplo, o par `function` tem filhos correspondentes ao nome,
aos parâmetros, ao retorno e ao corpo. Nosso código percorre esses pares para
criar os tipos de `ast.rs`.

| Notação em `grammar.pest` | Leitura |
|---|---|
| `a ~ b` | Reconhecer `a` e depois `b`. |
| `a \| b` | Escolha ordenada: tentar `a` antes de `b`. |
| `?`, `*`, `+` | Opcional, zero ou mais e uma ou mais ocorrências. |
| `!x` | Verificar que `x` não começa nesta posição, sem consumir caracteres. |
| `{ ... }` | Regra que aparece na árvore de pares. |
| `_{ ... }` | Regra silenciosa: seus filhos aparecem, mas não cria um par próprio. |
| `@{ ... }` | Regra atômica: não insere o tratamento automático de espaços no interior do token. |
| `SOI`, `EOI` | Início e fim da entrada; impedem aceitar somente um prefixo do arquivo. |

A ordem importa: `call` vem antes de `identifier` para reconhecer `f(...)`, e
`assign_stmt` vem antes de `expr_stmt` para reconhecer `x = ...;`. Tokens mais
longos, como `<=`, vêm antes de `<`. Os testes de fronteira `!ident_char`
impedem que `numeroExtra` seja confundido com o tipo `numero` seguido de texto.

### 4. Estruturas de `src/ast.rs`

Este arquivo não contém funções escritas à mão. Ele define os dados compartilhados
pelo parser e pelo verificador. Os `derive` geram implementações de traits,
como serialização JSON, desserialização, clonagem e comparação para os testes.

| Tipo ou constante | O que guarda e por que existe |
|---|---|
| `VERSAO_AST` | Versão pública do formato; vale `3` e é comparada por `verify_program`. |
| `Span` | `inicio` e `fim` em bytes UTF-8, com fim exclusivo, e `linha`/`coluna` começando em 1 para diagnósticos. |
| `Program` | Raiz do arquivo: versão, bibliotecas, contratos e origem. |
| `Library` | Nome, funções e origem de uma biblioteca. |
| `Contract` | Nome, imports, estados, regras de transição, variáveis de estado, funções e origem de um contrato. |
| `State` | Nome e origem de um estado; a ordem de declaração determina o estado inicial. |
| `RegraDeTransicao` | Estado de destino protegido, estado de origem exigido, nome da variável de autorização e origem da regra. |
| `Type` | `Numero`, `Texto`, `Logico` ou `Endereco`; tipo declarado pelo autor. |
| `Variable` | Nome, tipo declarado, expressão inicial e origem de variável de estado. |
| `Param` | Nome, tipo e origem de um parâmetro. |
| `Function` | Nome, parâmetros, retorno opcional, estado exigido (`quando`), autorização (`somente`), corpo e origem. |
| `Stmt` | Um comando com seu `StmtKind` e sua origem. |
| `StmtKind` | As formas de comando: declaração local, atribuição, `se`, `enquanto`, `exigir`, transferência, mudança de estado, retorno e chamada como comando. |
| `Expr` | Uma expressão com seu `ExprKind` e sua origem. |
| `ExprKind` | Literal, identificador, operação unária/binária ou chamada com módulo opcional e argumentos. |
| `UnaryOp` | Negação numérica (`Neg`) e negação lógica (`Nao`). |
| `BinaryOp` | Soma, subtração, multiplicação, divisão, igualdades, comparações de ordem e conectivos lógicos. |

`Box<Expr>` permite que uma expressão contenha outras expressões sem tornar o
tamanho do tipo infinito. `Vec<Stmt>` guarda uma sequência de comandos na ordem
escrita. `Option<Type>` distingue função sem retorno declarado de função com
retorno declarado; `Option<Expr>` distingue `retornar;` de `retornar valor;`. Os campos adicionais
de estado/autorização usam `#[serde(default)]` para permitir desserializar uma
AST v3 que omita esses metadados opcionais.

A AST preserva números como texto porque um literal pode ultrapassar os tipos
inteiros nativos do Rust; a validação do limite é uma etapa separada. Os textos
já ficam sem as aspas e com escapes decodificados. Um endereço literal ainda é
um `ExprKind::Texto`: é o contexto semântico que diz se ele representa endereço.

### 5. Todas as funções de `src/lib.rs`

#### Funções auxiliares e conversão de expressões

| Função | Entrada → saída | Chamadas internas, condições e comportamento |
|---|---|---|
| `is_keyword` | `Rule` → `bool` | Usa `matches!` para identificar as regras `kw_*`; permite descartar palavras-chave ao percorrer os filhos sem descartar nomes, tipos e expressões. |
| `span` | Referência a um `Pair` e tamanho original → `Span` | Obtém `as_span`, `start_pos().line_col()`, início e fim; limita offsets ao tamanho original para não produzir intervalos além do texto. |
| `kind` | Par de tipo → `Type` | Converte exatamente `numero`, `texto`, `logico` e `endereco`; outro valor é `unreachable!`, pois o Pest já restringiu o token. |
| `binary_op` | Par de operador → `BinaryOp` | Traduz cada símbolo e as palavras `e`/`ou` para seu enum; não verifica os tipos dos operandos. |
| `expression` | Par de expressão e tamanho original → `Expr` | Chama a si mesma para filhos, `span` e `binary_op`; constrói literais, referências, chamadas e operações respeitando a estrutura já definida pela gramática. |

`expression` tem quatro grupos de decisões:

1. Para as camadas `expr`, `logic_or`, `logic_and`, `equality`, `comparison`,
   `term` e `factor`, começa pelo primeiro operando e consome pares
   operador/operando em um `while`; a cada iteração monta um nó `Binaria` cujo
   lado esquerdo é o nó já construído.
2. Para `unary`, verifica se o primeiro filho é `op_unary`; se for, cria
   `Unaria`, e, caso contrário, delega ao filho primário e ajusta sua origem.
3. Para `call`, coleta um ou dois identificadores: um é chamada local; dois são
   módulo e função; os argumentos são convertidos recursivamente.
4. Para número, lógico, nome ou texto, cria o literal/referência correspondente;
   o texto usa `serde_json::from_str` para decodificar os escapes permitidos.

#### Construção de parâmetros, comandos e módulos

| Função | Entrada → saída | Chamadas internas, condições e comportamento |
|---|---|---|
| `parse_param` | Par `param` e tamanho → `Param` | Usa `span`, pega nome e tipo e chama `kind`; não registra o parâmetro na tabela de símbolos. |
| `parse_block` | Par `block` e tamanho → `Vec<Stmt>` | Converte cada filho com `parse_stmt`, preservando a ordem; bloco vazio produz vetor vazio. |
| `parse_stmt` | Par de comando e tamanho → `Stmt` | Obtém `span`, escolhe a variante pela regra e usa `expression` para expressões e `parse_block` para blocos internos; remove palavras-chave com `is_keyword`. |
| `parse_function` | Par `function` e tamanho → `Function` | Lê o nome e despacha filhos: `param_list` chama `parse_param`, `kind` define retorno, `guard` define `quando`, `authorization` define `somente` e `block` chama `parse_block`; campos opcionais começam vazios. |
| `parse_library` | Par `library` e tamanho → `Library` | Descarta a palavra-chave, lê o nome e converte as funções com `parse_function`. |
| `parse_contract` | Par `contract` e tamanho → `Contract` | Separa imports, estados, regras de transição, variáveis e funções; monta `State`/`RegraDeTransicao` pelos identificadores reconhecidos; variáveis usam `kind` e `expression`; funções usam `parse_function`. |
| `parse` | `&str` → `Result<Program, String>` | Chama o parser gerado com `Rule::program`, transforma erro do Pest em `Erro de sintaxe`, separa bibliotecas/contratos e monta `Program` com `VERSAO_AST`; não chama `verify_program`. |

Em `parse_stmt`, `if_stmt` produz condição, bloco `entao` e `senao` opcional;
`while_stmt` produz condição e corpo; `return_stmt` guarda expressão opcional;
`transition_stmt` cria `StmtKind::MudarEstado` com o nome do estado;
`expr_stmt` aceita sintaticamente uma expressão, cuja restrição a chamada só
será aplicada pelo verificador. Atribuição guarda um nome de destino e uma
expressão, sem executar a atribuição.

Os `expect` e `unreachable!` dessas funções expressam invariantes da árvore
produzida pela gramática: um parâmetro reconhecido precisa ter nome e tipo, por
exemplo. Um erro de sintaxe do usuário deve ser devolvido pelo Pest antes desta
conversão. Quebrar essas invariantes alterando a gramática sem adaptar os
construtores seria um defeito do compilador.

### 6. Todas as funções de `src/symbol_table.rs`

A tabela é uma **pilha de mapas**: cada mapa associa um nome a um `Symbol` com
seu `Type`. O primeiro mapa é o escopo raiz; o último é o bloco mais interno.
Ela guarda tipos, não os valores numéricos atuais das variáveis.

`FunctionSignatures` é uma tabela separada que associa `Modulo.funcao` a um
`FunctionSig` com tipos dos parâmetros e retorno opcional; funções não são
inseridas como variáveis.

| Método ou função | Entrada → saída | Regras e chamadas |
|---|---|---|
| `SymbolTable::default` | Nenhuma → tabela | Cria `scopes` com um mapa vazio; garante a existência permanente da raiz. |
| `SymbolTable::new` | Nenhuma → tabela | Delega a `Self::default()`. |
| `SymbolTable::push_scope` | `&mut self` → `()` | Empilha mapa vazio para um novo escopo léxico. |
| `SymbolTable::pop_scope` | `&mut self` → `bool` | Retorna `false` e preserva a tabela se só existe a raiz; caso contrário remove o último mapa e retorna `true`. |
| `SymbolTable::insert` | Nome e tipo → `Result<(), SymbolError>` | Insere somente no mapa atual; duplicidade nesse mesmo mapa é erro; permite sombrear nome de mapa externo. |
| `SymbolTable::lookup` | Nome → `Option<&Symbol>` | Percorre os mapas em ordem inversa e devolve a primeira declaração encontrada; nome interno vence o externo. |
| `SymbolTable::lookup_type` | Nome → `Option<&Type>` | Chama `lookup` e extrai `symbol.tipo`; `None` significa nome não visível/declarado. |
| `SymbolTable::contains_in_current_scope` | Nome → `bool` | Consulta apenas o último mapa; é diferente de perguntar se o nome existe em qualquer escopo. |
| `SymbolTable::is_global` | Nome → `bool` | Localiza a declaração visível mais próxima e retorna `true` somente se ela estiver no mapa raiz; distingue escrita persistente de local com o mesmo nome. |
| `SymbolTable::scope_depth` | `&self` → `usize` | Devolve a quantidade de mapas ativos, incluindo a raiz; útil para testes e diagnóstico. |
| `function_key` | Nome de módulo e função → `String` | Forma a chave `Modulo.funcao`, evitando confundir funções homônimas de módulos diferentes. |

Exemplo: a raiz registra `saldo: numero`; um bloco interno pode registrar
`saldo: logico`; `lookup_type("saldo")` retorna lógico enquanto esse bloco
estiver aberto e volta a retornar número depois do `pop_scope`.

O verificador clona a tabela de variáveis do módulo ao entrar em cada função:
um parâmetro/local de uma função não vaza para outra. Os parâmetros e o corpo
principal compartilham um escopo: uma declaração local nesse corpo não pode
repetir o nome de um parâmetro; pode haver sombreamento em blocos internos. Os blocos de `se`,
`senao` e `enquanto` têm escopos separados. Inicializadores locais são
verificados antes de inserir a nova variável: o nome não passa a existir por
causa da própria declaração antes de seu inicializador ser analisado.

### 7. Todas as funções de `src/verify.rs`

#### Preparação e análise de módulos

| Função ou método | Entrada → saída | Chamadas e decisões |
|---|---|---|
| `SemanticError::new` | `&Span` e mensagem → erro | Clona a origem e converte a mensagem para `String`; conserva a posição que a CLI mostrará. |
| `SemanticError::fmt` | Erro e formatador → `fmt::Result` | Implementa `Display`, imprimindo `linha:coluna: mensagem`. |
| `verify_program` | `&Program` → `Result<(), Vec<SemanticError>>` | Compara versão, chama `register_module`, `collect_function_signatures`, `verify_library` e `verify_contract`; devolve todos os erros acumulados, ou `Ok(())`. |
| `register_module` | Nome, origem e conjuntos de trabalho → `()` | Rejeita nome vazio e nome de módulo repetido; bibliotecas e contratos compartilham esse espaço de nomes. |
| `collect_function_signatures` | Bibliotecas, contratos e lista de erros → `FunctionSignatures` | Percorre funções de todos os módulos antes dos corpos; rejeita nomes vazios/duplicados no mesmo módulo e registra chave, parâmetros e retorno. |
| `verify_library` | Biblioteca, assinaturas e erros → `()` | Cria contexto de biblioteca sem variáveis de estado e sem imports; chama `verify_function` para cada função. |
| `verify_contract` | Contrato, nomes das bibliotecas, assinaturas e erros → `()` | Verifica imports, declarações e inicializadores em ordem, estados e regras globais; rejeita duplicidade, colisões, chamadas em inicializadores, chamador não endereço e destino protegido inicial; chama `verify_function`. |
| `verify_function` | Função, símbolos do módulo, contexto e erros → `()` | Verifica `quando`/`somente`, rejeita essas guardas em bibliotecas, clona símbolos, abre escopo e insere parâmetros; chama `check_block` sem novo escopo no corpo e exige `block_returns` em função com retorno declarado. |

`ModuleContext` transporta o nome e a espécie do módulo, bibliotecas conhecidas,
imports permitidos assinaturas coletadas, estados e políticas de transição. `ModuleKind` distingue biblioteca
de contrato. Essas estruturas evitam que cada expressão precise reconstruir o
contexto.

O registro antecipado de assinaturas permite chamadas para funções declaradas
mais adiante e chamadas recursivas. Ele não resolve imports entre arquivos e
não executa as funções para descobrir tipos. Em variáveis de estado, cada
inicializador é verificado antes de registrar a própria variável: ele só pode
ler variáveis anteriores e não pode chamar funções, impedindo referências
futuras, auto referência e ciclos na inicialização.

#### Regras adicionais de estados e autorização

`verify_contract` confere separadamente a estrutura das políticas:

1. Não pode haver dois estados com o mesmo nome.
2. Cada regra precisa mencionar origem e destino declarados.
3. O chamador precisa ser uma variável de estado do tipo `endereco`.
4. Um destino não pode ter duas regras globais diferentes.
5. Um destino protegido por regra não pode ser o estado inicial, pois isso
   permitiria começar nesse estado sem satisfazer a transição exigida.

`verify_function` confere os metadados da função antes dos parâmetros e do corpo:
`quando` precisa nomear estado existente e `somente` precisa referenciar uma
variável de estado do tipo endereço, sem depender de parâmetros ou locais com
mesmo nome. Biblioteca não possui esses metadados de contrato.

`check_stmt` aplica a regra global a cada `MudarEstado`, inclusive dentro de
`se` ou `enquanto`: a assinatura da função precisa ter a origem e o chamador
exigidos. Uma atribuição ao endereço global usado como chamador de uma política
é proibida; o método `is_global` evita confundir essa escrita com uma variável
local de mesmo nome. A existência dos estados é verificada aqui; a análise de
alcançabilidade e as garantias da IR pertencem ao middle-end.

#### Como se verifica retorno em todos os caminhos

`statement_returns` considera que `Retornar` encerra o fluxo; um `Se` somente
encerra o fluxo se possuir `senao` e ambos os blocos encerram seus caminhos.
`block_returns` procura uma instrução que produza essa garantia. Um retorno
apenas no bloco `se` não basta; pode haver um retorno posterior atendendo o
caminho que continuou. Um retorno dentro de `enquanto` não basta porque o laço
pode executar zero vezes. A análise é conservadora e não avalia constantes para
provar que um laço é infinito.

Durante `check_block`, a flag `terminated` fica verdadeira após uma instrução
que retorna em todos os caminhos; cada comando seguinte recebe diagnóstico de
código inalcançável. Mesmo assim, a função continua analisando seu tipo para
apresentar outros erros úteis. Em função com retorno declarado,
`verify_function` usa `block_returns` para rejeitar qualquer caminho sem retorno.

#### Blocos e comandos

| Função | Entrada → saída | Chamadas e decisões |
|---|---|---|
| `check_block` | Comandos, símbolos mutáveis, função, contexto, opção de escopo e erros → `()` | Abre escopo se solicitado, verifica cada comando com `check_stmt`, marca término usando `statement_returns`, acusa comandos posteriores inalcançáveis e fecha o escopo; continua tipando mesmo após erro. |
| `contains_call` | `&Expr` → `bool` | Percorre unárias/binárias recursivamente e detecta qualquer chamada; usado para proibir chamadas em inicializadores de estado. |
| `statement_returns` | `&Stmt` → `bool` | Retorno explícito termina o fluxo; um `Se` termina somente se possui `senao` e os dois blocos terminam segundo `block_returns`; laço não garante retorno. |
| `block_returns` | `&[Stmt]` → `bool` | Retorna se alguma instrução encerra todos os caminhos que chegam a ela; chama `statement_returns`. |
| `check_stmt` | Comando, símbolos, função, contexto e erros → `Result<(), SemanticError>` | Seleciona a regra pelo `StmtKind`; usa `check_expr_as`, a tabela e `check_block`; erros simples são devolvidos e erros de blocos internos podem ser acumulados diretamente. |

| Comando em `check_stmt` | O que é verificado |
|---|---|
| `VarLocal` | Primeiro `check_expr_as` garante o tipo do inicializador; depois `insert` registra a variável e rejeita duplicidade no escopo atual. |
| `Atribuir` | Se o destino global é o chamador de uma regra, rejeita sua alteração; depois `lookup` deve encontrar o destino e seu tipo vira o esperado para `check_expr_as`; nome ausente é erro de resolução. |
| `Se` | A condição deve ser lógica; `entao` e `senao`, quando existe, são verificados em escopos separados; um erro na condição não impede analisar os blocos. |
| `Enquanto` | A condição deve ser lógica e o corpo é verificado em escopo interno; não simula iterações nem prova terminação. |
| `Exigir` | A condição deve ser do tipo `Logico`; não é necessário saber se ela será verdadeira em execução. |
| `Transferir` | Biblioteca não pode transferir; em contrato o valor deve ser `Numero` e o destino `Endereco`; esta função faz tipagem, sem transferir fundos nem conferir saldo real. |
| `MudarEstado` | O destino precisa existir; para cada regra desse destino, a função precisa declarar `quando` com a origem exigida e `somente` com o chamador exigido, inclusive em comandos aninhados. |
| `Retornar` | Com tipo de retorno exige valor compatível; sem tipo declarado permite somente retorno vazio; a origem do comando/expressão identifica a falha. |
| `ExprStmt` | Só permite `ExprKind::Chamada`; chama `check_call` e permite descartar seu eventual retorno. |

Quando `check_stmt` usa `?`, o primeiro erro daquela expressão/comando retorna
para `check_block`, que o registra e continua nos próximos comandos. Portanto,
"acumular erros" não significa que cada expressão produz todas as mensagens
possíveis: uma expressão malformada semanticamente pode interromper a análise
daquela expressão.

#### Expressões, contexto de tipo e chamadas

| Função | Entrada → saída | Chamadas e decisões |
|---|---|---|
| `check_expr_as` | Expressão, tipo esperado, símbolos e contexto → `Result<Type, SemanticError>` | Se espera endereço e recebe texto literal, valida seu formato e devolve `Endereco`; nos outros casos usa `check_expr` e exige igualdade com o tipo esperado, produzindo `type_mismatch` se necessário. |
| `check_expr` | Expressão, símbolos e contexto → `Result<Type, SemanticError>` | Infere/verifica recursivamente o tipo do nó; usa `fits_uint256`, `lookup_type`, `check_expr_as`, `require_type_pair` e `check_call`. |
| `check_call` | Nó de chamada, símbolos e contexto → `Result<Option<Type>, SemanticError>` | Resolve módulo/função, consulta assinatura, compara quantidade de argumentos e chama `check_expr_as` para cada argumento; devolve retorno da assinatura ou `None`. |

As regras de `check_expr` são:

| Expressão | Tipo e restrições |
|---|---|
| `Numero` | `Numero`, se o literal cabe no limite máximo de `uint256`. |
| `Texto` | `Texto`; só recebe interpretação de endereço quando o contexto espera `Endereco`. |
| `Logico` | `Logico`. |
| `Identificador` | Tipo encontrado por `lookup_type`; nome ausente é erro. |
| Unária `-` | Rejeitada semanticamente: `numero` é não negativo (`uint256`). |
| Unária `nao` | Operando `Logico`, resultado `Logico`. |
| `+`, `-`, `*`, `/` | Ambos operandos `Numero`, resultado `Numero`; não fazem concatenação de texto. |
| `e`, `ou` | Ambos operandos `Logico`, resultado `Logico`. |
| `<`, `<=`, `>`, `>=` | Ambos operandos `Numero`, resultado `Logico`. |
| `==`, `!=` | Tipos iguais, com interpretação contextual de literal de endereço; comparação direta entre textos é rejeitada para o destino Solidity; resultado `Logico`. |
| Chamada como expressão | `check_call` precisa devolver `Some(tipo)`; função sem retorno não pode fornecer valor a outra expressão. |

`check_expr_as` não faz conversão geral entre tipos: uma variável `texto` com
conteúdo parecido com endereço continua sendo texto e não pode ser atribuída a
uma variável `endereco`. A exceção trata o **literal** de texto no contexto de
endereço. `destino == "0x..."` e `"0x..." == destino` recebem esse mesmo
tratamento; duas variáveis texto não se tornam endereços pela aparência.

Em `check_call`, chamada sem qualificador usa o módulo atual; chamada com
qualificador só é permitida em contrato para biblioteca conhecida e importada.
Depois verifica existência da função, aridade e cada tipo de argumento, nessa
ordem. Importar uma biblioteca não coloca suas funções no espaço de chamadas
locais: continua sendo necessário `Biblioteca.funcao(...)`.

#### Auxiliares de diagnóstico e domínio de literais

| Função | Entrada → saída | Regra |
|---|---|---|
| `require_type_pair` | Origem, tipo esperado e dois tipos reais → `Result<(), SemanticError>` | Rejeita se qualquer lado divergir do tipo exigido pelo operador; usa `type_name` na mensagem. |
| `type_mismatch` | Origem, tipo esperado e real → `SemanticError` | Monta a mensagem `tipo incompatível: esperado ..., recebido ...`. |
| `type_name` | `&Type` → `&'static str` | Converte o enum para `numero`, `texto`, `logico` ou `endereco` em português. |
| `fits_uint256` | Literal decimal textual → `bool` | Rejeita texto vazio, não decimal ou com zeros à esquerda; normaliza a representação de zero para comparar magnitude, normaliza zero e compara comprimento com o máximo; se comprimentos forem iguais usa comparação lexicográfica, sem converter para inteiro Rust. |
| `is_address_literal` | `&str` → `bool` | Exige tamanho 42, prefixo `0x` e 40 caracteres ASCII hexadecimais; aceita letras `a`–`f` maiúsculas/minúsculas. |

O limite máximo é
`115792089237316195423570985008687907853269984665640564039457584007913129639935`
(`2^256 - 1`). Ter literais dentro desse limite não prova que operações futuras
não sofrerão overflow, underflow ou divisão por zero. Validar formato de endereço
não prova existência de conta, saldo, autorização, checksum ou sucesso de envio.

### 8. Um percurso concreto, com as decisões de cada função

Para o trecho `total = total + passo;` dentro de
`funcao incrementar(passo: numero)`, o caminho é:

1. `LanguageParser::parse` reconhece `assign_stmt`; a expressão do lado direito
   passa pelas camadas até `term`, que reconhece `+`.
2. `parse_contract` encontra a função e chama `parse_function`, que cria o
   parâmetro usando `parse_param` e o corpo usando `parse_block`.
3. `parse_block` chama `parse_stmt`, que cria `StmtKind::Atribuir` com destino
   `total` e chama `expression` para `total + passo`.
4. `expression` constrói `ExprKind::Binaria`, com dois filhos
   `Identificador`, operador `BinaryOp::Soma` e spans de origem.
5. `verify_program` registra assinaturas; `verify_contract` insere `total` na
   raiz; `verify_function` clona essa tabela e insere o parâmetro `passo`.
6. `check_block` chama `check_stmt`; o caso `Atribuir` faz `lookup("total")` e
   obtém `Numero` como tipo esperado.
7. `check_expr_as` chama `check_expr` para a soma; os filhos consultam
   `lookup_type("total")` e `lookup_type("passo")`, ambos numéricos.
8. `require_type_pair` aprova a soma; `check_expr` devolve `Numero` e
   `check_expr_as` confirma que ele coincide com o tipo do destino.
9. Nenhum valor foi calculado: a verificação confirma que a atribuição é
   semanticamente tipada.

Se `passo` não existir, a falha vem da resolução do identificador; se existir
como `texto`, a falha vem da regra numérica da soma; se o destino for texto e a
soma for válida, a falha será a incompatibilidade da atribuição.

### 9. Como os testes do front-end e da semântica funcionam

As funções marcadas `#[test]` são encontradas e executadas pelo Cargo. Uma
asserção falsa ou um `unwrap` sobre erro faz o teste falhar. `include_str!`
embute exemplos na compilação dos testes, e `replace` cria entradas alteradas
sem modificar o arquivo original do exemplo.

```sh
cargo test --locked --test frontend
cargo test --locked --test semantic
```

#### Funções de teste em `tests/frontend.rs`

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

#### Funções de `tests/semantic.rs`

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

### 10. Inventário de cobertura e limites desta referência

O inventário principal cobre **44 funções e métodos escritos à mão** nos
arquivos analisados: 12 em `lib.rs`, 11 em `symbol_table.rs` e 21 em
`verify.rs`; `ast.rs` define tipos/constantes e `grammar.pest` define regras.
A seção de testes explica o auxiliar `verify` e os 28 testes de
front-end/semântica da AST v3, incluindo as regressões desta revisão.

As funções geradas por Pest e Serde pertencem às dependências; o que o projeto
escreve é a gramática, os tipos e os pontos de integração descritos acima.
Consulte o guia do middle-end para a IR, os passes e as transformações posteriores.


## Apêndice B — Todas as funções da CLI, IR, passes, validador e backend

Este é o inventário das funções escritas à mão em `src/main.rs`, `src/middle/`
e `src/backend/`. A referência complementar do parser, AST e semântica está em
[referencia-frontend.md](referencia-frontend.md). Os nomes iguais em módulos
diferentes são apresentados com seu módulo ou tipo para distingui-los.

### 1. A CLI e suas duas funções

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

### 2. Visão do caminho de dados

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

### 3. Estruturas e funções de `middle/ir.rs`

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

### 4. Todas as funções de `middle/lower.rs`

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

### 5. Orquestração em `middle/mod.rs` e `passes/mod.rs`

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

### 6. Passes e validação: todas as funções

#### `passes/state_machine.rs`: estados e políticas globais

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

#### `passes/cei.rs`: efeitos transitivos e ordem dos comandos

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

#### `passes/reentrancy.rs`: abrangência da trava

| Função | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| `reentrancy::run` | IR e diagnósticos → IR | Usa `cei::resumos` para descobrir se alguma função do contrato interage, liga a trava nesse contrato, marca todas as funções de escrita como protegidas e usa `visitar` para emitir aviso de transferência literal zero. |

A presença de transferência por chamada indireta também ativa a trava. A
proteção não fica restrita à função que contém o comando de envio: outras
entradas de escrita do mesmo contrato também recebem proteção no backend. Um
aviso de envio de zero informa uma possível intenção errada, mas não interrompe
a análise.

#### `passes/errors.rs`: códigos e catálogo de erros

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

#### `middle/validate.rs`: reconstruir para não confiar em flags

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



### 7. Fronteira e funções do backend

O backend recebe somente IR; não lê o `.contrato` e não consulta a tabela de
símbolos do front-end. Ele gera um texto completo em memória e só o devolve
quando a emissão termina sem erros. Sua versão-alvo é fixa:
`pragma solidity 0.8.20;`, com cabeçalho SPDX MIT.

#### `backend/mod.rs`: validação, organização e emissão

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

#### A tradução de cada operação em `Emitter::instructions`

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

#### Como `expression` preserva o significado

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

#### Entrada pública, corpo interno e proteção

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

#### `backend/names.rs`: todos os nomes gerados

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

#### `backend/types.rs` e `backend/errors.rs`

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

### 8. O que a fonte gerada representa

Gerar `.sol` produz fonte Solidity, não ABI, bytecode ou implantação. Esses
resultados exigem uma execução separada do compilador Solidity e, para
transações, um ambiente EVM. Operações de `uint256` usam as verificações padrão
do Solidity 0.8.20 para overflow, underflow e divisão por zero; não há avaliação
antecipada de todos os valores possíveis pelo compilador da linguagem.


## Apêndice C — Todos os testes, helpers e ferramentas de validação

Este documento explica todas as funções dos testes Rust e os helpers JavaScript
da validação Solidity/EVM. O funcionamento dos algoritmos do compilador fica
nas referências de front-end e pipeline.
Para começar pela linguagem e pelos algoritmos, leia
[referencia-frontend.md](referencia-frontend.md).

### Como cada teste decide se o compilador está correto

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

### Suítes e funções


As funções marcadas `#[test]` são encontradas e executadas pelo Cargo. Uma
asserção falsa ou um `unwrap` sobre erro faz o teste falhar. `include_str!`
embute exemplos na compilação dos testes, e `replace` cria entradas alteradas
sem modificar o arquivo original do exemplo.

```sh
cargo test --locked --test frontend
cargo test --locked --test semantic
```

#### Funções de teste em `tests/frontend.rs`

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

#### Funções de `tests/semantic.rs`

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


### Roteiro para demonstrar um teste ao professor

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

### Como avaliar cobertura sem exagerar as conclusões

- Parser: a AST tem os nós certos, a precedência é correta e fontes malformados
  são rejeitados com posição.
- Semântica: nomes, escopos, operadores, imports, chamadas e retornos seguem as
  regras implementadas.
- CLI: falhas chegam ao stderr e não são apresentadas como AST bem-sucedida.
- Serialização: a estrutura da AST sobrevive à ida e volta por JSON.

Esses pontos não demonstram, por si, que um Solidity gerado compilou ou executou,
nem que todo contrato possível é seguro; essas propriedades exigem suas próprias
suítes e comandos de validação.

### Middle-end: `tests/middle.rs`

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

### Validação estrutural: `tests/ir.rs`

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

### Emissão: `tests/backend_solidity.rs`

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

### Interface real: `tests/cli.rs`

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

### Integração Solidity/EVM: `tools/solidity/validate.mjs`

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

#### Todas as funções JavaScript nomeadas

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

#### Cenários executados dentro de `main`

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

#### Contratos Solidity auxiliares embutidos no script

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

