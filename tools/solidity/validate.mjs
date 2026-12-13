// Integração real: Rust -> Solidity -> solc 0.8.20 -> EVM em memória.
// Não abre sockets, não consulta RPC externo e não usa contas/carteiras reais.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { BrowserProvider, ContractFactory, MaxUint256 } from "ethers";
import ganache from "ganache";
import solc from "solc";

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const temporaryDirectory = mkdtempSync(join(tmpdir(), "contrato-solidity-"));
let fixtureId = 0;
let passed = 0;

function check(label, condition) {
  assert.ok(condition, label);
  passed += 1;
  console.log(`ok ${passed} — ${label}`);
}

function translate(source) {
  const path = join(temporaryDirectory, `fixture-${fixtureId++}.contrato`);
  writeFileSync(path, source);
  return execFileSync("cargo", ["run", "--locked", "--quiet", "--", "--sol", path], {
    cwd: projectRoot,
    encoding: "utf8",
    maxBuffer: 8 * 1024 * 1024,
  });
}

function compile(source, label) {
  const input = {
    language: "Solidity",
    sources: { "generated.sol": { content: source } },
    settings: {
      evmVersion: "shanghai",
      outputSelection: { "*": { "*": ["abi", "evm.bytecode.object"] } },
    },
  };
  const result = JSON.parse(solc.compile(JSON.stringify(input)));
  const errors = (result.errors || []).filter(error => error.severity === "error");
  assert.equal(errors.length, 0, `${label}: ${errors.map(error => error.formattedMessage).join("\n")}`);
  return result.contracts["generated.sol"];
}

async function deploy(compiled, name, signer) {
  const artifact = compiled[name];
  assert.ok(artifact, `contrato ${name} presente na saída de solc`);
  const deployed = await new ContractFactory(artifact.abi, artifact.evm.bytecode.object, signer).deploy();
  await deployed.waitForDeployment();
  return deployed;
}

function revertData(error) {
  const candidates = [error.data, error.info?.error?.data, error.error?.data];
  for (const candidate of candidates) {
    if (typeof candidate === "string") return candidate;
    if (candidate && typeof candidate.result === "string") return candidate.result;
  }
  throw error;
}

async function expectRevert(label, operation, contractInterface, expected, panicCode) {
  let reverted = false;
  try {
    await operation();
  } catch (error) {
    const decoded = contractInterface.parseError(revertData(error));
    assert.equal(decoded?.name, expected, `${label}: erro customizado esperado`);
    if (panicCode !== undefined) assert.equal(decoded.args[0], BigInt(panicCode));
    reverted = true;
  }
  check(label, reverted);
}

