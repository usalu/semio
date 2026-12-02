import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";

/** ⏪️ `revertToCommand` through the real History panel on the XLSX editor: three cell edits (their panel-toggle shell notes precede the first mutation row), Backwards on the first mutation row, state, ledger (reverted rows stay listed, dimmed), redo of the reverted rows and the saved files checked with openpyxl (`e2e-oracle.py`).
 * Usage: `bun e2e-revert.ts <en|de> <serve-url>`. Production path: `step_framework_reserved_commit` with stage Revert. */
const [locale = "en", serve = "http://127.0.0.1:6073/"] = process.argv.slice(2) as ["en" | "de", string];
const out = join(import.meta.dir, "🗑️generated/revert", locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const {value, setCell, save} = workbook(s);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const press = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); };
const consoleLines: string[] = [];
page.on("console", m => { consoleLines.push(`${m.type()}: ${m.text().slice(0, 400)}`); if (consoleLines.length > 400) consoleLines.shift(); });

type Row = {id: string; seq: number; label: string; dimmed: boolean};
const ledger = async (): Promise<Row[]> => (await matrix.readShell(page)).ledger.flatMap((row: {id: string; label: string; dimmed: boolean}) => { const m = /framework\.history\.entry\.(\d+)$/.exec(row.id); return m ? [{...row, seq: Number(m[1])}] : []; });
const state = async () => ({A1: await value("Calc", "A1"), A2: await value("Calc", "A2"), D2: await value("Calc", "D2")});
const diagnose = async (why: string) => {
  const notices = await s.notices(), rows = await ledger(), menu = await page.evaluate(() => [...document.querySelectorAll('[role="menuitem"]')].map(e => (e.textContent ?? "").trim()));
  await shot("failure");
  writeFileSync(join(out, "failure.json"), JSON.stringify({why, notices: notices.slice(-12), faults: s.faults, openMenuItems: menu, ledger: rows, console: consoleLines.slice(-60)}, null, 1));
  console.log(`[e2e ${locale}] DIAGNOSTIC ${why}\n  visible notices: ${JSON.stringify(notices.slice(-6))}\n  open menu items: ${JSON.stringify(menu)}\n  console tail: ${JSON.stringify(consoleLines.slice(-8))}\n  screenshot: ${join(out, "failure.png")}`);
};
const must = async (step: string, ok: boolean, detail: string) => { record(step, ok, detail); if (!ok) { await diagnose(`${step}: ${detail}`); throw new Error(`precondition failed: ${step}`); } };

