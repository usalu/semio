/** ☀️ Verifies the published DIN V 18599 photovoltaic evidence workflow in each locale. */
import { expect, test } from "bun:test";
import type { Locator } from "playwright";
import { fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, selectNormRoutesV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din18599");
const served = origin === undefined || !selected ? test.skip : test;
const labels = [
  ["en", "Properties", "Checks", "Save PV evidence", "PV net production, month 1", "Module-plane irradiation", "PV production evidence", "The PV area is recorded without monthly module-plane evidence."],
  ["de", "Eigenschaften", "Nachweise", "PV-Nachweis speichern", "PV-Nettostromerzeugung, Monat 1", "Bestrahlung in Modulebene", "Nachweis der PV-Stromerzeugung", "Die PV-Fläche ist ohne monatlichen Nachweis in Modulebene erfasst."],
] as const;

async function revealCheck(list: Locator, row: Locator): Promise<void> {
  if (await row.isVisible()) return;
  await list.waitFor({ timeout: policy.actionWaitMs });
  await list.evaluate((section) => section.scrollIntoView({ block: "start" }));
  const total = Number(await list.getAttribute("data-tree-window-total"));
  for (let step = 0; step < total && !await row.isVisible(); step += 1) {
    const changed = await list.evaluate(async (section) => {
      let viewport = section.parentElement;
      while (viewport) {
        const { overflowY } = getComputedStyle(viewport);
        if (viewport.scrollHeight > viewport.clientHeight && (overflowY === "auto" || overflowY === "scroll")) break;
        viewport = viewport.parentElement;
      }
      if (!viewport) return false;
      const previous = viewport.scrollTop;
      viewport.scrollTop += Math.max(1, Math.floor(viewport.clientHeight / 2));
      await new Promise<void>((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      return viewport.scrollTop > previous;
    });
    if (!changed) break;
  }
  await row.waitFor({ timeout: policy.actionWaitMs });
}

for (const [locale, properties, checks, save, january, calculated, evidence, missing] of labels) {
  served(`the DIN V 18599 editor saves, reopens and clears monthly PV evidence in ${locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      await page.goto(new URL("#din18599", origin!).href, { waitUntil: "commit" });
      const shell = page.locator('[data-shell-id="din18599"][data-shell-ready]');
      await shell.waitFor({ timeout: policy.shellWaitMs });
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
      const button = shell.getByRole("button", { name: save, exact: true });
      const draft = shell.locator('textarea[id="din18599-pv-evidence.editor"], textarea[id="din18599-pv-evidence.textbox"]');
      const panel = (label: string) => shell.getByText(label, { exact: true }).filter({ visible: true }).first();
      const reportList = shell.locator('[data-tree-window-key="norm-checks.list"]').filter({ visible: true }).first();
      const reportRows = reportList.locator('[id^="norm-checks-check-"]:not([id*="."])');
      const yieldRow = reportRows.filter({ hasText: new RegExp(`${january}(?![0-9])`), visible: true }).first();
      const checkExplanation = async (text: string, row = yieldRow) => {
        await revealCheck(reportList, row);
        const rowId = await row.getAttribute("id");
        if (!rowId) throw new Error("The PV yield row has no identity");
        const detail = reportList.locator(`[id=${JSON.stringify(rowId + ".explanation")}]`);
        if (!await detail.isVisible()) await row.locator('[data-slot="tree-label"]').first().click({ timeout: policy.actionWaitMs });
        await detail.getByText(text, { exact: false }).waitFor({ timeout: policy.actionWaitMs });
      };
      if (!await draft.isVisible()) await panel(properties).click({ timeout: policy.actionWaitMs });
      await draft.waitFor({ timeout: policy.actionWaitMs });
      const monthNames = locale === "en" ? ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"] : ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
      const formatNumber = (value: number) => locale === "de" ? String(value).replace(".", ",") : String(value);
      const horizontal = [29, 44, 97, 189, 221, 241, 210, 180, 127, 77, 31, 17];
      const monthDays = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
      const irradiation = horizontal.map((watts, index) => formatNumber(watts * monthDays[index] * 24 / 1000));
      const initial = await draft.inputValue();
      for (const month of monthNames) expect(initial).toContain(month);
      const withValues = (peak: string, factor: string, months: string[], plane = "") => {
        const values = [peak, factor, ...months, plane];
        return initial.split("\n").map((line, index) => `${line.split("=")[0]}= ${values[index]}`).join("\n");
      };
      const selection = locale === "en" ? "crystalline/moderately ventilated" : "kristallin/mäßig belüftet";
      await fillNormDraft(draft, withValues("mono/2017/66", selection, Array(12).fill(""), "180/0"));
      await button.click({ timeout: policy.actionWaitMs });
      if (!await reportList.isVisible()) await panel(checks).click({ timeout: policy.actionWaitMs });
      await checkExplanation(calculated);

      if (!await draft.isVisible()) await panel(properties).click({ timeout: policy.actionWaitMs });
      await draft.waitFor({ timeout: policy.actionWaitMs });
      expect(await draft.inputValue()).toEqual(withValues(formatNumber(10.8108), formatNumber(0.75), irradiation));
      await fillNormDraft(draft, locale === "en" ? "remove" : "entfernen");
      await button.click({ timeout: policy.actionWaitMs });
      if (!await reportList.isVisible()) await panel(checks).click({ timeout: policy.actionWaitMs });
      await checkExplanation(missing, reportRows.filter({ hasText: evidence, visible: true }).first());
      if (!await draft.isVisible()) await panel(properties).click({ timeout: policy.actionWaitMs });
      await draft.waitFor({ timeout: policy.actionWaitMs });
      expect(await draft.inputValue()).toEqual(withValues("", "", Array(12).fill("")));
    } finally {
      await browser.close();
    }
  }, 2 * (policy.shellWaitMs + 4 * policy.actionWaitMs));
}
