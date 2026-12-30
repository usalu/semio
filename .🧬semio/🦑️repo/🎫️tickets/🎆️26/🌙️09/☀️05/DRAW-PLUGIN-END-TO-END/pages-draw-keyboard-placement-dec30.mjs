/** ⌨️ Checks that the focused Draw surface places text only after a real keyboard cursor release. */
import assert from "node:assert/strict";

export async function assertDrawKeyboardPlacement(page, placementKey) {
  const surface = page.locator('[data-surface-role="editor"] [data-drawing-surface]:visible').first();
  const cursor = surface.locator("[data-canvas-keyboard-cursor]");
  const buffer = surface.locator("[data-text-ahead-frame]");
  const editor = surface.locator("[data-canvas-text-overlay]");
  await surface.focus();
  await page.keyboard.press("t");
  await page.locator('[data-surface-role="editor"] [data-drawing-surface][data-canvas-keyboard-utility="text"]:visible').first()
    .waitFor({ state: "visible", timeout: 30000 });
  await surface.focus();
  assert.equal(await cursor.isVisible(), false, "the text cursor must start unset");

  for (const key of ["Enter", "Space"]) {
    await page.keyboard.press(key);
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    assert.equal(await surface.evaluate(element => document.activeElement === element), true, `${key} moved focus before text placement`);
    assert.equal(await buffer.isVisible(), false, `${key} opened type-ahead without a cursor`);
    assert.equal(await editor.count(), 0, `${key} opened a text editor without a cursor`);
  }

  await page.keyboard.press("ArrowRight");
  await cursor.waitFor({ state: "visible", timeout: 30000 });
  await page.keyboard.press(placementKey);
  if (placementKey === "Space") {
    assert.equal(await editor.count(), 0, "the first Space released text before the second press");
    await page.keyboard.press("Space");
  }
  await editor.waitFor({ state: "visible", timeout: 30000 });
  await page.waitForFunction(() => document.activeElement?.hasAttribute("data-canvas-text-overlay"), undefined, { timeout: 30000 });
  const text = "Draw keyboard placement";
  await page.keyboard.type(text);
  assert.equal(await editor.inputValue(), text, "the placed text editor did not receive keyboard input");
  await editor.press("ControlOrMeta+Enter");
  await editor.waitFor({ state: "detached", timeout: 30000 });
}
