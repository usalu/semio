/** 🎨️ The tool palette on the stand-in harness at desktop and phone widths, light and dark: `node 🐍️host-palette.mjs`. */
import { chromium } from "playwright";
import { mkdirSync } from "node:fs";
import { join } from "node:path";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6087/index.html?n=12";
const shots = join(import.meta.dirname, "🗑️generated", "host", "palette");
mkdirSync(shots, { recursive: true });
const results = [];
const check = (label, pass, detail) => {
  results.push(Boolean(pass));
  console.log(`${pass ? "PASS" : "FAIL"} ${label}${detail === undefined ? "" : ` ${JSON.stringify(detail)}`}`);
};
const browser = await chromium.launch({ args: ["--use-angle=metal"] });
for (const [width, height, touch, scheme] of [[1440, 900, false, "light"], [1440, 900, false, "dark"], [390, 844, true, "light"], [390, 844, true, "dark"]]) {
  const context = await browser.newContext({ viewport: { width, height }, hasTouch: touch, isMobile: touch, colorScheme: scheme });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (error) => errors.push(String(error).slice(0, 200)));
  await page.goto(url);
  await page.waitForSelector("[data-ink-palette]", { timeout: 60000 });
  if (scheme === "dark") await page.evaluate(() => document.documentElement.classList.add("dark"));
  await page.waitForTimeout(1500);
  const bar = await page.locator("[data-ink-palette]").evaluate((element) => {
    const rect = element.getBoundingClientRect();
    const host = element.closest("[data-surface-id]").getBoundingClientRect();
    return { left: Math.round(rect.left - host.left), right: Math.round(host.right - rect.right), size: Math.round(element.querySelector("button").getBoundingClientRect().height), overflow: element.scrollWidth - element.clientWidth, tools: element.querySelectorAll("[data-ink-palette-tool]").length };
  });
  check(`${width} ${scheme}: insert and help stay in view while the tools scroll`, await page.evaluate(() => ["[data-ink-insert-button]", "[data-ink-help-button]"].every((selector) => { const rect = document.querySelector(selector).getBoundingClientRect(); return rect.left >= 0 && rect.right <= innerWidth; })));
  check(`${width} ${scheme}: the bar sits centred inside the canvas`, Math.abs(bar.left - bar.right) <= 2 && bar.left >= 0, bar);
  if (touch) check(`${width} ${scheme}: its buttons are at least 40 px`, bar.size >= 40, bar.size);
  await page.screenshot({ path: join(shots, `${width}-${scheme}.png`) });
  if (scheme === "light") {
    for (const id of ["pencil", "note.sticky", "text", "selectDirect"]) {
      const button = page.locator(`[data-ink-palette-tool="${id}"]`);
      await (touch ? button.tap() : button.click());
      await page.waitForTimeout(300);
      check(`${width}: ${id} is marked active`, (await button.getAttribute("aria-pressed")) === "true");
      if (id === "pencil") {
        const [pen, palette] = await Promise.all([page.locator("[data-ink-pen-bar]").boundingBox(), page.locator("[data-ink-palette]").boundingBox()]);
        check(`${width}: the pen bar stands above the palette`, pen && pen.y + pen.height <= palette.y + 1, { pen, palette });
        await page.screenshot({ path: join(shots, `${width}-pen.png`) });
      }
    }
    const last = page.locator("[data-ink-palette-hide]");
    await (touch ? last.tap() : last.click());
    await page.waitForTimeout(300);
    await page.screenshot({ path: join(shots, `${width}-collapsed.png`) });
    await page.reload();
    await page.waitForSelector("[data-ink-palette]");
    check(`${width}: put away stays put away`, (await page.locator("[data-ink-palette]").getAttribute("data-ink-palette")) === "collapsed");
    const show = page.locator("[data-ink-palette-show]");
    await (touch ? show.tap() : show.click());
    check(`${width}: and comes back`, (await page.locator("[data-ink-palette-tool]").count()) === bar.tools);
    const first = page.locator('[data-ink-palette-tool="selectDirect"]');
    await first.focus();
    await page.keyboard.press("ArrowRight");
    check(`${width}: arrows walk the tools`, (await page.evaluate(() => document.activeElement.getAttribute("data-ink-palette-tool"))) === "pan");
    await page.keyboard.press("Escape");
    check(`${width}: Escape returns to the canvas`, await page.evaluate(() => document.activeElement.hasAttribute("data-surface-id")));
  }
  check(`${width} ${scheme}: no page errors`, errors.length === 0, errors[0]);
  await context.close();
}
await browser.close();
console.log(`== ${results.filter(Boolean).length} passed, ${results.filter((pass) => !pass).length} failed`);
