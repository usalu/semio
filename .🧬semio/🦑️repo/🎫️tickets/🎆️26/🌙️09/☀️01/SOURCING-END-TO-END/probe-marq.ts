import { awaitBeacon, dismissIntroduction, session, chromium, url, commandKit } from "./journey-kit.ts";
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s;
await page.goto(url); await awaitBeacon(page, Date.now() + 300_000); await dismissIntroduction(page); await s.settle(3000);
const row = (id: string) => page.locator(`tbody tr[data-row-id="${id}"]`);
for (const [id, n] of [["beam-kvh-c24", 2], ["beam-steel-ipe200", 1]] as const) { const b = row(id).getByRole("spinbutton").first(); await b.click(); await b.fill(String(n)); await b.press("Enter"); await s.settle(1500); }
await page.locator('[id="framework.window.sourcingGrid.utilityBar.unfold"]').click();
await page.locator('[id="framework.window.sourcingGrid.utilityBar"]').getByRole("button").first().click(); await s.settle(600);
const grid = page.getByRole("tabpanel", { name: "Grid", exact: true });
const box = (await grid.boundingBox())!;
console.log("box", box);
for (const [y0, y1] of [[60, 120], [150, 160], [200, 300]]) {
  await page.mouse.move(box.x + 30, box.y + y0); await page.mouse.down();
  await page.mouse.move(box.x + box.width - 30, box.y + box.height - y1, { steps: 14 });
  await page.mouse.up(); await s.settle(1500);
  console.log(y0, y1, await page.locator('tbody tr[data-active="true"]').evaluateAll(r => r.map(x => x.getAttribute("data-row-id"))));
}
await page.screenshot({ path: "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/probe-marq.png" });
await browser.close();
