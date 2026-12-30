/** 🔍️ Exercises Type 5 evidence entry on the hosted ISO 16757 property sheet. */
import { expect, test } from "bun:test";
import { fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "iso16757");
const served = origin === undefined || !selected ? test.skip : test;

for (const [locale, sheet, save, geometryLabel, variants, productEvidence] of [
  ["en", "Property sheet", "Save Type 5 evidence", "Geometry ID", "Variant evidence", "Product evidence"],
  ["de", "Merkmalsblatt", "Typ-5-Nachweis speichern", "Geometrie-ID", "Variantennachweise", "Produktnachweis"],
] as const) {
  served(`the ISO 16757 property sheet saves and clears Type 5 geometry in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      await page.goto(new URL("#iso16757", origin!).href, { waitUntil: "commit" });
      const shell = page.locator('[data-shell-id="iso16757"][data-shell-ready]');
      await shell.waitFor({ timeout: policy.shellWaitMs });
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
      const draft = shell.locator('textarea[id^="iso16757-type5."][id$=".editor"], textarea[id^="iso16757-type5."][id$=".textbox"]');
      if (!await draft.isVisible()) await shell.getByText(sheet, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      await draft.waitFor({ timeout: policy.actionWaitMs });
      const saveButton = shell.getByRole("button", { name: save, exact: true });
      const summary = shell.locator('[data-ui-node-key$=".product-section.type5"]');
      const replaceGeometry = (text: string, value: string) => text.split("\n").map(line => line.startsWith(geometryLabel + " =") ? `${geometryLabel} = ${value}` : line).join("\n");
      const geometry = "geom-valve-50";
      await fillNormDraft(draft, replaceGeometry(await draft.inputValue(), geometry));
      await saveButton.click({ timeout: policy.actionWaitMs });
      await summary.waitFor({ timeout: policy.actionWaitMs });
      expect(await summary.innerText()).toContain(geometry);
      const variant = shell.getByText("variant-50", { exact: true }).filter({ visible: true }).first();
      if (!await variant.isVisible()) await shell.getByText(variants, { exact: true }).click({ timeout: policy.actionWaitMs });
      await variant.click({ timeout: policy.actionWaitMs });
      const variantDraft = shell.locator('textarea[id^="iso16757-type5.variant-"][id$=".editor"], textarea[id^="iso16757-type5.variant-"][id$=".textbox"]');
      await variantDraft.waitFor({ timeout: policy.actionWaitMs });
      expect(await variantDraft.inputValue()).not.toContain(geometry);
      await shell.getByText(productEvidence, { exact: true }).click({ timeout: policy.actionWaitMs });
      const productDraft = shell.locator('textarea[id^="iso16757-type5.product-"][id$=".editor"], textarea[id^="iso16757-type5.product-"][id$=".textbox"]');
      await productDraft.waitFor({ timeout: policy.actionWaitMs });
      expect(await productDraft.inputValue()).toContain(geometry);
      await fillNormDraft(draft, replaceGeometry(await draft.inputValue(), ""));
      await saveButton.click({ timeout: policy.actionWaitMs });
      await summary.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
    } finally {
      await browser.close();
    }
  }, 2 * (policy.shellWaitMs + 7 * policy.actionWaitMs));
}
