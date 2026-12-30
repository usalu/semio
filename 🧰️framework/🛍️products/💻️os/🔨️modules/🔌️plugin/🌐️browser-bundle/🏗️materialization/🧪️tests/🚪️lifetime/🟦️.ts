/** 🚪️ Actual OS worker preserves source admission and activation lifetime through delayed disposal. */
import { test, expect } from "bun:test";
import { pathToFileURL } from "node:url";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import Ajv from "ajv";
import { KernelOriginalBootstrapStock, originalBootstrapStockFromWire } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { originalOperationWorkerSource, type OriginalOperationReceipt } from "../../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🎟️retained-turn/🟦️.ts";
import { turnBootstrapCompositionFixture as stockFixture, retainedTurnBootstrapSchema as stockSchema, actorLifetimeFixtureUrl } from "@semio-tech/framework-actor/testing/fixtures";

test("actor instance close worker activation preserves the new generation across a delayed dispose", async () => {
    const { readFileSync } = await import("node:fs");
    const materializeSpecifier = new URL("../../🧵️shard-worker-source/🟦️.ts", import.meta.url).href;
    const { shardWorkerSource } = await import(/* @vite-ignore */ materializeSpecifier);
    const fixture = JSON.parse(readFileSync(actorLifetimeFixtureUrl, "utf8"));
    const prior = BigInt(fixture.reopen.prior.activationGeneration);
    const current = prior + 1n;
    expect(new Ajv({ strict: true }).validate(stockSchema, stockFixture)).toBe(true);
    const pool = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(stockFixture));
    const original = new Map([[prior, pool.admit()], [current, pool.admit()]]);
    const { Worker } = await import("node:worker_threads");
    type Message = { readonly kind: string; readonly requestId?: string; readonly ok?: boolean; readonly value?: unknown; readonly error?: string; readonly activationGeneration?: bigint; readonly receipt?: OriginalOperationReceipt; readonly sourceClosed?: boolean };
    const pending = new Map<string, { resolve: (value: Message) => void; reject: (error: unknown) => void }>();
    const closed = new Map<bigint, () => void>();
    let receipts = 0;
    const emitted = shardWorkerSource();
    const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js";
    expect(emitted.split(JSON.stringify(clocks)).length).toBe(2);
    const nodeWorker = emitted.replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));
    const worker = new Worker(
      "const { parentPort } = require('node:worker_threads'); const self = { location: { href: 'https://lifecycle-test.invalid/worker.js' }, postMessage: value => parentPort.postMessage(value), addEventListener: (_, callback) => parentPort.on('message', data => callback({ data })) }; const WebAssembly = { Suspending: function(){}, promising: function(){} };\n" +
        nodeWorker,
      { eval: true },
    );
    worker.on("message", (message: Message) => {
      if (message.kind === "original-turn-receipt") {
        pool.receive(original.get(message.activationGeneration!)!, message.receipt!);
        receipts++;
      }
      if (message.kind === "original-source-close" && message.sourceClosed) {
        pool.returnClosed(original.get(message.activationGeneration!)!, true);
        closed.get(message.activationGeneration!)?.();
        closed.delete(message.activationGeneration!);
      }
      if (message.kind !== "result" || !message.requestId) return;
      const waiting = pending.get(message.requestId);
      if (waiting) {
        pending.delete(message.requestId);
        waiting.resolve(message);
      }
    });
    worker.on("error", (error) => {
      for (const waiting of pending.values()) waiting.reject(error);
      pending.clear();
    });
    const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
    if (!artifacts) throw Error("An original caller artifact directory is required");
    mkdirSync(artifacts, { recursive: true });
    const directory = mkdtempSync(join(artifacts, "lifetime-"));
    const module = join(directory, "📜️script.ts");
    writeFileSync(module, originalOperationWorkerSource() + `
export async function createActorApi(actorId, activationGeneration, acquireOriginal, clock) {
  const { admission, returned } = acquireOriginal();
  const originalSource = new OriginalOperationSource(admission, clock);
  const receive = () => {
    const turn = originalSource.issue();
    const receipt = { input: turn.input, spent: { copiedItems: 1, copiedBytes: 0, retainedCapacityBytes: 0, releasedBytes: 0 }, workUnitsSpent: 1 };
    originalSource.receive(receipt);
    returned.receipt(receipt);
  };
  return {
    originalSource,
    poll: async () => { receive(); return { actorId, activationGeneration }; },
    closeOriginal: async () => { receive(); originalSource.close(); return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: true }; }
  };
}`);
    const moduleUrl = pathToFileURL(module).href;
    const send = (data: unknown, requestId: string): Promise<Message> =>
      new Promise((resolve, reject) => {
        pending.set(requestId, { resolve, reject });
        worker.postMessage(data);
      });
    const dispose = (activationGeneration: bigint) => new Promise<void>(resolve => {
      closed.set(activationGeneration, resolve);
      worker.postMessage({ kind: "dispose", actorId: "same", activationGeneration });
    });
    try {
      const activation = await send({ kind: "activate", requestId: "a1", actorId: "same", activationGeneration: prior, moduleUrl, assets: [], originalAdmission: original.get(prior) }, "a1");
      expect(activation, activation.error).toMatchObject({ ok: true });
      expect((await send({ kind: "turn", requestId: "t1", actorId: "same", activationGeneration: prior, events: [], budget: {} }, "t1")).value).toEqual({ actorId: "same", activationGeneration: prior });
      await dispose(prior);
      expect(await send({ kind: "activate", requestId: "a2", actorId: "same", activationGeneration: current, moduleUrl, assets: [], originalAdmission: original.get(current) }, "a2")).toMatchObject({ ok: true });
      worker.postMessage({ kind: "dispose", actorId: "same", activationGeneration: prior });
      expect((await send({ kind: "turn", requestId: "t2", actorId: "same", activationGeneration: current, events: [], budget: {} }, "t2")).value).toEqual({ actorId: "same", activationGeneration: current });
      expect((await send({ kind: "frame", requestId: "f-old", actorId: "same", activationGeneration: prior, frame: { kind: "Register", actor: "same" } }, "f-old")).error).toMatch(/actor-lifecycle\.activation-mismatch/);
      expect(await send({ kind: "frame", requestId: "f-current", actorId: "same", activationGeneration: current, frame: { kind: "Register", actor: "same" } }, "f-current")).toMatchObject({ ok: true });
      expect((await send({ kind: "activate", requestId: "old", actorId: "old", activationGeneration: prior, moduleUrl, assets: [], originalAdmission: original.get(prior) }, "old")).ok).toBe(false);
      await dispose(current);
      expect(pool.liveSources).toBe(0);
      expect(receipts).toBe(4);
      expect(closed.size).toBe(0);
    } finally {
      await worker.terminate();
      rmSync(directory, { recursive: true, force: true });
    }
  }, 15_000);


