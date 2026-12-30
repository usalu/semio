/** 🌉️ Verifies the extended DIN V 18599 thermal-bridge evidence workflow in each locale. */
import { expect, test } from "bun:test";
import { fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din18599");
const served = origin === undefined || !selected ? test.skip : test;
const cases = [
  ["en", "Properties", "Save thermal-bridge evidence", "Category", "Coverage confirmed", "yes", "no", "unlisted", "remove", "0.22", "Catalogue", "Building, zones and climate", "Extended thermal-bridge correction"],
  ["de", "Eigenschaften", "Wärmebrückennachweis speichern", "Kategorie", "Abdeckung bestätigt", "ja", "nein", "nicht gelistet", "entfernen", "0,22", "Katalog", "Gebäude, Zonen und Klima", "Erweiterte Wärmebrückenkorrektur"],
] as const;
const draftSelector = 'textarea[id="din18599-thermal-bridge-evidence.editor"], textarea[id="din18599-thermal-bridge-evidence.textbox"]';

for (const [locale, properties, save, category, coverage, yes, no, unlisted, remove, actual, catalogue, section, resultTitle] of cases) {
  served(`the DIN V 18599 editor saves and clears the extended thermal-bridge correction in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      await page.goto(new URL("#din18599", origin!).href, { waitUntil: "commit" });
      const shell = page.locator('[data-shell-id="din18599"][data-shell-ready]');
      await shell.waitFor({ timeout: policy.shellWaitMs });
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
      const draft = shell.locator(draftSelector);
      if (!await draft.isVisible()) {
        await shell.getByText(properties, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      }
      await draft.waitFor({ timeout: policy.actionWaitMs });
      const initial = `${category} = \n${coverage} = ${no}`;
      expect(await draft.inputValue()).toBe(initial);
      const saveButton = shell.getByRole("button", { name: save, exact: true });
      const headers = `${category} = B\n${coverage} = ${yes}`;
      const canonical = `${headers}\nW1 | 12 | ${actual} | ${unlisted} | Detail W1`;
      const waitForDraft = (value: string) => page.waitForFunction(({ selector, value }) =>
        document.querySelector<HTMLTextAreaElement>(selector)?.value === value, { selector: draftSelector, value }, { timeout: policy.actionWaitMs });
      await fillNormDraft(draft, `${headers}\nW1|12|${actual}|${unlisted}|Detail W1`);
      await saveButton.click({ timeout: policy.actionWaitMs });
      await waitForDraft(canonical);

      const heading = shell.locator('[data-slot="tree-section-row"]').filter({ hasText: section }).first();
      if (!await heading.isVisible()) {
        await shell.getByText(catalogue, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      }
      const resultPrefix = "norm-catalogue.table-spec-trace-building-zone.DE-28-THERMAL-BRIDGES";
      const clause = shell.locator(`[role="treeitem"][id$=${JSON.stringify(resultPrefix)}]`);
      if (!await clause.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
      await clause.waitFor({ timeout: policy.actionWaitMs });
      if (await clause.getAttribute("aria-expanded") === "false") await clause.press("Enter", { timeout: policy.actionWaitMs });
      await shell.locator(`[role="treeitem"][id*=${JSON.stringify(resultPrefix + ".result-")}]`)
        .filter({ hasText: resultTitle }).waitFor({ timeout: policy.actionWaitMs });

      if (!await draft.isVisible()) {
        await shell.getByText(properties, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      }
      await fillNormDraft(draft, remove);
      await saveButton.click({ timeout: policy.actionWaitMs });
      await waitForDraft(initial);
    } finally {
      await browser.close();
    }
  }, policy.shellWaitMs + 16 * policy.actionWaitMs);
}
