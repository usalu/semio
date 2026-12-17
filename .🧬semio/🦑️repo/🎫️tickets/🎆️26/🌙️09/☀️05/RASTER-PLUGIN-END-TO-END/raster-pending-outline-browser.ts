import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target = join(import.meta.dir, "raster-react-tool-gestures.ts");
let source = await readFile(target, "utf8");
const once = (anchor: string, replacement: string) => {
  assert.equal(source.split(anchor).length, 2, "Workflow anchor changed " + anchor);
  source = source.replace(anchor, replacement);
};
once('      console.log("Selection tool activated", label);', "      const draftVisible = () => {\n        const canvas = document.querySelector<HTMLCanvasElement>('[data-surface-id$=\":raster-composite\"] canvas[aria-hidden=\"true\"]');\n        const rgba = canvas?.getContext(\"2d\")?.getImageData(0, 0, canvas.width, canvas.height).data;\n        if (!rgba) return false;\n        for (let i = 0; i < rgba.length; i += 4) {\n          if (rgba[i + 3] > 170 && Math.abs(rgba[i] - 40) <= 3 && Math.abs(rgba[i + 1] - 120) <= 3 && Math.abs(rgba[i + 2] - 220) <= 3) return true;\n        }\n        return false;\n      };\n      assert.equal(await page.evaluate(draftVisible), false, \"No prior blue pending outline may remain\");\n      let committedAt = 0;\n      console.log(\"Selection tool activated\", label);");
once('        await page.keyboard.press("Space");\n      } else {\n      await page.mouse.move(start.x, start.y);', '        committedAt = performance.now();\n        await page.keyboard.press("Space");\n      } else {\n      await page.mouse.move(start.x, start.y);');
once('      await page.mouse.up();\n      }\n      await page.waitForFunction(contour, false,', "      committedAt = performance.now();\n      await page.mouse.up();\n      }\n      const pendingStatus = surface.getByRole(\"status\").filter({ hasText: /^Editing image;/ });\n      await pendingStatus.waitFor({ timeout: 2_500 });\n      await page.waitForFunction(draftVisible, undefined, { timeout: 2_500, polling: 50 });\n      const draftMs = Math.round(performance.now() - committedAt);\n      assert(draftMs < 2_500, label + \" must promptly show post-commit feedback\");\n      assert.equal(await page.evaluate(contour, false), false, label + \" pending paint must be distinguishable from committed marching ants\");\n      console.log(\"[PENDING OUTLINE]\", label, { draftMs });\n      await page.waitForFunction(contour, false,");
once('      if (utility === "selectMarquee" && process.env.RASTER_RECTANGLE_TIMING === "1")', '      await pendingStatus.waitFor({ state: "hidden", timeout: 30_000 });\n      assert.equal(await page.evaluate(draftVisible), false, "The committed outline must replace the draft");\n      if (utility === "selectMarquee" && process.env.RASTER_RECTANGLE_TIMING === "1")');
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("Mounted pending outline workflow anchors and syntax verified");
  process.exit(0);
}
assert(process.argv[2]?.startsWith("http://127.0.0.1:"), "Provide the normal React preview URL");
process.env.RASTER_WAND_AFTER_BUCKET_SETTLED = "1";
process.env.RASTER_CHECK_SELECTION_SHAPES = "1";
process.env.RASTER_CHECK_KEYBOARD_LASSO = "1";
process.env.RASTER_SKIP_WAND = "1";
await plugin({
  name: "raster-pending-outline",
  setup(build) {
    build.onLoad({filter: /raster-react-tool-gestures[.]ts$/}, () => ({contents:source, loader:"ts", resolveDir:dirname(target)}));
  },
});
await import(target);