test("actual generated component bridge embeds its defining operation admission without imports or owner reconstruction",async()=>{
 const {pluginComponentBridgeSource}=await import("../../🌉️component-bridge-source/🟦️.ts"),{readFileSync}=await import("node:fs"),ts=await import("typescript"),{runInNewContext}=await import("node:vm"),source=pluginComponentBridgeSource("component"),syntax=ts.createSourceFile("generated-bridge.js",source,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),names=["admitActorCodecRequestV1","admitActorCodecAnswerV1","codecAnswer"],arms=syntax.statements.filter(node=>ts.isVariableStatement(node)&&node.declarationList.declarations.some(declaration=>ts.isObjectBindingPattern(declaration.name)&&declaration.name.elements.some(element=>ts.isIdentifier(element.name)&&names.includes(element.name.text)))).map(node=>node.getText(syntax));expect(arms).toHaveLength(1);expect(ts.preProcessFile(arms.join("\n"),true,true).importedFiles).toHaveLength(0);
 const runtime=runInNewContext(arms.join("\n")+";({codecAnswer,admitActorCodecRequestV1,admitActorCodecAnswerV1})") as {admitActorCodecRequestV1:(value:unknown)=>unknown;codecAnswer:(codec:unknown,request:unknown)=>Promise<any>;admitActorCodecAnswerV1:(operation:string,value:unknown)=>unknown},foreign=runInNewContext('({hash:new Uint8Array([1,2]),pair:{pack:new Uint8Array([3]),spr:new Uint8Array([4])},mirror:["body","history"]})') as {hash:Uint8Array;pair:{pack:Uint8Array;spr:Uint8Array};mirror:readonly[string,string]};expect(foreign.hash instanceof Uint8Array).toBe(false);
 const codec={packSchemaHash:async()=>foreign.hash,genesis:async()=>foreign.pair,printMirror:async(_kind:string,value:unknown)=>{expect(value).toBe(foreign.pair);return foreign.mirror;}};for(const[request,owner]of[[{operation:"pack-schema-hash",artifactKind:"probe"},foreign.hash],[{operation:"genesis",artifactKind:"probe",documentId:"document"},foreign.pair],[{operation:"print-mirror",artifactKind:"probe",pair:foreign.pair},foreign.mirror]]as const){expect(runtime.admitActorCodecRequestV1(request)).toBe(request);const answer=await runtime.codecAnswer(codec,request);expect(answer.ok).toBe(owner);expect(runtime.admitActorCodecAnswerV1(request.operation,answer)).toBe(answer);}let reads=0,calls=0;const hostile={operation:"pack-schema-hash",get artifactKind(){reads++;return"probe";}};await expect(runtime.codecAnswer({packSchemaHash:async()=>{calls++;return foreign.hash;}},hostile)).rejects.toThrow("actor-codec.request");await expect(runtime.codecAnswer({packSchemaHash:async()=>{calls++;return foreign.hash;}},{operation:"pack-schema-hash",artifactKind:"probe",pair:foreign.pair})).rejects.toThrow("actor-codec.request");expect(reads).toBe(0);expect(calls).toBe(0);
 await expect(runtime.codecAnswer({genesis:async()=>foreign.hash},{operation:"genesis",artifactKind:"probe",documentId:"document"})).rejects.toThrow("actor-codec.answer:genesis");const fault=runInNewContext("new Uint8Array([7])")as Uint8Array;const answer=await runtime.codecAnswer({genesis:async()=>{throw{payload:{tag:"fault",val:fault}};}},{operation:"genesis",artifactKind:"probe",documentId:"document"});expect(answer.fault).toBe(fault);
 expect(source).toContain("codec: (request) => codecAnswer(codecExports, request)");expect(source).toContain("unreceipted(wire, (budget) => codec[method](budget))");const { shardWorkerSource } = await import("../../🧵️shard-worker-source/🟦️.ts");expect(shardWorkerSource()).toContain("reply(requestId, await actor.api.codec(msg.request)");const renderer=["🟦️.ts","🍽️ui-intake-and-route/🟦️.ts","🎛️contributions-and-effects/🟦️.ts","🔌️plugin-module-loader/🟦️.ts","🧵️shard-and-actor-calls/🟦️.ts","🧾️typed-operations-and-handle/🟦️.ts"].map(part=>readFileSync(new URL("../../../../../📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/"+part,import.meta.url),"utf8")).join("\n");expect(renderer).not.toContain("function codecBytes(");expect(renderer).not.toContain("function codecMirror(");expect(renderer).toContain('codecPackSchemaHash: (artifactKind) => handle.codec({ operation: "pack-schema-hash", artifactKind })');
});


