# Contrato Simples — front-end e validação semântica

Contrato Simples é uma linguagem em português, com blocos delimitados por chaves,
destinada à especificação de contratos e bibliotecas. O front-end em Rust reconhece
arquivos `.contrato`, produz uma AST v3 e valida nomes, escopos e tipos antes de
emitir JSON. O middle-end legado ainda depende da AST v2 e permanece isolado
enquanto seus passes avançados são adaptados. A geração de Solidity é uma etapa
posterior.

Os documentos de etapas anteriores e o handoff do backend ainda registram
decisões da arquitetura anterior e estão sendo atualizados para a AST v3.

```text
contrato Contador {
  variavel total: numero = 0;

  funcao incrementar() {
    total = total + 1;
  }

  funcao consultar() -> numero {
    retornar total;
  }
}
```

## Executar

A execução requer Rust e Cargo na versão estável. Na primeira compilação, Cargo
baixa as dependências; `Cargo.lock` registra as versões utilizadas.

```sh
cargo run -- examples/contador.contrato
cargo run -- examples/cadastro.contrato
cargo test --locked
```

O comando `--ir` não está disponível nesta fase: o middle-end legado ainda usa
tipos da AST v2. A validação semântica atual está em `src/verify.rs`; CEI,
reentrância e geração de IR ficam para a adaptação do middle-end.

Para salvar a AST após uma execução bem-sucedida:

```sh
mkdir -p output
cargo run -- examples/contador.contrato > output/contador.ast.json
```

A AST é emitida em stdout. Os diagnósticos são emitidos em stderr, com código
de saída 1 em caso de falha.
O comando com redirecionamento pode criar arquivo vazio se houver erro: confira
o código de saída antes de consumir a AST.

## Regras da linguagem

| Construção | Forma atual |
|---|---|
| Biblioteca | `biblioteca Nome { ... }` |
| Contrato | `contrato Nome { ... }` |
| Import | `importar Nome;` dentro do contrato |
| Variável de estado | `variavel nome: tipo = expressao;` |
| Função | `funcao nome(param: tipo) -> tipo { ... }` |
| Variável local | `variavel nome: tipo = expressao;` |
| Atribuição | `nome = expressao;` |
| Condicional | `se expressao { ... } senao { ... }` |
| Laço | `enquanto expressao { ... }` |
| Verificação | `exigir expressao;` |
| Transferência | `transferir valor para destino;` |
| Retorno | `retornar expressao;` ou `retornar;` |
| Chamada | `funcao(argumentos)` ou `Modulo.funcao(argumentos)` |

Tipos: `numero`, `texto`, `logico` e `endereco`. Expressões incluem literais,
identificadores, chamadas, `-`/`nao` unários, `*`/`/`, `+`/`-`, comparações
(`==`, `!=`, `<`, `<=`, `>` e `>=`) e operadores lógicos `e`/`ou`, respeitando
precedência convencional da gramática. Blocos usam `{}`; comandos terminam em
`;`. Comentários começam com `#`.

## Organização

| Arquivo | Responsabilidade |
|---|---|
| `src/grammar.pest` | Vocabulário e gramática; gera o parser |
| `src/lib.rs` | Entrada pública e construção da AST |
| `src/ast.rs` | AST v3: programa, módulos, declarações, statements e expressões |
| `src/symbol_table.rs` | Tabela de símbolos com escopos léxicos e assinaturas |
| `src/verify.rs` | Validação semântica da AST v3 (`verify_program`) |
| `src/middle/` | Middle-end legado ainda não adaptado à AST v3 |
| `src/main.rs` | CLI de leitura de arquivo e saída JSON |
| `examples/` | Exemplos atuais de contador e cadastro |
| `tests/` | Testes de front-end e semântica; testes do middle-end legado ficam isolados |
| `docs/etapa-1.md` | Análise, planejamento e limites da etapa 1 |
| `docs/parte2.md` | Middle-end: passes, regras e decisões da etapa 2 |
| `docs/fluxo_teste_parte2.md` | Roteiro de teste manual do middle-end |
| `docs/arquitetura-backend-handoff.md` | Arquitetura atual, lacunas e decisões para o backend Solidity |

A CLI emite a AST apenas após `verify_program` validar módulos, imports,
declarações, referências, chamadas, operadores, tipos e retornos. Os passes
avançados de segurança ainda não estão adaptados à AST v3.

O parser é gerado automaticamente com Pest, que reúne reconhecimento léxico e
sintático em uma gramática PEG. Essa escolha adapta a previsão do relatório de
um scanner por expressões regulares e de uma gramática livre de contexto.
