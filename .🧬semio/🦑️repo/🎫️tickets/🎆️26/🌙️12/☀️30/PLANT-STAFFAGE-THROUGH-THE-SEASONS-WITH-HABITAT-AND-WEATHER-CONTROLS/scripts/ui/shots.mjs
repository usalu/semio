// 📸️ Screenshots of the season UI. Usage: node shots.mjs <outDir> [filter]
import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
const out = process.argv[2], filter = process.argv[3] ?? "";
const base = "http://localhost:6072/";
const browser = await chromium.launch({ channel: "chrome", headless: true });
const sizes = { desktop: [1440, 900], phone: [390, 844], tablet: [820, 1180] };
const pages = {
  plant: "#/vegetation/lavender-bush?at=zurich&day=200",
  apple: "#/vegetation/apple-tree?at=zurich&day=115",
  asdrawn: "#/vegetation/lavender-bush",
  grid: "#/all?cat=vegetation&at=zurich&day=15",
  compare: "#/compare?at=zurich&day=200",
  playground: "#/playground?at=zurich&day=200",
};
const cases = [["desktop","en","light"],["phone","en","light"],["desktop","de","dark"],["phone","de","dark"],["tablet","en","dark"],["tablet","de","light"]];
for (const [size, lang, theme] of cases) for (const [name, hash] of Object.entries(pages)) {
  const id = `${name}-${size}-${lang}-${theme}`;
  if (!id.includes(filter)) continue;
  const [width, height] = sizes[size];
  const context = await browser.newContext({ viewport: { width, height }, locale: lang === "de" ? "de-CH" : "en-GB", colorScheme: theme, hasTouch: size !== "desktop" });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => m.type() === "error" && errors.push(m.text().slice(0, 300)));
  try {
    await page.goto(base + hash, { waitUntil: "domcontentloaded", timeout: 120000 });
    await page.waitForFunction(() => document.querySelector("[data-season-controls], [data-viewer], [data-page]"), null, { timeout: 120000 });
    await page.waitForTimeout(9000);
    if (size !== "desktop" && (name === "plant" || name === "apple" || name === "asdrawn")) {
      await page.locator("[data-viewer] summary").first().click().catch(() => {});
      await page.waitForTimeout(1500);
    }
    await page.screenshot({ path: `${out}/${id}.png` });
    const panel = page.locator('[data-air-section="season"]').first();
    if (await panel.count()) {
      await panel.scrollIntoViewIfNeeded();
      await page.waitForTimeout(500);
      await page.screenshot({ path: `${out}/${id}-panel.png` });
    }
    const overflow = await page.evaluate(() => [...document.querySelectorAll("[data-air-section=season] *")].filter((n) => n.getBoundingClientRect().right > innerWidth + 1).length);
    console.log(id, "overflow", overflow, "errors", errors.slice(0, 3));
  } catch (error) { console.log(id, "FAILED", String(error).slice(0, 300), errors.slice(0, 3)); }
  await context.close();
}
await browser.close();
