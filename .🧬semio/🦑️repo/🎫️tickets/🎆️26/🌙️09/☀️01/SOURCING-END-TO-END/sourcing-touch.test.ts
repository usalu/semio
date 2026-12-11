import { expect, test } from "bun:test";
import { chromium } from "./journey-kit.ts";
import { tapThroughChromium } from "./sourcing-touch.ts";

test("Chromium dispatches a trusted touch through the actual button hit area", async () => {
  const browser = await chromium.launch({ headless: true });
  try {
    const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
    await page.setContent(`<button aria-pressed="false" onclick="this.setAttribute('aria-pressed', 'true')">Viewer</button>
      <script>window.touchLog = []; document.addEventListener('pointerdown', event => window.touchLog.push({type: event.pointerType, trusted: event.isTrusted, text: event.target.textContent}));</script>`);
    const target = page.getByRole("button", { name: "Viewer" });
    await tapThroughChromium(page, target);
    expect(await target.getAttribute("aria-pressed")).toBe("true");
    expect(await page.evaluate(() => (window as Window & {touchLog?: unknown}).touchLog)).toEqual([{type:"touch",trusted:true,text:"Viewer"}]);
  } finally { await browser.close(); }
});
