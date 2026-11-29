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
    const base = await c.treeCount();
    await step("addObject adds a tree item", async () => {
      await c.palette(n.addObject);
      await eventually(async () => assert.equal(await c.treeCount(), base + 1), 15_000);
      return { before: base, after: await c.treeCount() };
    });
    const selectFirst = async () => { const first = c.objectItems().first(); await first.click(); await eventually(async () => assert.equal(await first.getAttribute("aria-selected"), "true")); };
    await step("gumball drag moves the selection and the new position persists", async () => {
      await selectFirst();
      const before = await c.positionValue(n.position);
      const canvas = c.window(n.windows[0]!).locator("canvas").first(), box = await canvas.boundingBox();
      assert.ok(box, "no canvas box");
      const x = box.x + box.width / 2, y = box.y + box.height / 2;
      await page.mouse.move(x, y); await page.mouse.down(); await page.mouse.move(x + 60, y, { steps: 12 }); await page.mouse.move(x + 90, y - 20, { steps: 12 }); await page.mouse.up();
      await settle(1200);
      const after = await c.positionValue(n.position);
      assert.notEqual(after, before, "position unchanged after the drag");
      await c.objectItems().nth(1).click(); await settle(500); await selectFirst(); await settle(1000);
      assert.equal(await c.positionValue(n.position), after, "position snapped back after reselecting");
      return { before, after };
    });
    await step("duplicate adds a copy", async () => {
      await selectFirst();
      const before = await c.treeCount();
      await c.palette(n.duplicate);
      await eventually(async () => assert.equal(await c.treeCount(), before + 1), 15_000);
      return { before, after: await c.treeCount() };
    });
    await step("delete removes the selected object", async () => {
      await selectFirst();
      const before = await c.treeCount();
      await c.palette(n.delete);
      await eventually(async () => assert.equal(await c.treeCount(), before - 1), 15_000);
      return { before, after: await c.treeCount() };
    });
    await step("one construct interaction commits an object", async () => {
      const before = await c.treeCount();
      const box = await c.window(n.windows[1]!).locator("canvas").first().boundingBox();
      assert.ok(box, "no building canvas");
      await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
      await page.keyboard.press("w");
      for (const [fx, fy] of [[0.35, 0.5], [0.65, 0.5]] as const) { await page.mouse.move(box.x + box.width * fx, box.y + box.height * fy, { steps: 6 }); await page.mouse.click(box.x + box.width * fx, box.y + box.height * fy); await settle(300); }
      await page.keyboard.press("Enter");
      await eventually(async () => assert.ok(await c.treeCount() > before, `no object committed (step ${await c.stepText()})`), 15_000);
      return { step: await c.stepText(), before, after: await c.treeCount() };
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-journey-editing", journey);
