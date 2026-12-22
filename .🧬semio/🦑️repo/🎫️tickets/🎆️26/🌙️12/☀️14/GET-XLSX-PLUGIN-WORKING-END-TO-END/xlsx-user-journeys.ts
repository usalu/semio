/** 🧑‍💻 What a spreadsheet user does, proven in a real browser against a served XLSX pane, in English and German: number formats in editor and viewer, localized typing and clipboard, bulk paste and cut with undo and redo, a long formula chain, arrays, history, save and reopen, a large workbook, and the window-model journey.
 * Usage: `bun xlsx-user-journeys.ts [en] [de] [--url=http://127.0.0.1:6272/] [--only=name,name] [--list]`; each journey owns a fresh browser and workbook, so any subset runs in any order.
 * Screenshots, saved workbooks and `results.json` (verdicts and duration measurements without limits) go to `🗑️generated/user-journeys`.
 * @see ./browser-journeys.md
 * @see ./xlsx-user-journeys.json */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { matrix, root, session } from "./xlsx-window-model-harness.ts";
import { bulkBlock, chainWorkbook, columnName, fixture, formatsWorkbook, largeWorkbook, occupiedCells, oracle, position, tabSeparated, workbook, type Expectation, type Locale, type Value } from "./xlsx-user-workbook.ts";

const args = process.argv.slice(2);
const option = (name: string) => args.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
const url = option("url") ?? process.env.XLSX_PANE_URL ?? "http://127.0.0.1:6272/";
const generated = join(import.meta.dir, "🗑️generated", "user-journeys");
const editorId = "s.stdio.xlsx@ecma-376/transitional#editor";
const viewerId = "s.stdio.xlsx@ecma-376/transitional#viewer";
const mod = process.platform === "darwin" ? "Meta" : "Control";
const deadline = Number(process.env.XLSX_JOURNEY_TIMEOUT_MS ?? 20 * 60_000);
const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
const arrayLineLabel = { en: "Array formula for", de: "Matrixformel für" } as const;

type Verdict = { locale: Locale; journey: string; step: string; status: "pass" | "fail"; detail: string };
type Measurement = { locale: Locale; journey: string; name: string; milliseconds: number };
const verdicts: Verdict[] = [];
const measurements: Measurement[] = [];

async function until<T>(ms: number, probe: () => Promise<T | null | false | undefined>): Promise<T | null> {
  const end = Date.now() + ms;
  for (;;) {
    const value = await probe();
    if (value) return value;
    if (Date.now() >= end) return null;
    await new Promise(resolve => setTimeout(resolve, 50));
  }
}

