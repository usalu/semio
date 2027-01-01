import assert from "node:assert/strict";
import fixture from "./🖌️pressure-profile.json" with { type: "json" };
import watchdog from "./🖌️pressure-watchdog.json" with { type: "json" };
import { assertPressureProfilesV1, pressureImageV1 } from "./🖌️pressure-profile.mjs";
import { renderedColourBoundsV1 } from "./🎯️pixel-target.mjs";
import { settleDrawSaveV1 } from "./🤝️tab-handover.mjs";

/** 🧾️ Captures stroke-loss notices even if the notification disappears before the journey finishes. */
export function observeLostStrokesV1(page) {
  return page.evaluateHandle(code => {
    const selector = `[data-notice-code="${CSS.escape(code)}"]`;
    const seen = new WeakSet();
    let count = 0;
    const add = element => {
      if (seen.has(element)) return;
      seen.add(element);
      count++;
    };
    const scan = node => {
      if (!(node instanceof Element)) return;
      if (node.matches(selector)) add(node);
      for (const element of node.querySelectorAll(selector)) add(element);
    };
    const record = mutations => {
      for (const mutation of mutations) {
        if (mutation.type === "attributes") scan(mutation.target);
        else for (const node of mutation.addedNodes) scan(node);
      }
    };
    const observer = new MutationObserver(record);
    observer.observe(document.documentElement, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-notice-code"] });
    scan(document.documentElement);
    return {
      samples: () => { record(observer.takeRecords()); return count; },
      close: () => observer.disconnect(),
    };
  }, watchdog.notice);
}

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

/** 🖊️ Sends one pen gesture through Chromium's browser-level pointer input. */
export async function dispatchBrushPressureV1(port, positions, force) {
  const send = (type, [x, y], button, buttons, pressure) =>
    port.send("Input.dispatchMouseEvent", { type, x, y, button, buttons, force: pressure, pointerType: "pen" });
  await send("mousePressed", positions[0], "left", 1, force);
  try {
    for (const point of positions.slice(1)) await send("mouseMoved", point, "none", 1, force);
  } finally { await send("mouseReleased", positions.at(-1), "left", 0, 0); }
}

/** 🎨️ Compares two browser-level pen strokes at one tool, canvas scale and colour. */
export async function pressureJourneyV1(draw, colour, reload) {
  await draw.rectangle(fixture.anchor, 1); await draw.recolour(); await draw.key("Shift+1");
  await draw.key("k"); await draw.keyboardReady("brush");
  const frame = await draw.canvas.evaluate(canvas => { const r = canvas.getBoundingClientRect(); return { x:r.x, y:r.y, width:r.width, height:r.height, pixelWidth:canvas.width, pixelHeight:canvas.height }; });
  const before = await draw.picture(), calibration = await renderedColourBoundsV1(before, colour);
  const observed = await observeLostStrokesV1(draw.page);
  const port = await draw.page.context().newCDPSession(draw.page);
  const stroke = async (row, pressure) => {
    await draw.keyboardReady("brush");
    const positions = await Promise.all(Array.from({ length: 13 }, (_, i) => draw.at([fixture.x[0] + (fixture.x[1] - fixture.x[0]) * i / 12, row])));
    await dispatchBrushPressureV1(port, positions, pressure);
  };
  try {
    const low = await draw.reversible("Low-pressure brush stroke", async () => {
      await stroke(fixture.y[0], fixture.low);
      await draw.counts(2);
    });
    const high = await draw.reversible("High-pressure brush stroke", async () => {
      await stroke(fixture.y[1], fixture.high);
      await draw.counts(3);
    });
    await draw.counts(3);
    const after = await draw.canvas.evaluate(canvas => { const r = canvas.getBoundingClientRect(); return { x:r.x, y:r.y, width:r.width, height:r.height, pixelWidth:canvas.width, pixelHeight:canvas.height }; });
    assert.deepEqual(after, frame, "Brush comparison requires an unchanged canvas frame");
    assert.deepEqual(await renderedColourBoundsV1(low, colour), calibration, "Camera changed after low pressure stroke");
    assert.deepEqual(await renderedColourBoundsV1(high, colour), calibration, "Camera changed after high pressure stroke");
    const profiles = assertPressureProfilesV1(...await Promise.all([before, low, high].map(pressureImageV1)), fixture);
    let lossNotices;
    const layersAfterReload = await verifyPressurePersistenceV1(draw, async () => {
      await draw.page.clock.fastForward(watchdog.silenceMilliseconds + 100);
      lossNotices = await observed.evaluate(async probe => {
        await new Promise(resolve => requestAnimationFrame(resolve));
        const count = probe.samples();
        probe.close();
        return count;
      });
      assert.equal(lossNotices, 0, "Saved brush strokes must stay quiet through the loss watchdog deadline");
      await reload();
    });
    return { frame, pressure: [fixture.low, fixture.high], profiles, layersAfterReload, lossNotices };
  } finally {
    await Promise.allSettled([port.detach(), observed.dispose()]);
  }
}
