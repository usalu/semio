/** 🧑‍💻 What a spreadsheet user does, proven in a real browser against a served XLSX pane, in English and German, ordered from the most basic to the heaviest: save and reopen, typing, selection, the formula bar, formula entry, history, clipboard, rows and columns, layout, formats, styles, fill, find, sort and filter, tables, notes, rules, protection, dates, CSV, viewer, arrays, chain, the window model, a large workbook and a full screen.
 * Usage: `bun xlsx-user-journeys.ts [en] [de] [--url=http://127.0.0.1:6272/] [--only=name,name] [--receipt-sha256=hash] [--failed] [--list]`; each journey owns a fresh browser and workbook, so any subset runs on its own.
 * Screenshots, saved workbooks and `results.json` (verdicts and duration measurements without limits) go to `🗑️generated/user-journeys`.
 * @see ./browser-journeys.md
 * @see ./xlsx-user-journeys.json */
import assert from "node:assert/strict";
import clipboardTables from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/📊️table-paste/🧪️tests/🔣️.json" with { type: "json" };
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { matrix, root } from "./xlsx-window-model-harness.ts";
import { apple, inBrowser, measurements, target, until, verdicts, viewerId, type Run, type Seat } from "./xlsx-user-grid.ts";
import { bulkBlock, chainWorkbook, columnName, day, fixture, formatsWorkbook, gridEnd, largeWorkbook, localized, occupiedCells, position, protectedWorkbook, rowCells, screenWorkbook, selectJourneys, tabSeparated, workbook, type Cell, type Expectation, type Locale, type Value } from "./xlsx-user-workbook.ts";

const args = process.argv.slice(2);
const option = (name: string) => args.find(arg => arg.startsWith(`--${name}=`))?.slice(name.length + 3);
target.url = option("url") ?? process.env.XLSX_PANE_URL ?? target.url;
const generated = join(import.meta.dir, "🗑️generated", "user-journeys");
const expectedReceipt = option("receipt-sha256");

const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");

const column = (name: string, rows: readonly Record<Locale, string>[], locale: Locale) => Object.fromEntries(rows.map((row, index) => [`${name}${index + 1}`, row[locale]]));
const formatCells = (locale: Locale) => ({ ...column("A", fixture.formats, locale), ...column("B", fixture.formats, locale), ...column("C", fixture.results, locale) });
const blankWorkbook = (name: string) => workbook([{ name, cells: [{ ref: "E1", value: "start" }] }]);
const sheetWorkbook = (name: string, rows: readonly (readonly (Value | null)[])[], extra: readonly Cell[] = []) => workbook([{ name, cells: [...rowCells(rows), ...extra] }]);
const addressed = <T>(sheet: string, cells: Record<string, T>) => Object.fromEntries(Object.entries(cells).map(([ref, value]) => [`${sheet}!${ref}`, value]));
const css = (j: Seat, sheet: string, ref: string, property: string) => j.cell(sheet, ref).evaluate((element, name) => getComputedStyle(element).getPropertyValue(name), property);
const expectCss = async (j: Seat, sheet: string, ref: string, property: string, wanted: string) => {
  let actual = "";
  assert(await until(30_000, async () => (actual = await css(j, sheet, ref, property)) === wanted), `${sheet}!${ref} has ${property} ${actual}, expected ${wanted}`);
};
const visible = (j: Seat, sheet: string, ref: string, wanted: boolean) => until(30_000, async () => (await j.cell(sheet, ref).isVisible()) === wanted);

/** 🔳️ What the scroller draws of a data block of `rows` × `columns`: the rows and columns on screen and the places that are blank. */
const drawn = (j: Seat, sheet: string, rows: number, columns: number) =>
  j.scroller(sheet).evaluate((scroller, size) => {
    const box = scroller.getBoundingClientRect();
    const top = scroller.querySelector('[role="row"]')!.getBoundingClientRect().bottom;
    const inside = (rect: DOMRect) => rect.height > 0 && rect.width > 0 && rect.bottom > top + 1 && rect.top < box.bottom - 1 && rect.right > box.left + 1 && rect.left < box.right - 1;
    const seenRows = new Set<number>(), seenColumns = new Set<number>();
    let blank = [...scroller.querySelectorAll("[data-tree-window-spacer]")].filter(spacer => inside(spacer.getBoundingClientRect())).length;
    for (const cell of scroller.querySelectorAll('[role="gridcell"][data-table-column-index]')) {
      const row = Number(cell.closest("[data-table-row-index]")?.getAttribute("data-table-row-index"));
      const column = Number(cell.getAttribute("data-table-column-index"));
      if (row >= size.rows || column >= size.columns || !inside(cell.getBoundingClientRect())) continue;
      seenRows.add(row);
      seenColumns.add(column);
      if (!(cell.querySelector("input")?.value ?? cell.textContent ?? "").trim()) blank += 1;
    }
    return { rows: seenRows.size, columns: seenColumns.size, first: Math.min(...seenRows), last: Math.max(...seenRows), blank };
  }, { rows, columns });

/** 🖱️ One wheel step of most of a screen, waiting until the new rows are drawn without a blank cell. */
async function wheelScreen(j: Seat, sheet: string, rows: number, columns: number) {
  const wide = fixture.screen.screenColumns;
  const before = await drawn(j, sheet, rows, columns);
  const height = await j.scroller(sheet).evaluate(element => element.clientHeight);
  await j.scroller(sheet).hover();
  const started = performance.now();
  await j.page.mouse.wheel(0, Math.round(height * 0.8));
  const atOnce = await drawn(j, sheet, rows, columns);
  let after = atOnce;
  assert(await until(30_000, async () => (after = await drawn(j, sheet, rows, columns)).blank === 0 && after.columns >= wide && after.last > before.last), `scrolling below row ${before.last + 1} leaves ${after.blank} blank places (rows ${after.first + 1}-${after.last + 1})`);
  j.record("scroll step", performance.now() - started);
  return { ...after, blankAtOnce: atOnce.blank };
}

