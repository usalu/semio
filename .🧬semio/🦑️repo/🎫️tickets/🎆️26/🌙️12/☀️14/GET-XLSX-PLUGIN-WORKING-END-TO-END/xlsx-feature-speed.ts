/** ⏱️ The speed part of the feature run: open, first paint, typing, commit, scrolling and save at 1 000 and 100 000 cells, each with the page's own record of what
 * happened meanwhile (worker messages, long tasks, performance measures), so that a slow step names its cause. Written as `speed.json` and as a table into
 * `browser-1223.md`.
 * @see ./xlsx-feature-run.ts */
import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { editorId, inBrowser, type Seat } from "./xlsx-user-grid.ts";
import { position, rowCells, workbook, type Locale } from "./xlsx-user-workbook.ts";
import { readSpeedCellPaintV1 } from "./xlsx-speed-paint.ts";

export type Timeline = Readonly<{ longestTasks: readonly number[]; workerMessages: number; kinds: Readonly<Record<string, number>>; slowestGaps: readonly string[]; measures: readonly string[] }>;
export type SpeedRow = { locale: Locale; cells: number; step: string; milliseconds: number; timeline?: Timeline };

/** 🔬️ Records, inside the page, every worker message and long task with its time. */
function probe(): void {
  const log: { at: number; way: string; kind: string; duration?: number }[] = [];
  (window as unknown as { __speed: typeof log }).__speed = log;
  const kind = (value: unknown): string => {
    if (typeof value !== "object" || value === null) return typeof value;
    const held = value as Record<string, unknown>;
    return String(held.kind ?? held.type ?? held.tag ?? Object.keys(held)[0] ?? "object");
  };
  const Native = window.Worker;
  window.Worker = class extends Native {
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      this.addEventListener("message", (event) => log.push({ at: performance.now(), way: "from", kind: kind(event.data) }));
    }
    postMessage(...args: unknown[]): void {
      log.push({ at: performance.now(), way: "to", kind: kind(args[0]) });
      (Native.prototype.postMessage as (...values: unknown[]) => void).apply(this, args);
    }
  } as typeof Worker;
  new PerformanceObserver((list) => {
    for (const entry of list.getEntries()) log.push({ at: entry.startTime, way: "task", kind: "longtask", duration: entry.duration });
  }).observe({ entryTypes: ["longtask"] });
}

const now = (j: Seat) => j.page.evaluate(() => performance.now());

/** 🧾️ What happened in the page between two of its own times: the long tasks, the messages by kind and the largest silences with what ended them. */
const timeline = (j: Seat, from: number, to: number): Promise<Timeline> =>
  j.page.evaluate(([start, end]) => {
    const all = (window as unknown as { __speed?: { at: number; way: string; kind: string; duration?: number }[] }).__speed ?? [];
    const within = all.filter((entry) => entry.at >= start! && entry.at <= end!).sort((a, b) => a.at - b.at);
    const kinds: Record<string, number> = {};
    for (const entry of within) kinds[`${entry.way} ${entry.kind}`] = (kinds[`${entry.way} ${entry.kind}`] ?? 0) + 1;
    const gaps = within.map((entry, index) => ({ wait: entry.at - (index === 0 ? start! : within[index - 1]!.at), ends: `${entry.way} ${entry.kind}`, at: entry.at - start! }));
    return {
      longestTasks: within.filter((entry) => entry.way === "task").map((entry) => Math.round(entry.duration!)).sort((a, b) => b - a).slice(0, 5),
      workerMessages: within.filter((entry) => entry.way !== "task").length,
      kinds,
      slowestGaps: gaps.sort((a, b) => b.wait - a.wait).slice(0, 5).map((gap) => `${Math.round(gap.wait)} ms until "${gap.ends}" at ${Math.round(gap.at)} ms`),
      measures: performance.getEntriesByType("measure").filter((entry) => entry.startTime + entry.duration >= start! && entry.startTime <= end! && entry.name.startsWith("semio.")).slice(-20).map((entry) => `${entry.name} ${Math.round(entry.duration)} ms ${JSON.stringify((entry as PerformanceMeasure).detail ?? null).slice(0, 300)}`),
    };
  }, [from, to] as const);

