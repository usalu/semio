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
    const rotated = Buffer.from(before.data);
    for (let y = 0; y < 32; y++) for (let x = 0; x < 32; x++) {
      const from = ((31 - x) * 32 + y) * 4;
      const to = ((top + y) * before.info.width + left + x) * 4;
      rotated.set(source.data.subarray(from, from + 4), to);
    }
    assert(!rotated.equals(before.data), "The input must distinguish a 90 degree rotation");
    const selectImported = async (targetPage: Page) => {
      const { row, panel } = await artifactLayer(targetPage, "Imported Image");
      await row.click();
      await row.and(targetPage.getByRole("treeitem", { selected: true })).waitFor({ timeout: 30000 });
      await panel.click();
    };
    const layer = async (targetPage: Page) => targetPage.locator(composite).first().evaluate(element =>
      JSON.parse(element.getAttribute("data-layers-json") ?? "[]").find((item: { name: string }) => item.name === "Imported Image"));
    const setRotation = async (targetPage: Page, angle: number) => {
      await targetPage.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
      const input = targetPage.locator('input[id$=".transformRotation.input"]:visible').first();
      await input.fill(String(angle));
      await input.press("Tab");
      await targetPage.waitForFunction(({ selector, angle }) => {
        const item = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").find((row: { name: string }) => row.name === "Imported Image");
        const t = item?.transform;
        const radians = angle * Math.PI / 180;
        return t && Math.abs(t.a - Math.cos(radians)) < 1e-8 && Math.abs(t.b - Math.sin(radians)) < 1e-8 && Math.abs(t.c + Math.sin(radians)) < 1e-8 && Math.abs(t.d - Math.cos(radians)) < 1e-8;
      }, { selector: composite, angle }, { timeout: 90000 });
      await targetPage.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
    };
    await selectImported(page);
    const initial = await layer(page);
    assert(initial && initial.imageKey === originalAsset, "The imported layer must retain its source asset");
    await setRotation(page, 90);
    assert.equal((await layer(page))?.imageKey, originalAsset, "Layer rotation must retain source image identity");
    assert.deepEqual((await png(page)).data, rotated, "Rotation must match every independently permuted PNG pixel");
    await action(page, "undo");
    assert.deepEqual((await png(page)).data, before.data, "Undo must restore the exact original PNG");
    await action(page, "redo");
    assert.deepEqual((await png(page)).data, rotated, "Redo must restore the exact rotated PNG");
    assert.equal((await layer(page))?.imageKey, originalAsset);
    const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
    assert.match(archive.name, /\\.semio-archive$/);
    assert(decodeDocumentArchiveBytes(archive.bytes));
    const fresh = await (await browser.newContext(options)).newPage();
    fresh.on("pageerror", error => errors.push(error.message));
    await recordBrowserDiagnostics(fresh); await boot(fresh);
    const [chooser] = await Promise.all([fresh.waitForEvent("filechooser"), action(fresh, IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);
    await chooser.setFiles({ name: archive.name, mimeType: "application/octet-stream", buffer: archive.bytes });
    await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({ timeout: 90000, state: "attached" });
    await waitForImportedAsset(fresh, originalAsset);
    assert.deepEqual((await png(fresh)).data, rotated, "Archive reopen must retain the exact rotated image");
    await selectImported(fresh); await setRotation(fresh, 0);
    assert.equal((await layer(fresh))?.imageKey, originalAsset);
    assert.deepEqual((await png(fresh)).data, before.data, "The reopened transform must remain editable");
    await action(fresh, "undo");
    assert.deepEqual((await png(fresh)).data, rotated, "Undo after reopen must restore rotation");
    assert.deepEqual(errors, []);
    console.log("[LAYER ROTATION] exact PNG, source asset, history and editable archive passed");
    await fresh.context().close(); await browser.close(); await rm(downloadsPath, { recursive: true, force: true }); process.exit(0);
  }
`);
new Bun.Transpiler({ loader: "tsx" }).transformSync(source);
if (process.argv.includes("--check")) { console.log("[LAYER ROTATION] workflow anchor and transformed syntax verified"); process.exit(0); }
assert(process.argv[2] && !process.argv[2].startsWith("--"), "Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE = "32";
process.env.RASTER_RESIZE_ASYMMETRIC = "1";
await plugin({ name: "layer-rotation-exact", setup(build) { build.onLoad({ filter: /raster-browser-workflow[.]ts$/ }, () => ({ contents: source, loader: "ts", resolveDir: dirname(target) })); } });
await import(target);
