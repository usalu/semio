/** 🗂️ The audited commands, group by group: a sensible selection, the arguments a person fills, what must be seen and what the saved file must hold.
 * @see ./command-audit.ts */
import { auditFirst, auditWorkbook, book } from "./command-audit-book.ts";
import type { Audit, Case } from "./command-audit-kit.ts";

type Group = { book: () => Uint8Array; sheet: string; first: Record<string, string>; run: (a: Audit) => Promise<void> };
const orders = (run: Group["run"]): Group => ({ book: auditWorkbook, sheet: "Orders", first: auditFirst, run });
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAYAAADED76LAAAAGElEQVR4nGP8z8Dwn4EIwESMolGFAw8AAIeZAg9q3sYjAAAAAElFTkSuQmCC", "base64");

const node = (a: Audit, key: string) => a.page.locator(`[data-ui-node-key="${key}"], [data-ui-node-key^="${key}-"], [id$="/${key}"]`).locator("visible=true").first();
/** ⌨️ Fills a field of a panel and commits it as a person does. */
const fill = async (a: Audit, key: string, value: string, commit = "Enter") => {
  await node(a, key).fill(value, { timeout: 8_000 });
  await node(a, key).press(commit);
  await a.page.waitForTimeout(400);
};
const click = async (a: Audit, key: string) => {
  await node(a, key).click({ timeout: 8_000 });
  await a.page.waitForTimeout(400);
};
const button = async (a: Audit, name: RegExp) => {
  await a.page.getByRole("button", { name }).locator("visible=true").last().click({ timeout: 8_000 });
  await a.page.waitForTimeout(600);
};
/** 🧩️ The fields and buttons of the panel or dialog that is open. */
const controls = (a: Audit) =>
  a.page.evaluate(() => [...document.querySelectorAll<HTMLElement>('[role="dialog"] :is(input,select,textarea,button), [data-ui-node-key^="xlsx-"]')].filter((e) => e.getClientRects().length > 0 && !e.closest('[role="grid"]'))
    .map((e) => `${e.getAttribute("data-ui-node-key") ?? e.id}=${(e.getAttribute("aria-label") ?? e.innerText ?? "").replace(/\s+/g, " ").slice(0, 40)}`).slice(0, 80).join(" | "));
const note = (a: Audit, name: string) => async () => {
  const found = await controls(a);
  a.write({ id: "controls", name, controls: found.slice(0, 2500) });
};
const submit = async (a: Audit, fields: Record<string, string> = {}) => {
  const dialog = a.page.getByRole("dialog").last();
  await dialog.waitFor({ timeout: 8_000 });
  for (const [label, value] of Object.entries(fields)) await dialog.getByLabel(label, { exact: true }).fill(value, { timeout: 6_000 });
  await dialog.locator('[id="ui.dialog.submit"]').click({ timeout: 8_000 });
  await a.page.waitForTimeout(1_000);
};
/** 💬️ A step that fills the dialog a command opened and then looks at what changed. */
const dialog = (fields: Record<string, string> = {}) => async (a: Audit) => {
  await note(a, "dialog")();
  await submit(a, fields);
};
const show = async (a: Audit, sheet: string) => {
  if (await a.j.grid(sheet).isVisible()) return;
  await a.page.locator('[id*="ui.tree.disclosureLabel"]', { hasText: sheet }).first().click({ timeout: 6_000 }).catch(() => undefined);
  await a.j.grid(sheet).waitFor({ timeout: 10_000 });
};
const enter = (ref: string, text: string, sheet = "Orders") => async (a: Audit) => {
  await a.j.type(sheet, ref, text, text.startsWith("=") ? (await a.j.shown(sheet, ref)) ?? "" : text).catch(() => undefined);
  await a.page.waitForTimeout(500);
};
const style = (a: Audit, ref: string, property: string) => a.j.cell("Orders", ref).evaluate((cell, name) => getComputedStyle(cell.querySelector("input") ?? [...cell.querySelectorAll("*")].find((e) => !e.children.length && e.textContent?.trim()) ?? cell).getPropertyValue(name), property);
const annotated = (ref: string, expected: boolean, sheet = "Orders") => async (a: Audit) => {
  const found = (await a.j.cell(sheet, ref).getAttribute("data-annotated")) !== null;
  if (found !== expected) throw new Error(`${ref} ${found ? "keeps its" : "shows no"} annotation mark`);
};
const all = async (a: Audit, cases: readonly Case[]) => {
  for (const test of cases) {
    if (test.sheet) await show(a, test.sheet).catch(() => undefined);
    else await show(a, "Orders").catch(() => undefined);
    await a.run(test);
  }
};