test("real shard worker proves only failures before original acquisition",async()=>{
 const {shardWorkerSource}=await import("../../🧵️shard-worker-source/🟦️.ts"),{Worker}=await import("node:worker_threads"),{readFileSync}=await import("node:fs");
 const fixture=JSON.parse(readFileSync(new URL("../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/📨️messages/🧬️unadopted/📋️vectors.json",import.meta.url),"utf8"));
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("An original caller artifact directory is required");mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"unadopted-"));
 writeFileSync(join(directory,"before.mjs"),`export async function createActorApi(){throw Error("before")}`);
 writeFileSync(join(directory,"after.mjs"),`export async function createActorApi(a,g,acquire){acquire();throw Error("after")}`);
 writeFileSync(join(directory,"no-adoption.mjs"),`export async function createActorApi(){return {}}`);
 writeFileSync(join(directory,"late.mjs"),`export async function createActorApi(a,g,acquire){setTimeout(()=>{try{acquire();globalThis.__late("adopted")}catch{globalThis.__late("refused")}},5);throw Error("late")}`);
 const clocks="../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js",source=shardWorkerSource().replace(JSON.stringify(clocks),JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks",import.meta.dir)).href));
 const worker=new Worker("const { parentPort } = require('node:worker_threads'); const self={location:{href:'https://fixture.invalid/worker.js'},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on('message',data=>callback({data}))};globalThis.__late=value=>parentPort.postMessage({kind:'late',value}); WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n"+source,{eval:true});
 const messages:any[]=[],pending=new Map<string,(m:any)=>void>(),late=Promise.withResolvers<string>();worker.on("message",(message:any)=>{messages.push(message);if(message.kind==="late")late.resolve(message.value);if(message.kind==="result")pending.get(message.requestId)?.(message);});
 const send=(message:any)=>new Promise<any>(resolve=>{pending.set(message.requestId,resolve);worker.postMessage(message);});
 try{let generation=0n;for(const row of fixture.workerCases){generation++;const id=String(generation),operation=generation+10n,moduleUrl=pathToFileURL(join(directory,row.kind+".mjs")).href;
  const result=await send({kind:"activate",requestId:id,actorId:"a"+id,activationGeneration:generation,moduleUrl,originalAdmission:{operation,generation},assets:[]});expect(result.ok).toBe(false);
  await send({kind:"turn",requestId:"barrier"+id,actorId:"missing"+id,activationGeneration:generation,events:[],budget:{}});
  const proof=messages.filter(message=>message.kind==="original-activation-unadopted"&&message.requestId===id);expect(proof.length).toBe(row.proof?1:0);
  if(row.proof){expect(proof[0]).toEqual({kind:"original-activation-unadopted",requestId:id,actorId:"a"+id,activationGeneration:generation,operation,generation});expect(messages.indexOf(result)).toBeLessThan(messages.indexOf(proof[0]));}if(row.kind==="late")expect(await late.promise).toBe("refused");
 }}finally{await worker.terminate();rmSync(directory,{recursive:true,force:true});}
},15000);


