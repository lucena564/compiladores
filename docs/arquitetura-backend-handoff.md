# Handoff de arquitetura: backend Solidity

> **Registro histórico:** este documento descreve uma etapa anterior ou o planejamento
> que motivou a revisão; para executar a versão corrigida e estudar as decisões
> implementadas, use o [guia completo](guia-apresentacao.md) e as
> [decisões de Solidity](decisoes-solidity.md). Os comandos antigos abaixo
> podem não corresponder à gramática atual.

> **Estado da implementação:** o front-end atual produz AST v3 e executa
> `verify_program` para validar módulos, imports, escopos e tipos. As seções
> detalhadas sobre IR, passes e linguagem abaixo descrevem a arquitetura legada
> AST v2 e precisam ser revistas antes de orientar a geração Solidity.

## Objetivo deste documento

Este documento prepara o projeto para uma análise e implementação do backend por
uma IA especializada em compiladores. Ele descreve a arquitetura observada no
código atual, o que o compilador já faz, quais contratos o backend pode consumir,
as lacunas que impedem a geração correta de Solidity e as decisões que ainda
precisam ser tomadas.

**Importante:** os itens marcados como “decisão em aberto” não são
funcionalidades nem decisões já tomadas. A IA que projetar o backend deve
explicitar as alternativas, consequências, recomendações e eventuais mudanças
necessárias na linguagem ou na IR antes de implementar.

## Resumo executivo

O projeto, `contrato-simples`, é um compilador/transpilador em Rust para uma
linguagem declarativa em português, com arquivos `.contrato`. A linguagem tem
aparência semelhante a YAML, mas usa uma gramática própria e não é YAML
compatível.

O pipeline atual inclui:

1. análise sintática com Pest e construção da AST v3;
2. resolução de módulos, nomes e funções, escopos léxicos e verificação de tipos
   por `verify_program`.

O CLI emite a AST serializada como JSON apenas depois da validação semântica.
Os passes de CEI, reentrância e IR da AST v2 permanecem isolados e não estão
adaptados. Não há gerador de Solidity, arquivos `.sol`, invocação de `solc`,
geração de ABI/bytecode ou etapa de implantação.

O maior risco de tratar o backend como uma simples tradução instrução a
instrução é que a linguagem de origem ainda não define semântica para vários
conceitos que Solidity exige — por exemplo, visibilidade de funções, acesso a
variáveis de estado e origem dos fundos de `transferir`. Essas decisões devem
ser tratadas como parte do desenho do compilador, não escondidas em templates.

## Motivação e intenção do projeto

Contrato Simples procura expressar contratos pequenos usando comandos em
português e uma estrutura legível por pessoas que não escrevem Solidity
diretamente. O vocabulário restrito também viabiliza análises estáticas antes de
gerar código. O exemplo `cofre.contrato` exercita estados, verificações,
alterações de saldo e transferência; `contador.contrato` e
`cadastro.contrato` cobrem tipos, atribuições e retornos.

A separação em AST e IR procura manter o parser independente das regras de
segurança e do destino de geração. A documentação da etapa 2 declara que o
backend deve depender da IR, e não consultar a tabela de símbolos nem
reinterpretar a AST: [parte2.md](./parte2.md).

O escopo atual é intencionalmente pequeno: não há parâmetros de função,
expressões aritméticas gerais, condicionais, laços, chamadas arbitrárias,
herança, eventos ou declarações explícitas de visibilidade. Assim, o primeiro
backend deve visar fielmente esse subconjunto; não deve supor funcionalidades
que a gramática ainda não permite.

## Arquitetura atual

```text
arquivo .contrato
       |
       v
grammar.pest + Pest
       |
       v
parse() -> Program / AST v3
       |
       v
verify_program()
       |
       +---- erros semânticos com spans -> stderr, exit 1
       |
       `---- CLI: AST v3 em JSON
              |
              `---- [BACKEND A PROJETAR] -> Solidity (.sol)
                              |
                              `---- [FORA DO BACKEND-FONTE]
                                    solc -> ABI/bytecode
