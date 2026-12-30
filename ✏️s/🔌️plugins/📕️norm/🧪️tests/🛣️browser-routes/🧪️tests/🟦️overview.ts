/** 🧭️ Exercises the bilingual Norms catalogue sections and their first trace row in a served Play editor.
 * @see ../🏃️driver/🟦️.ts */
import { expect, test } from "bun:test";
import { Glob } from "bun";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { normRouteBaseUrlV1, normRouteChromiumV1, openNormRoutePageV1, normRouteRootV1, selectNormRoutesV1, waitForExampleCommit, watchRouteV1 } from "../🏃️driver/🟦️.ts";
import { NORM_ROUTE_POLICY_V1 as policy } from "../⚖️verdict/🟦️.ts";
import routeCases from "../🧫️fixtures/🔣️.json" with { type: "json" };

type Locale = "en" | "de";
type Page = import("playwright").Page;
type Realisation = "check" | "data" | "design-case" | "not-modelled" | "out-of-scope";
const realisationLabels: Record<Realisation, Record<Locale, string>> = {
  check: { en: "Check", de: "Prüfung" },
  data: { en: "Data", de: "Daten" },
  "design-case": { en: "Design case", de: "Bemessungsfall" },
  "not-modelled": { en: "Not modelled", de: "Nicht modelliert" },
  "out-of-scope": { en: "Out of scope", de: "Außerhalb des Anwendungsbereichs" },
};
type TraceItem = Readonly<{
  id: string;
  clause: string;
  description: Readonly<Record<Locale, string>>;
  realisation: Readonly<{ kind: Realisation; entry?: string; checks?: readonly string[] }>;
}>;

type Trace = Readonly<{
  code: string;
  standard: string;
  items: readonly TraceItem[];
  sections: readonly Readonly<{ id: string; part?: string; title: Readonly<Record<Locale, string>>; specIds: readonly string[] }>[];
}>;

const designation = (trace: Trace, section: Trace["sections"][number]): string => section.part ? `${trace.standard}-${section.part}` : trace.standard;

const publishedVdiRows = {
  "building-services": {
    id: "VD-26-700",
    designation: "26-0001",
    wording: { en: "Code 10 for A+++", de: "Code 10 für A+++" },
  },
  "water-and-sanitary": {
    id: "VD-38-SCOPE",
    designation: "2023-11",
    wording: { en: "Building and property drains", de: "Abläufe und Rückstauverschlüsse" },
  },
} as const;

const root = join(normRouteRootV1(), "✏️s", "🔌️plugins", "📕️norm", "🗿️artifacts");
const pattern = new Glob("*/🏅️standards/*/🪆️subsets/*/🧭️spec-trace/🔣️.json");
const overview = new Map(
  [...pattern.scanSync({ cwd: root, absolute: true })].map(file => {
    const trace = JSON.parse(readFileSync(file, "utf8")) as Trace;
    return [trace.code, trace] as const;
  }),
);
const origin = normRouteBaseUrlV1();
const served = origin === undefined ? test.skip : test;
const selectedRoutes = selectNormRoutesV1(routeCases.routes);
const rowSelector = (key: string) => `[role="treeitem"][id$=${JSON.stringify(key)}]`;
const directCasesByStandard: Readonly<Record<string, readonly { row: string; entry: string }[]>> = {
  din4108: [
    { row: "D-36", entry: "DINT-02" },
    { row: "D-40", entry: "DINA-11" },
    { row: "D-42", entry: "DINL-04" },
    { row: "D-43", entry: "DINM-02" },
    { row: "D-44", entry: "DINM-03" },
    { row: "D-45", entry: "DINT-05" },
    { row: "D-46", entry: "DINT-06" },
    { row: "D-47", entry: "DINM-04" },
    { row: "D-48", entry: "DINL-05" },
    { row: "D-49", entry: "DINB-02" },
    { row: "D-50", entry: "DINA-12" },
  ],
  en1993: [{ row: "V-505", entry: "C93-31" }],
  en1998: [{ row: "ST-11", entry: "C98-29" }],
};

