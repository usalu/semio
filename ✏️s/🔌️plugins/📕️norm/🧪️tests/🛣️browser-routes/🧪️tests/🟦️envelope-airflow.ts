/** 🌬️ Tests envelope inputs and one documented steady airflow condition in EN and DE. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Locator, Page } from "playwright";
import { openNormRoutePageV1, fillNormDraft, normRouteBaseUrlV1, normRouteChromiumV1, normRouteRootV1, openReadyNormShellV1, selectNormRoutesV1, waitForExampleCommit } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

const standard = join(normRouteRootV1(), "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any");
const trace = JSON.parse(readFileSync(join(standard, "🧭️spec-trace/🔣️.json"), "utf8"));
const cases = [
  { locale: "en", properties: "Properties", checks: "Checks", catalogue: "Catalogue", inspection: "Inspection", section: "Ventilation systems and energy", pressureSave: "Save envelope pressure test", windSave: "Save site wind evidence", steadySave: "Save steady airflow condition", steadyReference: "Steady zone pressure", steadyTotal: "Total outdoor air inlet volume over one hour", leakageKind: "leakage", ventKind: "vent", clear: "remove", pressure: "Envelope leakage volume over one hour at 1 Pa", wind: "Exposure-corrected site wind speed", infiltration: "Infiltration calculation", status: "Unverified basis", decimal: "." },
  { locale: "de", properties: "Eigenschaften", checks: "Nachweise", catalogue: "Katalog", inspection: "Inspektion", section: "Lüftungsanlagen und Energie", pressureSave: "Druckprüfung speichern", windSave: "Standortwindnachweis speichern", steadySave: "Stationären Lüftungszustand speichern", steadyReference: "Stationärer Zonendruck", steadyTotal: "Gesamtes einströmendes Außenluftvolumen in einer Stunde", leakageKind: "Leckage", ventKind: "Lüftungsöffnung", clear: "entfernen", pressure: "Leckageluftvolumen der Gebäudehülle in einer Stunde bei 1 Pa", wind: "Expositionsbereinigte Standortwindgeschwindigkeit", infiltration: "Infiltrationsberechnung", status: "Ungeprüfte Grundlage", decimal: "," },
] as const;

test("airflow acceptance follows the authored controls and separate trace rows", () => {
  const draft = readFileSync(join(standard, "✏️editor/airflow-evidence-draft.rs"), "utf8");
  const steady = readFileSync(join(standard, "✏️editor/steady-pressure-draft.rs"), "utf8");
  for (const item of cases) {
    expect(draft).toContain(item.pressureSave);
    expect(draft).toContain(item.windSave);
    expect(steady).toContain(item.steadySave);
  }
  const section = trace.sections.find((row: { id: string }) => row.id === "ventilation-systems");
  for (const [id, check] of [["VE-31-ENVELOPE-PRESSURE", "din16798-7.envelope-pressure-leakage"], ["VE-32-SITE-WIND", "din16798-7.site-wind"], ["VE-33-STEADY-PRESSURE", "din16798-7.steady-pressure."]]) {
    expect(section?.specIds).toContain(id);
    expect(trace.items.find((row: { id: string }) => row.id === id)?.realisation).toEqual({ kind: "check", checks: [check] });
  }
  expect(200 / 50 ** 0.677).toBeCloseTo(14.152309012515785, 12);
  expect(4 * 0.6 * 1.1 / 0.8).toBeCloseTo(3.3, 12);
  expect(45 * 0.5 * 1.2 * 0.4 * 3.3 ** 2 + 72 / 1.2).toBeCloseTo(177.612, 12);
  expect(trace.items.find((row: { id: string }) => row.id === "VE-09")?.realisation.kind).toBe("not-modelled");
});

const origin = normRouteBaseUrlV1();
const selected = selectNormRoutesV1(routeCases.routes).some(route => route.id === "din16798");
const served = origin === undefined || !selected ? test.skip : test;
type Outcome = { kind: string; commit?: { operation: string; revision: string } };
type Ledger = { issued: number; recent: readonly { inputSeq: number; action: string; outcome?: Outcome }[] };
const sequence = (page: Page) => page.evaluate(() => (globalThis as typeof globalThis & { __semioInputLedger?: Ledger }).__semioInputLedger?.issued ?? 0);
async function settled(page: Page, after: number, action: string): Promise<Outcome> {
  const handle = await page.waitForFunction(({ after, action }) => (globalThis as typeof globalThis & { __semioInputLedger?: Ledger }).__semioInputLedger?.recent.find(entry => entry.inputSeq > after && entry.action === action && entry.outcome)?.outcome, { after, action }, { timeout: policy.actionWaitMs });
  try { return await handle.jsonValue(); } finally { await handle.dispose(); }
}
async function reveal(list: Locator, row: Locator): Promise<void> {
  if (await row.isVisible()) return;
  await list.waitFor({ timeout: policy.actionWaitMs });
  await list.evaluate(section => section.scrollIntoView({ block: "start" }));
  const total = Number(await list.getAttribute("data-tree-window-total"));
  for (let step = 0; step < total && !await row.isVisible(); step += 1) {
    const changed = await list.evaluate(async section => {
      let viewport = section.parentElement;
      while (viewport) {
        const { overflowY } = getComputedStyle(viewport);
        if (viewport.scrollHeight > viewport.clientHeight && (overflowY === "auto" || overflowY === "scroll")) break;
        viewport = viewport.parentElement;
      }
      if (!viewport) return false;
      const previous = viewport.scrollTop;
      viewport.scrollTop += Math.max(1, Math.floor(viewport.clientHeight / 2));
      await new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve())));
      return viewport.scrollTop > previous;
    });
    if (!changed) break;
  }
  await row.waitFor({ timeout: policy.actionWaitMs });
}

for (const item of cases) served("DIN envelope inputs and steady airflow round-trip independently in " + item.locale, async () => {
  const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
  try {
    const page = await openNormRoutePageV1(browser, { locale: item.locale, viewport: { width: 1440, height: 1000 } });
    const shell = await openReadyNormShellV1(page, origin!, "din16798");
    const skip = shell.locator('[id="ui.introduction.skip"]');
    if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
    const picker = '[data-layered-pane="din16798"] [id="playground.navbar.fixture"]';
    await waitForExampleCommit(page, picker, "compliant-office", 0);
    const panel = (name: string) => shell.getByText(name, { exact: true }).filter({ visible: true }).first();
    const pressureSelector = '[data-ui-node-key="din16798-envelope-pressure-test"]';
    const windSelector = '[data-ui-node-key="din16798-site-wind"]';
    const steadySelector = '[data-ui-node-key="din16798-steady-pressure"]';
    const pressure = shell.locator(pressureSelector).getByRole("textbox");
    const wind = shell.locator(windSelector).getByRole("textbox");
    const steady = shell.locator(steadySelector).getByRole("textbox");
    if (!await pressure.isVisible()) await panel(item.properties).click({ timeout: policy.actionWaitMs });
    await pressure.waitFor({ timeout: policy.actionWaitMs }); await wind.waitFor({ timeout: policy.actionWaitMs });
    const pressureEmpty = await pressure.inputValue(), windEmpty = await wind.inputValue();
    const num = (value: string) => value.replace(".", item.decimal);
    const fill = (initial: string, values: string[]) => initial.split("\n").map((line, index) => line.split("=")[0] + "= " + values[index]).join("\n");
    const pressureValue = fill(pressureEmpty, ["2", "100", "50", num("0.677"), "Test T-19"]);
    const windValue = fill(windEmpty, ["4", num("0.6"), num("1.1"), num("0.8"), "1", "Weather W-1", "Exposure E-2"]);
    const save = async (draft: Locator, value: string, label: string) => {
      await fillNormDraft(draft, value); const before = await sequence(page);
      await shell.getByRole("button", { name: label, exact: true }).click({ timeout: policy.actionWaitMs });
      const outcome = await settled(page, before, "setField");
      expect(outcome.kind).toBe("applied"); expect(outcome.commit?.operation).toMatch(/^[1-9][0-9]*$/u); expect(outcome.commit?.revision).toMatch(/^[0-9]+$/u);
      return outcome.commit!.revision;
    };
    const pressureRevision = await save(pressure, pressureValue, item.pressureSave);
    const windRevision = await save(wind, windValue, item.windSave);
    expect(windRevision).not.toBe(pressureRevision);

    await steady.waitFor({ timeout: policy.actionWaitMs });
    const [condition, path] = (await steady.inputValue()).split("\n\n");
    const zone = condition.split("\n")[0].split("=")[1].trim();
    expect(zone).toMatch(/\w/u);
    const steadyValue = [
      fill(condition, [zone, num("293.15"), num("1.2"), num("293.15"), num("293.15"), "72", "72", "Condition H-1", "Weather W-1"]),
      fill(path, ["windward", item.leakageKind, "0", num("0.4"), "45", "1", "Survey windward"]),
      fill(path, ["leeward", item.ventKind, "0", num("-0.4"), "45", "1", "Survey leeward"]),
    ].join("\n\n");
    const steadyRevision = await save(steady, steadyValue, item.steadySave);
    expect(steadyRevision).not.toBe(windRevision);

    await panel(item.catalogue).click({ timeout: policy.actionWaitMs });
    const heading = shell.locator('[data-slot="tree-section-row"]').filter({ hasText: item.section }).first();
    await heading.waitFor({ timeout: policy.actionWaitMs });
    const inspect = async (traceId: string, title: string, check: string, value?: string, status?: string) => {
      const prefix = "norm-catalogue.table-spec-trace-ventilation-systems." + traceId;
      const clause = shell.locator('[role="treeitem"][id$=' + JSON.stringify(prefix) + ']');
      if (!await clause.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
      await clause.waitFor({ timeout: policy.actionWaitMs });
      if (await clause.getAttribute("aria-expanded") === "false") await clause.press("Enter", { timeout: policy.actionWaitMs });
      const result = shell.locator('[role="treeitem"][id*=' + JSON.stringify(prefix + ".result-") + ']').filter({ hasText: title }).first();
      await result.waitFor({ timeout: policy.actionWaitMs }); const before = await sequence(page);
      await result.click({ timeout: policy.actionWaitMs }); expect((await settled(page, before, "setSelectedCheckId")).kind).toBe("applied");
      const id = shell.locator('[role="treeitem"][id$="/norm-inspection.check.id"]');
      if (!await id.isVisible()) await panel(item.inspection).click({ timeout: policy.actionWaitMs });
      await id.getByText(check, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      if (value) await shell.locator('[role="treeitem"][id$="/norm-inspection.check.computed"]').getByText(value, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      if (status) await shell.locator('[role="treeitem"][id$="/norm-inspection.check.status"]').getByText(status, { exact: true }).waitFor({ timeout: policy.actionWaitMs });
      await panel(item.catalogue).click({ timeout: policy.actionWaitMs });
    };
    await inspect("VE-31-ENVELOPE-PRESSURE", item.pressure, "din16798-7.envelope-pressure-leakage", "14" + item.decimal + "152 m³");
    await inspect("VE-32-SITE-WIND", item.wind, "din16798-7.site-wind", "3" + item.decimal + "300 m/s");
    await inspect("VE-33-STEADY-PRESSURE", item.steadyTotal, "din16798-7.steady-pressure.total-in", "177" + item.decimal + "612 m³");

    await panel(item.checks).click({ timeout: policy.actionWaitMs });
    const list = shell.locator('[data-tree-window-key="norm-checks.list"]').filter({ visible: true }).first();
    const row = list.locator('[role="treeitem"][id*="/norm-checks-check-"]').filter({ has: page.locator('[data-slot="tree-label"]').filter({ hasText: item.infiltration }) }).first();
    await reveal(list, row); const before = await sequence(page);
    await row.locator('[data-slot="tree-label"]').first().click({ timeout: policy.actionWaitMs });
    expect((await settled(page, before, "setSelectedCheckId")).kind).toBe("applied");
    const id = shell.locator('[role="treeitem"][id$="/norm-inspection.check.id"]');
    if (!await id.isVisible()) await panel(item.inspection).click({ timeout: policy.actionWaitMs });
    await id.getByText("din16798-7.infiltration", { exact: true }).waitFor({ timeout: policy.actionWaitMs });
    await shell.locator('[role="treeitem"][id$="/norm-inspection.check.status"]').getByText(item.status, { exact: true }).waitFor({ timeout: policy.actionWaitMs });

    await panel(item.properties).click({ timeout: policy.actionWaitMs });
    await pressure.waitFor({ timeout: policy.actionWaitMs }); await wind.waitFor({ timeout: policy.actionWaitMs });
    expect(await pressure.inputValue()).toContain("Test T-19"); expect(await wind.inputValue()).toContain("Exposure E-2");
    const pressureClear = await save(pressure, item.clear, item.pressureSave);
    expect(pressureClear).not.toBe(steadyRevision);
    expect(await wind.inputValue()).toContain("Exposure E-2");
    const windClear = await save(wind, item.clear, item.windSave);
    expect(windClear).not.toBe(pressureClear);
    expect(await steady.inputValue()).toContain("Condition H-1");
    await panel(item.catalogue).click({ timeout: policy.actionWaitMs });
    await inspect("VE-33-STEADY-PRESSURE", item.steadyReference, "din16798-7.steady-pressure.reference", undefined, item.status);
    await panel(item.properties).click({ timeout: policy.actionWaitMs });
    const steadyClear = await save(steady, item.clear, item.steadySave);
    expect(steadyClear).not.toBe(windClear);
    const clearedSteady = await page.waitForFunction(selector => {
      const field = document.querySelector<HTMLTextAreaElement>(selector + " textarea");
      return field !== null && !field.value.includes("Condition H-1");
    }, steadySelector, { timeout: policy.actionWaitMs });
    await clearedSteady.dispose();
    for (const [selector, value] of [[pressureSelector, pressureEmpty], [windSelector, windEmpty]]) {
      const reset = await page.waitForFunction(({ selector, value }) => document.querySelector<HTMLTextAreaElement>(selector + " textarea")?.value === value, { selector, value }, { timeout: policy.actionWaitMs }); await reset.dispose();
    }
  } finally { await browser.close(); }
}, policy.shellWaitMs + 36 * policy.actionWaitMs);
