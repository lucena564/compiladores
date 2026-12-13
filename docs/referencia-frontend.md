# Referência do front-end: da escrita do contrato à verificação de tipos

Este guia acompanha `src/grammar.pest`, `src/ast.rs`, `src/lib.rs`,
`src/symbol_table.rs` e `src/verify.rs`: leia nesta ordem para entender como um
texto vira uma estrutura que o compilador consegue analisar. O inventário inclui
funções privadas, métodos auxiliares e os pontos em que erros são produzidos.

## 1. O que entra, o que sai e o que é executado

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

## 2. Como escrever a linguagem reconhecida pelo front-end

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

### Módulos, declarações e comandos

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

### Tipos, literais e nomes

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

### Precedência de expressões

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

## 3. Como o Pest foi integrado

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

## 4. Estruturas de `src/ast.rs`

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

## 5. Todas as funções de `src/lib.rs`

### Funções auxiliares e conversão de expressões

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

### Construção de parâmetros, comandos e módulos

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

## 6. Todas as funções de `src/symbol_table.rs`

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

## 7. Todas as funções de `src/verify.rs`

### Preparação e análise de módulos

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

### Regras adicionais de estados e autorização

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

### Como se verifica retorno em todos os caminhos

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

### Blocos e comandos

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

### Expressões, contexto de tipo e chamadas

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

### Auxiliares de diagnóstico e domínio de literais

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

## 8. Um percurso concreto, com as decisões de cada função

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

## 9. Como os testes do front-end e da semântica funcionam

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

### Funções de `tests/semantic.rs`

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

## 10. Inventário de cobertura e limites desta referência

O inventário principal cobre **44 funções e métodos escritos à mão** nos
arquivos analisados: 12 em `lib.rs`, 11 em `symbol_table.rs` e 21 em
`verify.rs`; `ast.rs` define tipos/constantes e `grammar.pest` define regras.
A seção de testes explica o auxiliar `verify` e os 28 testes de
front-end/semântica da AST v3, incluindo as regressões desta revisão.

As funções geradas por Pest e Serde pertencem às dependências; o que o projeto
escreve é a gramática, os tipos e os pontos de integração descritos acima.
Consulte o guia do middle-end para a IR, os passes e as transformações posteriores.
