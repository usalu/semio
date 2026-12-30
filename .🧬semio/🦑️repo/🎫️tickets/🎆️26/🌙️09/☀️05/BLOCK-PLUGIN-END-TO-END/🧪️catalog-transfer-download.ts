import type { Download, Locator, Page } from "playwright";

export async function exportCatalogFromTransfer(page: Page, command: Locator): Promise<Download> {
  await command.click({ timeout: 15_000 });
  const execute = page.getByRole("button", { name: "Execute", exact: true }).filter({ visible: true }).last();
  await execute.waitFor({ timeout: 15_000 });
  const select = page.locator("select:visible").filter({ has: page.locator('option[value="puzzle-catalog"]') });
  if (await select.count()) {
    await select.last().selectOption("puzzle-catalog");
  } else {
    await page.getByRole("combobox", { name: "Format", exact: true }).filter({ visible: true }).last().click({ timeout: 15_000 });
    await page.getByRole("option", { name: "Puzzle catalog", exact: true }).click({ timeout: 15_000 });
  }
  const download = page.waitForEvent("download", { timeout: 30_000 });
  await execute.click();
  return download;
}
