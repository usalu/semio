/** 🗓️ Exercises the local comfort and inspection evidence of the served DIN EN 16798 editor. */
import { expect, test } from "bun:test";
import type { Page } from "playwright";
import { normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din16798");
const served = origin === undefined || !selected ? test.skip : test;

async function selectedEntityProperties(page: Page, artifact: string, properties: string, firstControl: string, entityName = "Open office") {
  await page.goto(new URL("#din16798", origin!).href, { waitUntil: "commit" });
  const shell = page.locator('[data-shell-id="din16798"][data-shell-ready]');
  await shell.waitFor({ timeout: policy.shellWaitMs });
  const skip = shell.locator('[id="ui.introduction.skip"]');
  if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });

  const entity = shell.getByText(entityName, { exact: true }).filter({ visible: true }).first();
  if (!await entity.isVisible()) {
    await shell.getByText(artifact, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
  }
  await entity.click({ timeout: policy.actionWaitMs });
  if (!await shell.getByText(firstControl, { exact: true }).filter({ visible: true }).first().isVisible()) {
    await shell.getByText(properties, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
  }
  return shell;
}

const localLabels = [
  ["en", "Artifact", "Properties", "Add local comfort evidence", "Remove local comfort evidence", "Clear measurement", "Floor surface temperature"],
  ["de", "Artefakt", "Eigenschaften", "Nachweis der lokalen Behaglichkeit hinzufügen", "Nachweis der lokalen Behaglichkeit entfernen", "Messwert löschen", "Fußbodenoberflächentemperatur"],
] as const;

for (const [locale, artifact, properties, addLabel, removeLabel, clearLabel, floorLabel] of localLabels) {
  served(`the DIN already-authored room edits and clears local comfort evidence in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      const shell = await selectedEntityProperties(page, artifact, properties, addLabel);
      const add = shell.getByText(addLabel, { exact: true });
      const remove = shell.getByText(removeLabel, { exact: true });
      const floorId = "norm-inputs.zones[id=zone-office].localThermalComfort.floorSurfaceTemperatureC";
      const field = shell.locator(`[data-ui-node-key$=${JSON.stringify(floorId)}]`);
      await add.click({ timeout: policy.actionWaitMs });
      await remove.waitFor({ timeout: policy.actionWaitMs });
      const floor = field.locator("input");
      await floor.waitFor({ timeout: policy.actionWaitMs });
      expect(await floor.getAttribute("aria-label")).toContain(floorLabel);
      expect(await floor.inputValue()).toBe("");
      await floor.fill("19", { timeout: policy.actionWaitMs });
      await floor.press("Tab");
      const clear = shell.locator(`[data-ui-node-key$=${JSON.stringify(floorId + ".clear")}]`).getByText(clearLabel, { exact: true });
      await clear.waitFor({ timeout: policy.actionWaitMs });
      expect(Number((await floor.inputValue()).replace(",", "."))).toBe(19);
      await clear.click({ timeout: policy.actionWaitMs });
      await clear.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
      expect(await floor.inputValue()).toBe("");
      await remove.click({ timeout: policy.actionWaitMs });
      await add.waitFor({ timeout: policy.actionWaitMs });
      await floor.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
    } finally {
      await browser.close();
    }
  }, policy.shellWaitMs + 12 * policy.actionWaitMs);
}

const inspectionLabels = [
  ["en", "Artifact", "Properties", "Add inspection evidence", "Remove inspection evidence", "Inspection report"],
  ["de", "Artefakt", "Eigenschaften", "Inspektionsnachweise hinzufügen", "Inspektionsnachweise entfernen", "Inspektionsbericht"],
] as const;

for (const [locale, artifact, properties, addLabel, removeLabel, reportLabel] of inspectionLabels) {
  served(`the DIN ventilation system records and removes inspection documentation in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      const shell = await selectedEntityProperties(page, artifact, properties, addLabel, "Central AHU");
      const add = shell.getByText(addLabel, { exact: true });
      const remove = shell.getByText(removeLabel, { exact: true });
      await add.click({ timeout: policy.actionWaitMs });
      await remove.waitFor({ timeout: policy.actionWaitMs });
      const path = "norm-inputs.ventSystems[id=vent-central].inspectionEvidence.inspectionReport";
      const field = shell.locator(`[data-ui-node-key$=${JSON.stringify(path)}]`).locator("input");
      await field.waitFor({ timeout: policy.actionWaitMs });
      expect(await field.getAttribute("aria-label")).toContain(reportLabel);
      await field.fill("Report I-6", { timeout: policy.actionWaitMs });
      await field.press("Tab");
      expect(await field.inputValue()).toBe("Report I-6");
      await remove.click({ timeout: policy.actionWaitMs });
      await add.waitFor({ timeout: policy.actionWaitMs });
      await field.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
    } finally {
      await browser.close();
    }
  }, policy.shellWaitMs + 12 * policy.actionWaitMs);
}
