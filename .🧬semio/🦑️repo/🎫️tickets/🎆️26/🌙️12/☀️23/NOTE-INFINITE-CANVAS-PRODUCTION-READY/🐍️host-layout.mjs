/** 🖼️ First open of the built note site at three viewports in light and dark, checkbox in text and Escape after select all: `node 🐍️host-layout.mjs`. */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6081/";
const shots = join(import.meta.dirname, "🗑️generated", "host", "layout");
mkdirSync(shots, { recursive: true });
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
for (const [width, height, touch] of [[1440, 900, false], [1024, 768, false], [390, 844, true]]) {
  for (const scheme of ["light", "dark"]) {
    const context = await browser.newContext({ viewport: { width, height }, colorScheme: scheme, hasTouch: touch, isMobile: touch, locale: "en-US" });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(String(error).slice(0, 200)));
    await page.goto(url);
    await page.waitForSelector("[data-ink-block-id]", { state: "attached", timeout: 90000 });
    await page.waitForTimeout(5000);
    const report = await page.evaluate(() => {
      const canvas = document.querySelector('[data-surface-id*="note-composite"]');
      const box = canvas.getBoundingClientRect();
      const chips = [...canvas.closest('[data-slot="window-body"]').parentElement.querySelectorAll("button")].filter((button) => !canvas.contains(button)).map((button) => button.getBoundingClientRect()).filter((chip) => chip.width > 0 && chip.bottom > box.top && chip.top < box.bottom);
      const hit = (rect) => chips.some((chip) => chip.left < rect.right && chip.right > rect.left && chip.top < rect.bottom && chip.bottom > rect.top);
      const blocks = [...canvas.querySelectorAll("[data-ink-block-id]")].map((block) => [block.getAttribute("data-ink-block-id"), block.getBoundingClientRect()]);
      const own = [...canvas.querySelectorAll("button")].filter((button) => button.matches("[data-ink-insert-button], [data-ink-help-button]") || /^[+?]$/.test(button.textContent.trim()));
      return {
        canvasShare: Math.round((box.width / innerWidth) * 100),
        underChrome: blocks.filter(([, rect]) => hit(rect)).map(([id]) => id),
        outside: blocks.filter(([, rect]) => rect.right <= box.left + 1 || rect.left >= box.right - 1 || rect.bottom <= box.top + 1 || rect.top >= box.bottom - 1).map(([id]) => id),
        buttonsUnderChrome: own.filter((button) => hit(button.getBoundingClientRect())).length,
        buttons: own.length,
      };
    });
    console.log(`${width}x${height} ${scheme}`, JSON.stringify(report), errors[0] ?? "");
    await page.screenshot({ path: join(shots, `${width}-${scheme}.png`) });
    if (width === 1440 && scheme === "light") {
      const canvas = page.locator('[data-surface-id*="note-composite"]');
      const box = page.locator('[data-ink-world] input[type="checkbox"]');
      const before = await box.evaluateAll((all) => all.map((entry) => entry.checked));
      console.log("checkboxes", before.length, JSON.stringify(before));
      for (let index = 0; index < before.length; index++) {
        const at = await box.nth(index).boundingBox();
        if (!at) continue;
        await page.mouse.click(at.x + at.width / 2, at.y + at.height / 2);
        await page.waitForTimeout(1200);
        console.log(`checkbox ${index} ${before[index]} -> ${await box.nth(index).isChecked()} hit ${await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.outerHTML.slice(0, 90), [at.x + at.width / 2, at.y + at.height / 2])}`);
      }
      await canvas.focus();
      await page.keyboard.press("Meta+a");
      await page.waitForTimeout(700);
      await page.keyboard.press("Meta+f");
      await page.waitForTimeout(600);
      await page.keyboard.press("Escape");
      await page.waitForTimeout(500);
      console.log("dialogs after one Escape", await page.locator('[role="dialog"]').count());
    }
    await context.close();
  }
}
await browser.close();
