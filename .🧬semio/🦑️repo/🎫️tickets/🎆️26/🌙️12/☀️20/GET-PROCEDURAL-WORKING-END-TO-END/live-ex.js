const state = async () => page.evaluate(() => {
  const t = document.body.innerText;
  return { computing: (t.match(/Computing[^\n]*/) || [null])[0], notices: [...new Set(t.match(/[^\n]*(could not|was refused|failed|not found|error)[^\n]*/gi) || [])].slice(0, 4) };
});
const open = async (current, name, file) => {
  if (!(await page.locator('[role="listbox"]').count())) { await page.getByRole("combobox").first().click({ timeout: 8000 }); await page.waitForTimeout(1000); }
  await page.locator('[role="option"]', { hasText: name }).first().click({ timeout: 8000 });
  const t = Date.now();
  let seen, settled = 0;
  while (Date.now() - t < 50000) {
    await page.waitForTimeout(3000);
    seen = await state();
    const opening = await page.getByText(/Opening example/).count();
    if (!seen.computing && !opening) { if (++settled >= 2) break; } else settled = 0;
  }
  await page.screenshot({ path: dir + file + ".png" });
  return { name, seconds: (Date.now() - t) / 1000, ...seen };
};
const fresh = async (mode) => {
  await page.goto("about:blank");
  const cdp = await context.newCDPSession(page);
  await cdp.send("Storage.clearDataForOrigin", { origin: "https://procedural.semio-tech.com", storageTypes: "local_storage,indexeddb,file_systems" });
  await cdp.detach();
  await page.goto("https://procedural.semio-tech.com/");
  await page.waitForTimeout(1000);
  await page.goto("https://procedural.semio-tech.com/#/generation" + mode);
  await page.waitForTimeout(30000);
  const close = page.getByText("Close", { exact: true });
  if (await close.count()) await close.first().click().catch(() => {});
};
const values = async () => page.evaluate(() => [...document.querySelectorAll("[aria-label]")].map(e => e.getAttribute("aria-label")).concat([document.body.innerText]).join("\n").match(/Width, slider, value [0-9.]+/g)?.[0] ?? null);
const nodes = async () => page.evaluate(() => (document.body.innerText.match(/^(Width|rect|outline|Preview|circle|Slider|[a-z_]+), [^\n]*/gmi) || []).map(s => s.slice(0, 50)));
const menu = async (top, item) => { await page.getByText(top, { exact: true }).first().click(); await page.waitForTimeout(800); await page.locator('[role^="menuitem"]', { hasText: item }).first().click({ timeout: 8000 }); await page.waitForTimeout(1500); };
const outline = async () => page.evaluate(() => [...document.querySelectorAll("[aria-label]")].map(e => e.getAttribute("aria-label")).filter(t => /, (slider|result|Rectangle|Stroke|Preview|[A-Z][a-z]+), /.test(t) || /Duplicate|slider, value/.test(t)).slice(0, 14).map(t => t.slice(0, 90)));
const widgets = async () => { await page.getByText("Inspection", { exact: true }).first().click(); await page.waitForTimeout(1200); const n = await page.evaluate(() => (document.body.innerText.match(/Widgets: (\d+)/) || [])[1] ?? null); await page.getByText("Inspection", { exact: true }).first().click(); await page.waitForTimeout(500); return n; };
