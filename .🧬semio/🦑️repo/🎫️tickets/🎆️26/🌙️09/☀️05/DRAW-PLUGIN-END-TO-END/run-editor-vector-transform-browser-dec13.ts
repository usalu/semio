/** 🧪 Compare real browser transform painting with an independent SVG renderer. */
import { createHash } from "node:crypto";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📍️path/🟦️.ts";

const ticket = import.meta.dir;
const read = (file: string) => Bun.file(resolve(ticket, file));
const digest = (body: string) => createHash("sha256").update(body).digest("hex");
const moduleSet = process.argv.includes("--gesture-owner") ? "gesture-owner" : "fresh";
const modules = await read("🗑️generated/editor-transform-" + moduleSet + "-browser-modules-dec13.json").json();
const captured = new Map<string, string>();
for (const [path, entry] of Object.entries(modules) as [string, { body: string; sha: string }][]) {
  if (digest(entry.body) !== entry.sha) throw Error("module digest changed: " + path);
  captured.set(resolve(path), entry.body);
}

const bundle = await Bun.build({
  entrypoints: [resolve(ticket, "editor-vector-transform-browser-entry-dec13.ts")],
  target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" },
  external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
  plugins: [{
    name: "guarded-editor-transform",
    setup(builder) {
      builder.onResolve({ filter: /🎯️local-select/u }, args => {
        const path = resolve(args.resolveDir, args.path);
        if (captured.has(path)) return { path };
      });
      builder.onLoad({ filter: /\.(ts|tsx)$/u }, args => {
        const body = captured.get(args.path);
        if (body !== undefined) return { contents: body, loader: args.path.endsWith(".tsx") ? "tsx" : "ts" };
      });
    },
  }],
});
if (!bundle.success) throw Error(bundle.logs.join("\n"));
const main = bundle.outputs.filter(output => output.kind === "entry-point");
if (main.length !== 1) throw Error("unexpected browser bundle");
const script = await main[0]!.text();
if (script.length > 10_000_000) throw Error("bundle exceeds fixture bound");

const fixture = await read("editor-vector-transform-workflow-dec13.json").json();
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const sharp = require("sharp");
const [width, height] = fixture.viewport;
const points = fixture.samples.map((row: { point: number[] }) => row.point);
const colors = new Map(fixture.layers.map((layer: { id: string; rgba: number[] }) => [layer.id, layer.rgba]));
colors.set("background", [0, 0, 0, 0]);

async function oracle(phase: "baseline" | "partial" | "overlap", to: number[]) {
  const dx = to[0]! - fixture.drag.press[0];
  const dy = to[1]! - fixture.drag.press[1];
  const shapes = fixture.layers.map(({ id, rect, rgba }: { id: string; rect: number[]; rgba: number[] }) => {
    const [x, y, w, h] = rect;
    const translate = id === fixture.drag.target ? ' transform="translate(' + dx + ' ' + dy + ')"' : "";
    return '<rect x="' + x + '" y="' + y + '" width="' + w + '" height="' + h + '" fill="rgb(' + rgba.slice(0, 3).join(",") + ')"' + translate + "/>";
  });
  const image = '<svg xmlns="http://www.w3.org/2000/svg" width="' + width + '" height="' + height + '">' + shapes.join("") + "</svg>";
  const bytes = await sharp(Buffer.from(image)).ensureAlpha().raw().toBuffer();
  const result = points.map(([x, y]: number[]) => [...bytes.subarray((y! * width + x!) * 4, (y! * width + x!) * 4 + 4)]);
  if (JSON.stringify(result) !== JSON.stringify(fixture.samples.map((row: Record<string, string>) => colors.get(row[phase])))) {
    throw Error("independent oracle differs from the declared geometric case " + phase);
  }
  return result;
}

const expected = {
  baseline: await oracle("baseline", fixture.drag.press),
  partial: await oracle("partial", fixture.drag.intermediate),
  overlap: await oracle("overlap", fixture.drag.release),
};