/** 🖌️ Records the first frame displaying the expected value at the live worksheet address. */
async function painted(j: Seat, sheet: string, reference: string, wanted: string): Promise<number> {
  const { row, column } = position(reference);
  try {
    const paint = await j.page.waitForFunction(readSpeedCellPaintV1, { sheet, row: row - 1, column, wanted }, { timeout: 120_000 });
    return await paint.jsonValue() as number;
  } catch (error) {
    throw new Error(`${sheet}!${reference} displays ${JSON.stringify(await j.shown(sheet, reference))}, expected ${JSON.stringify(wanted)}`, { cause: error });
  }
}

/** 🏁️ One speed journey over a workbook of `rows` × 10 numbers. */
export const speed = (rows: number, record: SpeedRow[]) =>
  inBrowser(async (j) => {
    const sheet = "Speed", cells = rows * 10;
    const add = (step: string, milliseconds: number, happened?: Timeline) => {
      record.push({ locale: j.locale, cells, step, milliseconds: Math.round(milliseconds), ...(happened ? { timeline: happened } : {}) });
      j.record(`speed ${cells} ${step}`, milliseconds);
    };
    await j.step(`speed at ${cells} cells`, async () => {
      await j.page.addInitScript(probe);
      const bytes = workbook([{ name: sheet, cells: rowCells(Array.from({ length: rows }, (_, row) => Array.from({ length: 10 }, (_, column) => row * 10 + column))) }]);
      await j.s.boot();
      const chosen = performance.now();
      const opened = await j.s.openViaPicker(bytes, "Speed.xlsx", 1, editorId);
      await j.grid(sheet).waitFor({ timeout: 300_000 });
      add("open: file chosen to grid", performance.now() - opened.chosenAt);
      await painted(j, sheet, "A1", "0");
      add("first paint of the first cell", performance.now() - (opened.chosenAt ?? chosen));
      await j.select(sheet, "B2");
      await j.editor(sheet, "B2");
      let from = await now(j);
      await j.page.keyboard.type("7");
      add("key to painted cell", (await painted(j, sheet, "B2", "7")) - from, await timeline(j, from, await now(j)));
      await j.page.keyboard.press("Escape");
      for (const [step, reference, typed, shown] of [
        ["commit of a number", "B3", "41", "41"],
        ["commit of the first formula", "B4", "=A1+A2", "10"],
        ["commit of the second formula", "B5", "=A1+A3", "20"],
        ["commit of a number after formulas", "B6", "43", "43"],
      ] as const) {
        await j.select(sheet, reference);
        await j.editor(sheet, reference);
        await j.page.keyboard.type(typed);
        from = await now(j);
        await j.page.keyboard.press("Enter");
        const at = await painted(j, sheet, reference, shown);
        add(step, at - from, await timeline(j, from, at));
      }
      const total = Array.from({ length: Math.min(rows, 100) }, (_, row) => row * 10).reduce((sum, value) => sum + value, 0);
      await j.select(sheet, "C1");
      await j.editor(sheet, "C1");
      await j.page.keyboard.type(`=SUM(A1:A${Math.min(rows, 100)})`);
      from = await now(j);
      await j.page.keyboard.press("Enter");
      let at = await painted(j, sheet, "C1", String(total));
      add("commit of a SUM over 100 rows", at - from, await timeline(j, from, at));
      await j.select(sheet, "A2");
      await j.editor(sheet, "A2");
      await j.page.keyboard.type("1010");
      from = await now(j);
      await j.page.keyboard.press("Enter");
      at = await painted(j, sheet, "C1", String(total + 1000));
      add("edit under a SUM until the sum shows it", at - from, await timeline(j, from, at));
      const scroller = j.scroller(sheet);
      await scroller.hover();
      const viewport = () => scroller.evaluate(element => {
        const top = element.getBoundingClientRect().top;
        const row = Array.from(element.querySelectorAll<HTMLElement>("[data-table-row-index]")).find(
          candidate => candidate.getBoundingClientRect().bottom > top + 1,
        );
        return { first: Number(row?.dataset.tableRowIndex ?? -1), offset: element.scrollTop, extent: element.scrollHeight - element.clientHeight };
      });
      for (let step = 1; step <= 3; step += 1) {
        const before = await viewport();
        const distance = Math.min(700, Math.floor((before.extent - before.offset) / (4 - step)));
        assert(distance > 0, "the worksheet must have enough scrollable rows for the measurement");
        from = await now(j);
        const started = performance.now();
        await j.page.mouse.wheel(0, distance);
        let after = await viewport();
        while ((after.offset <= before.offset || after.first <= before.first) && performance.now() - started < 60_000) {
          await j.page.evaluate(() => new Promise(requestAnimationFrame));
          after = await viewport();
        }
        assert(after.offset > before.offset && after.first > before.first,
          `the grid scroll did not move the visible rows: ${JSON.stringify({ before, after })}`);
        add(`scroll step ${step}`, performance.now() - started, await timeline(j, from, await now(j)));
      }
      await j.page.evaluate(() => document.addEventListener("click", (event) => void (event.isTrusted && ((window as unknown as { __clicks?: number[] }).__clicks ??= []).push(Date.now())), { capture: true }));
      from = await now(j);
      let arrived = 0;
      j.page.once("download", () => (arrived = Date.now()));
      await j.s.clickAction("saveArtifactFile");
      for (let wait = 0; arrived === 0 && wait < 3_000; wait += 1) await j.page.waitForTimeout(20);
      assert(arrived > 0, "no download after Save File");
      add("save: click to download", arrived - (await j.page.evaluate((until) => Math.max(...((window as unknown as { __clicks?: number[] }).__clicks ?? []).filter((at) => at <= until)), arrived)), await timeline(j, from, await now(j)));
    });
  });