const format = orders(async (a) => {
  await all(a, [
    { id: "toggle-bold", select: "A1:F1", undo: true, check: async () => { if ((await style(a, "C1", "font-weight")) !== "700") throw new Error("C1 is not bold"); }, saved: ["o['A1'].font.b and o['F1'].font.b"] },
    { id: "toggle-italic", select: "A2:A3", undo: true, saved: ["o['A2'].font.i"] },
    { id: "toggle-underline", select: "A4:B4", undo: true, saved: ["o['A4'].font.u is not None"] },
    { id: "toggle-strikethrough", select: "A6:B6", undo: true, saved: ["o['A6'].font.strike"] },
    { id: "number-format-number", select: "C2:C3", undo: true, want: { "Orders!C2": "1.50" }, saved: ["o['C2'].number_format=='#,##0.00'"] },
    { id: "number-format-currency", select: "C4", undo: true, want: { "Orders!C4": "$0.50" }, saved: ["'$' in o['C4'].number_format"] },
    { id: "number-format-percentage", select: "C7", undo: true, want: { "Orders!C7": "75%" }, saved: ["o['C7'].number_format=='0%'"] },
    { id: "number-format-scientific", select: "C6", undo: true, want: { "Orders!C6": "4.00E+00" }, saved: ["o['C6'].number_format=='0.00E+00'"] },
    { id: "number-format-date", select: "B2", undo: true, saved: ["'y' in o['B2'].number_format"] },
    { id: "number-format-time", select: "B3", undo: true, saved: ["'h' in o['B3'].number_format"] },
    { id: "number-format-general", select: "D2", undo: true, want: { "Orders!D2": "46086" }, saved: ["o['D2'].number_format=='General'"] },
    { id: "more-decimals", select: "C8", undo: true, want: { "Orders!C8": "2.0" }, saved: ["o['C8'].number_format=='0.0'"] },
    { id: "fewer-decimals", select: "C9", undo: true, want: { "Orders!C9": "1.3" }, saved: ["o['C9'].number_format=='0.0'"] },
    { id: "clear-formats", select: "D3", undo: true, want: { "Orders!D3": "46090" }, saved: ["o['D3'].number_format=='General'"] },
    { id: "custom-number-format", select: "B4", args: [["Format code", "000"]], undo: true, want: { "Orders!B4": "008" }, saved: ["o['B4'].number_format=='000'"] },
    { id: "copy-format", select: "A1", args: [["Target range (e.g. C1:D4)", "H1:H2"]], undo: true, saved: ["o['H1'].font.b"] },
    { id: "recalculate", select: "A2" },
  ]);
  await a.save();
});

const structure = orders(async (a) => {
  await all(a, [
    { id: "insert-rows", select: "A3", undo: true, want: { "Orders!A3": "", "Orders!A4": "pear", "Orders!B12": "42" } },
    { id: "delete-rows", select: "A3", undo: true, want: { "Orders!A3": "pear", "Orders!B11": "42" }, saved: ["o['A3'].value=='pear'"] },
    { id: "insert-columns", select: "B1", undo: true, want: { "Orders!B2": "", "Orders!C2": "5", "Orders!G2": "7.5" } },
    { id: "delete-columns", select: "B1", undo: true, want: { "Orders!B2": "5", "Orders!F2": "7.5" }, saved: ["o['F2'].value=='=B2*C2'"] },
    { id: "delete-rows", name: "delete-rows inside SUM", select: "A4", undo: true, want: { "Orders!A4": "apple", "Orders!B10": "34" }, saved: ["o['B10'].value=='=SUM(B2:B8)'"] },
    { id: "delete-columns", name: "delete-columns referenced", select: "C1", undo: true, want: { "Orders!E2": "#REF!" }, saved: ["'#REF!' in str(o['E2'].value)"] },
    { id: "fill-down", select: "H2:H5", before: async (x) => { await enter("H2", "seven")(x); await x.j.select("Orders", "H2:H5"); }, undo: true, want: { "Orders!H5": "seven" }, saved: ["o['H5'].value=='seven'"] },
    { id: "fill-right", select: "H12:J12", before: async (x) => { await enter("H12", "right")(x); await x.j.select("Orders", "H12:J12"); }, undo: true, want: { "Orders!J12": "right" }, saved: ["o['J12'].value=='right'"] },
  ]);
  await a.save();
});