async function main() {
  check("versão exata de solc 0.8.20", solc.version().startsWith("0.8.20+"));
  const examples = readdirSync(join(projectRoot, "examples")).filter(name => name.endsWith(".contrato")).sort();
  for (const name of examples) {
    const source = readFileSync(join(projectRoot, "examples", name), "utf8");
    compile(translate(source), name);
    check(`compilação completa do exemplo ${name}`, true);
  }

  const eip1193 = ganache.provider({
    logging: { quiet: true },
    chain: { hardfork: "shanghai", chainId: 1337 },
    wallet: { totalAccounts: 4, defaultBalance: 1000, deterministic: true },
  });
  try {
    const provider = new BrowserProvider(eip1193);
    provider.pollingInterval = 10;
    const owner = await provider.getSigner(0);
    const customer = await provider.getSigner(1);
    const outsider = await provider.getSigner(2);
    const ownerAddress = await owner.getAddress();
    const customerAddress = await customer.getAddress();

    const counterSource = readFileSync(join(projectRoot, "examples/contador.contrato"), "utf8");
    const counter = await deploy(compile(translate(counterSource), "contador"), "CS_Contract_Contador", owner);
    check("contador inicia com zero", await counter.cs_fn_consultar() === 0n);
    await (await counter.cs_fn_incrementar()).wait();
    check("contador persiste incremento entre chamadas", await counter.cs_fn_consultar() === 1n);

    const runtimeSource = `contrato Runtime {
      estados { Aberto; Fechado; }
      variavel dono: endereco = "${ownerAddress}";
      variavel total: numero = 0;
      funcao aumentar() { total = total + 1; }
      funcao enviar(valor: numero, destino: endereco) {
        exigir valor > 0;
        aumentar();
        transferir valor para destino;
      }
      funcao consultar() -> numero { retornar total; }
      funcao constante() -> numero { retornar 7; }
      funcao subtracao(a: numero, b: numero) -> numero { retornar a - b; }
      funcao divisao(a: numero, b: numero) -> numero { retornar a / b; }
      funcao soma(a: numero, b: numero) -> numero { retornar a + b; }
      funcao fracao_literal() -> numero { retornar 1 / 2; }
      funcao divisao_literal_zero() -> numero { retornar 1 / 0; }
      funcao overflow_literal() -> numero { retornar 115792089237316195423570985008687907853269984665640564039457584007913129639935 + 1; }
      funcao curto_circuito() -> logico { retornar falso e 1 / 0 > 0; }
      funcao verificar(x: numero) { exigir x > 0; }
      funcao restrita() quando Aberto somente dono { exigir verdadeiro; }
      funcao fechar() quando Aberto somente dono { mudar para Fechado; }
    }`;
    const runtime = await deploy(compile(translate(runtimeSource), "runtime"), "CS_Contract_Runtime", owner);
    const runtimeAddress = await runtime.getAddress();
    check("divisão de literais usa inteiros", await runtime.cs_fn_fracao__literal() === 0n);
    await expectRevert("divisão por zero literal compila e reverte em runtime", () => runtime.cs_fn_divisao__literal__zero.staticCall(), runtime.interface, "Panic", 0x12);
    await expectRevert("overflow literal compila e reverte em runtime", () => runtime.cs_fn_overflow__literal.staticCall(), runtime.interface, "Panic", 0x11);
    check("curto-circuito evita avaliar divisão por zero literal", await runtime.cs_fn_curto__circuito() === false);
    await expectRevert("exigir falso reverte com código", () => runtime.cs_fn_verificar.staticCall(0), runtime.interface, "CS_CondicaoNaoAtendida");
    await expectRevert("subtração negativa reverte com panic 0x11", () => runtime.cs_fn_subtracao.staticCall(0, 1), runtime.interface, "Panic", 0x11);
    await expectRevert("overflow reverte com panic 0x11", () => runtime.cs_fn_soma.staticCall(MaxUint256, 1), runtime.interface, "Panic", 0x11);
    await expectRevert("divisão por zero reverte com panic 0x12", () => runtime.cs_fn_divisao.staticCall(1, 0), runtime.interface, "Panic", 0x12);
    await expectRevert("transferência sem Ether reverte com saldo insuficiente", () => runtime.cs_fn_enviar.staticCall(1, ownerAddress), runtime.interface, "CS_SaldoInsuficiente");
    await expectRevert("autorização rejeita outro chamador", () => runtime.connect(outsider).cs_fn_restrita.staticCall(), runtime.interface, "CS_ChamadorNaoAutorizado");
    await (await runtime.cs_fn_fechar()).wait();
    await expectRevert("guarda rejeita estado atual incorreto", () => runtime.cs_fn_restrita.staticCall(), runtime.interface, "CS_EstadoInvalido");

    const probes = compile(`// SPDX-License-Identifier: MIT
      pragma solidity 0.8.20;
      contract Rejector { receive() external payable { revert("recipient rejected"); } }
      contract Probe {
        address public target;
        bytes public payload;
        bool public attempted;
        bool public accepted;
        bytes public reason;
        function configure(address nextTarget, bytes memory nextPayload) public {
          target = nextTarget; payload = nextPayload; attempted = false; accepted = false; delete reason;
        }
        receive() external payable {
          attempted = true;
          (accepted, reason) = target.call(payload);
        }
      }`, "destinatários de teste");
    const rejector = await deploy(probes, "Rejector", owner);
    const probe = await deploy(probes, "Probe", owner);
    const probeAddress = await probe.getAddress();
    await (await owner.sendTransaction({ to: runtimeAddress, value: 100n })).wait();
    check("receive permite financiar o contrato com Ether real", await provider.getBalance(runtimeAddress) === 100n);
    await expectRevert("destinatário que reverte produz erro de transferência", () => runtime.cs_fn_enviar.staticCall(1, rejector.target), runtime.interface, "CS_TransferenciaFalhou");

    for (const functionName of ["cs_fn_enviar", "cs_fn_aumentar", "cs_fn_consultar", "cs_fn_constante"]) {
      const argumentsForCall = functionName === "cs_fn_enviar" ? [1n, probeAddress] : [];
      const payload = runtime.interface.encodeFunctionData(functionName, argumentsForCall);
      await (await probe.configure(runtimeAddress, payload)).wait();
      const before = await runtime.cs_fn_consultar();
      await (await runtime.cs_fn_enviar(1, probeAddress)).wait();
      check(`tentativa de reentrada alcançou destinatário: ${functionName}`, await probe.attempted());
      check(`trava rejeitou reentrada: ${functionName}`, !await probe.accepted());
      const decoded = runtime.interface.parseError(await probe.reason());
      check(`reentrada usou erro correto: ${functionName}`, decoded?.name === "CS_ChamadaReentrante");
      check(`chamada interna legítima e liberação da trava: ${functionName}`, await runtime.cs_fn_consultar() === before + 1n);
    }

    let deliverySource = readFileSync(join(projectRoot, "examples/entrega_parcial.contrato"), "utf8");
    deliverySource = deliverySource.replaceAll("0x1111111111111111111111111111111111111111", ownerAddress)
      .replaceAll("0x2222222222222222222222222222222222222222", customerAddress);
    const deliverySolidity = translate(deliverySource);
    const delivery = await deploy(compile(deliverySolidity, "entrega"), "CS_Contract_EnvioEntrega", owner);
    const registered = delivery.cs_fn_registrar__envio;
    await expectRevert("entrega não pode ser registrada antes de enviar", () => delivery.cs_fn_registrar__entrega.staticCall(1), delivery.interface, "CS_EstadoInvalido");
    await expectRevert("somente transportadora registra envio", () => delivery.connect(customer).cs_fn_registrar__envio.staticCall(), delivery.interface, "CS_ChamadorNaoAutorizado");
    await (await registered()).wait();
    await (await delivery.cs_fn_registrar__entrega(40)).wait();
    await expectRevert("entrega parcial não permite aceite", () => delivery.connect(customer).cs_fn_aceitar__entrega.staticCall(), delivery.interface, "CS_EstadoInvalido");
    await expectRevert("entrega acima do restante é rejeitada", () => delivery.cs_fn_registrar__entrega.staticCall(61), delivery.interface, "CS_CondicaoNaoAtendida");
    await (await delivery.cs_fn_registrar__entrega(60)).wait();
    await expectRevert("somente cliente aceita entrega completa", () => delivery.cs_fn_aceitar__entrega.staticCall(), delivery.interface, "CS_ChamadorNaoAutorizado");
    await (await delivery.connect(customer).cs_fn_aceitar__entrega()).wait();
    check("cliente aceita entrega completa", true);
    await expectRevert("aceite final não pode se repetir", () => delivery.connect(customer).cs_fn_aceitar__entrega.staticCall(), delivery.interface, "CS_EstadoInvalido");

    // Instrumentação exclusiva do teste: simula uma mudança interna entre a
    // guarda de entrada e a transição protegida, já proibida no fonte atual.
    // Isola a defesa pontual emitida, em vez de passar apenas pela guarda inicial.
    const stateCheck = "if (cs_current_state != CS_State.cs_state_Entregue)";
    const acceptStart = deliverySolidity.indexOf("function cs_body_aceitar__entrega(");
    const firstCheck = deliverySolidity.indexOf(stateCheck, acceptStart);
    const pointCheck = deliverySolidity.lastIndexOf(stateCheck);
    check("política é verificada tanto na entrada quanto no ponto de transição", firstCheck >= acceptStart && pointCheck > firstCheck);
    const staleSource = deliverySolidity.slice(0, pointCheck) +
      "cs_current_state = CS_State.cs_state_Enviado;\n        " + deliverySolidity.slice(pointCheck);
    const staleDelivery = await deploy(compile(staleSource, "instrumentação de estado alterado"), "CS_Contract_EnvioEntrega", owner);
    await (await staleDelivery.cs_fn_registrar__envio()).wait();
    await (await staleDelivery.cs_fn_registrar__entrega(100)).wait();
    await expectRevert("recheck pontual rejeita estado alterado após a guarda de entrada", () => staleDelivery.connect(customer).cs_fn_aceitar__entrega.staticCall(), staleDelivery.interface, "CS_EstadoInvalido");

    console.log(`\n${passed} verificações passaram; compilação 0.8.20 e EVM em memória, sem RPC externo.`);
  } finally {
    await eip1193.disconnect();
  }
}

try {
  await main();
} finally {
  rmSync(temporaryDirectory, { recursive: true, force: true });
}