test("host returns only the real worker's exact unadopted activation",async()=>{
 const {shardWorkerSource}=await import("../../🧵️shard-worker-source/🟦️.ts"),{Worker}=await import("node:worker_threads");
 const {ShardRequestTransport}=await import("../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts"),{ShardExactActivations}=await import("../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts");
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts)throw Error("An original caller artifact directory is required");mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"host-unadopted-"));
 writeFileSync(join(directory,"before.mjs"),`export async function createActorApi(){throw Error("before")}`);
 writeFileSync(join(directory,"after.mjs"),`export async function createActorApi(a,g,acquire){acquire();throw Error("after")}`);
 const clocks="../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js",source=shardWorkerSource().replace(JSON.stringify(clocks),JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks",import.meta.dir)).href));
 const worker=new Worker("const { parentPort } = require('node:worker_threads');const self={location:{href:'https://fixture.invalid/worker.js'},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on('message',data=>callback({data}))};WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n"+source,{eval:true});
 const adapter:any={onmessage:null,onerror:null,onmessageerror:null,postMessage:(message:unknown)=>worker.postMessage(message),terminate:()=>worker.terminate()};worker.on("message",data=>adapter.onmessage?.({data}));
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(stockFixture)),returned=Promise.withResolvers<void>();
 const state:any={createWorker:()=>adapter,now:()=>Date.now(),shards:[],actorActivations:new Map(),actorShard:new Map(),originalClosures:new Map(),originalReturns:new Map(),pending:new Map(),requestSeq:0,activationGeneration:0n,actorsPastFirstTurn:new Set(),coreModules:{seeds:()=>[],release:()=>[]},originalWorkStock:{admit:async()=>stock.admit(),returnClosed:async(admission:any,closed:boolean)=>{stock.returnClosed(admission,closed);returned.resolve();}}};
 const hub:any={state,watchdog:{noteLiveness(){},recordHeartbeat(){}},routing:{assignShard:(id:string)=>{state.actorShard.set(id,0);state.shards[0].actorIds.add(id);return state.shards[0];},recycleIdle(){}}};const transport=new ShardRequestTransport(hub);hub.transport=transport;const slot=transport.spawnShard(0);state.shards.push(slot);const activations=new ShardExactActivations(hub);hub.activations=activations;
 try{
  await expect(activations.activate("actor",pathToFileURL(join(directory,"before.mjs")).href,[],{} as never)).rejects.toThrow("before");await returned.promise;
  expect(stock.liveSources).toBe(0);expect(state.actorActivations.has("actor")).toBe(false);
  await expect(activations.activate("actor",pathToFileURL(join(directory,"after.mjs")).href,[],{} as never)).rejects.toThrow("after");
  expect(stock.liveSources).toBe(1);expect(state.actorActivations.has("actor")).toBe(true);
 }finally{await worker.terminate();rmSync(directory,{recursive:true,force:true});}
},15000);