function inputSequence(page: Page): Promise<number> {
  return page.evaluate(() => (globalThis as typeof globalThis & { __semioInputLedger?: { issued: number } }).__semioInputLedger?.issued ?? 0);
}

async function assertAppliedAction(page: Page, after: number, action: string): Promise<void> {
  const outcome = await page.waitForFunction(({ after, action }) => {
    type Entry = { inputSeq: number; action: string; outcome?: { kind: string } | null };
    const ledger = (globalThis as typeof globalThis & { __semioInputLedger?: { recent: readonly Entry[] } }).__semioInputLedger;
    return ledger?.recent.find(entry => entry.inputSeq > after && entry.action === action && entry.outcome)?.outcome?.kind;
  }, { after, action }, { timeout: policy.actionWaitMs });
  try { expect(await outcome.jsonValue(), action).toBe("applied"); }
  finally { await outcome.dispose(); }
}

test("each standard route has an authored overview", () => {
  expect([...overview.keys()].sort()).toEqual(routeCases.routes.map(row => row.id).sort());
  for (const [id, trace] of overview) expect(trace.sections?.length ?? 0, id).toBeGreaterThan(0);
});

test("the tested catalogue case actions have authored design-case links", () => {
  for (const [standard, directCases] of Object.entries(directCasesByStandard)) {
    const trace = overview.get(standard)!;
    for (const { row, entry } of directCases) {
      expect(trace.items.find(item => item.id === row)?.realisation).toEqual({ kind: "design-case", entry });
      expect(trace.sections.some(section => section.specIds.includes(row))).toBe(true);
    }
  }
});

test("the VDI overview places cogeneration and drainage under their published scopes", () => {
  const trace = overview.get("vdi3805")!;
  for (const [sectionId, expected] of Object.entries(publishedVdiRows)) {
    const section = trace.sections.find(row => row.id === sectionId);
    expect(section?.specIds).toContain(expected.id);
    const row = trace.items.find(row => row.id === expected.id);
    expect(row?.clause).toContain(expected.designation);
    expect(row?.description.en).toContain(expected.wording.en);
    expect(row?.description.de).toContain(expected.wording.de);
  }
});

test("the DIN V 18599 overview places the extended thermal-bridge correction after the zone balance", () => {
  const trace = overview.get("din18599")!;
  const section = trace.sections.find(row => row.id === "building-zone")!;
  const row = trace.items.find(row => row.id === "DE-28-THERMAL-BRIDGES")!;
  const zoneBalance = section.specIds.indexOf("DE-02");
  expect(zoneBalance).toBeGreaterThanOrEqual(0);
  expect(section.specIds[zoneBalance + 1]).toBe(row.id);
  expect(row.clause).toContain("§6.2.5 b)");
  expect(row.realisation.checks).toEqual(["din18599.2.6.2.5.thermal_bridge_correction"]);
  expect(row.description.en).toContain("Properties");
  expect(row.description.de).toContain("Eigenschaften");
});

const dinEvaluation = origin && selectedRoutes.some(({ id }) => id === "din4108") ? test : test.skip;

