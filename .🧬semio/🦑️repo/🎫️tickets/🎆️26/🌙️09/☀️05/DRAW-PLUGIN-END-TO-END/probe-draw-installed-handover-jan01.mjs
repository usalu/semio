/** 🤝️ Exercises two-tab ownership against the authenticated installed preview. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium } from "playwright";
import { preflightPagesPinV1 } from "./pages-smoke-pin-dec30.mjs";
import { pinnedNavigationV1, validatePreviewBaselinePinV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🔒️release-pin.mjs";
import { tabHandoverJourneyV1 } from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🤝️tab-handover.mjs";

const [origin, version, manifestSha256] = process.argv.slice(2);
const pin = await preflightPagesPinV1(origin, version, fetch, { manifestSha256, previewUpgradeBaseline: true });
const url = new URL("?plugin=draw&lang=en", origin);
const manifestUrl = new URL("semio-release.json", origin).href;
const fixture = new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.json", import.meta.url);
const shared = new URL("🔣️.json", fixture);
const { shapes } = JSON.parse(await readFile(fixture, "utf8"));
const { ready } = JSON.parse(await readFile(shared, "utf8"));
const browser = await chromium.launch({ channel: "chrome", timeout: 10000, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
  const context = await browser.newContext({ locale: "en", viewport: { width: 1440, height: 900 } });
  await context.addInitScript(() => {
    window.addEventListener("keydown", event => {
      if (!["r", "ArrowRight", "Enter", "ArrowDown"].includes(event.key)) return;
      setTimeout(() => {
        const tool = document.getElementById("shapeRect");
        const active = document.activeElement;
        console.info("draw-handover-key " + JSON.stringify({
          key: event.key,
          prevented: event.defaultPrevented,
          drawingFocused: active?.hasAttribute("data-drawing-surface"),
          hasFocus: document.hasFocus(),
          rectangle: tool?.getAttribute("aria-pressed"),
          marker: active?.getAttribute("data-canvas-keyboard-utility"),
          cursor: document.querySelector("[data-canvas-keyboard-cursor]")?.getAttribute("data-canvas-keyboard-cursor"),
        }));
      }, 0);
    }, true);
  });
  const inspected = new WeakSet();
  context.on("page", opened => opened.on("console", async message => {
    if (!message.text().startsWith("draw-handover-key ")) return;
    console.log(message.text());
    if (process.env.DRAW_PROBE_RETRY_ARROW !== "1" || !message.text().includes('"key":"r"') || inspected.has(opened)) return;
    inspected.add(opened);
    try {
      await opened.waitForTimeout(1000);
      if (!await opened.locator("[data-canvas-keyboard-cursor]").count()) await opened.keyboard.press("ArrowRight");
    } catch (error) {
      console.log("Diagnostic arrow did not run: " + error.message);
    }
  }));
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.routeWebSocket(address => address.host === url.host && address.searchParams.has("token"), () => undefined);
  await pinnedNavigationV1(page, manifestUrl, pin, validatePreviewBaselinePinV1, () => page.goto(url.href, { waitUntil: "domcontentloaded" }));
  await page.waitForFunction(value => document.documentElement.dataset.semioOsReady === value, ready, { timeout: 30000 });
  const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas:visible').first();
  await canvas.waitFor({ timeout: 15000 });
  const rectangle = async ([[x0, y0], [x1, y1]]) => {
    const tool = page.locator('[id="shapeRect"]');
    if (!await tool.isVisible()) {
      await page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first().click();
    }
    await tool.click({ timeout: 10000 });
    const box = await canvas.boundingBox();
    assert(box, "The first editor has a visible canvas");
    await page.mouse.move(box.x + box.width * x0, box.y + box.height * y0);
    await page.mouse.down();
    try { await page.mouse.move(box.x + box.width * x1, box.y + box.height * y1, { steps: 12 }); }
    finally { await page.mouse.up(); }
  };
  const result = await tabHandoverJourneyV1({ page, rectangle }, { url, manifestUrl, pin, validate: validatePreviewBaselinePinV1, ready, shapes });
  assert.deepEqual(errors, []);
  console.log(JSON.stringify(result));
} finally {
  await browser.close();
}
