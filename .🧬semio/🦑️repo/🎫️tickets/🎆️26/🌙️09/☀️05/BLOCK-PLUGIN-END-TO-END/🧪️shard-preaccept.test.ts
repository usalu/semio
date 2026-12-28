import { expect, test } from "bun:test";
import { Worker } from "node:worker_threads";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const sourceOwner = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts");
const fixture = JSON.parse(readFileSync(new URL("./🧫️shard-preaccept.json", import.meta.url), "utf8"));

test("refusal before worker acceptance returns exact posted admission", async () => {
  const { shardWorkerSource } = await import(pathToFileURL(sourceOwner).href);
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js";
  let source: string = shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", sourceOwner)).href));
  const old = 'kind === "activate" && adoption?.accepted && !adoption.adopted &&';
  if (process.env.SEMIO_PREACCEPT_CANDIDATE === "1") { if (source.split(old).length !== 2) throw Error("candidate guard failed"); source = source.replace(old, 'kind === "activate" && adoption && !adoption.adopted &&'); }
  const worker = new Worker("const { parentPort } = require('node:worker_threads');const self={location:{href:'https://fixture.invalid/worker.js'},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on('message',data=>callback({data}))};WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n" + source, { eval: true });
  const messages: any[] = [], pending = new Map<string, (value: any) => void>();
  worker.on("message", (value: any) => { messages.push(value); if (value.kind === "result") pending.get(value.requestId)?.(value); });
  const send = (value: any) => new Promise<any>(done => { pending.set(value.requestId, done); worker.postMessage(value); });
  const moduleUrl = "data:text/javascript," + encodeURIComponent("export async function createActorApi(a,g,acquire){acquire();return {}};");
  try {
    for (const [index, row] of fixture.cases.entries()) {
      if (row.name === "duplicate-actor") expect((await send({ kind: "activate", requestId: "seed", actorId: "same", activationGeneration: 1n, moduleUrl, originalAdmission: { operation: 100n, generation: 1n } })).ok).toBe(true);
      const requestId = `case-${index}`, activationGeneration = BigInt(row.generation), operation = 200n + BigInt(index), generation = 9n;
      expect((await send({ kind: "activate", requestId, actorId: row.actor, activationGeneration, moduleUrl, originalAdmission: { operation, generation } })).ok).toBe(false);
      await send({ kind: "turn", requestId: `barrier-${index}`, actorId: "missing", activationGeneration: 1n, events: [], budget: {} });
      const proof = messages.filter(message => message.kind === "original-activation-unadopted" && message.requestId === requestId);
      expect(proof).toEqual([{ kind: "original-activation-unadopted", requestId, actorId: row.actor, activationGeneration, operation, generation }]);
    }
  } finally { await worker.terminate(); }
}, 15000);