```

### Responsabilidades por módulo

| Área | Arquivos | Responsabilidade atual |
|---|---|---|
| Gramática e AST | [grammar.pest](../src/grammar.pest), [ast.rs](../src/ast.rs), [lib.rs](../src/lib.rs) | Reconhece a sintaxe e cria a AST com spans de origem |
| Símbolos e semântica | [symbol_table.rs](../src/symbol_table.rs), [verify.rs](../src/verify.rs) | Pilha de escopos e validação semântica da AST v3 |
| IR e rebaixamento legados | [ir.rs](../src/middle/ir.rs), [lower.rs](../src/middle/lower.rs) | Cria a IR tipada e os metadados para os passes; compilado com `legacy-middle` |
| Pipeline e validação legados | [middle/mod.rs](../src/middle/mod.rs), [validate.rs](../src/middle/validate.rs) | Executa passes em ordem, acumula diagnósticos e confere invariantes da IR; compilado com `legacy-middle` |
| Passes legados | [passes/](../src/middle/passes) | Análise de estados, CEI, reentrância e erros/injeções; compilados com `legacy-middle` |
| Interface CLI | [main.rs](../src/main.rs) | Lê, valida semanticamente e emite AST JSON |
| Testes | [tests/](../tests) | Testes de front-end e semântica por padrão; os testes de middle-end são legados |

O executável é uma CLI e a biblioteca Rust expõe o parser e o verificador. As
interfaces atuais são `parse(&str) -> Result<Program, String>` e
`verify_program(&Program) -> Result<(), Vec<SemanticError>>`. O middle-end da AST
v2 ainda não pode consumir o `Program` atual.

### Interface observável existente

```sh
cargo run -- examples/contador.contrato
cargo test --locked
```

- A CLI valida semanticamente antes de imprimir a AST JSON em stdout.
- Diagnósticos semânticos são emitidos em stderr.
- A CLI atual não aceita `--sol`, caminho de saída, versão de Solidity ou
  opções de compilação Solidity.

## Linguagem e comportamento já implementados

> Esta lista descreve a linguagem e a IR legadas (AST v2), não a gramática
> corrente. Consulte o [README](../README.md) para a linguagem AST v3.

A gramática anterior aceitava:

- contrato nomeado;
- estados opcionais, na ordem de declaração, com o primeiro como inicial;
- variáveis `numero`, `texto`, `logico` e `endereco`, com valor inicial;
- funções sem parâmetros, com retorno opcional e guarda opcional `quando`;
- comandos `definir`, `somar`, `subtrair`, `exigir`, `transferir`,
  `mudar para` e `retornar`;
- comparações `igual a`, `diferente de`, `maior que`, `menor que`,
  `maior ou igual a` e `menor ou igual a`;
- números decimais não negativos, textos, booleanos e referências a nomes;
- comentários com `#`, textos Unicode e finais de linha LF/CRLF.

Não há construções de controle de fluxo; cada função é uma lista linear de
passos. Se existir um `retornar`, o middle-end rejeita passos que venham depois
dele. Uma função que declara retorno precisa ter pelo menos um `retornar`.

## Contrato disponível para o backend: IR atual

O backend deve consumir `ContratoIR`, definido em
[ir.rs](../src/middle/ir.rs), somente após
`middle::analyze()` retornar sucesso. A IR tem versão própria (`versao_ir: 1`)
e inclui:

- nome do contrato;
- estados com ordem e spans; primeiro estado declarado é o inicial;
- variáveis com nome, tipo, valor inicial já representado como operando tipado;
- funções com nome, guarda opcional, tipo de retorno opcional, mutabilidade,
  flag `protegida_contra_reentrancia`, instruções e spans;
- catálogo de erros usados;
- flag `trava_reentrancia`;
- lista de passes aplicados;
- origem no arquivo fonte.

As operações atuais da IR são:

| Operação | Categoria | O que representa |
|---|---|---|
| `Exigir` | Verificação | Condição booleana ou comparação tipada |
| `ExigirEstado` | Verificação | Guarda injetada a partir de `quando:` |
| `Atribuir` | Efeito | Atribuição a variável |
| `Somar` | Efeito | Soma numérica em variável |
| `Subtrair` | Efeito | Subtração numérica de variável |
| `MudarEstado` | Efeito | Transição para estado declarado |
| `Transferir` | Interação | Envio de valor numérico a endereço |
| `Retornar` | Retorno | Retorno de operando |

