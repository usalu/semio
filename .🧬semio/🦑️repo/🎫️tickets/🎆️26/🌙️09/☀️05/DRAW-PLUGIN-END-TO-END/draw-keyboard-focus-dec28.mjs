import assert from "node:assert/strict";
import { chromium } from "playwright";

const origin = process.argv[2];
assert(origin);
const trace = process.argv.includes("--trace");
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-unsafe-webgpu"] });
try {
  const page = await browser.newPage({ locale: "en", viewport: { width: 1440, height: 900 } });
  if (trace) {
    page.on("console", event => { if (event.text().includes("[cursor trace]")) console.log(event.text()); });
    await page.route("**/assets/chunk-DP6JzImh.js", async route => {
      const response = await route.fetch();
      const source = await response.text();
      const handler = "const c=u=>{if(!e||t.readUtility&&t.readUtility()!==e.utility||u.nativeEvent.isComposing";
      assert(source.includes(handler));
      const info = 'if(u.key==="ArrowRight")console.info("[cursor trace]",JSON.stringify({rule:e?.utility,utility:t.readUtility?.(),onSurface:u.target===u.currentTarget,prevented:u.defaultPrevented,pointer:!!t.pointer()}));';
      await route.fulfill({ response, body: source.replace(handler, handler.replace("{if", "{" + info + "if")) });
    });
  }
  await page.goto(origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => document.documentElement.dataset.semioOsReady === "draw", undefined, { timeout: 90000 });
  const composite = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"]').first();
  const drawing = page.locator('[data-surface-role="editor"] [data-drawing-surface]').first();
  await composite.locator("canvas").first().waitFor({ state: "visible" });
  await page.waitForFunction(() => {
    const surface = document.querySelector('[data-surface-role="editor"] [data-drawing-surface]');
    if (!surface || surface.closest("[inert]")) return false;
    surface.focus();
    return document.activeElement === surface;
  }, undefined, { timeout: 30000 });
  const facts = () => page.evaluate(() => ({
    tag: document.activeElement.tagName,
    role: document.activeElement.getAttribute("role"),
    drawing: document.activeElement.hasAttribute("data-drawing-surface"),
    location: document.activeElement.getAttribute("data-ui-node-key"),
  }));
  await composite.focus();
  console.log("composite focus", await facts());
  await drawing.focus();
  console.log("drawing focus", await facts());
  assert.equal((await facts()).drawing, true);
  await page.keyboard.press("p");
  await page.waitForFunction(() => document.getElementById("pen")?.getAttribute("aria-pressed") === "true", undefined, { timeout: 6000 }).catch(() => undefined);
  console.log("pen", await page.locator('[id="pen"]').first().evaluate(element => Object.fromEntries([...element.attributes].filter(attribute => attribute.name.startsWith("aria-") || attribute.name.startsWith("data-")).map(attribute => [attribute.name, attribute.value]))).catch(() => null));
  console.log("after tool", await facts());
  await drawing.focus();
  const cursor = page.locator("[data-canvas-keyboard-cursor]").first();
  const began = performance.now();
  let visible = false;
  for (let attempt = 0; attempt < 15; attempt++) {
    await page.keyboard.press("ArrowRight");
    if (await cursor.waitFor({ state: "attached", timeout: 180 }).then(() => true, () => false)) {
      console.log("cursor", await cursor.getAttribute("data-canvas-keyboard-cursor"), { attempt: attempt + 1, elapsed: Math.round(performance.now() - began) });
      visible = true;
      break;
    }
  }
  assert(visible, "The selected pen never exposed its keyboard cursor");
} finally {
  await browser.close();
}