process.env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(process.cwd(), "tools", "ms-playwright");
const browser = await require("playwright").chromium.launch({
  headless: true, executablePath: process.env.DRAW_ORACLE_CHROMIUM,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--renderer-process-limit=1"],
});
try {
  const page = await browser.newPage({ viewport: { width: width + 20, height: height + 20 }, deviceScaleFactor: 1 });
  const errors: string[] = [];
  page.on("pageerror", (error: Error) => errors.push(error.message));
  await page.setContent("<!doctype html><html><body></body></html>");
  await page.addScriptTag({ content: script, type: "module" });
  page.on("console", (message: any) => { if (message.type() === "error") errors.push(message.text()); });
  try {
    await page.waitForFunction(() => typeof (window as any).openVectorTransformFixture === "function", undefined, { timeout: 10000 });
  } catch (error) {
    throw Error(String(error) + " browser errors " + JSON.stringify(errors));
  }
  const rebound = process.argv.includes("--rebind");
  await page.evaluate(({ fixture, rebound }) => (window as any).openVectorTransformFixture(fixture, rebound), { fixture, rebound });
  const canvas = page.locator("canvas");
  const box = await canvas.boundingBox();
  if (!box || box.width !== width || box.height !== height) throw Error("canvas viewport changed");

  const move = ([x, y]: number[]) => page.mouse.move(box.x + x!, box.y + y!);
  const makeFrame = (target: number[]) => page.evaluate((position: number[]) => (window as any).vectorTransformFixture.preview(position), target);
  const checkpoints: Record<string, unknown> = {};
  async function expect(label: string, phase: keyof typeof expected, stable: boolean) {
    const observed = await page.evaluate(() => (window as any).vectorTransformFixture.observe());
    const pixels = observed.samples.map((pixel: number[]) => JSON.stringify(pixel) === JSON.stringify(observed.background) ? [0, 0, 0, 0] : pixel);
    if (JSON.stringify(pixels) !== JSON.stringify(expected[phase])) throw Error(label + " pixels: " + JSON.stringify(observed));
    if (observed.stable !== stable || !observed.frameHash) throw Error(label + " unstable base receipt");
    if (JSON.stringify(observed.layers.map((layer: { id: string }) => layer.id)) !== JSON.stringify(fixture.layers.map((layer: { id: string }) => layer.id))) throw Error(label + " changed authored layer order");
    checkpoints[label] = { pixels, hash: observed.frameHash, stable: observed.stable };
    return observed;
  }

  const waitPointer = async (name: string, count: number) => {
    try {
      await page.waitForFunction(
        ({ name, count }: { name: string; count: number }) => (window as any).vectorTransformFixture.observe().trace.filter((row: { action: string }) => row.action === name).length >= count,
        { name, count }, { timeout: 5000 },
      );
    } catch (error) {
      const observed = await page.evaluate(() => (window as any).vectorTransformFixture?.observe());
      throw Error("waiting for " + name + " " + count + ": " + String(error) + " state " + JSON.stringify(observed) + " browser errors " + JSON.stringify(errors));
    }
  };
  let down = 0;
  let moves = 0;
  const gesture = async () => {
    await move(fixture.drag.press);
    await page.mouse.down();
    await waitPointer("canvasPointerDown", ++down);
    await move(fixture.drag.intermediate);
    await waitPointer("canvasPointerMove", ++moves);
    await makeFrame(fixture.drag.intermediate);
    await expect("partial-" + down, "partial", true);
    await move(fixture.drag.release);
    await waitPointer("canvasPointerMove", ++moves);
    await makeFrame(fixture.drag.release);
    await expect("overlap-" + down, "overlap", true);
  };

  const baseline = await expect("baseline", "baseline", true);
  await canvas.evaluate((element: HTMLCanvasElement) => {
    element.addEventListener("pointerdown", event => { element.dataset.fixturePointerId = String(event.pointerId); });
  });
  await gesture();
  const pointer = await canvas.evaluate((element: HTMLCanvasElement) => ({
    id: Number(element.dataset.fixturePointerId ?? 1),
    captured: element.hasPointerCapture(Number(element.dataset.fixturePointerId ?? 1)),
  }));
  await canvas.dispatchEvent("pointercancel", {
    pointerId: pointer.id, pointerType: "mouse", bubbles: true,
    clientX: box.x + fixture.drag.release[0], clientY: box.y + fixture.drag.release[1],
  });
  await page.mouse.up();
  await waitPointer("canvasPointerUp", 1);
  await page.evaluate(() => (window as any).vectorTransformFixture.cancel());
  const restored = await expect("cancelled", "baseline", true);
  if (restored.frameHash !== baseline.frameHash) throw Error("cancellation changed the stable base");

  await gesture();
  await page.mouse.up();
  await waitPointer("canvasPointerUp", 2);
  await page.evaluate((position: number[]) => (window as any).vectorTransformFixture.commit(position), fixture.drag.release);
  const committed = await expect("committed", "overlap", false);
  const committedLayer = committed.layers.find((layer: { id: string }) => layer.id === fixture.drag.target);
  const matrix = [1, 0, 0, 1, fixture.drag.release[0] - fixture.drag.press[0], fixture.drag.release[1] - fixture.drag.press[1]];
  if (JSON.stringify(committedLayer.transform) !== JSON.stringify(matrix) || committed.frameHash === baseline.frameHash) throw Error("committed matrix or base hash mismatch");
  const terminal = committed.trace.filter((row: { action: string }) => row.action !== "canvasPointerMove");
  const expectedTerminal = [true, false].flatMap(cancelled => [
    { action: "canvasPointerDown", world: fixture.drag.press, cancelled: false },
    { action: "canvasPointerUp", world: fixture.drag.release, cancelled },
  ]);
  if (JSON.stringify(terminal) !== JSON.stringify(expectedTerminal)) throw Error("pointer authority trace: " + JSON.stringify(committed.trace));
  if (rebound) {
    const routes = committed.trace.flatMap((row: { action: string }, index: number) =>
      row.action === "canvasPointerMove" ? [] : [committed.dispatchRevisions[index]]);
    if (routes.length !== 4 || !(routes[0] < routes[1] && routes[2] < routes[3])) {
      throw Error("terminal actions did not reach the updated same-owner callbacks: " + JSON.stringify(routes));
    }
  }
  if (errors.length) throw Error(errors.join("\n"));
  await page.evaluate(() => (window as any).vectorTransformFixture.close());
  const receipt = JSON.stringify({ browser: browser.version(), bundle: digest(script), guardedModules: captured.size, checkpoints, terminal, matrix, trace: committed.trace, cancelCapture: pointer.captured, rebound, dispatchRevisions: committed.dispatchRevisions });
  if (process.argv.includes("--receipt")) await Bun.write(resolve(ticket, "🗑️generated/editor-vector-transform-browser-receipt-dec13.json"), receipt + "\n");
  console.log(receipt);
} finally {
  await browser.close();
}