dinEvaluation("DIN 4108 publishes the selected check from its hosted command form", async () => {
  const id = "din4108";
  const address = "app.norm-energy.s.norm-energy.din4108@1/*#editor.evaluateUnits";
  const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
  try {
    for (const [locale, label, checks, completion] of [
      ["en", "Evaluate Units", "Checks", "Selected check evaluated"],
      ["de", "Einheiten auswerten", "Nachweise", "Ausgewählter Nachweis ausgewertet"],
    ] as const) {
      const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
      try {
        const observation = watchRouteV1(page, origin!, id);
        await page.goto(new URL("#" + id, origin!).href, { waitUntil: "commit" });
        const shell = page.locator('[data-shell-id="din4108"][data-shell-ready]');
        await observation.wait(shell.waitFor({ timeout: policy.shellWaitMs }));
        const skip = shell.locator('[id="ui.introduction.skip"]');
        if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
        const report = shell.locator('[data-tree-window-key="norm-checks.list"]').filter({ visible: true }).first();
        if (!await report.isVisible()) await observation.wait(shell.getByText(checks, { exact: true }).filter({ visible: true }).first().click({ timeout: policy.actionWaitMs }));
        await observation.wait(report.waitFor({ timeout: policy.actionWaitMs }));
        const selected = shell.locator('[role="treeitem"][id*="norm-checks.summary.selected-evaluation."]').filter({ visible: true });
        expect(await selected.count(), locale).toBe(0);
        await page.keyboard.press("ControlOrMeta+p");
        const search = page.locator('[id="ui.search.input"]');
        await observation.wait(search.waitFor({ timeout: policy.actionWaitMs }));
        await search.fill(label);
        const command = page.getByRole("option").and(page.locator('[data-command-item-id="command.' + address + '"]'));
        await observation.wait(command.waitFor({ timeout: policy.actionWaitMs }));
        expect((await command.getAttribute("aria-label")) ?? (await command.innerText())).toContain(label);
        await command.click({ timeout: policy.actionWaitMs });
        await page.locator('[id="command.' + address + '.arg.units.input"]').fill('["part:zones-none"]');
        await page.locator('[id="command.' + address + '.arg.reason.input"]').fill("manual");
        const execute = page.locator('[id="command-' + address + '-execute"]');
        const before = await shell.getAttribute("data-semio-command-receipt");
        const sequence = before ? Number(JSON.parse(before).sequence) : 0;
        await observation.wait(execute.click({ timeout: policy.actionWaitMs }));
        const terminal = await observation.wait(page.waitForFunction(({ sequence }) => {
          const value = document.querySelector('[data-shell-id="din4108"]')?.getAttribute("data-semio-command-receipt");
          if (!value) return false;
          const receipt = JSON.parse(value);
          return receipt.sequence > sequence && receipt.address === "app:norm-energy:s.norm-energy.din4108@1/*#editor:evaluateUnits" && receipt.state !== "pending" ? receipt : false;
        }, { sequence }, { timeout: policy.actionWaitMs }));
        const settled = await terminal.jsonValue() as { state: string; commit?: { operation: string; revision: string } };
        expect(settled.state, locale).toBe("guest-applied");
        expect(settled.commit?.operation, locale).toMatch(/^(0|[1-9][0-9]*)$/u);
        expect(settled.commit?.revision, locale).toMatch(/^(0|[1-9][0-9]*)$/u);
        await terminal.dispose();
        await observation.wait(selected.getByText(completion, { exact: true }).waitFor({ timeout: policy.actionWaitMs }));
        expect([...observation.faults], locale).toEqual([]);
        expect([...observation.failedRequests], locale).toEqual([]);
      } finally { await page.close(); }
    }
  } finally { await browser.close(); }
}, 2 * (policy.shellWaitMs + 6 * policy.actionWaitMs));

