import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { join } from "node:path";
import { chromium } from "playwright";

const directory = process.argv[2];
const backend = process.argv[3] ?? "canvas2d";
assert(["canvas2d", "auto"].includes(backend), "Expected canvas2d or auto");
assert(directory, "Expected the published Surface browser package directory");
const owner = JSON.parse(await readFile(join(directory, ".semio-artifact.json"), "utf8"));
assert.equal(owner.version, 1);
assert.match(owner.owner, /surface.*Cargo\.toml:wasm-package/u);
const moduleFile = "framework_surface.js";
const wasmFile = "framework_surface_bg.wasm";
assert(owner.files.includes(moduleFile) && owner.files.includes(wasmFile));
const moduleBytes = await readFile(join(directory, moduleFile));
const wasmBytes = await readFile(join(directory, wasmFile));
const files = new Map([
  ["/", ["text/html", '<!doctype html><canvas id="canvas" width="640" height="480"></canvas>']],
  ["/" + moduleFile, ["text/javascript", moduleBytes]],
  ["/" + wasmFile, ["application/wasm", wasmBytes]],
]);
const server = createServer((request, response) => {
  const file = files.get(request.url);
  if (!file) return response.writeHead(404).end();
  response.writeHead(200, { "content-type": file[0] }).end(file[1]);
});
await new Promise((resolve, reject) => {
  server.once("error", reject);
  server.listen(0, "127.0.0.1", resolve);
});

try {
  const address = server.address();
  assert(address && typeof address !== "string");
  const browser = await chromium.launch({ channel: process.env.GIS_CHROMIUM_CHANNEL ?? "chrome" });
  try {
    const page = await browser.newPage();
    await page.goto("http://127.0.0.1:" + address.port + "/", { timeout: 10000 });
    const result = await page.evaluate(async backend => {
      let phase = "import";
      try {
        const surface = await import("/framework_surface.js");
        phase = "initialize";
        await surface.default();
        phase = "session";
        const session = new surface.MapSession();
        try {
          const canvas = document.querySelector("canvas"), before = performance.now();
          phase = backend === "auto" ? "attachCanvas" : "attachCanvas2d";
          if (backend === "auto") {
            let timeout;
            try {
              await Promise.race([
                session.attachCanvas(canvas, 640, 480, 1),
                new Promise((_resolve, reject) => { timeout = setTimeout(() => reject(new Error("Surface attachment exceeded four seconds")), 4000); }),
              ]);
            } finally { clearTimeout(timeout); }
          } else session.attachCanvas2d(canvas, 640, 480, 1);
          const attachMilliseconds = Math.round(performance.now() - before);
          phase = "renderFrame";
          session.renderFrame();
          return { ok: session.rendererReady(), renderer: canvas.getAttribute("data-map-renderer"), webGpuAvailable: Boolean(navigator.gpu), attachMilliseconds };
        } finally { session.free(); }
      } catch (error) {
        return { ok: false, phase, error: String(error), webGpuAvailable: Boolean(navigator.gpu) };
      }
    }, backend);
    console.log(JSON.stringify({ event: "gis2d-surface-package-probe", backend, ...result, wasmBytes: wasmBytes.length, wasmSha256: createHash("sha256").update(wasmBytes).digest("hex") }));
    assert.equal(result.ok, true, "Published Surface WASM did not start its renderer");
    assert(backend === "auto" ? ["webgpu", "canvas2d"].includes(result.renderer) : result.renderer === "canvas2d");
  } finally { await browser.close(); }
} finally { await new Promise(resolve => server.close(resolve)); }