const data = orders(async (a) => {
  await all(a, [
    { id: "sort-ascending", select: "B2", undo: true, want: { "Orders!A2": "fig", "Orders!B11": "42" } },
    { id: "sort-descending", select: "B2", undo: true, want: { "Orders!A2": "kiwi" } },
    { id: "sort-open", select: "A2", after: async (x) => { await note(x, "sort panel")(); await x.j.shot("sort-panel"); await click(x, "xlsx-data-apply").catch(() => button(x, /^Sort$/)); }, want: { "Orders!A2": "apple" }, undo: true },
    { id: "filter-toggle", select: "A1", undo: true, check: async () => { if ((await a.j.cell("Orders", "A1").locator("[data-table-filter]").count()) === 0) throw new Error("no filter button in A1"); } },
    { id: "filter-open", select: "A1", after: async (x) => { await note(x, "filter panel")(); await x.page.locator('[data-ui-node-key^="xlsx-data-value-"]').filter({ hasText: "apple" }).first().click({ timeout: 8_000 }); await click(x, "xlsx-data-apply"); }, check: async () => { if (await a.j.cell("Orders", "A2").first().isVisible().catch(() => false) && (await a.j.shown("Orders", "A2")) === "apple") throw new Error("the apple rows stay visible"); } },
    { id: "filter-reapply", select: "A1" },
    { id: "filter-clear", select: "A1", want: { "Orders!A2": "apple" } },
    { id: "filter-open", name: "filter again", select: "A1", after: async (x) => { await x.page.locator('[data-ui-node-key^="xlsx-data-value-"]').filter({ hasText: "fig" }).first().click({ timeout: 8_000 }); await click(x, "xlsx-data-apply"); }, saved: [] },
    { id: "filter-clear-all", select: "A1", want: { "Orders!A2": "apple" } },
    { id: "table-open", sheet: "Orders", select: "A1:F9", after: async (x) => { await note(x, "table panel")(); await click(x, "xlsx-data-create"); }, check: async () => { if ((await a.j.cell("Orders", "A1").locator("[data-table-filter]").count()) === 0) throw new Error("no table header buttons"); } },
    { id: "table-resize", select: "A1:F8" },
    { id: "table-rename", select: "A2", after: async (x) => { await note(x, "rename panel")(); await x.j.shot("table-rename"); }, saved: ["len(o.tables)==1"] },
    { id: "table-convert", select: "A2", undo: true, saved: ["len(o.tables)==0"] },
    { id: "dedupe-open", select: "A1:F9", after: async (x) => { await note(x, "dedupe panel")(); await click(x, "xlsx-data-run"); }, want: { "Orders!A5": "fig" }, undo: true, saved: ["o['A5'].value=='fig'"] },
    { id: "columns-open", sheet: "Stock", select: "D2:D3", after: async (x) => { await note(x, "columns panel")(); await x.j.shot("columns-panel"); await click(x, "xlsx-data-run"); }, want: { "Stock!F2": "c" }, undo: true },
    { id: "group-rows", select: "A2:A4", undo: true },
    { id: "outline-collapse", select: "A2", check: async () => { if (await a.j.cell("Orders", "A3").first().isVisible().catch(() => false)) throw new Error("row 3 stays visible"); } },
    { id: "outline-expand", select: "A1", want: { "Orders!A3": "pear" } },
    { id: "ungroup-rows", select: "A2:A4" },
    { id: "group-columns", select: "B1:C1", undo: true, saved: ["o.column_dimensions['B'].outlineLevel==1"] },
    { id: "ungroup-columns", select: "B1:C1", saved: [] },
    { id: "subtotal-open", select: "A1:B5", after: async (x) => { await note(x, "subtotal panel")(); await x.j.shot("subtotal-panel"); await click(x, "xlsx-data-run"); }, undo: true },
    { id: "subtotal-remove", select: "A2", want: { "Orders!A3": "pear" } },
  ]);
  await a.save();
});

