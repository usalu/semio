/** 💥️ A guest that trapped is retired: the worker names it terminal so the client rebuilds it, while a refusal leaves it alive. */
import { test, expect } from "bun:test";
import { pathToFileURL } from "node:url";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { KernelOriginalBootstrapStock, originalBootstrapStockFromWire } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { originalOperationWorkerSource } from "../../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🎟️retained-turn/🟦️.ts";
import { turnBootstrapCompositionFixture as stockFixture } from "@semio-tech/framework-actor/testing/fixtures";

type Case = { readonly id: string; readonly request: "turn" | "codec"; readonly thrown: "trap" | "error"; readonly terminal: boolean };
type Reply = { readonly kind: string; readonly requestId?: string; readonly ok?: boolean; readonly error?: string; readonly terminalActor?: { readonly actorId: string } };

const UNREACHABLE_MODULE = [0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0, 7, 5, 1, 1, 116, 0, 0, 10, 5, 1, 3, 0, 0, 11];

test("a trapped guest is terminal and a refusing guest is not", async () => {
  const { cases } = JSON.parse(readFileSync(new URL("./🧫️cases.json", import.meta.url), "utf8")) as { readonly cases: readonly Case[] };
  const engine = new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(UNREACHABLE_MODULE))).exports.t as () => void;
  expect(engine).toThrow(WebAssembly.RuntimeError);
  const { shardWorkerSource } = await import(/* @vite-ignore */ new URL("../../🧵️shard-worker-source/🟦️.ts", import.meta.url).href);
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js";
  const worker_source = shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw Error("An original caller artifact directory is required");
  mkdirSync(artifacts, { recursive: true });
  const directory = mkdtempSync(join(artifacts, "guest-trap-"));
  const module = join(directory, "📜️script.ts");
  writeFileSync(module, originalOperationWorkerSource() + `
export async function createActorApi(actorId, activationGeneration, admission, clock, returned) {
  const originalSource = new OriginalOperationSource(admission, clock);
  const trap = new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(${JSON.stringify(UNREACHABLE_MODULE)}))).exports.t;
  const run = () => { if (actorId.endsWith("trap")) trap(); throw new Error("refused"); };
  return { originalSource, isTerminalPollError: () => false, poll: async () => run(), codec: async () => run() };
}`);
  const { Worker } = await import("node:worker_threads");
  const pool = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(stockFixture));
  const worker = new Worker(
    "const { parentPort } = require('node:worker_threads'); const self = { location: { href: 'https://trap-test.invalid/worker.js' }, postMessage: value => parentPort.postMessage(value), addEventListener: (type, listener) => { if (type === 'message') parentPort.on('message', data => listener({ data })); } }; globalThis.self = self;\n" + worker_source,
    { eval: true },
  );
  const pending = new Map<string, (reply: Reply) => void>();
  worker.on("message", (reply: Reply) => { if (reply.kind === "result" && reply.requestId) pending.get(reply.requestId)?.(reply); });
  const send = (data: { readonly requestId: string } & Record<string, unknown>) => new Promise<Reply>((resolve) => { pending.set(data.requestId, resolve); worker.postMessage(data); });
  try {
    for (const [index, entry] of cases.entries()) {
      const actor = { actorId: `${entry.id}-${entry.thrown}`, activationGeneration: BigInt(index + 1) };
      const activation = await send({ kind: "activate", requestId: `${entry.id}-a`, ...actor, moduleUrl: pathToFileURL(module).href, assets: [], originalAdmission: pool.admit() });
      expect(activation.ok, activation.error).toBe(true);
      const reply = await send({ kind: entry.request, requestId: `${entry.id}-r`, ...actor, events: [], budget: {}, request: {} });
      expect(reply.ok, entry.id).toBe(false);
      expect(reply.terminalActor !== undefined, entry.id).toBe(entry.terminal);
      const after = await send({ kind: "turn", requestId: `${entry.id}-n`, ...actor, events: [], budget: {} });
      expect(after.error?.includes("actor-poll.terminal"), entry.id).toBe(entry.terminal);
    }
  } finally {
    await worker.terminate();
    rmSync(directory, { recursive: true, force: true });
  }
}, 30_000);
