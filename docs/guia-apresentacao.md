# Guia completo para executar e apresentar o Contrato Simples

Este guia descreve a implementação corrigida da branch
`revisao-v3-e-guia`, criada a partir de `v3_Reformulada` (`ee93367`),
incluindo as regras de entrega recuperadas da `main` (`93f24c8`). O README não
foi reescrito: este é o material atualizado de estudo e apresentação.

A linguagem atual **tem expressões, parâmetros, variáveis locais, bibliotecas,
condicionais e laços**. A discussão antiga sobre uma linguagem sem expressões
correspondia à AST v2. Agora o front-end produz **AST v3**, o middle-end produz
**IR v2**, e o backend gera **fonte Solidity 0.8.20**.

Os três modos da CLI compilam/analisam o arquivo; eles não executam suas funções
nem enviam transações. A execução de testes EVM, explicada adiante, ocorre numa
rede simulada em memória, com contas de teste.

<!-- LOCALIZACAO_EXATA_INICIO -->
## 0. Encontrar o trecho exato no Cursor

Para saber **onde a regra está no código**, use o [mapa completo de localização](mapa-codigo.md); ele também está incorporado no **Apêndice D**, ao final deste guia.

No Cursor, pressione **⌘P**, cole `arquivo:linha` e pressione Enter; os links nas tabelas abrem a mesma versão do código no GitHub. As tabelas de funções deste guia agora mostram também o endereço da definição.

| O professor pede para mostrar... | Cole em ⌘P | O que há nessa linha |
|---|---|---|
| Quem lê o arquivo | `src/main.rs:28` | `fs::read_to_string` |
| Onde o Pest recebe o texto | `src/lib.rs:455` | `LanguageParser::parse` |
| Onde se verifica se a variável existe | `src/verify.rs:457` | `symbols.lookup(destino)` |
| Onde se checa o tipo da atribuição | `src/verify.rs:464` | Chamada `check_expr_as` com o tipo da variável |
| Onde o tipo real é comparado com o esperado | `src/verify.rs:576` | `if &actual != expected` |
| Onde o estado de `quando` precisa existir | `src/verify.rs:332` | Busca do estado declarado |
| Onde `exigir` exige condição lógica | `src/verify.rs:488` | `check_expr_as(..., &Type::Logico, ...)` |
| Onde a ordem dos passes é definida | `src/middle/passes/mod.rs:13` | Constante `PIPELINE` |
| Onde o backend é chamado | `src/main.rs:57` | `backend::emit` |
| Onde o Solidity é impresso | `src/main.rs:69` | `println!("{output}")` |

