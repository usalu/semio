import { boot, cad, chromium, out, panelNames, session, join } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";

/** 🔬️ Interaction probe: lists the Actions rail, the Catalogue rows and the palette's Construct commands, tries to start one construct interaction from each of the three entry points and records the step text, tree counts and a gumball check (Inspection position before and after a drag on the selected object's canvas).
 * Usage: through `browser-turn.sh`. Writes `🗑️generated/journey/probe-interact.json`.
 * @see ./journey-kit.ts */
const browser = await chromium.launch();
const s = await session(browser, "en");
const { page } = s, c = cad(page), report: Record<string, unknown> = {};
await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames.en.artifact);
const snap = async () => ({ step: await c.stepText(), tree: await c.treeCount(), status: await c.statusText() });
report.start = await snap();
const building = c.window("Building");
await building.getByRole("button", { name: "Actions", exact: true }).click({ timeout: 15_000 }).catch(error => { report.actionsError = String(error).slice(0, 200); });
await page.waitForTimeout(1000);
report.actionsRail = await page.getByRole("menuitem").allInnerTexts().catch(() => []);
report.actionsOptions = await page.getByRole("option").allInnerTexts().catch(() => []);
report.actionsButtons = (await page.locator("[role='dialog'] button, [role='menu'] button").allInnerTexts().catch(() => [])).slice(0, 60);
await page.keyboard.press("Escape");
await c.openPanel("Catalogue"); await page.waitForTimeout(1000);
report.catalogue = (await page.getByRole("treeitem").allInnerTexts()).slice(0, 60);
report.catalogueButtons = (await page.getByRole("button").allInnerTexts()).filter(t => /Construct|Place|Wall|Slab|Column|Beam/u.test(t)).slice(0, 30);
await c.openPanel(panelNames.en.artifact);
await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p"); await page.waitForTimeout(700);
await page.keyboard.type("Construct"); await page.waitForTimeout(1000);
report.paletteConstruct = (await page.getByRole("option").allInnerTexts()).map(t => t.split("\n")[0]).slice(0, 40);
await page.keyboard.press("Escape");
await page.keyboard.press("Escape");
await c.objectItems().first().click(); await page.waitForTimeout(1500);
await c.openPanel("Inspection"); await page.waitForTimeout(800);
const position = async () => (await page.evaluate(() => document.body.innerText)).match(/Position\s+([^\n]+)/u)?.[1] ?? "";
report.positionBefore = await position();
const shape = await c.window("Shape").locator("canvas").first().boundingBox();
report.canvasBox = shape;
if (shape) {
  const gx = shape.x + shape.width * 0.5, gy = shape.y + shape.height * 0.5;
  for (const [dx, dy] of [[0, 0], [40, 0], [-40, 0], [0, -40]] as const) {
    await page.mouse.move(gx + dx, gy + dy); await page.mouse.down(); await page.mouse.move(gx + dx + 70, gy + dy, { steps: 14 }); await page.mouse.up(); await page.waitForTimeout(1200);
    const after = await position(); (report.drags ??= []) as unknown[]; (report.drags as unknown[]).push({ from: [dx, dy], after });
    if (after !== report.positionBefore) break;
  }
}
report.positionAfter = await position();
report.faults = s.faults;
await writeFile(join(out, "probe-interact.json"), JSON.stringify(report, null, 2));
await browser.close(); console.log("probe-interact done");
