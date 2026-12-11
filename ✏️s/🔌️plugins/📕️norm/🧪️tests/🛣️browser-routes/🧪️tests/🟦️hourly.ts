/** 🗓️ Exercises a full-year hourly evidence import through the served DIN EN 16798 editor. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "playwright";
import { normRouteBaseUrlV1, normRouteChromiumV1, normRouteRootV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const fixture = JSON.parse(readFileSync(join(normRouteRootV1(),
  "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🧫️hourly-comfort/🔣️.json"), "utf8")) as {
    sample: Readonly<Record<string, number>>;
    evidence: Readonly<Record<string, string | number | boolean>>;
    cases: readonly { id: string; hours: number; accepted: boolean }[];
  };
const complete = fixture.cases.find(entry => entry.id === "complete")!;
const missingHour = fixture.cases.find(entry => entry.id === "missing-hour")!;
const payload = (hours: number) => JSON.stringify({
  ...fixture.evidence,
  samples: Array.from({ length: hours }, () => fixture.sample),
}, null, 2);

test("the DIN hourly browser fixture crosses the text-action chunk boundary", () => {
  expect(complete).toMatchObject({ hours: 8760, accepted: true });
  expect(missingHour).toMatchObject({ hours: 8759, accepted: false });
  expect(Buffer.byteLength(payload(complete.hours), "utf8")).toBeGreaterThan(65_536);
});

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din16798");
const served = origin === undefined || !selected ? test.skip : test;
const labels = [
  ["en", "Artifact", "Properties", "Hourly comfort evidence JSON", "Import hourly evidence", "Remove hourly evidence", "No hourly evidence", "Hourly samples: 8760"],
  ["de", "Artefakt", "Eigenschaften", "JSON für den Stundennachweis zum Raumklima", "Stundennachweis importieren", "Stundennachweis entfernen", "Kein Stundennachweis", "Stundenwerte: 8760"],
] as const;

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

for (const [locale, artifact, properties, draftLabel, importLabel, removeLabel, empty, completeLabel] of labels) {
  served(`the DIN already-authored room imports and removes hourly evidence in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await browser.newPage({ locale, viewport: { width: 1440, height: 1000 } });
      const shell = await selectedEntityProperties(page, artifact, properties, importLabel);
      const importButton = shell.getByRole("button", { name: importLabel, exact: true });

      const path = "zones[id=zone-office].hourlyComfort";
      const editorId = `norm-hourly-evidence.${path}`;
      const draft = shell.locator(`textarea[id=${JSON.stringify(editorId + ".editor")}], textarea[id=${JSON.stringify(editorId + ".textbox")}]`);
      await draft.waitFor({ timeout: policy.actionWaitMs });
      expect(await draft.getAttribute("aria-label")).toBe(draftLabel);
      await shell.getByText(empty).waitFor({ timeout: policy.actionWaitMs });
      const enterDraft = async (json: string) => {
        if ((await draft.getAttribute("id"))?.endsWith(".textbox")) {
          await draft.focus();
          await draft.press("ControlOrMeta+A");
          await draft.evaluate((element, value) => {
            const clipboardData = new DataTransfer();
            clipboardData.setData("text/plain", value);
            element.dispatchEvent(new ClipboardEvent("paste", { bubbles: true, cancelable: true, clipboardData }));
          }, json);
        } else {
          await draft.fill(json, { timeout: policy.actionWaitMs });
          await draft.press("Tab");
        }
      };

      await enterDraft(payload(missingHour.hours));
      await importButton.click({ timeout: policy.actionWaitMs });
      await shell.getByRole("alert").filter({ visible: true }).first().waitFor({ timeout: policy.actionWaitMs });
      await shell.getByText(empty).waitFor({ timeout: policy.actionWaitMs });

      await enterDraft(payload(complete.hours));
      await importButton.click({ timeout: policy.actionWaitMs });
      await shell.getByText(completeLabel).waitFor({ timeout: policy.actionWaitMs });
      expect(await shell.locator('[data-ui-node-key*=".hourlyComfort.samples"]').count()).toBe(0);
      await shell.getByText(removeLabel, { exact: true }).click({ timeout: policy.actionWaitMs });
      await shell.getByText(empty).waitFor({ timeout: policy.actionWaitMs });
    } finally {
      await browser.close();
    }
  }, policy.shellWaitMs + 12 * policy.actionWaitMs);
}

const localLabels = [
  ["en", "Artifact", "Properties", "Add local comfort evidence", "Remove local comfort evidence", "Clear measurement", "Floor surface temperature"],
  ["de", "Artefakt", "Eigenschaften", "Nachweis der lokalen Behaglichkeit hinzufügen", "Nachweis der lokalen Behaglichkeit entfernen", "Messwert löschen", "Fußbodenoberflächentemperatur"],
] as const;

for (const [locale, artifact, properties, addLabel, removeLabel, clearLabel, floorLabel] of localLabels) {
  served(`the DIN already-authored room edits and clears local comfort evidence in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await browser.newPage({ locale, viewport: { width: 1440, height: 1000 } });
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
      const page = await browser.newPage({ locale, viewport: { width: 1440, height: 1000 } });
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
