import assert from "node:assert/strict";
import type { Locator, Page } from "playwright";

/** ⌨️ Exercises the addressed pair's actual select using its keyboard and selected option. */
export async function chooseAdjacencyByKeyboardV1(page: Page, pairWindow: Locator, pair: string, current: string, next: string, options: readonly string[]): Promise<void> {
  const select = pairWindow.getByRole("combobox", { name: `${pair} [${current}]`, exact: true });
  await select.focus();
  const open = async () => {
    await select.press("Enter");
    const id = await select.getAttribute("aria-controls");
    assert.ok(id, "The adjacency select has no controlled listbox.");
    const listbox = page.locator(`[id=${JSON.stringify(id)}]`);
    await listbox.waitFor({ timeout: 15_000 });
    await listbox.and(page.locator(":focus")).waitFor({ timeout: 15_000 });
    assert.deepEqual(await listbox.getByRole("option").allTextContents(), options);
    return listbox;
  };
  let listbox = await open();
  await listbox.press("ArrowDown");
  await listbox.press("Escape");
  await listbox.waitFor({ state: "hidden", timeout: 15_000 });
  await select.and(page.locator(":focus")).waitFor({ timeout: 15_000 });
  listbox = await open();
  const index = options.indexOf(next);
  assert.ok(index >= 0, "The requested adjacency option is absent.");
  await listbox.press("Home");
  for (let at = 0; at < index; at++) await listbox.press("ArrowDown");
  const option = listbox.getByRole("option", { name: next, exact: true });
  const optionId = await option.getAttribute("id");
  assert.ok(optionId, "The active adjacency option has no identity.");
  await listbox.and(page.locator(`[aria-activedescendant=${JSON.stringify(optionId)}]`)).waitFor({ timeout: 15_000 });
  await listbox.press("Enter");
  await pairWindow.getByText(`${pair} [${next}]`, { exact: true }).waitFor({ timeout: 15_000 });
}