/** ⌨️ 200 entries typed into one column without a pause, every fifth a formula over the two above it, then the saved file cell by cell. `slowMs` holds every commit back by that long, one after the other. */
const typed = (slowMs: number, count = 200, sized = true): Run => inBrowser(async j => {
  const sheet = "Fast", delimiter = j.locale === "de" ? "," : ".";
  const values: number[] = [], stored: Record<string, Value> = {}, cached: Record<string, Value> = {}, entries: string[] = [];
  for (let row = 1; row <= count; row += 1) {
    const formula = row % 5 === 0;
    const value = formula ? values[row - 3]! + values[row - 2]! : row % 5 === 1 ? row + 0.5 : row;
    values.push(value);
    entries.push(formula ? `=A${row - 2}+A${row - 1}` : String(value).replace(".", delimiter));
    stored[`${sheet}!A${row}`] = formula ? entries[row - 1]! : value;
    if (formula) cached[`${sheet}!A${row}`] = value;
  }
  await j.step(`${count} entries typed without a pause all reach the document${slowMs ? ` while every commit takes ${slowMs} ms` : ""}`, async () => {
    let slowCommitModuleLoaded = false;
    if (slowMs) await j.page.route(url => /cell-grid\/.*view\/.*\.tsx$/u.test(decodeURIComponent(url.pathname)), async route => {
      const response = await route.fetch();
      const commit = /context\.onIntent\((context\.store\.buildIntent\(editor, binding, inputTextValueV1\(editor\.component, entry\.text\)\))\)/u;
      const body = await response.text();
      assert(commit.test(body), "the grid's commit is not where the slow variant holds it back");
      await route.fulfill({ response, body: body.replace(commit, (_, intent) => `((held) => (globalThis.heldCommits = (globalThis.heldCommits ?? Promise.resolve()).then(() => new Promise((done) => setTimeout(done, ${slowMs})))).then(() => context.onIntent(held)))(${intent})`) });
      slowCommitModuleLoaded = true;
    });
    await j.open(sheetWorkbook(sheet, [], sized ? [{ ref: `C${count + 20}`, value: "end" }] : [{ ref: "C1", value: "end" }]), "Fast.xlsx", sheet, {});
    assert(!slowMs || slowCommitModuleLoaded, "the slow typing journey requires the source cell-grid module to install its commit delay");
    await j.select(sheet, "A1");
    await j.editor(sheet, "A1");
    const started = performance.now();
    for (const text of entries) {
      await j.page.keyboard.type(text);
      await j.page.keyboard.press("Enter");
    }
    j.measure(`type ${count} entries`, started);
    const unwritten = j.grid(sheet).locator("[data-table-entry]");
    assert(await until(600_000, async () => (await unwritten.count()) === 0), `entries stay unwritten: ${JSON.stringify(await unwritten.allInnerTexts())}`);
    j.measure(`apply ${count} entries`, started);
    await j.save("fast.xlsx", { sheetNames: [sheet], cells: { ...stored, [`${sheet}!C${sized ? count + 20 : 1}`]: "end" }, cached, exactSheets: [sheet] });
  });
});

