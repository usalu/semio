import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";

/** ⏪️ The History panel of the XLSX editor end to end through the UI: rows and shell notes, the three command filters, check-in, checkpoint commit and checkout, alternatives, history edit (edit, accept, finalize, withdraw, restore), document archive export and import, persistence across a reload and the a11y names of the grid axes and the sheet tree; saved files are judged with openpyxl and `formulas` (`e2e-oracle.py`).
 * Usage: `bun e2e-history.ts <en|de> <serve-url>`; run it through `repo capacity run` (the warden ends an unadmitted browser). Action ids: `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs`; panel: `⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs`. */
const [locale = "en", serve = "http://127.0.0.1:6073/"] = process.argv.slice(2) as ["en" | "de", string];
const out = join(import.meta.dir, "🗑️generated/history", locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const {value, cell, setCell, save, sheetLabels} = workbook(s);
const de = locale === "de";
const T = de
  ? {filter: ["Alle", "Ohne Mutationen", "Nur Mutationen"], edit: /^Bearbeiten$/u, accept: /^Übernehmen$/u, finalize: /^Abschließen$/u, withdraw: /^Zurückziehen$/u, restore: /^Wiederherstellen$/u, exit: /^Beenden$/u, switch: /^Wechseln$/u, sheets: "Tabellenblätter", row: /\bZeile:/u, column: /\bSpalte:/u, checkin: "Einchecken", shellRow: /öffnen|speichern|datei|export/iu}
  : {filter: ["All", "Without Mutations", "Only Mutations"], edit: /^Edit$/u, accept: /^Accept$/u, finalize: /^Finalize$/u, withdraw: /^Withdraw$/u, restore: /^Restore$/u, exit: /^Exit$/u, switch: /^Switch$/u, sheets: "Sheets", row: /\bRow:/u, column: /\bColumn:/u, checkin: "Check In", shellRow: /open|save|file|export/iu};
const consoleLines: string[] = [];
let expectedConflictFault = -1;
page.on("console", m => { consoleLines.push(`${m.type()}: ${m.text().slice(0, 400)}`); if (consoleLines.length > 400) consoleLines.shift(); });

type Row = {id: string; seq: number; label: string; dimmed: boolean};
const ledger = async (): Promise<Row[]> => (await matrix.readShell(page)).ledger.flatMap((row: {id: string; label: string; dimmed: boolean}) => { const m = /framework\.history\.entry\.(\d+)$/.exec(row.id); return m ? [{...row, seq: Number(m[1])}] : []; });
const item = (name: string) => page.locator(`[id$="/framework.history.${name}"]`).first();
const hit = async (target: ReturnType<typeof page.locator>) => { await target.scrollIntoViewIfNeeded({timeout: 4_000}).catch(() => undefined); await target.click({timeout: 8_000}).catch(() => target.click({force: true, timeout: 8_000})); };
const press = async (name: string) => { const run = page.locator(`[id$="/framework.history.${name}/framework.history.${name}.run"]`).first(); await hit((await run.count()) > 0 ? run : item(name)); };
const enabled = async (name: string) => (await item(name).count()) > 0 && (await item(name).getAttribute("aria-disabled")) !== "true" && (await item(name).evaluate(e => !(e as HTMLElement).hasAttribute("disabled")).catch(() => false));
const checkinText = async () => ((await page.locator('[id$="/framework.history.checkin"]').first().innerText().catch(() => "")) ?? "").replace(/\s+/g, " ").trim();
const pending = async () => Number(/\((\d+)\)/.exec(await checkinText())?.[1] ?? 0);
const grid = async (ref: string, sheet = "Calc") => value(sheet, ref);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const pressChord = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); };