const replaceWith = async (x: Audit) => {
  await panel(x, "xlsx-find-query");
  await fill(x, "xlsx-find-query", "apple");
  await fill(x, "xlsx-find-replacement", "mango");
  await click(x, "xlsx-find-replace-all");
};
const annotate = (key: string, text: string, commit: string) => async (a: Audit) => {
  await panel(a, key);
  await keyed(a, key).fill(text, { timeout: 8_000 });
  await keyed(a, key).press(commit);
  await a.page.waitForTimeout(1_500);
};
const keyed = (a: Audit, key: string) => a.page.locator(`[data-ui-node-key="${key}"], [data-ui-node-key^="${key}-"], [id$="/${key}"]`).locator("visible=true").first();
/** 🪟️ Waits for a panel's field as a person would; if it does not come, presses a harmless key and records that only this drew it. */
const panel = async (a: Audit, key: string) => {
  const started = performance.now();
  const came = await keyed(a, key).waitFor({ timeout: 10_000 }).then(() => true, () => false);
  if (came) return a.write({ id: "panel", name: `panel ${key}`, ms: Math.round(performance.now() - started) });
  await a.j.shot(`no-panel-${key}`);
  await a.page.keyboard.press("ArrowDown");
  const late = await keyed(a, key).waitFor({ timeout: 5_000 }).then(() => true, () => false);
  a.write({ id: "panel", name: `panel ${key}`, ms: null, drawnOnlyAfterKey: late });
  if (!late) throw new Error(`no panel with ${key}`);
};
const submitKey = process.platform === "darwin" ? "Meta+Enter" : "Control+Enter";

const annotations = orders(async (a) => {
  await all(a, [
    { id: "find-open", select: "A1", after: async (x) => { await panel(x, "xlsx-find-query"); await note(x, "find panel")(); await fill(x, "xlsx-find-query", "apple"); await click(x, "xlsx-find-all"); await x.j.shot("found"); } },
    { id: "find-next" },
    { id: "find-previous" },
    { id: "find-all" },
    { id: "find-cancel", wait: 3_000 },
    { id: "find-close" },
    { id: "replace-open", select: "A1", after: replaceWith, want: { "Orders!A2": "mango", "Orders!A9": "mango" }, undo: true, saved: ["o['A2'].value=='mango'"] },
    { id: "note-edit", select: "G2", after: async (x) => { await note(x, "note panel")(); await annotate("xlsx-note-set-text", "check this", submitKey)(x); }, check: annotated("G2", true), undo: true, saved: ["o['G2'].comment.text.strip().endswith('check this')"] },
    { id: "note-delete", select: "G3", before: async (x) => { await x.j.select("Orders", "G3"); await x.j.press("note"); await annotate("xlsx-note-set-text", "temporary", submitKey)(x); await x.tidy(); await x.j.select("Orders", "G3"); }, check: annotated("G3", false), undo: true, saved: ["o['G3'].comment is None"] },
    { id: "link-edit", select: "A3", after: async (x) => { await note(x, "link panel")(); await annotate("xlsx-link-set-target", "https://example.com/pear", "Enter")(x); }, check: annotated("A3", true), undo: true, saved: ["o['A3'].hyperlink.target=='https://example.com/pear'"] },
    { id: "link-open", select: "A3", check: async () => { if (a.page.context().pages().length < 2) throw new Error("no page opens for the link"); for (const other of a.page.context().pages().slice(1)) await other.close(); } },
    { id: "link-remove", select: "A4", before: async (x) => { await x.j.select("Orders", "A4"); await x.j.press("link"); await annotate("xlsx-link-set-target", "https://example.com/plum", "Enter")(x); await x.tidy(); await x.j.select("Orders", "A4"); }, check: annotated("A4", false), undo: true, saved: ["o['A4'].hyperlink is None"] },
    { id: "comment-open", select: "E2", after: async (x) => { await note(x, "comment panel")(); await x.j.shot("comment-panel"); await annotate("xlsx-comment-add", "please verify", submitKey)(x); await x.j.shot("comment-added"); }, check: annotated("E2", true), saved: ["'please verify' in xml('xl/threadedComments') + xml('xl/comments')"] },
    { id: "comment-resolve", select: "E2", after: note(a, "after resolve") },
    { id: "comment-reopen", select: "E2", after: note(a, "after reopen") },
    { id: "annotation-close" },
    { id: "rules-conditional", select: "B2:B9", after: async (x) => { await panel(x, "xlsx-rules-value1"); await note(x, "conditional panel")(); await fill(x, "xlsx-rules-value1", "4"); await click(x, "xlsx-rules-apply"); await x.j.shot("conditional"); }, undo: true, saved: ["len(o.conditional_formatting)==1"] },
    { id: "rules-validation", select: "H2:H5", after: async (x) => { await panel(x, "xlsx-rules-formula1"); await note(x, "validation panel")(); await fill(x, "xlsx-rules-formula1", "yes,no"); await click(x, "xlsx-rules-apply"); }, check: async () => { await a.tidy(); await a.j.select("Orders", "H2"); if ((await a.j.cell("Orders", "H2").locator("[data-table-choices]").count()) === 0) throw new Error("H2 offers no list"); }, undo: true, saved: ["len(o.data_validations.dataValidation)==1"] },
    { id: "rules-circle", select: "A1", before: async (x) => { await enter("H3", "maybe")(x); } },
    { id: "rules-special", select: "A1", after: async (x) => { await note(x, "special panel")(); await x.j.shot("special"); await x.page.locator('[data-ui-node-key^="xlsx-rules-select"]').locator("visible=true").first().click({ timeout: 6_000 }); } },
    { id: "trace-precedents", select: "F11", after: async (x) => { await x.j.shot("precedents"); } },
    { id: "trace-dependents", select: "B2", after: async (x) => { await x.j.shot("dependents"); } },
    { id: "rules-clear", select: "B2:B9", undo: true },
    { id: "rules-close", before: async (x) => { await x.j.select("Orders", "B2"); }, wait: 3_000 },
  ]);
  await a.save();
});

