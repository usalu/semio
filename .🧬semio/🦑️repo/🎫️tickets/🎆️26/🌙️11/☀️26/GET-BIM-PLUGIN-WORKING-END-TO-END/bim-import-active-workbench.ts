import assert from "node:assert/strict";

type Locator = { waitFor(options: { state: "visible"; timeout: number }): Promise<void>; click(options: { timeout: number }): Promise<void> };
type Page = { locator(selector: string): { first(): Locator } };

/** 🧭 Exercises two ordinary editor tabs while the exact document transfer remains active. */
export async function activeImportWorkbenchV1(page: Page, taskId: string, budgetMs: number): Promise<void> {
  assert.ok(/^documentTransfer:[^\s]+$/u.test(taskId), "Expected an exact document transfer task");
  assert.ok(Number.isSafeInteger(budgetMs) && budgetMs > 0, "Expected a positive interaction budget");
  const deadline = Date.now() + budgetMs;
  const time = () => { const remaining = deadline - Date.now(); assert.ok(remaining > 0, "Workbench interaction exceeded its budget"); return remaining; };
  const task = `[data-semio-task-manager-task=${JSON.stringify(taskId)}]`;
  const active = () => page.locator(task + ' [role="progressbar"][aria-busy="true"]').first().waitFor({ state: "visible", timeout: time() });
  const switchTo = async (window: string) => {
    const tab = `[data-slot="mode-dock-tab"][data-window-id="bim-edit-${window}"] [role="tab"]`;
    await page.locator(tab).first().click({ timeout: time() });
    await page.locator(tab + '[aria-selected="true"]:focus').first().waitFor({ state: "visible", timeout: time() });
    await active();
  };
  await active();
  await switchTo("world");
  await switchTo("plan");
}