const diagnose = async (why: string) => {
  const rows = await ledger();
  const panel = await page.evaluate(() => [...document.querySelectorAll('[id*="framework.history"]')].map(e => `${e.id.replace(/^.*::framework\.panel\.history\//, "")}|${e.getAttribute("role")}|${e.getAttribute("aria-disabled") ?? ""}|${((e as HTMLElement).innerText ?? "").replace(/\s+/g, " ").slice(0, 50)}`).slice(0, 80));
  await shot(`failure-${why.replace(/\W+/g, "-").slice(0, 30)}`);
  writeFileSync(join(out, "failure.json"), JSON.stringify({why, notices: (await s.notices()).slice(-12), faults: s.faults, ledger: rows, panel, console: consoleLines.slice(-60)}, null, 1));
  console.log(`[e2e ${locale}] DIAGNOSTIC ${why}\n  notices: ${JSON.stringify((await s.notices()).slice(-5))}\n  panel: ${JSON.stringify(panel.slice(0, 30))}\n  console: ${JSON.stringify(consoleLines.slice(-6))}`);
};
const section = async (name: string, body: () => Promise<void>) => {
  try { await body(); } catch (error) { record(`${name}:aborted`, false, String(error).split("\n")[0]!.slice(0, 300)); await diagnose(name); }
};
const comboChoose = async (label: string) => {
  const combo = page.locator('[id$="framework.history.filter.control"]').first();
  await hit(combo);
  const option = page.getByRole("option", {name: label, exact: true}).first();
  await option.waitFor({state: "visible", timeout: 8_000});
  await option.click();
  await page.waitForTimeout(1_200);
  return ((await combo.innerText().catch(() => "")) ?? "").trim();
};
const settled = async () => { let last = ""; for (let n = 0; n < 20; n += 1) { const now = JSON.stringify((await ledger()).map(r => r.id)); if (now === last) return JSON.parse(now) as string[]; last = now; await page.waitForTimeout(700); } return JSON.parse(last) as string[]; };
const expandRow = async (row: Row) => {
  const el = page.locator(`[id$="framework.history.entry.${row.seq}"]`).first();
  if ((await el.getAttribute("aria-expanded")) !== "true") { await hit(el); await page.waitForTimeout(800); }
  return el;
};
const mutationChildren = (seq: number) => page.locator(`[data-tree-window-key="framework.history.entry.${seq}"] [role="treeitem"][id*="framework.history.mutation."]`);
const rowButton = async (parent: ReturnType<typeof page.locator>, name: RegExp) => {
  const named = parent.getByRole("button", {name}).first();
  if ((await named.count()) > 0) return named;
  return parent.locator("button").filter({hasText: name}).first();
};
const saved = (name: string) => save(name, out);
let rowsBeforeArchive: Row[] = [];
let mutationLabels: string[] = [];
const isCellMutation = (row: Row) => mutationLabels.some(label => row.label === label || row.label.startsWith(`${label} `));

