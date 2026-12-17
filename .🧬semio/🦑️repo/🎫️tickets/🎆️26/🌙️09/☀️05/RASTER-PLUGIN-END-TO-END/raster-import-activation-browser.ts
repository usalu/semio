import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await readFile(target, "utf8");
const anchor = '  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length, 2, "Expected a unique post-import pixel assertion");
source = source.replace(anchor, anchor + `
  const importLayer = await artifactLayer(page, "Imported Image");
  const layerId = await importLayer.row.getAttribute("id");
  assert(layerId, "The imported layer must have a public tree identity");
  try {
    await importLayer.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ state: "visible", timeout: 8_000 });
  } catch (failure) {
    const selections = await page.getByRole("treeitem", { selected: true }).allTextContents();
    console.log("[IMPORT ACTIVATION] imported", layerId, "selected", JSON.stringify(selections));
    throw failure;
  }
  await importLayer.panel.click();
  const { row: removed } = importLayer;
  await removed.waitFor({ state: "hidden", timeout: 15_000 });
  console.log("[IMPORT ACTIVATION] new row selected without an explicit user selection", layerId);
  await browser.close();
  await rm(downloadsPath, { recursive: true, force: true });
  process.exit(0);
`);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("Public PNG import activation fixture anchors and syntax verified");
  process.exit(0);
}
assert(process.argv[2]?.startsWith("http://127.0.0.1:"), "Provide the normal React preview URL");
await plugin({
  name: "raster-import-activation",
  setup(build) {
    build.onLoad({filter: /raster-browser-workflow[.]ts$/}, () => ({contents:source, loader:"ts", resolveDir:dirname(target)}));
  },
});
await import(target);
