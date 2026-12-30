import { expect, test } from "bun:test";
import { createServer } from "node:http";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { packStaticSite } from "../../📦️pack/🟦️.ts";
import { shardWorkerSource } from "../../../../../🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import { watchPackedLoadsV1 } from "../../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts";
import schema from "../../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json" with { type: "json" };

/** 🧪️ The actual pack-prepended route and generated worker keep one demand alive across retry. */
test("packed static routes retry the owned worker activation without replay", async () => {
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw new Error("An artifact directory is required");
  const temp = await mkdtemp(join(artifacts, "static-retry-")), source = join(temp, "source"), output = join(temp, "output");
  await mkdir(join(source, "optional"), { recursive: true });
  await writeFile(join(source, "index.html"), "<html><body><script type=\"module\" src=\"/entry.js\"></script></body></html>");
  await writeFile(join(source, "entry.js"), "export {};\n");
  const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js";
  await writeFile(join(source, "worker.js"), shardWorkerSource().replace(JSON.stringify(clocks), JSON.stringify(pathToFileURL(Bun.resolveSync("@bytecodealliance/preview2-shim/clocks", import.meta.dir)).href)));
  let seed = 1;
  const noise = Uint8Array.from({ length: 1024 }, () => (seed = seed * 48271 % 2147483647) & 255), body = Buffer.concat([Buffer.from([1, 120]), noise]);
  const size = [body.length & 127 | 128, body.length >> 7];
  await writeFile(join(source, "optional", "core.wasm"), Buffer.concat([Buffer.from([0,97,115,109,1,0,0,0,0,...size]), body]));
  const manifest = await packStaticSite({ source, out: output, partBytes: 128, onDemandRoots: ["optional"] });
  const file = manifest.files.find(row => row.path === "/optional/core.wasm")!;
  expect(file.parts.length).toBeGreaterThan(1);
  const first = file.parts[0]!.path, blocked = file.parts[1]!.path, requests: string[] = [];
  let unavailable = true, damaged = false;
  const server = createServer(async (request, response) => {
    const path = new URL(request.url!, "http://host").pathname; requests.push(path);
    if (path === blocked && unavailable) { response.writeHead(404).end(); return; }
    const bytes = await readFile(join(output, decodeURIComponent(path))).catch(() => undefined);
    if (!bytes) response.writeHead(404).end(); else { if (damaged && path === blocked) bytes[0] ^= 1; response.writeHead(200, { "content-type": path.endsWith(".wasm") ? "application/wasm" : "application/octet-stream" }).end(bytes); }
  });
  server.listen(0, "127.0.0.1"); await once(server, "listening");
  const origin = `http://127.0.0.1:${(server.address() as { port: number }).port}`, scope = crypto.randomUUID(), channelName = "semio.packed-load.v1:" + scope;
  const bridge = join(temp, "bridge.mjs");
  await writeFile(bridge, `export async function createActorApi(id,g,acquire,clock,core){await core(${JSON.stringify(origin + file.path)}); const {admission}=acquire(); return {originalSource:admission,closeOriginal:async()=>({...admission,sourceClosed:true})}}`);
  const script = await readFile(join(output, "worker.js"), "utf8");
  expect(script).toContain("__semioRoutes");
  const prefix = `const {parentPort}=require("node:worker_threads"); const channels=[]; globalThis.BroadcastChannel=class {constructor(name){this.name=name;channels.push(this)} postMessage(data){parentPort.postMessage({kind:"broadcast",name:this.name,data})} close(){channels.splice(channels.indexOf(this),1)}}; parentPort.on("message",m=>{if(m.kind==="broadcast")for(const c of channels)if(c.name===m.name)c.onmessage?.({data:m.data})}); globalThis.name=${JSON.stringify("semio-packed:" + scope)}; globalThis.location=new URL(${JSON.stringify(origin + "/worker.js")}); const nativeFetch=globalThis.fetch;globalThis.fetch=(input,init)=>nativeFetch(new URL(input,globalThis.location),init); const stores=new Map();parentPort.on("message",m=>{if(m.kind==="clear-cache"){stores.clear();parentPort.postMessage({kind:"cache-cleared",token:m.token})}}); globalThis.caches={open:async name=>{const s=stores.get(name)||new Map();stores.set(name,s);return {match:async k=>s.get(k)?.clone(),put:async(k,v)=>{s.set(k,v.clone())},delete:async k=>s.delete(k)}}}; globalThis.self=globalThis;self.postMessage=value=>parentPort.postMessage(value);self.addEventListener=(_,callback)=>parentPort.on("message",data=>callback({data}));WebAssembly.Suspending=function(){};WebAssembly.promising=function(){};\n`;
  const worker = new Worker(prefix + script, { eval: true }), messages: any[] = [], dom = new JSDOM("<!doctype html><html lang=\"en\"><body></body></html>"), relay = new BroadcastChannel(channelName);
  const stop = watchPackedLoadsV1(dom.window.document, () => { throw new Error("unexpected reload"); }, scope);
  worker.on("message", message => { messages.push(message); if (message.kind === "broadcast") relay.postMessage(message.data); });
  relay.onmessage = event => { if (event.data?.kind === "deferred-load-command") worker.postMessage({ kind: "broadcast", name: channelName, data: event.data }); };
  const next = async (predicate: (message: any) => boolean) => { const end = Date.now() + 4000; while (!messages.some(predicate) && Date.now() < end) await new Promise(resolve => setTimeout(resolve, 10)); const value = messages.find(predicate); if (!value) throw new Error("Timed out waiting for worker event"); return value; };
  const activate = (id: string, generation: bigint, recovery: string) => worker.postMessage({ kind: "activate", requestId: id, actorId: id, activationGeneration: generation, recovery, moduleUrl: pathToFileURL(bridge).href, originalAdmission: { operation: generation, generation }, assets: [] });
  try {
    activate("bootstrap", 1n, "normal");
    expect((await next(message => message.kind === "result" && message.requestId === "bootstrap")).ok).toBe(false);
    const legacyCount = messages.filter(message => message.kind === "broadcast" && message.data?.kind === "load").length;
    activate("deferred", 2n, "deferred");
    const paused = (await next(message => message.kind === "broadcast" && message.data?.kind === "deferred-load" && message.data.stage === "paused")).data;
    expect(paused.code).toBe("missing");
    worker.postMessage({ kind: "broadcast", name: channelName, data: { kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt + 1, action: "retry" } });
    worker.postMessage({ kind: "broadcast", name: channelName, data: { kind: "deferred-load-command", operationId: paused.operationId, attempt: paused.attempt, action: "retry", extra: true } });
    await new Promise(resolve => setTimeout(resolve, 80));
    expect(messages.some(message => message.kind === "result" && message.requestId === "deferred")).toBe(false);
    unavailable = false;
    let button: HTMLButtonElement | null = null;
    for (let i = 0; i < 100 && !button; i++) { button = dom.window.document.querySelector("[data-action=retry]"); if (!button) await new Promise(resolve => setTimeout(resolve, 10)); }
    expect(button).not.toBeNull(); button!.click();
    expect((await next(message => message.kind === "result" && message.requestId === "deferred")).ok).toBe(true);
    const events = messages.filter(message => message.kind === "broadcast" && message.data?.kind === "deferred-load").map(message => message.data);
    const ajv = new Ajv({ strict: false }); ajv.addSchema(schema); const validate = ajv.getSchema(schema.$id + "#/$defs/PackedDeferredLoadEvent")!;
    expect(events.every(event => validate(event))).toBe(true);
    expect(requests.filter(path => path === first).length).toBe(1);
    expect(messages.filter(message => message.kind === "broadcast" && message.data?.kind === "load").length).toBe(legacyCount);
    worker.postMessage({ kind: "dispose", actorId: "deferred", activationGeneration: 2n });
    await next(message => message.kind === "original-source-close" && message.actorId === "deferred");
    unavailable = true; worker.postMessage({ kind: "clear-cache", token: 1 }); await next(message => message.kind === "cache-cleared" && message.token === 1);
    activate("retired", 3n, "deferred");
    const retiredPause = (await next(message => message.kind === "broadcast" && message.data?.stage === "paused" && message.data.operationId !== paused.operationId)).data;
    worker.postMessage({ kind: "dispose", actorId: "retired", activationGeneration: 3n });
    expect((await next(message => message.kind === "result" && message.requestId === "retired")).ok).toBe(false);
    expect((await next(message => message.kind === "original-activation-unadopted" && message.actorId === "retired")).operation).toBe(3n);
    await next(message => message.kind === "broadcast" && message.data?.stage === "cancelled" && message.data.operationId === retiredPause.operationId);
    unavailable = false; damaged = true; worker.postMessage({ kind: "clear-cache", token: 2 }); await next(message => message.kind === "cache-cleared" && message.token === 2);
    activate("corrupt", 4n, "deferred");
    const fatal = (await next(message => message.kind === "broadcast" && message.data?.stage === "failed" && message.data?.kind === "deferred-load")).data;
    expect(fatal.code).toBe("corrupt");
    expect(validate(fatal)).toBe(true);
    let dismiss: HTMLButtonElement | null = null;
    for (let i = 0; i < 100 && !dismiss; i++) { dismiss = dom.window.document.querySelector("[data-action=dismiss]"); if (!dismiss) await new Promise(resolve => setTimeout(resolve, 10)); }
    expect(dismiss).not.toBeNull();
    expect((await next(message => message.kind === "result" && message.requestId === "corrupt")).ok).toBe(false);
    expect(messages.some(message => message.kind === "broadcast" && message.data?.kind === "load" && message.data.file.includes("#") && message.data.stage === "failed")).toBe(true);
  } finally { stop(); relay.close(); dom.window.close(); await worker.terminate(); server.closeAllConnections(); await new Promise<void>(resolve => server.close(() => resolve())); await rm(temp, { recursive: true, force: true }); }
}, 15000);
