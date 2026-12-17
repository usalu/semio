/** 🔬 Compare production Canvas group pixels with the real WGPU wire's flat fields. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { chromium } from "playwright";

const read = (file: string) => Bun.file(resolve(import.meta.dir, file));
const fixture = await read("canvas-group-overlap-dec13.json").json();
const wire = await read("🗑️generated/wfw/layers.json").json();
const stages = await read("🗑️generated/editor-composed-frame-validation-parity-dec13.json").json();
const modules = new Map<string, string>();
for (const [file, { body, sha }] of Object.entries(stages) as [string, { body: string; sha: string }][]) {
  assert.equal(createHash("sha256").update(body).digest("hex"), sha);
  modules.set(resolve(file), body);
}
const bundle = await Bun.build({
  entrypoints: [resolve(import.meta.dir, "canvas-group-overlap-entry-dec13.ts")],
  target: "browser", format: "esm", define: { "import.meta.vitest": "undefined" },
  plugins: [{ name: "staged-group-painter", setup(build) {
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
  const page = await browser.newPage({ viewport: { width: 32, height: 32 } });
  await page.addScriptTag({ type: "module", content: await main.text() });
  await page.waitForFunction(() => typeof (window as any).checkGroupPixels === "function");
  const actual = await page.evaluate(input => (window as any).checkGroupPixels(input), { fixture, wire });
  const expected = fixture.cases.map(({ name, isolated, flat }: any) => ({ name, isolated, flat }));
  assert.deepEqual(actual, expected);
  console.log(JSON.stringify({ chromium: browser.version(), actual }));
} finally {
  await browser.close();
}
