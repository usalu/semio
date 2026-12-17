import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await readFile(target, "utf8");
const anchor = '    await waitForCanvasColor(imagePanel.locator("[data-layers-json]").first(), [23, 120, 80]);\n    await edit.click();';
assert.equal(source.split(anchor).length, 2, "Viewer workflow anchor changed");
source = source.replace(anchor, `
    await waitForCanvasColor(imagePanel.locator("[data-layers-json]").first(), [23, 120, 80]);
    const viewerSurface = imagePanel.locator("[data-layers-json]").first();
    const layersBeforeViewerInput = await viewerSurface.getAttribute("data-layers-json");
    const canvas = viewerSurface.locator("canvas").first();
    const box = await canvas.boundingBox(); assert(box, "Viewer image canvas must be visible");
    await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
    await page.keyboard.press("b"); await page.keyboard.press("Enter");
    assert.equal(await page.getByRole("application", { name: "Image editor", exact: true }).filter({ visible: true }).count(), 0, "Viewer must expose no visible editor application");
    assert.equal(await viewerSurface.getAttribute("data-layers-json"), layersBeforeViewerInput, "Viewer pointer and edit keys must not mutate layer state");
    await waitForImportedAsset(page, paintedAsset, false, "[id=" + JSON.stringify(imagePanelId) + "] [data-layers-json]");
    await edit.click();`);
const finish = '    console.log("[STAGE] Viewer and Editor round trip passed");';
assert.equal(source.split(finish).length, 2, "Viewer completion anchor changed");
source = source.replace(finish, finish + `
    assert.deepEqual(errors, []);
    console.log("[VIEWER READONLY] pointer, brush shortcut and Enter preserved layer identity and full exported pixels");
    await browser.close(); await rm(downloadsPath, { recursive: true, force: true }); process.exit(0);`);
new Bun.Transpiler({ loader: "tsx" }).transformSync(source);
if (process.argv.includes("--check")) { console.log("[VIEWER READONLY] workflow anchors and transformed syntax verified"); process.exit(0); }
assert(process.argv[2] && !process.argv[2].startsWith("--"), "Pass the React server URL");
process.env.RASTER_CHECK_VIEWER = "1";
process.env.RASTER_WORKFLOW_IMPORT_SIZE = "32";
await plugin({ name: "viewer-readonly", setup(build) { build.onLoad({ filter: /raster-browser-workflow[.]ts$/ }, () => ({ contents: source, loader: "ts", resolveDir: dirname(target) })); } });
await import(target);
