import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {oracle, workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";
import fixture from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json" with {type: "json"};

/** 🧮️ Exercises addressed array creation and Activity cancellation, then verifies export and undo/redo. Run with SEMIO_XLSX_TEST_LOW_MEMORY=1 through repo capacity run. */
const [locale = "en", serve = "http://127.0.0.1:6073/"] = process.argv.slice(2) as ["en" | "de", string];
const reopenArchive = process.argv.includes("--archive");
const out = join(import.meta.dir, reopenArchive ? "🗑️generated/array-archive" : "🗑️generated/array-cancel", locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const {command, draft, save, value} = workbook(s);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const {sheet, firstRow, rows: size, resultColumn, multiplier} = fixture.cancelWorkload;
const lastRow = firstRow + size - 1;
const target = `${resultColumn}${firstRow}`;
const range = `${target}:${resultColumn}${lastRow}`;
const formula = `=A${firstRow}:A${lastRow}*${multiplier}`;
const rows = Array.from({length:size}, (_, index) => {
  const row = firstRow + index;
  return `<row r="${row}"><c r="A${row}"><v>${index + 1}</v></c></row>`;
}).join("");
const activity = page.locator('[data-ui-node-key="framework.operations"]:visible');
const status = activity.locator('[data-ui-node-key^="framework.operation."][data-ui-node-key$=".status"]');
const cancel = activity.locator('[data-ui-node-key^="framework.operation."][data-ui-node-key$=".cancel"]');
const chord = async (keys: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(keys); };
const anchor = () => value(sheet, target);
const submit = () => command("create-array-formula", {sheetName:sheet, range, value:formula});
const sourceName = "Array source.xlsx";
const catalogEntries = () => page.getByRole("button", {name: sourceName, exact: true})
  .and(page.locator("[data-semio-local-document-id]"));

try {
  await s.boot();
  const existing = new Set(await catalogEntries().evaluateAll(entries => entries.map(entry => entry.getAttribute("data-semio-local-document-id"))));
  const opened = await s.openViaPicker(formulaWorkbook(rows), sourceName);
  if (!record("open", opened.opened.length > 0, `windows=${opened.opened.length}`)) throw new Error("no editor window");
  await waitFor(90_000, async () => (await value(sheet, `A${firstRow}`)) === "1");
  const before = await anchor();
  if (!record("target-empty", before === "", `${target}=${JSON.stringify(before)}`)) throw new Error("target is not empty");
  const activityTab = page.locator('[data-slot="panel-tab-button"][id="s.stdio.xlsx.activity"]');
  const activitySelected = () => activityTab.evaluate(tab => tab.getAttribute("aria-selected") === "true" || tab.getAttribute("aria-pressed") === "true");
  const openActivity = async () => {
    if (!(await activitySelected())) await activityTab.click({timeout:15_000});
    return !!(await waitFor(15_000, activitySelected));
  };
  if (!record("activity-visible", await openActivity(), "Activity panel")) throw new Error("activity panel unavailable");

  await submit();
  await openActivity();
  const observation = await waitFor(90_000, async () => {
    const text = await status.first().innerText({timeout:200}).catch(() => "");
    const completed = Number(/(?:Completed units|Abgeschlossene Schritte):\s*(\d+)/u.exec(text)?.[1] ?? 0);
    const key = await status.first().getAttribute("data-ui-node-key", {timeout:200}).catch(() => null);
    return completed > 0 && key && /^framework[.]operation[.][0-9a-f]{16}[.]status$/u.test(key)
      ? {text, completed, operation:key.slice(0, -".status".length)}
      : null;
  });
  record("progress-before-cancel", !!observation, JSON.stringify(observation));
  if (!observation) throw new Error("no cancellable nonzero progress observed");
  const operation = activity.locator(`[data-ui-node-key="${observation.operation}"]`);
  await operation.locator(`[data-ui-node-key="${observation.operation}.cancel"]`).click({timeout: 5_000});
  const stopped = await waitFor(90_000, async () => (await operation.count()) === 0);
  if (!record("cancel-settled", !!stopped, `remaining status=${await operation.innerText({timeout:200}).catch(() => "")}`)) {
    throw new Error("cancelled operation stayed active");
  }
  if (!record("cancel-preserves-target", (await anchor()) === before, `${target}=${JSON.stringify(await anchor())}`)) throw new Error("cancel published a change");

  const retryStarted = performance.now();
  await submit();
  const completed = await waitFor(120_000, async () => (await anchor()) === String(multiplier));
  if (!record("identical-retry", !!completed, `${target}=${JSON.stringify(await anchor())}, ${Math.round(performance.now() - retryStarted)} ms`)) throw new Error("retry did not publish");
  record("editable-formula", await draft(sheet,target) === formula, formula);
  const exported = await save("array-retry.xlsx",out);
  if (!record("export", exported.ok, JSON.stringify(exported.notes))) throw new Error("export did not complete");
  if (exported.ok) {
    const cells = oracle(exported.path).sheets[sheet].cells;
    const last = cells[`${resultColumn}${lastRow}`]?.value;
    const correctCells = Array.from({length: size - 1}, (_, index) => {
      const row = firstRow + index + 1;
      return cells[`${resultColumn}${row}`]?.value === (index + 2) * multiplier;
    }).every(Boolean);
    record("exported-array-cache", cells[target]?.value === formula && cells[target].arrayRange === range && cells[target].cached === multiplier && correctCells,
      `range=${cells[target]?.arrayRange} formula=${cells[target]?.value} first=${cells[target]?.cached} last=${last}`);
  }
  await waitFor(90_000, async () => (await cancel.count()) === 0);
  await chord(`${mod}+z`);
  const undone = await waitFor(90_000, async () => (await anchor()) === before);
  record("undo", !!undone, `${target}=${JSON.stringify(await anchor())}`);
  await chord(`${mod}+Shift+z`);
  const redone = await waitFor(90_000, async () => (await anchor()) === String(multiplier));
  record("redo", !!redone, `${target}=${JSON.stringify(await anchor())}`);
  if (reopenArchive) {
    const entryId = await waitFor(30_000, async () => {
      const found = await catalogEntries().evaluateAll(entries => entries.map(entry => entry.getAttribute("data-semio-local-document-id")));
      return found.find(id => id !== null && !existing.has(id)) ?? null;
    });
    if (!record("array-local-catalog", !!entryId, String(entryId))) throw new Error("saved array workbook missing from local Files");
    await s.closeWindows(opened.opened);
    if ((await s.windowIds()).some(id => opened.opened.includes(id))) throw new Error("array workbook did not close");
    const seen = (await s.notices()).length;
    const reopenStarted = performance.now();
    await page.locator(`[data-semio-local-document-id=${JSON.stringify(entryId)}]`).click({timeout: 30_000});
    const restored = await waitFor(240_000, async () => {
      const notices = (await s.notices()).slice(seen);
      if (notices.some(note => /^shell\.documentTransfer\.(?:load-failed|load-cancelled|file-open-failed)\|/u.test(note))) {
        throw new Error(notices.slice(-3).join(" "));
      }
      return (await anchor()) === String(multiplier) && notices.some(note => note.startsWith("shell.documentTransfer.file-opened|"));
    });
    if (!record("array-archive-reopen", !!restored, `${target}=${JSON.stringify(await anchor())}, ${Math.round(performance.now() - reopenStarted)} ms`)) throw new Error("saved array workbook did not reopen");
    record("array-archive-formula", await draft(sheet, target) === formula, formula);
    await chord(`${mod}+z`);
    record("array-archive-undo", !!(await waitFor(90_000, async () => (await anchor()) === before)), target);
    await chord(`${mod}+Shift+z`);
    record("array-archive-redo", !!(await waitFor(90_000, async () => (await anchor()) === String(multiplier))), target);
  }
  record("faults", s.faults.length === 0, JSON.stringify(s.faults));
} catch (error) {
  record("fatal", false, String(error).slice(0, 1200));
  await shot("fatal");
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 1));
  await s.browser.close();
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
