/** 🕹️ One browser session of one journey: the gestures of the cell grid (name box, formula bar, keyboard, toolbar, sheet view, panels), files, refusals and verdicts.
 * Only the active cell holds an input: a cell is read from its drawn text, and its source from the formula bar once it is selected.
 * @see ./xlsx-user-journeys.ts */
import assert from "node:assert/strict";
import { join } from "node:path";
import type { Locator } from "playwright";
import { matrix, session, type Verdict as SessionVerdict } from "./xlsx-window-model-harness.ts";
import { fixture, keyPress, oracle, position, type Delimited, type Expectation, type Locale } from "./xlsx-user-workbook.ts";

/** 🧓️ What the shell says when the published stdio module is older than the descriptor contract. Only a run that names that module as stale
 * (`XLSX_STALE_STDIO=1`, the pane publishes the office component alone) does not count this one line as a fault. */
const STALE_STDIO = "program load failed stdio SemioFaultError: plugin.descriptor-invalid: malformed io entry declaration: IO contract fields do not match";
/** 🗣️ The dialect whose apps a run drives; `XLSX_DIALECT=strict` seats the Strict editor. */
const dialect = process.env.XLSX_DIALECT ?? "transitional";
export const editorId = `s.stdio.xlsx@ecma-376/${dialect}#editor`;
export const viewerId = `s.stdio.xlsx@ecma-376/${dialect}#viewer`;
export const apple = process.platform === "darwin";
export const mod = apple ? "Meta" : "Control";
const deadline = Number(process.env.XLSX_JOURNEY_TIMEOUT_MS ?? 20 * 60_000);

export type Verdict = { locale: Locale; journey: string; step: string; status: SessionVerdict["status"]; detail: string };
export type Measurement = { locale: Locale; journey: string; name: string; milliseconds: number };
export const verdicts: Verdict[] = [];
export const measurements: Measurement[] = [];
export type Target = { url: string };
export const target: Target = { url: "http://127.0.0.1:6272/" };

export async function until<T>(ms: number, probe: () => Promise<T | null | false | undefined>): Promise<T | null> {
  const end = Date.now() + ms;
  for (;;) {
    const value = await probe();
    if (value) return value;
    if (Date.now() >= end) return null;
    await new Promise(resolve => setTimeout(resolve, 50));
  }
}

