import assert from "node:assert/strict";
import { plugin } from "bun";
import { dirname, join } from "node:path";

const target = join(import.meta.dir, "raster-react-tool-gestures.ts");
let source = await Bun.file(target).text();
function substitute(before: string, after: string) {
  assert.equal(source.split(before).length, 2, "Browser workflow anchor changed");
  source = source.replace(before, () => after);
}

substitute('  const wandStarted = performance.now();\n  await clickTool("w", "selectWand");', `
  const feedback = ({ x, y }: { x: number; y: number }) => {
    const canvas = document.querySelector<HTMLCanvasElement>('[data-surface-id$=":raster-composite"] canvas[aria-hidden="true"]');
    const rgba = canvas?.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
    if (!canvas || !rgba) return null;
    const rect = canvas.getBoundingClientRect();
    const scaleX = canvas.width / rect.width, scaleY = canvas.height / rect.height;
    const edge: number[] = [];
    let blue = 0, left = Infinity, right = -Infinity, top = Infinity, bottom = -Infinity;
    for (let offset = 0; offset < rgba.length; offset += 4) {
      const [red, green, value, alpha] = rgba.subarray(offset, offset + 4);
      const black = red < 6 && green < 6 && value < 6;
      const white = red > 249 && green > 249 && value > 249;
      if (alpha >= 250 && (black || white)) edge.push(offset / 4 * 2 + Number(white));
      if (alpha < 176 || Math.abs(red - 40) > 3 || Math.abs(green - 120) > 3 || Math.abs(value - 220) > 3) continue;
      const localX = (offset / 4 % canvas.width + 0.5) / scaleX + rect.left - x;
      const localY = (Math.floor(offset / 4 / canvas.width) + 0.5) / scaleY + rect.top - y;
      blue++;
      left = Math.min(left, localX); right = Math.max(right, localX);
      top = Math.min(top, localY); bottom = Math.max(bottom, localY);
    }
    return { edge, blue, bounds: blue ? [left, top, right, bottom] : null };
  };
  const pendingWand = surface.getByRole("status").filter({ hasText: /^Finding matching pixels;/ });
  const waitForSeed = async (seed = point) => {
    await pendingWand.waitFor({ timeout: 2500 });
    const handle = await page.waitForFunction(
      ({ x, y }) => {
        const canvas = document.querySelector<HTMLCanvasElement>('[data-surface-id$=":raster-composite"] canvas[aria-hidden="true"]');
        if (!canvas) return false;
        const bounds = canvas.getBoundingClientRect();
        const scaleX = canvas.width / bounds.width, scaleY = canvas.height / bounds.height;
        const left = Math.floor((x - bounds.left - 10) * scaleX), top = Math.floor((y - bounds.top - 10) * scaleY);
        if (left < 0 || top < 0) return false;
        const pixels = canvas.getContext("2d")!.getImageData(left, top, Math.ceil(20 * scaleX), Math.ceil(20 * scaleY)).data;
        for (let i = 0; i < pixels.length; i += 4) {
          if (pixels[i + 3] >= 176 && Math.abs(pixels[i] - 40) <= 3 && Math.abs(pixels[i + 1] - 120) <= 3 && Math.abs(pixels[i + 2] - 220) <= 3) return true;
        }
        return false;
      }, seed, { timeout: 2500, polling: 50 }
    );
    await handle.dispose();
    const observed = await page.evaluate(feedback, seed);
    assert(observed && observed.blue > 8 && observed.bounds);
    const [left, top, right, bottom] = observed.bounds;
    assert(left < -2 && top < -2 && right > 2 && bottom > 2, "The cross must surround the clicked seed in both directions");
    assert(observed.bounds.every(value => Math.abs(value) <= 9), "The marker must stay local to the clicked seed");
    return observed;
  };
  const beforeWand = await page.evaluate(feedback, point);
  assert(beforeWand && beforeWand.blue === 0 && beforeWand.edge.length === 0);
  const wandStarted = performance.now();
  await clickTool("w", "selectWand");
  const pendingFirst = await waitForSeed();
  assert.deepEqual(pendingFirst.edge, [], "The first pending Wand must not claim a committed contour");
  console.log("[WAND SEED] first click visible", { elapsedMs: Math.round(performance.now()-wandStarted), blue: pendingFirst.blue, bounds: pendingFirst.bounds });
`);

substitute("  await contrast.dispose();", `
  const counts = await contrast.jsonValue();
  await contrast.dispose();
  assert.deepEqual([counts.black, counts.white], [136, 104], "Exact authoritative outline");
  await pendingWand.waitFor({ state: "hidden", timeout: 30000 });
  const committed = await page.evaluate(feedback, point);
  assert(committed && committed.blue === 0 && committed.edge.length === 240);
  const repeatSeed = { x: point.x, y: point.y + 14 };
  assert(await editor.evaluate((element, seed) => element.contains(document.elementFromPoint(seed.x, seed.y)), repeatSeed));
  await page.mouse.click(repeatSeed.x, repeatSeed.y);
  const pendingRepeat = await waitForSeed(repeatSeed);
  assert.deepEqual(pendingRepeat.edge, committed.edge, "A pending seed must preserve the rendered prior outline at every coordinate");
  await editor.focus();
  await page.keyboard.press("Escape");
  const immediatelyCancelled = await page.evaluate(feedback, point);
  assert(immediatelyCancelled && immediatelyCancelled.blue === 0, "Escape must remove the seed marker");
  assert.deepEqual(immediatelyCancelled.edge, committed.edge, "Escape must keep the previous committed outline");
  await pendingWand.waitFor({ state: "hidden", timeout: 90000 });
  const cancelled = await page.evaluate(feedback, point);
  assert(cancelled && cancelled.blue === 0);
  assert.deepEqual(cancelled.edge, committed.edge, "The matching cancellation settlement must retain the previous contour");
  assert.equal(await backdropKey(), filled, "The selection workflow must preserve the painted asset");
  console.log("[WAND SEED] separate cross, exact contour, and Escape passed", { priorEdgePixels: committed.edge.length, repeatedBlue: pendingRepeat.blue });
`);
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
if (process.argv.includes("--check")) {
  console.log("[WAND SEED] transformed workflow anchors and syntax verified");
  process.exit(0);
}
assert(process.argv[2]?.startsWith("http://127.0.0.1:"), "Pass the normal React preview URL");
process.env.RASTER_WAND_AFTER_BUCKET_SETTLED = "1";
await plugin({
  name: "raster-wand-seed",
  setup(build) {
    build.onLoad({filter: /raster-react-tool-gestures[.]ts$/}, () => ({contents: source, loader: "ts", resolveDir: dirname(target)}));
  },
});
await import(target);