try {
  await s.boot();
  const opened = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  record("open:formulas", opened.opened.length > 0, `windows=${opened.opened.length} notes=${JSON.stringify(opened.notes.slice(0, 1))}`);
  if (opened.opened.length === 0) throw new Error("no editor window");
  await waitFor(60_000, async () => (await value("Calc", "A1")) !== null);
  const kept = await page.evaluate(() => document.querySelector('[data-semio-local-document-id][aria-current="true"]')?.getAttribute("data-semio-local-document-id") ?? null);
  record("history-panel:raised", ["ok", "already-open"].includes(await matrix.raiseHistory(page)) || (await page.locator('[id$="framework.history.commands"]').count()) > 0, "History panel open");
  await page.waitForTimeout(1_500);
  const base = {A1: await grid("A1"), A2: await grid("A2"), D2: await grid("D2")};
  record("base-state", base.A1 === "2" && base.A2 === "3" && base.D2 === "", JSON.stringify(base));

  record("checkpoint:checkout-disabled-without-checkpoint", !(await enabled("checkoutCheckpoint")), "Checkout Checkpoint starts disabled while no checkpoint exists");
  await section("a11y", async () => {
    const axes = await page.evaluate(() => { const g = document.querySelector('[role="grid"]'); const labels = [...(g?.querySelectorAll("[aria-label]") ?? [])].map(e => e.getAttribute("aria-label") ?? ""); const headers = [...(g?.querySelectorAll('[role="columnheader"], [role="rowheader"]') ?? [])].map(e => `${e.getAttribute("role")}:${e.getAttribute("aria-label") ?? (e as HTMLElement).innerText ?? ""}`); return {labels: labels.slice(0, 12), headers: headers.slice(0, 6), text: (document.body.innerText.match(/(?:Row|Zeile|Column|Spalte)[^\n]{0,30}/g) ?? []).slice(0, 4)}; });
    const named = (re: RegExp) => axes.labels.some(l => re.test(l)) || axes.text.some(t => re.test(t)), hasRow = named(T.row), hasColumn = named(T.column);
    record("a11y:grid-axes-named", hasRow && hasColumn, `${de ? "Zeile/Spalte" : "Row/Column"} names: labels=${JSON.stringify(axes.labels.slice(0, 6))} headers=${JSON.stringify(axes.headers.slice(0, 3))} text=${JSON.stringify(axes.text)}`);
    const tree = await page.evaluate(() => { const first = document.querySelector('[role="treeitem"][id*="xlsx-sheet-"]'); const tree = first?.closest('[role="tree"]') ?? null; const by = tree?.getAttribute("aria-labelledby"); return {label: tree?.getAttribute("aria-label") ?? null, labelledby: by ? [...by.split(/\s+/)].map(id => document.getElementById(id)?.textContent?.trim() ?? "").join(" ") : null}; });
    record("a11y:sheet-tree-label", tree.label === T.sheets || tree.labelledby === T.sheets, `tree aria-label=${JSON.stringify(tree.label)} labelledby text=${JSON.stringify(tree.labelledby)} (want ${T.sheets})`);
    const gridName = await page.evaluate(() => document.querySelector('[role="grid"]')?.getAttribute("aria-label") ?? null);
    record("a11y:grid-named-after-sheet", gridName === "Calc", `grid aria-label=${JSON.stringify(gridName)}`);
  });

  await section("rows", async () => {
    const before = await ledger();
    const edits: Row[][] = [];
    let known = new Set(before.map(r => r.id));
    for (const [ref, text] of [["A1", "10"], ["A2", "20"], ["D2", "third"]] as const) {
      await setCell("Calc", ref, text);
      const fresh = await waitFor(20_000, async () => { const rows = (await ledger()).filter(r => !known.has(r.id)); return rows.length > 0 ? rows : null; });
      const mutation = fresh?.reduce((a, b) => (a.seq > b.seq ? a : b));
      record(`rows:edit-${ref}-adds-a-mutation-row`, !!mutation, `new rows ${JSON.stringify(fresh?.map(r => `${r.seq}:${r.label}`) ?? [])}; mutation row ${mutation?.seq}:${mutation?.label} (shell notes of panel toggles may precede it)`);
      edits.push(mutation ? [mutation] : []);
      known = new Set((await ledger()).map(r => r.id));
    }
    const labels = new Set(edits.flat().map(r => r.label));
    const labelOf = (i: number) => edits[i]?.[0]?.label ?? "";
    mutationLabels = [...new Set([labelOf(0), labelOf(2)].filter(l => l.length > 0))];
    record("rows:labels-localized", labelOf(0).length > 0 && labelOf(0) === labelOf(1) && labelOf(2).length > 0 && labelOf(2) !== labelOf(0) && (de ? !/^(Set Cell|Insert cell)$/iu.test(labelOf(0)) && !/^(Set Cell|Insert cell)$/iu.test(labelOf(2)) : /^Set Cell$/u.test(labelOf(0)) && /^Insert cell$/u.test(labelOf(2))), `labels ${JSON.stringify([...labels])}: A1/A2 share one, D2 (new cell) another, ${de ? "German" : "English"}`);
    record("rows:seq-increases", edits.flat().every((r, i, all) => i === 0 || r.seq > all[i - 1]!.seq), JSON.stringify(edits.flat().map(r => r.seq)));
    await shot("01-rows");
  });

  await section("shell-notes", async () => {
    const before = await ledger();
    const download = await save("history-notes.xlsx", out);
    await page.waitForTimeout(1_500);
    const after = await ledger(), added = after.filter(r => !before.some(b => b.id === r.id));
    record("shell-notes:save-adds-row", download.ok && added.length > 0 && added.some(r => T.shellRow.test(r.label)), `rows added by Save File: ${JSON.stringify(added.map(r => `${r.seq}:${r.label}`))}; all labels ${JSON.stringify(after.map(r => r.label))}`);
    if (download.ok) {
      const o = oracle(download.path), c = o.sheets.Calc?.cells ?? {};
      record("shell-notes:saved-file-oracle", near(c.A1?.value, 10) && near(c.A2?.value, 20) && c.D2?.value === "third" && near(o.recalculated["CALC!B2"], 40), `A1=${c.A1?.value} A2=${c.A2?.value} D2=${c.D2?.value} B2 recalculated=${JSON.stringify(o.recalculated["CALC!B2"])}`);
    }
  });

  await section("filter", async () => {
    const all = await comboChoose(T.filter[0]!); await settled(); const allRows = await ledger();
    const without = await comboChoose(T.filter[1]!); await settled(); const withoutRows = await ledger();
    const only = await comboChoose(T.filter[2]!); await settled(); const onlyRows = await ledger();
    record("filter:all-shows-everything", allRows.length >= 3, `${T.filter[0]} -> ${allRows.length} rows (${JSON.stringify(all)})`);
    record("filter:only-mutations-are-the-three-edits", onlyRows.length === 3 && onlyRows.every(r => allRows.some(a => a.id === r.id)), `${JSON.stringify(onlyRows.map(r => `${r.seq}:${r.label}`))}`);
    record("filter:only-mutations", onlyRows.length >= 3 && onlyRows.length <= allRows.length && onlyRows.every(r => allRows.some(a => a.id === r.id)), `${T.filter[2]} -> ${onlyRows.length} rows, subset of All=${allRows.length} (${JSON.stringify(only)})`);
    record("filter:without-mutations", withoutRows.length < allRows.length && withoutRows.every(r => !onlyRows.some(o => o.id === r.id)), `${T.filter[1]} -> ${withoutRows.length} rows, disjoint from Only (${JSON.stringify(without)})`);
    record("filter:partition", withoutRows.length + onlyRows.length === allRows.length, `without ${withoutRows.length} + only ${onlyRows.length} = all ${allRows.length}`);
    await comboChoose(T.filter[0]!);
    await settled();
    record("filter:back-to-all", (await ledger()).length === allRows.length, `rows after returning to ${T.filter[0]}: ${JSON.stringify((await ledger()).map(r => `${r.seq}:${r.label}`))} (before ${allRows.length})`);
  });

  await section("checkin", async () => {
    const n = await pending();
    record("checkin:count-shows-uncommitted", n >= 3, `${await checkinText()} (uncommitted ${n})`);
    await hit(item("checkin"));
    const cleared = await waitFor(20_000, async () => (await pending()) === 0);
    record("checkin:count-resets", !!cleared, `after check-in: ${await checkinText()}`);
    record("checkin:creates-a-checkpoint", await enabled("checkoutCheckpoint"), `Checkout Checkpoint enabled after check-in: ${await enabled("checkoutCheckpoint")}`);
    await setCell("Calc", "A1", "11");
    record("checkin:count-counts-again", !!(await waitFor(15_000, async () => (await pending()) === 1)), await checkinText());
  });

  await section("checkpoint", async () => {
    await setCell("Calc", "A1", "42");
    await press("commitCheckpoint");
    const open = await waitFor(20_000, async () => (await enabled("checkoutCheckpoint")) || null);
    record("checkpoint:commit-enables-checkout", !!open, `checkout enabled=${await enabled("checkoutCheckpoint")}`);
    await setCell("Calc", "A1", "77");
    await press("checkoutCheckpoint");
    const back = await waitFor(30_000, async () => ((await grid("A1")) === "42" ? true : null));
    record("checkpoint:checkout-restores-cells", !!back, `A1=${await grid("A1")} (want 42)`);
    const file = await saved("checkpoint.xlsx");
    if (file.ok) { const c = oracle(file.path).sheets.Calc?.cells ?? {}; record("checkpoint:saved-file-oracle", near(c.A1?.value, 42), `openpyxl A1=${c.A1?.value} (want 42)`); }
    const digest = async () => JSON.stringify([matrix.witness(await matrix.readShell(page)).ledger, await grid("A1")]);
    const beforeUndo = await digest();
    const undoSettled = async () => await waitFor(15_000, async () => (await digest()) !== beforeUndo)
      && await waitFor(20_000, async () => { const first = await digest(); await page.waitForTimeout(1_000); return (await digest()) === first; });
    const faultsBeforeRace = s.faults.length;
    await pressChord(`${mod}+z`);
    const race = cell("Calc", "C3");
    const raceState = () => page.evaluate(() => { const c = document.querySelector<HTMLInputElement>('[role="grid"][aria-label="Calc"] input[aria-label="C3"]'); const host = c?.closest('[role="gridcell"]'); return {value: c?.value ?? null, dirty: c?.hasAttribute("data-draft-dirty") ?? false, alert: (host?.querySelector('[role="alert"]')?.textContent ?? "").trim()}; });
    await race.fill("31"); await race.press("Enter"); await race.blur().catch(() => undefined);
    const raced = await waitFor(30_000, async () => { const r = await raceState(); return r.value === "31" && !r.dirty ? "applied" : r.dirty && r.alert !== "" ? "conflict" : null; });
    record("undo-race:typed-edit-applies-or-announces-conflict", raced !== null, `${raced ?? "silent"}: ${JSON.stringify(await raceState())}`);
    if (raced === "conflict") {
      await race.press("Escape");
      const cleared = await waitFor(15_000, async () => { const r = await raceState(); return r.value !== null && !r.dirty && r.alert === ""; });
      const settled = await undoSettled();
      expectedConflictFault = s.faults.findIndex((fault, index) => index >= faultsBeforeRace && /^warning: input #\d+ set-cell refused: dispatch-failed .* — stdio\.xlsx\.transitional\.cell-conflict$/u.test(fault));
      if (cleared && settled) await race.fill("31");
      const staged = cleared && settled && await waitFor(5_000, async () => { const r = await raceState(); return r.value === "31" && r.dirty; });
      if (staged) await race.press("Enter");
      const again = staged && await waitFor(30_000, async () => { const r = await raceState(); return r.value === "31" && !r.dirty; });
      await race.blur().catch(() => undefined);
      record("undo-race:conflict-resolves-by-discard-and-retype", !!again, JSON.stringify({cleared, settled, staged, ...await raceState()}));
    } else {
      await undoSettled();
    }
    await shot("02-checkpoint");
  });

  await section("alternatives", async () => {
    const alts = () => page.locator('[id*="framework.history.alternative."]');
    const before = await alts().count();
    await setCell("Calc", "A2", "200");
    await press("createAlternative");
    const created = await waitFor(30_000, async () => ((await alts().count()) >= 2 ? true : null));
    record("alternatives:create-lists-two", !!created, `alternative rows ${before} -> ${await alts().count()}`);
    await setCell("Calc", "A2", "999");
    const current = await page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.alternative."]')].map(e => `${e.id.split("alternative.")[1]}:${((e as HTMLElement).innerText ?? "").replace(/\s+/g, " ")}`));
    record("alternatives:one-is-current", current.filter(t => /Current|Aktuell/u.test(t)).length === 1, JSON.stringify(current));
    const others = alts().filter({hasNot: page.locator('text=/Current|Aktuell/u')});
    const switchTo = async () => { const row = others.first(), button = await rowButton(row, T.switch); await row.hover().catch(() => undefined); await hit(button); };
    await switchTo();
    const gone = await waitFor(40_000, async () => ((await grid("A2")) === "200" ? true : null));
    record("alternatives:switch-shows-other-head", !!gone, `after switch A2=${await grid("A2")} (want 200, the alternative's own edit 999 is not here)`);
    await switchTo();
    const back = await waitFor(40_000, async () => ((await grid("A2")) === "999" ? true : null));
    record("alternatives:switch-back", !!back, `after switching back A2=${await grid("A2")} (want 999)`);
    const file = await saved("alternative.xlsx");
    if (file.ok) { const o = oracle(file.path), c = o.sheets.Calc?.cells ?? {}; record("alternatives:saved-file-oracle", near(c.A2?.value, 999) && near(o.recalculated["CALC!B2"], 1998), `A2=${c.A2?.value} B2 recalculated=${JSON.stringify(o.recalculated["CALC!B2"])} (want 999, 1998)`); }
    await shot("03-alternatives");
  });

  await section("history-edit", async () => {
    await comboChoose(T.filter[2]!);
    await settled();
    const target = (await ledger()).find(isCellMutation);
    if (!target) throw new Error("History contains no editable spreadsheet mutation.");
    await expandRow(target);
    const children = mutationChildren(target.seq);
    const windowState = await page.evaluate(seq => { const w = document.querySelector(`[data-tree-window-key="framework.history.entry.${seq}"]`); return w ? `length=${w.getAttribute("data-tree-window-length")} total=${w.getAttribute("data-tree-window-total")}` : "no window"; }, target.seq);
    const materialised = !!(await waitFor(15_000, async () => (await children.count()) > 0));
    record("history-edit:row-has-mutation-children", materialised, `row ${target.seq} ${target.label} children=${await children.count()}; nested window ${windowState}`);
    if (!materialised) return;
    const child = children.first();
    await child.hover().catch(() => undefined);
    await hit(await rowButton(child, T.edit));
    const editor = page.locator('[id*="framework.history.editor"]').first();
    record("history-edit:editor-opens", !!(await waitFor(20_000, async () => (await editor.count()) > 0)), `editor present=${(await editor.count()) > 0}`);
    const inputs = page.locator('[id*="framework.history.editor"] input, [id*="framework.history.editor"] textarea');
    await inputs.first().waitFor({state: "visible", timeout: 15_000});
    let input = inputs.first(), next = "55";
    for (let n = 0; n < await inputs.count(); n += 1) {
      const raw = await inputs.nth(n).inputValue().catch(() => ""), parsed = (() => { try { return JSON.parse(raw); } catch { return null; } })();
      if (parsed && parsed.kind === "number") { input = inputs.nth(n); next = JSON.stringify({...parsed, value: 55}); break; }
    }
    await input.fill(next); await input.press("Enter");
    await hit(page.getByRole("button", {name: T.accept}).first());
    const ready = await waitFor(40_000, async () => (await page.getByRole("button", {name: T.finalize}).first().isEnabled().catch(() => false)) || null);
    record("history-edit:accept-reaches-review-ready", !!ready, `Finalize enabled=${!!ready}`);
    await hit(page.getByRole("button", {name: T.finalize}).first());
    const overwrite = page.getByText(/^(Overwrite|Überschreiben)$/u).first();
    if (await waitFor(15_000, async () => (await overwrite.count()) > 0)) await hit(overwrite);
    else console.log("[e2e] dialog console:", JSON.stringify(consoleLines.filter(l => /dbg-dialog/.test(l)).slice(-3)), "finalize prompt options:", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('dialog, [role="dialog"], [role="alertdialog"], [data-slot*="dialog"], [data-slot*="modal"]')].map(e => `${e.tagName}#${e.id.slice(-40)}:${((e as HTMLElement).innerText ?? "").replace(/\s+/g, " ").slice(0, 120)}`).slice(0, 10))));
    const done = await waitFor(60_000, async () => (await page.locator('[id*="framework.history.timeTravel"]').count()) === 0);
    record("history-edit:finalize-closes-session", !!done, "time-travel band gone");
    const file = await saved("history-edit.xlsx");
    if (file.ok) { const c = oracle(file.path).sheets.Calc?.cells ?? {}; record("history-edit:saved-file-oracle", near(c.A1?.value, 55) || near(c.A2?.value, 55), `A1=${c.A1?.value} A2=${c.A2?.value} (the edited mutation carries 55)`); }
    await comboChoose(T.filter[0]!);
  });

  await section("history-withdraw-restore", async () => {
    await comboChoose(T.filter[2]!);
    await settled();
    const target = (await ledger()).find(isCellMutation);
    if (!target) throw new Error("History contains no spreadsheet mutation to withdraw.");
    await expandRow(target);
    const children = mutationChildren(target.seq), child = children.first();
    if (!(await waitFor(15_000, async () => (await children.count()) > 0))) { record("history-withdraw:row-has-mutation-children", false, "no mutation child materialised (see history-edit:row-has-mutation-children)"); return; }
    await child.hover().catch(() => undefined);
    await hit(await rowButton(child, T.withdraw));
    await hit(page.getByRole("button", {name: T.accept}).first());
    const withdrawn = await waitFor(20_000, async () => (await rowButton(child, T.restore).then(b => b.count())) > 0 || null);
    record("history-withdraw:row-offers-restore", !!withdrawn, "the withdrawn mutation offers Restore in place of Withdraw");
    await hit(await rowButton(child, T.restore));
    const back = await waitFor(20_000, async () => (await rowButton(child, T.withdraw).then(b => b.count())) > 0 || null);
    record("history-restore:row-offers-withdraw-again", !!back, "Restore drops the withdrawn draft");
    const timeTravel = page.locator('[id*="framework.history.timeTravel"]');
    if (await timeTravel.count() > 0) {
      await hit(page.getByRole("button", {name: T.exit}).first());
      if (!await waitFor(30_000, async () => await timeTravel.count() === 0)) throw new Error("History review remained active after Exit.");
    }
    await comboChoose(T.filter[0]!);
  });

  await section("archive", async () => {
    await comboChoose(T.filter[0]!);
    await settled();
    rowsBeforeArchive = await ledger();
    const exported = await s.download(() => s.clickAction("exportArtifactDocument"), join(out, "document.semio-archive"));
    record("archive:export", exported.ok && /\.semio-archive$/.test(exported.name), `${exported.ok ? exported.name : "no download"} notes=${JSON.stringify(exported.notes.slice(0, 2))}`);
    const previousRows = new Set(rowsBeforeArchive.map(row => row.id));
    const exportRows = await waitFor(15_000, async () => {
      const fresh = (await ledger()).filter(row => !previousRows.has(row.id) && /export|exportieren/iu.test(row.label));
      return fresh.length > 0 ? fresh : null;
    });
    record("archive:export-adds-shell-note-row", !!exportRows && exportRows.length > 0, `rows matching export: ${JSON.stringify((exportRows ?? []).map(r => `${r.seq}:${r.label}`))}`);
    if (!exported.ok) return;
    await settled();
    const stateBefore = {A1: await grid("A1"), A2: await grid("A2")};
    await setCell("Calc", "A1", "-1");
    const grown = await waitFor(20_000, async () => { const r = await ledger(); return r.some(x => !rowsBeforeArchive.some(k => k.id === x.id) && isCellMutation(x)) ? r : null; });
    rowsBeforeArchive = grown ?? rowsBeforeArchive;
    const bytes = new Uint8Array(readFileSync(exported.path));
    const seen = (await s.notices()).length, windowsBefore = await s.windowIds();
    s.page.removeAllListeners("filechooser");
    s.page.on("filechooser", c => { void c.setFiles([{name: exported.name, mimeType: "application/octet-stream", buffer: Buffer.from(bytes)}]); });
    await s.clickAction("importArtifactDocument");
    const imported = await waitFor(60_000, async () => (await s.notices()).slice(seen).find(n => /imported|importiert|import-failed/i.test(n)) ?? null);
    record("archive:import-notice", !!imported && !/failed/i.test(imported), `notice ${JSON.stringify(imported)}`);
    const fresh = await waitFor(60_000, async () => { const w = (await s.windowIds()).filter(id => !windowsBefore.includes(id)); return w.length > 0 ? w : null; });
    record("archive:import-opens-new-document", !!fresh, `new windows ${JSON.stringify(fresh)}`);
    const rendered = await waitFor(90_000, async () => (await page.locator('[role="grid"]').count()) > 0);
    record("archive:import-renders-with-history-panel-open", !!rendered, `grid after import: ${rendered ? "present" : "absent for 90 s (the Workbook window stays a skeleton)"}`);
    if (!rendered) {
      await page.evaluate(() => (document.querySelector('[data-slot="panel-tab-button"][id="framework.panel.history"], [id="framework.panel.history"]') as HTMLElement | null)?.click());
      const afterToggle = await waitFor(60_000, async () => (await page.locator('[role="grid"]').count()) > 0);
      record("archive:import-renders-after-toggling-history-panel", !!afterToggle, `grid after hiding the History panel: ${afterToggle ? "present" : "absent"}`);
      if (!afterToggle) return;
    }
    await waitFor(60_000, async () => (await value("Calc", "A1")) !== null);
    const back = await waitFor(60_000, async () => ((await grid("A1")) === stateBefore.A1 ? true : null));
    record("archive:import-restores-document", !!back, `A1=${await grid("A1")} (exported with ${stateBefore.A1}), A2=${await grid("A2")} (exported with ${stateBefore.A2})`);
    const importedA1 = await grid("A1");
    const file = await saved("imported.xlsx");
    if (!file.ok) record("archive:save-after-import-diagnosis", false, `console: ${JSON.stringify(consoleLines.filter(l => /os-shell|natural-file|save/i.test(l)).slice(-4))}`);
    if (file.ok) { const c = oracle(file.path).sheets.Calc?.cells ?? {}; record("archive:saved-file-oracle", String(c.A1?.value) === String(Number(importedA1)), `openpyxl A1=${c.A1?.value} (the imported document shows ${importedA1}; exported view had ${stateBefore.A1})`); }
  });

  await section("persistence", async () => {
    const rows = rowsBeforeArchive;
    await page.goto(serve); await matrix.awaitBeacon(page, Date.now() + 300_000); await matrix.dismissIntroduction(page);
    const button = page.locator(`[data-semio-local-document-id=${JSON.stringify(kept)}]`).first();
    await button.waitFor({state: "visible", timeout: 120_000});
    const before = await s.windowIds(), seen = (await s.notices()).length;
    await button.click({timeout: 15_000});
    const again = await waitFor(120_000, async () => { const w = (await s.windowIds()).filter(id => !before.includes(id)); return w.length > 0 && (await s.notices()).slice(seen).some(n => n.startsWith("shell.documentTransfer.file-opened|")) ? w : null; });
    record("persistence:reopen", !!again, `kept=${kept} windows=${again?.length ?? 0}`);
    await waitFor(60_000, async () => (await value("Calc", "A1")) !== null);
    await matrix.raiseHistory(page); await page.waitForTimeout(2_000);
    const after = await waitFor(30_000, async () => { const r = await ledger(); return r.length >= rows.length ? r : null; }) ?? await ledger();
    const mutationsBefore = rows.filter(isCellMutation), mutationsAfter = after.filter(isCellMutation);
    const asText = (list: Row[]) => list.map(r => r.label);
    record("persistence:mutation-rows-identical-to-live", JSON.stringify(asText(mutationsBefore)) === JSON.stringify(asText(mutationsAfter)), `live ${JSON.stringify(asText(mutationsBefore).map(l => l.slice(0, 40)))} reloaded ${JSON.stringify(asText(mutationsAfter).map(l => l.slice(0, 40)))}`);
    const rawOp = /\b[a-z][a-z0-9]*(?:-[a-z0-9]+)+\s+[a-z][a-z0-9-]*=/;
    const rawRows = [...rows, ...after].filter(r => rawOp.test(r.label)).map(r => r.label.slice(0, 60));
    record("persistence:no-history-row-shows-a-raw-operation-line", rawRows.length === 0 && mutationsBefore.some(r => r.dimmed) && mutationsAfter.some(r => r.dimmed), `raw rows ${JSON.stringify(rawRows.slice(0, 3))}; undone mutation rows live ${mutationsBefore.filter(r => r.dimmed).length}, reloaded ${mutationsAfter.filter(r => r.dimmed).length}`);
    record("persistence:mutation-rows-survive-reload", mutationsBefore.length > 0 && mutationsAfter.length === mutationsBefore.length, `mutation rows ${mutationsBefore.length} before, ${mutationsAfter.length} after (labels ${JSON.stringify(mutationLabels)}); the session log kept ${rows.length} rows before the reload, ${after.length} after: ${JSON.stringify(after.map(r => r.label.slice(0, 24)))}`);
    record("persistence:sheets", JSON.stringify(await sheetLabels()) === '["Calc","Other"]', JSON.stringify(await sheetLabels()));
  });

  const unexpectedFaults = s.faults.filter((_, index) => index !== expectedConflictFault);
  record("faults", unexpectedFaults.length === 0, JSON.stringify([...new Set(unexpectedFaults)].slice(0, 5)));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  await diagnose(`fatal: ${String(error).slice(0, 200)}`);
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 1));
  writeFileSync(join(out, "table.md"), ["| step | verdict | detail |", "| --- | --- | --- |", ...s.verdicts.map(v => `| ${v.step} | ${v.status} | ${v.detail.replace(/\|/g, "/")} |`)].join("\n") + "\n");
  await s.browser.close();
  console.log(`[e2e ${locale}] RESULT ${s.verdicts.every(v => v.status === "pass") ? "PASS" : "FAIL"} ${s.verdicts.filter(v => v.status === "pass").length}/${s.verdicts.length}`);
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
