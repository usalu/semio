import {writeFileSync} from "node:fs";
import {join} from "node:path";
import {session} from "./e2e-harness.ts";
import {near, oracle, workbook} from "./e2e-workbook.ts";
import {formulaWorkbook} from "./e2e-fixture.ts";

/** 📋️ Tests cell selection, native and system clipboard, undo, and worksheet ordering through the XLSX UI. Saved workbooks are checked with Openpyxl and formulas.
 * Usage: `bun e2e-clipboard.ts <en|de> <serve-url>`, through `repo capacity run`. */
const [locale = "en", serve = "http://127.0.0.1:6073/"] = process.argv.slice(2) as ["en" | "de", string];
const out = join(import.meta.dir, "🗑️generated/clipboard", locale);
const s = await session(locale, serve, out);
const {page, record, waitFor, shot} = s;
const {value, draft, setCell, save, sheetLabels, sheetRow} = workbook(s);
const de = locale === "de";
const localizedText = process.argv.includes("--localized-text");
const T = de ? {sheets: "Tabellenblätter", moveDown: "Arbeitsblatt nach unten"} : {sheets: "Sheets", moveDown: "Move worksheet down"};
const mod = process.platform === "darwin" ? "Meta" : "Control";
const press = async (chord: string) => { await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined)); await page.keyboard.press(chord); await page.waitForTimeout(700); };
const cellEl = (ref: string) => page.locator(`[role="grid"][aria-label="Calc"] [data-table-cell-id$="!${ref}"]`).first();
const selected = () => page.evaluate(() => [...document.querySelectorAll('[role="grid"][aria-label="Calc"] [aria-selected="true"]')].map(e => (e.getAttribute("data-table-cell-id") ?? "").split("!").at(-1) ?? "").sort());
const same = (got: string[], want: string[]) => JSON.stringify(got) === JSON.stringify([...want].sort());
const consoleLines: string[] = [];
page.on("console", m => { consoleLines.push(`${m.type()}: ${m.text().slice(0, 300)}`); if (consoleLines.length > 300) consoleLines.shift(); });
const click = async (ref: string, modifiers: ("Shift" | "Control" | "Meta")[] = []) => { await value("Calc", ref); await cellEl(ref).click({modifiers, timeout: 10_000}); await page.waitForTimeout(600); };
const pickState = async (want: string[]) => { const ok = await waitFor(8_000, async () => same(await selected(), want)); return {ok: !!ok, got: await selected()}; };
const section = async (name: string, body: () => Promise<void>) => { try { await body(); } catch (error) { record(`${name}:aborted`, false, String(error).split("\n")[0]!.slice(0, 300)); await shot(`failure-${name}`); } };
const formula = async (ref: string) => value("Calc", ref);
const source = (ref: string) => draft("Calc", ref);

