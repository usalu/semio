import assert from "node:assert/strict";
import fixture from "./🖌️pressure-profile.json" with { type: "json" };
import { assertPressureProfilesV1, pressureImageV1 } from "./🖌️pressure-profile.mjs";
import { renderedColourBoundsV1 } from "./🎯️pixel-target.mjs";
import { pinnedNavigationV1, settleDrawSaveV1 } from "./🤝️tab-handover.mjs";

/** 💾️ Compares the complete authored layers exported before and after a stored drawing is reopened. */
export async function verifyPressurePersistenceV1(draw, reload) {
  const { layers } = JSON.parse(await draw.saved());
  assert.equal(layers.length, 3, "The calibration and both strokes must be authored before saving");
  const saved = () => draw.page.locator('[data-semio-save-state="saved"]').first().waitFor({ state: "visible", timeout: 90000 });
  await settleDrawSaveV1(draw.page);
  await saved();
  await reload();
  await draw.counts(layers.length);
  await saved();
  assert.deepEqual(JSON.parse(await draw.saved()).layers, layers, "The restored pressure strokes must preserve the authored layers");
  return layers.length;
}

/** 🖊️ Compares two simulated pen strokes at one tool, canvas scale and colour. */
export async function pressureJourneyV1(draw, colour, { manifestUrl, pin, validate, ready }) {
  assert(pin?.manifestSha256, "The brush journey requires an exact production manifest pin");
  await draw.rectangle(fixture.anchor, 1); await draw.recolour(); await draw.key("Shift+1");
  await draw.key("k"); await draw.keyboardReady("brush");
  const frame = await draw.canvas.evaluate(canvas => { const r = canvas.getBoundingClientRect(); return { x:r.x, y:r.y, width:r.width, height:r.height, pixelWidth:canvas.width, pixelHeight:canvas.height }; });
  const before = await draw.picture(), calibration = await renderedColourBoundsV1(before, colour);
  const stroke = async (row, pressure) => {
    await draw.keyboardReady("brush");
    const positions = await Promise.all(Array.from({ length: 13 }, (_, i) => draw.at([fixture.x[0] + (fixture.x[1] - fixture.x[0]) * i / 12, row])));
    await draw.canvas.evaluate((canvas, {positions, pressure}) => {
      const common = {bubbles:true, cancelable:true, composed:true, pointerId:23, pointerType:"pen", isPrimary:true};
      const emit = (type, [clientX, clientY], buttons) => canvas.dispatchEvent(new PointerEvent(type, {...common, clientX, clientY, button:type === "pointermove" ? -1 : 0, buttons, pressure:buttons ? pressure : 0}));
      emit("pointerdown", positions[0], 1);
      for (const point of positions.slice(1)) emit("pointermove", point, 1);
      emit("pointerup", positions.at(-1), 0);
    }, {positions, pressure});
  };
  await stroke(fixture.y[0], fixture.low); await draw.counts(2); const low = await draw.picture(next => !next.equals(before));
  await stroke(fixture.y[1], fixture.high); await draw.counts(3); const high = await draw.picture(next => !next.equals(low));
  const after = await draw.canvas.evaluate(canvas => { const r = canvas.getBoundingClientRect(); return { x:r.x, y:r.y, width:r.width, height:r.height, pixelWidth:canvas.width, pixelHeight:canvas.height }; });
  assert.deepEqual(after, frame, "Brush comparison requires an unchanged canvas frame");
  assert.deepEqual(await renderedColourBoundsV1(low, colour), calibration, "Camera changed after low pressure stroke");
  assert.deepEqual(await renderedColourBoundsV1(high, colour), calibration, "Camera changed after high pressure stroke");
  const profiles = assertPressureProfilesV1(...await Promise.all([before, low, high].map(pressureImageV1)), fixture);
  const { page } = draw;
  const layersAfterReload = await verifyPressurePersistenceV1(draw, async () => {
    await pinnedNavigationV1(page, manifestUrl, pin, validate, () => page.reload({ waitUntil: "domcontentloaded", timeout: 60000 }));
    await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 90000 });
    assert.equal(await page.evaluate(() => document.documentElement.dataset.semioOsReady), ready);
    await draw.canvas.waitFor({ state: "visible", timeout: 90000 });
  });
  return { frame, pressure: [fixture.low, fixture.high], profiles, layersAfterReload };
}
