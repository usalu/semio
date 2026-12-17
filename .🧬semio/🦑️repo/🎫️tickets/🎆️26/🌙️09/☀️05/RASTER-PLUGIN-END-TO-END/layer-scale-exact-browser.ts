import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await readFile(target, "utf8");
const anchor = '  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length, 2, "Workflow anchor changed");
source = source.replace(anchor, anchor + `
  {
    assert.deepEqual([source.info.width, source.info.height], [32, 32]);
    const scaled = Buffer.alloc(before.data.length);
    for (let y = 0; y < 32; y++) for (let x = 0; x < 64; x++) {
      const from = (y * 32 + Math.floor(x / 2)) * 4;
      const to = ((top + y) * before.info.width + left - 16 + x) * 4;
      scaled.set(source.data.subarray(from, from + 4), to);
    }
    assert(!scaled.equals(before.data), "The fixture must distinguish horizontal scaling");
    const { row, panel } = await artifactLayer(page, "Imported Image");
    await row.click(); await row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30000 }); await panel.click();
    const layer = async () => surface.evaluate(element => JSON.parse(element.getAttribute("data-layers-json") ?? "[]").find((item: { name: string }) => item.name === "Imported Image"));
    assert.equal((await layer())?.imageKey, originalAsset);
    await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
    const input = page.locator('input[id$=".transformScaleX.input"]:visible').first();
    await input.fill("2"); await input.press("Tab");
    await page.waitForFunction(selector => {
      const item = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").find((row: { name: string }) => row.name === "Imported Image");
      const t = item?.transform;
      return t && Math.abs(t.a - 2) < 1e-8 && Math.abs(t.b) < 1e-8 && Math.abs(t.c) < 1e-8 && Math.abs(t.d - 1) < 1e-8;
    }, composite, { timeout: 90000 });
    await page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
    assert.equal((await layer())?.imageKey, originalAsset, "Scale must retain the source asset");
    assert.deepEqual((await png(page)).data, scaled, "Scale must match every independently sampled RGBA pixel");
    await action(page, "undo");
    assert.deepEqual((await png(page)).data, before.data, "Undo must restore the exact original PNG");
    await action(page, "redo");
    assert.deepEqual((await png(page)).data, scaled, "Redo must restore the exact scaled PNG");
    assert.equal((await layer())?.imageKey, originalAsset);
    assert.deepEqual(errors, []);
    console.log("[LAYER SCALE] full RGBA, source identity and undo/redo passed");
    await browser.close(); await rm(downloadsPath, { recursive: true, force: true }); process.exit(0);
  }
`);
new Bun.Transpiler({ loader: "tsx" }).transformSync(source);
if (process.argv.includes("--check")) { console.log("[LAYER SCALE] workflow anchor and transformed syntax verified"); process.exit(0); }
assert(process.argv[2] && !process.argv[2].startsWith("--"), "Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE = "32";
process.env.RASTER_RESIZE_ASYMMETRIC = "1";
await plugin({ name: "layer-scale-exact", setup(build) { build.onLoad({ filter: /raster-browser-workflow[.]ts$/ }, () => ({ contents: source, loader: "ts", resolveDir: dirname(target) })); } });
await import(target);
