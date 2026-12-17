import {mkdirSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {formulaWorkbook} from "./e2e-fixture.ts";
import fixture from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🪟️viewer-cell-window/viewport-workload.json" with {type: "json"};

const serve = process.argv[2] ?? "http://127.0.0.1:6072/";
const shared = process.argv.includes("--shared-strings");
const expanded = process.argv.includes("--expanded");
const workload = expanded ? {...fixture, ...fixture.expanded} : fixture;
const prefix = shared ? workload.sharedTextPrefix : "";
const caseName = shared ? "viewport-text-workload" : "viewport-workload";
const out = join(import.meta.dir, "🗑️generated", expanded ? `${caseName}-expanded` : caseName);
const name = shared ? "Viewport Text.xlsx" : "Viewport.xlsx";
const file = join(out, name);
const wasmMode = process.env.SEMIO_XLSX_TEST_LOW_MEMORY === "1" ? "baseline" : "default";
const resultPrefix = process.env.SEMIO_XLSX_TEST_RESULT_PREFIX?.replace(/[^a-z0-9-]/gi,"-") ?? "viewport";
const sharedEntries = shared ? [] as string[] : undefined;
const rows = Array.from({length: workload.rows}, (_, index) => {
  const row = index + 1;
  const cells = Array.from(workload.columns, (column, columnIndex) => {
    if (!sharedEntries) return `<c r="${column}${row}"><v>${row + columnIndex}</v></c>`;
    const ordinal = sharedEntries.length;
    sharedEntries.push(`${prefix}${row} · ${column}`);
    return `<c r="${column}${row}" t="s"><v>${ordinal}</v></c>`;
  }).join("");
  return `<row r="${row}">${cells}</row>`;
}).join("");
const bytes = formulaWorkbook(rows, sharedEntries);
mkdirSync(out, {recursive: true});
writeFileSync(file, bytes);
if (process.argv.includes("--fixture-only")) process.exit(0);

const {session} = await import("./e2e-harness.ts");
const s = await session("en", serve, out);
const {page, record, waitFor} = s;
const grid = page.getByRole("grid", {name: "Calc", exact: true}).first();
const times: number[] = [];
let bootMilliseconds: number | null = null;
let openMilliseconds: number | null = null;
let openTiming: Awaited<ReturnType<typeof s.openViaPicker>>["timing"] | null = null;
const rendered = () => grid.locator('input[aria-label^="A"]').evaluateAll(controls =>
  controls.map(control => {
    const input = control as HTMLInputElement;
    return {row: Number(input.ariaLabel?.slice(1)), value: input.value};
  })
);
const rowLimit = Math.min(workload.rows / 4, 128);
const correct = (cells: Awaited<ReturnType<typeof rendered>>) =>
  cells.length > 0 && cells.length < rowLimit && cells.every(({row, value}) => value === (shared ? `${prefix}${row} · A` : String(row)));

try {
  const bootStarted = performance.now();
  await s.boot();
  bootMilliseconds = Math.round(performance.now() - bootStarted);
  const began = performance.now();
  const app = process.argv.includes("--direct-picker") ? "s.stdio.xlsx@ecma-376/transitional#editor" : undefined;
  const opened = await s.openViaPicker(bytes, name, 1, app);
  openTiming = opened.timing;
  record("file-open", opened.opened.length > 0, JSON.stringify({notes:opened.notes, timing:openTiming}));
  if (!opened.opened.length) throw new Error("worksheet import did not produce a usable workbook");
  const ready = await waitFor(120_000, async () => await grid.isVisible() && correct(await rendered()));
  openMilliseconds = Math.round(performance.now() - began);
  record("initial-viewport", !!ready, `open ${openMilliseconds} ms, worksheet ${workload.rows} rows`);
  if (!ready) throw new Error("worksheet viewport unavailable");
  await grid.locator('[data-slot="table-window-scroll"]').hover();
  for (let turn = 0; turn < workload.samples; turn += 1) {
    const first = (await rendered())[0]!.row;
    const began = performance.now();
    await page.mouse.wheel(0, workload.wheelPixels);
    const newRow = await page.waitForFunction(({first, rowLimit, prefix}) => {
      const grid = document.querySelector('[role="grid"][aria-label="Calc"]');
      const inputs = Array.from(grid?.querySelectorAll<HTMLInputElement>('input[aria-label^="A"]') ?? []);
      const row = Number(inputs[0]?.ariaLabel?.slice(1));
      return row > first && inputs.length < rowLimit && inputs.every(input => {
        const rowLabel = input.ariaLabel?.slice(1);
        return input.value === (prefix ? `${prefix}${rowLabel} · A` : rowLabel);
      }) ? row : null;
    }, {first, rowLimit, prefix}, {timeout: 12_000}).then(async handle => {
      try { return await handle.jsonValue(); }
      finally { await handle.dispose(); }
    }, () => null);
    const elapsed = Math.round(performance.now() - began);
    times.push(elapsed);
    const changed = record(`scroll-${turn + 1}`, newRow !== null, `first row ${first} → ${newRow ?? "unchanged"}, ${elapsed} ms`);
    if (!changed) throw new Error("scroll did not publish the correct new viewport");
  }
  const scroller = grid.locator('[data-slot="table-window-scroll"]');
  for (const check of workload.checks) {
    const row = Number(check.cell.replace(/^[A-Z]+/u, ""));
    const column = check.cell.replace(/[0-9]+$/u, "");
    const expected = shared ? `${prefix}${row} · ${column}` : String(check.value);
    await scroller.evaluate((element, row) => {
      const rowHeight = Number.parseFloat(getComputedStyle(element).scrollPaddingTop);
      element.scrollTo({top:Math.max(0, row - 3) * rowHeight});
    }, row);
    const input = grid.getByRole("textbox", {name:check.cell, exact:true});
    const correctValue = await waitFor(15_000, async () => {
      const value = await input.inputValue({timeout:300}).catch(() => undefined);
      return value === expected ? value : null;
    });
    if (!record(`jump:${check.cell}`, correctValue === expected, JSON.stringify(correctValue))) {
      throw new Error(`worksheet did not render ${check.cell}`);
    }
  }
  record("faults", s.faults.length === 0, JSON.stringify(s.faults));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  await s.shot("fatal");
} finally {
  const sorted = times.slice().sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  const medianScrollMilliseconds = sorted.length === 0 ? null
    : sorted.length % 2 ? sorted[middle]!
    : (sorted[middle - 1]! + sorted[middle]!) / 2;
  writeFileSync(join(out, `${resultPrefix}-verdicts-${wasmMode}.json`), JSON.stringify({
    serve, workload, shared, wasmMode, bootMilliseconds, openMilliseconds, openTiming,
    scrollMilliseconds: times, medianScrollMilliseconds,
    maximumScrollMilliseconds: sorted.at(-1) ?? null, verdicts: s.verdicts,
  }, null, 2));
  await s.browser.close();
  process.exitCode = s.verdicts.every(verdict => verdict.status === "pass") ? 0 : 1;
}
