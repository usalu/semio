import assert from "node:assert/strict";

const gridSurface = '[data-surface-id="window:sourcing-grid"][data-drawing-surface]';

/** 🧾️ Requires two distinct target IDs and the number of available choices. */
export function gridKeyboardVerified(evidence) {
  return Number.isSafeInteger(evidence?.targetCount) && evidence.targetCount > 1 &&
    [evidence.first, evidence.last].every(id => typeof id === "string" && id.trim().length > 0) &&
    evidence.first !== evidence.last;
}

/** ⌨️ Verifies both ends of a live Grid through ordinary keys and guest-confirmed picks. */
export async function exerciseGridKeyboard(page) {
  const grid = page.locator(gridSurface).filter({ visible: true });
  await grid.waitFor({ timeout: 10_000 });
  const state = await grid.evaluate(element => ({
    instances: JSON.parse(element.getAttribute("data-instances-json") ?? "[]"),
    selected: JSON.parse(element.getAttribute("data-guest-selection-json") ?? "{}").selectedIds ?? [],
  }));
  const targets = new Set();
  for (const instance of state.instances) {
    const id = instance.interactionId || instance.id;
    if (typeof id === "string" && id && !instance.disabled && !instance.provisional) targets.add(id);
  }
  const ids = [...targets];
  const evidence = { targetCount: ids.length, first: ids[0], last: ids.at(-1) };
  assert.ok(gridKeyboardVerified(evidence), "The Grid must present two independently selectable stock objects");
  await grid.focus();
  assert.ok(await grid.evaluate(element => element.ownerDocument.activeElement === element), "The Grid surface must own keyboard focus");
  const first = { key: "Home", activate: "Enter", id: evidence.first, ordinal: 1 };
  const last = { key: "End", activate: "Space", id: evidence.last, ordinal: evidence.targetCount };
  const beganAtFirst = state.selected.length === 1 && state.selected[0] === first.id;
  for (const choice of beganAtFirst ? [last, first] : [first, last]) {
    await grid.press(choice.key);
    await page.waitForFunction(({ gridSurface, ordinal, count }) => {
      const current = document.activeElement;
      if (!current?.matches(gridSurface)) return false;
      const status = current.querySelector('[data-slot="world-grid-focus"][role="status"][aria-live="polite"]')?.textContent;
      const match = /\(([0-9]+)\/([0-9]+)\)(?: — .+)?$/u.exec(status ?? "");
      return !!match && Number(match[1]) === ordinal && Number(match[2]) === count;
    }, { gridSurface, ordinal: choice.ordinal, count: evidence.targetCount }, { timeout: 5_000 });
    await grid.press(choice.activate);
    await page.waitForFunction(({ gridSurface, id }) => {
      const current = document.activeElement;
      if (!current?.matches(gridSurface)) return false;
      const selected = JSON.parse(current.getAttribute("data-guest-selection-json") ?? "{}").selectedIds;
      return Array.isArray(selected) && selected.length === 1 && selected[0] === id;
    }, { gridSurface, id: choice.id }, { timeout: 10_000 });
  }
  return evidence;
}
