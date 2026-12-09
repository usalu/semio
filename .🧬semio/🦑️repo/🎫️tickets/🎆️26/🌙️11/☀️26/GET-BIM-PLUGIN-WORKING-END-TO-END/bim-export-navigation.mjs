import assert from "node:assert/strict";

export async function openBcfExportV1(page) {
  const issues = page.getByRole("tab", {name:"Issues",exact:true}).first();
  if (!(await issues.isVisible())) await page.getByText("Inspection", {exact:true}).first().click({timeout:20000});
  await issues.click({timeout:30000});
}

export async function openPdfExportV1(page, clickCommandRow) {
  const row=page.locator('[id^="command."][id$=".exportSheets"]:visible').first();
  if (!(await row.isVisible())) {
    const category=page.locator('[id="command.category.transfer"]').first();
    if (!(await category.isVisible())) await page.locator('[id="framework.category.command"]').first().click({timeout:20000});
    await category.waitFor({state:"visible",timeout:30000});
    await category.click({timeout:20000});
  }
  assert.equal(await clickCommandRow(page,"exportSheets"),"ok","Could not invoke exportSheets");
}

export function checkViewerAfterExportV1(format) { return !format; }