const chartTypes = async (a: Audit) => {
  await note(a, "drawing panel")();
  await a.j.shot("drawing-panel");
  const triggers = a.page.locator('[data-ui-node-key*="drawing"][data-ui-node-key*="type"], [data-ui-node-key*="drawing"][data-ui-node-key*="kind"]').locator("visible=true");
  if ((await triggers.count()) === 0) return a.write({ id: "chart-types", name: "chart types", error: "no type control in the panel" });
  await triggers.first().click({ timeout: 6_000 });
  const names = await a.page.getByRole("option").allInnerTexts();
  await a.page.keyboard.press("Escape");
  for (const name of names) {
    const started = performance.now();
    const before = (await a.look()).objects + (await a.page.locator('[data-slot="window"] svg').allInnerTexts()).join("");
    try {
      await triggers.first().click({ timeout: 6_000 });
      await a.page.getByRole("option", { name, exact: true }).click({ timeout: 6_000 });
      await click(a, "xlsx-drawing-apply").catch(() => undefined);
      await a.page.waitForTimeout(1_200);
      await a.j.shot(`chart-${name}`);
      a.write({ id: "chart-type", name: `chart type ${name}`, ms: Math.round(performance.now() - started), notices: (await a.notices()).slice(-1), changed: before !== (await a.look()).objects });
    } catch (error) {
      a.write({ id: "chart-type", name: `chart type ${name}`, error: String(error).slice(0, 200) });
    }
  }
};

