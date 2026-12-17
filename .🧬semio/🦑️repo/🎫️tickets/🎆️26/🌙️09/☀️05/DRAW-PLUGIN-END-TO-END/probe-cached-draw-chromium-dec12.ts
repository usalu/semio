/** 🔬 Exercise the receipt-pinned Draw component's real descriptor entry in Chromium. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, extname } from "node:path";

const products = resolve(".cache/b/p/m/browser/prototype");
const moduleRoot = resolve(products, "modules");
const modelHead = resolve(products, "component-models/285067b377def16ed6e8c388/head.json");
const draw = "🖍️draw";
const wasmModule = "semio_hub_draw_component";
const vendor = "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim";
const head = await readFile(modelHead);
const receiptPath = resolve(moduleRoot, draw, "🧾️receipt.json");
const receiptBytes = await readFile(receiptPath);
const receipt = JSON.parse(receiptBytes.toString("utf8"));
assert.equal(receipt.wasmSha256, "b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a");
const scriptPath = (name: string) => "/" + draw + "/" + name;
const localPaths = new Set([
  ...[wasmModule + ".js", wasmModule + ".core.wasm", wasmModule + ".core2.wasm", wasmModule + ".core3.wasm", "🟨️.js"].map(scriptPath),
]);
const media = { ".wasm": "application/wasm", ".js": "text/javascript" } as const;

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    const route = decodeURIComponent(new URL(request.url).pathname);
    if (route === "/") return new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } });
    if (!localPaths.has(route) && !(route.startsWith("/" + vendor + "/") && route.slice(vendor.length + 2).split("/").every(part => /^[\w.-]+$/.test(part) && part !== "." && part !== "..") && route.endsWith(".js"))) {
      return new Response(null, { status: 404 });
    }
    const filename = resolve(moduleRoot, "." + route);
    return new Response(Bun.file(filename), { headers: { "content-type": media[extname(filename) as keyof typeof media] } });
  },
});
let browser;
try {
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ headless: true, timeout: 15_000 });
  const page = await browser.newPage();
  await page.goto(server.url.href, { timeout: 15_000 });
  const result = await page.evaluate(async ({ path, hostImport }) => {
    const url = new URL(path, location.href);
    const factory = await import(url.href);
    const { createActorHost } = await import(new URL(hostImport, url).href);
    const cores: string[] = [];
    const component = await factory.instantiate((name: string) => {
      cores.push(name);
      return WebAssembly.compileStreaming(fetch(new URL(name, url)));
    }, { ...factory.wasiImports, [hostImport]: createActorHost("draw-cached-describe", 1n) });
    const grant = { maximumItems: 1n << 20n, maximumCopyBytes: 64n << 20n, maximumCapacityBytes: 64n << 20n, maximumReleaseBytes: 64n << 20n, maximumDepth: 64n };
    const fuel = 1n << 24n;
    const deadlineUs = 1n << 52n;
    component.reactor.stageActorContextBudget({ input: { operation: 1n, generation: 1n, epoch: 1n, work: { clockBinding: 1n, absoluteDeadlineUs: deadlineUs, fuel }, grant }, retainedPolicy: grant, fuel, deadlineUs, cancelled: false });
    const bytes = await component.describe.describe();
    if (!(bytes instanceof Uint8Array) || bytes.length < 1 || bytes.length > 8 * 1024 * 1024) throw Error("Invalid Draw descriptor extent");
    const sha256 = [...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes))].map(byte => byte.toString(16).padStart(2, "0")).join("");
    return { descriptorBytes: bytes.length, sha256, cores };
  }, { path: scriptPath(wasmModule + ".js"), hostImport: "./🟨️.js" });
  assert.equal(result.sha256, receipt.semanticDescriptorSha256);
  assert.deepEqual(result.cores.sort(), [wasmModule + ".core.wasm", wasmModule + ".core2.wasm", wasmModule + ".core3.wasm"]);
  assert.deepEqual(await readFile(modelHead), head);
  assert.deepEqual(await readFile(receiptPath), receiptBytes);
  console.log(JSON.stringify({ component: receipt.wasmSha256, chromium: browser.version(), ...result }));
} finally {
  await browser?.close();
  await server.stop(true);
}
