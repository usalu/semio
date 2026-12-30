/** 🛑 Hold one real detail worker reply through cancellation, then deliver it and retry. */
import assert from "node:assert/strict";
import { chromium } from "playwright";

const origin = process.argv[2] ?? "http://127.0.0.1:18772";
const route = "/humans/person-pushing-bicycle";
const address = pose => `#${route}?${new URLSearchParams({ vp: "front", st: "realistic", scale: "50", pose, view: "dark-line" })}`;
const figure = '[data-stage] [data-staffage-figure][data-fit="paper"][data-asset="person-pushing-bicycle"][data-viewpoint="front"]';
const selector = `${figure} svg`;
const browser = await chromium.launch({ channel: "chrome", headless: true });
const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: "reduce", locale: "en-US" });
page.setDefaultTimeout(90000);
const errors = [];
page.on("pageerror", error => errors.push(error.message));
await page.addInitScript(() => {
  const NativeWorker = globalThis.Worker;
  const probe = globalThis.workerProbe = { armed: false, captured: false, delivered: false, starts: 0 };
  globalThis.Worker = class extends NativeWorker {
    set onmessage(handler) {
      super.onmessage = event => {
        if (this.hold && event.data?.kind === "result") {
          this.hold = false;
          probe.captured = true;
          probe.deliver = () => { probe.delivered = true; handler.call(this, event); };
          return;
        }
        handler.call(this, event);
      };
    }
    postMessage(message, transfer) {
      if (message?.kind === "start" && (message.input?.anchorOptions || message.input?.cells)) {
        probe.starts++;
        if (probe.armed) { this.hold = true; probe.armed = false; }
      }
      return transfer === undefined ? super.postMessage(message) : super.postMessage(message, transfer);
    }
  };
});
try {
  await page.goto(origin + "/" + address("walk-heel-strike-l"), { timeout: 90000 });
  await page.locator(selector).first().waitFor();
  await page.waitForFunction(() => document.querySelector('[data-stage][aria-busy="true"]') === null);
  const before = await page.locator(selector).first().evaluate(svg => svg.outerHTML);
  const initialStarts = await page.evaluate(() => workerProbe.starts);
  assert.ok(initialStarts > 0, "the page must use a real detail worker");
  await page.evaluate(hash => { workerProbe.armed = true; location.hash = hash; }, address("parking-raises-wheel"));
  await page.waitForFunction(() => workerProbe.captured, null, { timeout: 90000 });
  assert.ok(await page.evaluate(() => workerProbe.starts) > initialStarts, "a new worker request was captured");
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await page.waitForTimeout(500);
  await page.getByRole("button", { name: "Try again", exact: true }).waitFor({ timeout: 10000 });
  assert.ok(await page.locator(selector).first().evaluate(svg => svg.outerHTML) === before, "cancel keeps the prior drawing");
  await page.evaluate(() => workerProbe.deliver());
  await page.waitForTimeout(500);
  assert.ok(await page.locator(selector).first().evaluate(svg => svg.outerHTML) === before, "a late cancelled result must not replace the prior drawing");
  await page.getByRole("button", { name: "Try again", exact: true }).click();
  await page.waitForFunction(({ selector, before }) => {
    const svg = document.querySelector(selector);
    return svg && svg.outerHTML !== before;
  }, { selector, before }, { timeout: 90000 });
  await page.waitForTimeout(500);
  assert.match(await page.locator(figure).first().getAttribute("aria-label"), /parking-raises-wheel/);
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ origin, starts: await page.evaluate(() => workerProbe.starts), lateReplyDelivered: await page.evaluate(() => workerProbe.delivered), cancelledDrawingRetained: true, retryRenderedRequestedPose: true }));
} finally { await browser.close(); }
