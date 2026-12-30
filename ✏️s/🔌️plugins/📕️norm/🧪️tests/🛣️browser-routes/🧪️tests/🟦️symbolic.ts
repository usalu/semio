/** 📐️ Exercises ISO 16757 symbolic geometry authoring and the hosted report. */
import { expect, test } from "bun:test";
import { fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "iso16757");
const served = origin === undefined || !selected ? test.skip : test;
const selector = 'textarea[id="iso16757-symbolic.geom-valve-50.editor"], textarea[id="iso16757-symbolic.geom-valve-50.textbox"]';

for (const [locale, save, resultTitle, explanation] of [
  ["en", "Save symbolic geometry", "Symbolic geometry on the XY plane", "Planarity requires static primitives"],
  ["de", "Symbolgeometrie speichern", "Symbolgeometrie in der XY-Ebene", "Für die Ebenheit sind statische Primitive"],
] as const) {
  served(`the ISO 16757 geometry draft saves, reports and clears a symbol in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      await page.goto(new URL("#iso16757", origin!).href, { waitUntil: "commit" });
      const shell = page.locator('[data-shell-id="iso16757"][data-shell-ready]');
      await shell.waitFor({ timeout: policy.shellWaitMs });
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
      const mode = page.locator('[data-layered-pane="iso16757"] [id="playground.navbar.modes.product"]');
      await mode.click({ timeout: policy.actionWaitMs });
      await mode.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: policy.actionWaitMs });
      const draft = shell.locator(selector);
      await draft.waitFor({ timeout: policy.actionWaitMs });
      expect(JSON.parse(await draft.inputValue())).toBeNull();
      const symbol = { node: "primitive", kind: "box", parameters: { width: 1, height: 1, depth: 0 } };
      const saveButton = shell.getByRole("button", { name: save, exact: true });
      await fillNormDraft(draft, JSON.stringify(symbol));
      await saveButton.click({ timeout: policy.actionWaitMs });
      await page.waitForFunction(({ selector }) => {
        const value = document.querySelector<HTMLTextAreaElement>(selector)?.value;
        try { return value !== undefined && JSON.parse(value)?.node === "primitive"; } catch { return false; }
      }, { selector }, { timeout: policy.actionWaitMs });
      await shell.getByText(resultTitle, { exact: false }).filter({ visible: true }).first().waitFor({ timeout: policy.actionWaitMs });
      await shell.getByText(explanation, { exact: false }).filter({ visible: true }).first().waitFor({ timeout: policy.actionWaitMs });
      await fillNormDraft(draft, "null");
      await saveButton.click({ timeout: policy.actionWaitMs });
      await page.waitForFunction(({ selector }) => document.querySelector<HTMLTextAreaElement>(selector)?.value.trim() === "null", { selector }, { timeout: policy.actionWaitMs });
      await shell.getByText(resultTitle, { exact: false }).filter({ visible: true }).first().waitFor({ state: "hidden", timeout: policy.actionWaitMs });
    } finally { await browser.close(); }
  }, policy.shellWaitMs + 14 * policy.actionWaitMs);
}
