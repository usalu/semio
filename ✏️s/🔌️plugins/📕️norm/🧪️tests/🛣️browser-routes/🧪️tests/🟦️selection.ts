/** 🎯️ Exercises bilingual ISO 16757 selection condition removal and undo in hosted Play. */
import { expect, test } from "bun:test";
import { fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, openReadyNormShellV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routes from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const served = origin && selectNormRoutesV1(routes.routes).some(route => route.id === "iso16757") ? test : test.skip;
const selector = 'textarea[id="iso16757-selection-condition.editor"], textarea[id="iso16757-selection-condition.textbox"]';

for (const [locale, text, title, add, remove] of [
  ["en", "ID = browser-condition\nProperty ID = prop-dn\nOperator = equal\nValue = 2.5", "Selection conditions", "Add condition", "Remove condition · prop-dn · equals 2.5"],
  ["de", "ID = browser-condition\nEigenschafts-ID = prop-dn\nOperator = gleich\nWert = 2.5", "Auswahlbedingungen", "Bedingung hinzufügen", "Bedingung entfernen · prop-dn · gleich 2.5"],
] as const) {
  served(`ISO 16757 removes and undoes a selection condition in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      const shell = await openReadyNormShellV1(page, origin!, "iso16757");
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
      const mode = page.locator('[data-layered-pane="iso16757"] [id="playground.navbar.modes.product"]');
      await mode.click({ timeout: policy.actionWaitMs });
      await mode.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: policy.actionWaitMs });
      const draft = shell.locator(selector);
      if (!await draft.isVisible()) await shell.getByText(locale === "en" ? "Property sheet" : "Merkmalsblatt", { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      await shell.getByText(title, { exact: true }).filter({ visible: true }).first().waitFor({ timeout: policy.actionWaitMs });
      await fillNormDraft(draft, text);
      await shell.getByRole("button", { name: add, exact: true }).click({ timeout: policy.actionWaitMs });
      const condition = shell.getByText(remove, { exact: true }).filter({ visible: true });
      await condition.waitFor({ timeout: policy.actionWaitMs });
      expect(await condition.count()).toBe(1);
      await condition.click({ timeout: policy.actionWaitMs });
      await condition.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
      await page.keyboard.press("ControlOrMeta+z");
      await condition.waitFor({ state: "visible", timeout: policy.actionWaitMs });
      expect(await condition.count()).toBe(1);
    } finally { await browser.close(); }
  }, policy.shellWaitMs + 12 * policy.actionWaitMs);
}
