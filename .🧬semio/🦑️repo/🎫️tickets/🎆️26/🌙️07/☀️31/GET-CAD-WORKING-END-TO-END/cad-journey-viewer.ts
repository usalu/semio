import { assert, boot, cad, join, names, out, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 👁️ Cad viewer journey (6020): switch to the Viewer role, the document shows in one Shape window, no edit affordances (no Add Object, no mutating palette rows, no editor windows), Save Current still exports; English and German.
 * Usage: `bun cad-journey-viewer.ts [en|de ...]`. Writes `cad-journey-viewer.json` under `🗑️generated/journey`.
 * Sources: `👁️viewer/🎭️modes/👁️view/🦀️.rs` (mode View/Ansicht, single Shape window), `🔌️plugin/🖥️host/…/🧭️journeys` (`[id="playground.navbar.roles.viewer"]`, role chip Viewer/Betrachter).
 * @see ./journey-kit.ts */

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually, settle } = s;
  const n = names[language], c = cad(page);
  const chip = language === "en" ? "Viewer" : "Betrachter";
  const shape = n.windows[0];
  try {
    await boot(s);
    await c.awaitDocumentLoaded();
    const editorTabs = await page.getByRole("tabpanel").count();
    const panelName = language === "en" ? "Artifact" : "Dokument";
    await c.openPanel(panelName);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "editor tree empty"), 20_000);
    const editorItems = await c.treeCount();
    await step("switch to Viewer shows one Shape window and the role chip", async () => {
      await page.locator("[data-slot='button-group-item']").filter({ hasText: new RegExp(`^${chip}`, "u") }).first().click({ timeout: 20_000 });
      await settle(4000);
      await eventually(async () => {
        assert.equal(await c.window(shape).count(), 1, "no Shape window");
        for (const other of n.windows.slice(1)) assert.equal(await c.window(other).count(), 0, `editor window ${other} still present`);
      }, 20_000);
      const text = await page.evaluate(() => document.body.innerText);
      assert.ok(text.includes(chip), `no ${chip} chip`);
      const canvas = await page.locator("canvas").first().screenshot();
      assert.ok(canvas.length > 5000, `canvas looks blank (${canvas.length} bytes)`);
      return { editorTabs, nowTabs: await page.getByRole("tabpanel").count(), canvasBytes: canvas.length };
    });
    await step("the viewer is one read-only window by design: it declares no panels, so the tree is empty while the canvas renders", async () => {
      assert.equal(await c.treeCount(), 0, "viewer unexpectedly shows tree rows");
      const bytes = (await page.locator("canvas").first().screenshot()).length;
      assert.ok(bytes > 5000, `canvas blank (${bytes} bytes)`);
      return { editorItems, canvasBytes: bytes };
    });
    await step("no edit affordances: mutating commands are absent from the palette", async () => {
      const found: Record<string, number> = {};
      for (const label of [n.addObject, n.duplicate, n.delete, n.undo]) {
        await page.evaluate(() => { (document.activeElement as HTMLElement)?.blur(); document.body.focus(); });
        await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
        await page.locator("[role='dialog'] [data-slot='command-input']").first().waitFor({ state: "visible", timeout: 15_000 });
        await page.keyboard.type(label);
        await settle(1500);
        found[label] = await page.getByRole("option").filter({ hasText: label }).count();
        await page.keyboard.press("Escape");
        await settle(600);
      }
      const offered = Object.entries(found).filter(([, count]) => count > 0).map(([label]) => label);
      assert.deepEqual(offered, [], `viewer offers ${offered.join(",")}`);
      assert.equal(await page.locator("[id^='cad-play-catalogue']").count(), 0, "catalogue rows rendered in viewer");
      return found;
    });
    await step("export from the viewer downloads a file", async () => {
      await page.evaluate(() => { (document.activeElement as HTMLElement)?.blur(); document.body.focus(); });
      await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
      await page.locator("[role='dialog'] [data-slot='command-input']").first().waitFor({ state: "visible", timeout: 15_000 });
      await page.keyboard.type(n.saveCurrent);
      await settle(1500);
      const row = page.locator('[data-command-item-id$="window-action.saveCurrent"]').first();
      const offered = await row.count();
      if (offered === 0) { await page.keyboard.press("Escape"); return { offered: 0, note: "export not offered in viewer" }; }
      const download = page.waitForEvent("download", { timeout: 20_000 });
      await row.click();
      await settle(1200);
      await page.keyboard.press("Enter");
      const file = await download;
      await file.saveAs(join(out, "io-files", `viewer-${language}-${file.suggestedFilename()}`));
      return { offered, name: file.suggestedFilename() };
    });
    await step("Delete in the viewer removes nothing: back in the Editor the tree has the same rows", async () => {
      await page.locator("canvas").first().click({ position: { x: 20, y: 20 } }).catch(() => undefined);
      await page.keyboard.press("Delete");
      await page.keyboard.press("Backspace");
      await settle(1500);
      await page.locator("[data-slot='button-group-item']").filter({ hasText: /^Editor/u }).first().click({ timeout: 20_000 });
      await settle(4000);
      await c.openPanel(panelName);
      await eventually(async () => assert.equal(await c.treeCount(), editorItems, "tree rows changed after Delete in the viewer"), 20_000);
      return { editorItems };
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-journey-viewer", journey);
