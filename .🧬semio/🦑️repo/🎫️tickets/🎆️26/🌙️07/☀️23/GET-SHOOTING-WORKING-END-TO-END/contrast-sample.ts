import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import sharp from "sharp";
import fixture from "./contrast-vectors.json" with { type: "json" };

const [url] = process.argv.slice(2);
assert(url, "Expected the local Pages URL");
const browser = await launchBrowserV1({
  executablePath: process.env.CHROME_PATH, headless: true, args: ["--enable-unsafe-swiftshader"],
});
const targets = "[data-slot='language-switch'] button, [data-drawing-controls] button, [data-drawing-controls] output";

function luminance(channels: readonly number[]) {
  const [red, green, blue] = channels.map(value => {
    const scaled = value / 255;
    return scaled <= 0.04045 ? scaled / 12.92 : ((scaled + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red! + 0.7152 * green! + 0.0722 * blue!;
}

try {
  for (const { locale, mobile, scheme, drawing } of fixture.cases) {
    assert(scheme === "light" || scheme === "dark");
    const width = mobile ? 390 : 1440, height = mobile ? 844 : 900;
    const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1, locale, colorScheme: scheme, hasTouch: mobile, isMobile: mobile, reducedMotion: "reduce" });
    try {
      console.log(JSON.stringify({ contrastCase: { locale, mobile, scheme } }));
      assert((await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
      await page.locator('[data-semio-save-state="saved"]').first().waitFor({ state: "attached", timeout: 120000 });
      await page.evaluate(() => document.fonts.ready.then(() => undefined));
      if (!mobile) await page.mouse.move(2, 2);
      const tab = mobile ? page.getByRole("tab", { name: drawing, exact: true }) : null;
      if (tab) {
        await tab.waitFor({ timeout: 30000 });
        if (await tab.getAttribute("aria-selected") !== "true") await tab.tap({ timeout: 30000 });
      }
      await page.waitForFunction(async () => {
        const show = (element: Element) => element.getClientRects().length > 0 && getComputedStyle(element).visibility === "visible";
        const image = [...document.querySelectorAll<HTMLImageElement>(".semio-icon-render-host img")].find(show);
        if (!image?.complete || !image.naturalWidth || ![...document.querySelectorAll("[data-drawing-controls]")].some(show)) return false;
        try { await image.decode(); } catch { return false; }
        return image.isConnected && show(image);
      }, undefined, { timeout: 60000 }).catch(async cause => {
        const layout = await page.evaluate(() => ({
          tabs: [...document.querySelectorAll('[role="tab"]')].map(tab => [tab.textContent?.trim(), tab.getAttribute("aria-selected")]),
          saveState: document.querySelector("[data-semio-save-state]")?.getAttribute("data-semio-save-state"),
          drawingPanels: document.querySelectorAll("[data-drawing-controls]").length,
          startupCover: document.querySelector("[data-semio-starting-cover], [data-semio-browser-recovery]")?.textContent?.trim(),
        }));
        throw new Error(`Drawing preview or controls were unavailable for ${locale} ${scheme}: ${JSON.stringify(layout)}`, { cause });
      });
      let captured = false;
      for (let sample = 1; sample <= 3; sample++) {
        const coordinates = await page.waitForFunction(({ selectors, minimum }) => {
          const elements = [...document.querySelectorAll(selectors)];
          const available = elements.map((element, index) => {
            const style = getComputedStyle(element);
            if (style.display === "none" || style.visibility !== "visible" || !element.textContent?.trim() || !element.getClientRects().length) return null;
            const range = document.createRange(); range.selectNodeContents(element);
            return { element, index, style, bounds: range.getBoundingClientRect() };
          }).filter(row => row !== null);
          if (available.length < minimum || !available.some(({ element }) => {
            if (!element.matches("[data-drawing-controls] button")) return false;
            const box = element.getBoundingClientRect();
            return box.width > 0 && box.height > 0 && element.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
          })) return null;
          document.querySelectorAll("[data-contrast-probe]").forEach(element => element.removeAttribute("data-contrast-probe"));
          return available.map(({ element, index, style, bounds }) => {
            let opacity = 1;
            for (let parent: Element | null = element; parent; parent = parent.parentElement) opacity *= Number(getComputedStyle(parent).opacity);
            const canvas = document.createElement("canvas"); canvas.width = canvas.height = 1;
            const context = canvas.getContext("2d")!;
            context.fillStyle = style.color; context.fillRect(0, 0, 1, 1);
            const [r, g, b, alpha] = Array.from(context.getImageData(0, 0, 1, 1).data);
            element.setAttribute("data-contrast-probe", String(index));
            return { text: element.textContent!.trim(), label: element.getAttribute("aria-label"), foreground: [r!, g!, b!], alpha: opacity * alpha! / 255,
              left: Math.floor(bounds.left), top: Math.floor(bounds.top), right: Math.ceil(bounds.right), bottom: Math.ceil(bounds.bottom) };
          });
        }, { selectors: targets, minimum: fixture.minimumControls }, { timeout: 30000 });
        const rectangles = await coordinates.jsonValue();
        assert(rectangles);
        const original = await page.screenshot({ scale: "css", animations: "disabled" });
        const textHidden = await page.addStyleTag({ content: "[data-contrast-probe], [data-contrast-probe] * { -webkit-text-fill-color: transparent !important; color: transparent !important; text-shadow: none !important; }" });
        const background = await page.screenshot({ scale: "css", animations: "disabled" });
        await textHidden.evaluate(element => { element.parentNode?.removeChild(element); });
        const toRgb = (buffer: Buffer) => sharp(buffer).removeAlpha().raw().toBuffer();
        const [ink, paper] = await Promise.all([toRgb(original), toRgb(background)]);
        assert.equal(ink.length, width * height * 3);
        assert.equal(paper.length, ink.length);
        const results = rectangles.map(box => {
          const ratios: number[] = [];
          for (let y = Math.max(0, box.top + 1); y < Math.min(height, box.bottom - 1); y++) {
            for (let x = Math.max(0, box.left + 1); x < Math.min(width, box.right - 1); x++) {
              const index = (y * width + x) * 3;
              const base = [...paper.subarray(index, index + 3)];
              if (Math.max(...base.map((value, i) => Math.abs(value - ink[index + i]!))) < 20) continue;
              const color = box.foreground.map((value, i) => value * box.alpha + base[i]! * (1 - box.alpha));
              const levels = [luminance(base), luminance(color)];
              ratios.push((Math.max(...levels) + 0.05) / (Math.min(...levels) + 0.05));
            }
          }
          ratios.sort((a, b) => a - b);
          return { label: box.label ?? box.text, glyphSamples: ratios.length, contrast5thPercentile: ratios.length ? Number(ratios[Math.floor(ratios.length / 20)]!.toFixed(2)) : null };
        });
        const measured = results.filter(result => result.glyphSamples >= fixture.minimumGlyphSamples);
        for (const result of measured) assert(result.contrast5thPercentile! >= fixture.minimumContrast, `${locale} ${scheme}: ${result.label} measured ${result.contrast5thPercentile}`);
        console.log(JSON.stringify({ locale, mobile, scheme, sample, controls: results }));
        if (measured.length >= fixture.minimumControls) {
          captured = true;
          break;
        }
        if (tab && await tab.getAttribute("aria-selected") !== "true") await tab.tap({ timeout: 30000 });
      }
      assert(captured, `${locale} ${scheme} drew too few measurable text controls`);
    } finally {
      await page.close();
    }
  }
} finally {
  await browser.close();
}
