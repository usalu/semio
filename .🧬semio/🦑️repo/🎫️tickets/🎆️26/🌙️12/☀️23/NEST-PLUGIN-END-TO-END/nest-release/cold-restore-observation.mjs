import assert from "node:assert/strict";

/** ♻️ Saves the current pallet and waits for the restored document to mount. */
export async function saveAndReloadPallet(page, { awaitReady, startupTimeout }) {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  await page.getByRole("menuitem", { name: "Save", exact: true }).click();
  await page.locator('[aria-label="Saved in this browser"], [title="Saved in this browser"]').first().waitFor({ state: "visible", timeout: startupTimeout });

  const response = await page.reload({ waitUntil: "domcontentloaded" });
  assert.ok(response?.ok(), "Cold reload did not return HTTP success");
  await page.getByRole("button", { name: "Mixed Carton Pallet, Rename", exact: true })
    .waitFor({ state: "visible", timeout: startupTimeout });
  await awaitReady();
}

/** 💾️ Saves a distinct volume target and verifies cold startup in the same browser origin. */
export async function inspectColdRestore(page, { awaitReady, startupTimeout }) {
  const part = page.getByText("Glassware carton", { exact: true }).first();
  const field = key => page.locator(`[data-ui-node-key="nest-nest3d-inspector.${key}.control"]`).first();
  const objective = field("objective");
  const target = field("targetVolume");
  const openInspection = async () => {
    if (!await objective.isVisible()) await page.getByRole("button", { name: "Inspection", exact: true }).click();
    await objective.waitFor({ state: "visible", timeout: startupTimeout });
  };
  const expected = "1234567.25";
  const objectiveLabel = "Subset sum (volume)";
  const renderedObjective = objective.filter({ hasText: objectiveLabel });
  const assertRestoredFields = async () => {
    await renderedObjective.waitFor({ state: "visible", timeout: startupTimeout });
    await page.waitForFunction(
      value => document.querySelector('[data-ui-node-key="nest-nest3d-inspector.targetVolume.control"]')?.value === value,
      expected, { timeout: startupTimeout },
    );
  };
  const consoleErrors = [];
  const recordError = message => {
    if (message.type() === "error") consoleErrors.push(message.text());
  };
  page.on("console", recordError);
  try {
    await openInspection();
    await objective.click();
    await page.getByRole("option", { name: objectiveLabel, exact: true }).click();
    await renderedObjective.waitFor({ state: "visible", timeout: startupTimeout });
    await target.fill(expected);
    await target.press("Tab");
    await assertRestoredFields();
    await saveAndReloadPallet(page, { awaitReady, startupTimeout });
    await part.waitFor({ state: "visible", timeout: startupTimeout });
    await openInspection();
    await assertRestoredFields();
    return { targetVolume: Number(await target.inputValue()), objective: await objective.innerText(), consoleErrors };
  } catch (error) {
    throw new Error(`Cold restore failed. Browser console errors: ${JSON.stringify(consoleErrors)}`, { cause: error });
  } finally {
    page.off("console", recordError);
  }
}
