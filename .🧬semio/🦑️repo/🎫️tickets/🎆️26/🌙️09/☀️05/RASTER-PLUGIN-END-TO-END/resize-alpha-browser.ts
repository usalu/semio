import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join } from "node:path";

const target = join(import.meta.dir, "🔬️raster-browser-workflow.ts");
let source = await Bun.file(target).text();
function substitute(before: string, after: string) {
  assert.equal(source.split(before).length, 2, "Browser workflow anchor changed");
  source = source.replace(before, after);
}

substitute("pixels.set(color, (y * width + x) * 4);", "pixels.set(x < width / 2 ? [255, 0, 0, 255] : [0, 0, 255, 0], (y * width + x) * 4);");
substitute('  assert(before.data.equals(expected), "PNG export differs from the independently decoded centered import and transparent canvas");', `
  assert.deepEqual([...source.data.subarray(16 * 4, 17 * 4)], [0, 0, 255, 0], "Source must carry hidden blue RGB");
  for (let i = 0; i < expected.length; i += 4) if (expected[i + 3] === 0) expected.fill(0, i, i + 3);
  assert.deepEqual(before.data, expected, "The composited source must preserve red and canonical transparent pixels");
`);
substitute("const targetWidth = 48, targetHeight = 40;", "const targetWidth = 64, targetHeight = 32;");
const oracleStart = source.indexOf('    const asymmetric = process.env.RASTER_RESIZE_ASYMMETRIC === "1";');
const oracleEnd = source.indexOf("    const mismatch = result.data.findIndex", oracleStart);
assert(oracleStart >= 0 && oracleEnd > oracleStart, "Bilinear oracle anchors changed");
source = source.slice(0, oracleStart) + `
    assert.deepEqual([result.info.width, result.info.height], [512, 512]);
    const expectedResize = Buffer.alloc(result.data.length);
    const centeredX = (result.info.width - targetWidth) / 2;
    const centeredY = (result.info.height - targetHeight) / 2;
    for (let y = 0; y < targetHeight; y++) {
      for (let x = 0; x < targetWidth; x++) {
        const sample = (x + 0.5) / 2 - 0.5;
        const alpha = Math.round(255 * Math.max(0, Math.min(1, 16 - sample)));
        const offset = ((centeredY + y) * 512 + centeredX + x) * 4;
        if (alpha) expectedResize.set([255, 0, 0, alpha], offset);
      }
    }
    const ramp = [30, 31, 32, 33].map(x => expectedResize[(centeredY * 512 + centeredX + x) * 4 + 3]);
    assert.deepEqual(ramp, [255, 191, 64, 0], "Independent coverage ramp across the alpha edge");
    console.log("[BILINEAR ALPHA] expected centered premultiplied ramp", ramp);
` + source.slice(oracleEnd);
substitute(
  'console.log("[STAGE] Bilinear resize, opaque edges, exact Undo/Redo passed", { targetWidth, targetHeight, minX, minY });',
  'console.log("[BILINEAR ALPHA] full centered RGBA and exact Undo/Redo passed", { targetWidth, targetHeight, centeredX, centeredY });',
);
new Bun.Transpiler({ loader: "tsx" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("[BILINEAR ALPHA] anchors and transformed syntax verified");
  process.exit(0);
}
assert(process.argv[2] && !process.argv[2].startsWith("--"), "Pass the normal React server URL");
process.env.RASTER_CHECK_RESIZE_BILINEAR = "1";
process.env.RASTER_WORKFLOW_IMPORT_SIZE = "32";
await plugin({
  name: "bilinear-alpha-exact",
  setup(build) {
    build.onLoad({ filter: /raster-browser-workflow[.]ts$/ }, () => ({ contents: source, loader: "ts", resolveDir: dirname(target) }));
  },
});
await import(target);
