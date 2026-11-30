import { assert, boot, cad, names, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** ↩️ Cad history journey (6020): undo and redo of addObject and of a gumball move, via the keyboard and the palette; English and German.
 * Usage: `bun cad-journey-history.ts [en|de ...]`. Writes `cad-journey-history.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts */

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually, settle } = s;
  const n = names[language], c = cad(page);
  try {
    await boot(s);
    await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    const base = await c.stableCount();
    await c.palette(n.addObject);
    await eventually(async () => assert.equal(await c.treeCount(), base + 1), 15_000);
    await step("undo by keyboard removes the added object", async () => {
      await page.mouse.click(1300, 300);
      await page.keyboard.press("ControlOrMeta+z");
      await eventually(async () => assert.equal(await c.treeCount(), base), 10_000);
      return {};
    });
    await step("redo by keyboard restores it", async () => {
      await page.keyboard.press("ControlOrMeta+Shift+z");
      await eventually(async () => assert.equal(await c.treeCount(), base + 1), 10_000);
      return {};
    });
    await step("undo and redo by palette", async () => {
      await c.palette(n.undo);
      await eventually(async () => assert.equal(await c.treeCount(), base), 10_000);
      await c.palette(n.redo);
      await eventually(async () => assert.equal(await c.treeCount(), base + 1), 10_000);
      return {};
    });
    await step("undo reverts a gumball move", async () => {
      const first = c.objectItems().first();
      await first.click(); await settle(500);
      const before = await c.positionValue(n.position);
      const box = await c.window(n.windows[0]!).locator("canvas").first().boundingBox();
      assert.ok(box, "no canvas box");
      const x = box.x + box.width / 2, y = box.y + box.height / 2;
      await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + 80, y, { steps: 12 }); await page.mouse.up(); await settle(1000);
      const moved = await c.positionValue(n.position);
      assert.notEqual(moved, before, "move had no effect");
      await page.mouse.click(1300, 300);
      await page.keyboard.press("ControlOrMeta+z"); await settle(1000);
      assert.equal(await c.positionValue(n.position), before, "undo did not restore the position");
      return { before, moved };
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-journey-history", journey);
