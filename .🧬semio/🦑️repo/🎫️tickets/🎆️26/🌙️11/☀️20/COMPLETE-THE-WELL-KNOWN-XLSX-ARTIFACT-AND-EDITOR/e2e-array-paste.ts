import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {session} from "./e2e-harness.ts";
import {oracle, workbook} from "./e2e-workbook.ts";

const [locale = "en", serve = "http://127.0.0.1:6073/"] = process.argv.slice(2) as ["en" | "de", string];
if (locale !== "en" && locale !== "de") throw new Error("Expected locale en or de");
const out = join(import.meta.dir, "🗑️generated/array-paste", locale);
const s = await session(locale, serve, out);
const {page, record, waitFor} = s;
const {command, draft, save, value} = workbook(s);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const refs = ["B1", "B2", "B3"];
const formula = "=A1:A3*2";
const original = ["2", "4", "6"];
const replacement = ["11", "12", "13"];
const rows = [1, 2, 3].map(n => `<row r="${n}"><c r="A${n}"><v>${n}</v></c></row>`).join("");
const grid = page.getByRole("grid", {name: "Calc", exact: true}).first();
const values = async () => Promise.all(refs.map(ref => value("Calc", ref)));
const matches = async (expected: string[]) => JSON.stringify(await values()) === JSON.stringify(expected);
const chord = async (keys: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(keys); };
async function exported(phase: string, array: boolean, expected: number[]) {
  const saved = await save(`${phase}.xlsx`, out);
  if (!record(`${phase}:export`, saved.ok, JSON.stringify(saved.notes))) throw new Error(`${phase} export failed`);
  const cells = oracle(saved.path).sheets.Calc.cells;
  const actual = refs.map(ref => cells[ref]);
  const ok = array
    ? actual[0]?.value === formula && actual[0]?.arrayRange === "B1:B3" && actual[0]?.cached === expected[0] && actual.slice(1).every((cell, i) => cell?.value === expected[i + 1])
    : actual.every((cell, i) => cell?.value === expected[i] && cell?.type === "n" && !cell.arrayRange);
  if (!record(`${phase}:oracle`, ok, JSON.stringify(actual))) throw new Error(`${phase} export mismatch`);
}
try {
  await s.boot();
  const opened = await s.openViaPicker(formulaWorkbook(rows), "Array paste.xlsx");
  if (!record("open", opened.opened.length > 0, JSON.stringify(opened.notes))) throw new Error("workbook did not open");
  if (!await waitFor(90_000, async () => await value("Calc", "A3") === "3")) throw new Error("source did not render");
  await command("create-array-formula", {sheetName: "Calc", range: "B1:B3", value: formula});
  if (!record("array:created", !!(await waitFor(90_000, () => matches(original))), JSON.stringify(await values()))) throw new Error("array did not publish");
  if (!record("array:formula", await draft("Calc", "B1") === formula, formula)) throw new Error("array formula missing");
  await exported("before", true, [2, 4, 6]);
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"], {origin: new URL(serve).origin});
  await page.evaluate(async data => { await navigator.clipboard.writeText(data); if ((await navigator.clipboard.readText()).replace(/\r\n/g, "\n") !== data) throw new Error("clipboard mismatch"); }, replacement.join("\n"));
  await grid.locator("[data-table-cell-id$=\"!B1\"]").click();
  await grid.locator("[data-table-cell-id$=\"!B1\"] input").blur();
  await page.keyboard.press(`${mod}+v`);
  if (!record("paste:all-cells", !!(await waitFor(90_000, () => matches(replacement))), JSON.stringify(await values()))) throw new Error("paste did not publish");
  await exported("pasted", false, [11, 12, 13]);
  await chord(`${mod}+z`);
  if (!record("undo:all-cells", !!(await waitFor(90_000, () => matches(original))), JSON.stringify(await values()))) throw new Error("undo did not restore array");
  if (!record("undo:formula", await draft("Calc", "B1") === formula, formula)) throw new Error("undo did not restore formula");
  await exported("undone", true, [2, 4, 6]);
  await chord(`${mod}+Shift+z`);
  if (!record("redo:all-cells", !!(await waitFor(90_000, () => matches(replacement))), JSON.stringify(await values()))) throw new Error("redo did not restore paste");
  await exported("redone", false, [11, 12, 13]);
  record("faults", s.faults.length === 0, JSON.stringify(s.faults));
} catch (error) {
  record("fatal", false, String(error).slice(0, 1200));
  await s.shot("fatal");
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 2));
  await s.browser.close();
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