O mapa diferencia **início da função**, **linha da verificação**, **origem no `.contrato`** e **linha Rust que escreve o Solidity**; são endereços diferentes. Para estudar apenas sua contribuição e sua evolução, abra o [guia da sua parte](guia-minha-parte.md).
<!-- LOCALIZACAO_EXATA_FIM -->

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
git clone --branch revisao-v3-e-guia --single-branch https://github.com/lucena564/compiladores.git compiladores-estudo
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
| [VERSAO_AST](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L3) · `src/ast.rs:3` | Versão pública do formato; vale `3` e é comparada por `verify_program`. |
| [Span](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L7) · `src/ast.rs:7` | `inicio` e `fim` em bytes UTF-8, com fim exclusivo, e `linha`/`coluna` começando em 1 para diagnósticos. |
| [Program](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L16) · `src/ast.rs:16` | Raiz do arquivo: versão, bibliotecas, contratos e origem. |
| [Library](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L25) · `src/ast.rs:25` | Nome, funções e origem de uma biblioteca. |
| [Contract](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L32) · `src/ast.rs:32` | Nome, imports, estados, regras de transição, variáveis de estado, funções e origem de um contrato. |
| [State](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L45) · `src/ast.rs:45` | Nome e origem de um estado; a ordem de declaração determina o estado inicial. |
| [RegraDeTransicao](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L51) · `src/ast.rs:51` | Estado de destino protegido, estado de origem exigido, nome da variável de autorização e origem da regra. |
| [Type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L60) · `src/ast.rs:60` | `Numero`, `Texto`, `Logico` ou `Endereco`; tipo declarado pelo autor. |
| [Variable](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L68) · `src/ast.rs:68` | Nome, tipo declarado, expressão inicial e origem de variável de estado. |
| [Param](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L76) · `src/ast.rs:76` | Nome, tipo e origem de um parâmetro. |
| [Function](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L83) · `src/ast.rs:83` | Nome, parâmetros, retorno opcional, estado exigido (`quando`), autorização (`somente`), corpo e origem. |
| [Stmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L97) · `src/ast.rs:97` | Um comando com seu `StmtKind` e sua origem. |
| [StmtKind](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L103) · `src/ast.rs:103` | As formas de comando: declaração local, atribuição, `se`, `enquanto`, `exigir`, transferência, mudança de estado, retorno e chamada como comando. |
| [Expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L141) · `src/ast.rs:141` | Uma expressão com seu `ExprKind` e sua origem. |
| [ExprKind](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L149) · `src/ast.rs:149` | Literal, identificador, operação unária/binária ou chamada com módulo opcional e argumentos. |
| [UnaryOp](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L172) · `src/ast.rs:172` | Negação numérica (`Neg`) e negação lógica (`Nao`). |
| [BinaryOp](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/ast.rs#L179) · `src/ast.rs:179` | Soma, subtração, multiplicação, divisão, igualdades, comparações de ordem e conectivos lógicos. |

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
| [is_keyword](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L18) · `src/lib.rs:18` | `Rule` → `bool` | Usa `matches!` para identificar as regras `kw_*`; permite descartar palavras-chave ao percorrer os filhos sem descartar nomes, tipos e expressões. |
| [span](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L43) · `src/lib.rs:43` | Referência a um `Pair` e tamanho original → `Span` | Obtém `as_span`, `start_pos().line_col()`, início e fim; limita offsets ao tamanho original para não produzir intervalos além do texto. |
| [kind](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L54) · `src/lib.rs:54` | Par de tipo → `Type` | Converte exatamente `numero`, `texto`, `logico` e `endereco`; outro valor é `unreachable!`, pois o Pest já restringiu o token. |
| [binary_op](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L64) · `src/lib.rs:64` | Par de operador → `BinaryOp` | Traduz cada símbolo e as palavras `e`/`ou` para seu enum; não verifica os tipos dos operandos. |
| [expression](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L82) · `src/lib.rs:82` | Par de expressão e tamanho original → `Expr` | Chama a si mesma para filhos, `span` e `binary_op`; constrói literais, referências, chamadas e operações respeitando a estrutura já definida pela gramática. |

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
| [parse_param](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L189) · `src/lib.rs:189` | Par `param` e tamanho → `Param` | Usa `span`, pega nome e tipo e chama `kind`; não registra o parâmetro na tabela de símbolos. |
| [parse_block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L203) · `src/lib.rs:203` | Par `block` e tamanho → `Vec<Stmt>` | Converte cada filho com `parse_stmt`, preservando a ordem; bloco vazio produz vetor vazio. |
| [parse_stmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L209) · `src/lib.rs:209` | Par de comando e tamanho → `Stmt` | Obtém `span`, escolhe a variante pela regra e usa `expression` para expressões e `parse_block` para blocos internos; remove palavras-chave com `is_keyword`. |
| [parse_function](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L302) · `src/lib.rs:302` | Par `function` e tamanho → `Function` | Lê o nome e despacha filhos: `param_list` chama `parse_param`, `kind` define retorno, `guard` define `quando`, `authorization` define `somente` e `block` chama `parse_block`; campos opcionais começam vazios. |
| [parse_library](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L349) · `src/lib.rs:349` | Par `library` e tamanho → `Library` | Descarta a palavra-chave, lê o nome e converte as funções com `parse_function`. |
| [parse_contract](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L367) · `src/lib.rs:367` | Par `contract` e tamanho → `Contract` | Separa imports, estados, regras de transição, variáveis e funções; monta `State`/`RegraDeTransicao` pelos identificadores reconhecidos; variáveis usam `kind` e `expression`; funções usam `parse_function`. |
| [parse](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/lib.rs#L454) · `src/lib.rs:454` | `&str` → `Result<Program, String>` | Chama o parser gerado com `Rule::program`, transforma erro do Pest em `Erro de sintaxe`, separa bibliotecas/contratos e monta `Program` com `VERSAO_AST`; não chama `verify_program`. |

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
| [SymbolTable::default](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L30) · `src/symbol_table.rs:30` | Nenhuma → tabela | Cria `scopes` com um mapa vazio; garante a existência permanente da raiz. |
| [SymbolTable::new](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L38) · `src/symbol_table.rs:38` | Nenhuma → tabela | Delega a `Self::default()`. |
| [SymbolTable::push_scope](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L42) · `src/symbol_table.rs:42` | `&mut self` → `()` | Empilha mapa vazio para um novo escopo léxico. |
| [SymbolTable::pop_scope](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L47) · `src/symbol_table.rs:47` | `&mut self` → `bool` | Retorna `false` e preserva a tabela se só existe a raiz; caso contrário remove o último mapa e retorna `true`. |
| [SymbolTable::insert](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L56) · `src/symbol_table.rs:56` | Nome e tipo → `Result<(), SymbolError>` | Insere somente no mapa atual; duplicidade nesse mesmo mapa é erro; permite sombrear nome de mapa externo. |
| [SymbolTable::lookup](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L71) · `src/symbol_table.rs:71` | Nome → `Option<&Symbol>` | Percorre os mapas em ordem inversa e devolve a primeira declaração encontrada; nome interno vence o externo. |
| [SymbolTable::lookup_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L75) · `src/symbol_table.rs:75` | Nome → `Option<&Type>` | Chama `lookup` e extrai `symbol.tipo`; `None` significa nome não visível/declarado. |
| [SymbolTable::contains_in_current_scope](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L79) · `src/symbol_table.rs:79` | Nome → `bool` | Consulta apenas o último mapa; é diferente de perguntar se o nome existe em qualquer escopo. |
| [SymbolTable::is_global](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L90) · `src/symbol_table.rs:90` | Nome → `bool` | Localiza a declaração visível mais próxima e retorna `true` somente se ela estiver no mapa raiz; distingue escrita persistente de local com o mesmo nome. |
| [SymbolTable::scope_depth](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L85) · `src/symbol_table.rs:85` | `&self` → `usize` | Devolve a quantidade de mapas ativos, incluindo a raiz; útil para testes e diagnóstico. |
| [function_key](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L100) · `src/symbol_table.rs:100` | Nome de módulo e função → `String` | Forma a chave `Modulo.funcao`, evitando confundir funções homônimas de módulos diferentes. |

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
| [SemanticError::new](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L24) · `src/verify.rs:24` | `&Span` e mensagem → erro | Clona a origem e converte a mensagem para `String`; conserva a posição que a CLI mostrará. |
| [SemanticError::fmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L33) · `src/verify.rs:33` | Erro e formatador → `fmt::Result` | Implementa `Display`, imprimindo `linha:coluna: mensagem`. |
| [verify_program](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L58) · `src/verify.rs:58` | `&Program` → `Result<(), Vec<SemanticError>>` | Compara versão, chama `register_module`, `collect_function_signatures`, `verify_library` e `verify_contract`; devolve todos os erros acumulados, ou `Ok(())`. |
| [register_module](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L111) · `src/verify.rs:111` | Nome, origem e conjuntos de trabalho → `()` | Rejeita nome vazio e nome de módulo repetido; bibliotecas e contratos compartilham esse espaço de nomes. |
| [collect_function_signatures](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L128) · `src/verify.rs:128` | Bibliotecas, contratos e lista de erros → `FunctionSignatures` | Percorre funções de todos os módulos antes dos corpos; rejeita nomes vazios/duplicados no mesmo módulo e registra chave, parâmetros e retorno. |
| [verify_library](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L177) · `src/verify.rs:177` | Biblioteca, assinaturas e erros → `()` | Cria contexto de biblioteca sem variáveis de estado e sem imports; chama `verify_function` para cada função. |
| [verify_contract](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L199) · `src/verify.rs:199` | Contrato, nomes das bibliotecas, assinaturas e erros → `()` | Verifica imports, declarações e inicializadores em ordem, estados e regras globais; rejeita duplicidade, colisões, chamadas em inicializadores, chamador não endereço e destino protegido inicial; chama `verify_function`. |
| [verify_function](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L317) · `src/verify.rs:317` | Função, símbolos do módulo, contexto e erros → `()` | Verifica `quando`/`somente`, rejeita essas guardas em bibliotecas, clona símbolos, abre escopo e insere parâmetros; chama `check_block` sem novo escopo no corpo e exige `block_returns` em função com retorno declarado. |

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
| [check_block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L402) · `src/verify.rs:402` | Comandos, símbolos mutáveis, função, contexto, opção de escopo e erros → `()` | Abre escopo se solicitado, verifica cada comando com `check_stmt`, marca término usando `statement_returns`, acusa comandos posteriores inalcançáveis e fecha o escopo; continua tipando mesmo após erro. |
| [contains_call](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L375) · `src/verify.rs:375` | `&Expr` → `bool` | Percorre unárias/binárias recursivamente e detecta qualquer chamada; usado para proibir chamadas em inicializadores de estado. |
| [statement_returns](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L386) · `src/verify.rs:386` | `&Stmt` → `bool` | Retorno explícito termina o fluxo; um `Se` termina somente se possui `senao` e os dois blocos terminam segundo `block_returns`; laço não garante retorno. |
| [block_returns](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L398) · `src/verify.rs:398` | `&[Stmt]` → `bool` | Retorna se alguma instrução encerra todos os caminhos que chegam a ela; chama `statement_returns`. |
| [check_stmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L431) · `src/verify.rs:431` | Comando, símbolos, função, contexto e erros → `Result<(), SemanticError>` | Seleciona a regra pelo `StmtKind`; usa `check_expr_as`, a tabela e `check_block`; erros simples são devolvidos e erros de blocos internos podem ser acumulados diretamente. |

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
| [check_expr_as](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L559) · `src/verify.rs:559` | Expressão, tipo esperado, símbolos e contexto → `Result<Type, SemanticError>` | Se espera endereço e recebe texto literal, valida seu formato e devolve `Endereco`; nos outros casos usa `check_expr` e exige igualdade com o tipo esperado, produzindo `type_mismatch` se necessário. |
| [check_expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L582) · `src/verify.rs:582` | Expressão, símbolos e contexto → `Result<Type, SemanticError>` | Infere/verifica recursivamente o tipo do nó; usa `fits_uint256`, `lookup_type`, `check_expr_as`, `require_type_pair` e `check_call`. |
| [check_call](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L682) · `src/verify.rs:682` | Nó de chamada, símbolos e contexto → `Result<Option<Type>, SemanticError>` | Resolve módulo/função, consulta assinatura, compara quantidade de argumentos e chama `check_expr_as` para cada argumento; devolve retorno da assinatura ou `None`. |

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
| [require_type_pair](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L737) · `src/verify.rs:737` | Origem, tipo esperado e dois tipos reais → `Result<(), SemanticError>` | Rejeita se qualquer lado divergir do tipo exigido pelo operador; usa `type_name` na mensagem. |
| [type_mismatch](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L757) · `src/verify.rs:757` | Origem, tipo esperado e real → `SemanticError` | Monta a mensagem `tipo incompatível: esperado ..., recebido ...`. |
| [type_name](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L768) · `src/verify.rs:768` | `&Type` → `&'static str` | Converte o enum para `numero`, `texto`, `logico` ou `endereco` em português. |
| [fits_uint256](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L777) · `src/verify.rs:777` | Literal decimal textual → `bool` | Rejeita texto vazio, não decimal ou com zeros à esquerda; normaliza a representação de zero para comparar magnitude, normaliza zero e compara comprimento com o máximo; se comprimentos forem iguais usa comparação lexicográfica, sem converter para inteiro Rust. |
| [is_address_literal](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/verify.rs#L794) · `src/verify.rs:794` | `&str` → `bool` | Exige tamanho 42, prefixo `0x` e 40 caracteres ASCII hexadecimais; aceita letras `a`–`f` maiúsculas/minúsculas. |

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
| [parses_program_with_library_contract_and_nested_control_flow](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L40) · `tests/frontend.rs:40` | AST com biblioteca, contrato, import, parâmetros, `se`/`senao`, `enquanto` e retorno. |
| [expressions_preserve_precedence_and_qualified_calls](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L73) · `tests/frontend.rs:73` | Nós de comparação/multiplicação e chamada qualificada conservam sua estrutura. |
| [parses_local_variables_unary_logic_transfer_calls_and_empty_return](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L123) · `tests/frontend.rs:123` | Locais, precedência aritmética, unários/lógicos, transferência, chamada como comando e retorno vazio. |
| [counter_preserves_tree_order_and_source_spans](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L182) · `tests/frontend.rs:182` | Ordem de funções/comandos e correspondência entre span e trecho do contador. |
| [accepts_types_literals_comments_and_line_endings](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L206) · `tests/frontend.rs:206` | Tipos/literais, Unicode/escapes, comentários, CRLF e ausência de quebra final. |
| [rejects_malformed_documents_with_location](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L234) · `tests/frontend.rs:234` | Várias entradas sintaticamente inválidas produzem mensagem do Pest com localização. |
| [parser_builds_syntax_tree_without_semantic_validation](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L255) · `tests/frontend.rs:255` | `parse` constrói AST de referência inexistente sem tentar fazer a verificação de nomes. |
| [accepts_empty_program_and_large_integer_literal](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L267) · `tests/frontend.rs:267` | A gramática aceita programa vazio e literal grande; regras semânticas vêm depois. |
| [cli_reports_invalid_file_without_json_output](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L283) · `tests/frontend.rs:283` | Executa o binário com arquivo inexistente; espera falha, stdout vazio e diagnóstico em stderr. |
| [ast_can_be_deserialized_from_json](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L294) · `tests/frontend.rs:294` | Serializar e desserializar `Program` conserva a AST. |

#### Funções de `tests/semantic.rs`

O auxiliar privado `verify(source)` chama `parse`, exige sintaxe válida e passa
seu resultado a `verify_program`; assim os testes abaixo isolam regras
semânticas, sem confundir falha de sintaxe com falha de tipos.

| Teste | O que demonstra |
|---|---|
| [accepts_imported_library_calls_recursion_and_nested_scopes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L13) · `tests/semantic.rs:13` | Aceita chamadas importadas, recursão, variáveis locais, laço e literal de endereço em comparação. |
| [cli_does_not_emit_ast_json_for_semantically_invalid_program](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L53) · `tests/semantic.rs:53` | Cria arquivo temporário com `exigir 1`, executa a CLI, remove o arquivo e exige falha sem AST em stdout. |
| [validates_imports_modules_and_duplicate_declarations](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L71) · `tests/semantic.rs:71` | Acumula erros de módulos/imports/variáveis/funções duplicados e biblioteca inexistente. |
| [only_imported_library_modules_can_be_called_qualifiably](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L110) · `tests/semantic.rs:110` | Um contrato não pode ser importado e chamado como se fosse biblioteca. |
| [rejects_duplicate_parameters_and_locals_in_the_same_scope](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L135) · `tests/semantic.rs:135` | Rejeita parâmetros repetidos e variáveis locais repetidas no mesmo bloco. |
| [checks_names_types_operators_conditions_and_assignments](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L152) · `tests/semantic.rs:152` | Detecta nome inexistente, inicializador incompatível, condição não lógica e soma com lógico. |
| [checks_function_call_resolution_arity_and_argument_types](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L185) · `tests/semantic.rs:185` | Verifica resolução da função, quantidade de argumentos e tipos dos argumentos. |
| [checks_return_shapes_transfer_types_and_void_call_usage](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L222) · `tests/semantic.rs:222` | Verifica forma/tipo de retornos e valor numérico de transferência. |
| [nested_lexical_scopes_allow_shadowing_but_hide_inner_symbols_after_block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L258) · `tests/semantic.rs:258` | Permite sombrear em bloco interno e preserva a visibilidade externa. |
| [rejects_numbers_outside_uint256_and_invalid_address_literals](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L279) · `tests/semantic.rs:279` | Rejeita literal numérico acima do máximo e texto inválido em contexto de endereço. |
| [symbol_table_pushes_pops_and_resolves_lexical_shadowing](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L296) · `tests/semantic.rs:296` | Exercita diretamente a pilha, o sombreamento e a preservação da raiz. |
| [requires_return_on_every_path_and_rejects_dead_statements](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L310) · `tests/semantic.rs:310` | Rejeita ausência de retorno, retorno só em um ramo e comandos após retorno total; aceita retorno num ramo seguido de retorno para o caminho restante. |
| [initializers_only_read_previously_initialized_state_and_do_not_call_functions](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L326) · `tests/semantic.rs:326` | Aceita referência a variável anterior; rejeita autorreferência, referência futura e chamada de função no inicializador. |
| [uint256_rejects_negation_and_forged_non_decimal_literals](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L338) · `tests/semantic.rs:338` | Rejeita `-1` pela semântica e AST construída programaticamente com literal vazio, negativo, não decimal, hexadecimal ou com zeros à esquerda. |
| [parameters_share_function_scope_but_nested_blocks_can_shadow_them](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L349) · `tests/semantic.rs:349` | Corpo principal não pode redeclarar parâmetro; bloco interno pode sombrear sem alterar o tipo visível após seu fechamento. |
| [libraries_cannot_use_contract_guards_or_transfer_ether](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L357) · `tests/semantic.rs:357` | Biblioteca não pode declarar `quando`, `somente` nem transferência, mesmo com argumento corretamente tipado. |
| [delivery_policy_survives_migration_to_v3_including_nested_branches](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L368) · `tests/semantic.rs:368` | Aceita o exemplo da entrega e rejeita mudança para `Aceito` sem origem/autorização exigidas, alteração do chamador global, chamador de tipo errado, origem inexistente e destino protegido como inicial. |
| [state_and_authorization_references_must_exist_and_have_the_right_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L413) · `tests/semantic.rs:413` | Rejeita guarda/transição para estado ausente, autorização numérica e estados duplicados. |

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
| [main](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L73) · `src/main.rs:73` | Argumentos do processo, indiretamente → `ExitCode` | Chama `run`; em `Ok` devolve sucesso; em `Err` imprime a mensagem em stderr e devolve falha. |
| [run](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L16) · `src/main.rs:16` | Lê `env::args`, sem parâmetro Rust → `Result<(), String>` | Reconhece modo/caminho, lê arquivo UTF-8 com `fs::read_to_string`, chama `parse`, executa a análise apropriada e só imprime a saída completa quando tudo deu certo. |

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
| [ProgramIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L9) · `src/middle/ir.rs:9` | Versão, bibliotecas, contratos, passes já aplicados e origem. |
| [BibliotecaIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L22) · `src/middle/ir.rs:22` | Nome, funções e origem de biblioteca. |
| [ContratoIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L28) · `src/middle/ir.rs:28` | Nome, imports, estados, regras, variáveis/funções, catálogo de erros e necessidade de trava. |
| [EstadoIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L40) · `src/middle/ir.rs:40` | Nome e origem; primeiro estado é o inicial. |
| [RegraTransicaoIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L45) · `src/middle/ir.rs:45` | Destino, origem exigida e `SymbolId` do endereço autorizador. |
| [VariavelIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L52) · `src/middle/ir.rs:52` | ID único, nome original, tipo e expressão inicial tipada. |
| [ParametroIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L60) · `src/middle/ir.rs:60` | ID único, nome original e tipo de parâmetro. |
| [FuncaoIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L74) · `src/middle/ir.rs:74` | Assinatura, guardas, mutabilidade, proteção contra reentrância e instruções. |
| [ExprIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L86) · `src/middle/ir.rs:86` | Expressão, origem e tipo opcional; `None` representa chamada sem retorno usada como comando. |
| [ExprKindIR](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L93) · `src/middle/ir.rs:93` | Número/texto/lógico, referência por ID, unária/binária ou chamada com módulo resolvido. |
| [Instrucao](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L116) · `src/middle/ir.rs:116` | Operação, origem, marca de injeção e erro local opcional. |
| [Operacao](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L140) · `src/middle/ir.rs:140` | Declaração local, atribuição, controle de fluxo, verificação, transferência, retorno, chamada e operações de estado/autorização. |
| [Mutabilidade](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L68) · `src/middle/ir.rs:68` | `Pura`, `Leitura` ou `Escrita`, calculada pela análise de efeitos. |
| [TipoErro](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L199) · `src/middle/ir.rs:199` | Estado inválido, chamador não autorizado, condição não atendida, saldo insuficiente, transferência falhou e chamada reentrante. |
| [ErroLocal](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L208) · `src/middle/ir.rs:208` | Tipo de erro e código numérico associado a um ponto de falha. |

| Função/método | Entrada → saída | Comportamento |
|---|---|---|
| [ProgramIR::passou](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L17) · `src/middle/ir.rs:17` | Nome do passe → `bool` | Procura o nome em `passes_aplicados`; permite ao validador exigir garantias compatíveis com a etapa. |
| [Instrucao::nova](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L123) · `src/middle/ir.rs:123` | Operação e origem → instrução | Cria instrução não injetada, sem erro associado; os passes posteriores enriquecem metadados. |
| [Instrucao::injetada](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L131) · `src/middle/ir.rs:131` | Operação e origem → instrução | Usa `nova`, mas marca `injetada = true`; distingue guarda criada pelo compilador de comando do usuário. |
| [Operacao::expressoes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L184) · `src/middle/ir.rs:184` | `&self` → referências às expressões diretas | Devolve inicializador, valor, condição, argumentos de transferência, retorno ou chamada; não percorre sozinho os corpos dos blocos. |
| [visitar](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L214) · `src/middle/ir.rs:214` | Instruções e callback mutável → `()` | Aplica callback a cada instrução e recursa em `Se`/`Enquanto`, visitando também comandos aninhados na ordem da fonte. |

### 4. Todas as funções de `middle/lower.rs`

`Scope` associa nome a `(SymbolId, Type)`. `Signatures` associa
`(módulo, função)` aos tipos dos parâmetros e ao retorno. `Lowerer` mantém a
próxima identidade disponível e as assinaturas; as variáveis não são mais
representadas somente pelo texto de seu nome.

| Função/método | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| [lower::lower](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L14) · `src/middle/lower.rs:14` | `&Program` → `Result<ProgramIR, Vec<Diagnostico>>` | Chama `verify_program`, converte falhas para diagnósticos do passe `tipagem`, coleta assinaturas, cria `Lowerer` e chama `program`; não rebaixa AST semanticamente inválida. |
| [Lowerer::id](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L45) · `src/middle/lower.rs:45` | Estado mutável do rebaixador → `SymbolId` | Devolve o próximo número e incrementa o contador; IDs são únicos no programa rebaixado. |
| [Lowerer::lookup](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L50) · `src/middle/lower.rs:50` | Pilha de escopos, nome e origem → ID/tipo ou diagnóstico | Busca do mapa mais interno ao mais externo; ausência gera erro de `rebaixamento` associado ao span. |
| [Lowerer::expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L68) · `src/middle/lower.rs:68` | Expressão AST, módulo, escopos e tipo esperado opcional → `ExprIR` ou erro | Rebaixa recursivamente literais/referências/operações/chamadas; resolve nomes para IDs, chamadas para módulo explícito e literal contextual para endereço; chama `lookup` e a si mesma. |
| [Lowerer::block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L169) · `src/middle/lower.rs:169` | Comandos, módulo, escopos, retorno e opção de aninhamento → instruções ou erro | Abre escopo se solicitado, chama `stmt` para cada comando e fecha o escopo; preserva ordem e estrutura. |
| [Lowerer::stmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L189) · `src/middle/lower.rs:189` | Comando AST, módulo, escopos e retorno → instrução ou erro | Converte cada `StmtKind` na operação correspondente; declaração local ganha ID após seu inicializador; atribuição resolve destino; blocos chamam `block`, expressões chamam `expr`, resultado usa `Instrucao::nova`. |
| [Lowerer::function](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L256) · `src/middle/lower.rs:256` | Função AST, módulo e símbolos globais → `FuncaoIR` ou erro | Cria raiz+escopo de parâmetros, atribui IDs, resolve `somente` exclusivamente nos globais, rebaixa corpo com `block`; inicia mutabilidade conservadora `Escrita` e proteção falsa. |
| [Lowerer::program](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/lower.rs#L291) · `src/middle/lower.rs:291` | `&Program` → `ProgramIR` ou diagnóstico | Rebaixa bibliotecas e contratos, inicializadores em ordem, estados e políticas, resolve o chamador das regras e constrói IR v2 com `tipagem` já registrado. |

`Lowerer::expr` recebe o tipo esperado nas inicializações, atribuições,
argumentos, transferências e retornos. Isso preserva a diferença entre texto
comum e um texto literal usado como endereço. Em igualdade, se um lado é
endereço, o outro é rebaixado novamente com esse contexto. Uma chamada sem
qualificador usa o módulo atual; uma qualificada já leva o módulo que o
verificador aprovou. O backend receberá essa decisão pronta.

### 5. Orquestração em `middle/mod.rs` e `passes/mod.rs`

| Função/método | Entrada → saída | Chamadas e condições |
|---|---|---|
| [Diagnostico::erro](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L36) · `src/middle/mod.rs:36` | Passe, origem e mensagem → diagnóstico | Delega a `novo` com severidade `Erro`. |
| [Diagnostico::aviso](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L40) · `src/middle/mod.rs:40` | Passe, origem e mensagem → diagnóstico | Delega a `novo` com severidade `Aviso`. |
| [Diagnostico::novo](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L44) · `src/middle/mod.rs:44` | Severidade, passe, origem e mensagem → diagnóstico | Copia linha/coluna e textos; não decide se o pipeline continua. |
| [Diagnostico::fmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L61) · `src/middle/mod.rs:61` | Diagnóstico e formatador → `fmt::Result` | Implementa `Display`: severidade, passe, linha, coluna e mensagem. |
| [middle::analyze](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L82) · `src/middle/mod.rs:82` | `&Program` → `Analise` ou diagnósticos | Chama `lower`, valida a IR, executa cada passe; para quando há erro; em sucesso registra o passe e valida novamente; devolve IR final e avisos. |
| [middle::check_ir](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L107) · `src/middle/mod.rs:107` | IR e nome da etapa → sucesso ou diagnósticos | Chama `validate::validate`; converte anomalias em erro `verificacao_ir` com a etapa que produziu a IR inválida. |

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
| [state_machine::verificar](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L10) · `src/middle/passes/state_machine.rs:10` | `&ProgramIR` → diagnósticos | Percorre contratos, valida guardas/políticas/IDs de autorizador, visita transições e escritas, usa resumos de `transicoes`, rejeita mais de uma mudança por caminho e mudanças em laço, monta grafo e faz BFS para detectar estados inalcançáveis. |
| [state_machine::add](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L158) · `src/middle/passes/state_machine.rs:158` | Duas contagens `u8` → contagem | Soma com saturação e limita a `2`, que significa duas ou mais mudanças. |
| [count_expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L161) · `src/middle/passes/state_machine.rs:161` | Expressão e resumos de transições → contagem | Soma mudanças de funções chamadas e argumentos; recursa em unárias/binárias; literais/referências não mudam estado. |
| [count_paths](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L184) · `src/middle/passes/state_machine.rs:184` | Bloco, resumos e contagem inicial → contagem de continuação/retorno | Mantém separadamente caminhos que continuam e que retornaram; soma transições/expressões, combina os ramos pelo máximo e trata laço com transição como repetível. |
| [count_block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L215) · `src/middle/passes/state_machine.rs:215` | Bloco e resumos → contagem | Chama `count_paths` com zero e pega o máximo entre caminhos que continuam ou retornaram. |
| [state_machine::transicoes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L220) · `src/middle/passes/state_machine.rs:220` | IR → resumos de contagem por função | Recalcula `count_block` até estabilizar; os valores só crescem de 0 para 1 e 2, incluindo chamadas transitivas e recursão. |
| [state_machine::run](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L247) · `src/middle/passes/state_machine.rs:247` | IR e diagnósticos mutáveis → IR | Acrescenta diagnósticos de `verificar` e injeta `ExigirEstado`/`ExigirChamador` no início de cada função de contrato com metadados correspondentes. |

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
| [Efeitos::unir](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L17) · `src/middle/passes/cei.rs:17` | Outro conjunto → atualiza `self` | Faz OU lógico de cada propriedade; usado para acumular efeitos dos filhos, blocos e funções chamadas. |
| [Efeitos::mutabilidade](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L23) · `src/middle/passes/cei.rs:23` | Efeitos → `Mutabilidade` | Escrita ou interação resulta `Escrita`; caso contrário leitura resulta `Leitura`; sem ambas resulta `Pura`. |
| [cei::expressoes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L34) · `src/middle/passes/cei.rs:34` | Expressão IR, IDs globais e resumos → efeitos | Referência global lê estado; unária/binária combinam filhos; chamada combina argumentos e resumo da função chamada; literais não têm efeito. |
| [cei::bloco](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L61) · `src/middle/passes/cei.rs:61` | Bloco, globais e resumos → efeitos | Combina expressões diretas e operações, recursando em ramos/laços; atribuição global e transição escrevem, guardas leem/verificam, transferência interage. |
| [cei::resumos](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L87) · `src/middle/passes/cei.rs:87` | IR → mapa de efeitos | Coleta globais/funções e recalcula `bloco` repetidamente até não mudar mais; inclui guardas declaradas; propagação por ponto fixo trata chamadas transitivas e recursivas. |
| [cei::erro](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L128) · `src/middle/passes/cei.rs:128` | Origem, mensagem e diagnósticos → `()` | Acrescenta um diagnóstico do passe `checks_effects_interactions`. |
| [cei::aplicar](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L131) · `src/middle/passes/cei.rs:131` | Efeitos, caminho mutável, origem e diagnósticos → `()` | Rejeita verificação depois de escrita/interação e escrita depois de interação; depois atualiza os dois bits do caminho. |
| [cei::check_expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L149) · `src/middle/passes/cei.rs:149` | Expressão, permissão de chamada com efeito, globais, resumos, caminho e diagnósticos → `()` | Analisa argumentos/filhos; chamada que escreve ou transfere só pode estar no topo de comando isolado; aplica seu resumo ao caminho. |
| [cei::check_block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L187) · `src/middle/passes/cei.rs:187` | Instruções, globais, resumos, caminhos de entrada e diagnósticos → caminhos de saída | Percorre instruções, separa ramos, elimina caminhos que retornaram, calcula ponto fixo do laço e aplica efeitos; rejeita comando após todos os caminhos terminarem. |
| [cei::verificar](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L286) · `src/middle/passes/cei.rs:286` | IR → diagnósticos | Obtém `resumos`, reúne IDs globais e chama `check_block` em cada função, iniciando com caminho vazio. |
| [cei::run](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/cei.rs#L310) · `src/middle/passes/cei.rs:310` | IR e diagnósticos → IR | Acrescenta resultados de `verificar`, calcula resumos e grava a mutabilidade de cada função; não reordena os comandos do usuário. |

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
| [reentrancy::run](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L7) · `src/middle/passes/reentrancy.rs:7` | IR e diagnósticos → IR | Usa `cei::resumos` para descobrir se alguma função do contrato interage, liga a trava nesse contrato, marca todas as funções de escrita como protegidas e usa `visitar` para emitir aviso de transferência literal zero. |

A presença de transferência por chamada indireta também ativa a trava. A
proteção não fica restrita à função que contém o comando de envio: outras
entradas de escrita do mesmo contrato também recebem proteção no backend. Um
aviso de envio de zero informa uma possível intenção errada, mas não interrompe
a análise.

#### `passes/errors.rs`: códigos e catálogo de erros

| Função | Entrada → saída | Chamadas, condições e erros |
|---|---|---|
| [number](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L4) · `src/middle/passes/errors.rs:4` | Bloco mutável, próximo código e conjunto de tipos → `()` | Associa erro e código sequencial às verificações/guardas/transferências; percorre ramos/laços recursivamente; transferência inclui também `SaldoInsuficiente` no conjunto de tipos usados. |
| [errors::run](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L34) · `src/middle/passes/errors.rs:34` | IR e diagnósticos → IR | Numera funções de bibliotecas e contratos, inclui erro de trava quando necessária e grava catálogo ordenado/deduplicado de cada contrato. |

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
| [Rebuild::error](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L21) · `src/middle/validate.rs:21` | Origem e mensagem → `()` | Acrescenta `Anomalia` à lista interna, preservando a origem. |
| [Rebuild::insert](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L27) · `src/middle/validate.rs:27` | ID, nome e origem → `()` | Registra nome original de uma identidade; ID já registrado é anomalia. |
| [Rebuild::name](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L32) · `src/middle/validate.rs:32` | ID e origem → nome | Resolve ID; se ausente registra anomalia e devolve nome provisório para permitir continuar a inspeção. |
| [Rebuild::expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L41) · `src/middle/validate.rs:41` | `ExprIR` → `Expr` da AST | Converte recursivamente nós, resolve referência com `name`, conserva origem e usa módulo explícito nas chamadas. |
| [Rebuild::qualify_calls](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L77) · `src/middle/validate.rs:77` | Expressão AST mutável e módulo → `()` | Retira o qualificador das chamadas ao próprio módulo, recursando nos argumentos/filhos; recupera a forma de chamada local aceita pela semântica. |
| [Rebuild::module_expr](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L97) · `src/middle/validate.rs:97` | Expressão IR e módulo → expressão AST | Chama `expr` e depois `qualify_calls`. |
| [Rebuild::register_body](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L102) · `src/middle/validate.rs:102` | Bloco IR → `()` | Registra IDs de declarações locais e recursa em condicionais/laços antes de reconstruir referências. |
| [Rebuild::block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L115) · `src/middle/validate.rs:115` | Bloco IR e módulo → comandos AST | Retira guardas internas para poder reaplicá-las depois, exigindo marca de injeção; rejeita outras operações com marca injetada indevida; reconstrói comandos e filhos. |
| [Rebuild::function](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L190) · `src/middle/validate.rs:190` | Função IR e módulo → função AST | Reconstrói assinatura e corpo, convertendo `somente` de ID ao nome de origem. |
| [Rebuild::program](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L209) · `src/middle/validate.rs:209` | IR → AST | Registra IDs globais/parâmetros/locais, reconstrói bibliotecas/contratos, estados/regras e inicializadores, usando os métodos anteriores. |
| [validate::validate](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/validate.rs#L292) · `src/middle/validate.rs:292` | `&ProgramIR` → sucesso ou anomalias | Confere versão e prefixo válido de passes, reconstrói AST, chama `lower`, reaplica passes declarados sem chamar `analyze` e compara toda a IR resultante com a recebida. |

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
| [BackendError::new](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L29) · `src/backend/mod.rs:29` | Origem e mensagem → erro | Clona a origem para manter a localização do fonte original. |
| [BackendError::fmt](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L38) · `src/backend/mod.rs:38` | Erro e formatador → `fmt::Result` | Formata `erro [solidity] linha:coluna: mensagem`. |
| [backend::emit](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L49) · `src/backend/mod.rs:49` | `&ProgramIR` → `Result<String, Vec<BackendError>>` | Revalida a IR, exige exatamente os cinco passes em ordem, cria `Emitter`, escreve cabeçalho e emite bibliotecas/contratos; falha não devolve fonte parcial. |
| [Emitter::line](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L102) · `src/backend/mod.rs:102` | Texto de linha → `()` | Acrescenta quatro espaços por nível e uma quebra de linha; linha vazia não ganha espaços. |
| [Emitter::library](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L110) · `src/backend/mod.rs:110` | Biblioteca IR → sucesso/erro | Abre `library`, coleta tipos de erro usados com `collect_errors`, emite declarações e implementações internas; fecha bloco. |
| [Emitter::contract](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L130) · `src/backend/mod.rs:130` | Contrato IR → sucesso/erro | Rejeita mais de 256 estados, guarda políticas para rechecagem no ponto da transição e emite catálogo de erros, enum/estado, storage, trava/recebimento, construtor e funções; usa `expression`, `wrapper` e `implementation`. |
| [Emitter::wrapper](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L217) · `src/backend/mod.rs:217` | Função e indicação de trava do contrato → `()` | Emite entrada pública; aplica trava nas funções de escrita ou checagem de trava nas de leitura; chama implementação interna e devolve seu resultado se existe. |
| [Emitter::implementation](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L251) · `src/backend/mod.rs:251` | Função IR e módulo → sucesso/erro | Emite corpo `internal` com parâmetros, retorno e mutabilidade calculada; delega o corpo a `instructions`. |
| [Emitter::instructions](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L272) · `src/backend/mod.rs:272` | Sequência de instruções e módulo → sucesso/erro | Traduz toda variante da IR; recursa nos blocos; chama `expression` e `transfer`; verificação sem código de erro na IR final é falha. |
| [Emitter::transfer](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L386) · `src/backend/mod.rs:386` | Expressões de valor/destino e módulo → sucesso/erro | Renderiza operandos uma vez, cria temporários únicos, confere Ether real, faz `payable(...).call{value: ...}("")` e reverte se falhar. |
| [parameters](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L409) · `src/backend/mod.rs:409` | Função IR → `String` | Une tipo Solidity e nome de ID para cada parâmetro, separados por vírgula; usa `memory_type` e `names::symbol`. |
| [return_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L424) · `src/backend/mod.rs:424` | Função IR → `String` | Retorno declarado vira ` returns (tipo)`; ausência vira string vazia. |
| [expression](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L434) · `src/backend/mod.rs:434` | Expressão IR e módulo → texto Solidity ou erro | Traduz literais, referência por ID, unária/binária e chamada; recursa em filhos e preserva agrupamento com parênteses; rejeita negação numérica, número não decimal canônico ou endereço inválido. |
| [operator](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L504) · `src/backend/mod.rs:504` | `BinaryOp` → token Solidity | Mapeia aritméticos/comparações diretamente e `e`/`ou` para `&&`/`\|\|`. |
| [collect_errors](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L523) · `src/backend/mod.rs:523` | Instruções e lista de tipos → `()` | Recolhe erros sem duplicar, incluindo blocos aninhados; transferência também exige erros de saldo e falha de envio; usado para bibliotecas que não têm catálogo na raiz da IR. |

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
| [names::encode](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L4) · `src/backend/names.rs:4` | Nome → texto codificado | Preserva bytes alfanuméricos, dobra `_` e codifica outros bytes com hexadecimal; faz o mapeamento sem fundir nomes distintos. |
| [names::contract](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L16) · `src/backend/names.rs:16` | Nome original → nome de contrato | Prefixo `CS_Contract_` seguido de `encode`. |
| [names::library](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L20) · `src/backend/names.rs:20` | Nome original → nome de biblioteca | Prefixo `CS_Library_` seguido de `encode`. |
| [names::function](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L24) · `src/backend/names.rs:24` | Nome original → entrada pública | Prefixo `cs_fn_` seguido de `encode`. |
| [names::implementation](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L28) · `src/backend/names.rs:28` | Nome original → corpo interno | Prefixo `cs_body_` seguido de `encode`. |
| [names::symbol](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L32) · `src/backend/names.rs:32` | ID numérico → nome de variável/parâmetro | Formato `cs_vN`, independente do nome original. |
| [names::state](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L36) · `src/backend/names.rs:36` | Nome original → membro do enum | Prefixo `cs_state_` seguido de `encode`. |

Esses prefixos separam identificadores do usuário de auxiliares gerados e
contornam palavras reservadas de Solidity. A distinção de nomes públicos deve
ser considerada ao chamar o contrato gerado: `incrementar` aparece na ABI como
`cs_fn_incrementar`.

#### `backend/types.rs` e `backend/errors.rs`

| Função | Entrada → saída | Regra |
|---|---|---|
| [types::solidity_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L4) · `src/backend/types.rs:4` | `&Type` → token estático | `numero` → `uint256`, `texto` → `string`, `logico` → `bool`, `endereco` → `address`. |
| [types::memory_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L14) · `src/backend/types.rs:14` | `&Type` → `String` | Texto em local/parâmetro/retorno precisa de `string memory`; os demais usam `solidity_type`. |
| [types::string_literal](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L23) · `src/backend/types.rs:23` | Texto UTF-8 → literal Solidity | Escapa aspas/barra, usa escapes de quebra/tabulação e `\xNN` para bytes fora do ASCII imprimível, preservando os bytes UTF-8. |
| [errors::declaration](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L4) · `src/backend/errors.rs:4` | `TipoErro` → declaração Solidity | Devolve a assinatura fixa `error ...;` exigida pelos respectivos pontos de reversão. |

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
| [parses_program_with_library_contract_and_nested_control_flow](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L40) · `tests/frontend.rs:40` | AST com biblioteca, contrato, import, parâmetros, `se`/`senao`, `enquanto` e retorno. |
| [expressions_preserve_precedence_and_qualified_calls](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L73) · `tests/frontend.rs:73` | Nós de comparação/multiplicação e chamada qualificada conservam sua estrutura. |
| [parses_local_variables_unary_logic_transfer_calls_and_empty_return](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L123) · `tests/frontend.rs:123` | Locais, precedência aritmética, unários/lógicos, transferência, chamada como comando e retorno vazio. |
| [counter_preserves_tree_order_and_source_spans](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L182) · `tests/frontend.rs:182` | Ordem de funções/comandos e correspondência entre span e trecho do contador. |
| [accepts_types_literals_comments_and_line_endings](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L206) · `tests/frontend.rs:206` | Tipos/literais, Unicode/escapes, comentários, CRLF e ausência de quebra final. |
| [rejects_malformed_documents_with_location](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L234) · `tests/frontend.rs:234` | Várias entradas sintaticamente inválidas produzem mensagem do Pest com localização. |
| [parser_builds_syntax_tree_without_semantic_validation](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L255) · `tests/frontend.rs:255` | `parse` constrói AST de referência inexistente sem tentar fazer a verificação de nomes. |
| [accepts_empty_program_and_large_integer_literal](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L267) · `tests/frontend.rs:267` | A gramática aceita programa vazio e literal grande; regras semânticas vêm depois. |
| [cli_reports_invalid_file_without_json_output](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L283) · `tests/frontend.rs:283` | Executa o binário com arquivo inexistente; espera falha, stdout vazio e diagnóstico em stderr. |
| [ast_can_be_deserialized_from_json](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/frontend.rs#L294) · `tests/frontend.rs:294` | Serializar e desserializar `Program` conserva a AST. |

#### Funções de `tests/semantic.rs`

O auxiliar privado `verify(source)` chama `parse`, exige sintaxe válida e passa
seu resultado a `verify_program`; assim os testes abaixo isolam regras
semânticas, sem confundir falha de sintaxe com falha de tipos.

| Teste | O que demonstra |
|---|---|
| [accepts_imported_library_calls_recursion_and_nested_scopes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L13) · `tests/semantic.rs:13` | Aceita chamadas importadas, recursão, variáveis locais, laço e literal de endereço em comparação. |
| [cli_does_not_emit_ast_json_for_semantically_invalid_program](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L53) · `tests/semantic.rs:53` | Cria arquivo temporário com `exigir 1`, executa a CLI, remove o arquivo e exige falha sem AST em stdout. |
| [validates_imports_modules_and_duplicate_declarations](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L71) · `tests/semantic.rs:71` | Acumula erros de módulos/imports/variáveis/funções duplicados e biblioteca inexistente. |
| [only_imported_library_modules_can_be_called_qualifiably](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L110) · `tests/semantic.rs:110` | Um contrato não pode ser importado e chamado como se fosse biblioteca. |
| [rejects_duplicate_parameters_and_locals_in_the_same_scope](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L135) · `tests/semantic.rs:135` | Rejeita parâmetros repetidos e variáveis locais repetidas no mesmo bloco. |
| [checks_names_types_operators_conditions_and_assignments](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L152) · `tests/semantic.rs:152` | Detecta nome inexistente, inicializador incompatível, condição não lógica e soma com lógico. |
| [checks_function_call_resolution_arity_and_argument_types](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L185) · `tests/semantic.rs:185` | Verifica resolução da função, quantidade de argumentos e tipos dos argumentos. |
| [checks_return_shapes_transfer_types_and_void_call_usage](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L222) · `tests/semantic.rs:222` | Verifica forma/tipo de retornos e valor numérico de transferência. |
| [nested_lexical_scopes_allow_shadowing_but_hide_inner_symbols_after_block](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L258) · `tests/semantic.rs:258` | Permite sombrear em bloco interno e preserva a visibilidade externa. |
| [rejects_numbers_outside_uint256_and_invalid_address_literals](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L279) · `tests/semantic.rs:279` | Rejeita literal numérico acima do máximo e texto inválido em contexto de endereço. |
| [symbol_table_pushes_pops_and_resolves_lexical_shadowing](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L296) · `tests/semantic.rs:296` | Exercita diretamente a pilha, o sombreamento e a preservação da raiz. |
| [requires_return_on_every_path_and_rejects_dead_statements](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L310) · `tests/semantic.rs:310` | Rejeita ausência de retorno, retorno só em um ramo e comandos após retorno total; aceita retorno num ramo seguido de retorno para o caminho restante. |
| [initializers_only_read_previously_initialized_state_and_do_not_call_functions](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L326) · `tests/semantic.rs:326` | Aceita referência a variável anterior; rejeita autorreferência, referência futura e chamada de função no inicializador. |
| [uint256_rejects_negation_and_forged_non_decimal_literals](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L338) · `tests/semantic.rs:338` | Rejeita `-1` pela semântica e AST construída programaticamente com literal vazio, negativo, não decimal, hexadecimal ou com zeros à esquerda. |
| [parameters_share_function_scope_but_nested_blocks_can_shadow_them](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L349) · `tests/semantic.rs:349` | Corpo principal não pode redeclarar parâmetro; bloco interno pode sombrear sem alterar o tipo visível após seu fechamento. |
| [libraries_cannot_use_contract_guards_or_transfer_ether](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L357) · `tests/semantic.rs:357` | Biblioteca não pode declarar `quando`, `somente` nem transferência, mesmo com argumento corretamente tipado. |
| [delivery_policy_survives_migration_to_v3_including_nested_branches](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L368) · `tests/semantic.rs:368` | Aceita o exemplo da entrega e rejeita mudança para `Aceito` sem origem/autorização exigidas, alteração do chamador global, chamador de tipo errado, origem inexistente e destino protegido como inicial. |
| [state_and_authorization_references_must_exist_and_have_the_right_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/semantic.rs#L413) · `tests/semantic.rs:413` | Rejeita guarda/transição para estado ausente, autorização numérica e estados duplicados. |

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
| [typed_ir_covers_full_pipeline_and_mutability](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L34) · `tests/middle.rs:34` | Registra os cinco passes em ordem, resolve tipo de inicializador e classifica funções pura, de leitura e de escrita. |
| [caller_and_local_shadowing_have_distinct_resolved_ids](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L64) · `tests/middle.rs:64` | Storage, parâmetro e local homônimos ganham IDs distintos; retorno referencia o parâmetro correto. |
| [permits_local_arithmetic_before_checks_because_locals_are_not_storage](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L91) · `tests/middle.rs:91` | Calcular/alterar local antes de `exigir` não conta como escrita persistente para CEI. |
| [rejects_state_effect_after_transfer_and_check_after_effect](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L98) · `tests/middle.rs:98` | Rejeita escrita global após transferência e verificação após escrita global. |
| [checks_separate_paths_then_merges_at_following_instruction](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L110) · `tests/middle.rs:110` | Aceita efeitos em ramos exclusivos, mas rejeita escrita posterior quando algum caminho já transferiu. |
| [terminated_branch_does_not_contaminate_following_path](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L123) · `tests/middle.rs:123` | Ramo que transferiu e retornou não torna inválida escrita em outro caminho que continuou. |
| [loops_consider_effects_of_later_iterations](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L130) · `tests/middle.rs:130` | Rejeita laço cuja próxima iteração escreveria após envio; aceita laço que só altera locais. |
| [propagates_effects_through_calls_and_recursive_fixed_point](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L141) · `tests/middle.rs:141` | Chamadas recursivas propagam escrita e chamadas indiretas propagam leitura de storage. |
| [effectful_call_after_transfer_is_rejected](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L158) · `tests/middle.rs:158` | Chamada indireta que escreve após transferência também viola CEI. |
| [effectful_calls_are_only_allowed_as_isolated_commands](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L169) · `tests/middle.rs:169` | Rejeita chamada que escreve em inicializador local, condição e retorno de outra função. |
| [library_calls_are_qualified_and_address_literals_typed_contextually](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L181) · `tests/middle.rs:181` | Chamada carrega módulo resolvido e texto em comparação com endereço recebe tipo `Endereco`. |
| [injects_state_and_authorization_guards_and_preserves_delivery_policy](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L223) · `tests/middle.rs:223` | Guardas são injetadas no início, autorizador usa ID global correto e catálogo inclui erros de estado/autorização. |
| [rejects_bypass_inside_nested_conditional_and_mutation_of_policy_owner](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L240) · `tests/middle.rs:240` | Regra global se mantém dentro de condicional e seu endereço autorizador não pode ser substituído. |
| [unreachable_states_and_repeated_transitions_fail_at_state_pass](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L255) · `tests/middle.rs:255` | Rejeita estado inalcançável, mudanças sequenciais e mudança em laço. |
| [all_writing_entry_points_share_lock_when_any_function_can_transfer](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L265) · `tests/middle.rs:265` | Envio ativa trava de todas as entradas de escrita, inclusive chamada indireta; leitura não recebe flag de escrita; catálogo contém os erros do envio. |
| [zero_transfer_is_warning_not_compilation_failure](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L291) · `tests/middle.rs:291` | Transferência literal zero produz aviso e não erro fatal. |
| [error_codes_are_unique_across_modules_and_nested_blocks](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L300) · `tests/middle.rs:300` | Códigos são sequenciais e únicos ao percorrer biblioteca, contrato e bloco interno. |
| [invalid_ast_is_reported_instead_of_panicking_at_lowering_boundary](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L323) · `tests/middle.rs:323` | Versão de AST adulterada gera `Err` em `lower`, sem panic. |
| [transition_limit_includes_helpers_recursion_and_loop_calls](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/middle.rs#L330) · `tests/middle.rs:330` | Limite de mudanças também inclui helpers, recursão e chamada dentro de laço. |

### Validação estrutural: `tests/ir.rs`

O auxiliar `ir` produz uma IR válida do programa usado como base; os testes
clonam essa estrutura, adulteram um dado e exigem que `validate` detecte a
incoerência. Esse padrão verifica a fronteira pública da IR, que pode ser
construída por outro código Rust sem passar pela CLI.

| Teste | Adulteração que deve ser rejeitada |
|---|---|
| [validates_canonical_ir_and_detects_wrong_version_or_stage_order](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L25) · `tests/ir.rs:25` | Versão de IR ou ordem dos passes incorreta; também confirma aceitação da IR original. |
| [refuses_omitted_or_repeated_passes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L36) · `tests/ir.rs:36` | Lista vazia ou passe repetido. |
| [catches_forged_operand_type_and_missing_reference](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L44) · `tests/ir.rs:44` | Tipo de expressão falso ou referência a ID inexistente. |
| [catches_duplicate_symbol_ids_and_wrong_scope_binding](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L63) · `tests/ir.rs:63` | ID duplicado e referência a parâmetro de outra função. |
| [catches_mutability_and_lock_metadata_tampering](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L78) · `tests/ir.rs:78` | Função de escrita marcada pura e flags de trava/proteção incoerentes. |
| [catches_error_code_and_catalog_tampering](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L90) · `tests/ir.rs:90` | Código de erro inválido ou catálogo removido. |
| [catches_injected_flags_on_user_operations](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L103) · `tests/ir.rs:103` | Operação do usuário marcada como se fosse injetada. |
| [catches_guard_removal_and_delivery_policy_changes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L109) · `tests/ir.rs:109` | Guarda removida ou autorização da função retirada em destino protegido. |
| [catches_forged_call_target_arity_and_result_type](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L124) · `tests/ir.rs:124` | Módulo de chamada inexistente, argumentos removidos ou tipo de retorno adulterado. |
| [canonical_validation_rechecks_cei_after_forged_reordering](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/ir.rs#L146) · `tests/ir.rs:146` | Reordenação de IR válida para colocar transferência antes da escrita. |

### Emissão: `tests/backend_solidity.rs`

O auxiliar `generated` chama `parse`, `middle::analyze` e `backend::emit`,
exigindo sucesso nos três. Os testes de texto não dependem de Node; um teste
separado, marcado `#[ignore]`, invoca um compilador Solidity real.

| Teste | O que confere |
|---|---|
| [emits_deterministic_solidity_from_final_ir](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L10) · `tests/backend_solidity.rs:10` | Mesma entrada gera mesmo texto, pragma/licença corretos, construtor e separação entrada pública/corpo interno; contador não recebe `receive` desnecessário. |
| [preserves_scopes_text_bytes_and_solidity_reserved_names](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L23) · `tests/backend_solidity.rs:23` | Nomes reservados são prefixados, locais homônimos têm nomes por ID e texto UTF-8/escapes é preservado na saída. |
| [uses_integer_arithmetic_and_parenthesized_precedence](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L45) · `tests/backend_solidity.rs:45` | Expressão gerada conserva parênteses, coerção numérica `uint256` e função pura. |
| [emits_libraries_recursion_control_flow_and_calls](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L52) · `tests/backend_solidity.rs:52` | Fonte contém biblioteca, recursão, chamada qualificada, `while`, `else`, `&&` e `\|\|`. |
| [transfers_evaluate_arguments_once_check_ether_and_observe_failure](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L64) · `tests/backend_solidity.rs:64` | Fonte contém recebimento de Ether, temporários, saldo real, `.call`, erro de falha e proteção das entradas. |
| [shared_lock_protects_every_public_entry_and_preserves_internal_calls](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L83) · `tests/backend_solidity.rs:83` | Escritas públicas recebem proteção compartilhada, chamadas legítimas usam implementação interna e leitura continua com `view`. |
| [rejects_wrong_ir_version_and_missing_passes_before_emission](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L100) · `tests/backend_solidity.rs:100` | Backend rejeita IR com versão inválida ou sem passes. |
| [rejects_noncanonical_numbers_in_programmatically_built_ir](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L111) · `tests/backend_solidity.rs:111` | IR adulterada com números não decimais, vazios ou com zeros à esquerda é rejeitada antes de emitir fonte Solidity inválida. |
| [protected_transition_rechecks_policy_at_the_point_of_write](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L120) · `tests/backend_solidity.rs:120` | Confere guardas de entrada e nova verificação de origem/chamador imediatamente antes da transição protegida. |
| [generated_examples_compile_with_solc_0820](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/backend_solidity.rs#L138) · `tests/backend_solidity.rs:138` | Teste opcional: confere versão exata do pacote `solc`, gera exemplos/casos especiais e exige compilação real sem diagnósticos de severidade `error`. |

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
| [help_succeeds_and_unknown_options_fail_without_program_output](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L37) · `tests/cli.rs:37` | Ajuda funciona; opções desconhecidas/argumentos ausentes falham com uso no stderr e stdout vazio. |
| [every_current_example_supports_ast_ir_and_solidity_modes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L55) · `tests/cli.rs:55` | Todos os exemplos válidos funcionam em AST, IR e Solidity; JSON tem campo de versão e fonte tem pragma correto. |
| [invalid_syntax_and_types_never_emit_partial_output_in_any_mode](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L91) · `tests/cli.rs:91` | Fonte inválida sintaticamente ou semanticamente falha sem saída parcial em qualquer modo. |
| [security_examples_fail_in_middle_end_and_solidity_modes](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L105) · `tests/cli.rs:105` | Exemplos de segurança passam somente pela AST de front-end e são rejeitados no passe correto em `--ir`/`--sol`. |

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
| [main](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L73) · `src/main.rs:73` | Nenhuma → Promise sem valor | Confere versão, compila exemplos, cria EVM/signers, prepara e executa cenários abaixo e encerra o provider no `finally`. |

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


<!-- MAPA_CODIGO_INICIO -->
## Apêndice D — Localização exata: condições, chamadas e todas as definições

Linhas verificadas na versão `594408a58bf6bcfbffc0f3de7336ec0756a7d81c` da branch `revisao-v3-e-guia`; os links apontam para esse commit fixo, e não para uma branch que possa mudar de linhas.
**No Cursor:** pressione **⌘P**, cole o endereço `arquivo:linha` de uma tabela e pressione Enter; por exemplo, `src/verify.rs:457`. O link “código” abre a mesma linha no GitHub.
Há dois endereços diferentes: o **início da função** serve para ler sua implementação inteira; a **linha da condição/chamada** mostra exatamente onde uma regra é aplicada. As seções1–7 apontam condições e chamadas; o índice final aponta todas as declarações.
A linha indicada aqui pertence ao código Rust do compilador; uma linha informada no diagnóstico de um `.contrato` vem do `Span` do programa analisado, e não é este número do Rust.
### Percurso rápido para abrir durante a apresentação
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

### 1. Entrada, argumentos e caminho completo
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

### 2. Gramática, parser e construção da AST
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

### 3. Regras semânticas: a condição exata, não só o início da função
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

### 4. Tabela de símbolos: estrutura, escopos e consulta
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

#### Um trecho concreto: atribuição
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

### 5. Mapa exato do middle-end

Linhas conferidas no commit `594408a58bf6bcfbffc0f3de7336ec0756a7d81c`; no Cursor, pressione **⌘P**, cole o valor `arquivo:linha` da tabela e pressione Enter. O link “código” abre a mesma linha na versão fixa do GitHub.

#### Orquestração do middle-end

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

#### Conversão AST → IR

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

#### Máquina de estados e política de entrega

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

#### CEI, efeitos e mutabilidade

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

#### Reentrância e erros

| O que localizar | Abrir no Cursor / GitHub | Função | Condição ou chamada no trecho |
|---|---|---|---|
| Contrato precisa de trava se pode interagir | `src/middle/passes/reentrancy.rs:10` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L10) | `run` | `any` procura resumo transitivo com interage=true. |
| Todas as funções de escrita recebem marca de proteção | `src/middle/passes/reentrancy.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L16) | `run` | Condição: contrato tem trava e função possui Mutabilidade::Escrita. |
| Avisar transferência zero | `src/middle/passes/reentrancy.rs:20` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L20) | `run` | Literal numérico zero gera Aviso, não Erro. |
| Escolher classe de erro por instrução | `src/middle/passes/errors.rs:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L6) | `number` | Match associa Exigir, ExigirEstado, ExigirChamador e Transferir às classes de erro. |
| Atribuir código de erro determinístico | `src/middle/passes/errors.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L16) | `number` | Incrementa next e grava ErroLocal; recursão em blocos começa na linha 24. |
| Adicionar erro de reentrada ao catálogo | `src/middle/passes/errors.rs:44` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L44) | `run` | Se contrato usa trava, inclui ChamadaReentrante. |
| Gravar apenas catálogo utilizado | `src/middle/passes/errors.rs:50` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L50) | `run` | BTreeSet dos erros usados vira c.erros, em ordem determinística. |

#### Validação canônica e estrutura IR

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

#### Três trechos para abrir e explicar ao professor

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

#### Sequência de navegação na apresentação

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

### 6. Onde o Solidity é escrito, exatamente

Referência conferida no commit `594408a58bf6bcfbffc0f3de7336ec0756a7d81c`; as linhas abaixo apontam para a instrução ou condição relevante, não apenas para o começo do método. No Cursor, pressione **⌘P**, copie o texto `arquivo:linha` do link e pressione Enter; no GitHub, o link abre a linha da mesma versão.

Uma distinção para apresentar: algumas condições são executadas **pelo compilador Rust agora**, enquanto outras linhas Rust **escrevem um `if` no Solidity**, que só será executado quando o contrato rodar numa EVM.

#### Entrada, validação e organização da saída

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

#### Funções públicas, corpos internos e comandos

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

#### Transferência: avaliar, conferir fundos, chamar e tratar falha

| O que localizar | Abra no Cursor / código da versão | Função | O que está naquele trecho |
|---|---|---|---|
| Traduzir valor e destino uma vez | [src/backend/mod.rs:392](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L392) | `Emitter::transfer` | Chama `expression` para valor na linha 392 e destino na 393. |
| Numerar temporários sem colisões | [src/backend/mod.rs:394](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L394) | `Emitter::transfer` | Obtém `transfer_id` e incrementa o contador na linha 395. |
| Guardar quantidade e destinatário | [src/backend/mod.rs:398](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L398) | `Emitter::transfer` | Escreve `cs_amountN` na linha 398 e `cs_destinationN` na 399. |
| Conferir Ether real disponível | [src/backend/mod.rs:400](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L400) | `Emitter::transfer` | Escreve o teste `address(this).balance < cs_amountN`; não compara com a variável de contabilidade `saldo`. |
| Executar a chamada EVM no Solidity gerado | [src/backend/mod.rs:401](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L401) | `Emitter::transfer` | Escreve `payable(destino).call{value: quantidade}("")`, capturando o booleano de sucesso. |
| Não ignorar falha do destinatário | [src/backend/mod.rs:402](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L402) | `Emitter::transfer` | Escreve `if (!cs_successN) revert CS_TransferenciaFalhou(...)`. |

#### Expressões, literais, nomes, tipos e erros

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

### A saída do Cofre: de qual linha veio cada bloco?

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

#### Por que o exigir do Cofre recebeu código 3?

A numeração está em [src/middle/passes/errors.rs:16](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L16): para cada instrução que tem erro, incrementa o contador na linha 17 e armazena o código na 21. A guarda de estado injetada é o ponto 1, a guarda do chamador é o ponto 2, e o `exigir saldo >= 100` escrito pelo autor é o ponto 3. O backend só lê esse código em [src/backend/mod.rs:326](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/mod.rs#L326) e o coloca no texto na linha 336; ele não decide que o exigir tem número 3 por conta própria.

#### Três trechos para mostrar ao professor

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

#### Sequência prática de navegação no Cursor

1. `examples/cofre.contrato:8` — leia a assinatura de sacar.
2. `src/backend/mod.rs:225` — mostre onde nasce sua entrada pública.
3. `src/backend/mod.rs:219` — mostre por que ela recebe o modificador.
4. `src/backend/mod.rs:258` — mostre onde nasce o corpo interno.
5. `src/backend/mod.rs:373` e `src/backend/mod.rs:377` — mostre as guardas de estado e dono.
6. `src/backend/mod.rs:335` — mostre a geração do exigir.
7. `src/backend/mod.rs:294` — mostre as atribuições de saques e saldo.
8. `src/backend/mod.rs:400`, `:401` e `:402` — mostre os fundos, o envio e a falha.
9. `src/backend/mod.rs:89` — mostre a entrega da String pronta ao chamador.

### 7. Estruturas: onde estão os dados que as funções recebem

Use este índice para apontar a declaração dos campos, sem confundir uma estrutura de dados com uma função que a verifica.


#### src/ast.rs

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

#### src/symbol_table.rs

| Estrutura/tipo/constante | Localização exata |
|---|---|
| `struct Symbol` | `src/symbol_table.rs:6` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L6) |
| `struct FunctionSig` | `src/symbol_table.rs:11` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L11) |
| `type FunctionSignatures` | `src/symbol_table.rs:16` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L16) |
| `struct SymbolError` | `src/symbol_table.rs:19` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L19) |
| `struct SymbolTable` | `src/symbol_table.rs:25` · [código](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/symbol_table.rs#L25) |

#### src/middle/ir.rs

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

### 8. Índice de TODAS as funções e métodos do compilador

Estas linhas são a **declaração da função inteira**; as tabelas anteriores apontam para o `if`, `match`, chamada ou emissão específico dentro dela. Busque pelo nome da função com ⌘F neste mapa; nomes iguais em módulos distintos aparecem com seus respectivos arquivos.


#### src/backend/errors.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `declaration` | `src/backend/errors.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/errors.rs#L4) |

#### src/backend/mod.rs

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

#### src/backend/names.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `encode` | `src/backend/names.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L4) |
| `contract` | `src/backend/names.rs:16` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L16) |
| `library` | `src/backend/names.rs:20` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L20) |
| `function` | `src/backend/names.rs:24` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L24) |
| `implementation` | `src/backend/names.rs:28` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L28) |
| `symbol` | `src/backend/names.rs:32` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L32) |
| `state` | `src/backend/names.rs:36` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/names.rs#L36) |

#### src/backend/types.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `solidity_type` | `src/backend/types.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L4) |
| `memory_type` | `src/backend/types.rs:14` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L14) |
| `string_literal` | `src/backend/types.rs:23` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/backend/types.rs#L23) |

#### src/lib.rs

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

#### src/main.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `run` | `src/main.rs:16` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L16) |
| `main` | `src/main.rs:73` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/main.rs#L73) |

#### src/middle/ir.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `passou` | `src/middle/ir.rs:17` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L17) |
| `nova` | `src/middle/ir.rs:123` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L123) |
| `injetada` | `src/middle/ir.rs:131` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L131) |
| `expressoes` | `src/middle/ir.rs:184` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L184) |
| `visitar` | `src/middle/ir.rs:214` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/ir.rs#L214) |

