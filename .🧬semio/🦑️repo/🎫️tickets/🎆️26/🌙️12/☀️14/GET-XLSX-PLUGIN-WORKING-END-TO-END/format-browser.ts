/** 📋️ Runs a receipt-pinned native styled-cell copy and verifies the saved XLSX. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { join } from "node:path";
import { verifyServedReceipt } from "./xlsx-release-receipt.ts";
import { matrix, root } from "./xlsx-window-model-harness.ts";
import { workbook } from "./xlsx-user-workbook.ts";

const [locale, dialect, url, receipt, requested = "same"] = process.argv.slice(2);
assert(locale === "en" || locale === "de", "Provide en or de.");
assert(dialect === "base" || dialect === "strict" || dialect === "transitional", "Provide a dialect.");
assert(requested === "same" || requested === "cross-reuse" || requested === "cross-intern" || requested === "cross-create" || requested === "array-same" || requested === "array-explicit-zero" || requested === "explicit-zero" || requested === "cross-epoch", "Provide a known clipboard case.");
assert(url && receipt, "Provide the candidate URL and receipt SHA-256.");
await verifyServedReceipt(url, receipt);
let failure: unknown;
try {
  process.env.XLSX_DIALECT = dialect === "base" ? "*" : dialect;
  const { inBrowser, target, editorId } = await import("./xlsx-user-grid.ts");
  target.url = url;
  const { unzipSync, zipSync, strFromU8, strToU8 } = createRequire(join(root, "🌎️hub/package.json"))("fflate") as typeof import("fflate");
  const converted = (original: Uint8Array) => {
    if (dialect !== "strict") return original;
    const files = unzipSync(original);
    for (const [name, content] of Object.entries(files)) {
      if (!name.endsWith(".xml") && !name.endsWith(".rels")) continue;
      const xml = strFromU8(content)
        .replaceAll("http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main")
        .replaceAll("http://schemas.openxmlformats.org/officeDocument/2006/relationships", "http://purl.oclc.org/ooxml/officeDocument/relationships");
      files[name] = strToU8(xml);
    }
    return zipSync(files, { level: 6, mtime: new Date(1980, 0, 1) });
  };
  const withoutStyles = (original: Uint8Array) => {
    const files = unzipSync(original);
    assert(files["xl/styles.xml"], "Fixture has no styles part to remove.");
    delete files["xl/styles.xml"];
    for (const name of ["xl/_rels/workbook.xml.rels", "[Content_Types].xml"]) {
      const xml = strFromU8(files[name]!);
      const changed = name.endsWith(".rels")
        ? xml.replace(/<Relationship\b[^>]*Type="[^"]*\/styles"[^>]*\/>/u, "")
        : xml.replace(/<Override\b[^>]*PartName="\/xl\/styles\.xml"[^>]*\/>/u, "");
      assert.notEqual(changed, xml, `Fixture did not contain the styles declaration in ${name}.`);
      files[name] = strToU8(changed);
    }
    return zipSync(files, { level: 6, mtime: new Date(1980, 0, 1) });
  };
  const arrayCase = requested === "array-same" || requested === "array-explicit-zero";
  const zeroArray = requested === "array-explicit-zero";
  const explicitCase = requested === "explicit-zero";
  let sourceFixture = arrayCase
    ? workbook([{ name: "Data", cells: [{ ref: "A1", formula: "1+1", value: 2, style: zeroArray ? 0 : 2 }, { ref: "A2", style: zeroArray ? 0 : 1 }] }], [{ numFmtId: 9 }, { numFmtId: 2 }])
    : explicitCase
      ? workbook([{ name: "Data", cells: [{ ref: "A1", value: 6 }, { ref: "B1", value: 5 }] }], [{ numFmtId: 14 }])
      : workbook([{ name: "Data", cells: [{ ref: "B3", value: 350.25, style: 2 }] }], [{ numFmtId: 9 }, { numFmtId: 2 }]);
  if (arrayCase) {
    const files = unzipSync(sourceFixture);
    const xml = strFromU8(files["xl/worksheets/sheet1.xml"]!);
    const changed = xml.replace("<f>1+1</f>", '<f t="array" ref="A1:A2">1+1</f>');
    assert.notEqual(changed, xml, "Array formula fixture was not constructed.");
    files["xl/worksheets/sheet1.xml"] = strToU8(changed);
    sourceFixture = zipSync(files, { level: 6, mtime: new Date(1980, 0, 1) });
  }
  if (zeroArray) {
    const files = unzipSync(sourceFixture);
    const xml = strFromU8(files["xl/worksheets/sheet1.xml"]!);
    const changed = xml.replace('<c r="A1">', '<c r="A1" s="0">').replace('<c r="A2">', '<c r="A2" s="0">');
    assert(changed.includes('<c r="A1" s="0">') && changed.includes('<c r="A2" s="0">'), "Explicit-zero array source was not constructed.");
    files["xl/worksheets/sheet1.xml"] = strToU8(changed);
    sourceFixture = zipSync(files, { level: 6, mtime: new Date(1980, 0, 1) });
  }
  if (explicitCase) {
    const files = unzipSync(sourceFixture);
    const xml = strFromU8(files["xl/worksheets/sheet1.xml"]!);
    const changed = xml.replace('<c r="A1">', '<c r="A1" s="0">');
    assert.notEqual(changed, xml, "Explicit-zero source was not constructed.");
    files["xl/worksheets/sheet1.xml"] = strToU8(changed);
    sourceFixture = zipSync(files, { level: 6, mtime: new Date(1980, 0, 1) });
  }
  const crossEpoch = requested === "cross-epoch";
  const out = join(process.env.XLSX_FORMAT_OUTPUT_ROOT ?? join(import.meta.dir, "🗑️generated"), "format-browser-" + requested + "-" + dialect + "-" + locale);
  const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
  const formats = requested === "cross-reuse" ? [{ numFmtId: 2 }, { numFmtId: 9 }] : [{ numFmtId: 9 }];
  let targetFixture = workbook([{ name: "Target", cells: [{ ref: "A1", value: "target" }] }], formats);
  if (crossEpoch) {
    const fixture = Bun.spawn([python, join(import.meta.dir, "format-cross-epoch-fixtures.py"), out], { stdout: "inherit", stderr: "inherit" });
    assert.equal(await fixture.exited, 0, "Cross-epoch fixtures could not be authored and checked.");
    sourceFixture = await Bun.file(join(out, "source.xlsx")).bytes();
    targetFixture = await Bun.file(join(out, "target.xlsx")).bytes();
  }
  const sourceBytes = converted(sourceFixture);
  const targetBytes = requested === "same" || arrayCase || explicitCase ? null : converted(requested === "cross-create" ? withoutStyles(targetFixture) : targetFixture);
  await inBrowser(async j => {
    await j.open(sourceBytes, "Styled Source.xlsx", "Data", {});
    const sourceCell = arrayCase || explicitCase || crossEpoch ? "A1" : "B3";
    const destination = arrayCase ? "C1" : explicitCase ? "B1" : "D3";
    await j.reveal("Data", sourceCell);
    const source = await j.shown("Data", sourceCell);
    assert(source, "Styled source cell is unavailable.");
    const sourceB = crossEpoch ? await j.shown("Data", "B1") : undefined;
    const sourceC = crossEpoch ? await j.shown("Data", "C1") : undefined;
    if (crossEpoch) assert(sourceB && sourceC, "Cross-epoch numeric sources are unavailable.");
    await j.select("Data", crossEpoch ? "A1:C1" : arrayCase ? "A1:A2" : sourceCell);
    await j.chord("c");
    const sheet = targetBytes ? "Target" : "Data";
    if (targetBytes) {
      const opened = await j.s.openViaPicker(targetBytes, "Styled Target.xlsx", 1, editorId);
      assert(opened.opened.length, "Target workbook did not open.");
      await j.grid(sheet).waitFor({ timeout: 180_000 });
    }
    await j.reveal(sheet, destination);
    const before = await j.shown(sheet, destination);
    await j.select(sheet, destination);
    await j.chord("v");
    const pasted = crossEpoch ? { [destination]: source, E3: sourceB!, F3: sourceC! } : { [destination]: source };
    await j.expectCells(sheet, pasted, "native styled paste", 120_000);
    if (requested === "cross-create" || arrayCase || explicitCase || crossEpoch) {
      await j.chord("z");
      await j.expectCells(sheet, crossEpoch ? { [destination]: before ?? "", E3: "", F3: "" } : { [destination]: before ?? "" }, "undo styled paste", 120_000);
      const undo = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, join(out, "undo.xlsx"), 180_000);
      assert(undo.ok, "Undo workbook save did not complete.");
      const checkUndo = Bun.spawn([python, join(import.meta.dir, "format-browser-oracle.py"), undo.path, crossEpoch ? "cross-epoch-undo" : arrayCase ? (zeroArray ? "array-explicit-zero-undo" : "array-same-undo") : explicitCase ? "explicit-zero-undo" : "cross-create-undo"], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await checkUndo.exited, 0, "Undo did not restore the styleless workbook.");
      await j.select(sheet, destination);
      await j.chord("Shift+z");
      await j.expectCells(sheet, pasted, "redo styled paste", 120_000);
    }
    const saved = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, join(out, "styled-paste.xlsx"), 180_000);
    assert(saved.ok, "Workbook save did not complete.");
    const child = Bun.spawn([python, join(import.meta.dir, "format-browser-oracle.py"), saved.path, requested], { stdout: "inherit", stderr: "inherit" });
    assert.equal(await child.exited, 0, "Saved workbook format verification failed.");
    if (requested === "same") {
      const activateNames = async () => {
        const tool = j.page.locator('[id="tool.definedNames"]').first();
        if (!(await tool.isVisible())) await matrix.clickUncovered(j.page, '[id="framework.category.tool"]');
        await j.page.locator('[id="tool.selectCells"]').first().click({ timeout: 30_000 });
        await tool.click({ timeout: 30_000 });
      };
      const model = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧪️tests/🔬️unit");
      const fixture = join(model, "defined-name-list.json"), schema = join(model, "defined-name-list.schema.json");
      const fixtureHash = new Bun.CryptoHasher("sha256").update(await Bun.file(fixture).arrayBuffer()).digest("hex");
      assert.equal(fixtureHash, "ca613d117be4cb236c9639d3dc4d59f472c638e04af267d0c51d26e10b5e09a0", "Shared defined-name witness changed.");
      const input = join(out, "defined-names-source.xlsx");
      const authored = Bun.spawn([python, join(import.meta.dir, "defined-name-oracle.py"), fixture, schema, input], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await authored.exited, 0, "Independent defined-name fixture failed.");
      const inputBytes = converted(await Bun.file(input).bytes());
      await Bun.write(input, inputBytes);
      const checkInput = Bun.spawn([python, join(import.meta.dir, "defined-name-package-check.py"), input, fixture], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await checkInput.exited, 0, "Defined-name input package verification failed.");
      console.log(`Defined-name fixture ${fixtureHash}, input ${new Bun.CryptoHasher("sha256").update(inputBytes).digest("hex")}`);
      const opened = await j.s.openViaPicker(inputBytes, "Defined Names.xlsx", 1, editorId);
      assert(opened.opened.length, "Defined-name workbook did not open.");
      await activateNames();
      const expected = locale === "de" ? [
        "Rates · Arbeitsmappe · Bezug", "Rates · Arbeitsblatt: Data · Bezug", "Rates · Arbeitsblatt: Budget · Bezug",
        "PrivateRate · Arbeitsmappe · Bezug · Ausgeblendet", "MissingTarget · Arbeitsmappe · Ungültiger Bezug", "TotalFormula · Arbeitsmappe · Formel oder Wert",
      ] : [
        "Rates · Workbook · Reference", "Rates · Worksheet: Data · Reference", "Rates · Worksheet: Budget · Reference",
        "PrivateRate · Workbook · Reference · Hidden", "MissingTarget · Workbook · Broken reference", "TotalFormula · Workbook · Formula or value",
      ];
      const nameCases: {expression: string}[] = (await Bun.file(fixture).json()).names;
      for (const [index, label] of expected.entries()) {
        const name = j.page.getByText(label, { exact: true }).first();
        await name.waitFor({ state: "visible", timeout: 60_000 });
        const row = name.locator('xpath=ancestor-or-self::*[@role="treeitem"][1]');
        await row.getByText(nameCases[index].expression, { exact: true }).waitFor({ state: "visible", timeout: 60_000 });
      }
      const savedNames = await j.s.download(async () => { await j.s.clickAction("saveArtifactFile"); }, join(out, "defined-names-saved.xlsx"), 180_000);
      assert(savedNames.ok, "Defined-name workbook save did not complete.");
      const checkNames = Bun.spawn([python, join(import.meta.dir, "defined-name-package-check.py"), savedNames.path, fixture], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await checkNames.exited, 0, "Saved defined names did not preserve their scopes and expressions.");
      const longFixture = structuredClone(await Bun.file(fixture).json());
      for (let index = 0; index < 120; index++) longFixture.names.push({ name: "Catalog" + String(index).padStart(3, "0"), localSheetId: null, expression: "'Data'!$A$1", hidden: false, kind: "reference" });
      const longJson = join(out, "defined-names-long.json"), longFile = join(out, "defined-names-long.xlsx");
      await Bun.write(longJson, JSON.stringify(longFixture));
      const longAuthored = Bun.spawn([python, join(import.meta.dir, "defined-name-oracle.py"), longJson, schema, longFile], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await longAuthored.exited, 0, "Long defined-name fixture failed.");
      const longBytes = converted(await Bun.file(longFile).bytes());
      await Bun.write(longFile, longBytes);
      const longCheck = Bun.spawn([python, join(import.meta.dir, "defined-name-package-check.py"), longFile, longJson], { stdout: "inherit", stderr: "inherit" });
      assert.equal(await longCheck.exited, 0, "Long defined-name input failed independent verification.");
      const longOpened = await j.s.openViaPicker(longBytes, "Long Defined Names.xlsx", 1, editorId);
      assert(longOpened.opened.length, "Long defined-name workbook did not open.");
      await activateNames();
      const firstName = locale === "de" ? "Rates · Arbeitsmappe · Bezug" : "Rates · Workbook · Reference";
      const lastName = locale === "de" ? "Catalog119 · Arbeitsmappe · Bezug" : "Catalog119 · Workbook · Reference";
      const firstRow = j.page.getByText(firstName, { exact: true }).first().locator('xpath=ancestor-or-self::*[@role="treeitem"][1]');
      await firstRow.waitFor({ state: "visible", timeout: 60_000 });
      const tree = firstRow.locator('xpath=ancestor::*[@role="tree"][1]');
      await firstRow.focus();
      await j.page.keyboard.press("End");
      await j.page.waitForFunction(expected => document.activeElement?.textContent?.includes(expected), lastName, { timeout: 60_000 });
      await j.page.keyboard.press("Home");
      await j.page.waitForFunction(element => element instanceof Element && element.querySelector('[role="treeitem"]') === document.activeElement, await tree.elementHandle(), { timeout: 60_000 });

    }
    assert.deepEqual(j.s.faults, []);
  })(locale, `styled-native-paste-${requested}`, out);
} catch (error) {
  failure = error;
}
try {
  await verifyServedReceipt(url, receipt);
} catch (error) {
  failure = failure ? new AggregateError([failure, error], "Journey and final candidate receipt verification failed.") : error;
}
if (failure) throw failure;
console.log(`Receipt-pinned styled paste passed: ${requested} ${dialect} ${locale}.`);