test("refusal before worker acceptance returns exact posted admission", async () => {
  const { shardWorkerSource } = await import("../../🧵️shard-worker-source/🟦️.ts"), { Worker } = await import("node:worker_threads"), { readFileSync } = await import("node:fs");
  const fixture = JSON.parse(readFileSync(new URL("../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/📨️messages/🧬️unadopted/📋️vectors.json", import.meta.url), "utf8"));
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js", source = shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));
  const worker = new Worker("const { parentPort } = require('node:worker_threads');const self={location:{href:'https://fixture.invalid/worker.js'},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on('message',data=>callback({data}))};WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n" + source, { eval: true });
  const messages: any[] = [], pending = new Map<string, (value: any) => void>();
  worker.on("message", (value: any) => { messages.push(value); if (value.kind === "result") pending.get(value.requestId)?.(value); });
  const send = (value: any) => new Promise<any>(done => { pending.set(value.requestId, done); worker.postMessage(value); });
  const moduleUrl = "data:text/javascript," + encodeURIComponent("export async function createActorApi(a,g,acquire){acquire();return {}};");
  try {
    for (const [index, row] of fixture.preacceptCases.entries()) {
      if (row.name === "duplicate-actor") expect((await send({ kind: "activate", requestId: "seed", actorId: "same", activationGeneration: 1n, moduleUrl, originalAdmission: { operation: 100n, generation: 1n } })).ok).toBe(true);
      const requestId = `case-${index}`, activationGeneration = BigInt(row.generation), operation = 200n + BigInt(index), generation = 9n;
      expect((await send({ kind: "activate", requestId, actorId: row.actor, activationGeneration, moduleUrl, originalAdmission: { operation, generation } })).ok).toBe(false);
      await send({ kind: "turn", requestId: `barrier-${index}`, actorId: "missing", activationGeneration: 1n, events: [], budget: {} });
      expect(messages.filter(message => message.kind === "original-activation-unadopted" && message.requestId === requestId)).toEqual([{ kind: "original-activation-unadopted", requestId, actorId: row.actor, activationGeneration, operation, generation }]);
    }
  } finally { await worker.terminate(); }
}, 15000);

