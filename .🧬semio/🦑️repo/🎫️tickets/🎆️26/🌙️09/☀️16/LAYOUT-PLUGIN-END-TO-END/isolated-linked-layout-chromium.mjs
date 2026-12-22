import { join, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { repoToolCacheEnv } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const sourceCut = "/Users/ueli/.l/3f08/c/83454078fa55";
const sourcePath = join(sourceCut, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts");
const { PLUGIN_DESCRIPTOR_PROBE_SOURCE } = await import(pathToFileURL(sourcePath).href);
const initial = [
  'import { createReadStream } from "node:fs";',
  'import { Readable } from "node:stream";',
  'import { pathToFileURL } from "node:url";',
];
const compile = `const compileCore = (name) => {
  const body = Readable.toWeb(createReadStream(new URL(name, moduleUrl)));
  return WebAssembly.compileStreaming(new Response(body, { headers: { "Content-Type": "application/wasm" } }));
};`;
const worker = initial.reduce((text, line) => text.replace(line, ""), PLUGIN_DESCRIPTOR_PROBE_SOURCE)
  .replace("pathToFileURL(process.argv[1])", 'new URL("./module/semio_hub_layout_component.js", self.location.href)')
  .replace(compile, "const compileCore = (name) => WebAssembly.compileStreaming(fetch(new URL(name, moduleUrl)));")
  .replace('process.stdout.write(Buffer.from(bytes).toString("base64"));', "self.postMessage(bytes);");
if (worker.includes("node:") || worker.includes("process.") || worker.includes("createReadStream")) {
  throw Error("The descriptor probe's transport substitutions were incomplete");
}

const moduleRoot = join(import.meta.dir, "🗑️generated", "linked-descriptor");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const path = decodeURIComponent(new URL(request.url).pathname);
    if (path === "/") return new Response("<!doctype html><title>Layout descriptor test</title>", { headers: { "content-type": "text/html" } });
    if (path === "/probe.js") return new Response(worker, { headers: { "content-type": "text/javascript" } });
    const asset = resolve(moduleRoot, "." + path);
    if (!asset.startsWith(moduleRoot + sep)) return new Response(null, { status: 404 });
    const file = Bun.file(asset);
    if (!await file.exists()) return new Response(null, { status: 404 });
    return new Response(file, { headers: { "content-type": path.endsWith(".wasm") ? "application/wasm" : "text/javascript" } });
  },
});

let browser;
try {
  process.env.PLAYWRIGHT_BROWSERS_PATH = repoToolCacheEnv(process.cwd()).PLAYWRIGHT_BROWSERS_PATH;
  const { chromium } = await import("playwright");
  browser = await chromium.launch({ headless: true });
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const result = await page.evaluate(async () => {
    const worker = new Worker("/probe.js", { type: "module" });
    try {
      const bytes = await new Promise((accept, reject) => {
        worker.onmessage = event => accept(event.data);
        worker.onerror = event => reject(Error(event.message));
        setTimeout(() => reject(Error("Descriptor browser worker timed out")), 120_000);
      });
      if (!(bytes instanceof Uint8Array)) throw Error("Expected descriptor bytes");
      const digest = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
      return { bytes: bytes.byteLength, sha256: Array.from(digest, byte => byte.toString(16).padStart(2, "0")).join("") };
    } finally {
      worker.terminate();
    }
  });
  const expected = "6096b98f610e0769c4691110f0e228fcd8c6887f0eb2c38149cb02bd611b3772";
  if (result.bytes !== 84811 || result.sha256 !== expected) throw Error(JSON.stringify(result));
  console.log(JSON.stringify({ engine: await browser.version(), ...result }));
} finally {
  await browser?.close();
  server.stop(true);
}
