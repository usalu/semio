import {readFileSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {matrix, root, session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {budgetWorkbook} from "./e2e-fixture.ts";

const [locale = "en", serve = "http://127.0.0.1:6072/"] = process.argv.slice(2) as ["en" | "de", string];
const out = join(import.meta.dir, "🗑️generated/e2e/journey-" + locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const de = locale === "de";
const num = (text: string) => de ? text.replace(".", ",") : text;
const {decodeDocumentArchiveBytes} = await import(join(root, "🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts"));
const {value, sheetLabels, openSheet, setCell, command, editDetails, partIndex} = workbook(s);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const press = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); };

function judge(tag: string, file: string, expect: {sheets: string[]; summary: boolean}) {
  const o = oracle(file), d = o.sheets.Data?.cells ?? {};
  const c = (ref: string) => d[ref] ?? {value: undefined, type: "", cached: undefined, bold: false, numberFormat: "", fill: null};
  record(`${tag}:structure`, JSON.stringify(o.sheetNames) === JSON.stringify(expect.sheets), `sheets=${JSON.stringify(o.sheetNames)}`);
  record(`${tag}:types`, near(c("B3").value, 400) && c("B3").type === "n" && c("C3").value === true && c("C3").type === "b" && c("A5").value === "Tax" && c("A5").type === "s" && near(c("D2").value, 1.5) && c("D2").type === "n" && c("A6").value === "007" && c("A6").type === "s", `B3=${JSON.stringify(c("B3"))} C3=${c("C3").value}/${c("C3").type} A5=${c("A5").value}/${c("A5").type} D2=${c("D2").value}/${c("D2").type} A6=${JSON.stringify(c("A6").value)}/${c("A6").type}`);
  record(`${tag}:formulas`, c("B4").value === "=SUM(B2:B3)" && c("B5").value === "=B4*0.1" && (!expect.summary || o.sheets.Summary?.cells.B1?.value === "=SUM(Data!B2:B3)"), `B4=${c("B4").value} B5=${c("B5").value} Summary!B1=${o.sheets.Summary?.cells.B1?.value}`);
  record(`${tag}:recalculated-third-party`, near(o.recalculated["DATA!B4"], 1600.5) && near(o.recalculated["DATA!B5"], 160.05), `formulas lib: B4=${o.recalculated["DATA!B4"]} B5=${o.recalculated["DATA!B5"]} Summary!B1=${o.recalculated["SUMMARY!B1"]}`);
  record(`${tag}:cached-values`, near(c("B4").cached, 1600.5) && near(c("B5").cached, 160.05) && (!expect.summary || near(o.sheets.Summary?.cells.B1?.cached, 1600.5)), `stored caches: B4=${c("B4").cached} B5=${c("B5").cached} Summary!B1=${o.sheets.Summary?.cells.B1?.cached} calcPr=${o.calcPr}`);
  record(`${tag}:formatting`, c("A1").bold && c("A1").fill === "FFFFE699" && c("B3").numberFormat === "0.00" && c("B4").bold && c("B4").numberFormat === "#,##0.00" && c("B2").bold && c("B2").numberFormat === "#,##0.00" && JSON.stringify(o.sheets.Data?.merged) === '["D1:E1"]' && o.sheets.Data?.widths.A === 18 && o.sheets.Data?.widths.B === 14, `A1 bold=${c("A1").bold} fill=${c("A1").fill}; B2 bold=${c("B2").bold} fmt=${c("B2").numberFormat}; B3 fmt=${c("B3").numberFormat} (Details style 2→5); B4 bold=${c("B4").bold}; merged=${JSON.stringify(o.sheets.Data?.merged)} widths=${JSON.stringify(o.sheets.Data?.widths)}`);
  record(`${tag}:details-style-edits`, c("B3").numberFormat === "0.00" && near(c("B3").value, 400) && c("A4").numberFormat === "0%" && !c("A4").bold && c("A4").fill === null && c("A4").value === "Total", `B3 numFmt=${c("B3").numberFormat} A4 numFmt=${c("A4").numberFormat} bold=${c("A4").bold} fill=${c("A4").fill} value=${c("A4").value}`);
  const sheetCells = (xml: string) => [...xml.matchAll(/<c\b[^>]*\br="([A-Z]+\d+)"/g)].map(m => m[1]!), dataXml = Object.values(o.sheetXml).find(xml => sheetCells(xml).includes("B3")) ?? "";
  record(`${tag}:cleared-cell-removed`, sheetCells(dataXml).includes("B3") && !sheetCells(dataXml).includes("E5") && !/<c\b[^>]*\br="E5"/.test(Object.values(o.sheetXml).join("")), `Data sheet cells=${sheetCells(dataXml).join(",")} (E5 inserted then cleared must have no <c>)`);
  record(`${tag}:other-sheets`, o.sheets.Memo?.cells.A1?.value === "Keep receipts" && (!expect.summary || o.sheets.Summary?.cells.A1?.value === "Overview"), `Memo!A1=${o.sheets.Memo?.cells.A1?.value} Summary!A1=${o.sheets.Summary?.cells.A1?.value}`);
}

async function checkGrid(tag: string) {
  await openSheet("Data");
  const read = async () => ({B3: await value("Data", "B3"), C3: await value("Data", "C3"), A5: await value("Data", "A5"), B5: await value("Data", "B5"), D2: await value("Data", "D2"), B4: await value("Data", "B4")});
  const got = await waitFor(40_000, async () => { const now = await read(); return Object.values(now).every(v => v !== null) ? now : null; }) ?? await read();
  const labels = await sheetLabels();
  if (Object.values(got).some(v => v === null)) console.log(`[e2e ${locale}] DIAG ${tag}`, JSON.stringify(await page.evaluate(() => { const g = document.querySelector('[role="grid"][aria-label="Data"]'); const r = g?.getBoundingClientRect(); const top = r ? document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2) : null; return {box: r ? [r.x, r.y, r.width, r.height] : null, hit: top ? `${top.tagName}.${(top.getAttribute("role") ?? "")}.${(top.getAttribute("aria-label") ?? "")}` : null, inGrid: top ? g!.contains(top) : null, status: (document.body.innerText.match(/(?:Row|Zeile): [^\n]*/) ?? [""])[0], rows: [...document.querySelectorAll('[role="grid"][aria-label="Data"] input[aria-label]')].map(e => e.getAttribute("aria-label")).filter(l => /^A/.test(l ?? "")).join(","), scrollTop: [...(g?.querySelectorAll("*") ?? [])].filter(e => (e as HTMLElement).scrollTop > 0).map(e => (e as HTMLElement).scrollTop)};})));
  record(`${tag}:grid`, got.B3 === "400" && got.C3 === "true" && got.A5 === "Tax" && got.B5 === "=B4*0.1" && got.D2 === num("1.5") && got.B4 === "=SUM(B2:B3)", JSON.stringify(got));
  record(`${tag}:sheets`, JSON.stringify(labels) === JSON.stringify(["Data", "Memo", "Summary"]), JSON.stringify(labels));
}

