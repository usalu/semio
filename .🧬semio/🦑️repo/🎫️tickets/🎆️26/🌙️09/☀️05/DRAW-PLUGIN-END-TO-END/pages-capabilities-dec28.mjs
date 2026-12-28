import { once } from "node:events";
import { createServer } from "node:http";
import { chromium, firefox, webkit } from "playwright";

const runtimes = { chromium, firefox, webkit };
const software = process.argv.includes("--software");
const names = process.argv.slice(2).filter(name => name !== "--software");
const selected = names.length ? names : Object.keys(runtimes);
const server = createServer((request, response) => {
  switch (request.url) {
    case "/probe.mjs":
      response.writeHead(200, { "content-type": "text/javascript" });
      response.end("self.postMessage('ready');");
      break;
    case "/probe.wasm":
      response.writeHead(200, { "content-type": "application/wasm" });
      response.end(Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]));
      break;
    default:
      response.writeHead(200, { "content-type": "text/html" });
      response.end("<!doctype html><title>Semio browser capabilities</title>");
  }
});

server.listen(0, "127.0.0.1");
await once(server, "listening");
const url = `http://127.0.0.1:${server.address().port}/`;
try {
  for (const name of selected) {
    let browser;
    try {
      const args = software && name === "chromium" ? ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] : [];
      browser = await runtimes[name].launch({ headless: true, timeout: 15000, args });
      const page = await browser.newPage();
      await page.goto(url, { waitUntil: "domcontentloaded", timeout: 15000 });
      const capabilities = await page.evaluate(async () => {
        const moduleWorker = await new Promise(resolve => {
          const worker = new Worker("probe.mjs", { type: "module" });
          const done = passed => {
            worker.terminate();
            clearTimeout(timeout);
            resolve(passed);
          };
          const timeout = setTimeout(() => done(false), 5000);
          worker.onmessage = event => done(event.data === "ready");
          worker.onerror = () => done(false);
        }).catch(() => false);
        const streamingWasm = await WebAssembly.instantiateStreaming(fetch("probe.wasm")).then(
          result => result.instance instanceof WebAssembly.Instance,
          () => false,
        );
        const webGpuAdapter = navigator.gpu ? await Promise.race([
          navigator.gpu.requestAdapter().then(Boolean, () => false),
          new Promise(resolve => setTimeout(() => resolve(false), 5000)),
        ]) : false;
        const indexedDb = await new Promise(resolve => {
          const request = indexedDB.open("semio-capabilities");
          request.onerror = () => resolve(false);
          request.onsuccess = () => {
            request.result.close();
            indexedDB.deleteDatabase("semio-capabilities");
            resolve(true);
          };
        }).catch(() => false);
        const locks = await navigator.locks?.request("semio-capabilities", () => true).catch(() => false) ?? false;
        let local = false;
        try {
          localStorage.setItem("semio-capabilities", "1");
          local = localStorage.getItem("semio-capabilities") === "1";
          localStorage.removeItem("semio-capabilities");
        } catch {}
        return {
          jspi: typeof WebAssembly.Suspending === "function" && typeof WebAssembly.promising === "function",
          moduleWorker,
          streamingWasm,
          gzip: typeof DecompressionStream === "function" && Boolean(new DecompressionStream("gzip")),
          serviceWorker: typeof navigator.serviceWorker?.register === "function",
          indexedDb,
          locks,
          localStorage: local,
          webGpu: Boolean(navigator.gpu),
          webGpuAdapter,
        };
      });
      console.log(JSON.stringify({ browser: name, version: browser.version(), softwareFlags: args.length > 0, ...capabilities }));
    } catch (error) {
      console.log(JSON.stringify({ browser: name, error: String(error) }));
      process.exitCode = 1;
    } finally {
      await browser?.close();
    }
  }
} finally {
  server.close();
}
