import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import workload from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json" with {type: "json"};

const serve = process.argv[2] ?? "http://127.0.0.1:6299/";
const vacant = process.argv.includes("--vacant");
const expanded = process.argv.includes("--expanded");
const fixture = expanded ? {...workload, rows: workload.expandedRows} : workload;
const caseName = vacant ? "paste-workload-vacant" : "paste-workload-existing";
const out = join(import.meta.dir, "🗑️generated", expanded ? `${caseName}-expanded` : caseName);
const s = await session("en", serve, out);
const {page, record, waitFor} = s;
const {save} = workbook(s);
const width = fixture.columns.length;
const length = fixture.rows * width;
const initial = (index: number) => fixture.originalStart + index;
const next = (index: number) => fixture.replacementStart + index;
const total = (value: (index: number) => number) => Array.from({length}, (_, index) => value(index)).reduce((sum, number) => sum + number, 0);
const first = fixture.firstRow;
const last = first + fixture.rows - 1;
const reference = `${fixture.columns[0]}${first}:${fixture.columns.at(-1)}${last}`;
const cells = Array.from({length: fixture.rows}, (_, rowIndex) => {
  const row = first + rowIndex;
  return `<row r="${row}">${fixture.columns.map((column, index) => `<c r="${column}${row}"><v>${initial(rowIndex * width + index)}</v></c>`).join("")}</row>`;
}).join("");
const initialTotal = vacant ? 0 : total(initial);
const source = formulaWorkbook(`<row r="1"><c r="A1"><f>SUM(${reference})</f><v>${initialTotal}</v></c></row>${vacant ? "" : cells}`);
const tsv = Array.from({length: fixture.rows}, (_, row) => fixture.columns.map((_, column) => next(row * width + column)).join("\t")).join("\n");
const grid = page.getByRole("grid", {name: "Calc", exact: true}).first();
const control = (ref: string) => grid.locator(`[data-table-cell-id$="!${ref}"] input`);
const current = (ref: string) => control(ref).inputValue({timeout: 1_000}).catch(() => undefined);
const modifier = process.platform === "darwin" ? "Meta" : "Control";
const originalAnchor = vacant ? "" : String(initial(0));
let millisecondsToAnchor: number | null = null;
let millisecondsToRecalculation: number | null = null;

try {
  await s.boot();
  const admitted = await s.openViaPicker(source, "Paste workload.xlsx");
  if (!record("open", admitted.opened.length > 0, JSON.stringify(admitted.notes))) throw new Error("workbook did not open");
  const ready = await waitFor(45_000, async () => await current("A1") === String(initialTotal) && await current(`A${first}`) === originalAnchor);
  if (!record("before-paste", !!ready, `sum=${await current("A1")} anchor=${await current(`A${first}`)}`)) throw new Error("initial workbook did not render");

  await page.context().grantPermissions(["clipboard-read", "clipboard-write"], {origin: new URL(serve).origin});
  await page.evaluate(async data => {
    await navigator.clipboard.writeText(data);
    if ((await navigator.clipboard.readText()).replace(/\r\n/g, "\n") !== data) throw new Error("System clipboard did not retain the fixture");
  }, tsv);
  await grid.locator(`[data-table-cell-id$="!A${first}"]`).click();
  await control(`A${first}`).blur();
  const start = performance.now();
  await page.keyboard.press(`${modifier}+v`);
  if (await waitFor(90_000, async () => await current(`A${first}`) === String(next(0)))) millisecondsToAnchor = Math.round(performance.now() - start);
  if (await waitFor(90_000, async () => await current("A1") === String(total(next)))) millisecondsToRecalculation = Math.round(performance.now() - start);
  record("paste:anchor", millisecondsToAnchor !== null, JSON.stringify({value: await current(`A${first}`), millisecondsToAnchor}));
  if (!record("paste:dependent", millisecondsToRecalculation !== null, JSON.stringify({value: await current("A1"), millisecondsToRecalculation}))) throw new Error("paste did not publish the recalculated workbook");

  const saved = await save("pasted.xlsx", out);
  if (!record("export", saved.ok, JSON.stringify(saved.notes))) throw new Error("paste could not be exported");
  const decoded = oracle(saved.path);
  const model = decoded.sheets.Calc.cells;
  const mismatches = Array.from({length}, (_, index) => {
    const ref = `${fixture.columns[index % width]}${first + Math.floor(index / width)}`;
    return model[ref]?.value === next(index) && model[ref]?.type === "n" ? null : ref;
  }).filter(Boolean);
  const recalculated = decoded.recalculated["CALC!A1"];
  record("export:grid-and-formula", mismatches.length === 0 && model.A1?.cached === total(next) && model.A1.value === `=SUM(${reference})` && near(recalculated, total(next)),
    JSON.stringify({length, mismatches, formula: model.A1?.value, cache: model.A1?.cached, recalculated}));

  await page.keyboard.press(`${modifier}+z`);
  const undone = await waitFor(45_000, async () => await current("A1") === String(initialTotal) && await current(`A${first}`) === originalAnchor);
  record("undo:atomic", !!undone, `sum=${await current("A1")} anchor=${await current(`A${first}`)}`);
  if (expanded) {
    await page.keyboard.press(`${modifier}+Shift+z`);
    const redone = await waitFor(90_000, async () => await current("A1") === String(total(next)) && await current(`A${first}`) === String(next(0)));
    record("redo:atomic", !!redone, `sum=${await current("A1")} anchor=${await current(`A${first}`)}`);
  }
  record("faults", s.faults.length === 0, JSON.stringify(s.faults));
} catch (error) {
  record("fatal", false, String(error).slice(0, 1000));
  await s.shot("fatal");
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({serve, fixture, vacant, millisecondsToAnchor, millisecondsToRecalculation, verdicts: s.verdicts}, null, 2));
  await s.browser.close();
  process.exitCode = s.verdicts.every(verdict => verdict.status === "pass") ? 0 : 1;
}