for (const { id } of selectedRoutes) {
  const directCases = directCasesByStandard[id] ?? [];
  served(`the ${id} editor opens an ordered Norms overview in English and German`, async () => {
    const trace = overview.get(id)!;
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      for (const [locale, catalogue] of [["en", "Catalogue"], ["de", "Katalog"]] as const) {
        const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
        try {
          await page.goto(new URL("#" + id, origin!).href, { waitUntil: "commit" });
          const shell = page.locator(`[data-shell-id="${id}"][data-shell-ready]`);
          await shell.waitFor({ timeout: policy.shellWaitMs });
          const skip = shell.locator('[id="ui.introduction.skip"]');
          if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
          const expected = trace.sections.map(section => {
            return `${section.title[locale]} · ${designation(trace, section)} · (${section.specIds.length})`;
          });
          const headings = shell.locator('[data-slot="tree-section-row"]');
          const first = headings.getByText(expected[0]!, { exact: true });
          if (!await first.isVisible()) {
            await shell.getByText(catalogue, { exact: true }).filter({ visible: true }).click({ timeout: policy.actionWaitMs });
          }
          await first.waitFor({ timeout: policy.actionWaitMs });
          const actual = (await headings.allTextContents()).map(text => text.trim()).filter(text => expected.includes(text));
          expect(actual, `${id} ${locale} catalogue order`).toEqual(expected);
          for (const [index, section] of trace.sections.entries()) {
            const heading = headings.getByText(expected[index]!, { exact: true });
            const traceRow = `norm-catalogue.table-spec-trace-${section.id}.${section.specIds[0]}`;
            const item = shell.locator(rowSelector(traceRow));
            if (!await item.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
            await item.waitFor({ timeout: policy.actionWaitMs });
            const authored = trace.items.find(row => row.id === section.specIds[0])!;
            const label = item.locator('[data-slot="tree-label"]').first();
            const summary = await label.innerText();
            expect(summary, authored.id).toContain(` · ${realisationLabels[authored.realisation.kind][locale]} · `);
            expect(summary, authored.id).toContain(Array.from(authored.description[locale]).slice(0, 24).join(""));
            if (id === "vdi3805" && section.id === "water-and-sanitary") {
              const published = publishedVdiRows[section.id];
              const rowId = `norm-catalogue.table-spec-trace-${section.id}.${published.id}`;
              const text = await shell.locator(rowSelector(rowId)).locator('[data-slot="tree-label"]').first().innerText({ timeout: policy.actionWaitMs });
              expect(text).toContain(published.designation);
              expect(text).toContain(published.wording[locale]);
            }
            if (id === "en1991" && section.specIds.includes("E2.20")) {
              const rail = trace.items.find(row => row.id === "E2.20")!;
              const rowId = `norm-catalogue.table-spec-trace-${section.id}.${rail.id}`;
              const row = shell.locator(rowSelector(rowId));
              await row.waitFor({ timeout: policy.actionWaitMs });
              const railLabel = await row.locator('[data-slot="tree-label"]').first().innerText();
              expect(railLabel).toContain("6.8.2");
              expect(railLabel).toContain(Array.from(rail.description[locale]).slice(0, 36).join(""));
              if (await row.getAttribute("aria-expanded") === "false") await row.press("Enter");
              const details = shell.locator(rowSelector(rowId + ".clause-details"));
              await details.waitFor({ timeout: policy.actionWaitMs });
              expect(await details.textContent()).toContain(rail.description[locale]);
            }
            await heading.click({ timeout: policy.actionWaitMs });
            await item.waitFor({ state: "hidden", timeout: policy.actionWaitMs });
          }
          for (const directCase of directCases) {
            const sectionIndex = trace.sections.findIndex(section => section.specIds.includes(directCase.row));
            const section = trace.sections[sectionIndex]!;
            const tableRow = `spec-trace-${section.id}.${directCase.row}`;
            const caseRow = shell.locator(rowSelector(`norm-catalogue.table-${tableRow}`));
            const add = shell.locator(rowSelector(`norm-catalogue.case-add.${tableRow}`)).getByText(locale === "en" ? "Add case" : "Fall hinzufügen", { exact: true });
            const created = shell.locator(rowSelector(`norm-cases.case.case-${directCase.entry.toLowerCase()}`));
            if (!await caseRow.isVisible()) await headings.getByText(expected[sectionIndex]!, { exact: true }).click({ timeout: policy.actionWaitMs });
            await caseRow.waitFor({ timeout: policy.actionWaitMs });
            if (!await add.isVisible()) await caseRow.locator('[data-slot="tree-label"]').first().click({ timeout: policy.actionWaitMs });
            const sequence = await inputSequence(page);
            await add.click({ timeout: policy.actionWaitMs });
            await assertAppliedAction(page, sequence, "insertItem");
            const cases = shell.locator('[data-slot="tree-section-row"][id$="norm-cases.list"]');
            await cases.scrollIntoViewIfNeeded({ timeout: policy.actionWaitMs });
            if (await cases.getAttribute("aria-expanded") === "false") await cases.click({ timeout: policy.actionWaitMs });
            await created.waitFor({ timeout: policy.actionWaitMs });
            expect(await created.locator('[data-slot="tree-label"]').first().innerText()).toContain(directCase.entry);
          }
        } finally {
          await page.close();
        }
      }
    } finally {
      await browser.close();
    }
  }, 2 * (policy.shellWaitMs + (4 + 3 * (overview.get(id)?.sections?.length ?? 0) + 7 * directCases.length) * policy.actionWaitMs));
}

