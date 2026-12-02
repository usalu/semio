import { assert, boot, cad, c_windowButton, names, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🔬️ Runs the Building Search construction and Catalogue addition without unrelated editing steps. */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language), { page, step, settle, eventually } = s, c = cad(page), n = names[language], panels = panelNames[language];
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panels.artifact);
    await eventually(async () => assert.ok(await c.treeCount() > 0), 30_000);
    await step("Building selection exposes numeric position", async () => {
      const first = c.buildingObject(n.buildingObjects[0]);
      await first.waitFor({ state: "visible", timeout: 15_000 });
      const row = await first.innerText();
      await first.click(); await c.openPanel(panels.inspection);
      const position = await c.selectedPosition(n.position);
      await c.openPanel(panels.artifact);
      return { row, position };
    });
    await c.openPanel(panels.artifact);
    await step("Building Search starts and commits Place Wall", async () => {
      const before = await c.stableCount();
      const canvas = c.window(n.windows[1]!).locator("canvas").first();
      const box = await canvas.boundingBox(); assert.ok(box, "Building canvas missing");
      await c_windowButton(page, n.windows[1]!, language === "en" ? "Search" : "Suche").click();
      const input = page.locator('[data-slot="search"][data-active="true"] input').first();
      await input.fill(n.placeWall); await settle(800); await input.press("Enter"); await settle(800);
      const started = await c.stepText();
      for (const [x, y] of [[0.35, 0.5], [0.65, 0.5]] as const) { await page.mouse.click(box.x + box.width * x, box.y + box.height * y); await settle(400); }
      await eventually(async () => assert.ok(await c.treeCount() > before, `no object committed, started=${JSON.stringify(started)}, step=${JSON.stringify(await c.stepText())}`), 20_000);
      return { before, after: await c.treeCount(), started, step: await c.stepText() };
    });
    await step("Catalogue Wall adds an object", async () => {
      await page.keyboard.press("Escape"); await c.openPanel(panels.artifact);
      const before = await c.stableCount();
      await c.openPanel(panels.catalogue);
      await page.getByRole("treeitem").filter({ hasText: /^\s*(Wall|Wand)\s*$/u }).first().click();
      await c.openPanel(panels.artifact);
      await eventually(async () => assert.equal(await c.treeCount(), before + 1), 20_000);
      return { before, after: await c.treeCount() };
    });
  } finally { await s.context.close(); }
}
await runJourneys("construct-focused", journey);