const drawings = orders(async (a) => {
  await all(a, [
    { id: "insert-chart", select: "A1:B9", undo: true, wait: 10_000, after: async (x) => { await x.j.shot("chart"); }, saved: ["any(p.startswith('xl/charts/') for p in parts)"] },
    { id: "drawing-open", select: "A1", after: async (x) => { await x.page.locator('[data-ui-node-key^="xlsx-drawing-select"], [data-ui-node-key^="xlsx-drawing-object"]').locator("visible=true").first().click({ timeout: 6_000 }).catch(() => undefined); await chartTypes(x); }, saved: [] },
    { id: "insert-picture", select: "H3", before: async (x) => { x.j.s.offer(png, "dot.png"); }, after: note(a, "picture panel"), wait: 10_000, undo: true, saved: ["any(p.startswith('xl/media/') for p in parts)"] },
    { id: "insert-shape", select: "H12", undo: true, saved: ["xml('xl/drawings/').count('</xdr:sp>')>=1"] },
    { id: "insert-text-box", select: "H18", undo: true, saved: ["xml('xl/drawings/').count('</xdr:sp>')>=2"] },
    { id: "sparkline-insert", select: "B2:C5", undo: true, after: async (x) => { await x.j.shot("sparklines"); }, saved: ["'sparklineGroup' in xml('xl/worksheets/')"] },
    { id: "sparkline-open", select: "D2", after: note(a, "sparkline panel") },
    { id: "sparkline-clear", select: "D2:D5", undo: true, saved: ["'sparklineGroup' not in xml('xl/worksheets/')"] },
    { id: "pivot-create", select: "A1:F9", wait: 10_000, after: async (x) => { await note(x, "pivot dialog")(); await x.j.shot("pivot-dialog"); await submit(x, { "Table or range": "Orders!A1:F9" }).catch(() => undefined); await x.page.waitForTimeout(3_000); await note(x, "pivot fields")(); await x.j.shot("pivot"); }, saved: ["any(p.startswith('xl/pivotTables/') for p in parts)"] },
  ]);
  const pivotSheet = (await a.look()).tabs.split("#")[1]?.split(",").find((name) => name !== "Orders" && name !== "Stock") ?? "Sheet1";
  const add = async (kind: string, name: string) => {
    const started = performance.now();
    const control = a.page.locator(`[data-ui-node-key^="xlsx-pivot-add-${kind}"]`).filter({ hasText: name }).locator("visible=true").first();
    const before = await a.look();
    try {
      await control.click({ timeout: 4_000 });
      const found = await (async () => { for (let at = 0; at < 60; at += 1) { if ((await a.look()).cells !== before.cells) return true; await a.page.waitForTimeout(100); } return false; })();
      a.write({ id: `pivot-add-${kind}`, name: `pivot add ${name} to ${kind}`, ms: found ? Math.round(performance.now() - started) : null, notices: (await a.notices()).slice(-1) });
    } catch (error) {
      a.write({ id: `pivot-add-${kind}`, name: `pivot add ${name} to ${kind}`, error: String(error).slice(0, 150) });
    }
  };
  await add("rows", "Item");
  await add("values", "Qty");
  await a.j.shot("pivot-fields-added");
  for (const test of [
    { id: "pivot-panel", sheet: pivotSheet, select: "A1", after: note(a, "pivot panel") },
    { id: "pivot-refresh", sheet: pivotSheet, select: "A1" },
    { id: "pivot-detail", sheet: pivotSheet, select: "B2", wait: 8_000 },
    { id: "pivot-delete", sheet: pivotSheet, select: "A1", undo: true },
  ] as Case[]) {
    await show(a, pivotSheet).catch(() => undefined);
    await a.run(test);
  }
  await a.save();
});