if (selectedRoutes.some(route => route.id === "din4108")) {
  served("the DIN 4108 catalogue selects the Table 3 result for Inspection with the keyboard", async () => {
    const example = "failing-thin-insulation";
    const check = "din4108-2.table3.wall-north";
    const trace = overview.get("din4108")!;
    const section = trace.sections.find(item => item.specIds.includes("D-02"))!;
    const clause = `norm-catalogue.table-spec-trace-${section.id}.D-02`;
    const browser = await normRouteChromiumV1().launch({ args: [...policy.launchArgs] });
    try {
      for (const [locale, catalogue, inspection, resultTitle] of [
        ["en", "Catalogue", "Inspection", "Minimum thermal resistance (Table 3)"],
        ["de", "Katalog", "Inspektion", "Mindestwärmedurchlasswiderstand (Tabelle 3)"],
      ] as const) {
        const page = await openNormRoutePageV1(browser, { locale, viewport: { width: 1440, height: 1000 } });
        try {
          await page.goto(new URL("#din4108", origin!).href, { waitUntil: "commit" });
          const shell = page.locator('[data-shell-id="din4108"][data-shell-ready]');
          await shell.waitFor({ timeout: policy.shellWaitMs });
          const skip = shell.locator('[id="ui.introduction.skip"]');
          if (await skip.isVisible()) await skip.click({ timeout: policy.actionWaitMs });
          const pickerSelector = '[data-layered-pane="din4108"] [id="playground.navbar.fixture"]';
          const picker = page.locator(pickerSelector);
          const previous = Number(await picker.getAttribute("data-example-commit-sequence") ?? 0);
          await picker.click({ timeout: policy.actionWaitMs });
          await page.getByRole("option").and(page.locator(`[data-value="${example}"]`)).click({ timeout: policy.actionWaitMs });
          await waitForExampleCommit(page, pickerSelector, example, previous);

          const heading = shell.locator('[data-slot="tree-section-row"]').getByText(
            `${section.title[locale]} · ${designation(trace, section)} · (${section.specIds.length})`, { exact: true },
          );
          if (!await heading.isVisible()) await shell.getByText(catalogue, { exact: true }).filter({ visible: true }).click({ timeout: policy.actionWaitMs });
          const clauseRow = shell.locator(rowSelector(clause));
          if (!await clauseRow.isVisible()) await heading.click({ timeout: policy.actionWaitMs });
          await clauseRow.waitFor({ timeout: policy.actionWaitMs });
          if (await clauseRow.getAttribute("aria-expanded") === "false") await clauseRow.press("Enter", { timeout: policy.actionWaitMs });
          const result = shell.locator(`[role="treeitem"][id*=${JSON.stringify(clause + ".result-")}]`)
            .filter({ hasText: resultTitle }).filter({ hasText: "wall-north" });
          const sequence = await inputSequence(page);
          await result.press("Enter", { timeout: policy.actionWaitMs });
          await assertAppliedAction(page, sequence, "setSelectedCheckId");

          const checkId = shell.locator(rowSelector("norm-inspection.check.id")).getByText(check, { exact: true });
          if (!await checkId.isVisible()) await shell.getByText(inspection, { exact: true }).filter({ visible: true }).click({ timeout: policy.actionWaitMs });
          await checkId.waitFor({ timeout: policy.actionWaitMs });
        } finally {
          await page.close();
        }
      }
    } finally {
      await browser.close();
    }
  }, 2 * (policy.shellWaitMs + policy.pickerWaitMs + 10 * policy.actionWaitMs));
}
