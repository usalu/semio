import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join } from "node:path";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let workflow = await Bun.file(target).text();
const start = '    const near = await waitForCanvasColor(surface, [32, 120, 80]);';
const end = '    const gesture = async (point: { x: number; y: number }, modifiers: string[]) => {';
const scope = '  if (process.env.RASTER_CHECK_WAND_MERGE === "1") {';
assert.equal(workflow.split(scope).length, 2);
const block = workflow.indexOf(scope);
const from = workflow.indexOf(start, block), to = workflow.indexOf(end, from);
assert(from > block && from - block < 190 && to > from && to - from < 1400);
workflow = workflow.slice(0, from) + `
    assert.deepEqual([source.info.width, source.info.height], [32, 32]);
    const imageCanvas = surface.locator("canvas").first();
    const box = await imageCanvas.boundingBox();
    assert(box, "Raster canvas must be visible");
    const rendered = await sharp(await imageCanvas.screenshot({ animations: "disabled", scale: "css" })).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
    const colors = [[23, 120, 80], [32, 120, 80], [230, 215, 200]];
    let minX = rendered.info.width, maxX = -1, minY = rendered.info.height, maxY = -1;
    for (let y = 0; y < rendered.info.height; y++) for (let x = 0; x < rendered.info.width; x++) {
      const i = (y * rendered.info.width + x) * 4;
      if (!colors.some(rgb => rgb.every((value, channel) => Math.abs(rendered.data[i + channel]! - value) <= 3))) continue;
      minX = Math.min(minX, x); maxX = Math.max(maxX, x);
      minY = Math.min(minY, y); maxY = Math.max(maxY, y);
    }
    assert(maxX - minX >= 15 && maxY - minY >= 15, "Source image bounds must be visible");
    const sourceBox = {
      x: box.x + minX * box.width / rendered.info.width,
      y: box.y + minY * box.height / rendered.info.height,
      width: (maxX - minX + 1) * box.width / rendered.info.width,
      height: (maxY - minY + 1) * box.height / rendered.info.height,
    };
    const screen = (x: number, y: number) => ({
      x: sourceBox.x + sourceBox.width * x / 32,
      y: sourceBox.y + sourceBox.height * y / 32,
    });
    const leftSeed = screen(2.5, 16.5), separate = screen(24.5, 16.5);
    for (const point of [leftSeed, separate]) {
      assert(await editor.evaluate((element, where) => element.contains(document.elementFromPoint(where.x, where.y)), point), "Wand seed must reach the editor");
    }
    const identify = async (leftSelected: boolean, rightSelected: boolean) => {
      const stage = await page.waitForFunction(({ selector, sourceBox, flags }) => {
        const overlay = document.querySelector<HTMLCanvasElement>(selector + ' canvas[aria-hidden="true"]');
        const context = overlay?.getContext("2d");
        if (!overlay || !context) return false;
        const bounds = overlay.getBoundingClientRect();
        const cuts = [
          [sourceBox.x - 3, sourceBox.x + sourceBox.width * 10 / 32],
          [sourceBox.x + sourceBox.width * 14 / 32, sourceBox.x + sourceBox.width + 3],
        ];
        const canvasX = (x: number) => (x - bounds.left) * overlay.width / bounds.width;
        const canvasY = (y: number) => (y - bounds.top) * overlay.height / bounds.height;
        const y0 = Math.max(0, Math.floor(canvasY(sourceBox.y - 3)));
        const y1 = Math.min(overlay.height, Math.ceil(canvasY(sourceBox.y + sourceBox.height + 3)));
        if (y1 <= y0) return false;
        const counts = cuts.map(([lo, hi]) => {
          const x0 = Math.max(0, Math.floor(canvasX(lo!)));
          const x1 = Math.min(overlay.width, Math.ceil(canvasX(hi!)));
          let black = 0, white = 0;
          if (x1 <= x0) return { black, white };
          const data = context.getImageData(x0, y0, x1 - x0, y1 - y0).data;
          for (let i = 0; i < data.length; i += 4) {
            if (data[i + 3]! < 250) continue;
            if (data[i]! < 6 && data[i + 1]! < 6 && data[i + 2]! < 6) black++;
            if (data[i]! > 249 && data[i + 1]! > 249 && data[i + 2]! > 249) white++;
          }
          return { black, white };
        });
        return counts.every(({black, white}, i) => flags[i] ? black > 0 && white > 0 : black === 0 && white === 0) ? counts : false;
      }, { selector: composite, sourceBox, flags: [leftSelected, rightSelected] }, { timeout: 60_000 });
      console.log("[WAND MERGE OUTLINE]", {leftSelected, rightSelected, counts: await stage.jsonValue()});
      await stage.dispose();
    };
` + workflow.slice(to);
const gesture = "    await gesture(bucketPoint, []);";
assert.equal(workflow.split(gesture).length, 2);
workflow = workflow.replace(gesture, "    await gesture(leftSeed, []);");
const tail = `    await waitForImportedAsset(page, originalAsset);
    await editor.focus();
    await editor.press("ControlOrMeta+d");
    await identify(false, false);
    console.log("[STAGE] Wand replace, add, subtract, intersect, and exact selection clipping passed");`;
assert.equal(workflow.split(tail).length, 2);
workflow = workflow.replace(tail, `    await waitForImportedAsset(page, originalAsset);
    assert.deepEqual((await png(page)).data, before.data, "Wand clipping Undo must recover the full image");
    await action(page, "redo");
    await waitForImportedAsset(page, originalAsset, true);
    assert.deepEqual((await png(page)).data, clipped, "Wand clipping Redo must recover the exact selected clear");
    await action(page, "undo");
    await waitForImportedAsset(page, originalAsset);
    await editor.focus();
    await editor.press("ControlOrMeta+d");
    await identify(false, false);
    console.log("[STAGE] Wand replace, add, subtract, intersect, and exact selection clipping passed");
    if (process.env.RASTER_WAND_MERGE_ONLY === "1") {
      assert.deepEqual(errors, []);
      await browser.close();
      await rm(downloadsPath, { recursive: true, force: true });
      process.exit(0);
    }`);
new Bun.Transpiler({ loader: "ts" }).transformSync(workflow);
if (process.argv.includes("--check")) {
  console.log("Wand merge contour probe source anchors and syntax verified");
  process.exit(0);
}
assert.equal(process.env.RASTER_CHECK_WAND_MERGE, "1");
assert.equal(process.env.RASTER_CHECK_BUCKET_REGIONS, "1");
await plugin({
  name: "raster-wand-merge-contours",
  setup(builder) {
    builder.onLoad({filter: /raster-browser-workflow[.]ts$/}, () => ({
      contents: workflow, loader: "ts", resolveDir: dirname(target),
    }));
  },
});
await import(target);
