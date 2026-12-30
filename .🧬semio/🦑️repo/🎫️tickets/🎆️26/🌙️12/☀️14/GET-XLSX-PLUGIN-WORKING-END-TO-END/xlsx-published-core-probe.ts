/** 🧪 Isolates compilation of a published XLSX core from workbook boot and rendering. */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { session } from "./xlsx-window-model-harness.ts";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";

const [url, out, receipt] = process.argv.slice(2);
assert(url && out && receipt, "provide URL, generated output directory and receipt digest");
await verifyServedReceipt(url, receipt);
const route = new URL("/__xlsx-core-probe", url);
const packed = await fetch(new URL("/🧾️packed.json", url)).then(async response => {
  assert(response.ok);
  return await response.json() as { files: Array<{ path: string; bytes: number; encodedBytes: number; parts: Array<{ path: string }> }> };
});
const entry = packed.files.find(file => file.path.includes("stdio-office") && file.path.endsWith(".core.wasm"));
assert(entry, "the current receipt contains the packed Office core");
mkdirSync(out, { recursive: true });
const browser = await session("de", url, out);
const instantiate = process.env.XLSX_CORE_INSTANTIATE === "1";
const facts = { instantiate, receiptSha256: receipt, engine: process.env.XLSX_BROWSER_ENGINE ?? "chromium", core: entry.path, bytes: entry.bytes, encodedBytes: entry.encodedBytes, result: null as unknown, error: null as string | null };
try {
  await browser.page.route(route.href, request => request.fulfill({ contentType: "text/html", body: "<title>Core compile probe</title>" }));
  await browser.page.goto(route.href);
  facts.result = await browser.page.evaluate(async ({ parts, expectedBytes, factoryUrl, instantiate }) => {
    const source = `
      self.onmessage = async ({ data: { parts, expectedBytes, factoryUrl, instantiate } }) => {
        let bytes = 0, part = 0, reader;
        const start = performance.now();
        const raw = new ReadableStream({
          async pull(controller) {
            if (!reader) {
              if (part === parts.length) { controller.close(); return; }
              const response = await fetch(parts[part++]);
              if (!response.ok || !response.body) throw new Error("could not read packed part " + part);
              reader = response.body.getReader();
            }
            const result = await reader.read();
            if (result.done) { reader.releaseLock(); reader = undefined; return this.pull(controller); }
            controller.enqueue(result.value);
          }
        });
        try {
          const stream = raw.pipeThrough(new DecompressionStream("gzip")).pipeThrough(new TransformStream({
            transform(chunk, controller) { bytes += chunk.byteLength; controller.enqueue(chunk); }
          }));
          const module = await WebAssembly.compileStreaming(new Response(stream, { headers: { "content-type": "application/wasm" } }));
          if (bytes !== expectedBytes) throw new Error("unexpected decompressed length: " + bytes);
          let interfaces = [];
          if (instantiate) {
            const [factory, host] = await Promise.all([import(factoryUrl), import(new URL("./🟨️.js", factoryUrl).href)]);
            const coreName = new URL(factoryUrl).pathname.split("/").at(-1).replace(/\\.js$/, ".core.wasm");
            const guest = await factory.instantiate(
              name => name === coreName ? module : WebAssembly.compileStreaming(fetch(new URL(name, factoryUrl))),
              { ...factory.wasiImports, "./🟨️.js": host.createActorHost("xlsx-core-probe", 1n) }
            );
            interfaces = Object.keys(guest).sort();
            if (interfaces.length === 0) throw new Error("the instantiated component exposes no guest interfaces");
          }
          self.postMessage({ bytes, interfaces, imports: WebAssembly.Module.imports(module).length, exports: WebAssembly.Module.exports(module).length, milliseconds: Math.round(performance.now() - start) });
        } catch (error) { self.postMessage({ error: String(error), bytes, part }); }
      };`;
    const objectUrl = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
    const worker = new Worker(objectUrl, { type: "module" });
    try {
      return await new Promise<Record<string, unknown>>((resolve, reject) => {
        const deadline = setTimeout(() => reject(new Error("worker did not return within 60 seconds")), 60_000);
        worker.onmessage = event => { clearTimeout(deadline); resolve(event.data); };
        worker.onerror = event => { clearTimeout(deadline); reject(new Error(event.message)); };
        worker.postMessage({ parts, expectedBytes, factoryUrl, instantiate });
      });
    } finally { worker.terminate(); URL.revokeObjectURL(objectUrl); }
  }, { parts: entry.parts.map(part => new URL(part.path, url).href), expectedBytes: entry.bytes, factoryUrl: new URL(entry.path.replace(/\.core\.wasm$/u, ".js"), url).href, instantiate });
  assert.equal((facts.result as { bytes?: number; error?: string }).error, undefined);
  assert.equal((facts.result as { bytes?: number }).bytes, entry.bytes);
} catch (error) { facts.error = String(error); process.exitCode = 1; }
finally {
  await browser.browser.close();
  await verifyServedReceipt(url, receipt);
  writeFileSync(join(out, "core-compile.json"), JSON.stringify(facts, null, 2) + "\n");
  console.log(JSON.stringify(facts));
}