Operandos contêm valor e tipo resolvido. `Type` é `Numero`, `Texto`, `Logico`
ou `Endereco`. `Value` é número em representação textual, texto, booleano ou
referência nominal. Comparações têm operandos tipados, operador e forma
booleana/comparativa.

Cada instrução também carrega `categoria`, `injetada`, `erro` opcional e span.
O campo `injetada` distingue operações criadas pelo compilador de operações
escritas no `.contrato`. Um `ErroLocal` contém classe do erro e código único
atribuído pelo passe de erros. O catálogo pode conter:
`EstadoInvalido`, `CondicaoNaoAtendida`, `SaldoInsuficiente`,
`TransferenciaFalhou` e `ChamadaReentrante`.

### Transformações e garantias dos passes

O pipeline está registrado em [passes/mod.rs](../src/middle/passes/mod.rs);
a execução e a validação ficam em [middle/mod.rs](../src/middle/mod.rs).

1. **Tipagem e resolução de nomes:** executa `verify_ir` na AST e depois
   `lower` para construir a IR. Há verificação de compatibilidade de tipos,
   identificadores, estados, assinaturas de retorno e literais de endereço.
2. **Máquina de estados:** valida declarações e transições, calcula estados
   alcançáveis e injeta `ExigirEstado` no início de cada função com `quando`.
3. **CEI:** rejeita verificações depois de efeitos/interações, efeitos depois de
   interações e passos posteriores a retorno. Também calcula `pure`/`view`/
   mutabilidade de escrita na IR.
4. **Reentrância:** marca como protegidas as funções que contêm `Transferir` e
   liga `trava_reentrancia` no contrato se alguma função for marcada. Emite
   avisos para certas transferências.
5. **Tratamento de erros:** injeta verificação de saldo antes de `Subtrair`
   quando não há uma equivalente; associa erros aos pontos de reversão e
   monta o catálogo.
6. **Validação da IR:** verifica invariantes estruturais e garantias de cada
   passe depois das transformações.

O middle-end é análise estática sobre o modelo representável pela linguagem.
Não é uma prova geral de segurança Solidity/EVM, não modela chamadas arbitrárias
nem resolve cenários que a linguagem não representa.

## O que falta: lacunas do backend e do contrato semântico

As lacunas abaixo devem orientar o desenho. “Obrigatória para `.sol`” significa
que o gerador precisa tomar uma decisão ou rejeitar casos; não significa que a
linguagem precise necessariamente suportar a funcionalidade.

### 1. Decisões de semântica antes de gerar código