async function seat(locale: Locale, journey: string, out: string) {
  const s = await session(locale, target.url, out);
  const { page } = s;
  const labels = fixture.labels[locale];
  const alerts: string[] = [];
  const awaited: string[] = [];
  await page.exposeFunction("__journeyAlert", (line: string) => { if (!alerts.includes(line) && !awaited.some(code => line.startsWith(code))) alerts.push(line); });
  await page.addInitScript(() => {
    new MutationObserver(() => {
      for (const element of document.querySelectorAll('[data-semio-transient-notice][role="alert"]')) (window as unknown as { __journeyAlert: (line: string) => void }).__journeyAlert(`${element.getAttribute("data-notice-code") ?? ""}|${(element.textContent ?? "").trim().slice(0, 240)}`);
    }).observe(document, { childList: true, subtree: true, characterData: true, attributes: true });
  });
  page.on("console", message => { if (message.type() === "error" && !matrix.NOISE.test(message.text()) && !message.text().includes("[stallprobe]") && !(process.env.XLSX_STALE_STDIO === "1" && message.text().startsWith(STALE_STDIO))) s.faults.push(`console.error: ${message.text().slice(0, 300)}`); });

  let shots = 0, seenFaults = 0;
  const shot = (name: string) => s.shot(`${String(++shots).padStart(2, "0")}-${name.replace(/\W+/gu, "-")}`);
  /** 🚦️ Records a verdict and carries on after a failure, for a claim later steps do not depend on. */
  const check = async (name: string, run: () => Promise<string | void>): Promise<boolean> => {
    try {
      const detail = (await run()) ?? "";
      assert.deepEqual([s.faults.slice(seenFaults), alerts], [[], []], "a console error, page fault or shell fault toast was raised");
      verdicts.push({ locale, journey, step: name, status: "pass", detail });
      console.log(`[${journey} ${locale}] PASS ${name} ${detail}`);
      return true;
    } catch (error) {
      await shot(`FAIL-${name}`);
      const detail = `${error instanceof Error ? error.message : String(error)} | notices ${JSON.stringify((await s.notices().catch(() => [])).slice(-4))}`.slice(0, 2000);
      seenFaults = s.faults.length;
      alerts.length = 0;
      verdicts.push({ locale, journey, step: name, status: "fail", detail });
      console.log(`[${journey} ${locale}] FAIL ${name} ${detail}`);
      return false;
    }
  };
  const step = async (name: string, run: () => Promise<string | void>) => {
    if (!(await check(name, run))) throw new Error(`step failed: ${name}`);
  };
  const record = (name: string, milliseconds: number) => { measurements.push({ locale, journey, name, milliseconds: Math.round(milliseconds) }); };
  const measure = (name: string, started: number) => record(name, performance.now() - started);

  const grid = (sheet: string) => page.getByRole("grid", { name: sheet, exact: true }).first();
  const owner = (sheet: string) => page.locator('[data-slot="window"]').filter({ has: page.getByRole("grid", { name: sheet, exact: true }) }).first();
  const scroller = (sheet: string) => grid(sheet).locator('[data-slot="table-window-scroll"]');
  const cell = (sheet: string, ref: string) => {
    const { row, column } = position(ref);
    return grid(sheet).locator(`[data-table-row-index="${row - 1}"] [role="gridcell"][data-table-column-index="${column}"]`);
  };
  const nameBox = (sheet: string) => owner(sheet).locator("[data-table-name-box]");
  const formulaBar = (sheet: string) => owner(sheet).locator("[data-table-formula-bar] input:not([readonly])");
  const selection = (sheet: string) => owner(sheet).locator('[data-slot="table-selection"]').innerText({ timeout: 2_000 }).then(text => text.trim(), () => "");
  const node = (key: string) => page.locator(`[data-ui-node-key="${key}"], [id$="/${key}"]`).first();

  /** 👁️ Brings a cell on screen: a mounted row may lie off screen, so it is scrolled into view before it is read. */
  const reveal = async (sheet: string, ref: string) => {
    if ((await cell(sheet, ref).count()) > 0) return void (await cell(sheet, ref).first().scrollIntoViewIfNeeded({ timeout: 5_000 }).catch(() => undefined));
    let jumped = false;
    const found = await until(30_000, async () => {
      if ((await cell(sheet, ref).count()) > 0) return true;
      await scroller(sheet).evaluate((element, { row, column, jumped }) => {
        const height = Number.parseFloat(getComputedStyle(element).scrollPaddingTop) || 24;
        const rows = [...element.querySelectorAll("[data-table-row-index]")].map(line => Number(line.getAttribute("data-table-row-index")));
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
  /** 👁️ What a cell draws: the value of its input when it is the active cell, else its text without badges and hidden descriptions. */
  const shown = (sheet: string, ref: string): Promise<string | null> =>
    cell(sheet, ref).evaluate(element => {
      const input = element.querySelector("input");
      if (input) return input.value;
      const copy = element.cloneNode(true) as Element;
      for (const extra of copy.querySelectorAll('.sr-only, button, [data-table-icon], [role="note"], [role="listbox"]')) extra.remove();
      return (copy.textContent ?? "").trim();
    }, undefined, { timeout: 2_000 }).catch(() => null);
  const expectCells = async (sheet: string, expected: Record<string, string>, message: string, ms = 60_000) => {
    const actual: Record<string, string | null> = {};
    for (const [ref, text] of Object.entries(expected)) {
      await reveal(sheet, ref);
      const found = await until(ms, async () => (actual[ref] = await shown(sheet, ref)) === text);
      assert(found, `${message}: ${sheet}!${ref} shows ${JSON.stringify(actual[ref])}, expected ${JSON.stringify(text)}`);
    }
  };

  const expectSelection = async (sheet: string, wanted: string) => {
    const [first, last = first] = wanted.split(":") as [string, string?];
    const start = position(first), end = position(last);
    const top = Math.min(start.row, end.row) - 1, bottom = Math.max(start.row, end.row) - 1;
    const left = Math.min(start.column, end.column), right = Math.max(start.column, end.column);
    const found = await until(20_000, () => grid(sheet).evaluate((element, range) => {
      const current = Array.from(element.querySelectorAll("[role=gridcell][data-table-cell-id]"));
      let selected = 0;
      for (const cell of current) {
        const row = Number(cell.closest("[data-table-row-index]")?.getAttribute("data-table-row-index"));
        const column = Number(cell.getAttribute("data-table-column-index"));
        const inside = row >= range.top && row <= range.bottom && column >= range.left && column <= range.right;
        const picked = cell.getAttribute("aria-selected") === "true";
        if (inside !== picked) return false;
        if (picked) selected++;
      }
      return selected > 0;
    }, { top, bottom, left, right }, { timeout: 1_000 }).catch(() => false));
    assert(found, `the rendered selection did not match ${sheet}!${wanted}`);
  };
  /** 🎯️ Selects through the rendered grid using the same pointer and range gestures as the user. */
  const select = async (sheet: string, wanted: string) => {
    const [first, last] = wanted.split(":") as [string, string?];
    await click(sheet, first);
    if (last && last !== first) await click(sheet, last, ["Shift"]);
    await expectSelection(sheet, wanted);
  };
  const click = async (sheet: string, ref: string, modifiers: "Shift"[] = []) => {
    await reveal(sheet, ref);
    const targetCell = cell(sheet, ref);
    if (process.env.XLSX_TOUCH && modifiers.length === 0) {
      await targetCell.tap({ timeout: 15_000 });
    } else {
      await targetCell.click({ modifiers, timeout: 15_000 });
    }
  };
  const editor = async (sheet: string, ref: string) => {
    const input = cell(sheet, ref).locator("input:not([data-table-pending-editor])").first();
    assert(await until(30_000, () => input.evaluate(element => element === document.activeElement, undefined, { timeout: 1_000 }).catch(() => false)), `${sheet}!${ref} never gets its editor with the keyboard`);
    return input;
  };
  /** ⌨️ Types over a cell and presses Enter; the cell left behind draws the stored value. */
  const type = async (sheet: string, ref: string, text: string, result = text) => {
    await select(sheet, ref);
    const input = cell(sheet, ref).locator("input:not([readonly])").first();
    await input.waitFor({ state: "visible", timeout: 30_000 });
    await input.focus();
    await input.press(`${mod}+a`);
    await page.keyboard.type(text);
    const started = performance.now();
    await page.keyboard.press("Enter");
    assert(await until(30_000, () => cell(sheet, ref).evaluate(element => element.querySelector('[data-draft-dirty="true"]') === null, undefined, { timeout: 1_000 }).catch(() => false)), `${sheet}!${ref} did not settle the edit`);
    await expectCells(sheet, { [ref]: result }, `typing ${JSON.stringify(text)}`);
    measure("edit", started);
  };
  const expectSource = async (sheet: string, ref: string, text: string) => {
    await select(sheet, ref);
    const input = cell(sheet, ref).locator("input:not([readonly])").first();
    let actual = "";
    const found = await until(20_000, async () => (actual = await input.inputValue({ timeout: 1_000 }).catch(() => "")) === text);
    assert(found, `${sheet}!${ref} has the source ${JSON.stringify(actual)}, expected ${JSON.stringify(text)}`);
  };
  const chord = (keys: string) => page.keyboard.press(`${mod}+${keys}`);
  const undo = () => chord("z");
  const redo = () => chord("Shift+z");
  const press = (name: keyof typeof fixture.shortcuts) => page.keyboard.press(keyPress(fixture.shortcuts[name], apple));
  const command = async (id: string) => {
    assert(await s.clickAppCommand(id, true), `no command ${id}`);
    const execute = page.locator(`[id^="command-"][id$=".${id}-execute"]`).first();
    if ((await execute.count()) > 0) await execute.click({ timeout: 8_000 });
    await s.closeCommandPanel();
  };
  const fillNode = async (key: string, value: string, commit = "Enter") => {
    await node(key).fill(value, { timeout: 30_000 });
    await node(key).press(commit);
    assert(await until(30_000, async () => (await node(key).getAttribute("data-draft-dirty", { timeout: 1_000 }).catch(() => null)) === null), `${key} never commits`);
  };
  const toolbar = async (sheet: string, control: Locator) => {
    if (!(await until(3_000, () => control.isVisible()))) await owner(sheet).locator('[id$=".engagement.toggle"]').first().click({ timeout: 10_000 });
    assert(await until(20_000, () => control.isVisible()), "the formatting toolbar does not show the control");
    return control;
  };
  const toolbarOption = async (sheet: string, name: string) => toolbar(sheet, page.locator('[data-slot="engagement-options"]').getByRole("button", { name, exact: true }).first());
  const toolbarSelect = async (sheet: string, key: string, option: string) => {
    const trigger = await toolbar(sheet, page.locator(`[id^="xlsx-format/"][id$="/${key}"]`).first());
    await trigger.click({ timeout: 10_000 });
    await page.getByRole("option", { name: option, exact: true }).click({ timeout: 10_000 });
  };
  const sheetTools = async (sheet: string) => {
    const tools = owner(sheet).getByRole("toolbar", { name: labels.sheetView, exact: true });
    if (!(await tools.isVisible())) await owner(sheet).getByText(labels.sheetView, { exact: true }).first().click({ timeout: 15_000 });
    return tools;
  };
  const sheetTool = async (sheet: string, name: string) => (await sheetTools(sheet)).getByRole("button", { name, exact: true }).click({ timeout: 15_000 });
  /** 🚫️ Runs a gesture the editor must refuse, and takes exactly that refusal out of the faults. */
  const refused = async (code: string, run: () => Promise<unknown>) => {
    const before = (await s.notices()).length, faults = s.faults.length;
    await run();
    const found = await until(30_000, async () => (await s.notices()).slice(before).some(line => line.startsWith(code)));
    assert(found, `no refusal ${code}: ${JSON.stringify((await s.notices()).slice(before))}`);
    await page.waitForTimeout(500);
    awaited.push(code);
    for (let at = alerts.length - 1; at >= 0; at -= 1) if (alerts[at]!.startsWith(code)) alerts.splice(at, 1);
    s.faults.splice(faults, s.faults.length - faults, ...s.faults.slice(faults).filter(fault => !fault.includes(code) && !/refus/iu.test(fault)));
  };
  const setClipboard = (text: string) => page.evaluate(value => navigator.clipboard.writeText(value), text);
  const expectClipboard = async (expected: string, message: string) => {
    let actual = "";
    const found = await until(20_000, async () => (actual = (await page.evaluate(() => navigator.clipboard.readText())).replace(/\r\n?/gu, "\n").replace(/\n$/u, "")) === expected);
    assert(found, `${message}: clipboard holds ${JSON.stringify(actual.slice(0, 200))}, expected ${JSON.stringify(expected.slice(0, 200))}`);
  };
  const download = async (name: string, trigger: () => Promise<unknown>, expectation: Delimited) => {
    const path = join(out, name);
    const saved = await s.download(async () => { await trigger(); }, path, 180_000);
    assert(saved.ok, `${name} does not download: ${JSON.stringify(saved.notes)}`);
    oracle(path, expectation);
    return path;
  };
  const save = async (name: string, expectation: Expectation) => {
    const started = performance.now();
    const path = join(out, name);
    const saved = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, path, 180_000);
    assert(saved.ok, `Save File downloads ${name}: ${JSON.stringify(saved.notes)}`);
    measure("save", started);
    oracle(path, expectation);
    return path;
  };
  const open = async (bytes: Uint8Array, name: string, sheet: string, first: Record<string, string>) => {
    await s.boot();
    assert.deepEqual(s.verdicts.filter(verdict => verdict.status === "fail"), []);
    const started = performance.now();
    const opened = await s.openViaPicker(bytes, name, 1, editorId);
    await grid(sheet).waitFor({ timeout: 180_000 });
    measure("open after the file is chosen, as polled", opened.chosenAt);
    assert(opened.opened.length > 0, `${name} does not open: ${JSON.stringify(opened.notes)}`);
    assert(await until(180_000, async () => (await page.locator(`[id="playground.navbar.roles.editor"][data-app-id=${JSON.stringify(editorId)}]`).isVisible()) && (await grid(sheet).isVisible())), `the editor shows no grid named ${sheet}`);
    measure("open", started);
    await expectCells(sheet, first, "first render", 120_000);
    measure("first render", started);
  };
  return {
    s, page, locale, labels, out, step, check, shot, measure, record, grid, owner, scroller, cell, nameBox, formulaBar, selection, node, reveal, shown,
    expectCells, expectSelection, select, click, editor, type, expectSource, chord, undo, redo, press, command, fillNode, toolbarOption, toolbarSelect, sheetTools, sheetTool, refused,
    setClipboard, expectClipboard, download, save, open,
  };
}

export type Seat = Awaited<ReturnType<typeof seat>>;
export type Run = (locale: Locale, journey: string, out: string) => Promise<void>;

/** 💺️ Runs a journey body in a fresh browser and closes it whatever happens. */
export const inBrowser = (body: (j: Seat) => Promise<void>, { clipboard = true } = {}): Run => async (locale, journey, out) => {
  const j = await seat(locale, journey, out);
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    if (clipboard) await j.page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(target.url).origin });
    await Promise.race([body(j), new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error(`journey exceeded ${deadline} ms`)), deadline); })]);
  } catch (error) {
    await j.shot("journey-stopped").catch(() => undefined);
    throw error;
  } finally {
    clearTimeout(timer);
    await j.s.browser.close();
  }
};
