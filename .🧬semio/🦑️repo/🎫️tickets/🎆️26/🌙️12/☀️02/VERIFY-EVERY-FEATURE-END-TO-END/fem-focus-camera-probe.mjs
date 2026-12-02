import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx, sleep } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const app = { ...APPS["2d"], url: process.argv[2] ?? APPS["2d"].url };
const browser = await chromium.launch();
const output = fileURLToPath(new URL(`./🗑️generated/fem-focus-camera-probe-${new URL(app.url).port}`, import.meta.url));
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  const marker = /const cameraRef\s*=\s*useRef\(sceneCamera\)\s*;/u;
  await ctx.page.route(url => decodeURIComponent(url.pathname).endsWith("📐️Canvas2dHost/🔶️scene/🟦️.tsx"), async route => {
    const response = await route.fetch();
    const source = await response.text();
    const instrumented = source.replace(marker, `$&
      (globalThis.__femFocusProbe ??= {})[windowInstanceId ?? node.surfaceId] = {
        published: sceneCamera, local: cameraRef.current
      };`);
    await route.fulfill({ response, body: instrumented });
  });
  await ctx.boot(180000);
  const cameras = () => ctx.page.evaluate(() => globalThis.__femFocusProbe ?? {});
  assert.ok(Object.keys(await cameras()).length > 0, "source camera telemetry reached the live canvas");
  await ctx.panel("Inspection", true);
  const selection = await ctx.selectRow(app.rows.node, { group: "Nodes" });
  assert.ok(selection.ok, "the Demo node is selected");
  const before = await cameras();
  const initialPixels = await ctx.hash();
  await ctx.page.mouse.move(...app.wheel);
  await ctx.page.mouse.wheel(0, 700);
  await sleep(3500);
  const zoomed = { cameras: await cameras(), model: await ctx.hash(), results: await ctx.hash(app.resultsClip) };
  await ctx.inspTree().getByRole("button", { name: "Focus", exact: true }).click({ timeout: 8000 });
  await sleep(6500);
  const focused = { cameras: await cameras(), model: await ctx.hash(), results: await ctx.hash(app.resultsClip) };
  console.log(JSON.stringify({ selection: selection.sel.id, before, zoomChangedModel: initialPixels !== zoomed.model, zoomed, focused, console: ctx.consoleSince(0) }, null, 2));
  const modelBefore = before["fem2d-model"];
  const modelZoomed = zoomed.cameras["fem2d-model"];
  const modelFocused = focused.cameras["fem2d-model"];
  assert.notEqual(initialPixels, zoomed.model, "wheel zoom repaints the model");
  assert.notEqual(zoomed.model, focused.model, "Focus repaints the model");
  assert.notEqual(modelBefore.local.zoom, modelZoomed.local.zoom, "wheel changes zoom");
  assert.deepEqual(modelZoomed.published, modelZoomed.local, "wheel publishes its pose");
  assert.deepEqual(modelFocused.published, modelFocused.local, "Focus applies the published pose");
  assert.equal(modelFocused.local.zoom, modelZoomed.local.zoom, "Focus preserves the wheel zoom");
  assert.notDeepEqual([modelFocused.local.x, modelFocused.local.y], [modelZoomed.local.x, modelZoomed.local.y], "Focus recenters the camera");
  assert.deepEqual(focused.cameras["fem2d-results"], before["fem2d-results"], "the Results camera remains independent");
} finally {
  await browser.close();
}