const journeys: Record<string, Run> = {
  typing: typed(0),
  "typing-slow": typed(250),
  "typing-past-the-end": typed(0, 80, false),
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
        await j.expectSource(sheet, "A3", "=A1+A2");
        await j.shot("reopened");
        await j.save("trip-again.xlsx", expectation);
      });
    })(locale, journey, join(out, "reopen"));
  },

  localized: inBrowser(async j => {
    const sheet = "Input", expected = fixture.localized[j.locale];
    const typed = Object.fromEntries(expected.typed.map((entry, index) => [`A${index + 1}`, entry.shown]));
    const pasted = Object.fromEntries(expected.pastedShown.map((text, index) => [`${columnName(index)}10`, text]));
    await j.step("typed decimals, booleans and text follow the input language", async () => {
      await j.open(blankWorkbook(sheet), "Input.xlsx", sheet, { E1: "start" });
      for (const [index, entry] of expected.typed.entries()) await j.type(sheet, `A${index + 1}`, entry.text, entry.shown);
    });
    await j.check("pasted tab-separated text is read in the input language", async () => {
      await j.select(sheet, "A10");
      await j.setClipboard(tabSeparated(expected.pasted));
      const started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, pasted, "paste");
      j.measure("paste 3 cells", started);
      await j.expectSource(sheet, "C10", "=A10+B10");
      await j.shot("pasted");
    });
    await j.check("copy gives back what the cells display", async () => {
      await j.select(sheet, "A10:C10");
      await j.chord("c");
      await j.expectClipboard(expected.copied, "copying A10:C10");
    });
    const htmlFixture = clipboardTables.find(test => test.id === "spans and blank cells");
    assert(htmlFixture?.rows, "missing the clipboard table fixture and expected rows");
    const htmlCells = Object.fromEntries(htmlFixture.rows.flatMap((row, y) => row.flatMap((value, x) => value === "" ? [] : [[`${columnName(x)}${13 + y}`, value] as const])));
    await j.check("an HTML-only system clipboard table pastes into the worksheet", async () => {
      await j.select(sheet, "A13");
      await j.page.evaluate(async html => {
        await navigator.clipboard.write([new ClipboardItem({ "text/html": new Blob([html], { type: "text/html" }) })]);
        document.addEventListener("paste", event => {
          document.documentElement.dataset.journeyPasteTypes = Array.from(event.clipboardData?.types ?? []).join(",");
        }, { capture: true, once: true });
      }, htmlFixture.html);
      await j.chord("v");
      await j.expectCells(sheet, htmlCells, "pasted HTML-only cells");
      const types = (await j.page.locator("html").getAttribute("data-journey-paste-types"))?.split(",") ?? [];
      assert(types.includes("text/html") && !types.includes("text/plain"), `paste exposed ${types.join(",")}`);
    });
    await j.step("the saved file stores numbers, booleans and text by their kind", async () => {
      await j.expectCells(sheet, typed, "typed cells after the paste");
      await j.save("localized.xlsx", {
        sheetNames: [sheet],
        cells: {
          ...Object.fromEntries(expected.typed.map((entry, index) => [`${sheet}!A${index + 1}`, entry.value])),
          ...Object.fromEntries(expected.pastedValues.map((value, index) => [`${sheet}!${columnName(index)}10`, value])),
          ...addressed(sheet, htmlCells),
          [`${sheet}!E1`]: "start",
        },
        cached: { [`${sheet}!C10`]: 3.75 },
        exactSheets: [sheet],
      });
    });
  }),

  selection: inBrowser(async j => {
    const sheet = "Keys", { rows, columns } = fixture.keyboard;
    const last = `${columnName(columns - 1)}${rows}`, end = gridEnd(rows, columns);
    const data = Array.from({ length: rows }, (_, row) => Array.from({ length: columns }, (_, at) => (row + 1) * 10 + at));
    const move = async (key: string, wanted: string) => {
      await j.page.keyboard.press(key);
      await j.expectSelection(sheet, wanted);
    };
    const command = apple ? "Meta" : "Control";
    await j.step("arrows move the active cell and Shift extends the range", async () => {
      await j.open(sheetWorkbook(sheet, data), "Keys.xlsx", sheet, { A1: "10", [last]: String(rows * 10 + columns - 1) });
      await j.click(sheet, "A1");
      await j.expectSelection(sheet, "A1");
      await move("ArrowRight", "B1");
      await move("ArrowDown", "B2");
      await move("Shift+ArrowDown", "B2:B3");
      await move("Shift+ArrowRight", "B2:C3");
      await j.shot("range");
    });
    await j.step("Home, End and the command arrows jump to the edges of the data", async () => {
      await j.click(sheet, "A1");
      await move(`${command}+ArrowDown`, `A${rows}`);
      await move(`${command}+ArrowRight`, last);
      await move("Home", `A${rows}`);
      await move("End", last);
      await move(`${command}+Home`, "A1");
      await move(`${command}+End`, last);
      await move(`${command}+Shift+Home`, `A1:${last}`);
    });
    await j.step("whole columns, whole rows and everything are selected by key and by Shift-click", async () => {
      await j.click(sheet, "B2");
      await move("Control+Space", `B1:B${position(end).row}`);
      await j.click(sheet, "B2");
      await move("Shift+Space", `A2:${end.replace(/\d+$/u, "")}2`);
      await j.click(sheet, "B2");
      await move(`${command}+a`, `A1:${end}`);
      await j.click(sheet, "A1");
      await j.click(sheet, last, ["Shift"]);
      await j.expectSelection(sheet, `A1:${last}`);
    });
    await j.step("Delete clears the whole range in one undo step", async () => {
      await j.select(sheet, "A1:B2");
      await j.page.keyboard.press("Delete");
      await j.expectCells(sheet, { A1: "", B1: "", A2: "", B2: "", C1: "12" }, "clearing the range");
      await j.undo();
      await j.expectCells(sheet, { A1: "10", B1: "11", A2: "20", B2: "21" }, "undo of the clear");
    });
  }),

  "formula-bar": inBrowser(async j => {
    const sheet = "Bar";
    await j.step("the name box names the active cell and the formula bar holds its source", async () => {
      await j.open(sheetWorkbook(sheet, [[5]], [{ ref: "B1", formula: "A1*2", value: 10 }]), "Bar.xlsx", sheet, { A1: "5", B1: "10" });
      await j.expectSource(sheet, "B1", "=A1*2");
      assert.equal(await j.nameBox(sheet).inputValue(), "B1");
      await j.expectCells(sheet, { B1: "10" }, "the selected formula cell still draws its result");
    });
    await j.step("an entry in the formula bar recalculates and Escape drops one", async () => {
      await j.select(sheet, "A1");
      await j.formulaBar(sheet).click();
      await j.formulaBar(sheet).fill("7");
      await j.formulaBar(sheet).press("Enter");
      await j.expectCells(sheet, { A1: "7", B1: "14" }, "entry through the formula bar");
      await j.select(sheet, "A1");
      await j.formulaBar(sheet).click();
      await j.formulaBar(sheet).fill("99");
      await j.formulaBar(sheet).press("Escape");
      await j.expectCells(sheet, { A1: "7", B1: "14" }, "the dropped entry");
    });
    await j.step("the name box goes to a range and to a far cell and names an unknown reference", async () => {
      await j.select(sheet, "A1:B1");
      await j.select(sheet, "D40");
      await j.shot("far cell");
      await j.nameBox(sheet).fill("?!");
      await j.nameBox(sheet).press("Enter");
      await j.owner(sheet).getByRole("alert").filter({ hasText: j.labels.unknownReference }).waitFor({ timeout: 15_000 });
      await j.nameBox(sheet).press("Escape");
      await j.save("bar.xlsx", { sheetNames: [sheet], cells: { [`${sheet}!A1`]: 7, [`${sheet}!B1`]: "=A1*2" }, cached: { [`${sheet}!B1`]: 14 }, exactSheets: [sheet] });
    });
  }),

  "formula-entry": inBrowser(async j => {
    const sheet = "Entry", typed = fixture.entry[j.locale], stored = fixture.entry.stored;
    const total = localized(j.locale, 6.5);
    await j.step("formulas are typed with the names and separators of the language", async () => {
      await j.open(blankWorkbook(sheet), "Entry.xlsx", sheet, { E1: "start" });
      await j.type(sheet, "A1", typed.sum, "3");
      await j.type(sheet, "A2", typed.decimal, typed.shownDecimal);
      await j.type(sheet, "A3", typed.range, total);
      await j.expectSource(sheet, "A1", typed.sum);
      await j.expectSource(sheet, "A2", typed.decimal);
    });
    await j.check("a broken formula is refused with its position and nothing is stored", async () => {
      await j.select(sheet, "B1");
      await j.editor(sheet, "B1");
      await j.refused(fixture.codes.formula, async () => {
        await j.page.keyboard.type(typed.broken);
        await j.page.keyboard.press("Enter");
      });
      await j.shot("refused");
      await j.select(sheet, "B1");
      await j.page.keyboard.press("F2");
      await j.page.keyboard.press("Escape");
      await j.expectCells(sheet, { B1: "" }, "the refused entry");
    });
    await j.step("the file stores canonical formulas and no broken one", async () => {
      await j.save("entry.xlsx", { sheetNames: [sheet], cells: { [`${sheet}!A1`]: stored.sum, [`${sheet}!A2`]: stored.decimal, [`${sheet}!A3`]: stored.range, [`${sheet}!E1`]: "start" }, cached: { [`${sheet}!A1`]: 3, [`${sheet}!A2`]: 3.5, [`${sheet}!A3`]: 6.5 }, exactSheets: [sheet] });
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

  bulk: inBrowser(async j => {
    const sheet = "Bulk", { rows, columns, cutRows, cutColumns } = fixture.bulk;
    const block = bulkBlock(j.locale), before = occupiedCells();
    const last = block[rows - 1]![columns - 1]!;
    const cells = (entries: { ref: string; value?: Value }[]) => Object.fromEntries(entries.map(entry => [`${sheet}!${entry.ref}`, entry.value!]));
    const flat = block.flat();
    const corners = Object.fromEntries([block[0]![0]!, block[0]![columns - 1]!, block[rows - 1]![0]!, last].map(entry => [entry.ref, entry.text]));
    const original = { A1: String(before[0]!.value), C1: "", [last.ref]: "" };
    const inCut = (ref: string) => position(ref).row <= cutRows && position(ref).column < cutColumns;
    const shift = columns + 1;
    const moved = (ref: string) => `${columnName(position(ref).column + shift)}${position(ref).row}`;
    const cutCorner = `${columnName(cutColumns - 1)}${cutRows}`, outside = `${columnName(cutColumns)}1`, destination = `${columnName(shift)}1`;
    const source = { A1: block[0]![0]!.text, [cutCorner]: block[cutRows - 1]![cutColumns - 1]!.text };
    const kept = { ...source, [destination]: "" };
    const landed = { A1: "", [cutCorner]: "", [destination]: block[0]![0]!.text, [moved(cutCorner)]: block[cutRows - 1]![cutColumns - 1]!.text, [outside]: block[0]![cutColumns]!.text };
    const afterMove = flat.map(entry => (inCut(entry.ref) ? { ...entry, ref: moved(entry.ref) } : entry));
    await j.step(`pasting ${rows} × ${columns} cells overwrites and inserts`, async () => {
      await j.open(workbook([{ name: sheet, cells: before }]), "Bulk.xlsx", sheet, { A1: original.A1 });
      await j.select(sheet, "A1");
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
    await j.step(`a cut of ${cutRows} × ${cutColumns} cells publishes their text and leaves them in place`, async () => {
      await j.select(sheet, `A1:${cutCorner}`);
      await j.chord("x");
      await j.expectClipboard(tabSeparated(block.slice(0, cutRows).map(row => row.slice(0, cutColumns).map(entry => entry.text))), "cut");
      await j.expectCells(sheet, source, "cells after the cut");
      await j.save("cut.xlsx", { sheetNames: [sheet], cells: cells(flat), exactSheets: [sheet] });
    });
    await j.step("the paste moves the cells", async () => {
      await j.select(sheet, destination);
      const started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, landed, "move", 120_000);
      j.measure(`move ${cutRows * cutColumns} cells`, started);
      await j.shot("moved");
      await j.save("moved.xlsx", { sheetNames: [sheet], cells: cells(afterMove), exactSheets: [sheet] });
    });
    await j.step("one undo takes the whole move back and one redo returns it", async () => {
      await j.undo();
      await j.expectCells(sheet, kept, "undo of the move", 120_000);
      await j.save("move-undone.xlsx", { sheetNames: [sheet], cells: cells(flat), exactSheets: [sheet] });
      await j.redo();
      await j.expectCells(sheet, landed, "redo of the move", 120_000);
    });
    await j.step("Delete clears one cell and undo brings it back", async () => {
      await j.select(sheet, outside);
      await j.page.keyboard.press("Delete");
      await j.expectCells(sheet, { [outside]: "" }, "cleared cell");
      await j.undo();
      await j.expectCells(sheet, { [outside]: block[0]![cutColumns]!.text }, "undo of the cleared cell");
    });
  }),

  structure: inBrowser(async j => {
    const sheet = "Lines", { values } = fixture.structure, typed = fixture.structure[j.locale], stored = fixture.structure.en;
    await j.step("an inserted row moves the data down and the formulas follow", async () => {
      await j.open(sheetWorkbook(sheet, values.map(value => [value]), [{ ref: "C1", formula: stored.sum.slice(1), value: 6 }, { ref: "D1", formula: "A3", value: 3 }]), "Lines.xlsx", sheet, { A1: "1", C1: "6", D1: "3" });
      await j.select(sheet, "A2");
      await j.press("insertRows");
      await j.expectCells(sheet, { A2: "", A3: "2", A4: "3", C1: "6", D1: "3" }, "inserted row");
      await j.expectSource(sheet, "C1", typed.grown);
      await j.expectSource(sheet, "D1", "=A4");
      await j.save("row-inserted.xlsx", { sheetNames: [sheet], cells: addressed(sheet, { A1: 1, A3: 2, A4: 3, C1: stored.grown, D1: "=A4" }), cached: { [`${sheet}!C1`]: 6 }, empty: [`${sheet}!A2`] });
      await j.undo();
      await j.expectCells(sheet, { A2: "2", A3: "3", A4: "" }, "undo of the insert");
    });
    await j.step("a deleted row shrinks the referring ranges", async () => {
      await j.select(sheet, "A2");
      await j.press("deleteRows");
      await j.expectCells(sheet, { A1: "1", A2: "3", C1: "4", D1: "3" }, "deleted row");
      await j.expectSource(sheet, "C1", typed.shrunk);
      await j.save("row-deleted.xlsx", { sheetNames: [sheet], cells: addressed(sheet, { A1: 1, A2: 3, C1: stored.shrunk, D1: "=A2" }), cached: { [`${sheet}!C1`]: 4 } });
      await j.undo();
      await j.expectCells(sheet, { A2: "2", C1: "6" }, "undo of the delete");
    });
    await j.step("an inserted and a deleted column move the formulas too", async () => {
      await j.select(sheet, "A1");
      await j.command("insert-columns");
      await j.expectCells(sheet, { A1: "", B1: "1", D1: "6" }, "inserted column");
      await j.expectSource(sheet, "D1", typed.sum.replaceAll("A", "B"));
      await j.select(sheet, "A1");
      await j.command("delete-columns");
      await j.expectCells(sheet, { A1: "1", C1: "6" }, "deleted column");
      await j.expectSource(sheet, "C1", typed.sum);
    });
  }),

  layout: inBrowser(async j => {
    const sheet = "Layout";
    const data = sheetWorkbook(sheet, [["wide", "hidden", "seen"], [null, "left", "right"], [], [], ["merged"]]);
    const saved = (name: string, expectation: Omit<Expectation, "sheetNames">) => j.save(name, { sheetNames: [sheet], ...expectation });
    await j.step("a column takes a typed width", async () => {
      await j.open(data, "Layout.xlsx", sheet, { A1: "wide", B1: "hidden", C2: "right" });
      await j.select(sheet, "A1");
      const before = (await j.cell(sheet, "A1").boundingBox())!.width;
      const width = (await j.sheetTools(sheet)).getByLabel(j.labels.columnWidth, { exact: true });
      await width.fill("30");
      await width.press("Enter");
      assert(await until(30_000, async () => (await j.cell(sheet, "A1").boundingBox())!.width > before), "column A does not widen");
      await saved("width.xlsx", { columnWidths: { [`${sheet}!A`]: 30 } });
    });
    await j.step("a column and a row hide and come back", async () => {
      await j.select(sheet, "B1");
      await j.sheetTool(sheet, j.labels.hideColumns);
      assert(await visible(j, sheet, "B1", false), "column B stays visible");
      await j.select(sheet, "A2");
      await j.sheetTool(sheet, j.labels.hideRows);
      assert(await visible(j, sheet, "A2", false), "row 2 stays visible");
      await saved("hidden.xlsx", { hiddenColumns: { [sheet]: ["B"] }, hiddenRows: { [sheet]: [2] } });
      await j.select(sheet, "A1:C3");
      await j.sheetTool(sheet, j.labels.unhideColumns);
      await j.sheetTool(sheet, j.labels.unhideRows);
      assert((await visible(j, sheet, "B1", true)) && (await visible(j, sheet, "B2", true)), "the hidden lines do not come back");
    });
    await j.step("a frozen first row stays while the sheet scrolls", async () => {
      await j.select(sheet, "A1");
      await j.sheetTool(sheet, j.labels.freezeRow);
      await saved("frozen.xlsx", { freeze: { [sheet]: "A2" } });
      const top = (await j.cell(sheet, "A1").boundingBox())!.y;
      await j.scroller(sheet).evaluate(element => { element.scrollTop = 600; });
      assert(await until(10_000, async () => Math.abs(((await j.cell(sheet, "A1").boundingBox())?.y ?? -1000) - top) < 2), "row 1 scrolls away");
      await j.shot("frozen");
      await j.scroller(sheet).evaluate(element => { element.scrollTop = 0; });
      await j.sheetTool(sheet, j.labels.unfreeze);
    });
    await j.step("cells merge, and merging over values asks first", async () => {
      await j.select(sheet, "A5:B5");
      await j.sheetTool(sheet, j.labels.merge);
      assert(await until(30_000, async () => (await j.cell(sheet, "A5").getAttribute("aria-colspan")) === "2"), "A5:B5 does not merge");
      await j.select(sheet, "B2:C2");
      await j.sheetTool(sheet, j.labels.merge);
      await j.owner(sheet).getByRole("alertdialog").getByRole("button", { name: j.labels.mergeConfirm, exact: true }).click({ timeout: 15_000 });
      assert(await until(30_000, async () => (await j.cell(sheet, "B2").getAttribute("aria-colspan")) === "2"), "B2:C2 does not merge");
      await j.shot("merged");
      await saved("merged.xlsx", { merged: { [sheet]: ["A5:B5", "B2:C2"] }, cells: addressed(sheet, { A5: "merged", B2: "left" }), empty: [`${sheet}!C2`] });
    });
  }),

  formats: inBrowser(async j => {
    const sheet = "Formats", { reformatted, formats } = fixture;
    await j.step("editor shows every number, date and time format and the cached formula results", async () => {
      await j.open(formatsWorkbook(), "Formats.xlsx", sheet, formatCells(j.locale));
      await j.shot("editor");
    });
    await j.step("the formula bar holds the plain value of a formatted cell and the expression of a formula", async () => {
      await j.expectSource(sheet, "A1", localized(j.locale, formats[0]!.value));
      await j.expectSource(sheet, "B1", "=A1");
    });
    await j.step("copy puts what the cell displays on the clipboard", async () => {
      await j.select(sheet, "A2");
      await j.chord("c");
      await j.expectClipboard(formats[1]![j.locale], "copying A2");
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

  styles: inBrowser(async j => {
    const sheet = "Styles", { value, share, codes } = fixture.styles, text = fixture.styles[j.locale];
    await j.step("bold, italic, fill and borders apply through toolbar and shortcut", async () => {
      await j.open(sheetWorkbook(sheet, [[value, "tool"], [value, "key"], [value], [share], [share]]), "Styles.xlsx", sheet, { A1: text.plain, B1: "tool" });
      await j.select(sheet, "B1");
      await (await j.toolbarOption(sheet, j.labels.bold)).click();
      await expectCss(j, sheet, "B1", "font-weight", "700");
      await j.press("italic");
      await expectCss(j, sheet, "B1", "font-style", "italic");
      await j.select(sheet, "B2");
      await j.press("bold");
      await expectCss(j, sheet, "B2", "font-weight", "700");
      await j.select(sheet, "B1:B2");
      await j.toolbarSelect(sheet, "fill", j.labels.yellow);
      await expectCss(j, sheet, "B2", "background-color", "rgb(255, 255, 0)");
      await j.toolbarSelect(sheet, "border", j.labels.borders);
      await expectCss(j, sheet, "B1", "border-top-style", "solid");
    });
    await j.step("number formats apply by shortcut and by toolbar and General takes them back", async () => {
      await j.select(sheet, "A1");
      await j.press("number");
      await j.expectCells(sheet, { A1: text.number }, "number format");
      await j.select(sheet, "A2");
      await j.press("currency");
      await j.expectCells(sheet, { A2: text.currency }, "currency format");
      await j.select(sheet, "A3");
      await j.press("number");
      await j.expectCells(sheet, { A3: text.number }, "number format");
      await j.press("general");
      await j.expectCells(sheet, { A3: text.plain }, "general format");
      await j.select(sheet, "A4");
      await j.press("percentage");
      await j.expectCells(sheet, { A4: text.percent }, "percentage format");
      await j.select(sheet, "A5");
      await j.toolbarSelect(sheet, "number-format", j.labels.numberFormat);
      await j.expectCells(sheet, { A5: text.toolbarPercent }, "percentage from the toolbar");
      await j.shot("styled");
      await j.save("styles.xlsx", {
        sheetNames: [sheet],
        numberFormats: addressed(sheet, { A1: codes[j.locale].number, A2: codes[j.locale].currency, A3: "General", A4: codes.percent, A5: codes.toolbarPercent }),
        styles: addressed(sheet, { B1: { bold: true, italic: true, fill: "FFFF00", border: "thin" }, B2: { bold: true, italic: false, fill: "FFFF00", border: "thin" } }),
        cells: addressed(sheet, { A1: value, A4: share, B1: "tool" }),
      });
    });
    await j.step("one undo takes back one format", async () => {
      await j.undo();
      await j.expectCells(sheet, { A5: localized(j.locale, share), A4: text.percent }, "undo of the last format");
    });
  }),

  fill: inBrowser(async j => {
    const sheet = "Fill", { seed, to } = fixture.fill, { days } = fixture.fill[j.locale];
    const series = (name: string, factor: number) => Object.fromEntries(Array.from({ length: to }, (_, index) => [`${name}${index + 1}`, String((index + 1) * factor)]));
    const handle = async (from: string, corner: string, steps: number) => {
      await j.select(sheet, from);
      const grip = j.cell(sheet, corner).locator("[data-table-fill-handle]");
      await grip.focus({ timeout: 15_000 });
      for (let step = 0; step < steps; step += 1) await j.page.keyboard.press("ArrowDown");
      await j.page.keyboard.press("Enter");
    };
    await j.step("the fill handle continues a number series by keyboard", async () => {
      await j.open(sheetWorkbook(sheet, [[seed[0]!, null, days[0]!], [seed[1]!]], [{ ref: "B1", formula: "A1*10", value: 10 }]), "Fill.xlsx", sheet, { A1: "1", B1: "10", C1: days[0]! });
      await handle("A1:A2", "A2", to - 2);
      await j.expectCells(sheet, series("A", 1), "number series");
    });
    await j.step("fill down copies a formula that follows its row", async () => {
      await j.select(sheet, `B1:B${to}`);
      await j.press("fillDown");
      await j.expectCells(sheet, series("B", 10), "filled formula");
      await j.expectSource(sheet, `B${to}`, `=A${to}*10`);
    });
    await j.step("weekday names continue in the language and one undo removes them", async () => {
      await handle("C1", "C1", days.length - 1);
      const filled = Object.fromEntries(days.map((name, index) => [`C${index + 1}`, name]));
      await j.expectCells(sheet, filled, "weekday series");
      await j.save("filled.xlsx", { sheetNames: [sheet], cells: addressed(sheet, { A10: 10, B10: "=A10*10", ...filled }), cached: { [`${sheet}!B10`]: 100 } });
      await j.undo();
      await j.expectCells(sheet, { C1: days[0]!, C2: "", C3: "" }, "undo of the fill");
    });
  }),

  find: inBrowser(async j => {
    const sheet = "Find", { cells, query, replacement, replaced } = fixture.find, text = fixture.find[j.locale];
    const column = (values: readonly string[]) => Object.fromEntries(values.map((value, index) => [`A${index + 1}`, value]));
    const status = (wanted: string) => until(30_000, async () => (await j.page.locator('[data-ui-node-key^="xlsx-find-status-"]').allInnerTexts()).some(line => line.trim() === wanted));
    await j.step("the find shortcut opens the workbook's find and counts the matches", async () => {
      await j.open(sheetWorkbook(sheet, cells.map(value => [value])), "Find.xlsx", sheet, column(cells));
      await j.click(sheet, "A1");
      await j.press("find");
      await j.node("xlsx-find-query").waitFor({ timeout: 30_000 });
      await j.fillNode("xlsx-find-query", query);
      await j.node("xlsx-find-all").click();
      assert(await status(text.found), `the status never reads ${text.found}`);
      await j.shot("found");
    });
    await j.step("replace all rewrites the matches in one undo step", async () => {
      await j.press("replace");
      await j.fillNode("xlsx-find-replacement", replacement);
      await j.node("xlsx-find-replace-all").click();
      assert(await status(text.done), `the status never reads ${text.done}`);
      await j.expectCells(sheet, column(replaced), "replacements");
      await j.node("xlsx-find-close").click();
      await j.save("replaced.xlsx", { sheetNames: [sheet], cells: addressed(sheet, column(replaced)), exactSheets: [sheet] });
      await j.click(sheet, "A2");
      await j.undo();
      await j.expectCells(sheet, column(cells), "undo of replace all");
    });
  }),

  "sort-filter": inBrowser(async j => {
    const sheet = "Sales", { header, rows, total, filtered, dropped, stored } = fixture.region;
    const block = (values: readonly (readonly (string | number)[])[]) => Object.fromEntries(values.flatMap(([name, amount], index) => [[`A${index + 2}`, String(name)], [`B${index + 2}`, String(amount)]]));
    const sorted = [...rows].sort((a, b) => Number(b[1]) - Number(a[1]));
    await j.step("a descending sort moves whole rows", async () => {
      await j.open(sheetWorkbook(sheet, [header, ...rows]), "Sales.xlsx", sheet, block(rows));
      await j.type(sheet, "D1", fixture.region.formula[j.locale], String(total));
      await j.select(sheet, "B2");
      const started = performance.now();
      await j.command("sort-descending");
      await j.expectCells(sheet, block(sorted), "sorted");
      j.measure("sort", started);
    });
    await j.step("a filter hides the unchecked value and SUBTOTAL counts only what shows", async () => {
      await j.select(sheet, "A1");
      await j.press("filter");
      await j.cell(sheet, "A1").locator("[data-table-filter]").click({ timeout: 30_000 });
      await j.page.locator('[data-ui-node-key^="xlsx-data-value-"]').filter({ hasText: dropped }).first().click({ timeout: 30_000 });
      await j.node("xlsx-data-apply").click();
      await j.expectCells(sheet, { D1: String(filtered) }, "SUBTOTAL after the filter");
      assert((await visible(j, sheet, "A4", false)) && (await visible(j, sheet, "A5", false)), "the filtered rows stay visible");
      await j.expectSource(sheet, "D1", fixture.region.formula[j.locale]);
      await j.shot("filtered");
      await j.save("filtered.xlsx", { sheetNames: [sheet], autoFilter: { [sheet]: "A1:B5" }, hiddenRows: { [sheet]: [4, 5] }, cells: addressed(sheet, { A2: String(sorted[0]![0]), B2: Number(sorted[0]![1]), D1: stored }), cached: { [`${sheet}!D1`]: filtered } });
    });
    await j.step("clearing the filter brings the rows back", async () => {
      await j.command("filter-clear-all");
      await j.expectCells(sheet, { D1: String(total), ...block(sorted) }, "cleared filter");
    });
  }),

  tables: inBrowser(async j => {
    const sheet = "Stock", { header, rows, row, totals, sum } = fixture.table, typed = fixture.table[j.locale];
    await j.step("a range becomes a table", async () => {
      await j.open(sheetWorkbook(sheet, [header, ...rows]), "Stock.xlsx", sheet, { A1: header[0]!, C4: localized(j.locale, rows[2]![2] as number) });
      await j.select(sheet, "A1:D4");
      await j.command("table-open");
      await j.node("xlsx-data-create").click({ timeout: 30_000 });
      await j.cell(sheet, "A1").locator("[data-table-filter]").waitFor({ timeout: 30_000 });
    });
    await j.step("a formula with column names fills the calculated column and is named from outside", async () => {
      const column = Object.fromEntries(totals.map((value, index) => [`D${index + 2}`, String(value)]));
      await j.type(sheet, "D2", row, column.D2!);
      await j.expectCells(sheet, column, "calculated column");
      await j.expectSource(sheet, "D3", row);
      await j.type(sheet, "F1", typed.outside, String(sum));
      await j.shot("table");
      await j.save("table.xlsx", { sheetNames: [sheet], tables: { [sheet]: { [typed.name]: "A1:D4" } }, contains: { [`${sheet}!D3`]: "Price", [`${sheet}!F1`]: typed.name }, cached: { ...addressed(sheet, Object.fromEntries(totals.map((value, index) => [`D${index + 2}`, Number(value)]))), [`${sheet}!F1`]: sum } });
    });
  }),

  notes: inBrowser(async j => {
    const sheet = "Notes", { link } = fixture.notes, { text } = fixture.notes[j.locale];
    const noteField = j.page.locator('[data-ui-node-key^="xlsx-note-set-text-"]').first();
    const linkField = j.page.locator('[data-ui-node-key^="xlsx-link-set-target-"]').first();
    await j.step("a workbook opens for annotating", async () => {
      await j.open(sheetWorkbook(sheet, [["total", "report"]]), "Notes.xlsx", sheet, { A1: "total", B1: "report" });
    });
    const byKey = await j.check("the note shortcut opens the note panel", async () => {
      await j.select(sheet, "A1");
      await j.press("note");
      await noteField.waitFor({ timeout: 15_000 });
    });
    await j.step("a note is written and marks its cell", async () => {
      if (!byKey) {
        await j.page.keyboard.press("Escape");
        await j.select(sheet, "A1");
        await j.command("note-edit");
      }
      await noteField.fill(text, { timeout: 30_000 });
      await noteField.press(apple ? "Meta+Enter" : "Control+Enter");
      await j.cell(sheet, "A1").and(j.page.locator("[data-annotated]")).waitFor({ timeout: 30_000 });
      await j.node("xlsx-annotation-close").click();
      await j.select(sheet, "A1");
      assert((await j.selection(sheet)).includes(`${j.labels.note}: ${text}`), "the status line does not read the note");
    });
    await j.step("a link is set by shortcut and both are saved", async () => {
      await j.select(sheet, "B1");
      await j.press("link");
      await linkField.fill(link, { timeout: 30_000 });
      await linkField.press("Enter");
      await j.cell(sheet, "B1").and(j.page.locator("[data-annotated]")).waitFor({ timeout: 30_000 });
      await j.node("xlsx-annotation-close").click();
      await j.shot("annotated");
      await j.save("notes.xlsx", { sheetNames: [sheet], comments: { [`${sheet}!A1`]: text }, links: { [`${sheet}!B1`]: link } });
    });
  }),

  rules: inBrowser(async j => {
    const sheet = "Rules", { numbers, threshold, fill } = fixture.rules, typed = fixture.rules[j.locale];
    await j.step("a conditional format highlights the values above a threshold", async () => {
      await j.open(sheetWorkbook(sheet, [["Score", "State"], ...numbers.map(value => [value])]), "Rules.xlsx", sheet, { A1: "Score", A2: String(numbers[0]) });
      await j.select(sheet, `A2:A${numbers.length + 1}`);
      await j.command("rules-conditional");
      await j.fillNode("xlsx-rules-value1", String(threshold));
      await j.node("xlsx-rules-apply").click();
      for (const [index, value] of numbers.entries()) {
        if (value > threshold) await expectCss(j, sheet, `A${index + 2}`, "background-color", fill);
        else assert.notEqual(await css(j, sheet, `A${index + 2}`, "background-color"), fill, `A${index + 2} is highlighted`);
      }
      await j.node("xlsx-rules-close").click();
      await j.shot("conditional");
    });
    await j.step("a list validation offers its entries and refuses another one", async () => {
      await j.select(sheet, `B2:B${numbers.length + 1}`);
      await j.command("rules-validation");
      await j.fillNode("xlsx-rules-formula1", typed.list);
      await j.node("xlsx-rules-apply").click();
      await j.node("xlsx-rules-close").click();
      await j.select(sheet, "B2");
      await j.cell(sheet, "B2").locator("[data-table-choices]").click({ timeout: 30_000 });
      await j.page.getByRole("option", { name: typed.choices[1]!, exact: true }).click({ timeout: 15_000 });
      await j.expectCells(sheet, { B2: typed.choices[1]! }, "picked entry");
      await j.select(sheet, "B3");
      await j.editor(sheet, "B3");
      await j.refused(fixture.codes.rejected, async () => {
        await j.page.keyboard.type(typed.wrong);
        await j.page.keyboard.press("Enter");
      });
      let asked = "";
      j.page.once("dialog", dialog => { asked = dialog.message(); void dialog.accept(); });
      await j.save("rules.xlsx", {
        sheetNames: [sheet],
        conditional: { [sheet]: [{ range: `A2:A${numbers.length + 1}`, type: "cellIs", operator: "greaterThan", formula: [String(threshold)] }] },
        validations: { [sheet]: [{ range: `B2:B${numbers.length + 1}`, type: "list", formula1: `"${typed.choices.join(",")}"` }] },
        cells: { [`${sheet}!B2`]: typed.choices[1]! },
        empty: [`${sheet}!B3`],
      });
      assert(asked.includes("B3"), `saving with a refused entry asks about its cell, got ${JSON.stringify(asked)}`);
    });
  }),

  protection: inBrowser(async j => {
    const sheet = "Guarded";
    const unchanged: Expectation = { sheetNames: [sheet], cells: { [`${sheet}!A1`]: "locked", [`${sheet}!B1`]: "changed" }, protected: [sheet], styles: { [`${sheet}!B1`]: { bold: false } }, exactSheets: [sheet] };
    await j.step("an unlocked cell of a protected sheet takes input", async () => {
      await j.open(protectedWorkbook(), "Guarded.xlsx", sheet, { A1: "locked", B1: "open" });
      await j.type(sheet, "B1", "changed");
    });
    await j.step("a locked cell, inserted rows and formatting are refused", async () => {
      await j.select(sheet, "A1");
      await j.editor(sheet, "A1");
      await j.refused(fixture.codes.locked, async () => {
        await j.page.keyboard.type("broken");
        await j.page.keyboard.press("Enter");
      });
      await j.select(sheet, "A1");
      await j.page.keyboard.press("F2");
      await j.page.keyboard.press("Escape");
      await j.expectCells(sheet, { A1: "locked" }, "the locked cell");
      await j.select(sheet, "A1");
      await j.refused(fixture.codes.lines, () => j.press("insertRows"));
      await j.select(sheet, "B1");
      await j.refused(fixture.codes.format, () => j.press("bold"));
      await j.shot("refusals");
      await j.save("guarded.xlsx", unchanged);
    });
  }),

  today: inBrowser(async j => {
    const sheet = "Today", { days, code, stored } = fixture.today, typed = fixture.today[j.locale];
    await j.step("today and a week from today are computed and formatted as dates", async () => {
      await j.open(blankWorkbook(sheet), "Today.xlsx", sheet, { E1: "start" });
      const now = new Date(), today = day(now), later = day(now, days);
      await j.type(sheet, "A1", typed.today, today.drawn);
      await j.type(sheet, "A2", typed.later, later.drawn);
      await j.expectSource(sheet, "A1", typed.today);
      await j.save("today.xlsx", { sheetNames: [sheet], cells: addressed(sheet, { A1: stored.today, A2: stored.later }), numberFormats: addressed(sheet, { A1: code, A2: code }), dates: addressed(sheet, { A1: today.iso, A2: later.iso }) });
    });
  }),

  csv: inBrowser(async j => {
    const sheet = "Data", { file, rows, separator, export: exported } = fixture.csv[j.locale];
    const submit = () => j.page.locator('[role="dialog"] [id="ui.dialog.submit"]').click({ timeout: 30_000 });
    await j.step("the worksheet exports as delimited text in the language's notation", async () => {
      await j.open(sheetWorkbook(sheet, [["City", "Amount"], ["Zürich", 1.5], ["Basel; Nord, West"]], [{ ref: "B3", formula: "B2*2", value: 3 }]), "Data.xlsx", sheet, { A2: "Zürich", B3: "3" });
      await j.command("export-delimited");
      await j.download("data.csv", submit, { rows: exported, separator });
    });
    await j.step("a delimited file is previewed and imported into a new worksheet", async () => {
      await j.command("import-delimited");
      const bytes = new TextEncoder().encode(file);
      j.s.offer(bytes, "towns.csv");
      await submit();
      const preview = j.page.locator('[role="dialog"] [id="preview"]');
      assert(await until(60_000, async () => (await preview.inputValue({ timeout: 1_000 }).catch(() => "")).includes("Zürich")), "no preview of the file");
      await j.shot("preview");
      j.s.offer(bytes, "towns.csv");
      await submit();
      const imported = Object.fromEntries(rows.flatMap(([name, amount], index) => [[`towns!A${index + 1}`, name!], [`towns!B${index + 1}`, index === 0 ? amount! : Number(amount!.replace(",", "."))]]));
      await j.page.waitForTimeout(2_000);
      await j.save("imported.xlsx", { sheetNames: [sheet, "towns"], cells: { ...imported, [`${sheet}!A2`]: "Zürich" } });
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

  arrays: inBrowser(async j => {
    const sheet = "Array", { source, formula, range, results, dynamicRange, stored } = fixture.array, dynamic = fixture.array.dynamic[j.locale];
    const present = Object.fromEntries(results.map((value, index) => [`B${index + 2}`, String(value)]));
    const absent = Object.fromEntries(results.map((_, index) => [`B${index + 2}`, ""]));
    const spill = Object.fromEntries(["D1", "E1", "D2", "E2", "D3", "E3"].map((ref, index) => [ref, String(index + 1)]));
    const unspilled = Object.fromEntries(Object.keys(spill).map(ref => [ref, ""]));
    await j.step("the Array formula tool creates an array over the picked range", async () => {
      await j.open(workbook([{ name: sheet, cells: source.map((value, index) => ({ ref: `A${index + 2}`, value })) }]), "Array.xlsx", sheet, { A2: String(source[0]) });
      const tool = j.page.locator('[id="tool.arrayFormula"]');
      if (!(await tool.isVisible())) await matrix.clickUncovered(j.page, '[id="framework.category.tool"]');
      await tool.click({ timeout: 15_000 });
      await j.select(sheet, range);
      const owner = j.page.locator('[data-slot="window"]').filter({ has: j.grid(sheet) }).first();
      const line = owner.getByRole("textbox", { name: new RegExp(`^${escape(j.labels.arrayLine)} ${escape(range)}\\b`, "u") });
      if (!(await until(3_000, () => line.isVisible()))) await owner.locator('[id$=".search.toggle"]').first().click({ timeout: 10_000 });
      assert(await until(15_000, () => line.isVisible()), `no array line for ${range}`);
      await line.fill(formula);
      await line.press("Enter");
      await j.expectCells(sheet, present, "array creation");
      await j.shot("array");
    });
    await j.check("undo removes the array and redo recreates it", async () => {
      await j.click(sheet, "C6");
      await j.undo();
      await j.expectCells(sheet, absent, "undo of the array");
      await j.redo();
      await j.expectCells(sheet, present, "redo of the array");
    });
    await j.step("a typed dynamic array spills, undoes and redoes", async () => {
      await j.page.locator('[id="tool.selectCells"]').click({ timeout: 15_000 });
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
        arrays: [{ sheet, ref: range, formula: formula.slice(1), cached: results }, { sheet, ref: dynamicRange, formula: stored, cached: [1, 2, 3, 4, 5, 6] }],
        exactSheets: [sheet],
      });
    });
  }),

  chain: inBrowser(async j => {
    const sheet = "Chain", { links, seed, edited } = fixture.chain;
    const head = String(links - 1 + edited);
    await j.step(`editing the seed of a ${links}-link forward chain recalculates its head`, async () => {
      await j.open(chainWorkbook(), "Chain.xlsx", sheet, { A1: String(links - 1 + seed), B1: String(seed) });
      await j.expectSource(sheet, "A1", "=A2+1");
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

  "window-model": async (locale, journey, out) => {
    mkdirSync(out, { recursive: true });
    const code = await new Promise<number | null>((resolve, reject) => {
      const child = spawn(process.execPath, [join(import.meta.dir, "xlsx-window-model-journey.ts"), locale, `--url=${target.url}`], { cwd: root, stdio: "inherit", timeout: Number(process.env.XLSX_JOURNEY_TIMEOUT_MS ?? 20 * 60_000) });
      child.on("error", reject);
      child.on("exit", resolve);
    });
    verdicts.push({ locale, journey, step: "layout, tools, two grids, pins, navigator, Source and save", status: code === 0 ? "pass" : "fail", detail: `exit ${code}; see 🗑️generated/journey` });
    assert.equal(code, 0, "the window-model journey failed");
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
      await j.select(sheet, `A${rows}`);
      await j.setClipboard("11\t22");
      const started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, { [`A${rows}`]: "11", [`B${rows}`]: "22" }, "paste at the end", 120_000);
      j.measure("paste 2 cells", started);
      j.record("longest frame gap", await j.page.evaluate(() => (window as unknown as { __longestFrame: number }).__longestFrame));
      await j.shot("end");
      await j.save("large.xlsx", { sheetNames: [sheet], cells: { [`${sheet}!A1`]: 100, [`${sheet}!${end}`]: 123456, [`${sheet}!A${rows}`]: 11, [`${sheet}!B${rows}`]: 22 } });
    });
  }),

  screen: inBrowser(async j => {
    const sheet = "Screen", { rows, columns, screenRows, screenColumns, viewport } = fixture.screen;
    const value = (row: number, at: number) => String(row * 100 + at);
    const lastColumn = columnName(columns - 1);
    await j.page.setViewportSize({ width: viewport[0]!, height: viewport[1]! });
    await j.step(`a ${rows} × ${columns} workbook fills a screen of ${screenRows} × ${screenColumns}`, async () => {
      await j.open(screenWorkbook(), "Screen.xlsx", sheet, { A1: value(1, 0), [`${lastColumn}${screenRows}`]: value(screenRows, columns - 1) });
      await j.reveal(sheet, "A1");
      let seen = await drawn(j, sheet, rows, columns);
      assert(await until(60_000, async () => (seen = await drawn(j, sheet, rows, columns)).blank === 0 && seen.rows >= screenRows && seen.columns >= screenColumns), `the screen shows ${seen.rows} × ${seen.columns} cells with ${seen.blank} blank places`);
      await j.shot("screen");
      return `${seen.rows} × ${seen.columns} on screen`;
    });
    await j.step(`scrolling through ${rows} rows never leaves a blank cell`, async () => {
      let steps = 0, blankAtOnce = 0, last = 0;
      while (last < rows - 1) {
        const step = await wheelScreen(j, sheet, rows, columns);
        steps += 1;
        blankAtOnce += step.blankAtOnce > 0 ? 1 : 0;
        last = step.last;
      }
      await j.expectCells(sheet, { [`${lastColumn}${rows}`]: value(rows, columns - 1) }, "last cell");
      await j.shot("bottom");
      return `${steps} steps, ${blankAtOnce} with blank places before they settled`;
    });
    await j.step("typing while the sheet scrolls is not lost", async () => {
      await j.select(sheet, "C3");
      await j.editor(sheet, "C3");
      await j.scroller(sheet).hover();
      for (const part of ["12", "34", "56"]) {
        await j.page.keyboard.type(part, { delay: 30 });
        await j.page.mouse.wheel(0, 1_500);
      }
      await j.page.keyboard.press("Enter");
      await j.expectCells(sheet, { C3: "123456" }, "typed during the scroll");
    });
    await j.step("an edit, a paste of a whole screen, a sort and a save are accepted", async () => {
      await j.type(sheet, "B2", "7");
      const block = Array.from({ length: screenRows }, (_, row) => Array.from({ length: screenColumns }, (_, at) => String(-(row * 100 + at + 1))));
      await j.select(sheet, "A1");
      await j.setClipboard(tabSeparated(block));
      let started = performance.now();
      await j.chord("v");
      await j.expectCells(sheet, { A1: "-1", [`${columnName(screenColumns - 1)}${screenRows}`]: block[screenRows - 1]![screenColumns - 1]! }, "pasted screen", 180_000);
      j.measure("paste", started);
      await j.select(sheet, "A1");
      started = performance.now();
      await j.command("sort-descending");
      await j.expectCells(sheet, { A1: value(rows, 0) }, "sorted", 300_000);
      j.measure("sort", started);
      await j.save("screen.xlsx", { sheetNames: [sheet], cells: { [`${sheet}!A1`]: rows * 100, [`${sheet}!A${rows}`]: -(screenRows - 1) * 100 - 1 } });
    });
  }),
};

if (args.includes("--list")) {
  console.log(Object.keys(journeys).join("\n"));
  process.exit(0);
}
assert(args.every(arg => arg === "en" || arg === "de" || arg === "--failed" || arg.startsWith("--url=") || arg.startsWith("--only=") || arg.startsWith("--receipt-sha256=")), `unknown argument in ${args.join(" ")}`);
const wanted = args.filter((arg): arg is Locale => arg === "en" || arg === "de");
const locales: Locale[] = wanted.length > 0 ? wanted : ["en", "de"];
const resultsFile = join(generated, "results.json");
const selected = selectJourneys(args, Object.keys(journeys), args.includes("--failed") && existsSync(resultsFile) ? JSON.parse(readFileSync(resultsFile, "utf8")).verdicts : []);
process.env.XLSX_ORACLE_PYTHON ??= process.platform === "win32" ? join(root, ".venv/Scripts/python.exe") : join(root, ".venv/bin/python");

assert(await fetch(target.url, { signal: AbortSignal.timeout(120_000) }).then(response => response.ok, () => false), `no XLSX pane answers at ${target.url}; serve it first`);
if (expectedReceipt !== undefined) await verifyServedReceipt(target.url, expectedReceipt);
for (const locale of locales) for (const name of selected) rmSync(join(generated, locale, name), { recursive: true, force: true });
mkdirSync(generated, { recursive: true });
let receiptVerified = expectedReceipt === undefined ? undefined : false;
const results = () => writeFileSync(resultsFile, `${JSON.stringify({ url: target.url, receiptSha256: expectedReceipt, receiptVerified, verdicts, measurements }, null, 2)}\n`);
for (const locale of locales) {
  for (const name of selected) {
    const before = verdicts.length;
    try {
      await journeys[name]!(locale, name, join(generated, locale, name));
    } catch (error) {
      if (!verdicts.slice(before).some(verdict => verdict.status === "fail")) verdicts.push({ locale, journey: name, step: "journey", status: "fail", detail: String(error).slice(0, 2000) });
      console.error(`[${name} ${locale}] stopped: ${String(error).slice(0, 600)}`);
    }
    results();
  }
}
if (expectedReceipt !== undefined) {
  await verifyServedReceipt(target.url, expectedReceipt);
  receiptVerified = true;
  if (selected.length > 0) results();
}
for (const measurement of measurements) console.log(`TIMING ${measurement.locale} ${measurement.journey} ${measurement.name}: ${measurement.milliseconds} ms`);
const failed = verdicts.filter(verdict => verdict.status === "fail");
for (const verdict of failed) console.log(`FAILED ${verdict.locale} ${verdict.journey} ${verdict.step}: ${verdict.detail.slice(0, 300)}`);
console.log(`RESULT ${failed.length === 0 ? "PASS" : "FAIL"} ${verdicts.length - failed.length}/${verdicts.length} steps; ${resultsFile}`);
process.exitCode = failed.length === 0 ? 0 : 1;
