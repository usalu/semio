/** 🌬️ Verifies authored DIN wind evidence and its hosted EN/DE result trace. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "playwright";
import { openNormRoutePageV1, fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, normRouteRootV1, openReadyNormShellV1, selectNormRoutesV1, waitForExampleCommit } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const standard = join(normRouteRootV1(), "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any");
const trace = JSON.parse(readFileSync(join(standard, "🧭️spec-trace/🔣️.json"), "utf8"));
const cases = [
  { locale: "en", properties: "Properties", catalogue: "Catalogue", inspection: "Inspection", section: "Energy generation and allocation", save: "Save wind production evidence", yes: "yes", clear: "remove", open: "open", annual: "Annual wind generation", month: "Wind generation, month ", decimal: "." },
  { locale: "de", properties: "Eigenschaften", catalogue: "Katalog", inspection: "Inspektion", section: "Energieerzeugung und Anrechnung", save: "Windstromnachweis speichern", yes: "ja", clear: "entfernen", open: "offen", annual: "Jährlicher Windstromertrag", month: "Windstromertrag, Monat ", decimal: "," },
] as const;
const days = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const reference = "Wind study W-17";

test("wind acceptance follows both authored controls and DE-36 trace", () => {
  const draft = readFileSync(join(standard, "✏️editor/wind-production-draft.rs"), "utf8");
  const calculation = readFileSync(join(standard, "🧬️schema/💡️inferences/⚖️checks/💨️wind-production/🦀️.rs"), "utf8");
  for (const item of cases) expect(draft).toContain(item.save);
  expect(trace.sections.find((section: { id: string }) => section.id === "generation")?.specIds).toContain("DE-36-WIND-PRODUCTION");
  expect(trace.items.find((item: { id: string }) => item.id === "DE-36-WIND-PRODUCTION")?.realisation).toEqual({ kind: "check", checks: ["din18599.9.wind.annual", "din18599.9.wind.month."] });
  expect(calculation).toContain("lower_survival - upper_survival");
  expect(days.reduce((sum, day) => sum + day * 24, 0)).toBe(8760);
});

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

for (const item of cases) served("DIN wind evidence saves, reports twelve months and clears in " + item.locale, async () => {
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
    const panel = (name: string) => shell.getByText(name, { exact: true }).filter({ visible: true }).first();
    const selector = '[data-ui-node-key="din18599-wind-production"]';
    const draft = shell.locator(selector).getByRole("textbox");
    if (!await draft.isVisible()) await panel(item.properties).click({ timeout: policy.actionWaitMs });
    await draft.waitFor({ timeout: policy.actionWaitMs });
    const empty = await draft.inputValue();
    const values = [item.yes, "10", item.locale === "de" ? "0,14" : "0.14", "1", reference, "Power curve W-17", ...Array(12).fill("5")];
    const entered = empty.split("\n").map((line, index) => line.split("=")[0] + "= " + values[index]).join("\n") + "\n3 | 1\n" + item.open + " | 1";
    await fillNormDraft(draft, entered);
    const beforeSave = await sequence(page);
    await shell.getByRole("button", { name: item.save, exact: true }).click({ timeout: policy.actionWaitMs });
    const saved = await settled(page, beforeSave, "setField");
    expect(saved.kind).toBe("applied"); expect(saved.commit?.operation).toMatch(/^[1-9][0-9]*$/u); expect(saved.commit?.revision).toMatch(/^[0-9]+$/u);

    await panel(item.catalogue).click({ timeout: policy.actionWaitMs });
    const heading = shell.locator('[data-slot="tree-section-row"]').filter({ hasText: item.section }).first();
    await heading.waitFor({ timeout: policy.actionWaitMs });
    const prefix = "norm-catalogue.table-spec-trace-generation.DE-36-WIND-PRODUCTION";
    const clause = shell.locator('[role="treeitem"][id$=' + JSON.stringify(prefix) + ']');
    if (!await clause.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
    await clause.waitFor({ timeout: policy.actionWaitMs });
    if (await clause.getAttribute("aria-expanded") === "false") await clause.press("Enter", { timeout: policy.actionWaitMs });
    const inspect = async (title: string, id: string, value: number) => {
      const row = shell.locator('[role="treeitem"][id*=' + JSON.stringify(prefix + ".result-") + ']').filter({ has: page.locator('[data-slot="tree-label"]').filter({ hasText: new RegExp(title + "(?![0-9])") }) }).first();
      await row.waitFor({ timeout: policy.actionWaitMs });
      const before = await sequence(page); await row.click({ timeout: policy.actionWaitMs });
      expect((await settled(page, before, "setSelectedCheckId")).kind).toBe("applied");
      const checkId = shell.locator('[role="treeitem"][id$="/norm-inspection.check.id"]');
      if (!await checkId.isVisible()) await panel(item.inspection).click({ timeout: policy.actionWaitMs });
      await checkId.getByText(id, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      const formatted = value.toFixed(3).replace(".", item.decimal) + " kWh";
      await shell.locator('[role="treeitem"][id$="/norm-inspection.check.computed"]').getByText(formatted, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      await panel(item.catalogue).click({ timeout: policy.actionWaitMs });
    };
    await inspect(item.annual, "din18599.9.wind.annual", 8760);
    for (let index = 0; index < 12; index += 1) {
      expect(days[index]).toBeGreaterThan(0);
      await inspect(item.month + (index + 1), "din18599.9.wind.month." + String(index + 1).padStart(2, "0"), days[index] * 24);
    }

    await panel(item.properties).click({ timeout: policy.actionWaitMs });
    await draft.waitFor({ timeout: policy.actionWaitMs });
    expect(await draft.inputValue()).toContain(reference);
    await fillNormDraft(draft, item.clear);
    const beforeClear = await sequence(page);
    await shell.getByRole("button", { name: item.save, exact: true }).click({ timeout: policy.actionWaitMs });
    const cleared = await settled(page, beforeClear, "setField");
    expect(cleared.kind).toBe("applied"); expect(cleared.commit?.revision).toMatch(/^[0-9]+$/u); expect(cleared.commit?.revision).not.toBe(saved.commit?.revision);
    const reset = await page.waitForFunction(({ selector, value }) => document.querySelector<HTMLTextAreaElement>(selector + " textarea")?.value === value, { selector, value: empty }, { timeout: policy.actionWaitMs });
    await reset.dispose();
  } finally { await browser.close(); }
}, policy.shellWaitMs + 40 * policy.actionWaitMs);