try {
  await s.boot();
  const documentsByName = () => page.getByRole("button", {name: "Budget.xlsx", exact: true})
    .and(page.locator("[data-semio-local-document-id]"))
    .evaluateAll(rows => rows.map(row => row.getAttribute("data-semio-local-document-id")!));
  const existingDocuments = new Set(await documentsByName());
  const opened = await s.openViaPicker(budgetWorkbook(true), "Budget.xlsx");
  const owner = await page.evaluate(() => (window as unknown as {__semioOsCatalogProbe?: {spawned: {appId: string}[]}}).__semioOsCatalogProbe?.spawned.map(x => x.appId) ?? []);
  const xlsxOwners = owner.filter(id => id.startsWith("s.stdio.xlsx@"));
  record("open", opened.opened.length > 0 && xlsxOwners.length > 0 && xlsxOwners.every(id => id === "s.stdio.xlsx@ecma-376/transitional#editor"), `windows=${opened.opened.length} owners=${JSON.stringify(xlsxOwners)} notes=${JSON.stringify(opened.notes.slice(0, 1))}`);
  await waitFor(60_000, async () => (await value("Data", "A1")) !== null);
  record("render:values", (await value("Data", "A1")) === "Item" && (await value("Data", "B2")) === num("1200.5") && (await value("Data", "C2")) === "true" && (await value("Data", "B4")) === "=SUM(B2:B3)", `A1=${await value("Data", "A1")} B2=${await value("Data", "B2")} C2=${await value("Data", "C2")} B4=${await value("Data", "B4")}`);
  const initialSheets = await sheetLabels();
  const notesOpen = await openSheet("Notes");
  record("render:sheets", JSON.stringify(initialSheets) === '["Data","Notes"]' && notesOpen && (await value("Notes", "A1")) === "Keep receipts", `labels=${JSON.stringify(initialSheets)} Notes opened=${notesOpen} Notes!A1=${await value("Notes", "A1")}`);
  await shot("01-opened");

  await setCell("Data", "B3", num("400"), "400");
  await setCell("Data", "C3", "true");
  await setCell("Data", "A5", "Tax");
  await setCell("Data", "B5", "=B4*0.1");
  await setCell("Data", "D2", num("1.5"));
  await setCell("Data", "A6", "'007", "007");
  await setCell("Data", "E5", "temporary");
  await press(`${mod}+z`);
  const undone = await waitFor(20_000, async () => (await value("Data", "E5")) === "");
  await press(`${mod}+Shift+z`);
  const redone = await waitFor(20_000, async () => (await value("Data", "E5")) === "temporary");
  record("undo-redo", !!undone && !!redone, `after undo E5 empty=${!!undone}, after redo E5=${JSON.stringify(await value("Data", "E5"))}`);
  await setCell("Data", "E5", "", "");
  await shot("02-edited");

  const wb = await partIndex("xl/workbook.xml"), ws = await partIndex("xl/worksheets/sheet1.xml");
  record("details:parts", wb >= 0 && ws >= 0, `workbook=xmlParts/${wb} sheet1=xmlParts/${ws}`);
  const styleVia = await editDetails(`/xmlParts/${ws}/document/root/children/2/children/1/children/1/attrs/1/value`, "3");
  record("format:B2-bold", true, `style s=2→3 on B2 via ${styleVia}`);
  const renameVia = await editDetails(`/xmlParts/${wb}/document/root/children/0/children/1/attrs/0/value`, "Memo");
  await waitFor(20_000, async () => (await sheetLabels()).includes("Memo"));
  record("details:inline-field-editing", styleVia === "details-field" && renameVia === "details-field", `style via ${styleVia}; rename via ${renameVia}`);
  record("sheet:rename", JSON.stringify(await sheetLabels()) === '["Data","Memo"]', `via ${renameVia}: ${JSON.stringify(await sheetLabels())}`);
  const insertA = await command("add-worksheet", {name: "Scratch"});
  await waitFor(30_000, async () => (await sheetLabels()).includes("Scratch"));
  record("sheet:insert", JSON.stringify(await sheetLabels()) === '["Data","Memo","Scratch"]', `${insertA} → ${JSON.stringify(await sheetLabels())}`);
  const removeVia = await command("remove-worksheet", {name: "Scratch"});
  await waitFor(30_000, async () => !(await sheetLabels()).includes("Scratch"));
  record("sheet:remove", JSON.stringify(await sheetLabels()) === '["Data","Memo"]', `${removeVia} → ${JSON.stringify(await sheetLabels())}`);
  const insertB = await command("add-worksheet", {name: "Summary"});
  await waitFor(30_000, async () => (await sheetLabels()).includes("Summary"));
  record("sheet:insert-summary", (await sheetLabels()).includes("Summary") && await openSheet("Summary"), `${insertB} → ${JSON.stringify(await sheetLabels())}`);
  await setCell("Summary", "A1", "Overview");
  await setCell("Summary", "B1", "=SUM(Data!B2:B3)");
  const numFmtVia = await editDetails(`/xmlParts/${ws}/document/root/children/2/children/2/children/1/attrs/1/value`, "5");
  const percentVia = await editDetails(`/xmlParts/${ws}/document/root/children/2/children/3/children/0/attrs/1/value`, "4");
  record("format:number-formats", numFmtVia === "details-field" && percentVia === "details-field", `B3 style s=2→5 (0.00) via ${numFmtVia}; A4 style s=1→4 (0%) via ${percentVia}`);
  await shot("03-sheets");

  const saved = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "saved.xlsx"), 330_000);
  record("save", saved.ok && saved.name === "Budget.xlsx" && saved.notes.some(n => n.startsWith("shell.documentTransfer.file-saved|")), `name=${saved.ok ? saved.name : "none"} notes=${JSON.stringify(saved.notes.slice(0, 2))}${saved.ok ? "" : ` stalls=${JSON.stringify(saved.stalls)}`}`);
  if (saved.ok) judge("saved", saved.path, {sheets: ["Data", "Memo", "Summary"], summary: true});

  const kept = await waitFor(15_000, async () => {
    const added = (await documentsByName()).filter(id => !existingDocuments.has(id));
    return added.length === 1 ? added[0] : null;
  });
  const catalogNames = await page.locator("[data-semio-local-document-id]").allTextContents();
  if (!record("local-catalog", !!kept, `matching documents=${(await documentsByName()).length} listed=${JSON.stringify(catalogNames.slice(0, 5))}`)) {
    throw new Error("The newly saved workbook is missing from Files on this device");
  }
  await s.closeWindows(opened.opened);
  if ((await s.windowIds()).some(id => opened.opened.includes(id))) throw new Error(`Could not close the saved workbook ${kept}`);
  for (const phase of ["reopen", "reload-reopen"] as const) {
    if (phase === "reload-reopen") { await page.goto(serve); await matrix.awaitBeacon(page, Date.now() + 300_000); await matrix.dismissIntroduction(page); }
    const button = page.locator(`[data-semio-local-document-id=${JSON.stringify(kept)}]`).first();
    await button.waitFor({state: "visible", timeout: 120_000});
    const before = await s.windowIds(), seen = (await s.notices()).length;
    const started = Date.now(), seenLoad: string[] = [];
    let last = "", windows: string[] = [], notes: string[] = [];
    await button.click({timeout: 30_000});
    const result = await waitFor(300_000, async () => {
      const ids = await s.windowIds();
      const mounted = ids.filter(id => !before.includes(id));
      windows = mounted.length > 0 ? mounted : ids;
      notes = (await s.notices()).slice(seen);
      const progress = await page.evaluate(() => document.body.innerText.match(/(?:Loading document|Dokument wird geladen): \d+ (?:of|von) \d+/)?.[0] ?? "");
      if (progress !== last) { seenLoad.push(`${Math.round((Date.now() - started) / 1000)}s ${progress || "idle"}`); last = progress; }
      if (notes.some(note => /^shell\.documentTransfer\.(?:load-failed|load-cancelled|file-open-failed)\|/u.test(note))) return "failure";
      return windows.length > 0 && notes.some(note => note.startsWith("shell.documentTransfer.file-opened|")) ? "opened" : null;
    });
    const again = result === "opened" ? windows : null;
    record(`${phase}:open`, !!again, `kept=${kept} windows=${windows.length} elapsed=${Math.round((Date.now() - started) / 1000)}s notes=${JSON.stringify(notes.slice(-4))}`);
    record(`${phase}:load-progress`, !!again, seenLoad.slice(-6).join(" "));
    if (!again) throw new Error(`${phase} did not reopen ${kept}`);
    await waitFor(60_000, async () => (await value("Data", "B3")) !== null);
    await checkGrid(phase);
    await shot(`04-${phase}`);
    if (phase === "reload-reopen") {
      let resaved = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "resaved.xlsx"));
      for (let attempt = 0; attempt < 14 && !resaved.ok && resaved.notes.some(n => n.startsWith("shell.documentTransfer.transfer-busy|")); attempt += 1) { await page.waitForTimeout(15_000); resaved = await s.download(() => s.clickAction("saveArtifactFile"), join(out, "resaved.xlsx")); }
      record("reload-reopen:save", resaved.ok, resaved.ok ? resaved.name : `no download notes=${JSON.stringify(resaved.notes)}`);
      if (resaved.ok) judge("resaved", resaved.path, {sheets: ["Data", "Memo", "Summary"], summary: true});
      const archive = await s.download(() => s.clickAction("exportArtifactDocument"), join(out, "document-archive.bin"));
      record("export-document", archive.ok && archive.notes.every(n => !n.includes("export-failed")) && archive.notes.some(n => n.startsWith("shell.documentTransfer.exported|")), `${archive.ok ? archive.name : "no download"} notes=${JSON.stringify(archive.notes.slice(0, 2))}`);
      if (archive.ok) {
        const bytes = new Uint8Array(readFileSync(archive.path)), pack = (() => { try { return decodeDocumentArchiveBytes(bytes); } catch (error) { return String(error); } })();
        const decoded = typeof pack === "string" ? null : pack, haystack = decoded === null ? "" : Buffer.concat([decoded.parent_pack, decoded.parent_spr, ...decoded.members.map((m: {envelope_pack: Uint8Array}) => m.envelope_pack)]).toString("latin1");
        const found = ["Keep receipts", "Overview", "Tax", "temporary", "Scratch"].filter(word => haystack.includes(word));
        record("export-document:archive-content", /^xlsx-\d{8}T\d{6}Z\.semio-archive$/.test(archive.name) && bytes.length > 1_000 && bytes[0] === 1 && decoded !== null && decoded.parent_pack.length > 0 && decoded.parent_spr.length > 0 && found.length > 0, `name=${archive.name} bytes=${bytes.length} version=${bytes[0]} ${decoded === null ? `undecodable: ${pack}` : `parent_pack=${decoded.parent_pack.length} parent_spr=${decoded.parent_spr.length} members=${decoded.members.length}`} plaintext markers=${JSON.stringify(found)}`);
      }
      if (again) await s.closeWindows(again);
      const closed = again && await waitFor(90_000, async () => (await s.windowIds()).every(id => !again.includes(id)));
      const available = !!closed && await s.railHas("exportArtifactDocument");
      const downloadsBefore = s.downloads.length, noticesBefore = (await s.notices()).length;
      const notes = () => s.notices().then(values => values.slice(noticesBefore));
      const noDocument = (notice: string) => notice.startsWith("shell.documentTransfer.no-document|");
      if (available) {
        await s.clickAction("exportArtifactDocument");
        await waitFor(25_000, async () => s.downloads.length !== downloadsBefore || (await notes()).some(noDocument));
      }
      const observed = await notes();
      const downloaded = s.downloads.length !== downloadsBefore;
      record("export-after-close", !!closed && !downloaded && (!available || observed.some(noDocument)) && observed.every(n => !n.startsWith("shell.documentTransfer.exported|") && !n.includes("export-failed")), `closed=${!!closed} export available=${available} download=${downloaded} notes=${JSON.stringify(observed.slice(0, 2))}`);
    } else if (again) await s.closeWindows(again);
  }
  record("faults", s.faults.length === 0, JSON.stringify([...new Set(s.faults)].slice(0, 5)));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  await shot("fatal");
} finally {
  if (process.env.XLSX_OFFICE_CORE_WASM) {
    try { record("publication:office", true, (await s.verifyOfficePublication())!); }
    catch (error) { record("publication:office", false, String(error)); }
  }
  await s.browser.close();
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 1));
  writeFileSync(join(out, "table.md"), ["| step | verdict | detail |", "| --- | --- | --- |", ...s.verdicts.map(v => `| ${v.step} | ${v.status} | ${v.detail.replace(/\|/g, "/")} |`)].join("\n") + "\n");
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
