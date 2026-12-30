import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { writeFile, mkdir } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const out = join(import.meta.dirname, "🗑️generated", "renderer-opening");
await mkdir(out, { recursive: true });
const shot = join(import.meta.dirname, "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔲️shot-frame/🟦️.ts");
const built = await Bun.build({
  entrypoints: [join(import.meta.dirname, "🧪️renderer-opening-fixture.tsx")],
  target: "browser",
  define: { "process.env.NODE_ENV": '"production"' },
  plugins: [{ name: "asset-urls", setup(build) {
    build.onResolve({ filter: /^node:/ }, args => ({ path: args.path, namespace: "node-only" }));
    build.onLoad({ filter: /.*/, namespace: "node-only" }, () => ({ contents: "const unused = () => undefined; export const fileURLToPath = unused, pathToFileURL = unused, join = unused, dirname = unused, resolve = unused, readFileSync = unused, readFile = unused, createHash = unused, existsSync = unused; export default {};", loader: "js" }));
    build.onResolve({ filter: /\?url$/ }, args => ({ path: args.path, namespace: "asset-url" }));
    build.onLoad({ filter: /.*/, namespace: "asset-url" }, () => ({ contents: "export default \"\";", loader: "js" }));
  } }, ...existsSync(shot) ? [] : [{ name: "pending-shot-frame", setup(build: import("bun").PluginBuilder) {
    build.onResolve({ filter: /shot-frame/ }, () => ({ path: "shot-frame", namespace: "pending" }));
    build.onLoad({ filter: /.*/, namespace: "pending" }, () => ({ contents: "export const worldShotFitLensV1 = () => undefined; export const useWorldShotViewportReportV1 = () => undefined;", loader: "js" }));
  } }]],
});
assert.ok(built.success, built.logs.join("\n"));
const code = `var __promiseAll = values => Promise.all(values);\n${await built.outputs[0]!.text()}`;
const forest = "/mesh/🏚️abbau-aufbau/👈️hexagonal-cut-concrete-forest-left.glb";
const identity = "/mesh/🧊️hexagonal-cut-concrete-forest-left.glb";
const browser = await chromium.launch({ channel: "chrome", args: ["--use-angle=metal", "--enable-gpu"] });
try {
  for (const colorScheme of ["dark", "light"] as const) {
    const page = await browser.newPage({ colorScheme });
    page.on("pageerror", error => console.log("pageerror", error.message.slice(0, 600)));
    page.on("console", message => { if (message.type() === "error") console.log("console", message.text().slice(0, 600)); });
    await page.goto("http://localhost:6310/block3d/");
    await page.waitForSelector("[data-semio-os-ready]", { state: "attached" });
    const paint = await page.evaluate(() => {
      const root = document.querySelector('[data-surface-id="window:block3d-world"]')!;
      const resolve = (value: string) => {
        const probe = document.createElement("span");
        probe.style.color = value;
        root.append(probe);
        const canvas = document.createElement("canvas").getContext("2d")!;
        canvas.fillStyle = getComputedStyle(probe).color;
        canvas.fillRect(0, 0, 1, 1);
        probe.remove();
        const [r, g, b] = canvas.getImageData(0, 0, 1, 1).data;
        return `#${[r, g, b].map(channel => channel!.toString(16).padStart(2, "0")).join("")}`;
      };
      return { mesh: resolve("color-mix(in oklab, var(--foreground) 45%, var(--panel))"), background: resolve((() => {
        for (let node: Element | null = root; node; node = node.parentElement) {
          const color = getComputedStyle(node).backgroundColor;
          if (color !== "rgba(0, 0, 0, 0)") return color;
        }
        return "Canvas";
      })()) };
    });
    await page.addScriptTag({ content: code, type: "module" });
    await page.waitForFunction(() => (window as any).__fixture);
    for (const fixed of [false, true]) {
      const { image, ...result } = await page.evaluate(([url, mesh, background, after]) => (window as any).__fixture.shade(url, mesh, background, after), [forest, paint.mesh, paint.background, fixed] as const);
      await writeFile(join(out, `shade-${colorScheme}-${fixed ? "after" : "before"}.png`), Buffer.from(image.split(",")[1], "base64"));
      console.log(JSON.stringify({ colorScheme, fixed, ...paint, ...result }));
      if (fixed) assert.ok(result.median > 40 && result.median < 235, "the neutral surface is legible");
    }
    await page.close();
  }

  const page = await browser.newPage();
  await page.addInitScript(() => {
    const held: (() => void)[] = [];
    const Observer = window.ResizeObserver;
    const frame = window.requestAnimationFrame.bind(window);
    let painting = false;
    window.requestAnimationFrame = callback => { if (painting) return frame(callback); held.push(() => frame(callback)); return held.length; };
    window.ResizeObserver = class extends Observer {
      observe(target: Element, options?: ResizeObserverOptions) { if (painting) super.observe(target, options); else held.push(() => super.observe(target, options)); }
    };
    (window as any).__paint = () => { painting = true; held.splice(0).forEach(run => run()); };
  });
  const requests: number[] = [];
  page.on("request", request => { if (decodeURIComponent(request.url()).endsWith(".glb")) requests.push(Date.now()); });
  await page.goto("http://localhost:6310/");
  await page.addScriptTag({ content: code, type: "module" });
  await page.waitForFunction(() => (window as any).__fixture);
  let release = () => {};
  const arrival = new Promise<void>(resolve => { release = resolve; });
  await page.route("**/*.glb", async route => { await arrival; await route.continue(); });
  const started = Date.now();
  await page.evaluate(url => (window as any).__fixture.open(url), identity);
  await page.getByRole("status").filter({ hasText: "Netze werden geladen" }).waitFor({ timeout: 5_000 });
  const requested = requests[0]! - started;
  const before = await page.evaluate(() => ({ canvas: [document.querySelector("canvas")!.width, document.querySelector("canvas")!.height], handedOver: Boolean((window as any).__handedOver) }));
  await page.screenshot({ path: join(out, "opening-unpainted-progress.png"), clip: { x: 0, y: 0, width: 800, height: 420 } });
  await page.evaluate(() => (window as any).__paint());
  await page.waitForFunction(() => (window as any).__handedOver);
  release();
  await page.waitForFunction(() => document.querySelector('[data-slot="world-mesh-loading"]')?.getAttribute("data-pending-meshes") === "0");
  await page.waitForTimeout(1000);
  console.log(JSON.stringify({ unpaintedRequestMs: requested, canvasWhileUnpainted: before.canvas, handedOverWhileUnpainted: before.handedOver, meshRequests: requests.length }));
  assert.equal(before.handedOver, false);
  assert.equal(requests.length, 1, "the canvas reuses the transfer started before it existed");
  await page.screenshot({ path: join(out, "opening-painted.png"), clip: { x: 0, y: 0, width: 800, height: 420 } });
} finally {
  await browser.close();
}