/** 🪑️ One browser session of one journey with its grid, clipboard, file and history gestures. */
async function seat(locale: Locale, journey: string, out: string) {
  const s = await session(locale, url, out);
  const { page } = s;
  const alerts: string[] = [];
  await page.exposeFunction("__journeyAlert", (line: string) => { if (!alerts.includes(line)) alerts.push(line); });
  await page.addInitScript(() => {
    new MutationObserver(() => {
      for (const element of document.querySelectorAll('[data-semio-transient-notice][role="alert"]')) (window as unknown as { __journeyAlert: (line: string) => void }).__journeyAlert(`${element.getAttribute("data-notice-code") ?? ""}|${(element.textContent ?? "").trim().slice(0, 240)}`);
    }).observe(document, { childList: true, subtree: true, characterData: true, attributes: true });
  });
  page.on("console", message => { if (message.type() === "error" && !matrix.NOISE.test(message.text()) && !message.text().includes("[stallprobe]")) s.faults.push(`console.error: ${message.text().slice(0, 300)}`); });
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(url).origin });

  let shots = 0, seenFaults = 0;
  const shot = (name: string) => s.shot(`${String(++shots).padStart(2, "0")}-${name.replace(/\W+/gu, "-")}`);
  const step = async (name: string, run: () => Promise<string | void>) => {
    try {
      const detail = (await run()) ?? "";
      assert.deepEqual([s.faults.slice(seenFaults), alerts], [[], []], "a console error, page fault or shell fault toast was raised");
      verdicts.push({ locale, journey, step: name, status: "pass", detail });
      console.log(`[${journey} ${locale}] PASS ${name} ${detail}`);
    } catch (error) {
      seenFaults = s.faults.length;
      await shot(`FAIL-${name}`);
      const detail = `${error instanceof Error ? error.message : String(error)} | notices ${JSON.stringify((await s.notices().catch(() => [])).slice(-4))}`.slice(0, 2000);
      verdicts.push({ locale, journey, step: name, status: "fail", detail });
      console.log(`[${journey} ${locale}] FAIL ${name} ${detail}`);
      throw error;
    }
  };
  const measure = (name: string, started: number) => { measurements.push({ locale, journey, name, milliseconds: Math.round(performance.now() - started) }); };

  const grid = (sheet: string) => page.getByRole("grid", { name: sheet, exact: true }).first();
  const scroller = (sheet: string) => grid(sheet).locator('[data-slot="table-window-scroll"]');
  const cell = (sheet: string, ref: string) => {
    const { row, column } = position(ref);
    return grid(sheet).locator(`[data-table-row-index="${row - 1}"] [data-table-column-index="${column}"]`);
  };
  const field = (sheet: string, ref: string) => cell(sheet, ref).locator("input, textarea").first();
  const reveal = async (sheet: string, ref: string) => {
    if ((await cell(sheet, ref).count()) > 0) return;
    let jumped = false;
    const found = await until(30_000, async () => {
      if ((await cell(sheet, ref).count()) > 0) return true;
      await scroller(sheet).evaluate((element, { row, column, jumped }) => {
        const height = Number.parseFloat(getComputedStyle(element).scrollPaddingTop) || 24;
        const rows = [...element.querySelectorAll("[data-table-row-index]")].map(node => Number(node.getAttribute("data-table-row-index")));
        if (!jumped) element.scrollTop = Math.max(0, row - 3) * height;
        else if (rows.length && !rows.includes(row - 1)) element.scrollTop += (Math.min(...rows) > row - 1 ? -1 : 1) * element.clientHeight / 2;
        const header = element.querySelector(`[role="columnheader"][data-table-column-index="${column}"]`);
        if (header) header.scrollIntoView({ block: "nearest", inline: "nearest" });
        else element.scrollLeft = column > 3 ? element.scrollWidth : 0;
      }, { ...position(ref), jumped });
      jumped = true;
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve, 100))));
      return false;
    });
    assert(found, `${sheet}!${ref} never scrolls into the grid`);
  };
  const shown = async (sheet: string, ref: string) => {
    if ((await field(sheet, ref).count()) > 0) return field(sheet, ref).inputValue({ timeout: 2_000 }).catch(() => null);
    return cell(sheet, ref).innerText({ timeout: 2_000 }).then(text => text.trim(), () => null);
  };
  const blur = () => page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
  const expectCells = async (sheet: string, expected: Record<string, string>, message: string, ms = 60_000) => {
    await blur();
    const actual: Record<string, string | null> = {};
    for (const [ref, text] of Object.entries(expected)) {
      await reveal(sheet, ref);
      const found = await until(ms, async () => (actual[ref] = await shown(sheet, ref)) === text);
      assert(found, `${message}: ${sheet}!${ref} shows ${JSON.stringify(actual[ref])}, expected ${JSON.stringify(text)}`);
    }
  };
  const expectDraft = async (sheet: string, ref: string, text: string) => {
    await reveal(sheet, ref);
    await field(sheet, ref).focus({ timeout: 10_000 });
    let actual: string | null = null;
    const found = await until(15_000, async () => (actual = await shown(sheet, ref)) === text);
    await blur();
    assert(found, `${sheet}!${ref} edits ${JSON.stringify(actual)}, expected ${JSON.stringify(text)}`);
  };
  const type = async (sheet: string, ref: string, text: string, result = text) => {
    await reveal(sheet, ref);
    const input = field(sheet, ref);
    await input.click({ timeout: 15_000 });
    await input.fill(text);
    const started = performance.now();
    await input.press("Enter");
    const committed = await until(60_000, async () => (await input.getAttribute("data-draft-dirty", { timeout: 1_000 }).catch(() => "?")) === null);
    assert(committed, `${sheet}!${ref} never commits ${JSON.stringify(text)}`);
    measure(`edit ${ref}`, started);
    await blur();
    await expectCells(sheet, { [ref]: result }, `typing ${JSON.stringify(text)}`);
  };
  const pick = async (sheet: string, from: string, to = from) => {
    for (const [ref, modifiers] of [[from, []], ...(to === from ? [] : [[to, ["Shift"]]])] as [string, "Shift"[]][]) {
      await reveal(sheet, ref);
      await cell(sheet, ref).click({ modifiers, timeout: 15_000 });
      assert(await until(15_000, async () => (await cell(sheet, ref).getAttribute("aria-selected")) === "true"), `${sheet}!${ref} is not picked`);
    }
    await blur();
  };
  const chord = async (keys: string) => { await blur(); await page.keyboard.press(`${mod}+${keys}`); };
  const undo = () => chord("z");
  const redo = () => chord("Shift+z");
  const setClipboard = (text: string) => page.evaluate(value => navigator.clipboard.writeText(value), text);
  const expectClipboard = async (expected: string, message: string) => {
    let actual = "";
    const found = await until(20_000, async () => (actual = (await page.evaluate(() => navigator.clipboard.readText())).replace(/\r\n?/gu, "\n").replace(/\n$/u, "")) === expected);
    assert(found, `${message}: clipboard holds ${JSON.stringify(actual.slice(0, 200))}, expected ${JSON.stringify(expected.slice(0, 200))}`);
  };
  const save = async (name: string, expectation: Expectation) => {
    const path = join(out, name);
    const saved = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, path, 180_000);
    assert(saved.ok, `Save File downloads ${name}: ${JSON.stringify(saved.notes)}`);
    oracle(path, expectation);
    return path;
  };
  const open = async (bytes: Uint8Array, name: string, sheet: string, first: Record<string, string>) => {
    await s.boot();
    assert.deepEqual(s.verdicts.filter(verdict => verdict.status === "fail"), []);
    const started = performance.now();
    const opened = await s.openViaPicker(bytes, name, 1, editorId);
    assert(opened.opened.length > 0, `${name} does not open: ${JSON.stringify(opened.notes)}`);
    assert(await until(180_000, async () => (await page.locator(`[id="playground.navbar.roles.editor"][data-app-id=${JSON.stringify(editorId)}]`).isVisible()) && (await grid(sheet).isVisible())), `the editor shows no grid named ${sheet}`);
    measure("open", started);
    await expectCells(sheet, first, "first render", 120_000);
    measure("first render", started);
  };
  return { s, page, locale, out, step, shot, measure, grid, scroller, cell, field, reveal, shown, blur, expectCells, expectDraft, type, pick, chord, undo, redo, setClipboard, expectClipboard, save, open };
}

