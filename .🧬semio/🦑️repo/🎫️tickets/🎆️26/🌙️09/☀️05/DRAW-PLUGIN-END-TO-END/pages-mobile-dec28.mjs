import assert from "node:assert/strict";
import { chromium } from "playwright";

const [origin, locale, channel, failureScreenshot] = process.argv.slice(2);
const auditBaseline = process.argv.includes("--audit-baseline");
assert(origin && ["en", "de"].includes(locale));
const browser = await chromium.launch({
  channel,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"],
});
const viewport = { width: 390, height: 844 };
const page = await browser.newPage({ locale, viewport, isMobile: true, hasTouch: true });
page.setDefaultTimeout(10000);
const problems = [];
page.on("pageerror", error => problems.push(String(error)));

try {
  await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 90000 });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw", undefined, { timeout: 90000 });
  const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
  await canvas.waitFor({ state: "visible", timeout: 30000 });
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), viewport.width);

  const release = await page.evaluate(async () => (await fetch("semio-release.json")).json());
  assert(["preview", "release"].includes(release.kind));
  const note = page.locator("[data-semio-preview]");
  if (release.kind === "preview") await note.waitFor({ state: "visible" });
  else assert.equal(await note.count(), 0);

  const panel = page.locator('[id="ui.mobilePanel.toggle"]');
  await panel.tap();
  if (!auditBaseline) await note.waitFor({ state: "hidden" });
  console.log(JSON.stringify({ kind: release.kind, previewVisibleWithPanel: await note.isVisible() }));
  await panel.tap();
  if (release.kind === "preview") {
    await note.waitFor({ state: "visible" });
    const close = note.getByRole("button", { name: /close|schließen/i });
    const target = await close.boundingBox();
    if (!auditBaseline) assert(target && target.width >= 44 && target.height >= 44, JSON.stringify(target));
    console.log(JSON.stringify({ previewCloseTarget: { width: target?.width, height: target?.height } }));
    await close.tap();
    await note.waitFor({ state: "detached" });
  }

  const rectangle = page.locator('[id="shapeRect"]');
  const tools = page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first();
  if (!(await rectangle.isVisible()) && await tools.isVisible()) await tools.tap();
  const drawing = page.locator('[id^="ui.utilities."][id$=".group.group:Drawing"]').first();
  if (!(await rectangle.isVisible()) && await drawing.isVisible()) await drawing.tap();
  await rectangle.tap();

  const bounds = await canvas.boundingBox();
  assert(bounds?.width && bounds?.height);
  const position = (x, y) => ({
    x: Math.round(bounds.x + bounds.width * x),
    y: Math.round(bounds.y + bounds.height * y),
  });
  const cdp = await page.context().newCDPSession(page);
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [position(0.31, 0.27)] });
  for (let step = 1; step <= 8; step++) {
    await cdp.send("Input.dispatchTouchEvent", {
      type: "touchMove",
      touchPoints: [position(0.31 + step * 0.01, 0.27 + step * 0.01)],
    });
  }
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });

  const status = page.locator('[id="drawing-composite"] [data-slot="engagement-status"]');
  if (!(await status.isVisible())) await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().tap();
  const layerText = locale === "de" ? /1 Ebene/ : /1 layer/;
  await status.filter({ hasText: layerText }).waitFor({ state: "visible" });
  assert.deepEqual(problems, []);
  console.log(JSON.stringify({ origin, locale, viewport, version: release.version, layers: await status.innerText() }));
} catch (error) {
  console.error(JSON.stringify({
    problems,
    buttons: await page.getByRole("button").evaluateAll(buttons => buttons.filter(button => button.getBoundingClientRect().width > 0).slice(0, 60).map(button => ({
      id: button.id,
      label: button.getAttribute("aria-label") ?? button.textContent,
    }))),
  }));
  if (failureScreenshot) await page.screenshot({ path: failureScreenshot, timeout: 5000 }).catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
