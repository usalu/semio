import { test } from "node:test";
import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { chromium } from "playwright";
import fixture from "./🖌️pressure-watchdog.json" with { type: "json" };
import { dispatchBrushPressureV1, observeLostStrokesV1 } from "./🖌️pressure-journey.mjs";
import pressure from "./🖌️pressure-profile.json" with { type: "json" };

test("the pressure journey detects a false stroke-loss notice without a wall-clock watchdog delay", async () => {
  const options = existsSync(chromium.executablePath()) ? {} : { channel: "chrome" };
  const browser = await chromium.launch({ headless: true, ...options });
  try {
    for (const row of fixture.cases) {
      const page = await browser.newPage();
      try {
        await page.clock.install();
        const observed = await observeLostStrokesV1(page);
        try {
          if (row.at !== null) await page.evaluate(({ at, code, remove }) => {
            setTimeout(() => {
              const toast = document.createElement("section");
              toast.dataset.noticeCode = code;
              document.body.append(toast);
              if (remove) toast.remove();
            }, at);
          }, { ...row, code: row.code ?? fixture.notice });
          await page.clock.fastForward(fixture.silenceMilliseconds + 100);
          assert.equal(await observed.evaluate(probe => probe.samples()), row.notices, row.id);
        } finally { await observed.dispose(); }
      } finally { await page.close(); }
    }
  } finally { await browser.close(); }
});

test("brush acceptance sends trusted pen input with both pressure levels and an exact release", async () => {
  const options = existsSync(chromium.executablePath()) ? {} : { channel: "chrome" };
  const browser = await chromium.launch({ headless: true, ...options });
  try {
    const page = await browser.newPage();
    await page.setContent('<canvas width="500" height="250"></canvas>');
    const canvas = page.locator("canvas");
    await canvas.evaluate(element => {
      globalThis.strokeSamples = [];
      const record = event => globalThis.strokeSamples.push({
        type: event.type, pen: event.pointerType, id: event.pointerId, trusted: event.isTrusted, pressure: event.pressure, buttons: event.buttons,
      });
      element.addEventListener("pointerdown", event => { element.setPointerCapture(event.pointerId); record(event); });
      for (const kind of ["pointermove", "pointerup"]) element.addEventListener(kind, record);
    });
    const port = await page.context().newCDPSession(page);
    try {
      for (const [index, force] of [pressure.low, pressure.high].entries()) {
        const y = 60 + index * 75;
        await dispatchBrushPressureV1(port, [[30,y],[60,y],[90,y],[120,y]], force);
        const events = await page.evaluate(() => globalThis.strokeSamples.splice(0));
        assert.deepEqual(events.map(event => event.type), ["pointerdown", "pointermove", "pointermove", "pointermove", "pointerup"]);
        assert(events.every(event => event.trusted && event.pen === "pen" && event.id === events[0].id));
        assert(events.slice(0, -1).every(event => event.buttons === 1 && Math.abs(event.pressure - force) < 1e-6));
        assert.deepEqual([events.at(-1).buttons, events.at(-1).pressure], [0, 0]);
      }
    } finally { await port.detach(); }
  } finally { await browser.close(); }
});