try {
  await s.boot();
  const opened = await s.openViaPicker(formulaWorkbook(), "Formulas.xlsx");
  record("open:formulas", opened.opened.length > 0, `windows=${opened.opened.length}`);
  if (opened.opened.length === 0) throw new Error("no editor window");
  await waitFor(90_000, async () => (await value("Calc", "A1")) !== null);
  const firstFormula = await source("B1");
  record("base-state", (await formula("A1")) === "2" && firstFormula === "=A1*2" && (await formula("A2")) === "3", `A1=${await formula("A1")} B1=${firstFormula} A2=${await formula("A2")}`);

  await section("a11y", async () => {
    const tree = await page.evaluate(() => { const first = document.querySelector('[data-ui-node-key="xlsx-sheets"] [role="treeitem"]'); const tree = first?.closest('[role="tree"]') ?? null; const by = tree?.getAttribute("aria-labelledby"); return {label: tree?.getAttribute("aria-label") ?? null, labelledby: by ? by.split(/\s+/).map(id => document.getElementById(id)?.textContent?.trim() ?? "").join(" ") : null, multi: document.querySelector('[role="grid"]')?.getAttribute("aria-multiselectable") ?? null}; });
    record("a11y:sheet-tree-label", tree.label === T.sheets || tree.labelledby === T.sheets, `tree aria-label=${JSON.stringify(tree.label)} labelledby text=${JSON.stringify(tree.labelledby)} (want ${T.sheets})`);
    record("a11y:grid-multiselectable", tree.multi === "true", `aria-multiselectable=${tree.multi}`);
  });

  await section("picks", async () => {
    await click("A1");
    let r = await pickState(["A1"]);
    record("picks:click-selects-one-cell", r.ok, `selected ${JSON.stringify(r.got)} (want A1)`);
    await click("B3", ["Shift"]);
    r = await pickState(["A1", "B1", "A2", "B2", "A3", "B3"]);
    record("picks:shift-click-extends-rectangle", r.ok, `selected ${JSON.stringify(r.got)} (want A1:B3)`);
    await click("A1");
    await cellEl("A2").scrollIntoViewIfNeeded(); await page.waitForTimeout(800);
    const from = await cellEl("A2").boundingBox(), to = await cellEl("B3").boundingBox();
    if (from && to) { await page.mouse.move(from.x + 4, from.y + from.height / 2); await page.mouse.down(); await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, {steps: 8}); await page.mouse.up(); }
    r = await pickState(["A2", "B2", "A3", "B3"]);
    record("picks:drag-extends-rectangle", r.ok, `selected ${JSON.stringify(r.got)} (want A2:B3)`);
    await click("A1"); await page.waitForTimeout(800);
    await page.keyboard.press("Shift+ArrowDown"); await page.keyboard.press("Shift+ArrowDown"); await page.keyboard.press("Shift+ArrowRight");
    r = await pickState(["A1", "B1", "A2", "B2", "A3", "B3"]);
    record("picks:shift-arrows-extend-rectangle", r.ok, `selected ${JSON.stringify(r.got)} (want A1:B3)`);
    await shot("01-picks");
  });

  await section("copy-paste", async () => {
    await click("A1"); await click("B3", ["Shift"]);
    await press(`${mod}+c`);
    await click("D1");
    await press(`${mod}+v`);
    const ok = await waitFor(20_000, async () => ((await source("E1")) === "=D1*2" ? true : null));
    const got = {D1: await formula("D1"), E1: await source("E1"), D2: await formula("D2"), E2: await source("E2"), D3: await formula("D3"), E3: await source("E3")};
    record("paste:values-and-shifted-formulas", !!ok && got.D1 === "2" && got.D2 === "3" && got.D3 === "5" && got.E2 === "=D2*2" && got.E3 === "=D3*2", JSON.stringify(got));
    const copied = {A1: await formula("A1"), B1: await source("B1"), B3: await source("B3")};
    record("copy:source-unchanged", copied.A1 === "2" && copied.B1 === "=A1*2" && copied.B3 === "=A3*2", JSON.stringify(copied));
    await setCell("Calc", "D1", "10");
    const file = await save("paste.xlsx", out);
    if (file.ok) {
      const o = oracle(file.path), c = o.sheets.Calc?.cells ?? {};
      record("paste:saved-file-oracle", near(c.D1?.value, 10) && c.E1?.value === "=D1*2" && near(c.E1?.cached, 20) && near(o.recalculated["CALC!E1"], 20) && c.E3?.value === "=D3*2" && near(o.recalculated["CALC!E3"], 10), `D1=${c.D1?.value} E1=${c.E1?.value} cached=${JSON.stringify(c.E1?.cached)} formulas lib E1=${JSON.stringify(o.recalculated["CALC!E1"])} E3=${c.E3?.value} lib=${JSON.stringify(o.recalculated["CALC!E3"])}`);
    }
    await shot("02-paste");
  });

  await section("cut-undo", async () => {
    await click("D2"); await click("E2", ["Shift"]);
    await press(`${mod}+x`);
    const cleared = await waitFor(20_000, async () => ((await formula("D2")) === "" && (await formula("E2")) === "" ? true : null));
    record("cut:clears-source", !!cleared, `D2=${JSON.stringify(await formula("D2"))} E2=${JSON.stringify(await formula("E2"))}`);
    await click("G1");
    await press(`${mod}+v`);
    const pasted = await waitFor(20_000, async () => ((await source("H1")) === "=G1*2" ? true : null));
    record("cut:paste-writes-values-and-shifted-formulas", !!pasted && (await formula("G1")) === "3", `G1=${await formula("G1")} H1=${await source("H1")}`);
    await press(`${mod}+z`);
    const undone = await waitFor(20_000, async () => ((await formula("G1")) === "" && (await formula("H1")) === "" ? true : null));
    record("undo:paste-is-taken-back", !!undone, `G1=${JSON.stringify(await formula("G1"))} H1=${JSON.stringify(await formula("H1"))}`);
    await press(`${mod}+z`);
    const restored = await waitFor(20_000, async () => ((await formula("D2")) === "3" && (await source("E2")) === "=D2*2" ? true : null));
    record("undo:cut-is-taken-back", !!restored, `D2=${JSON.stringify(await formula("D2"))} E2=${JSON.stringify(await source("E2"))}`);
  });

  await section("disjoint-cut", async () => {
    const addresses = ["A1", "A2", "A3"];
    const before = [];
    for (const address of addresses) before.push(await formula(address));
    await click("A1");
    await click("A3", [process.platform === "darwin" ? "Meta" : "Control"]);
    const picked = await pickState(["A1", "A3"]);
    record("disjoint-cut:selects-only-two-cells", picked.ok, JSON.stringify(picked.got));
    if (!picked.ok) return;
    const seen = (await s.notices()).length;
    await press(`${mod}+x`);
    const explanation = de ? "zusammenhängenden Zellbereich" : "one continuous block";
    const refusal = await waitFor(15_000, async () => (await s.notices()).slice(seen).find(message => message.includes(explanation)) ?? null);
    record("disjoint-cut:explains-refusal", !!refusal, JSON.stringify(refusal));
    const after = [];
    for (const address of addresses) after.push(await formula(address));
    record("disjoint-cut:keeps-all-cells", before[1] === "3" && JSON.stringify(after) === JSON.stringify(before), JSON.stringify(after));
  });

  await section("system-clipboard", async () => {
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"], {origin: new URL(serve).origin}).catch(() => undefined);
    const amount = localizedText ? (de ? "1,25" : "1.25") : "1";
    const text = "alpha\t" + amount + "\rbeta\t=1+2\r\n";
    const clipboard = await page.evaluate(async text => {
      try {
        await navigator.clipboard.writeText(text);
        const observed = await navigator.clipboard.readText();
        return {ok: true as const, observed};
      } catch (error) {
        return {ok: false as const, error: String(error)};
      }
    }, text);
    const normalizeRecords = (value: string) => value.replace(/\r\n?/g, "\n");
    const clipboardMatched = clipboard.ok && normalizeRecords(clipboard.observed) === normalizeRecords(text);
    record("tsv:clipboard-granted", clipboardMatched, clipboard.ok ? `read ${clipboard.observed.length} characters after writing the fixture` : clipboard.error);
    await click("J1");
    await press(`${mod}+v`);
    const got = await waitFor(20_000, async () => ((await formula("J2")) === "beta" ? true : null));
    const cells = {
      J1: await formula("J1"), K1: await formula("K1"), J2: await formula("J2"),
      K2: await source("K2"), K2Display: await formula("K2"),
    };
    record("tsv:plain-text-pastes-and-calculates", !!got && cells.J1 === "alpha" && cells.K1 === amount
      && cells.K2 === "=1+2" && cells.K2Display === "3", JSON.stringify(cells));
    const file = await save("tsv.xlsx", out);
    if (file.ok) { const c = oracle(file.path).sheets.Calc?.cells ?? {}; record("tsv:saved-file-oracle", c.J1?.value === "alpha" && near(c.K1?.value, localizedText ? 1.25 : 1) && c.J2?.value === "beta" && c.K2?.value === "=1+2" && near(c.K2?.cached, 3), `J1=${c.J1?.value} K1=${c.K1?.value}/${c.K1?.type} J2=${c.J2?.value} K2=${c.K2?.value} cached=${JSON.stringify(c.K2?.cached)}`); }
    if (localizedText) {
      await click("K1");
      await press(mod + "+c");
      const copied = await waitFor(8_000, async () => (await page.evaluate(() => navigator.clipboard.readText())) === amount ? amount : null);
      record("tsv:clipboard-copy-follows-caller-locale", copied === amount, JSON.stringify(copied));
    }
  });

  await section("sheet-move", async () => {
    const moveDown = (sheet: string) => sheetRow(sheet).getByRole("button", {name: T.moveDown, exact: true});
    record("move:last-worksheet-has-no-move-down-control", await moveDown("Other").count() === 0, JSON.stringify(await sheetLabels()));
    await moveDown("Calc").click();
    const moved = await waitFor(30_000, async () => (JSON.stringify(await sheetLabels()) === '["Other","Calc"]' ? true : null));
    record("move:sheet-reorders-the-tree", !!moved, JSON.stringify(await sheetLabels()));
    const file = await save("moved.xlsx", out);
    if (file.ok) { const o = oracle(file.path); record("move:saved-file-oracle", JSON.stringify(o.sheetNames) === '["Other","Calc"]' && near(o.sheets.Calc?.cells.A1?.value, 2), `openpyxl sheet order ${JSON.stringify(o.sheetNames)}, Calc!A1=${o.sheets.Calc?.cells.A1?.value}`); }
    await s.page.keyboard.press("Escape");
  });

  const unexpected = s.faults.filter(fault => !/^warning: input #[0-9]+ cut refused: dispatch-failed [(]user window=framework[.]window[.]table[)] — stdio[.]xlsx[.]clipboard[.]disjoint-selection$/u.test(fault));
  record("faults", unexpected.length === 0, JSON.stringify([...new Set(unexpected)].slice(0, 5)));
} catch (error) {
  record("fatal", false, String(error).split("\n")[0]!.slice(0, 300));
  await shot("fatal");
  writeFileSync(join(out, "failure-console.json"), JSON.stringify(consoleLines.slice(-60), null, 1));
} finally {
  writeFileSync(join(out, "verdicts.json"), JSON.stringify({locale, serve, verdicts: s.verdicts}, null, 1));
  writeFileSync(join(out, "table.md"), ["| step | verdict | detail |", "| --- | --- | --- |", ...s.verdicts.map(v => `| ${v.step} | ${v.status} | ${v.detail.replace(/\|/g, "/")} |`)].join("\n") + "\n");
  await s.browser.close();
  console.log(`[e2e ${locale}] RESULT ${s.verdicts.every(v => v.status === "pass") ? "PASS" : "FAIL"} ${s.verdicts.filter(v => v.status === "pass").length}/${s.verdicts.length}`);
  process.exitCode = s.verdicts.every(v => v.status === "pass") ? 0 : 1;
}