/** 📊️ Writes the measurements as JSON and as the speed table of the report, replacing the table of an earlier run. */
export function writeSpeed(measured: readonly SpeedRow[], directory: string): void {
  const file = join(directory, "speed.json");
  const earlier = existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")) as SpeedRow[]) : [];
  const record = [...earlier.filter((old) => !measured.some((row) => row.locale === old.locale && row.cells === old.cells)), ...measured];
  writeFileSync(file, `${JSON.stringify(record, null, 2)}\n`);
  const keys = [...new Set(record.map((row) => `${row.cells}\t${row.step}`))];
  const locales = [...new Set(record.map((row) => row.locale))];
  const rows = keys.map((key) => {
    const [cells, step] = key.split("\t");
    const found = locales.map((locale) => record.find((row) => row.locale === locale && `${row.cells}\t${row.step}` === key));
    return `| ${cells} | ${step} | ${found.map((row) => row?.milliseconds ?? "-").join(" | ")} | ${found[0]?.timeline?.slowestGaps[0] ?? ""} |`;
  });
  const table = `<!-- speed -->\n## Speed, measured by \`xlsx-feature-run.ts\` (milliseconds)\n\n| Cells | Step | ${locales.join(" | ")} | Longest silence |\n| --- | --- | ${locales.map(() => "---").join(" | ")} | --- |\n${rows.join("\n")}\n<!-- /speed -->\n`;
  const report = join(import.meta.dir, "browser-1223.md");
  const text = readFileSync(report, "utf8");
  const held = /<!-- speed -->[\s\S]*?<!-- \/speed -->\n/u;
  writeFileSync(report, held.test(text) ? text.replace(held, () => table) : `${text}\n${table}`);
}
