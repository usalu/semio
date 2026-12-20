import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, root, session} from "./e2e-harness.ts";

const {detailsControlId} = await import(join(root, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts"));
const {runToolSyncV1} = await import(join(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts"));

export type OracleCell = {value: unknown; arrayRange: string | null; type: string; cached: unknown; bold: boolean; numberFormat: string; fill: string | null};
export type Oracle = {strict: boolean; sheetXml: Record<string, string>; sheetNames: string[]; calcPr: string | null; recalculated: Record<string, unknown>; sheets: Record<string, {cells: Record<string, OracleCell>; merged: string[]; widths: Record<string, number>}>};

/** 🧾 Reads a saved workbook with openpyxl and recalculates it with the `formulas` library (third-party oracle, `e2e-oracle.py`). */
export function oracle(file: string): Oracle {
  const script = join(import.meta.dir, "e2e-oracle.py");
  const run = runToolSyncV1("uv", ["run", "-q", "--no-project", "--with", "openpyxl", "--with", "formulas", "python", "-I", "-W", "ignore", script, file], {root, cwd: root, encoding: "utf8"});
  if (run.error) throw run.error;
  if (run.status !== 0) throw new Error(`XLSX oracle failed (${run.signal ?? run.status}): ${run.stderr.trim()}`);
  writeFileSync(file + ".oracle.json", run.stdout);
  return JSON.parse(run.stdout) as Oracle;
}

export const near = (a: unknown, b: number) => typeof a === "number" ? Math.abs(a - b) < 1e-9 : Number(a) === b;

/** 🧰 Grid, sheet tree, details pane and staged-action helpers of one XLSX editor session. */
export function workbook(s: Awaited<ReturnType<typeof session>>) {
  const {page, record, waitFor} = s;
  const node = (key: string) => `[data-ui-node-key="${key}"]`;
  const cell = (sheet: string, ref: string) => page.getByRole("grid", {name: sheet, exact: true}).first().locator(`[data-table-cell-id$="!${ref}"] input`);
  async function reveal(sheet: string, ref: string) {
    const input = cell(sheet, ref);
    if ((await input.count()) > 0) return true;
    const grid = page.getByRole("grid", {name: sheet, exact: true}).first();
    const scroller = grid.locator('[data-slot="table-window-scroll"]');
    if (!(await scroller.hover({timeout: 15_000}).then(() => true, () => false))) return false;
    const coordinate = /^([A-Z]+)([1-9][0-9]*)$/.exec(ref);
    if (!coordinate) return false;
    const row = Number(coordinate[2]);
    const col = [...coordinate[1]!].reduce((value, char) => value * 26 + char.charCodeAt(0) - 64, 0);
    const rendered = () => grid.locator("input[aria-label]").evaluateAll(controls => controls.reduce((bounds, control) => {
      const position = /!([A-Z]+)([1-9][0-9]*)$/.exec(control.closest("[data-table-cell-id]")?.getAttribute("data-table-cell-id") ?? "");
      if (!position) return bounds;
      const row = Number(position[2]);
      const col = [...position[1]!].reduce((value, char) => value * 26 + char.charCodeAt(0) - 64, 0);
      return {firstRow: Math.min(bounds.firstRow, row), lastRow: Math.max(bounds.lastRow, row),
        firstCol: Math.min(bounds.firstCol, col), lastCol: Math.max(bounds.lastCol, col)};
    }, {firstRow: Infinity, lastRow: 0, firstCol: Infinity, lastCol: 0}));
    const wheel = (target: number, lower: number, upper: number) => target < lower ? -48 : target > upper ? 48 : 0;
    for (let step = 0; step < 80 && (await input.count()) === 0; step += 1) {
      const bounds = await rendered();
      const x = wheel(col, bounds.firstCol, bounds.lastCol);
      const y = wheel(row, bounds.firstRow, bounds.lastRow);
      if (bounds.lastRow && !x && !y) break;
      if (bounds.lastRow) await page.mouse.wheel(x, y);
      await page.waitForTimeout(400);
    }
    await waitFor(5_000, async () => (await input.count()) > 0);
    await page.waitForTimeout(800);
    return (await input.count()) > 0;
  }
  const value = async (sheet: string, ref: string) => { await reveal(sheet, ref); return cell(sheet, ref).inputValue({timeout: 5_000}).catch(() => null); };
  async function draft(sheet: string, ref: string) {
    if (!await reveal(sheet, ref)) return null;
    const input = cell(sheet, ref);
    await input.focus({timeout: 5_000});
    try { return await input.inputValue({timeout: 5_000}); }
    finally { await input.blur(); }
  }
  const worksheetRows = page.locator('[data-ui-node-key="xlsx-sheets"]:visible').getByRole("treeitem")
    .filter({hasNot: page.locator('[id$="xlsx-sheets-add-button"]')});
  const sheetRow = (name: string) => worksheetRows.filter({has: page.getByText(name, {exact: true})});
  const sheetLabels = () => worksheetRows.evaluateAll(rows => rows.map(row => ((row as HTMLElement).innerText ?? "").trim().split("\n")[0]!.trim()));
  async function openSheet(name: string) {
    const grid = page.getByRole("grid", {name, exact: true}).first();
    if (await grid.isVisible()) return true;
    const item = sheetRow(name).first();
    if (!(await item.isVisible())) return false;
    await item.getByText(name, {exact: true}).click();
    return !!(await waitFor(30_000, () => grid.isVisible()));
  }
  async function setCell(sheet: string, ref: string, text: string, shown = text) {
    const input = cell(sheet, ref), seen = (await s.notices()).length;
    await openSheet(sheet);
    await reveal(sheet, ref);
    await input.waitFor({state: "visible", timeout: 30_000}).catch(() => undefined);
    if ((await input.count()) === 0) return record(`edit:${sheet}!${ref}`, false, "cell input absent");
    await input.focus();
    await input.fill(text);
    const entered = await input.inputValue();
    if (entered !== text) {
      await input.press("Escape");
      return record(`edit:${sheet}!${ref}`, false, `expected draft ${JSON.stringify(text)}, got ${JSON.stringify(entered)}`);
    }
    await input.press("Enter");
    if (shown !== text) {
      await waitFor(15_000, async () => (await input.getAttribute("data-draft-dirty", {timeout: 1_000}).catch(() => undefined)) === null);
      await input.press("Tab");
    }
    await input.blur().catch(() => undefined);
    const ok = await waitFor(30_000, async () => input.evaluate((control, expected) =>
      (control as HTMLInputElement).value === expected && !control.hasAttribute("data-draft-dirty"), shown,
    {timeout: 1_000}).catch(() => false));
    const dirty = await input.getAttribute("data-draft-dirty").catch(() => null);
    const alert = ok ? null : await input.evaluate(control => control.closest('[role="gridcell"]')?.querySelector('[role="alert"]')?.textContent?.trim() ?? null, undefined, {timeout: 1_000}).catch(() => null);
    const focused = ok ? null : await input.evaluate(control => document.activeElement === control, undefined, {timeout: 1_000}).catch(() => null);
    return record(`edit:${sheet}!${ref}`, !!ok, `typed ${JSON.stringify(text)} shows ${JSON.stringify(await value(sheet, ref))}${ok ? "" : ` focused=${focused} dirty=${dirty} alert=${JSON.stringify(alert)} notices=${JSON.stringify((await s.notices()).slice(seen, seen + 3))}`}`);
  }
  async function command(id: string, argumentsById: Record<string, string>, requiredEmptyArgument?: string) {
    if (!(await s.clickAppCommand(id, true))) throw new Error(`The app command panel does not contain ${id}.`);
    const execute = page.locator(`[id^="command-"][id$=".${id}-execute"]`);
    for (const [argument, value] of Object.entries(argumentsById)) {
      const field = page.locator(`[id^="command."][id$=".${id}.arg.${argument}.input"]`);
      if (argument === requiredEmptyArgument) {
        if (await field.inputValue({timeout: 15_000}) !== "" || await execute.isEnabled()) {
          throw new Error(`Command ${id} must await a value for ${argument}.`);
        }
        await field.fill(value, {timeout: 15_000});
        if (!(await waitFor(15_000, () => execute.isEnabled()))) {
          throw new Error(`Command ${id} did not stage ${argument}.`);
        }
        await field.fill("", {timeout: 15_000});
        if (!(await waitFor(15_000, () => execute.isDisabled()))) {
          throw new Error(`Command ${id} retained its cleared ${argument}.`);
        }
      }
      await field.fill(value, {timeout: 15_000});
      await field.press("Tab");
    }
    if (!(await waitFor(15_000, () => execute.isEnabled()))) {
      const reason = await execute.evaluate(element => ({disabled: element.getAttribute("aria-disabled"), title: element.getAttribute("title"), description: (element.getAttribute("aria-describedby") ?? "").split(/\s+/u).filter(Boolean).map(id => document.getElementById(id)?.textContent?.trim() ?? id)}));
      throw new Error(`Command ${id} is not enabled: ${JSON.stringify(reason)}`);
    }
    await execute.click({timeout: 15_000});
    await s.closeCommandPanel();
    return id;
  }
  async function stagedAction(verb: string, args: Record<string, string>) {
    const form = page.locator(`[id$=".${verb}.arg.${Object.keys(args)[0]}.input"]`).first();
    for (let attempt = 0; attempt < 3 && !(await form.isVisible().catch(() => false)); attempt += 1) { await s.clickAction(verb, true); await page.waitForTimeout(800); }
    const filled: string[] = [];
    for (const [key, v] of Object.entries(args)) filled.push(await matrix.fillStagedArgument(page, key, v, "@liveId"));
    const submitted = await matrix.submitStagedVerb(page, verb);
    await page.waitForTimeout(500);
    await s.closeCommandPanel();
    return `${filled.join(" ")} submit=${submitted}`;
  }
  async function detailsText(pointer: string) {
    const input = page.locator(node(detailsControlId(pointer, "text"))).first();
    if ((await input.count()) > 0) return input.inputValue();
    const text = page.locator(node(detailsControlId(pointer, "text").replace(/-text$/, "-read-only"))).first();
    return (await text.count()) > 0 ? ((await text.textContent()) ?? "").trim() : null;
  }

  async function openChain(pointer: string) {
    await collapseDetails("/opc");
    const part = pointer.match(/^\/xmlParts\/(\d+)/)?.[1];
    if (part !== undefined) for (let n = 0; n < 16; n += 1) if (String(n) !== part) await collapseDetails(`/xmlParts/${n}`);
    return reachDetails(pointer);
  }
  async function editDetails(pointer: string, next: string) {
    const input = page.locator(node(detailsControlId(pointer, "text"))).first();
    for (let attempt = 0; attempt < 2; attempt += 1) {
      if (await openChain(pointer) && await waitFor(15_000, async () => {
        if ((await input.count()) > 0) return true;
        await scrollLastExpandedIntoView();
        return false;
      })) break;
      if (attempt === 0) await collapseChain(pointer);
    }
    let via = "details-field";
    if ((await input.count()) > 0) { await input.scrollIntoViewIfNeeded().catch(() => undefined); await input.fill(next); await input.press("Enter"); await input.blur().catch(() => undefined); }
    else {
      const rows = await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 24)}:${e.getAttribute("aria-expanded")}`).join(","));
      via = `rail setSnapshotValue ${await stagedAction("setSnapshotValue", {path: pointer, value: next})} (field absent; visible rows ${rows})`;
    }
    await page.waitForTimeout(2_500);
    await collapseChain(pointer);
    return via;
  }
  async function collapseChain(pointer: string) {
    const parts = pointer.split("/").slice(1);
    for (let n = parts.length - 1; n >= 2; n -= 1) {
      const prefix = "/" + parts.slice(0, n).join("/");
      if (!/\/(children|attrs)$/.test(prefix)) await collapseDetails(prefix);
    }
  }
  async function expandDetails(pointer: string) {
    const key = detailsControlId(pointer, "text").replace(/-text$/, "");
    const item = page.locator(`[role="treeitem"][id*="snapshot-details"][id$="${key}"]`).first();
    if ((await item.count()) === 0 && !(await waitFor(8_000, async () => (await item.count()) > 0))) return false;
    if ((await item.getAttribute("aria-expanded")) === "false") { await item.dispatchEvent("click"); await waitFor(10_000, async () => (await item.getAttribute("aria-expanded")) === "true"); }
    await item.evaluate(e => e.scrollIntoView({block: "start"})).catch(() => undefined);
    return true;
  }
  async function collapseDetails(pointer: string) {
    const key = detailsControlId(pointer, "text").replace(/-text$/, "");
    const item = page.locator(`[role="treeitem"][id*="snapshot-details"][id$="${key}"]`).first();
    if ((await item.count()) > 0 && (await item.getAttribute("aria-expanded")) === "true") { await item.dispatchEvent("click"); await waitFor(10_000, async () => (await item.getAttribute("aria-expanded")) === "false"); }
  }
  async function partIndex(path: string) {
    await collapseDetails("/opc");
    await expandDetails("/xmlParts");
    for (let n = 0; n < 16; n += 1) {
      if (!(await expandDetails(`/xmlParts/${n}`))) break;
      const text = await waitFor(5_000, async () => detailsText(`/xmlParts/${n}/path`));
      await collapseDetails(`/xmlParts/${n}`);
      if (text === path) return n;
    }
    return -1;
  }

  const scrollLastExpandedIntoView = () => page.evaluate(() => { [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"][aria-expanded="true"]')].at(-1)?.scrollIntoView({block: "start"}); });
  async function reachDetails(pointer: string) {
    const parts = pointer.split("/").slice(1);
    let parent: ReturnType<typeof page.locator> | undefined;
    for (let n = 1; n <= parts.length; n += 1) {
      const prefix = "/" + parts.slice(0, n).join("/");
      if (/\/(children|attrs)$/.test(prefix) || n === parts.length) continue;
      const key = detailsControlId(prefix, "text").replace(/-text$/, "");
      const item = page.locator(`[role="treeitem"][id*="snapshot-details"][id$="${key}"]`).first();
      for (let attempt = 0; attempt < 14 && (await item.count()) === 0; attempt += 1) {
        await parent?.evaluate(row => row.scrollIntoView({block: "start"}), undefined, {timeout: 1_000}).catch(() => undefined);
        await page.waitForTimeout(450);
      }
      if ((await item.count()) === 0) { if (process.env.E2E_DEBUG) console.log("DEBUG unreachable", prefix, await page.evaluate(() => [...document.querySelectorAll('[role="treeitem"][id*="snapshot-details"]')].map(e => `${e.getAttribute("aria-expanded")}|${((e as HTMLElement).innerText ?? "").trim().split("\n")[0]!.slice(0, 16)}`).join(" ; "))); return false; }
      if ((await item.getAttribute("aria-expanded")) === "false") {
        await item.dispatchEvent("click");
        const expanded = await waitFor(10_000, async () => await item.getAttribute("aria-expanded", {timeout: 1_000}).catch(() => null) === "true");
        if (!expanded) return false;
      }
      await item.evaluate(e => e.scrollIntoView({block: "start"})).catch(() => undefined);
      parent = item;
      await page.waitForTimeout(250);
    }
    return true;
  }
  async function cachedValue(part: number, row: number, cell: number, sheetData = 0) {
    const pointer = `/xmlParts/${part}/document/root/children/${sheetData}/children/${row}/children/${cell}/children/1/children/0/text`;
    await collapseDetails("/opc");
    for (let n = 0; n < 16; n += 1) if (n !== part) await collapseDetails(`/xmlParts/${n}`);
    await expandDetails("/xmlParts");
    const reached = await reachDetails(pointer);
    const text = reached ? await waitFor(10_000, async () => { const v = await detailsText(pointer); if (v === null) { await scrollLastExpandedIntoView(); } return v; }) : null;
    const cellPointer = `/xmlParts/${part}/document/root/children/${sheetData}/children/${row}/children/${cell}`;
    for (const open of [`${cellPointer}/children/1`, cellPointer, `/xmlParts/${part}/document/root/children/${sheetData}/children/${row}`]) await collapseDetails(open);
    await collapseDetails(`/xmlParts/${part}`);
    return text;
  }
  const gridSnapshot = (sheet: string) => page.evaluate(sheet => Object.fromEntries([...document.querySelectorAll(`[role="grid"][aria-label="${sheet}"] input[aria-label]`)].map(e => [e.getAttribute("aria-label")!, (e as HTMLInputElement).value])), sheet);

  async function save(name: string, out: string) {
    const saved = await s.download(() => s.clickAction("saveArtifactFile"), join(out, name));
    record(`save:${name}`, saved.ok && saved.notes.some(n => n.startsWith("shell.documentTransfer.file-saved|")), `download=${saved.ok ? saved.name : "none"} notes=${JSON.stringify(saved.notes.slice(0, 2))}`);
    return saved;
  }
  return {cachedValue, gridSnapshot, cell, reveal, value, draft, sheetRow, sheetLabels, openSheet, setCell, command, stagedAction, detailsText, expandDetails, openChain, editDetails, partIndex, save};
}
