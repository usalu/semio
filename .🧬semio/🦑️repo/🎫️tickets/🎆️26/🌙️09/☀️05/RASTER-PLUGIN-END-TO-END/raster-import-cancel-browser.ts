import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await readFile(target, "utf8");
const anchor = "  const sourcePng = await importPng(page);";
assert.equal(source.split(anchor).length, 2, "Expected one chooser entrypoint");
source = source.replace(anchor, `
  const importSurface = page.locator(composite).first();
  const oldLayers = await importSurface.getAttribute("data-layers-json");
  const oldPng = await png(page);
  const name = "raster-import-cancel.png";
  const extent = 512;
  const raw = Buffer.alloc(extent * extent * 4);
  for (let i = 0; i < raw.length; i += 4) raw.set([88, 125, 219, 255], i);
  const file = await sharp(raw, { raw: { width: extent, height: extent, channels: 4 } }).png().toBuffer();
  const fileChooser = page.waitForEvent("filechooser");
  await action(page, "importPng");
  const chooser = await fileChooser;
  await chooser.setFiles({ name, mimeType: "image/png", buffer: file });
  const taskButton = page.getByRole("button", { name: "Tasks", exact: true });
  await taskButton.click();
  const cancel = page.locator('[data-semio-task-manager-cancel^="operation:"]:visible')
    .and(page.getByRole("button", { name: /^Cancel raster-import-cancel[.]png$/ })).first();
  await cancel.waitFor({ timeout: 15_000 }).catch(async failure => {
    console.log("[IMPORT CANCEL] no native task", await page.getByRole("button", { name: /^Cancel/ }).allTextContents());
    throw failure;
  });
  const operation = await cancel.getAttribute("data-semio-task-manager-cancel");
  assert(operation?.startsWith("operation:"));
  await cancel.click();
  await cancel.waitFor({ state: "hidden", timeout: 70_000 });
  await taskButton.click();
  assert.equal(await importSurface.getAttribute("data-layers-json"), oldLayers, "Native cancellation must preserve the layer stack");
  assert.deepEqual((await png(page)).data, oldPng.data, "Native cancellation must preserve every exported pixel");
  await importPng(page);
  const nextImportedAsset = await importedAsset(page);
  assert(nextImportedAsset, "A fresh chooser import must succeed after retirement");
  await action(page, "undo");
  await page.waitForFunction(({ selector, layers }) => document.querySelector(selector)?.getAttribute("data-layers-json") === layers,
    { selector: composite, layers: oldLayers }, { timeout: 40_000 });
  assert.deepEqual((await png(page)).data, oldPng.data, "Undo of the next import must exactly remove it");
  console.log("[IMPORT CANCEL] exact native cancellation, next import, and Undo passed", operation);
  await browser.close();
  await rm(downloadsPath, { recursive: true, force: true });
  process.exit(0);
  ` + anchor);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("Public PNG import cancellation fixture anchors and syntax verified");
  process.exit(0);
}
assert(process.argv[2]?.startsWith("http://127.0.0.1:"), "Provide the normal React preview URL");
await plugin({
  name: "raster-import-cancellation",
  setup(build) {
    build.onLoad({filter: /raster-browser-workflow[.]ts$/}, () => ({contents:source, loader:"ts", resolveDir:dirname(target)}));
  },
});
await import(target);
