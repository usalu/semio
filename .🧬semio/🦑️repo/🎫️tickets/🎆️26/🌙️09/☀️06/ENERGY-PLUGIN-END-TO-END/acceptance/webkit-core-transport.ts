/** 🧊️ Compares WebKit compilation of the installed engine from the network and from Cache Storage without mounting the shell. */
import {strict as assert} from "node:assert";
import {join, resolve} from "node:path";
import {loadPlaywrightV1} from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import {repo} from "./site-context.ts";

const [site, report] = process.argv.slice(2);
assert.ok(site && report, "Expected the Pages directory and diagnostic report path");
const folder = resolve(site), release = await Bun.file(join(folder, "release.json")).json() as {large: Record<string, string>};
const core = Object.entries(release.large).find(([name]) => name.includes("/🔋️energy/") && name.endsWith(".core.wasm.gz.bin"));
assert.ok(core);
const [asset, digest] = core, file = Bun.file(join(folder, asset));
const {webkit} = await loadPlaywrightV1(repo);
const compiler = `self.onmessage = async ({data}) => {
  try {
    const response = await fetch(data, { cache: "no-store" });
    const stream = response.body.pipeThrough(new DecompressionStream("gzip"));
    const module = await WebAssembly.compileStreaming(new Response(stream, {headers: {"content-type": "application/wasm"}}));
    self.postMessage({exports: WebAssembly.Module.exports(module).length, length: response.headers.get("content-length")});
  } catch (error) { self.postMessage({error: String(error)}); }
};`;
const browser = await webkit.launch({headless: true});
const results = [];
try {
  for (const cached of [false, true]) {
    let downloads = 0;
    const server = Bun.serve({hostname: "127.0.0.1", port: 0, fetch(request) {
      switch (decodeURIComponent(new URL(request.url).pathname)) {
        case "/storage-worker.js": return new Response(Bun.file(join(folder, "storage-worker.js")), {headers: {"content-type": "text/javascript"}});
        case "/compiler.js": return new Response(compiler, {headers: {"content-type": "text/javascript"}});
        case asset:
          downloads++;
          return new Response(file, {headers: {"content-type": "application/octet-stream", "content-length": String(file.size)}});
        default: return new Response("<!doctype html><title>Engine transport</title>", {headers: {"content-type": "text/html"}});
      }
    }});
    const context = await browser.newContext();
    try {
      const page = await context.newPage();
      await page.goto(server.url.href);
      await page.evaluate(() => navigator.serviceWorker.register("/storage-worker.js").then(() => null));
      await page.waitForFunction(() => Boolean(navigator.serviceWorker.controller));
      if (cached) {
        await page.evaluate(async asset => {
          const response = await fetch(asset, {cache: "no-store"});
          const reader = response.body!.getReader();
          while (!(await reader.read()).done) {}
        }, asset);
        await page.waitForFunction(async digest => (await (await caches.open("semio-site-release")).keys()).some(key => new URL(key.url).pathname === `/semio-release/${digest}`), digest, {timeout: 10_000});
      }
      const before = downloads, started = performance.now();
      const outcome = await page.evaluate(asset => new Promise<{exports?: number; length?: string; error?: string}>(resolve => {
        const worker = new Worker("/compiler.js", {type: "module"});
        const finish = (result: {exports?: number; length?: string; error?: string}) => { clearTimeout(timeout); worker.terminate(); resolve(result); };
        const timeout = setTimeout(() => finish({error: "the compiler did not reply"}), 30_000);
        worker.onmessage = event => finish(event.data);
        worker.onerror = event => finish({error: event.message});
        worker.postMessage(asset);
      }), asset);
      results.push({cached, downloads: downloads - before, elapsedMs: Math.round(performance.now() - started), ...outcome});
    } catch (error) {
      results.push({cached, error: String(error).split("\n")[0]});
    } finally {
      await context.close();
      await server.stop(true);
    }
  }
  await Bun.write(report, JSON.stringify(results, null, 2) + "\n");
  console.log(JSON.stringify(results));
  assert.ok(results.every(row => !row.error && row.exports && row.downloads === (row.cached ? 0 : 1)));
} finally {
  await browser.close();
}