| Tema | Lacuna atual | Pergunta que o projeto precisa responder |
|---|---|---|
| Versão-alvo | Nenhum `pragma` nem versão-alvo definida | Qual intervalo/versão de Solidity é o mínimo suportado? Como isso será fixado em testes? |
| Visibilidade | A linguagem não declara `public`, `external`, `internal` ou `private` | Quem pode chamar funções geradas? Como o projeto pretende expor leitura/escrita? |
| Variáveis de estado | Não há declaração de visibilidade nem de mutabilidade/constância | As variáveis são privadas, públicas com getter ou outra forma? |
| Inicialização | O primeiro estado é designado inicial; variáveis guardam valores iniciais | O estado será inicializado explicitamente? Como lidar com estado vazio? Como ordenar inicializadores? |
| Inicializadores por referência | A tipagem pode aceitar referências em inicializadores | Referências para outra variável de estado são permitidas? Se sim, são inicializadas no construtor em ordem definida? |
| Origem dos fundos | `Transferir` pode enviar Ether, mas a linguagem não declara recebimento de Ether nem função `payable` | Como o contrato recebe fundos? É permitido gerar `receive`/`fallback` automaticamente, ou o usuário deve declarar uma operação de depósito? |
| Saldo numérico e saldo EVM | Uma variável `numero` chamada `saldo` não é o mesmo que `address(this).balance` | `Transferir 100` envia Ether do contrato, mas qual regra garante que o contrato tem fundos? A variável precisa corresponder ao saldo EVM ou é apenas contabilidade da aplicação? |
| Semântica de transferência | A documentação sugere `.call{value: ...}`; a IR não especifica o mecanismo EVM | Definir semântica de sucesso/falha, reentrância, envio de zero e comportamento de fallback do destinatário. |
| Endereço de destino | IR tipa `Endereco`, sem diferenciar `address` de `address payable` | Qual tipo Solidity representa destino de valor e como converter/verificar endereços? |
| Erros customizados | A IR traz nomes, parâmetros e descrição; alguns erros têm payload implícito na operação | Definir assinatura final, codificação de argumentos, nomes sem colisão e expressão de `revert` para cada ponto. |
| Mutabilidade | A IR tem `Pura`, `Leitura`, `Escrita` | Confirmar mapeamento para `pure`, `view`, ausência de mutabilidade e como a guarda de estado afeta o cálculo. |
| Nome de contrato/função/estado/variável | Gramática valida identificadores próprios, não todos os identificadores reservados de Solidity | Rejeitar nomes inválidos no backend ou renomeá-los deterministicamente? Como expor mapeamento entre nomes de origem e destino? |
| Comparação de texto | `exigir x igual a y` é tipável para texto, mas Solidity não oferece comparação direta de `string` | Definir uma tradução semântica adequada (ou restringir comparação/alterar linguagem). Não emitir comparação que não compile. |
| Literais numéricos | Parser aceita números sem limite e IR os preserva como texto | `numero` será `uint256`? Onde validar limite e overflow? Qual diagnóstico para literal fora do domínio do destino? |
| Aritmética | Solidity >=0.8 tem overflow checked; a IR não traz política explícita para soma | O overflow deve usar comportamento Solidity padrão, erro customizado ou semântica diferente? |
| Semântica de identificadores | AST mantém referências nominais; IR mantém `Value::Referencia(String)` | O emissor deve distinguir referência a storage, estado e literal por tipo e símbolo sem reanalisar fonte? A IR atual não contém um ID de símbolo dedicado. |
| Construtor e ABI | Não há construtor, parâmetros ou especificação de interface | A primeira entrega produz somente fonte compilável? Há expectativa de API pública/ABI? |
| Licença e proveniência | Não há cabeçalho Solidity definido | Será emitido `SPDX-License-Identifier`? Qual política de licença? |

### 2. Componentes de geração ainda inexistentes

Não existe módulo backend no projeto. A implementação deve desenhar e testar,
no mínimo, os seguintes componentes:

1. **Contrato de entrada do gerador:** receber somente IR validada, verificar a
   versão da IR e retornar erro estruturado para versão/campo não suportado.
   Não usar `expect`/panic para erros de entrada ou limitações semânticas.
2. **Validação de emitibilidade:** verificar aspectos que o middle-end ainda não
   valida para Solidity, como intervalo de números, identificadores reservados,
   comparações de texto e inicializadores não suportados. Falhar com diagnóstico
   associado ao span original, não emitir Solidity parcialmente incorreto.
3. **Mapeamento de nomes e tipos:** definir transformação de `numero`, `texto`,
   `logico`, `endereco`, estados, variáveis e funções; proteger contra palavras
   reservadas, colisões entre nomes originais e nomes gerados, e identificadores
   auxiliares do backend.
4. **Emissor de expressões e literais:** renderizar valores, referências,
   comparações, strings Unicode/escapes e condições com parênteses corretos e
   precedência inequívoca.
5. **Emissor de declaração:** `pragma`, cabeçalho do contrato, erros customizados,
   enum/estado, storage e inicializadores conforme decisões de semântica.
6. **Emissor de funções e instruções:** assinatura, visibilidade, mutabilidade,
   guarda, corpo, operação, retorno e erros customizados.
7. **Suporte à trava de reentrância:** emitir trava/modificador seguro ou
   estratégia equivalente, somente depois de resolver a abrangência correta da
   proteção (ver “limites de segurança” abaixo).
8. **Formatação e saída:** indentação/determinismo, escrita segura do `.sol`,
   stdout/stderr, caminho de saída e comportamento quando o arquivo já existe.
9. **Integração da CLI:** definir opções de geração, por exemplo saída `.sol`
   para um arquivo ou stdout, sem quebrar os dois modos JSON atuais.
10. **Validação com compilador Solidity:** compilar as saídas geradas com a
    versão-alvo fixada e transformar erros de compilação em falhas de teste
    acionáveis.