#### src/middle/lower.rs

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

#### src/middle/mod.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `erro` | `src/middle/mod.rs:36` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L36) |
| `aviso` | `src/middle/mod.rs:40` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L40) |
| `novo` | `src/middle/mod.rs:44` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L44) |
| `fmt` | `src/middle/mod.rs:61` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L61) |
| `analyze` | `src/middle/mod.rs:82` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L82) |
| `check_ir` | `src/middle/mod.rs:107` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/mod.rs#L107) |

#### src/middle/passes/cei.rs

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

#### src/middle/passes/errors.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `number` | `src/middle/passes/errors.rs:4` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L4) |
| `run` | `src/middle/passes/errors.rs:34` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/errors.rs#L34) |

#### src/middle/passes/reentrancy.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `run` | `src/middle/passes/reentrancy.rs:7` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/reentrancy.rs#L7) |

#### src/middle/passes/state_machine.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `verificar` | `src/middle/passes/state_machine.rs:10` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L10) |
| `add` | `src/middle/passes/state_machine.rs:158` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L158) |
| `count_expr` | `src/middle/passes/state_machine.rs:161` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L161) |
| `count_paths` | `src/middle/passes/state_machine.rs:184` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L184) |
| `count_block` | `src/middle/passes/state_machine.rs:215` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L215) |
| `transicoes` | `src/middle/passes/state_machine.rs:220` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L220) |
| `run` | `src/middle/passes/state_machine.rs:247` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/src/middle/passes/state_machine.rs#L247) |

