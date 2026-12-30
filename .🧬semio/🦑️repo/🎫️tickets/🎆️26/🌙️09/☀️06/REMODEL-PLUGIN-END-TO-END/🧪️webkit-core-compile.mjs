/** 🧊️ Compiles the audited core independently of the Remodel shell. */
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const [input, output] = process.argv.slice(2);
const destination = resolve(output);
assert.ok(!relative(join(ticket, "🗑️generated"), destination).startsWith(".."));
const file = Bun.file(resolve(input));
assert.ok(await file.exists());
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { webkit } = await import("@playwright/test");
const server = Bun.serve({
  port: 0,
  hostname: "127.0.0.1",
  fetch(request) {
    return new URL(request.url).pathname === "/core.wasm" ? new Response(file, { headers: { "content-type": "application/wasm" } }) : new Response("Core probe", { headers: { "content-type": "text/html" } });
  },
});
const browser = await webkit.launch();
const page = await browser.newPage();
const report = { bytes: file.size, result: null, failure: null, crashed: false };
page.on("crash", () => { report.crashed = true; });
try {
  await page.goto(server.url.href);
  report.result = await page.evaluate(async () => {
    const start = performance.now();
    const module = await WebAssembly.compileStreaming(fetch("/core.wasm"));
    return { imports: WebAssembly.Module.imports(module).length, exports: WebAssembly.Module.exports(module).length, millis: Math.round(performance.now() - start) };
  });
  assert.ok(report.result.imports && report.result.exports);
  console.log(JSON.stringify(report.result));
} catch (error) {
  report.failure = error.message;
  throw error;
} finally {
  await browser.close();
  server.stop(true);
  await mkdir(dirname(destination), { recursive: true });
  await writeFile(destination, JSON.stringify(report, null, 2) + "\n");
}
