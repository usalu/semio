import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {foreignZip, formulaWorkbook, strictWorkbook} from "./e2e-fixture.ts";

const [locale = "en", serve = "http://127.0.0.1:6072/"] = process.argv.slice(2) as ["en" | "de", string];
const out = join(import.meta.dir, "🗑️generated/e2e/features-" + locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const {value, sheetLabels, openSheet, setCell, stagedAction, editDetails, partIndex, save, cachedValue, gridSnapshot} = workbook(s);
const num = (text: string) => locale === "de" ? text.replace(".", ",") : text;
const strict = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🧪️tests/🧫️fixtures/🔒️reuse-marketplaces-strict.xlsx");
const owners = () => page.evaluate(() => (window as unknown as {__semioOsCatalogProbe?: {spawned: {appId: string}[]}}).__semioOsCatalogProbe?.spawned.map(x => x.appId) ?? []);

const formulas: [string, string, unknown][] = [
  ["C1", "=AVERAGE(A1:A3)", 4], ["C2", '=IF(A1>1,"big","small")', "big"], ["C3", "=1/0", "#DIV/0!"], ["C4", "=FOO(1)", "#NAME?"],
  ["C5", "=ROUND(2/3,2)", 0.67], ["C6", '=CONCATENATE("a",A1)', "a4"], ["C7", "=MAX(A1:A3)-MIN(A1:A3)", 2], ["C8", "=COUNTA(A1:A3,E1)", 4],
  ["C9", '=IFERROR(1/0,"err")', "err"], ["C10", "=AND(TRUE,NOT(FALSE))", true], ["C11", '=LEN(UPPER("abc"))&LOWER("X")', "3x"], ["C12", "=ABS(-3)^2", 9],
  ["C13", "=PRODUCT(A1:A2)", 12], ["C14", "=COUNT(A1:A3)", 3], ["C15", "=OR(A1>5,A2>5)", false], ["C16", "=Other!A1*2", 42], ["C17", "=SUM(B1:B3)", 24],
  ["F1", "=A1+A2", 7], ["F2", "=A1-A2", 1], ["F3", "=A1*A2", 12], ["F4", "=A1/A2", 4 / 3], ["F5", "=A1^A2", 64], ["F6", "=A1&A2", "43"], ["F7", "=A1=A2", false], ["F8", "=A1<>A2", true],
  ["F9", "=A1<A2", false], ["F10", "=A1>A2", true], ["F11", "=A1<=A3", true], ["F12", "=A1>=A3", false], ["F13", "=-A1", -4], ["F14", "=-A1^2", 16], ["F15", "=2^3^2", 64], ["F16", "=10-4-3", 3],
  ["F17", "=1+2*3", 7], ["F18", "=50%", 0.5], ["F19", '="a"<"B"', true], ["F20", '=CONCAT("x",A1,"y")', "x4y"],
  ["G1", "=#REF!+1", "#REF!"], ["G2", "=SUM(#REF!,1)", "#REF!"],
];
const afterRemoval: [string, string, unknown] = ["G3", "=Scratch!A1+1", "#REF!"];
const placed = new Set(["A1", "B1", "E1", "A2", "B2", "A3", "B3"]);
const columnOf = (ref: string) => [...ref.replace(/\d+/, "")].reduce((n, c) => n * 26 + c.charCodeAt(0) - 64, 0), rowOf = (ref: string) => Number(ref.replace(/^[A-Z]+/, ""));
const at = (ref: string) => ({row: [...new Set([...placed].map(rowOf))].sort((a, b) => a - b).indexOf(rowOf(ref)), cell: [...placed].filter(r => rowOf(r) === rowOf(ref)).sort((a, b) => columnOf(a) - columnOf(b)).indexOf(ref)});
const put = (ref: string, text: string, shown = text) => { placed.add(ref); return setCell("Calc", ref, text, shown); };
const mod = process.platform === "darwin" ? "Meta" : "Control";
const press = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); };
const sheetJson = (name: string) => JSON.stringify({kind: "element", name: "sheet", attrs: [{name: "name", value: name}], children: []});
const calculationSource = readFileSync(join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧮️calculation/🦀️.rs"), "utf8");
const implemented = [...new Set([...calculationSource.matchAll(/^\s+("[A-Z][A-Z0-9.]*"(?: \| "[A-Z][A-Z0-9.]*")*) =>/gm)].flatMap(m => [...m[1]!.matchAll(/"([A-Z0-9.]+)"/g)].map(x => x[1]!)))];
const same = (a: unknown, b: unknown) => typeof b === "number" ? near(a, b) : typeof b === "boolean" || typeof a === "boolean" ? String(a).toUpperCase() === String(b).toUpperCase() : String(a) === String(b);

try {
  await s.boot();
  const opened = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  record("open:formulas", opened.opened.length > 0 && (await owners()).includes("s.stdio.xlsx@ecma-376/transitional#editor"), `windows=${opened.opened.length} notes=${JSON.stringify(opened.notes.slice(0, 1))}`);
  await waitFor(60_000, async () => (await value("Calc", "A1")) !== null);
  record("shared-formula:display", (await value("Calc", "B1")) === "=A1*2" && (await value("Calc", "B2")) === "=A2*2" && (await value("Calc", "B3")) === "=A3*2", `B1=${await value("Calc", "B1")} B2=${await value("Calc", "B2")} B3=${await value("Calc", "B3")}`);
  record("render:shared-string", (await value("Calc", "E1")) === "Label", `E1=${await value("Calc", "E1")}`);

  for (const [ref, text] of formulas) await put(ref, text);
  await put("D1", "TRUE", "true");
  await put("D2", "007", "7");
  await put("D3", "'007");
  await put("D4", num("0.1"), num("0.1"));
  await put("A1", "4");
  await shot("01-formulas");

  const exercised = formulas.map(f => f[1]).join(" ").toUpperCase();
  const missing = implemented.filter(name => !new RegExp(`\\b${name.replace(".", "\\.")}\\(`).test(exercised));
  record("functions:all-implemented-exercised", implemented.length >= 19 && missing.length === 0, `${implemented.length} implemented in the calculation module: ${implemented.join(",")}; not exercised: ${missing.join(",") || "none"}`);

  const sheet1 = await partIndex("xl/worksheets/sheet1.xml");
  const shownCache = async (ref: string) => { const {row, cell} = at(ref); return cachedValue(sheet1, row, cell); };
  const dependents = {B1: await shownCache("B1"), B2: await shownCache("B2"), C1: await shownCache("C1"), F1: await shownCache("F1")};
  record("recalc:dependents-shown-before-save", dependents.B1 === "8" && dependents.B2 === "6" && dependents.C1 === "4" && dependents.F1 === "7", `after A1=4 the Details pane shows cached B1=${dependents.B1} (want 8) B2=${dependents.B2} (want 6) C1=${dependents.C1} (want 4) F1=${dependents.F1} (want 7)`);

  await press(`${mod}+z`);
  const undone = await waitFor(20_000, async () => (await value("Calc", "A1")) === "2");
  await press(`${mod}+Shift+z`);
  const redone = await waitFor(20_000, async () => (await value("Calc", "A1")) === "4");
  record("undo-redo:A1", !!undone && !!redone, `undo→2 ${!!undone}, redo→4 ${!!redone}`);

  await press(`${mod}+z`);
  const keyUndo1 = await waitFor(20_000, async () => (await value("Calc", "A1")) === "2");
  const afterUndo1 = {B1: await shownCache("B1"), C1: await shownCache("C1"), F1: await shownCache("F1")};
  record("undo:keyboard-step-1", !!keyUndo1 && afterUndo1.B1 === "4" && afterUndo1.C1 === "3.3333333333333335" && afterUndo1.F1 === "5", `${mod}+z: A1=${await value("Calc", "A1")} caches B1=${afterUndo1.B1} (want 4) C1=${afterUndo1.C1} (want 3.3333333333333335) F1=${afterUndo1.F1} (want 5)`);
  await press(`${mod}+z`);
  const keyUndo2 = await waitFor(20_000, async () => (await value("Calc", "D4")) === "");
  record("undo:keyboard-step-2", !!keyUndo2 && (await value("Calc", "A1")) === "2", `${mod}+z again: D4=${JSON.stringify(await value("Calc", "D4"))} (want empty) A1=${await value("Calc", "A1")} (want 2)`);
  await press(`${mod}+Shift+z`);
  const keyRedo1 = await waitFor(20_000, async () => (await value("Calc", "D4")) === num("0.1"));
  await press(`${mod}+Shift+z`);
  const keyRedo2 = await waitFor(20_000, async () => (await value("Calc", "A1")) === "4");
  const afterRedo = {B1: await shownCache("B1"), C1: await shownCache("C1"), F1: await shownCache("F1")};
  record("redo:keyboard-shift-z", !!keyRedo1 && !!keyRedo2 && afterRedo.B1 === "8" && afterRedo.C1 === "4" && afterRedo.F1 === "7", `${mod}+Shift+z twice: D4 restored ${!!keyRedo1}, A1=${await value("Calc", "A1")}, caches B1=${afterRedo.B1} C1=${afterRedo.C1} F1=${afterRedo.F1}`);

  const sst = await partIndex("xl/sharedStrings.xml"), wb = await partIndex("xl/workbook.xml");
  record("details:parts", sst >= 0 && wb >= 0, `sst=${sst} workbook=${wb}`);
  const sstVia = await editDetails(`/xmlParts/${sst}/document/root/children/0/children/0/children/0/text`, "Renamed label");
  const relabeled = await waitFor(20_000, async () => (await value("Calc", "E1")) === "Renamed label");
  record("shared-string:edit", !!relabeled, `via ${sstVia}: E1=${await value("Calc", "E1")}`);
  const renameVia = await editDetails(`/xmlParts/${wb}/document/root/children/0/children/1/attrs/0/value`, "Other Data");
  await waitFor(20_000, async () => (await sheetLabels()).includes("Other Data"));
  record("details:inline-field-editing", sstVia === "details-field" && renameVia === "details-field", `shared string via ${sstVia}; rename via ${renameVia}`);
  record("sheet:rename", JSON.stringify(await sheetLabels()) === '["Calc","Other Data"]', `via ${renameVia}: ${JSON.stringify(await sheetLabels())}`);
  await openSheet("Calc");
  const c16 = await waitFor(20_000, async () => (await value("Calc", "C16")) === "='Other Data'!A1*2");
  record("sheet:rename-rewrites-references", !!c16, `C16=${await value("Calc", "C16")}`);
  await shot("02-renamed");

  const insertVia = await stagedAction("insertSnapshotValue", {path: `/xmlParts/${wb}/document/root/children/0/children/-`, value: sheetJson("Scratch"), valueEncoding: "json"});
  await waitFor(30_000, async () => (await sheetLabels()).includes("Scratch"));
  const insertedLabels = await sheetLabels(), scratchOpen = await openSheet("Scratch");
  await page.waitForTimeout(1_500);
  const scratchCells = Object.entries(await gridSnapshot("Scratch")).filter(([, text]) => text !== "");
  record("sheet:insert-is-empty", JSON.stringify(insertedLabels) === '["Calc","Other Data","Scratch"]' && scratchOpen && scratchCells.length === 0, `${insertVia} → ${JSON.stringify(insertedLabels)} opened=${scratchOpen} non-empty cells=${JSON.stringify(scratchCells.slice(0, 3))}`);
  await put("G3", "=Scratch!A1+1");
  const withScratch = await save("formulas-with-scratch.xlsx", out);
  if (withScratch.ok) {
    const o = oracle(withScratch.path), parts = Object.entries(o.sheetXml), g3 = o.sheets.Calc?.cells.G3;
    const empty = parts.filter(([, xml]) => !/<c[\s>]/.test(xml));
    record("saved:inserted-sheet", JSON.stringify(o.sheetNames) === '["Calc","Other Data","Scratch"]' && parts.length === 3 && empty.length === 1 && Object.keys(o.sheets.Scratch?.cells ?? {}).length === 0, `sheets=${JSON.stringify(o.sheetNames)} sheet parts=${parts.length} parts without cells=${empty.map(([name]) => name).join(",")} Scratch cells=${Object.keys(o.sheets.Scratch?.cells ?? {}).length}`);
    record("saved:reference-to-inserted-sheet", near(g3?.cached, 1) && near(o.recalculated["CALC!G3"], 1), `G3=${g3?.value} cached=${JSON.stringify(g3?.cached)} formulas lib=${JSON.stringify(o.recalculated["CALC!G3"])}`);
  }
  const removeVia = await stagedAction("removeSnapshotValue", {path: `/xmlParts/${wb}/document/root/children/0/children/2`});
  await waitFor(30_000, async () => !(await sheetLabels()).includes("Scratch"));
  record("sheet:remove", JSON.stringify(await sheetLabels()) === '["Calc","Other Data"]', `${removeVia} → ${JSON.stringify(await sheetLabels())}`);
  await openSheet("Calc");
  formulas.push(afterRemoval);
  const sheet1After = await partIndex("xl/worksheets/sheet1.xml");
  const g3At = at("G3"), shownRef = await waitFor(20_000, async () => { const text = await cachedValue(sheet1After, g3At.row, g3At.cell); return text === "#REF!" ? text : null; });
  const g1At = at("G1"), g1Shown = await cachedValue(sheet1After, g1At.row, g1At.cell);
  record("error:ref-displayed", !!shownRef && g1Shown === "#REF!", `Details cache after removing Scratch: G3=${shownRef ?? await cachedValue(sheet1After, g3At.row, g3At.cell)} (want #REF!) literal G1=${g1Shown} (want #REF!)`);

  const saved = await save("formulas.xlsx", out);
  if (saved.ok) {
    const o = oracle(saved.path), c = o.sheets.Calc?.cells ?? {};
    record("saved:structure", JSON.stringify(o.sheetNames) === '["Calc","Other Data"]', JSON.stringify(o.sheetNames));
    record("saved:removed-sheet-persists", Object.keys(o.sheetXml).length === 2 && !JSON.stringify(o.sheetNames).includes("Scratch"), `sheet parts=${Object.keys(o.sheetXml).join(",")}`);
    const wrong = formulas.filter(([ref, , want]) => !same(c[ref]?.cached, want)).map(([ref, , want]) => `${ref}: cached ${JSON.stringify(c[ref]?.cached)} want ${JSON.stringify(want)}`);
    record("saved:cached-values-expected", wrong.length === 0, wrong.join("; ") || `${formulas.length} formulas incl. operators + - * / ^ & = <> < > <= >=, unary minus, percent, #REF!`);
    const refs = ["G1", "G2", "G3"].map(ref => `${ref}=${JSON.stringify(c[ref]?.cached)}/${JSON.stringify(o.recalculated[`CALC!${ref}`])}`);
    record("saved:ref-error-cached-and-third-party", ["G1", "G2", "G3"].every(ref => c[ref]?.cached === "#REF!" && String(o.recalculated[`CALC!${ref}`]) === "#REF!"), `cached/formulas lib: ${refs.join(" ")}`);
    const formulaCells = Object.entries(o.sheets).flatMap(([sheet, v]) => Object.entries(v.cells).filter(([, x]) => x.type === "f").map(([ref, x]) => [sheet, ref, x] as const));
    const disagree = formulaCells.filter(([sheet, ref, x]) => { const r = o.recalculated[`${sheet.toUpperCase()}!${ref}`]; return r === undefined || !same(x.cached, typeof x.cached === "number" ? Number(r) : r); }).map(([sheet, ref, x]) => `${sheet}!${ref} cached=${JSON.stringify(x.cached)} formulas=${JSON.stringify(o.recalculated[`${sheet.toUpperCase()}!${ref}`])}`);
    record("saved:cached-equals-third-party-recalculation", formulaCells.length >= 20 && disagree.length === 0, disagree.join("; ") || `${formulaCells.length} formula cells agree`);
    record("saved:shared-formulas", c.B2?.value === "=A2*2" && near(c.B1?.cached, 8) && near(c.B2?.cached, 6) && near(c.B3?.cached, 10), `B1=${c.B1?.value}/${c.B1?.cached} B2=${c.B2?.value}/${c.B2?.cached} B3=${c.B3?.value}/${c.B3?.cached}`);
    record("saved:rename-reference", c.C16?.value === "='Other Data'!A1*2", `C16=${c.C16?.value}`);
    record("saved:types", c.D1?.value === true && c.D1?.type === "b" && near(c.D2?.value, 7) && c.D2?.type === "n" && c.D3?.value === "007" && c.D3?.type === "s" && near(c.D4?.value, 0.1) && c.E1?.value === "Renamed label", `D1=${c.D1?.value}/${c.D1?.type} D2=${c.D2?.value}/${c.D2?.type} D3=${JSON.stringify(c.D3?.value)}/${c.D3?.type} D4=${c.D4?.value} E1=${c.E1?.value}`);
  }
  await s.closeWindows(opened.opened);

  const strictOpen = await s.openViaPicker(new Uint8Array(readFileSync(strict)), "Strict.xlsx");
  await waitFor(60_000, async () => page.evaluate(() => [...document.querySelectorAll('[role="grid"] input[aria-label="A1"]')].some(e => (e as HTMLInputElement).value === "ID")));
  const strictA1 = await page.evaluate(() => [...document.querySelectorAll('[role="grid"] input[aria-label="A1"]')].map(e => (e as HTMLInputElement).value));
  record("open:strict", strictOpen.opened.length > 0 && (await owners()).includes("s.stdio.xlsx@ecma-376/strict#editor") && strictA1.includes("ID"), `windows=${strictOpen.opened.length} A1=${JSON.stringify(strictA1)} owners=${JSON.stringify(await owners())}`);
  const gridNode = () => page.evaluate(() => { const g = document.querySelector('[role="grid"]'); const w = window as unknown as {__d1Grid?: Element}; if (g && !w.__d1Grid) w.__d1Grid = g; return g ? g === w.__d1Grid : null; });
  await gridNode();
  const stable: Array<boolean | null> = [];
  for (let i = 0; i < 12; i++) { await page.waitForTimeout(500); stable.push(await gridNode()); }
  record("large-sheet:stays-mounted", stable.every(v => v === true), `samples=${JSON.stringify(stable)}`);
  const scrollTo = (top: number) => page.evaluate(top => { const e = document.querySelector<HTMLElement>('[role="grid"] [data-slot="table-window-scroll"]'); if (e) e.scrollTop = top < 0 ? e.scrollHeight : top; return !!e; }, top);
  const bottomReached = (await waitFor(30_000, async () => { await scrollTo(-1); return page.evaluate(() => [...document.querySelectorAll('[role="grid"] input[aria-label]')].some(e => Number(/^A(\d+)$/.exec(e.getAttribute("aria-label") ?? "")?.[1] ?? 0) >= 90)); })) !== null;
  record("large-sheet:bottom-row-reachable", bottomReached, `scrolling the 51-row sheet to the bottom materialises its last grid rows (A90 or beyond)`);
  await shot("03-strict");
  await s.closeWindows(strictOpen.opened);

  const strictBytes = strictWorkbook(), strictFile = join(out, "strict-source.xlsx");
  writeFileSync(strictFile, strictBytes);
  const strictBefore = oracle(strictFile), first = strictBefore.sheetNames[0]!;
  const strictSmall = await s.openViaPicker(strictBytes, "Strict.xlsx");
  await waitFor(60_000, async () => (await value(first, "A1")) === "ID");
  record("open:strict-small", strictSmall.opened.length > 0 && (await owners()).includes("s.stdio.xlsx@ecma-376/strict#editor") && strictBefore.strict && (await value(first, "B4")) === "=SUM(B2:B3)", `windows=${strictSmall.opened.length} source strict=${strictBefore.strict} A1=${await value(first, "A1")} B4=${await value(first, "B4")}`);
  await setCell(first, "A2", "Edited");
  await setCell(first, "B2", "42");
  await setCell(first, "C2", "=LEN(A2)");
  const strictSaved = await save("strict.xlsx", out);
  if (strictSaved.ok) {
    const o = oracle(strictSaved.path), was = strictBefore.sheets[first]!.cells, now = o.sheets[first]?.cells ?? {}, lib = (ref: string) => String(o.recalculated[`${first.toUpperCase()}!${ref}`]);
    record("strict:saved-stays-strict", o.strict && JSON.stringify(o.sheetNames) === JSON.stringify(strictBefore.sheetNames) && !(o.sheetXml["xl/worksheets/sheet1.xml"] ?? "").includes("schemas.openxmlformats.org"), `strict namespace kept=${o.strict} sheets=${JSON.stringify(o.sheetNames)} (was ${JSON.stringify(strictBefore.sheetNames)})`);
    record("strict:saved-edits", now.A2?.value === "Edited" && now.A2?.type === "s" && near(now.B2?.value, 42) && now.B2?.type === "n" && now.C2?.value === "=LEN(A2)" && near(now.C2?.cached, 6) && lib("C2") === "6", `A2=${JSON.stringify(now.A2?.value)}/${now.A2?.type} B2=${now.B2?.value}/${now.B2?.type} C2=${now.C2?.value} cached=${JSON.stringify(now.C2?.cached)} formulas lib=${lib("C2")}`);
    record("strict:saved-recalculated-dependent", now.B4?.value === "=SUM(B2:B3)" && near(now.B4?.cached, 62) && lib("B4") === "62", `B4=${now.B4?.value} cached=${JSON.stringify(now.B4?.cached)} formulas lib=${lib("B4")} (B2 10→42, B3=20)`);
    const lost = Object.entries(was).filter(([ref, cell]) => !["A2", "B2", "C2", "B4"].includes(ref) && (now[ref]?.value !== cell.value || now[ref]?.type !== cell.type)).map(([ref]) => ref);
    const other = strictBefore.sheetNames[1]!;
    record("strict:saved-preserves-untouched-cells", Object.keys(was).length >= 10 && lost.length === 0 && o.sheets[other]?.cells.A1?.value === "Schweiz", `${Object.keys(was).length} original cells, changed or lost: ${lost.join(",") || "none"}; ${other}!A1=${o.sheets[other]?.cells.A1?.value}`);
  }

  const idsBefore = await s.windowIds(), gridBefore = await gridSnapshot(first), ownersBefore = await owners();
  for (const [name, bytes] of [["Broken.xlsx", new Uint8Array([0xde, 0xad, 0xbe, 0xef])], ["Foreign.xlsx", foreignZip()]] as const) {
    const refused = await s.openViaPicker(bytes, name);
    const notice = refused.notes.find(n => n.startsWith("shell.openFile.") || n.startsWith("shell.documentTransfer.file-open-failed|"));
    await page.waitForTimeout(1_500);
    const idsAfter = await s.windowIds(), gridAfter = await gridSnapshot(first), ownersAfter = await owners();
    const same = JSON.stringify(idsAfter) === JSON.stringify(idsBefore) && JSON.stringify(gridAfter) === JSON.stringify(gridBefore) && JSON.stringify(ownersAfter) === JSON.stringify(ownersBefore);
    record(`refuse-with-open-document:${name}`, refused.opened.length === 0 && !!notice && same && gridAfter.A2 === "Edited" && Object.keys(gridBefore).length >= 10, `notice=${notice?.split("|")[0] ?? "none"} windows ${idsBefore.length}→${idsAfter.length} grid cells ${Object.keys(gridBefore).length}→${Object.keys(gridAfter).length} A2=${gridAfter.A2} owners unchanged=${JSON.stringify(ownersAfter) === JSON.stringify(ownersBefore)}`);
    await s.clearNotices();
  }
  await s.closeWindows(strictSmall.opened);

  for (const [name, bytes] of [["Broken.xlsx", new Uint8Array([0xde, 0xad, 0xbe, 0xef])], ["Foreign.xlsx", foreignZip()]] as const) {
    const refused = await s.openViaPicker(bytes, name);
    const notice = refused.notes.find(n => n.startsWith("shell.openFile.") || n.startsWith("shell.documentTransfer.file-open-failed|"));
    record(`refuse:${name}`, refused.opened.length === 0 && !!notice, `notice=${notice ?? JSON.stringify(refused.notes.slice(0, 2))}`);
    await s.clearNotices();
  }
  record("faults", s.faults.length === 0, JSON.stringify([...new Set(s.faults)].slice(0, 5)));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  await shot("fatal");
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 1));
  writeFileSync(join(out, "table.md"), ["| step | verdict | detail |", "| --- | --- | --- |", ...s.verdicts.map(v => `| ${v.step} | ${v.status} | ${v.detail.replace(/\|/g, "/")} |`)].join("\n") + "\n");
  await s.browser.close();
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