#### src/middle/validate.rs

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

#### src/symbol_table.rs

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

#### src/verify.rs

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

### 9. Índice exato dos testes Rust e seus helpers


#### tests/backend_solidity.rs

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

#### tests/cli.rs

| Função/método | Abrir no Cursor / GitHub |
|---|---|
| `new` | `tests/cli.rs:12` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L12) |
| `drop` | `tests/cli.rs:24` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L24) |
| `run` | `tests/cli.rs:29` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L29) |
| `help_succeeds_and_unknown_options_fail_without_program_output` | `tests/cli.rs:37` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L37) |
| `every_current_example_supports_ast_ir_and_solidity_modes` | `tests/cli.rs:55` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L55) |
| `invalid_syntax_and_types_never_emit_partial_output_in_any_mode` | `tests/cli.rs:91` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L91) |
| `security_examples_fail_in_middle_end_and_solidity_modes` | `tests/cli.rs:105` · [definição](https://github.com/lucena564/compiladores/blob/594408a58bf6bcfbffc0f3de7336ec0756a7d81c/tests/cli.rs#L105) |

#### tests/frontend.rs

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

#### tests/ir.rs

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

#### tests/middle.rs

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

#### tests/semantic.rs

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

### 10. Ferramenta JavaScript que compila e executa os testes Solidity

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

### Como manter este mapa correto

As linhas foram conferidas no commit `594408a58bf6bcfbffc0f3de7336ec0756a7d81c`; se o código-fonte mudar, procure a função pelo nome e atualize os endereços locais. Os links GitHub continuam mostrando a versão original conferida. Alterações apenas nos `.md` não mudam as linhas Rust. O `Span` de um diagnóstico continua apontando para o arquivo `.contrato` do usuário, não para o endereço Rust deste mapa.

<!-- MAPA_CODIGO_FIM -->