test("registry cancellation dispatches disposal to a pending real worker activation", async () => {
  const { shardWorkerSource } = await import("../../🧵️shard-worker-source/🟦️.ts"), { Worker } = await import("node:worker_threads");
  const { ShardRequestTransport } = await import("../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts"), { ShardExactActivations } = await import("../../../../../../../../🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts"), { ActivationRegistry } = await import("../../../../../../../../🔨️modules/🎠️kernel/🎛️activation-registry/🟦️.ts");
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw new Error("An original caller artifact directory is required");
  const directory = mkdtempSync(join(artifacts, "host-pending-")), module = join(directory, "bridge.mjs");
  writeFileSync(module, `export async function createActorApi(id, generation, acquire) {
    if (id.startsWith("before")) await globalThis.__gate(id);
    const { admission } = acquire();
    if (!id.startsWith("before")) await globalThis.__gate(id);
    if (id.startsWith("throw")) throw new Error("adopted factory failure");
    return { originalSource: { operation: admission.operation, generation: admission.generation }, closeOriginal: async () => ({ operation: admission.operation, generation: admission.generation, sourceClosed: true }) };
  }`);
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js", source = shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));
  const worker = new Worker("const { parentPort } = require('node:worker_threads'); const gates=new Map(); globalThis.__gate=id=>new Promise(resolve=>{gates.set(id,resolve);parentPort.postMessage({kind:'gate',id})}); parentPort.on('message',m=>{if(m.kind==='release-gate')gates.get(m.id)?.()}); const self={location:{href:'https://fixture.invalid/worker.js'},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on('message',data=>callback({data}))}; WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n" + source, { eval: true });
  const messages: any[] = [], posted: any[] = [], waiters: (() => void)[] = [];
  const adapter: any = { onmessage: null, onerror: null, onmessageerror: null, postMessage: (message: any) => { posted.push(message); worker.postMessage(message); }, terminate: () => worker.terminate() };
  worker.on("message", (data: any) => { messages.push(data); adapter.onmessage?.({ data }); waiters.splice(0).forEach(resolve => resolve()); });
  const wait = async (predicate: (value: any) => boolean) => { while (!messages.some(predicate)) await new Promise<void>(resolve => waiters.push(resolve)); return messages.find(predicate); };
  const stock = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(stockFixture)), returns: bigint[] = [];
  const state: any = { createWorker: () => adapter, now: () => Date.now(), shards: [], actorActivations: new Map(), actorShard: new Map(), originalClosures: new Map(), originalReturns: new Map(), pending: new Map(), requestSeq: 0, activationGeneration: 0n, actorsPastFirstTurn: new Set(), outstandingEffectsByActor: new Map(), coreModules: { seeds: () => [], release: () => [] }, originalWorkStock: { admit: async () => stock.admit(), returnClosed: async (admission: any, closed: boolean) => { stock.returnClosed(admission, closed); returns.push(admission.operation); waiters.splice(0).forEach(resolve => resolve()); } } };
  const hub: any = { state, watchdog: { noteLiveness() {}, recordHeartbeat() {} }, routing: { assignShard: (id: string) => { state.actorShard.set(id, 0); state.shards[0].actorIds.add(id); return state.shards[0]; }, recycleIdle() {} }, effects: { abortOutstandingEffects() {} } };
  const transport = new ShardRequestTransport(hub); hub.transport = transport; state.shards.push(transport.spawnShard(0)); const activations = new ShardExactActivations(hub); hub.activations = activations;
  const registry = new ActivationRegistry({ shardClient: { activate: (...args: any[]) => (activations.activate as any)(...args), dispose: (id: string) => activations.dispose(id) } as any, defaultBudget: {} as never });
  registry.registerManifest({ pluginId: "plugin", moduleUrl: pathToFileURL(module).href, caps: [] });
  try {
    const { readFileSync } = await import("node:fs"), rows = JSON.parse(readFileSync(new URL("./🧫️pending-vectors.json", import.meta.url), "utf8")), schema = JSON.parse(readFileSync(new URL("./🧬️pending-schema.json", import.meta.url), "utf8"));
    expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
    const admissionRows = JSON.parse(readFileSync(new URL("./🧫️host-pending-vectors.json", import.meta.url), "utf8")), admissionSchema = JSON.parse(readFileSync(new URL("./🧬️host-pending-schema.json", import.meta.url), "utf8"));
    expect(new Ajv({ strict: true }).validate(admissionSchema, admissionRows)).toBe(true);
    for (const row of admissionRows) {
      const requested = Promise.withResolvers<void>(), release = Promise.withResolvers<void>();
      state.originalWorkStock.admit = async () => { requested.resolve(); await release.promise; return stock.admit(); };
      const opening = registry.activate("plugin", row.id, { kind: "manual" } as never).then(() => null, error => error);
      await requested.promise;
      registry.cancel(row.id);
      release.resolve();
      expect(await opening).toBeInstanceOf(Error);
      expect(posted.some(value => value.kind === "activate" && value.actorId === row.id)).toBe(row.postActivation);
      expect(returns.length > 0).toBe(row.returnAdmission);
      expect(stock.liveSources).toBe(0);
      state.originalWorkStock.admit = async () => stock.admit();
    }
    for (const row of rows.filter((item: any) => item.disposeGeneration === "current")) {
      const actorId = row.phase;
      const opening = registry.activate("plugin", actorId, { kind: "manual" } as never).then(() => null, error => error);
      await wait(value => value.kind === "gate" && value.id === actorId);
      const activation = posted.find(value => value.kind === "activate" && value.actorId === actorId);
      registry.cancel(actorId);
      expect(posted.filter(value => value.kind === "dispose" && value.actorId === actorId)).toEqual([{ kind: "dispose", actorId, activationGeneration: activation.activationGeneration }]);
      worker.postMessage({ kind: "release-gate", id: actorId });
      expect(await opening).toBeInstanceOf(Error);
      await wait(value => value.kind === "result" && value.requestId === activation.requestId);
      if (row.unadopted || row.sourceClosed) {
        while (!returns.includes(activation.originalAdmission.operation)) await new Promise<void>(resolve => waiters.push(resolve));
        expect(stock.liveSources).toBe(0);
      } else {
        expect(stock.liveSources).toBe(1);
        expect(returns).not.toContain(activation.originalAdmission.operation);
      }
    }
  } finally { registry.dispose(); await worker.terminate(); rmSync(directory, { recursive: true, force: true }); }
}, 15000);


