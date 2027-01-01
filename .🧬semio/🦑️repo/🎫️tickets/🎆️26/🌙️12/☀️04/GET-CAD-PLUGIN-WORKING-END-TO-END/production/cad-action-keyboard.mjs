import assert from "node:assert/strict";

/** 🔎️ Reads visible option labels from the normal Search listbox, omitting the shortcut and detail columns. */
export function optionLabels(list) {
  return [...list.querySelectorAll('[role="option"]')]
    .filter(row => !row.closest('[hidden],[aria-hidden="true"]'))
    .map(row => row.firstElementChild?.textContent?.trim() ?? "");
}

/** 🧭️ Checks the Search positive control and refuses an exact catalogue action even with an ellipsis. */
export function searchPlacement(positive, negative, { ordinaryCommand, catalogueAction }) {
  const normalize = label => label.replace(/(?:…|\.{3})$/u, "").trim().toLowerCase();
  return positive.map(normalize).includes(normalize(ordinaryCommand))
    && !negative.map(normalize).includes(normalize(catalogueAction));
}

/** ⌨️ Exercises the Shape window's ordinary Search, then uses the Actions tree's real focus and activation path. */
export async function witnessActionKeyboard(s, contract) {
  const { ordinaryCommand, catalogueAction, startPrompt } = contract;
  const window = s.page.locator("#cad-play-shape");
  const search = window.locator('[data-slot="window-search-overlay"]');
  const searchToggle = search.locator('[data-slot="window-pane-chrome-toggle"]');
  const field = search.getByRole("combobox");
  const actionsOverlay = window.locator('[data-slot="window-engagement-overlay"]');
  const actions = actionsOverlay.locator('[data-slot="window-action-pane"]');
  const interaction = window.locator('[data-slot="window-interaction-line"]');
  const options = async query => {
    await field.fill(query, { timeout: 5000 });
    await s.page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => resolve())));
    const listId = await field.getAttribute("aria-controls");
    assert.ok(listId, "Shape Search did not expose its controlled suggestion list");
    const list = s.page.locator(`[role="listbox"][id=${JSON.stringify(listId)}]`);
    await list.waitFor({ state: "visible", timeout: 5000 });
    return list.evaluate(optionLabels);
  };
  if (!await field.isVisible()) await searchToggle.press("Enter");
  await field.press("Alt+ArrowDown");
  const positive = await options(ordinaryCommand);
  const negative = await options(catalogueAction);
  assert.ok(searchPlacement(positive, negative, contract),
    "Ordinary Search controls are incorrect: " + JSON.stringify({ positive, negative }));
  await searchToggle.press("Enter");
  await field.waitFor({ state: "hidden", timeout: 5000 });

  if (!await actions.isVisible()) await actionsOverlay.locator('[data-slot="window-pane-chrome-toggle"]').press("Enter");
  const filter = actions.getByRole("searchbox");
  await filter.fill(catalogueAction, { timeout: 5000 });
  const tree = actions.getByRole("tree");
  const leaf = tree.locator('[role="treeitem"][data-tree-row-kind="leaf"]')
    .filter({ has: s.page.getByTitle(catalogueAction, { exact: true }) });
  await leaf.waitFor({ state: "visible", timeout: 5000 });
  assert.notEqual(await leaf.getAttribute("aria-disabled"), "true");
  const before = await s.snap();
  await filter.press("ArrowDown");
  const visibleRows = tree.getByRole("treeitem");
  const limit = await visibleRows.count();
  for (let step = 0; step < limit; step++) {
    if (await leaf.evaluate(row => row === document.activeElement)) break;
    assert.equal(await tree.locator('[role="treeitem"]:focus').count(), 1, "ArrowDown lost focus outside the Actions tree");
    await s.page.keyboard.press("ArrowDown");
  }
  assert.ok(await leaf.evaluate(row => row === document.activeElement), "Keyboard navigation did not focus the catalogue action");
  await s.page.keyboard.press("Enter");
  await interaction.waitFor({ state: "visible", timeout: 10000 });
  const step = window.locator('[data-slot="window-tool-step-text"]').filter({ hasText: startPrompt });
  await step.waitFor({ state: "visible", timeout: 10000 });
  assert.equal((await step.innerText()).trim(), startPrompt);
  await search.waitFor({ state: "detached", timeout: 5000 });
  await s.page.keyboard.press("Escape");
  await interaction.waitFor({ state: "hidden", timeout: 10000 });
  await search.waitFor({ state: "visible", timeout: 5000 });
  assert.deepEqual(await s.snap(), before, "Cancelling the keyboard-started Line changed the document");
  console.log("Ordinary Search excluded Line, and the Actions tree started and cancelled Line by keyboard");
}
