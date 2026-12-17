import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction, seatLocale } from "@semio-tech/framework-os-dev/testing/program-matrix";

const cases = {
  en: {
    editor: "Image editor",
    tools: [
      ["b", "paintBrush", "Press Enter or Space to paint a single mark."],
      ["g", "paintBucket", "Press Enter to fill. Hold Space and drag to pan."],
      ["m", "selectMarquee", "Hold Shift and use the arrow keys to extend the shape."],
      ["w", "selectWand", "Press Enter to select matching pixels."],
      ["l", "selectLasso", "Enter adds a lasso vertex."],
    ],
  },
  de: {
    editor: "Bildeditor",
    tools: [
      ["b", "paintBrush", "Eingabe oder Leertaste zeichnet einen einzelnen Punkt."],
      ["g", "paintBucket", "Eingabe füllt. Zum Verschieben beim Ziehen die Leertaste halten."],
      ["m", "selectMarquee", "Umschalt und Pfeiltasten erweitern die Form."],
      ["w", "selectWand", "Eingabe wählt passende Pixel aus."],
      ["l", "selectLasso", "Eingabe fügt einen Lasso-Punkt hinzu."],
    ],
  },
} as const;

const address = process.argv[2];
if(address==="--check") { assert.equal(cases.en.tools.length,cases.de.tools.length); console.log("[KEYBOARD HELP] fixture parsed"); process.exit(0); }
assert(address && !address.startsWith("--"),"Pass the normal React Raster URL");
const browser = await chromium.launch({ headless: false, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist"] });
try {
  const page = await browser.newPage({ viewport: { width: 1600, height: 1050 }, locale: "en-US" });
  const result = await page.goto(address, { waitUntil: "domcontentloaded" });
  assert(result?.ok());
  await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), null, { timeout: 180000 });
  assert.equal(await page.locator("[data-semio-os-error]").count(), 0);
  await dismissIntroduction(page);
  const surface=page.locator('[data-surface-id$=":raster-composite"]').first();
  for(const locale of ["en","de"] as const) {
    await seatLocale(page,locale);
    const editor=surface.getByRole("application",{ name: cases[locale].editor, exact: true });
    for(const [key,utility,expected] of cases[locale].tools) {
      await editor.focus();
      await page.keyboard.press(key);
      await surface.locator('[data-scene-utility='+JSON.stringify(utility)+']').or(surface.and(page.locator('[data-scene-utility='+JSON.stringify(utility)+']'))).first().waitFor({timeout:15000});
      const description=await editor.getAttribute("aria-description");
      assert(description?.includes(expected),locale+" "+utility+" exposed "+description);
      console.log("[KEYBOARD HELP]",locale,utility,description);
    }
  }
} finally {
  await browser.close();
}