try {
  await s.boot();
  const opened = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  await must("open:formulas", opened.opened.length > 0, `windows=${opened.opened.length} notes=${JSON.stringify(opened.notes.slice(0, 1))}`);
  await waitFor(60_000, async () => (await value("Calc", "A1")) !== null);
  const raised = await matrix.raiseHistory(page);
  await page.waitForTimeout(1_500);
  await shot("01-history-open");
  const base = await state();
  await must("base-state", base.A1 === "2" && base.A2 === "3" && base.D2 === "", `A1=${base.A1} A2=${base.A2} D2=${JSON.stringify(base.D2)} (want 2, 3, empty); history raised: ${raised}`);

  const edits: {ref: string; text: string; rows: Row[]}[] = [];
  let known = new Set((await ledger()).map(r => r.id));
  for (const [ref, text] of [["A1", "10"], ["A2", "20"], ["D2", "third"]] as const) {
    await must(`edit:${ref}`, await setCell("Calc", ref, text), `typed ${text}`);
    const fresh = await waitFor(20_000, async () => { const rows = (await ledger()).filter(r => !known.has(r.id)); return rows.length > 0 ? rows : null; });
    await must(`history-row:${ref}`, !!fresh, fresh ? `new rows ${JSON.stringify(fresh.map(r => `${r.seq}:${r.label}`))}` : "the History panel gained no entry for this edit");
    edits.push({ref, text, rows: fresh!});
    known = new Set((await ledger()).map(r => r.id));
  }
  await must("history-rows:distinct-commands", new Set(edits.flatMap(e => e.rows.map(r => r.id))).size === edits.flatMap(e => e.rows).length, `rows per edit ${JSON.stringify(edits.map(e => e.rows.map(r => r.seq)))}`);
  const first = edits[0]!.rows.reduce((a, b) => (a.seq > b.seq ? a : b));
  const afterEdits = await ledger(), maxSeq = Math.max(...afterEdits.map(r => r.seq));
  await shot("02-three-edits");
  const edited = await state();
  await must("three-edits-shown", edited.A1 === "10" && edited.A2 === "20" && edited.D2 === "third", `A1=${edited.A1} A2=${edited.A2} D2=${edited.D2}`);

  const row = page.locator(`[id="${first.id}"]`).first();
  await must("first-edit-row-present", (await row.count()) === 1, `row ${first.id} (${first.label}) count=${await row.count()}`);
  await row.click({button: "right", timeout: 8_000}).catch(() => undefined);
  await page.waitForTimeout(800);
  const items = await page.evaluate(() => [...document.querySelectorAll('[role="menuitem"]')].map(e => (e.textContent ?? "").trim()));
  const want = locale === "en" ? /^Backwards$/u : /^Zurück bis hier$/u;
  const item = page.getByRole("menuitem", {name: want});
  await shot("03-row-menu");
  await must("revert-menu-item", (await item.count()) === 1, `menu items ${JSON.stringify(items)} (want exactly one ${want})`);
  const seenNotices = (await s.notices()).length;
  await item.first().click({timeout: 8_000});

  const reverted = await waitFor(30_000, async () => { const x = await state(); return x.A1 === "10" && x.A2 === "3" && x.D2 === "" ? x : null; });
  const now = await state(), notes = (await s.notices()).slice(seenNotices);
  await shot("04-reverted");
  record("revert:cells-show-state-at-first-command", !!reverted, `after Backwards on entry ${first.seq}: A1=${now.A1} (want 10) A2=${now.A2} (want 3) D2=${JSON.stringify(now.D2)} (want empty); notices=${JSON.stringify(notes.slice(0, 3))}`);
  if (!reverted) await diagnose("revert did not reach the state at the first command within 30 s (stalled or refused)");

  const settled = await waitFor(15_000, async () => (await ledger()).length >= afterEdits.length + 1);
  await page.waitForTimeout(1_500);
  const afterRevert = await ledger(), seqs = new Set(afterRevert.map(r => r.seq)), lost = afterEdits.filter(r => !seqs.has(r.seq)).map(r => r.seq), added = afterRevert.filter(r => !afterEdits.some(b => b.seq === r.seq));
  record("revert:history-gains-exactly-one-entry", !!settled && afterRevert.length === afterEdits.length + 1 && added.length === 1, `rows ${afterEdits.length} -> ${afterRevert.length}; added ${JSON.stringify(added.map(r => `${r.seq}:${r.label}`))}`);
  record("revert:history-drops-nothing", lost.length === 0, `dropped seqs: ${lost.join(",") || "none"}; before ${JSON.stringify(afterEdits.map(r => r.seq))} after ${JSON.stringify(afterRevert.map(r => r.seq))}`);
  record("revert:new-entry-is-newest", added.length === 1 && added[0]!.seq > maxSeq, `new seq ${added[0]?.seq} vs previous max ${maxSeq}; label ${JSON.stringify(added[0]?.label)}`);
  record("revert:later-edit-rows-still-listed", afterRevert.filter(r => edits.slice(1).some(e => e.rows.some(x => x.seq === r.seq))).length === edits.slice(1).flatMap(e => e.rows).length, `states ${JSON.stringify(afterRevert.map(r => `${r.seq}${r.dimmed ? "(dim)" : ""}`))}`);

  const savedReverted = await save("reverted.xlsx", out);
  if (savedReverted.ok) {
    const o = oracle(savedReverted.path), c = o.sheets.Calc?.cells ?? {};
    record("saved-reverted:cells", near(c.A1?.value, 10) && near(c.A2?.value, 3) && c.D2 === undefined, `openpyxl A1=${c.A1?.value} A2=${c.A2?.value} D2=${JSON.stringify(c.D2?.value)} (want 10, 3, absent)`);
    record("saved-reverted:dependent-caches", near(c.B1?.cached, 20) && near(c.B2?.cached, 6), `B1 cached=${c.B1?.cached} (want 20) B2 cached=${c.B2?.cached} (want 6); formulas lib B1=${JSON.stringify(o.recalculated["CALC!B1"])} B2=${JSON.stringify(o.recalculated["CALC!B2"])}`);
    record("saved-reverted:third-party-agrees", near(o.recalculated["CALC!B1"], 20) && near(o.recalculated["CALC!B2"], 6), `formulas library recalculation B1=${JSON.stringify(o.recalculated["CALC!B1"])} B2=${JSON.stringify(o.recalculated["CALC!B2"])}`);
  }

  const dimmed = afterRevert.filter(r => r.dimmed).length;
  let redos = 0;
  for (; redos < dimmed + 2; redos += 1) {
    const x = await state();
    if (x.A1 === "10" && x.A2 === "20" && x.D2 === "third") break;
    await press(`${mod}+Shift+z`);
    await waitFor(8_000, async () => { const y = await state(); return y.A1 !== x.A1 || y.A2 !== x.A2 || y.D2 !== x.D2 ? y : null; });
  }
  const restored = await state();
  await shot("05-redo-after-revert");
  record("redo-after-revert:restores-later-edits", restored.A1 === "10" && restored.A2 === "20" && restored.D2 === "third" && redos === dimmed, `${redos} redo(s) for ${dimmed} dimmed row(s): A1=${restored.A1} (want 10) A2=${restored.A2} (want 20) D2=${restored.D2} (want third)`);
  if (redos !== dimmed) await diagnose("redo after the revert did not restore the later edits one dimmed row per redo");

  const savedRestored = await save("revert-redone.xlsx", out);
  if (savedRestored.ok) {
    const o = oracle(savedRestored.path), c = o.sheets.Calc?.cells ?? {};
    record("saved-redone:cells", near(c.A1?.value, 10) && near(c.A2?.value, 20) && c.D2?.value === "third", `openpyxl A1=${c.A1?.value} A2=${c.A2?.value} D2=${JSON.stringify(c.D2?.value)} (want 10, 20, third)`);
    record("saved-redone:dependent-caches", near(c.B1?.cached, 20) && near(c.B2?.cached, 40) && near(o.recalculated["CALC!B2"], 40), `B1 cached=${c.B1?.cached} (want 20) B2 cached=${c.B2?.cached} (want 40); formulas lib B2=${JSON.stringify(o.recalculated["CALC!B2"])}`);
  }
  record("faults", s.faults.length === 0, JSON.stringify([...new Set(s.faults)].slice(0, 5)));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  if (!s.verdicts.some(v => v.status === "fail" && v.step !== "fatal")) await diagnose(`fatal: ${String(error).slice(0, 300)}`);
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 1));
  writeFileSync(join(out, "table.md"), ["| step | verdict | detail |", "| --- | --- | --- |", ...s.verdicts.map(v => `| ${v.step} | ${v.status} | ${v.detail.replace(/\|/g, "/")} |`)].join("\n") + "\n");
  await s.browser.close();
  console.log(`[e2e ${locale}] RESULT ${s.verdicts.every(v => v.status === "pass") ? "PASS" : "FAIL"} ${s.verdicts.filter(v => v.status === "pass").length}/${s.verdicts.length}`);
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
