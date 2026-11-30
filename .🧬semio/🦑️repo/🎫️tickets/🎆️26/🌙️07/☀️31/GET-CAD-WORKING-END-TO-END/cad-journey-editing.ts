import { assert, boot, cad, names, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** ✏️ Cad editing journey (6020): add object, gumball drag moves and persists, duplicate, delete, one construct interaction to commit; English and German.
 * Usage: `bun cad-journey-editing.ts [en|de ...]`. Writes `cad-journey-editing.json` under `🗑️generated/journey`.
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
    await step("addObject adds a tree item", async () => {
      await c.palette(n.addObject);
      await eventually(async () => assert.equal(await c.treeCount(), base + 1), 15_000);
      return { before: base, after: await c.treeCount() };
    });
    const selectFirst = async () => { const first = c.objectItems().first(); await first.click(); await eventually(async () => assert.equal(await first.getAttribute("aria-selected"), "true")); };
    await step("gumball: Dislocate utility shows a handle, an axis drag moves the selection and the position persists", async () => {
      await c.objectItems().first().click(); await settle(1200);
      const canvas = c.window(n.windows[0]!).locator("canvas").first();
      await c.openPanel("Inspection"); await settle(600);
      const before = await c.positionValue(n.position);
      const off = await canvas.screenshot();
      await c.activateDislocate(n.windows[0]!, n);
      await settle(1500);
      const on = await canvas.screenshot();
      const gumball = await c.findGumball(canvas, off, on);
      assert.ok(gumball && "centre" in gumball && gumball.centre, `no gumball pixels found (${JSON.stringify(gumball)})`);
      const centre = gumball.centre!, tip = gumball.tip ?? [centre[0] + 60, centre[1]] as const;
      const from = [centre[0] + (tip[0] - centre[0]) * 0.6, centre[1] + (tip[1] - centre[1]) * 0.6] as const;
      await page.mouse.move(from[0], from[1]); await page.mouse.down(); await page.mouse.move(from[0] + 70, from[1], { steps: 14 }); await page.mouse.up();
      await settle(1500);
      const after = await c.positionValue(n.position);
      assert.notEqual(after, before, `position unchanged after the axis drag (gumball ${JSON.stringify(gumball)})`);
      await c.objectItems().nth(1).click(); await settle(500); await c.objectItems().first().click(); await settle(1000);
      assert.equal(await c.positionValue(n.position), after, "position snapped back after reselecting");
      return { before, after, gumball };
    });
    await step("duplicate adds a copy", async () => {
      await selectFirst();
      const before = await c.stableCount();
      await c.palette(n.duplicate);
      await eventually(async () => assert.equal(await c.treeCount(), before + 1), 15_000);
      return { before, after: await c.treeCount() };
    });
    await step("delete removes the selected object", async () => {
      await selectFirst();
      const before = await c.stableCount();
      await c.palette(n.delete);
      await eventually(async () => assert.equal(await c.treeCount(), before - 1), 15_000);
      return { before, after: await c.treeCount() };
    });
    const construct = async (entry: string, start: () => Promise<void>) => step(`construct via ${entry} commits an object`, async () => {
      const before = await c.stableCount(), box = await c.window(n.windows[1]!).locator("canvas").first().boundingBox();
      assert.ok(box, "no building canvas");
      const idle = await c.stepText();
      await start();
      await settle(800);
      const started = await c.stepText();
      for (const [fx, fy] of [[0.35, 0.5], [0.65, 0.5], [0.65, 0.3]] as const) { await page.mouse.move(box.x + box.width * fx, box.y + box.height * fy, { steps: 6 }); await page.mouse.click(box.x + box.width * fx, box.y + box.height * fy); await settle(400); }
      await page.keyboard.press("Enter");
      await eventually(async () => assert.ok(await c.treeCount() > before, `no object committed (step "${await c.stepText()}", started "${started}", idle "${idle}")`), 20_000);
      return { idle, started, step: await c.stepText(), before, after: await c.treeCount() };
    });
    await construct("the command palette", async () => { await c.palette("Wall"); });
    await construct("the Catalogue panel", async () => {
      await c.openPanel(panelNames[language].catalogue);
      await page.getByRole("treeitem").filter({ hasText: /^\s*(Wall|Wand)\s*$/u }).first().click();
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-journey-editing", journey);
