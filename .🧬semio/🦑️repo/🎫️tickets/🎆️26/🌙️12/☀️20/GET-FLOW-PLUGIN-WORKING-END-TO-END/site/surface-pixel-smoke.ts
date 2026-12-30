import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { PNG } from "pngjs";

const expected = process.argv[2]?.toLowerCase();
assert.match(expected ?? "", /^[0-9a-f]{64}$/, "supply the verified Surface WASM SHA-256");
const root = resolve(".cache/b/p/m/browser/release/wasm-packages/c31d3002bfa916304f57c297");
const paths = ["framework_surface.js", "framework_surface_bg.wasm", ".semio-artifact.json"].map(name => resolve(root, name));
const read = () => Promise.all(paths.map(path => Bun.file(path).arrayBuffer()));
const hash = (bytes: ArrayBuffer) => createHash("sha256").update(new Uint8Array(bytes)).digest("hex");
const before = await read();
const digests = before.map(hash);
assert.equal(digests[1], expected);
const receipt = JSON.parse(new TextDecoder().decode(before[2]));
assert.equal(receipt.version, 1);
assert.equal(receipt.owner, "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/Cargo.toml:wasm-package");
assert.ok(receipt.files.includes("framework_surface.js") && receipt.files.includes("framework_surface_bg.wasm"));

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch(request) {
    switch (new URL(request.url).pathname) {
      case "/framework_surface.js": return new Response(before[0], { headers: { "content-type": "text/javascript" } });
      case "/framework_surface_bg.wasm": return new Response(before[1], { headers: { "content-type": "application/wasm" } });
      default: return new Response('<style>html,body{margin:0}canvas{display:block;width:128px;height:128px}</style><canvas id="surface"></canvas>', { headers: { "content-type": "text/html" } });
    }
  },
});
const deadline = async <T>(work: Promise<T>, ms: number): Promise<T> => {
  let timer: ReturnType<typeof setTimeout> | undefined;
  try { return await Promise.race([work, new Promise<never>((_, reject) => { timer = setTimeout(() => reject(Error("surface smoke deadline exceeded")), ms); })]); }
  finally { if (timer) clearTimeout(timer); }
};
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
try {
  browser = await chromium.launch({ channel: process.env.SEMIO_FLOW_TEST_BROWSER_CHANNEL ?? "chrome", headless: true, timeout: 15000 });
  const page = await browser.newPage({ viewport: { width: 128, height: 128 }, deviceScaleFactor: 1 });
  await page.goto(server.url.href);
  const backend = await deadline(page.evaluate(async () => {
    const bindings = await import("/framework_surface.js");
    const bytes = await (await fetch("/framework_surface_bg.wasm")).arrayBuffer();
    await bindings.default({ module_or_path: bytes });
    const session = new bindings.RasterSession();
    await session.attachCanvas(document.querySelector("#surface"), 128, 128, 1);
    if (!session.gpuReady()) throw Error("Surface canvas did not attach");
    session.setCamera(0, 0, 1);
    session.syncDocumentJson(JSON.stringify({ schema: "raster.document", layers: [] }));
    session.renderFrame();
    await new Promise(requestAnimationFrame);
    (window as any).surfaceSmokeSession = session;
    return document.querySelector<HTMLCanvasElement>("#surface")!.getContext("2d") ? "canvas-2d" : "webgpu";
  }), 20000);
  const countRed = (png: Buffer) => {
    const image = PNG.sync.read(png);
    let count = 0;
    for (let i = 0; i < image.data.length; i += 4) {
      if (image.data[i]! >= 170 && image.data[i + 1]! <= 40 && image.data[i + 2]! <= 40 && image.data[i + 3]! >= 240) count++;
    }
    return count;
  };
  const canvas = page.locator("#surface");
  const baseline = countRed(await canvas.screenshot({ timeout: 5000 }));
  assert.equal(baseline, 0, "empty canvas already contains red witness pixels");
  const interaction = await deadline(page.evaluate(async () => {
    const session = (window as any).surfaceSmokeSession;
    const image = document.createElement("canvas");
    image.width = image.height = 8;
    const context = image.getContext("2d")!;
    context.fillStyle = "rgb(200, 0, 0)";
    context.fillRect(0, 0, 8, 8);
    const blob = await new Promise<Blob>((resolve, reject) => image.toBlob(value => value ? resolve(value) : reject(Error("PNG encoding failed")), "image/png"));
    session.syncDocumentJson(JSON.stringify({ schema: "raster.document", layers: [{ kind: "pixel", id: "p", imageKey: "k", width: 8, height: 8, transform: { x: 0, y: 0, a: 1, b: 0, c: 0, d: 1 } }] }));
    session.uploadRasterImageKey("k", new Uint8Array(await blob.arrayBuffer()));
    const cameraBefore = JSON.parse(session.cameraJson());
    session.wheelScreen(64, 64, -1);
    const cameraAfter = JSON.parse(session.cameraJson());
    let composite: number[] | null = null;
    for (let frame = 0; frame < 120; frame++) {
      session.renderFrame();
      await new Promise(requestAnimationFrame);
      const sample = session.sampleComposite(0, 0, 1);
      if (sample && sample[0] >= 170 && sample[1] <= 40 && sample[2] <= 40 && sample[3] >= 240) {
        composite = Array.from(sample);
        session.renderFrame();
        await new Promise(requestAnimationFrame);
        break;
      }
    }
    return { cameraBefore, cameraAfter, composite };
  }), 20000);
  assert.ok(interaction.cameraAfter.zoom > interaction.cameraBefore.zoom, "wheel gesture did not zoom");
  assert.ok(interaction.composite, "red fixture did not reach the real composite within 120 frames");
  const drawn = countRed(await canvas.screenshot({ timeout: 5000 }));
  assert.ok(drawn >= 8, `expected rendered red pixels, got ${drawn}`);
  assert.deepEqual((await read()).map(hash), digests, "publication changed during smoke");
  await page.evaluate(() => (window as any).surfaceSmokeSession.free());
  console.log(JSON.stringify({ browser: browser.version(), backend, wasmSha256: digests[1], jsSha256: digests[0], baselineRedPixels: baseline, drawnRedPixels: drawn, interaction }));
} finally {
  await browser?.close();
  await server.stop(true);
}
