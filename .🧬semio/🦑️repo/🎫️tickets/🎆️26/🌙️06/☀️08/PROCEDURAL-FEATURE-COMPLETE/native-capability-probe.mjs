import assert from "node:assert/strict";
import { createServer } from "node:http";
import { gzipSync } from "node:zlib";
import { mkdtemp, mkdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { chromium, firefox, webkit } from "@playwright/test";
import { firefoxAppDataV1 } from "./poc-firefox-app-data.mjs";
import { classifyCapabilitiesV1, browserSupportExpressionV1 } from "./native-capabilities.mjs";
import { browserSupportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts";

const [engine, ...extra] = process.argv.slice(2);
assert(["chromium","firefox","webkit"].includes(engine) && extra.length === 0, "Pass exactly chromium, firefox, or webkit.");
const generated = resolve(import.meta.dirname, "🗑️generated");
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "capability-"));
const gzip = gzipSync("semio");
const server = createServer((request, response) => {
  if (request.url === "/worker.js") { response.writeHead(200, {"content-type":"text/javascript"}); response.end('postMessage("ready")'); }
  else if (request.url === "/sample.gz") { response.writeHead(200, {"content-type":"application/octet-stream"}); response.end(gzip); }
  else { response.writeHead(200, {"content-type":"text/html"}); response.end("<!doctype html><title>Capability check</title>"); }
});
let browser;
try {
  await new Promise((ok, fail) => server.once("error", fail).listen(0, "127.0.0.1", ok));
  const options = engine === "firefox" ? await firefoxAppDataV1(scratch) : engine === "chromium" ? {args:["--enable-unsafe-webgpu","--enable-unsafe-swiftshader","--use-angle=swiftshader"]} : {};
  browser = await ({chromium, firefox, webkit})[engine].launch(options);
  const context = await browser.newContext({locale:"en-US"});
  const page = await context.newPage();
  await page.goto(`http://127.0.0.1:${server.address().port}/`, {timeout:15000});
  const authored = await page.evaluate(browserSupportExpressionV1(browserSupportV1));
  const observed = await page.evaluate(async () => {
    const limit = async (operation) => { try { return await Promise.race([operation(), new Promise(resolve => setTimeout(() => resolve(false), 5000))]); } catch { return false; } };
    const worker = await limit(() => new Promise(resolve => {
      let instance;
      try {
        instance = new Worker("/worker.js", {type:"module"});
        instance.onmessage = event => { instance.terminate(); resolve(event.data === "ready"); };
        instance.onerror = () => { instance.terminate(); resolve(false); };
        setTimeout(() => { instance.terminate(); resolve(false); }, 4500);
      } catch { instance?.terminate(); resolve(false); }
    }));
    const streaming = await limit(async () => {
      if (typeof globalThis.WebAssembly?.compileStreaming !== "function") return false;
      const bytes = new Uint8Array([0,97,115,109,1,0,0,0]);
      const module = await WebAssembly.compileStreaming(Promise.resolve(new Response(bytes, {headers:{"content-type":"application/wasm"}})));
      return module instanceof WebAssembly.Module;
    });
    const decompression = await limit(async () => {
      if (typeof DecompressionStream !== "function") return false;
      const response = await fetch("/sample.gz");
      return response.ok && await new Response(response.body.pipeThrough(new DecompressionStream("gzip"))).text() === "semio";
    });
    const indexedDB = await limit(() => new Promise(resolve => {
      const request = window.indexedDB.open("semio-capability-check", 1);
      request.onsuccess = () => { request.result.close(); window.indexedDB.deleteDatabase("semio-capability-check"); resolve(true); };
      request.onerror = () => resolve(false);
      request.onblocked = () => resolve(false);
    }));
    const locks = await limit(async () => typeof navigator.locks?.request === "function" && await navigator.locks.request("semio-capability-check", () => true));
    let webgl2 = false;
    try {
      const canvas = document.createElement("canvas"); canvas.width = canvas.height = 1;
      const gl = canvas.getContext("webgl2", {preserveDrawingBuffer:true});
      if (gl) { const pixel = new Uint8Array(4); gl.clearColor(0.2,0.4,0.6,1); gl.clear(gl.COLOR_BUFFER_BIT); gl.readPixels(0,0,1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel); webgl2 = gl.getError() === 0 && pixel.every((value,index) => value === [51,102,153,255][index]); gl.getExtension("WEBGL_lose_context")?.loseContext(); }
    } catch {}
    return {worker, suspending:typeof globalThis.WebAssembly?.Suspending === "function", promising:typeof globalThis.WebAssembly?.promising === "function", streaming, decompression, indexedDB, locks, webgl2, broadcast:typeof BroadcastChannel === "function"};
  });
  const result = {engine, version:browser.version().slice(0,100), authoredSupport:authored, observedSupport:classifyCapabilitiesV1(observed), observed};
  assert(["full","unsaved","none"].includes(authored));
  console.log(JSON.stringify(result));
  await context.close();
} finally {
  await browser?.close();
  if (server.listening) await new Promise(resolve => server.close(resolve));
  await rm(scratch, {recursive:true, force:true});
}
