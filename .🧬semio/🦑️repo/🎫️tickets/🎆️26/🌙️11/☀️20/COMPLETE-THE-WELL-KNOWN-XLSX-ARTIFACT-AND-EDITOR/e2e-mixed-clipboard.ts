import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {catalogAdmission, catalogDocument, reopenedWindows, retainedCatalogDocument, type LocalDocumentObservation} from "./e2e-document-lifecycle.ts";
import {readMatrix, selectEditorProgram} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/📇️matrix/🟦️.ts";
import {assertOwnedProgram} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🚪️entry/🟦️.ts";

/** 📋 Exercises one mixed-vacancy paste, undo, redo and durable catalog reopen. */
const [requestedLocale, serve = "http://127.0.0.1:6072/"] = process.argv.slice(2);
if (requestedLocale !== "en" && requestedLocale !== "de") throw new Error("Expected locale en or de");
const locale = requestedLocale;
const out = join(import.meta.dir, "🗑️generated/mixed-clipboard", locale);
const s = await session(locale, serve, out);
const {page, record, waitFor} = s;
const {value, draft, save} = workbook(s);
const entry = readMatrix().artifacts.find(row => row.artifact === "xlsx");
if (!entry) throw new Error("The browser acceptance matrix has no XLSX entry");
type ProgramOwner = {pluginId: string; appId: string};
const name = "Mixed-clipboard.xlsx";
const mod = process.platform === "darwin" ? "Meta" : "Control";
const cell = (ref: string) => page.locator(`[role="grid"][aria-label="Calc"] [data-table-cell-id$="!${ref}"]`).first();
const catalog = (): Promise<LocalDocumentObservation[]> => page.locator("[data-semio-local-document-id]").evaluateAll(rows => rows.flatMap(row => {
  const id = row.getAttribute("data-semio-local-document-id");
  return id ? [{id, name: (row.textContent ?? "").trim(), persisted: row.getAttribute("data-semio-local-persisted") === "true"}] : [];
}));
async function owner(windows: readonly string[]): Promise<boolean> {
  const probe = await page.evaluate(() => (window as unknown as {__semioOsCatalogProbe?: {programs: ProgramOwner[]; spawned: (ProgramOwner & {id: string})[]}}).__semioOsCatalogProbe);
  const expected = selectEditorProgram(entry!, probe?.programs ?? []);
  if (!expected || windows.length === 0) return false;
  try { assertOwnedProgram(windows, probe?.spawned ?? [], expected); return true; } catch { return false; }
}
async function press(chord: string) {
  await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); });
  await page.keyboard.press(chord);
}
async function click(ref: string, shift = false) {
  await value("Calc", ref);
  await cell(ref).click({modifiers: shift ? ["Shift"] : [], timeout: 10_000});
}
async function state() {
  return {
    D1: await value("Calc", "D1"), D2: await value("Calc", "D2"), D3: await value("Calc", "D3"),
    E1: await draft("Calc", "E1"), E2: await draft("Calc", "E2"), E3: await draft("Calc", "E3"),
  };
}
const before = {D1: "", D2: "", D3: "", E1: "Label", E2: "", E3: ""};
const after = {D1: "2", D2: "3", D3: "5", E1: "=D1*2", E2: "=D2*2", E3: "=D3*2"};
async function expectState(label: string, expected: typeof before) {
  let observed = await state();
  const ok = await waitFor(60_000, async () => {
    observed = await state();
    return JSON.stringify(observed) === JSON.stringify(expected) ? true : null;
  });
  if (!record(label, !!ok, JSON.stringify(observed))) throw new Error(`${label}: unexpected cells`);
}
async function reopen(kept: LocalDocumentObservation, phase: string) {
  const button = page.locator(`[data-semio-local-document-id=${JSON.stringify(kept.id)}]`).first();
  await button.waitFor({state: "visible", timeout: 120_000});
  const beforeWindows = await s.windowIds();
  const seen = (await s.notices()).length;
  await button.click({timeout: 30_000});
  const windows = await waitFor(300_000, async () => {
    const fresh = reopenedWindows(beforeWindows, await s.windowIds(), (await s.notices()).slice(seen), kept.name);
    return fresh && await owner(fresh) ? fresh : null;
  });
  if (!record(`${phase}:opened`, !!windows, `document=${kept.id}`) || !windows) throw new Error(`${phase}: no XLSX editor`);
  const active = await waitFor(120_000, async () => {
    if (await button.and(page.locator('[aria-current="true"]')).count() === 0) return null;
    return retainedCatalogDocument(await catalog(), kept);
  });
  if (!record(`${phase}:active`, !!active, JSON.stringify(active))) throw new Error(`${phase}: catalog not active`);
  await expectState(`${phase}:cells`, after);
  return windows;
}
try {
  await s.boot();
  const prior = await catalog();
  const opened = await s.openViaPicker(formulaWorkbook(), name);
  const initialWindows = opened.fresh;
  const initialOwner = await waitFor(15_000, () => owner(initialWindows));
  if (!record("open:owner", !!initialOwner, JSON.stringify(initialWindows))) throw new Error("No XLSX editor");
  const admission = await waitFor(30_000, async () => {
    const result = catalogAdmission(prior, await catalog(), name);
    return result.kind === "waiting" ? null : result;
  });
  const kept = admission?.kind === "kept" ? admission.document : null;
  if (!record("open:catalog", !!kept, JSON.stringify(admission)) || !kept) throw new Error("No unique persisted catalog entry");
  await expectState("before", before);
  await click("A1"); await click("B3", true);
  let selected: string[] = [];
  const projected = await waitFor(8_000, async () => {
    selected = await page.evaluate(() => [...document.querySelectorAll('[role="grid"][aria-label="Calc"] [aria-selected="true"]')]
      .map(element => (element.getAttribute("data-table-cell-id") ?? "").split("!").at(-1) ?? "").sort());
    return JSON.stringify(selected) === JSON.stringify(["A1", "A2", "A3", "B1", "B2", "B3"]) ? true : null;
  });
  if (!record("copy:projected-source-range", !!projected, JSON.stringify(selected))) throw new Error("Source selection was not projected");
  await press(`${mod}+c`);
  await click("D1"); await press(`${mod}+v`);
  await expectState("paste", after);
  await press(`${mod}+z`);
  await expectState("undo-one-gesture", before);
  await press(`${mod}+Shift+z`);
  await expectState("redo-one-gesture", after);
  const acknowledged = await waitFor(120_000, async () => retainedCatalogDocument(await catalog(), kept));
  if (!record("redo:catalog-acknowledged", !!acknowledged, JSON.stringify(acknowledged))) throw new Error("Catalog acknowledgement missing");
  await s.closeWindows(initialWindows);
  if ((await s.windowIds()).some(id => initialWindows.includes(id))) throw new Error("Original windows did not close");
  const firstReopen = await reopen(kept, "reopen");
  await s.closeWindows(firstReopen);
  if ((await s.windowIds()).some(id => firstReopen.includes(id))) throw new Error("Reopened windows did not close");
  await page.goto(serve);
  await matrix.awaitBeacon(page, Date.now() + 300_000);
  await matrix.dismissIntroduction(page);
  if (!(await waitFor(120_000, async () => catalogDocument(await catalog(), kept)))) throw new Error("Reload lost the exact catalog entry");
  await reopen(kept, "reload-reopen");
  const saved = await save("mixed-clipboard.xlsx", out);
  if (!saved.ok) throw new Error("Reopened workbook could not be saved for independent comparison");
  const result = oracle(saved.path), cells = result.sheets.Calc?.cells ?? {};
  const valid = [1, 2, 3].every((row, i) => near(cells[`D${row}`]?.value, [2, 3, 5][i]!) &&
    cells[`E${row}`]?.value === `=D${row}*2` && near(cells[`E${row}`]?.cached, [4, 6, 10][i]!) && near(result.recalculated[`CALC!E${row}`], [4, 6, 10][i]!));
  record("reload-reopen:independent-caches", valid, JSON.stringify({cells, recalculated: result.recalculated}));
  const sourceIntact = [1, 2, 3].every((row, i) => near(cells[`A${row}`]?.value, [2, 3, 5][i]!) &&
    cells[`B${row}`]?.value === `=A${row}*2` && near(cells[`B${row}`]?.cached, [4, 6, 10][i]!) &&
    near(result.recalculated[`CALC!B${row}`], [4, 6, 10][i]!));
  record("reload-reopen:independent-source-range", sourceIntact, JSON.stringify({cells, recalculated: result.recalculated}));
  record("faults", s.faults.length === 0, JSON.stringify([...new Set(s.faults)].slice(0, 5)));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  await s.shot("fatal").catch(() => undefined);
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 2));
  await s.browser.close();
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