Uma possível separação interna para discutir — não é arquitetura já adotada —
seria `middle::analyze` seguido por um módulo `backend::solidity`, com
sub-responsabilidades para validar emitibilidade, mapear nomes/tipos, renderizar
expressões e serializar o contrato. A IA de projeto deve avaliar se esse corte
é simples o bastante para o escopo pequeno, evitando criar abstrações
desnecessárias.

### 3. Mapeamento de operações a definir

A tabela abaixo indica os elementos que o backend deve cobrir; as formas
Solidity são ilustrativas, não contratos aprovados.

| IR/metadata | Saída necessária | Questão ou cuidado |
|---|---|---|
| `ContratoIR.nome` | `contract ...` | Validar/escapar nome e evitar colisões |
| `estados` | Enum e variável de estado ou representação equivalente | Estado inicial, visibilidade e nome da variável de estado ainda não definidos |
| `VariavelIR` | Declaração de storage e valor inicial | Tipo, visibilidade, referência no initializer e limites do literal |
| `ExigirEstado` | Comparação contra estado atual e revert | Seleção do estado atual e argumentos do erro |
| `Exigir` | Condição e revert no caso falso | Comparação de `string`, erro local e valor do código |
| `Atribuir` | Atribuição | Lado esquerdo deve mapear só para storage válido |
| `Somar` | Soma | Overflow, `uint256` e referências |
| `Subtrair` | Subtração após check injetado | Não duplicar check; garantir associação do erro correto |
| `MudarEstado` | Atualização do estado | Preservar enum e nomes mapeados |
| `Transferir` | Envio para endereço e tratamento de retorno | Fundos, `payable`, `.call`, fallback, CEI e proteção |
| `Retornar` | `return` | Tipo e compatibilidade da assinatura |
| `Mutabilidade` | `pure`/`view`/sem modificador | Ser aceito pelo compilador Solidity para todo corpo emitido |
| `ErroLocal` / `ContratoIR.erros` | `error ...;` e `revert ...(...)` | Assinaturas e argumentos por ponto de falha |
| `trava_reentrancia` / flag por função | Storage de trava e modificador/código equivalente | Abrangência da defesa e colisão com identificadores do usuário |

### 4. Limites e questões de segurança que o backend não deve mascarar

- **A proteção contra reentrância atual é estreita.** O passe
  [reentrancy.rs](../src/middle/passes/reentrancy.rs) marca como protegidas as
  funções que contêm `Transferir`. Isso não prova que todas as funções
  externamente chamáveis que alteram estado estejam protegidas durante uma
  chamada externa. Por exemplo, uma função sem transferência pode alterar
  estado enquanto uma chamada externa está em andamento. O backend não deve
  anunciar proteção global contra reentrância sem uma regra de abrangência
  comprovada; a análise pode precisar ser fortalecida antes da emissão.
- **CEI é uma regra estática sobre as instruções representadas**, não uma
  garantia geral de segurança do contrato gerado. Mudanças na semântica de
  `Transferir` ou adição de chamadas externas exigirão rever o passe.
- **`transferir` não cria uma entrada de fundos.** Sem uma regra `payable`,
  `receive`, função de depósito ou outra fonte definida, contratos que tentem
  enviar Ether podem não ter fundos. Uma variável de contabilidade não deposita
  Ether no contrato.
- **Falha de envio é observável e deve ser preservada.** A IR associa
  `Transferir` a `TransferenciaFalhou`; a geração precisa checar o resultado
  da chamada EVM e executar o erro correto.
- **`ChamadaReentrante` está no catálogo quando a trava é ativada**, mas não é
  erro ligado a uma instrução individual da lista; é acionado pela trava que o
  backend ainda precisaria gerar.
- **Erros/overflow fora do catálogo:** soma pode reverter por overflow segundo
  as regras Solidity, mas a IR não lhe atribui `TipoErro`. Decidir se o panic
  padrão é aceitável ou se a linguagem precisa de erro próprio.
- **Endereços:** validação atual exige texto `0x` mais 40 dígitos hexadecimais,
  mas não define checksum, proíbe endereço zero ou resolve política de
  permissões.