const sheets = orders(async (a) => {
  const name = "Worksheet name";
  await all(a, [
    { id: "add-worksheet", args: [[name, "Added"]], undo: true },
    { id: "rename-worksheet", args: [[name, "Added"], ["New name", "Renamed"]], undo: true },
    { id: "move-worksheet", args: [[name, "Renamed"], ["Position (starts at 1)", "1"]], undo: true, saved: ["wb.sheetnames[0]=='Renamed'"] },
    { id: "remove-worksheet", args: [[name, "Renamed"]], undo: true, saved: ["'Renamed' not in wb.sheetnames"] },
    { id: "duplicate-sheet", undo: true, saved: ["len(wb.sheetnames)==3"] },
    { id: "hide-sheet", sheet: "Stock", select: "A1", undo: true, saved: ["s.sheet_state=='hidden'"] },
    { id: "unhide-sheet", sheet: "Orders", after: dialog(), saved: ["s.sheet_state=='visible'"] },
    { id: "set-tab-color", after: dialog({ "Colour (#C00000, empty = none)": "#C00000" }), saved: ["any(w.sheet_properties.tabColor is not None for w in wb)"] },
    { id: "named-ranges", after: dialog({ Name: "Quantities", "Refers to": "Orders!$B$2:$B$9" }), check: async (x) => { await x.tidy(); await x.j.type("Orders", "H1", "=SUM(Quantities)", "42"); }, saved: ["'Quantities' in wb.defined_names"] },
    { id: "protect-sheet", after: dialog(), check: async (x) => { await x.tidy(); await x.j.select("Orders", "A2"); await x.page.keyboard.type("broken"); await x.page.keyboard.press("Enter"); await x.page.waitForTimeout(1_500); const now = await x.j.shown("Orders", "A2"); if (now !== "apple") throw new Error(`a locked cell takes input: ${now}`); return (await x.notices()).at(-1); } },
    { id: "unprotect-sheet", after: dialog(), check: async (x) => { await x.tidy(); await x.j.type("Orders", "H2", "free"); }, saved: ["not o.protection.sheet"] },
    { id: "protect-workbook", after: dialog(), check: async (x) => { await x.tidy(); const before = (await x.look()).objects; await x.page.locator('[id$="/xlsx-sheets-add-button"]').first().click({ timeout: 6_000 }); await x.page.waitForTimeout(2_000); void before; return (await x.notices()).at(-1); } },
    { id: "unprotect-workbook", after: dialog(), saved: ["wb.security is None or not wb.security.lockStructure"] },
    { id: "page-setup", after: dialog({ "Header centre": "Report" }), saved: ["o.oddHeader.center.text=='Report'"] },
    { id: "set-print-area", select: "A1:F9", undo: true, saved: ["o.print_area"] },
    { id: "clear-print-area", select: "A1", undo: true, saved: ["not o.print_area"] },
    { id: "insert-page-break", select: "A5", undo: true },
    { id: "remove-page-break", select: "A5", undo: true, saved: ["len(o.row_breaks.brk)==0"] },
    { id: "insert-page-break", name: "insert-page-break again", select: "A7" },
    { id: "reset-page-breaks", select: "A1", undo: true, saved: ["len(o.row_breaks.brk)==0"] },
    { id: "insert-page-break", name: "break for preview", select: "A7" },
    { id: "print-preview", select: "A1", wait: 10_000, after: async (x) => { await x.j.shot("preview"); } },
    { id: "preview-next" },
    { id: "preview-previous" },
    { id: "preview-close" },
    { id: "export-pdf", select: "A1", after: async (x) => { await note(x, "pdf dialog")(); const got = x.j.s.downloads.length; const started = performance.now(); await submit(x).catch(() => undefined); for (let at = 0; at < 100 && x.j.s.downloads.length === got; at += 1) await x.page.waitForTimeout(100); x.write({ id: "pdf-download", name: "PDF download", ms: Math.round(performance.now() - started), download: x.j.s.downloads.length > got ? x.j.s.downloads.at(-1)!.suggestedFilename() : null }); } },
    { id: "export-delimited", select: "A1", after: async (x) => { await note(x, "csv dialog")(); const got = x.j.s.downloads.length; const started = performance.now(); await submit(x).catch(() => undefined); for (let at = 0; at < 100 && x.j.s.downloads.length === got; at += 1) await x.page.waitForTimeout(100); const file = x.j.s.downloads.at(-1); let head = ""; if (x.j.s.downloads.length > got) { const path = `${x.out}/export.csv`; await file!.saveAs(path); head = (await import("node:fs")).readFileSync(path, "utf8").slice(0, 200); } x.write({ id: "csv-download", name: "CSV download", ms: Math.round(performance.now() - started), download: x.j.s.downloads.length > got ? file!.suggestedFilename() : null, head }); } },
    { id: "import-delimited", after: async (x) => { await note(x, "import dialog")(); const bytes = new TextEncoder().encode("City,Amount\nBern,3\n\"Basel, West\",4\n"); x.j.s.offer(bytes, "towns.csv"); await submit(x); await x.page.waitForTimeout(2_000); x.j.s.offer(bytes, "towns.csv"); await submit(x); await x.page.waitForTimeout(2_000); }, saved: ["'towns' in wb.sheetnames and wb['towns']['A3'].value=='Basel, West'"] },
    { id: "paste-special", sheet: "Orders", select: "H8", before: async (x) => { await x.j.select("Orders", "A1:C1"); await x.j.chord("c"); await x.page.waitForTimeout(500); await x.j.select("Orders", "H8"); }, after: async (x) => { await note(x, "paste special dialog")(); await x.page.getByRole("dialog").last().locator("button#transpose").click({ timeout: 6_000 }); await submit(x); }, want: { "Orders!H9": "Qty" }, undo: true, saved: ["o['H10'].value=='Price'"] },
  ]);
  await a.save();
});

