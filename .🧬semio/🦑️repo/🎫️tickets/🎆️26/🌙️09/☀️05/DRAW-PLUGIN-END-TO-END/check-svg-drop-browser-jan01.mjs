import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

const shell = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const planner = resolve(shell, "🛬️natural-file-drop/🧩️placement/🟦️.ts");
const fixture = resolve(shell, "🧪️tests/🛬️natural-file-drop-placement/🧫️fixtures/🔣️.json");
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs"));
const { chromium, webkit } = require("playwright");
const chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const entry = fileURLToPath(new URL("./🗑️generated/svg-drop-browser.ts", import.meta.url));
await writeFile(entry, 'import { planDroppedFilesV1 } from ' + JSON.stringify(planner) + '; Object.assign(globalThis, { planDroppedFilesV1 });');
const build = await Bun.build({ entrypoints: [entry], target: "browser", format: "iife" });
assert(build.success, String(build.logs));
const bundle = await build.outputs[0].text();
const rows = JSON.parse(await readFile(fixture, "utf8"));
const blank = rows.find(row => row.files.some(file => file.type === "" && /\.svg$/i.test(file.name)));
assert(blank);

for (const engine of [chromium, webkit]) {
  const browser = await engine.launch(engine === chromium && existsSync(chrome) ? { executablePath: chrome } : {});
  try {
    const page = await browser.newPage();
    await page.addScriptTag({ content: bundle });
    const result = await page.evaluate(async row => {
      const transfer = new DataTransfer();
      for (const { name, type } of row.files) {
        transfer.items.add(new File(['<svg xmlns="http://www.w3.org/2000/svg" id="' + name + '"/>'], name, { type }));
      }
      const files = Array.from(transfer.files);
      const measured = [];
      const steps = await globalThis.planDroppedFilesV1(files, { x: row.point[0], y: row.point[1] }, async file => {
        measured.push(file.name);
        return { width: 0, height: 0 };
      });
      return {
        mime: files.map(file => file.type),
        measured,
        steps: steps.map(step => step.kind === "paste" ? {
          kind: step.kind,
          files: step.texts.map(text => new DOMParser().parseFromString(text, "image/svg+xml").documentElement.getAttribute("id")),
          position: step.position,
          anchor: step.anchor,
        } : { kind: step.kind, file: step.file.name, args: step.args }),
      };
    }, blank);
    assert.deepEqual(result.mime, blank.files.map(file => file.type));
    assert.equal(result.measured.length, blank.measurements);
    assert.deepEqual(result.steps, blank.steps);
    console.log(engine.name(), blank.name, result.steps[0].files.length, "files");
    const limits = await page.evaluate(async () => {
      const plan = globalThis.planDroppedFilesV1;
      const dimensions = async () => ({ width: 0, height: 0 });
      const svg = "<svg/>";
      const limit = new TextEncoder().encode(svg).length;
      const large = new File(["<svg>" + " ".repeat(256) + "</svg>"], "large.svg", { type: "image/svg+xml" });
      let reads = 0;
      const originalText = large.text.bind(large);
      Object.defineProperty(large, "text", { value: async () => { reads++; return originalText(); } });
      const [largeStep] = await plan([large], undefined, dimensions, true, limit);
      const bom = new File([new Uint8Array([0xef, 0xbb, 0xbf]), svg], "bom.svg", { type: "image/svg+xml" });
      const [bomStep] = await plan([bom], undefined, dimensions, true, limit);
      const invalid = new File([new Uint8Array([0xff, 0xff]), svg], "invalid.svg", { type: "image/svg+xml" });
      const [invalidStep] = await plan([invalid], undefined, dimensions, true, limit + 2);
      return {
        reads,
        retainsLargeFile: largeStep.kind === "import" && largeStep.file === large,
        acceptsBOM: bomStep.kind === "paste" && bomStep.texts[0] === svg,
        retainsExpandedUTF8: invalidStep.kind === "import" && invalidStep.file === invalid,
      };
    });
    assert.deepEqual(limits, { reads: 0, retainsLargeFile: true, acceptsBOM: true, retainsExpandedUTF8: true });
    console.log(engine.name(), "SVG bytes, BOM, and expanded UTF-8 limits");

  } finally {
    await browser.close();
  }
}