type Seat = Awaited<ReturnType<typeof seat>>;
type Run = (locale: Locale, journey: string, out: string) => Promise<void>;

/** 💺️ Runs a journey body in a fresh browser and closes it whatever happens. */
const inBrowser = (body: (j: Seat) => Promise<void>): Run => async (locale, journey, out) => {
  const j = await seat(locale, journey, out);
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    await Promise.race([body(j), new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error(`journey exceeded ${deadline} ms`)), deadline); })]);
  } catch (error) {
    await j.shot("journey-stopped");
    throw error;
  } finally {
    clearTimeout(timer);
    await j.s.browser.close();
  }
};

const column = (name: string, rows: readonly Record<Locale, string>[], locale: Locale) => Object.fromEntries(rows.map((row, index) => [`${name}${index + 1}`, row[locale]]));
const formatCells = (locale: Locale) => ({ ...column("A", fixture.formats, locale), ...column("B", fixture.formats, locale), ...column("C", fixture.results, locale) });
const localized = (locale: Locale, value: Value) => (typeof value === "number" && locale === "de" ? String(value).replace(".", ",") : String(value));
const blankWorkbook = (name: string) => workbook([{ name, cells: [{ ref: "E1", value: "start" }] }]);

const journeys: Record<string, Run> = {
  formats: inBrowser(async j => {
    const sheet = "Formats", { reformatted, formats } = fixture;
    await j.step("editor shows every number, date and time format and the cached formula results", async () => {
      await j.open(formatsWorkbook(), "Formats.xlsx", sheet, formatCells(j.locale));
      await j.shot("editor");
    });
    await j.step("a focused formatted cell edits its plain value and a formula its expression", async () => {
      await j.expectDraft(sheet, "A1", localized(j.locale, formats[0]!.value));
      await j.expectDraft(sheet, "B1", "=A1");
    });
    await j.step("copy puts the unformatted value in the caller's notation on the clipboard", async () => {
      await j.pick(sheet, "A2");
      await j.chord("c");
      await j.expectClipboard(localized(j.locale, formats[1]!.value), "copying A2");
    });
    await j.step("typing keeps the format, recalculates the formula and saves both", async () => {
      await j.type(sheet, "A1", reformatted.typed[j.locale], reformatted[j.locale]);
      await j.expectCells(sheet, { B1: reformatted[j.locale] }, "the formula follows");
      await j.save("formats.xlsx", {
        sheetNames: [sheet],
        cells: { [`${sheet}!A1`]: reformatted.value, [`${sheet}!B1`]: "=A1", [`${sheet}!A2`]: formats[1]!.value },
        cached: { [`${sheet}!B1`]: reformatted.value },
        numberFormats: Object.fromEntries(formats.flatMap((format, index) => [[`${sheet}!A${index + 1}`, format.code], [`${sheet}!B${index + 1}`, format.code]])),
      });
    });
  }),

  viewer: inBrowser(async j => {
    const sheet = "Formats";
    await j.step("the viewer shows formatted values and formula results and offers no editing", async () => {
      await j.open(formatsWorkbook(), "Viewed formats.xlsx", sheet, { A1: fixture.formats[0]![j.locale] });
      const started = performance.now();
      await j.page.locator('[id="playground.navbar.roles.viewer"]').click({ timeout: 15_000 });
      assert(await until(120_000, () => j.page.locator(`[id="playground.navbar.roles.viewer"][data-app-id=${JSON.stringify(viewerId)}]`).isVisible()), "the viewer program does not take over");
      assert(await until(60_000, () => j.grid(sheet).isVisible()), "the viewer shows no grid");
      await j.expectCells(sheet, { A1: fixture.formats[0]![j.locale] }, "viewer first render", 120_000);
      j.measure("viewer first render", started);
      await j.expectCells(sheet, formatCells(j.locale), "viewer");
      assert.equal(await j.grid(sheet).locator('input:not([readonly]), textarea:not([readonly]), [contenteditable="true"]').count(), 0, "the viewer grid has an editable field");
      await j.reveal(sheet, "A1");
      await j.shot("viewer");
    });
  }),

  localized: inBrowser(async j => {
    const sheet = "Input", expected = fixture.localized[j.locale];
    const typed = Object.fromEntries(expected.typed.map((entry, index) => [`A${index + 1}`, entry.shown]));
    const pasted = Object.fromEntries(expected.pastedShown.map((text, index) => [`${columnName(index)}10`, text]));
    await j.step("typed decimals, booleans and text follow the input language", async () => {
      await j.open(blankWorkbook(sheet), "Input.xlsx", sheet, { E1: "start" });
      for (const [index, entry] of expected.typed.entries()) await j.type(sheet, `A${index + 1}`, entry.text, entry.shown);
    });
    await j.step("pasted tab-separated text is read in the input language", async () => {
      await j.pick(sheet, "A10");
      await j.setClipboard(tabSeparated(expected.pasted));
      const started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, pasted, "paste");
      j.measure("paste 3 cells", started);
      await j.expectDraft(sheet, "C10", "=A10+B10");
      await j.shot("pasted");
    });
    await j.step("copy gives the text back in the input language", async () => {
      await j.pick(sheet, "A10", "C10");
      await j.chord("c");
      await j.expectClipboard(expected.copied, "copying A10:C10");
    });
    await j.step("the saved file stores numbers, booleans and text by their kind", async () => {
      await j.expectCells(sheet, typed, "typed cells after the paste");
      await j.save("localized.xlsx", {
        sheetNames: [sheet],
        cells: {
          ...Object.fromEntries(expected.typed.map((entry, index) => [`${sheet}!A${index + 1}`, entry.value])),
          ...Object.fromEntries(expected.pastedValues.map((value, index) => [`${sheet}!${columnName(index)}10`, value])),
          [`${sheet}!E1`]: "start",
        },
        cached: { [`${sheet}!C10`]: 3.75 },
        exactSheets: [sheet],
      });
    });
  }),

  bulk: inBrowser(async j => {
    const sheet = "Bulk", { rows, columns, cutRows, cutColumns } = fixture.bulk;
    const block = bulkBlock(j.locale), before = occupiedCells();
    const last = block[rows - 1]![columns - 1]!;
    const cells = (entries: { ref: string; value?: Value }[]) => Object.fromEntries(entries.map(entry => [`${sheet}!${entry.ref}`, entry.value!]));
    const inCut = (ref: string) => position(ref).row <= cutRows && position(ref).column < cutColumns;
    const flat = block.flat();
    const corners = Object.fromEntries([block[0]![0]!, block[0]![columns - 1]!, block[rows - 1]![0]!, last].map(entry => [entry.ref, entry.text]));
    const original = { A1: String(before[0]!.value), C1: "", [last.ref]: "" };
    const cutCorner = `${columnName(cutColumns - 1)}${cutRows}`, outside = `${columnName(cutColumns)}1`;
    const emptied = { A1: "", [cutCorner]: "", [outside]: block[0]![cutColumns]!.text, [last.ref]: last.text };
    await j.step(`pasting ${rows} × ${columns} cells overwrites and inserts`, async () => {
      await j.open(workbook([{ name: sheet, cells: before }]), "Bulk.xlsx", sheet, { A1: original.A1 });
      await j.pick(sheet, "A1");
      await j.setClipboard(tabSeparated(block.map(row => row.map(entry => entry.text))));
      const started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, { [last.ref]: last.text }, "paste", 180_000);
      j.measure(`paste ${rows * columns} cells`, started);
      await j.expectCells(sheet, corners, "pasted corners");
      await j.shot("pasted");
      await j.save("pasted.xlsx", { sheetNames: [sheet], cells: cells(flat), exactSheets: [sheet] });
    });
    await j.step("one undo takes the whole paste back and one redo returns it", async () => {
      let started = performance.now();
      await j.undo();
      await j.expectCells(sheet, original, "undo of the paste", 180_000);
      j.measure("undo paste", started);
      await j.save("paste-undone.xlsx", { sheetNames: [sheet], cells: cells(before), exactSheets: [sheet] });
      started = performance.now();
      await j.redo();
      await j.expectCells(sheet, corners, "redo of the paste", 180_000);
      j.measure("redo paste", started);
      await j.save("paste-redone.xlsx", { sheetNames: [sheet], cells: cells(flat), exactSheets: [sheet] });
    });
    await j.step(`cut clears ${cutRows} × ${cutColumns} cells and publishes them`, async () => {
      await j.pick(sheet, "A1", cutCorner);
      const started = performance.now();
      await j.chord("x");
      await j.expectCells(sheet, emptied, "cut", 120_000);
      j.measure(`cut ${cutRows * cutColumns} cells`, started);
      await j.expectClipboard(tabSeparated(block.slice(0, cutRows).map(row => row.slice(0, cutColumns).map(entry => entry.text))), "cut");
      await j.shot("cut");
      await j.save("cut.xlsx", { sheetNames: [sheet], cells: cells(flat.filter(entry => !inCut(entry.ref))), exactSheets: [sheet] });
    });
    await j.step("undo restores the cut cells and redo clears them again", async () => {
      await j.undo();
      await j.expectCells(sheet, { A1: block[0]![0]!.text, [cutCorner]: block[cutRows - 1]![cutColumns - 1]!.text }, "undo of the cut", 120_000);
      await j.redo();
      await j.expectCells(sheet, emptied, "redo of the cut", 120_000);
    });
    await j.step("clearing one cell by typing nothing is undoable", async () => {
      await j.type(sheet, outside, "");
      await j.undo();
      await j.expectCells(sheet, { [outside]: block[0]![cutColumns]!.text }, "undo of the cleared cell");
    });
    await j.step("cut and pasted-back cells survive a save", async () => {
      await j.pick(sheet, "A1");
      await j.chord("v");
      await j.expectCells(sheet, corners, "pasting the cut block back", 120_000);
      await j.save("cut-pasted-back.xlsx", { sheetNames: [sheet], cells: cells(flat), exactSheets: [sheet] });
    });
  }),

  chain: inBrowser(async j => {
    const sheet = "Chain", { links, seed, edited } = fixture.chain;
    const head = String(links - 1 + edited);
    await j.step(`editing the seed of a ${links}-link forward chain recalculates its head`, async () => {
      await j.open(chainWorkbook(), "Chain.xlsx", sheet, { A1: "=A2+1", B1: String(seed) });
      const started = performance.now();
      await j.type(sheet, "B1", String(edited));
      await j.expectCells(sheet, { A1: head }, "the chain head", 240_000);
      j.measure(`recalculate ${links} links`, started);
      await j.expectCells(sheet, { [`A${links}`]: String(edited) }, "the chain tail");
      await j.shot("tail");
      await j.save("chain.xlsx", { sheetNames: [sheet], cells: { [`${sheet}!B1`]: edited, [`${sheet}!A1`]: "=A2+1" }, cached: { [`${sheet}!A1`]: links - 1 + edited, [`${sheet}!A${links}`]: edited } });
    });
    await j.step("the workbook still takes edits and undo after the long recalculation", async () => {
      await j.undo();
      await j.expectCells(sheet, { B1: String(seed) }, "undo of the seed", 240_000);
    });
  }),

  arrays: inBrowser(async j => {
    const sheet = "Array", { source, formula, range, results, dynamic, dynamicRange } = fixture.array;
    const present = Object.fromEntries(results.map((value, index) => [`B${index + 2}`, String(value)]));
    const absent = Object.fromEntries(results.map((_, index) => [`B${index + 2}`, ""]));
    const spill = Object.fromEntries(["D1", "E1", "D2", "E2", "D3", "E3"].map((ref, index) => [ref, String(index + 1)]));
    const unspilled = Object.fromEntries(Object.keys(spill).map(ref => [ref, ""]));
    await j.step("the Array formula tool creates an array over the picked range", async () => {
      await j.open(workbook([{ name: sheet, cells: source.map((value, index) => ({ ref: `A${index + 2}`, value })) }]), "Array.xlsx", sheet, { A2: String(source[0]) });
      const tool = j.page.locator('[id="tool.arrayFormula"]');
      if (!(await tool.isVisible())) await matrix.clickUncovered(j.page, '[id="framework.category.tool"]');
      await tool.click({ timeout: 15_000 });
      await j.pick(sheet, "B2", "B4");
      const owner = j.page.locator('[data-slot="window"]').filter({ has: j.grid(sheet) }).first();
      const line = owner.getByRole("textbox", { name: new RegExp(`^${escape(arrayLineLabel[j.locale])} ${escape(range)}\\b`, "u") });
      if (!(await until(3_000, () => line.isVisible()))) await owner.locator('[id$=".search.toggle"]').first().click({ timeout: 10_000 });
      assert(await until(15_000, () => line.isVisible()), `no array line for ${range}`);
      await line.fill(formula);
      await line.press("Enter");
      await j.expectCells(sheet, present, "array creation");
      await j.shot("array");
    });
    await j.step("undo removes the array and redo recreates it", async () => {
      await j.undo();
      await j.expectCells(sheet, absent, "undo of the array");
      await j.redo();
      await j.expectCells(sheet, present, "redo of the array");
      await j.page.locator('[id="tool.selectCells"]').click({ timeout: 15_000 });
    });
    await j.step("a typed dynamic array spills, undoes and redoes", async () => {
      await j.type(sheet, "D1", dynamic, "1");
      await j.expectCells(sheet, spill, "spill");
      await j.shot("spill");
      await j.undo();
      await j.expectCells(sheet, unspilled, "undo of the dynamic array");
      await j.redo();
      await j.expectCells(sheet, spill, "redo of the dynamic array");
      await j.save("arrays.xlsx", {
        sheetNames: [sheet],
        cells: Object.fromEntries(source.map((value, index) => [`${sheet}!A${index + 2}`, value])),
        arrays: [{ sheet, ref: range, formula: formula.slice(1), cached: results }, { sheet, ref: dynamicRange, formula: `_xlfn.${dynamic.slice(1)}`, cached: [1, 2, 3, 4, 5, 6] }],
        exactSheets: [sheet],
      });
    });
  }),

  history: inBrowser(async j => {
    const sheet = "History", edits = fixture.history;
    const after = (count: number) => Object.fromEntries(edits.map(([ref, text], index) => [ref!, index >= count ? "" : text!.startsWith("=") ? "42" : text!]));
    await j.step("several edits undo one by one and redo in order", async () => {
      await j.open(blankWorkbook(sheet), "History.xlsx", sheet, { E1: "start" });
      for (const [ref, text] of edits) await j.type(sheet, ref!, text!, text!.startsWith("=") ? "42" : text!);
      for (let count = edits.length - 1; count >= 0; count -= 1) { await j.undo(); await j.expectCells(sheet, after(count), `undo down to ${count} edits`); }
      for (let count = 1; count <= edits.length; count += 1) { await j.redo(); await j.expectCells(sheet, after(count), `redo up to ${count} edits`); }
    });
    await j.step("an edit after redo recalculates and undoes alone", async () => {
      await j.type(sheet, "A1", "8");
      await j.expectCells(sheet, { C1: "43" }, "recalculation");
      await j.undo();
      await j.expectCells(sheet, after(edits.length), "undo of the last edit");
    });
  }),

  roundtrip: async (locale, journey, out) => {
    const sheet = "Trip", decimal = localized(locale, 2.5);
    const shown = { A1: decimal, A2: "4", A3: localized(locale, 6.5), A4: "TRUE", A5: "Grüße, Zürich" };
    const stored = { [`${sheet}!A1`]: 2.5, [`${sheet}!A2`]: 4, [`${sheet}!A3`]: "=A1+A2", [`${sheet}!A4`]: true, [`${sheet}!A5`]: "Grüße, Zürich", [`${sheet}!E1`]: "start" };
    const expectation: Expectation = { sheetNames: [sheet], cells: stored, cached: { [`${sheet}!A3`]: 6.5 }, exactSheets: [sheet] };
    let saved = "";
    await inBrowser(async j => {
      await j.step("edit and save a workbook", async () => {
        await j.open(blankWorkbook(sheet), "Trip.xlsx", sheet, { E1: "start" });
        await j.type(sheet, "A1", decimal);
        await j.type(sheet, "A2", "4");
        await j.type(sheet, "A3", "=A1+A2", shown.A3);
        await j.type(sheet, "A4", "TRUE");
        await j.type(sheet, "A5", shown.A5);
        saved = await j.save("trip.xlsx", expectation);
      });
    })(locale, journey, join(out, "write"));
    await inBrowser(async j => {
      await j.step("the downloaded file reopens in a new browser with the same cells and saves unchanged", async () => {
        await j.open(new Uint8Array(readFileSync(saved)), "Trip reopened.xlsx", sheet, shown);
        await j.expectDraft(sheet, "A3", "=A1+A2");
        await j.shot("reopened");
        await j.save("trip-again.xlsx", expectation);
      });
    })(locale, journey, join(out, "reopen"));
  },

  large: inBrowser(async j => {
    const sheet = "Large", { rows, columns, wheelPixels, scrolls } = fixture.large;
    const lastColumn = columnName(columns - 1), end = `${lastColumn}${rows}`;
    const value = (row: number, column: number) => String(row * 100 + column);
    await j.step(`a ${rows} × ${columns} workbook opens`, async () => {
      await j.open(largeWorkbook(), "Large.xlsx", sheet, { A1: "100", [`${lastColumn}1`]: value(1, columns - 1) });
      await j.shot("open");
    });
    await j.page.evaluate(() => {
      const state = window as unknown as { __longestFrame: number };
      state.__longestFrame = 0;
      let previous = performance.now();
      const tick = (now: number) => { state.__longestFrame = Math.max(state.__longestFrame, now - previous); previous = now; requestAnimationFrame(tick); };
      requestAnimationFrame(tick);
    });
    await j.step("wheel scrolling publishes new rows with their own values", async () => {
      await j.reveal(sheet, "A1");
      await j.scroller(sheet).hover();
      const first = () => j.grid(sheet).locator("[data-table-row-index]").first().getAttribute("data-table-row-index").then(Number);
      for (let turn = 1; turn <= scrolls; turn += 1) {
        const before = await first();
        const started = performance.now();
        await j.page.mouse.wheel(0, wheelPixels);
        assert(await until(30_000, async () => (await first()) > before), `scroll ${turn} publishes no new rows after row ${before + 1}`);
        const row = (await first()) + 1;
        assert(await until(30_000, async () => (await j.shown(sheet, `A${row}`)) === value(row, 0)), `scroll ${turn}: A${row} does not show ${value(row, 0)}`);
        j.measure(`scroll ${turn}`, started);
      }
    });
    await j.step("jumping to the last row renders it", async () => {
      const started = performance.now();
      await j.expectCells(sheet, { [end]: value(rows, columns - 1) }, "last row");
      j.measure("jump to last row", started);
    });
    await j.step("typing and pasting at the end are accepted", async () => {
      await j.type(sheet, end, "123456");
      await j.pick(sheet, `A${rows}`);
      await j.setClipboard("11\t22");
      const started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, { [`A${rows}`]: "11", [`B${rows}`]: "22" }, "paste at the end", 120_000);
      j.measure("paste 2 cells", started);
      measurements.push({ locale: j.locale, journey: "large", name: "longest frame gap", milliseconds: Math.round(await j.page.evaluate(() => (window as unknown as { __longestFrame: number }).__longestFrame)) });
      await j.shot("end");
      await j.save("large.xlsx", { sheetNames: [sheet], cells: { [`${sheet}!A1`]: 100, [`${sheet}!${end}`]: 123456, [`${sheet}!A${rows}`]: 11, [`${sheet}!B${rows}`]: 22 } });
    });
  }),

  "window-model": async (locale, journey, out) => {
    mkdirSync(out, { recursive: true });
    const code = await new Promise<number | null>((resolve, reject) => {
      const child = spawn(process.execPath, [join(import.meta.dir, "xlsx-window-model-journey.ts"), locale, `--url=${url}`], { cwd: root, stdio: "inherit", timeout: deadline });
      child.on("error", reject);
      child.on("exit", resolve);
    });
    verdicts.push({ locale, journey, step: "layout, tools, two grids, pins, navigator, Source and save", status: code === 0 ? "pass" : "fail", detail: `exit ${code}; see 🗑️generated/journey` });
    assert.equal(code, 0, "the window-model journey failed");
  },
};

