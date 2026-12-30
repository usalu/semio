import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
export const sleep = ms => new Promise(r => setTimeout(r, ms));
export async function open(norm, height = 1200) {
  const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"] });
  const page = await browser.newPage({ viewport: { width: 1600, height } });
  const errors = [];
  page.on("console", m => { if (/terminal|trap|Invariant|poll\.failed|could not/i.test(m.text())) errors.push(m.text().slice(0, 200)); });
  await page.goto(`http://127.0.0.1:8800/#${norm}`); await sleep(18000);
  return { browser, page, errors };
}
export async function settled(page, act, quiet = 2000, limit = 120000) {
  await page.evaluate(() => { window.__seen?.disconnect(); window.__last = 0; window.__n = 0; window.__seen = new MutationObserver(records => { if (records.some(r => (r.target.nodeType === 1 ? r.target : r.target.parentElement)?.closest("[data-surface-window-id]"))) { window.__last = performance.now(); window.__n++; } }); window.__seen.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["aria-valuenow", "data-state", "value"] }); });
  const t0 = await page.evaluate(() => performance.now());
  await act();
  for (;;) {
    await sleep(250);
    const [last, now, n] = await page.evaluate(() => [window.__last, performance.now(), window.__n]);
    if (n && now - last > quiet) return Math.round(last - t0);
    if (!n && now - t0 > 15000) return -1;
    if (now - t0 > limit) return limit;
  }
}
export const checks = page => page.evaluate(() => [...document.querySelectorAll('[data-surface-window-id$="checks"] [role=treeitem]')].map(e => e.textContent));
export async function example(page, name) {
  await page.locator("button").filter({ hasText: /example|office|Wall|Residential|House/i }).first().click(); await sleep(800);
  return settled(page, () => page.locator("[role=option],[role=menuitem],[role=menuitemradio]").filter({ hasText: name }).first().click(), 3000);
}
