import { awaitBeacon, dismissIntroduction, session, chromium, url, gridArea } from "./journey-kit.ts";
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
const row = (id: string) => page.locator(`tbody tr[data-row-id="${id}"]`);
for (const [id, n] of [["beam-kvh-c24", 2], ["beam-steel-ipe200", 1], ["window-casement-100x120", 1]] as const) { const b = row(id).getByRole("spinbutton").first(); await b.click(); await b.fill(String(n)); await b.press("Enter"); await s.settle(1500); }
await s.settle(2500);
await page.locator('[id="framework.window.sourcingPool.engagement.toggle"]').click(); await s.settle(500);
await page.locator('[id="action.setSelectionMode"]').click(); await s.settle(800);
const pf = "framework.window.sourcingPool.action.setSelectionMode";
await page.locator(`[id="${pf}.arg.mode.input"]`).click(); await page.getByRole("option").nth(1).click(); await page.locator(`[id="${pf}.arg.domainId.input"]`).fill("rows");
await page.locator(`[id="${pf}.execute"]`).click(); await s.settle(1200);
await page.locator('[id="framework.window.sourcingPool.engagement.toggle"]').click(); await s.settle(500);
await page.locator('[id="framework.window.sourcingGrid.utilityBar.unfold"]').click();
await page.locator('[id="framework.window.sourcingGrid.utilityBar"]').getByRole("button", { name: "Lasso Select", exact: true }).click(); await s.settle(600);
const grid = page.getByRole("tabpanel", { name: "Grid", exact: true });
const sel = () => s.pool().locator('tbody tr[data-active="true"]').evaluateAll(r => r.map(x => x.getAttribute("data-row-id")));
const polys: Record<string, [number, number][]> = {
  whole: [[1210, 120], [1790, 120], [1790, 940], [1210, 940], [1210, 130]],
  beams: [[1300, 500], [1700, 500], [1700, 920], [1300, 920], [1300, 510]],
  casement: [[1210, 260], [1580, 260], [1580, 420], [1210, 420], [1210, 270]],
};
for (const [name, pts] of Object.entries(polys)) {
  await page.keyboard.press("Escape"); await s.settle(600);
  await page.mouse.move(...pts[0]!); await page.mouse.down();
  for (const p of pts.slice(1)) await page.mouse.move(p[0], p[1], { steps: 6 });
  await page.mouse.up(); await s.settle(1500);
  console.log(name, await sel(), await page.evaluate(() => [...document.querySelectorAll("[data-selection-json]")].map(e => e.getAttribute("data-surface-id") + ":" + e.getAttribute("data-selection-json"))));
}
await browser.close();
