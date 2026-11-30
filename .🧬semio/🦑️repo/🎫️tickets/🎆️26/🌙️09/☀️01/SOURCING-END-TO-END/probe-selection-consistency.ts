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

const grid = page.getByRole("tabpanel", { name: "Grid", exact: true });
const sel = () => s.pool().locator('tbody tr[data-active="true"]').evaluateAll(r => r.map(x => x.getAttribute("data-row-id")));

const rec = () => page.evaluate(() => [...document.querySelectorAll("[data-selection-json]")].map(e => e.getAttribute("data-surface-id") + ":" + JSON.stringify((JSON.parse(e.getAttribute("data-selection-json")!) as any).selectedIds) + ":" + (JSON.parse(e.getAttribute("data-selection-json")!) as any).activeUtility + " interaction=" + (e.getAttribute("data-interaction-json") ?? "").slice(0, 160)));
const snap = async (label: string) => console.log("[DEBUG]", label, "pool", JSON.stringify(await sel()), "records", JSON.stringify(await rec()));
const bar = page.locator('[id="framework.window.sourcingGrid.utilityBar"]');
const dragDiag = async () => { const bx = await gridArea(page.getByRole("tabpanel", { name: "Grid", exact: true })); const a: [number, number] = [bx.x + bx.width * 0.03, bx.y + bx.height * 0.02], z: [number, number] = [bx.x + bx.width * 0.97, bx.y + bx.height * 0.95]; await page.mouse.move(...a); await page.mouse.down(); await page.mouse.move(...z, { steps: 6 }); await page.mouse.up(); await s.settle(1200); };
const dragFrame = async () => { const bx = await gridArea(page.getByRole("tabpanel", { name: "Grid", exact: true })); const pts = ([[0.03, 0.02], [0.97, 0.02], [0.97, 0.95], [0.03, 0.95], [0.03, 0.06]] as const).map(([x, y]) => [bx.x + bx.width * x, bx.y + bx.height * y] as [number, number]); await page.mouse.move(...pts[0]!); await page.mouse.down(); for (const p of pts.slice(1)) await page.mouse.move(p[0], p[1], { steps: 6 }); await page.mouse.up(); await s.settle(1500); };
await snap("start");
const btns = () => bar.getByRole("button").evaluateAll(b => b.map(x => (x.getAttribute("aria-label") ?? x.textContent) + "|" + x.getAttribute("aria-pressed") + "|" + x.getAttribute("aria-checked")));
const arm = async (n: string) => { await bar.getByRole("button", { name: n, exact: true }).first().click(); await s.settle(600); };
const esc = async (l: string) => { await page.keyboard.press("Escape"); await s.settle(800); await snap(l); };
await arm("Lasso Select"); await dragFrame(); await snap("lasso drag");
await esc("esc1"); await esc("esc2");
await arm("Select"); await snap("select armed");
await dragDiag(); await snap("select drag 1.5s");
await esc("B esc1"); await esc("B esc2");
await dragDiag(); await snap("B orbit diag drag no utility");
await s.settle(5000); await snap("B +5s");
await page.mouse.move(1500, 500); await s.settle(1500); await snap("after hover grid");
await browser.close();
