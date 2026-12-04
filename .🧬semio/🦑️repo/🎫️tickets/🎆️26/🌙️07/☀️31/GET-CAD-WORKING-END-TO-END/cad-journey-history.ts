import { assert, boot, cad, names, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** ↩️ Cad history journey (6020): undo and redo of addObject and of a gumball move, via the keyboard and the palette; English and German.
 * Usage: `bun cad-journey-history.ts [en|de ...]`. Writes `cad-journey-history.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts */

/** ↩️ Uses the existing real keyboard and palette actions on the just-added object. */
export async function runAddHistory(s: Awaited<ReturnType<typeof session>>, c: ReturnType<typeof cad>, base: number, language: "en" | "de") {
  const { page, step, eventually } = s, n = names[language];
  await step("undo by keyboard removes the added object", async () => {
    const pane = c.window(n.windows[2]);
    assert.ok(await pane.evaluate(element => {
      const target = document.elementFromPoint(1300, 300);
      return target !== null && element.contains(target);
    }), "the keyboard-focus click must land inside the Energy pane");
    await page.mouse.click(1300, 300);
    assert.ok(await page.evaluate(() => {
      const active = document.activeElement;
      return active === null || !active.closest('input, textarea, [contenteditable="true"], [role="textbox"]');
    }), "a text input must not consume the undo shortcut");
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
}

/** 🧭️ Checks the original and moved positions around the real history actions. */
export async function assertMoveHistory(s: Awaited<ReturnType<typeof session>>, c: ReturnType<typeof cad>, language: "en" | "de", before: string, moved: string, select: () => Promise<void>) {
  const n = names[language];
  await c.palette(n.undo);
  await select();
  await s.eventually(async () => assert.equal(await c.selectedPosition(n.position), before, "undo did not restore the position"), 15_000);
  await c.palette(n.redo);
  await select();
  await s.eventually(async () => assert.equal(await c.selectedPosition(n.position), moved, "redo did not restore the moved position"), 15_000);
}

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually } = s;
  const n = names[language], c = cad(page);
  try {
    await boot(s);
    await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    const base = await c.stableCount();
    await c.palette(n.addObject);
    await eventually(async () => assert.equal(await c.treeCount(), base + 1), 15_000);
    await runAddHistory(s, c, base, language);
    await step("undo and redo restore the positions of a gumball move", async () => {
      const select = async () => {
        await c.openPanel(panelNames[language].artifact);
        const object = c.buildingObject(n.buildingObjects[0]);
        await object.click();
        await eventually(async () => assert.equal(await object.getAttribute("aria-selected"), "true"));
        await c.openPanel(panelNames[language].inspection);
      };
      await select();
      const before = await c.selectedPosition(n.position);
      await c.activateDislocate(n.windows[1], n);
      const gumball = await c.dragGumball(n.windows[1]);
      await eventually(async () => assert.notEqual(await c.selectedPosition(n.position), before, "move had no effect"), 15_000);
      const moved = await c.selectedPosition(n.position);
      await assertMoveHistory(s, c, language, before, moved, select);
      return { before, moved, gumball };
    });
  } finally { await s.context.close(); }
}
if (import.meta.main) await runJourneys("cad-journey-history", journey);
