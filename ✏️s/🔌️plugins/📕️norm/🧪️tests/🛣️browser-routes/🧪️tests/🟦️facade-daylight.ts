/** ☀️ Exercises the documented DIN lighting evidence editors and trace in both locales. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "playwright";
import { encodeScopedIdentity } from "../../../../../../🧰️framework/🔨️modules/📡️replication/🧾️wire/🪪️scoped-identity/🟦️.ts";
import { openNormRoutePageV1, fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, normRouteRootV1, openReadyNormShellV1, selectNormRoutesV1, waitForExampleCommit } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const standard = join(normRouteRootV1(), "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any");
const example = readFileSync(join(standard, "🖼️assets/❄️cooled-office/🗣️.dsl.semio"), "utf8");
const trace = JSON.parse(readFileSync(join(standard, "🧭️spec-trace/🔣️.json"), "utf8"));
const english = { locale: "en", properties: "Properties", catalogue: "Catalogue", inspection: "Inspection", section: "Building services and energy use", clear: "remove" };
const german = { locale: "de", properties: "Eigenschaften", catalogue: "Katalog", inspection: "Inspektion", section: "Anlagentechnik und Energiebedarf", clear: "entfernen" };
const evidence = [
  {
    label: "façade daylight evidence", id: "facade-daylight", draft: "facade-daylight-draft.rs", traceId: "DE-34-FACADE-DAYLIGHT", reference: "Drawing A-17",
    controls: [
      { ...english, save: "Save façade daylight evidence", title: "Daylight-served area", result: "13.125 m²", values: ["6", "4.2", "2", "2.2", "0.8", "no"], fields: ["Room depth (m)", "Room width (m)", "Opening width (m)", "Lintel height (m)", "Work-plane height (m)", "Allow extended daylight depth", "Measurement reference"] },
      { ...german, save: "Fassaden-Tageslichtnachweis speichern", title: "Tageslichtversorgte Fläche", result: "13,125 m²", values: ["6", "4,2", "2", "2,2", "0,8", "nein"], fields: ["Raumtiefe (m)", "Raumbreite (m)", "Öffnungsbreite (m)", "Sturzhöhe (m)", "Höhe der Nutzebene (m)", "Erweiterte Tageslichttiefe zulassen", "Messnachweis"] },
    ],
  },
  {
    label: "artificial-light room geometry", id: "lighting-room-index", draft: "room-index-draft.rs", traceId: "DE-35-LIGHTING-ROOM-INDEX", reference: "Lighting plan L-02",
    controls: [
      { ...english, save: "Save artificial-light room geometry", title: "Geometric room index", result: "0.500", note: "permits the 0.6 reference", values: ["2", "2", "2.8", "0.8"], fields: ["Room length (m)", "Room width (m)", "Luminaire-plane height (m)", "Work-plane height (m)", "Measurement reference"] },
      { ...german, save: "Kunstlicht-Raumgeometrie speichern", title: "Geometrischer Raumindex", result: "0,500", note: "Bezugswert 0,6", values: ["2", "2", "2,8", "0,8"], fields: ["Raumlänge (m)", "Raumbreite (m)", "Höhe der Leuchtenebene (m)", "Höhe der Nutzebene (m)", "Messnachweis"] },
    ],
  },
];

for (const rule of evidence) {
  test(`${rule.label} acceptance uses authored controls, example and trace`, () => {
    const source = readFileSync(join(standard, "✏️editor", rule.draft), "utf8");
    for (const item of rule.controls) {
      expect(source).toContain(item.save);
      for (const label of item.fields) expect(source).toContain(label);
      expect(item.fields.length).toBe(item.values.length + 1);
    }
    expect(example).toContain("building-category=non-residential");
    expect(example).toContain("zone-living Living");
    expect(trace.sections.find((section: { id: string }) => section.id === "building-systems")?.specIds).toContain(rule.traceId);
    expect(trace.items.find((item: { id: string }) => item.id === rule.traceId)?.realisation).toEqual({ kind: "check", checks: [`din18599.4.${rule.id}.`] });
  });
}

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din18599");
const served = origin === undefined || !selected ? test.skip : test;
type Outcome = { kind: string; commit?: { operation: string; revision: string } };
type Ledger = { issued: number; recent: readonly { inputSeq: number; action: string; outcome?: Outcome }[] };
const sequence = (page: Page) => page.evaluate(() => (globalThis as typeof globalThis & { __semioInputLedger?: Ledger }).__semioInputLedger?.issued ?? 0);
async function settled(page: Page, after: number, action: string): Promise<Outcome> {
  const handle = await page.waitForFunction(({ after, action }) => (globalThis as typeof globalThis & { __semioInputLedger?: Ledger }).__semioInputLedger?.recent.find(entry => entry.inputSeq > after && entry.action === action && entry.outcome)?.outcome, { after, action }, { timeout: policy.actionWaitMs });
  try { return await handle.jsonValue(); } finally { await handle.dispose(); }
}

for (const rule of evidence) for (const item of rule.controls) {
  served(`the cooled office saves and clears ${rule.label} in ${item.locale}`, async () => {
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      const page = await openNormRoutePageV1(browser, { locale: item.locale, viewport: { width: 1440, height: 1000 } });
      const shell = await openReadyNormShellV1(page, origin!, "din18599");
      const skip = shell.locator('[id="ui.introduction.skip"]');
      if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
      const pickerSelector = '[data-layered-pane="din18599"] [id="playground.navbar.fixture"]';
      const picker = page.locator(pickerSelector);
      const previous = Number(await picker.getAttribute("data-example-commit-sequence") ?? 0);
      await picker.click({ timeout: policy.actionWaitMs });
      await page.getByRole("option").and(page.locator('[data-value="cooled-office"]')).click({ timeout: policy.actionWaitMs });
      await waitForExampleCommit(page, pickerSelector, "cooled-office", previous);
      await shell.locator('[role="tab"][id$="-norm-din18599-outliner"]').click({ timeout: policy.actionWaitMs });
      const zone = shell.locator(`[data-slot="tree-item-row"][id$=${JSON.stringify("/" + encodeScopedIdentity(["zones", "zone-living"]))}]`).filter({ visible: true });
      const beforeSelection = await sequence(page);
      await zone.click({ timeout: policy.actionWaitMs });
      expect((await settled(page, beforeSelection, "interactionSelect")).kind).toBe("applied");
      await shell.locator('[role="tab"][id$="-norm-din18599-properties"]').click({ timeout: policy.actionWaitMs });
      const selector = `[data-ui-node-key="din18599-${rule.id}/zone-living"]`;
      const draft = shell.locator(selector).getByRole("textbox");
      await draft.waitFor({ timeout: policy.actionWaitMs });
      const empty = item.fields.map(label => `${label} = `).join("\n");
      expect(await draft.inputValue()).toBe(empty);
      const values = [...item.values, JSON.stringify(rule.reference)];
      const canonical = item.fields.map((label, index) => `${label} = ${values[index]}`).join("\n");
      await fillNormDraft(draft, item.fields.map((label, index) => `${label}=${index === item.values.length ? rule.reference : values[index]}`).join("\n"));
      const beforeSave = await sequence(page);
      await shell.getByRole("button", { name: item.save, exact: true }).click({ timeout: policy.actionWaitMs });
      const saved = await settled(page, beforeSave, "setField");
      expect(saved.kind).toBe("applied");
      expect(saved.commit?.operation).toMatch(/^[1-9][0-9]*$/u);
      expect(saved.commit?.revision).toMatch(/^[0-9]+$/u);
      const canonicalHandle = await page.waitForFunction(({ selector, value }) => document.querySelector<HTMLTextAreaElement>(selector + " textarea")?.value === value, { selector, value: canonical }, { timeout: policy.actionWaitMs });
      await canonicalHandle.dispose();

      await shell.getByText(item.catalogue, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      const heading = shell.locator('[data-slot="tree-section-row"]').filter({ hasText: item.section }).first();
      await heading.waitFor({ timeout: policy.actionWaitMs });
      const resultPrefix = `norm-catalogue.table-spec-trace-building-systems.${rule.traceId}`;
      const clause = shell.locator(`[role="treeitem"][id$=${JSON.stringify(resultPrefix)}]`);
      if (!await clause.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
      await clause.waitFor({ timeout: policy.actionWaitMs });
      if (await clause.getAttribute("aria-expanded") === "false") await clause.press("Enter", { timeout: policy.actionWaitMs });
      const result = shell.locator(`[role="treeitem"][id*=${JSON.stringify(resultPrefix + ".result-")}]`).filter({ hasText: item.title }).first();
      await result.waitFor({ timeout: policy.actionWaitMs });
      const beforeResult = await sequence(page);
      await result.click({ timeout: policy.actionWaitMs });
      expect((await settled(page, beforeResult, "setSelectedCheckId")).kind).toBe("applied");
      const id = shell.locator('[role="treeitem"][id$="/norm-inspection.check.id"]');
      if (!await id.isVisible()) await shell.getByText(item.inspection, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      await id.getByText(`din18599.4.${rule.id}.zone-living`, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      await shell.locator('[role="treeitem"][id$="/norm-inspection.check.computed"]').getByText(item.result, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      const explanation = shell.locator('[role="treeitem"][id$="/norm-inspection.check.explanation"]');
      await explanation.getByText(rule.reference, { exact: false }).waitFor({ timeout: policy.actionWaitMs });
      if (item.note) await explanation.getByText(item.note, { exact: false }).waitFor({ timeout: policy.actionWaitMs });

      await shell.getByText(item.properties, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      await draft.waitFor({ timeout: policy.actionWaitMs });
      await fillNormDraft(draft, item.clear);
      const beforeClear = await sequence(page);
      await shell.getByRole("button", { name: item.save, exact: true }).click({ timeout: policy.actionWaitMs });
      const cleared = await settled(page, beforeClear, "setField");
      expect(cleared.kind).toBe("applied");
      expect(cleared.commit?.revision).toMatch(/^[0-9]+$/u);
      expect(cleared.commit?.revision).not.toBe(saved.commit?.revision);
      const clearHandle = await page.waitForFunction(({ selector, value }) => document.querySelector<HTMLTextAreaElement>(selector + " textarea")?.value === value, { selector, value: empty }, { timeout: policy.actionWaitMs });
      await clearHandle.dispose();
      await shell.getByText(item.catalogue, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs });
      await heading.waitFor({ timeout: policy.actionWaitMs });
      if (!await clause.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
      await clause.waitFor({ timeout: policy.actionWaitMs });
      if (await clause.getAttribute("aria-expanded") === "false") await clause.press("Enter", { timeout: policy.actionWaitMs });
      await result.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
    } finally { await browser.close(); }
  }, policy.shellWaitMs + 24 * policy.actionWaitMs);
}