const tools = orders(async (a) => {
  await all(a, [
    { id: "columns-open", select: "E2:E9", after: async (x) => { await note(x, "columns panel")(); await x.j.shot("columns-panel"); await click(x, "xlsx-data-run"); await x.page.waitForTimeout(1_500); await x.j.shot("columns-split"); }, check: async () => { const b = await a.j.shown("Orders", "F2"), c = await a.j.shown("Orders", "G2"); return `E2=${await a.j.shown("Orders", "E2")} F2=${b} G2=${c}`; }, undo: true },
    { id: "dedupe-open", select: "A1:F9", after: async (x) => { await click(x, "xlsx-data-run"); await x.page.waitForTimeout(1_500); await x.j.shot("deduped"); }, want: { "Orders!A5": "fig" }, undo: true, saved: ["o['A5'].value=='fig'"] },
    { id: "subtotal-open", select: "A1:F8", after: async (x) => { await click(x, "xlsx-data-run"); await x.page.waitForTimeout(2_000); await x.j.shot("subtotals"); }, check: async () => `A3=${await a.j.shown("Orders", "A3")} A4=${await a.j.shown("Orders", "A4")}`, undo: true, saved: ["'SUBTOTAL(' in xml('xl/worksheets/sheet1.xml')"] },
    { id: "subtotal-remove", select: "A2", want: { "Orders!A3": "pear" } },
    { id: "group-rows", name: "group rows 12-14", select: "A12:A14" },
    { id: "outline-collapse", name: "collapse rows 12-14", select: "A12", check: async () => { if (await a.j.cell("Orders", "A13").first().isVisible().catch(() => false)) throw new Error("row 13 stays visible"); } },
    { id: "outline-expand", name: "expand from the summary row", select: "A15", check: async () => { if (!(await a.j.cell("Orders", "A13").first().isVisible().catch(() => false))) throw new Error("row 13 stays hidden"); } },
    { id: "ungroup-rows", name: "ungroup rows 12-14", select: "A12:A14" },
    { id: "filter-toggle", select: "A1" },
    { id: "filter-open", name: "filter-open with a filter on", select: "B1", after: async (x) => { await x.j.shot("filter-values"); await note(x, "filter value panel")(); await x.page.locator('[data-ui-node-key^="xlsx-data-value-"]').filter({ hasText: "3" }).first().click({ timeout: 8_000 }); await click(x, "xlsx-data-apply"); await x.page.waitForTimeout(1_000); }, check: async () => `A3=${await a.j.shown("Orders", "A3").catch(() => "hidden")}` },
    { id: "filter-reapply", name: "reapply with a filter on", select: "A1" },
    { id: "filter-clear", name: "clear column filter", select: "B1", want: { "Orders!A3": "pear" } },
  ]);
  await a.save();
});

const formatAgain = orders(async (a) => {
  await all(a, [
    { id: "toggle-bold", select: "A1:F1", undo: true, check: async () => { if ((await style(a, "C1", "font-weight")) !== "700") throw new Error("C1 is not bold"); }, saved: ["o['A1'].font.b and o['F1'].font.b"] },
    { id: "copy-format", select: "A1", args: [["Target range (e.g. C1:D4)", "H1:H2"]], saved: ["o['H1'].font.b"] },
  ]);
  await a.save();
});

export const groups: Record<string, Group> = { formatAgain, tools, format, structure, data, annotations, drawings, sheets };
export const help = { orders, all, show, note, submit, controls, fill, click, button, enter, book };
