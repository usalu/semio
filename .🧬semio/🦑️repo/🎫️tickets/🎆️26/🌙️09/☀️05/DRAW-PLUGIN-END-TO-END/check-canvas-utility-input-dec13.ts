/** 🔬 Exercise Canvas2D utility ownership before the new frame paints. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { chromium } from "playwright";

const read = (name: string) => Bun.file(resolve(import.meta.dir, name));
const fixture = await read("canvas-utility-input-cases-dec13.json").json();
const source = await read("🗑️generated/editor-composed-frame-validation-parity-dec13.json").json();
const baseline = process.argv.includes("--baseline");
const candidate = baseline ? null : await read("🗑️generated/browser-canvas-utility-input-dec13.json").json();
const sha = (body: string) => createHash("sha256").update(body).digest("hex");
const modules = new Map<string, string>();
const dependencies = await read("🗑️generated/editor-composed-surface-dependencies-dec13.json").json();
for (const records of [dependencies, source]) {
  for (const [path, record] of Object.entries(records) as [string, { body: string; sha: string }][]) {
    assert.equal(sha(record.body), record.sha);
    modules.set(resolve(path), record.body);
  }
}
if (candidate) {
  const path = resolve(candidate.path);
  assert.equal(sha(modules.get(path)!), candidate.base);
  assert.equal(sha(candidate.body), candidate.sha);
  modules.set(path, candidate.body);
}
const bundle = await Bun.build({
  entrypoints: [resolve(import.meta.dir, "canvas-utility-input-entry-dec13.ts")],
  target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" },
  plugins: [{ name: "staged-canvas", setup(build) {
    build.onResolve({ filter: /🎯️local-select/u }, args => {
      const path = resolve(args.resolveDir, args.path);
      if (modules.has(path)) return { path };
    });
    build.onLoad({ filter: /\.ts$/u }, ({ path }) => {
      const body = modules.get(path);
      return body === undefined ? undefined : { contents: body, loader: "ts" };
    });
  } }],
});
assert.ok(bundle.success, bundle.logs.join("\n"));
const main = bundle.outputs.find(output => output.kind === "entry-point");
assert.ok(main);
const browser = await chromium.launch({ headless: true, executablePath: process.env.DRAW_ORACLE_CHROMIUM,
  args: ["--renderer-process-limit=1"] });
try {
  const page = await browser.newPage({ viewport: { width: 32, height: 32 }, deviceScaleFactor: 1 });
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.addScriptTag({ type: "module", content: await main.text() });
  await page.waitForFunction(() => typeof (window as any).probeCanvasUtilityInput === "function");
  const actual = await page.evaluate(input => (window as any).probeCanvasUtilityInput(input), fixture);
  const expected = fixture.cases.map(({ name, expected }: { name: string; expected: string }) =>
    expected === "pan" ? { name, calls: [], moves: [[10, 13]] } :
      { name, calls: ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp"], moves: [] });
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ browser: browser.version(), baseline, actual }));
  assert.deepEqual(actual, expected);
} finally {
  await browser.close();
}
