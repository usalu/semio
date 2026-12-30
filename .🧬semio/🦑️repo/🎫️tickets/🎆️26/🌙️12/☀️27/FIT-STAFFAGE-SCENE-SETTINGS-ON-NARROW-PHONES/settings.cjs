/** 📱️ Checks containment, touch selection and keyboard focus in packaged scene settings. */
const assert = require("node:assert/strict");
const { chromium, webkit } = require("playwright");

const origin = process.argv[2] ?? "http://127.0.0.1:18794";
const labels = {
  "en-US": { settings: "Scene settings", style: "Style", scale: "Drawing scale", realistic: "Realistic", custom: "Custom", denominator: "Custom scale 1 :" },
  "de-DE": { settings: "Szeneneinstellungen", style: "Stil", scale: "Zeichenmaßstab", realistic: "Realistisch", custom: "Eigener", denominator: "Eigener Maßstab 1 :" },
};

async function check(browser, locale, width, touch) {
  const page = await browser.newPage({ locale, viewport: { width, height: 900 }, hasTouch: touch });
  try {
    await page.goto(origin + "/#/playground/plan", { waitUntil: "commit" });
    const text = labels[locale];
    const summary = page.locator("summary").filter({ hasText: text.settings });
    await summary.waitFor();
    if (touch) await summary.tap();
    else {
      await summary.focus();
      await page.keyboard.press("Enter");
    }
    const styles = page.getByRole("radiogroup", { name: text.style, exact: true });
    const scales = page.getByRole("radiogroup", { name: text.scale, exact: true });
    await styles.waitFor();
    const clipped = [];
    for (const choices of [styles, scales]) {
      clipped.push(...await choices.getByRole("radio").evaluateAll((buttons) => buttons.flatMap((button) => {
        const { left, right } = button.getBoundingClientRect();
        return left < -1 || right > window.innerWidth + 1 ? [{ name: button.textContent, left, right }] : [];
      })));
    }
    assert.deepEqual(clipped, [], `${locale} ${width}px has horizontally clipped scene options`);
    const retro = styles.getByRole("radio", { name: "Retro", exact: true });
    const custom = scales.getByRole("radio", { name: text.custom, exact: true });
    if (touch) {
      await retro.tap();
      await custom.tap();
    } else {
      await styles.getByRole("radio", { name: text.realistic }).focus();
      await page.keyboard.press("ArrowLeft");
      assert(await retro.evaluate((item) => item === document.activeElement));
      await scales.locator('[aria-checked="true"]').focus();
      const choices = await scales.getByRole("radio").count();
      for (let index = 0; index < choices && await custom.getAttribute("aria-checked") !== "true"; index++) {
        await page.keyboard.press("ArrowRight");
      }
      assert(await custom.evaluate((item) => item === document.activeElement));
    }
    assert.equal(await retro.getAttribute("aria-checked"), "true");
    assert.equal(await custom.getAttribute("aria-checked"), "true");
    await page.getByRole("textbox", { name: text.denominator, exact: true }).waitFor();
    console.log(JSON.stringify({ locale, width, touch, style: "retro", scale: "custom" }));
  } finally {
    await page.close();
  }
}

(async () => {
  for (const engine of [chromium, webkit]) {
    const browser = await engine.launch({ headless: true, ...(engine === chromium ? { channel: "chrome" } : {}) });
    try {
      for (const locale of Object.keys(labels)) {
        await check(browser, locale, 320, true);
        await check(browser, locale, 1440, false);
      }
    } finally {
      await browser.close();
    }
  }
})().catch((error) => { console.error(error); process.exitCode = 1; });