if (args.includes("--list")) {
  console.log(Object.keys(journeys).join("\n"));
  process.exit(0);
}
const wanted = args.filter((arg): arg is Locale => arg === "en" || arg === "de");
const locales: Locale[] = wanted.length > 0 ? wanted : ["en", "de"];
const only = option("only")?.split(",") ?? Object.keys(journeys);
assert(only.every(name => name in journeys), `unknown journey in --only; known: ${Object.keys(journeys).join(", ")}`);
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--only=")), `unknown argument in ${args.join(" ")}`);
process.env.XLSX_ORACLE_PYTHON ??= process.platform === "win32" ? join(root, ".venv/Scripts/python.exe") : join(root, ".venv/bin/python");

assert(await fetch(url, { signal: AbortSignal.timeout(120_000) }).then(response => response.ok, () => false), `no XLSX pane answers at ${url}; serve it first`);
rmSync(generated, { recursive: true, force: true });
mkdirSync(generated, { recursive: true });
const results = () => writeFileSync(join(generated, "results.json"), `${JSON.stringify({ url, verdicts, measurements }, null, 2)}\n`);
for (const locale of locales) {
  for (const name of only) {
    try {
      await journeys[name]!(locale, name, join(generated, locale, name));
    } catch (error) {
      if (!verdicts.some(verdict => verdict.locale === locale && verdict.journey === name && verdict.status === "fail")) verdicts.push({ locale, journey: name, step: "journey", status: "fail", detail: String(error).slice(0, 2000) });
      console.error(`[${name} ${locale}] stopped: ${String(error).slice(0, 600)}`);
    }
    results();
  }
}
for (const measurement of measurements) console.log(`TIMING ${measurement.locale} ${measurement.journey} ${measurement.name}: ${measurement.milliseconds} ms`);
const failed = verdicts.filter(verdict => verdict.status === "fail");
for (const verdict of failed) console.log(`FAILED ${verdict.locale} ${verdict.journey} ${verdict.step}: ${verdict.detail.slice(0, 300)}`);
console.log(`RESULT ${failed.length === 0 ? "PASS" : "FAIL"} ${verdicts.length - failed.length}/${verdicts.length} steps; ${join(generated, "results.json")}`);
process.exitCode = failed.length === 0 ? 0 : 1;