- **Entradas forjadas pela biblioteca:** tipos públicos da AST/IR permitem
  construção programática. O backend deve validar a IR recebida ou aceitar
  somente o resultado validado de `analyze`, com fronteira de API explícita.

As limitações acima são fatos sobre o alcance atual ou questões identificadas;
não equivalem a uma auditoria de segurança completa.

## Critérios propostos para considerar a primeira etapa de backend concluída

Estes critérios são um ponto de partida para discussão e devem ser ajustados
pela IA de compiladores:

1. Há um caminho documentado e determinístico de `.contrato` válido até texto
   Solidity `.sol`.
2. Toda operação da IR validada é emitida, ou rejeitada explicitamente quando
   sua semântica estiver fora do contrato suportado; nenhum nó é ignorado
   silenciosamente.
3. A geração não depende de reler o `.contrato` nem de reinterpretar a AST.
4. Todos os exemplos válidos do repositório geram Solidity que compila com a
   versão-alvo fixada.
5. Exemplos inválidos continuam falhando antes de produzir código-fonte
   aparentemente bem-sucedido.
6. Há testes de saída para cada operação, tipo, erro, guarda, estado, mutabilidade
   e cenários de nomes/strings/limites.
7. Testes exercitam pontos de falha do código gerado, particularmente guarda de
   estado, `exigir`, saldo insuficiente, falha de transferência e trava.
8. A suíte mantém os testes atuais de front-end e middle-end.
9. A CLI documenta como escolher a saída `.sol`, seu destino e como erros afetam
   a criação do arquivo.
10. O projeto distingue claramente geração de Solidity (fonte) de compilação
    Solidity (ABI/bytecode) e implantação.

## Plano de trabalho para a IA especializada

Peça à IA para trabalhar em etapas, retornando decisões e evidências:

### Etapa A — Revisar o contrato fonte/IR

- Ler `README.md`, `docs/parte2.md`, `src/ast.rs`,
  `src/middle/ir.rs`, `src/middle/lower.rs`, todos os passes e
  `src/middle/validate.rs`.
- Confirmar cada lacuna deste documento contra as estruturas reais.
- Listar mudanças necessárias na gramática, AST, verificador ou IR para preservar
  semântica e segurança; não começar pelo template Solidity.

### Etapa B — Propor decisões de semântica

- Responder explicitamente às decisões da seção “Decisões de semântica”.
- Para cada resposta, separar: escolha recomendada, alternativas, impacto no
  usuário, impacto na IR e casos que serão rejeitados.
- Resolver em especial a relação entre `saldo` declarado e Ether real, a
  recepção de Ether, visibilidade externa e abrangência da trava.
- Não assumir que os exemplos/documentação definem completamente esses
  contratos.

### Etapa C — Especificar o backend

- Definir entrada/saída e erros da API Rust do backend.
- Descrever a tradução completa de cada nó IR para Solidity.
- Definir política para nomes reservados/colisões, literais, versão, erros e
  saída determinística.
- Especificar o conjunto de testes golden e testes de compilação/execução.

### Etapa D — Implementar incrementalmente

- Implementar primeiro a validação de emitibilidade e o menor subconjunto que
  cubra `contador.contrato` e `cadastro.contrato`.
- Acrescentar estados, verificações, subtração, transferência, erros e proteção
  somente após definir suas semânticas e testes.
- Integrar a CLI sem remover as saídas AST/IR.
- Validar com `cargo test --locked --features legacy-middle` e com `solc` da versão-alvo.

### Etapa E — Relatar limites residuais

- Informar exemplos aceitos, Solidity emitido e compilador/versão usados.
- Informar quaisquer nós IR ou valores ainda sem suporte.
- Separar “gera fonte”, “fonte compila”, “comportamento testado” e
  “segurança avaliada”; não afirmar equivalência ou segurança sem evidência
  correspondente.

## Evidência automatizada observada

No estado analisado, `cargo test --locked --features legacy-middle` passou com
**37 testes**: 7 de front-end, 10 de símbolos/tipagem e 20 de middle-end. Esses testes não verificam
geração nem compilação Solidity porque o backend ainda não existe.

O inventário de exemplos está em [examples/](../examples/); o roteiro manual de
validação do middle-end está em
[fluxo_teste_parte2.md](./fluxo_teste_parte2.md).