test("pending activation disposal respects adoption and generation", async () => {
  const { readFileSync } = await import("node:fs"), { Worker } = await import("node:worker_threads"), { shardWorkerSource } = await import("../../🧵️shard-worker-source/🟦️.ts");
  const rows = JSON.parse(readFileSync(new URL("./🧫️pending-vectors.json", import.meta.url), "utf8"));
  const schema = JSON.parse(readFileSync(new URL("./🧬️pending-schema.json", import.meta.url), "utf8"));
  expect(new Ajv({ strict: true }).validate(schema, rows)).toBe(true);
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw new Error("An original caller artifact directory is required");
  const directory = mkdtempSync(join(artifacts, "pending-")), module = join(directory, "bridge.mjs");
  writeFileSync(module, `export async function createActorApi(id, generation, acquire) {
    if (id.startsWith("before")) await globalThis.__gate(id);
    const { admission } = acquire();
    if (id.startsWith("after") || id.startsWith("throw")) await globalThis.__gate(id);
    if (id.startsWith("throw")) throw new Error("adopted factory failure");
    return { originalSource: { operation: admission.operation, generation: admission.generation }, closeOriginal: async () => ({ operation: admission.operation, generation: admission.generation, sourceClosed: true }) };
  }`);
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js", source = shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href));
  const worker = new Worker("const { parentPort } = require(\"node:worker_threads\"); const gates=new Map(); globalThis.__gate=id=>new Promise(resolve=>{gates.set(id,resolve);parentPort.postMessage({kind:\"gate\",id})}); parentPort.on(\"message\",m=>{if(m.kind===\"release-gate\")gates.get(m.id)?.()}); const self={location:{href:\"https://fixture.invalid/worker.js\"},postMessage:value=>parentPort.postMessage(value),addEventListener:(_,callback)=>parentPort.on(\"message\",data=>callback({data}))}; WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n" + source, { eval: true });
  const messages: any[] = [], waiters: (() => void)[] = [];
  worker.on("message", (value: any) => { messages.push(value); waiters.splice(0).forEach(resolve => resolve()); });
  const wait = async (predicate: (value: any) => boolean) => { while (!messages.some(predicate)) await new Promise<void>(resolve => waiters.push(resolve)); return messages.find(predicate); };
  try {
    for (const [index, row] of rows.entries()) {
      const actorId = `${row.phase}-${index}`, generation = BigInt(index + 10), requestId = `pending-${index}`, operation = BigInt(index + 100);
      worker.postMessage({ kind: "activate", requestId, actorId, activationGeneration: generation, moduleUrl: pathToFileURL(module).href, originalAdmission: { operation, generation }, assets: [] });
      await wait(value => value.kind === "gate" && value.id === actorId);
      worker.postMessage({ kind: "dispose", actorId, activationGeneration: row.disposeGeneration === "current" ? generation : generation - 1n });
      worker.postMessage({ kind: "release-gate", id: actorId });
      const result = await wait(value => value.kind === "result" && value.requestId === requestId);
      expect(result.ok, row.id).toBe(row.result);
      if (row.sourceClosed) expect((await wait(value => value.kind === "original-source-close" && value.actorId === actorId)).sourceClosed).toBe(true);
      if (row.unadopted) expect(await wait(value => value.kind === "original-activation-unadopted" && value.requestId === requestId)).toMatchObject({ operation, generation });
      else if (!row.result && !row.sourceClosed) {
        const barrier = `barrier-pending-${index}`;
        worker.postMessage({ kind: "turn", requestId: barrier, actorId: "missing", activationGeneration: generation, events: [], budget: {} });
        await wait(value => value.kind === "result" && value.requestId === barrier);
        expect(messages.some(value => value.requestId === requestId && value.kind === "original-activation-unadopted")).toBe(false);
        expect(messages.some(value => value.kind === "original-source-close" && value.actorId === actorId)).toBe(false);
      }
      if (row.result) { worker.postMessage({ kind: "dispose", actorId, activationGeneration: generation }); await wait(value => value.kind === "original-source-close" && value.actorId === actorId); }
    }
  } finally { await worker.terminate(); rmSync(directory, { recursive: true, force: true }); }
}, 15000);

