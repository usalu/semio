/** 🏋️ Beyond the command list: fast typing, long undo and redo, clipboard, drag fill, view tools, sheet navigator, large workbooks and the German pass.
 * @see ./command-audit.ts */
import { book } from "./command-audit-book.ts";
import { help } from "./command-audit-cases.ts";
import type { Audit, Case } from "./command-audit-kit.ts";

const { orders, all, show, controls, enter } = help;
const poll = async (a: Audit, ms: number, probe: () => Promise<boolean>): Promise<number | null> => {
  const started = performance.now();
  while (performance.now() - started < ms) {
    if (await probe()) return Math.round(performance.now() - started);
    await a.page.waitForTimeout(25);
  }
  return null;
};
/** 🪜️ One measured gesture: what a person does, what must show, and how long until it shows. */
const step = async (a: Audit, name: string, act: () => Promise<unknown>, probe?: () => Promise<boolean>, ms = 15_000) => {
  const faults = a.j.s.faults.length, seen = (await a.notices()).length;
  const row: Record<string, unknown> = { id: "step", name };
  try {
    const started = performance.now();
    await act();
    row.actMs = Math.round(performance.now() - started);
    if (probe) {
      const found = await poll(a, ms, probe);
      row.ms = found === null ? null : Math.round(performance.now() - started);
      if (found === null) await a.j.shot(`step-${name}`);
    }
  } catch (error) {
    row.error = String(error).replace(/\u001b\[[0-9;]*m/g, "").slice(0, 300);
    await a.j.shot(`step-${name}`);
  }
  row.notices = (await a.notices()).slice(seen).slice(-3);
  row.faults = a.j.s.faults.slice(faults).map((line) => line.slice(0, 200)).slice(0, 3);
  a.write(row);
};
const reads = (a: Audit, ref: string, text: string, sheet = "Orders") => async () => (await a.j.shown(sheet, ref)) === text;

const typing = orders(async (a) => {
  const { page, j } = a;
  await j.select("Orders", "H1");
  await step(a, "type 200 cells", async () => {
    for (let at = 1; at <= 200; at += 1) {
      await page.keyboard.type(`v${at}`);
      await page.keyboard.press("Enter");
    }
  }, async () => (await j.shown("Orders", "H200")) === "v200", 60_000);
  await a.j.shot("typed");
  const lost: string[] = [];
  for (const at of [1, 2, 50, 100, 150, 199, 200]) {
    await j.reveal("Orders", `H${at}`).catch(() => undefined);
    const now = await j.shown("Orders", `H${at}`);
    if (now !== `v${at}`) lost.push(`H${at}=${now}`);
  }
  a.write({ id: "check", name: "typed cells", lost });
  await a.save("typed.xlsx");
  a.saved.push({ id: "typing 200", expression: "[o.cell(r,8).value for r in range(1,201)]==['v%d'%r for r in range(1,201)]" });
  await a.save("typed-check.xlsx");
  await j.select("Orders", "H200");
  const times: (number | null)[] = [];
  for (let at = 200; at > 180; at -= 1) {
    const started = performance.now();
    await j.undo();
    const found = await poll(a, 8_000, async () => (await j.shown("Orders", `H${at}`)) === "");
    times.push(found === null ? null : Math.round(performance.now() - started));
    if (found === null) break;
  }
  a.write({ id: "check", name: "undo 20 times", times, notices: (await a.notices()).slice(-2), H180: await j.shown("Orders", "H180"), H181: await j.shown("Orders", "H181") });
  const again: (number | null)[] = [];
  for (let at = 181; at <= 200; at += 1) {
    const started = performance.now();
    await j.redo();
    const found = await poll(a, 8_000, async () => (await j.shown("Orders", `H${at}`)) === `v${at}`);
    again.push(found === null ? null : Math.round(performance.now() - started));
    if (found === null) break;
  }
  a.write({ id: "check", name: "redo 20 times", times: again, notices: (await a.notices()).slice(-2) });
  await step(a, "20 undo pressed without waiting", async () => { for (let at = 0; at < 20; at += 1) await j.undo(); }, async () => (await j.shown("Orders", "H181")) === "" && (await j.shown("Orders", "H180")) === "v180", 30_000);
  await step(a, "20 redo pressed without waiting", async () => { for (let at = 0; at < 20; at += 1) await j.redo(); }, reads(a, "H200", "v200"), 30_000);
});

const clipboard = orders(async (a) => {
  const { page, j } = a;
  await step(a, "copy A1:B3", async () => { await j.select("Orders", "A1:B3"); await j.chord("c"); }, async () => (await page.evaluate(() => navigator.clipboard.readText())).startsWith("Item\tQty"));
  await step(a, "paste inside at K1", async () => { await j.select("Orders", "K1"); await j.chord("v"); }, reads(a, "K3", "pear"));
  await step(a, "undo paste", () => j.undo(), reads(a, "K3", ""));
  await step(a, "cut A2:B2", async () => { await j.select("Orders", "A2:B2"); await j.chord("x"); await j.select("Orders", "K2"); await j.chord("v"); }, async () => (await j.shown("Orders", "K2")) === "apple" && (await j.shown("Orders", "A2")) === "");
  await step(a, "undo cut", () => j.undo(), async () => (await j.shown("Orders", "A2")) === "apple" && (await j.shown("Orders", "K2")) === "");
  await step(a, "paste TSV from outside", async () => { await j.setClipboard("t1\tt2\nt3\t4"); await j.select("Orders", "K5"); await j.chord("v"); }, reads(a, "L6", "4"));
  await step(a, "paste HTML from outside", async () => {
    await page.evaluate(() => navigator.clipboard.write([new ClipboardItem({ "text/html": new Blob(["<table><tr><td><b>bold</b></td><td>12</td></tr></table>"], { type: "text/html" }), "text/plain": new Blob(["bold\t12"], { type: "text/plain" }) })]));
    await j.select("Orders", "K8");
    await j.chord("v");
  }, reads(a, "L8", "12"));
  await step(a, "paste quoted TSV with line break", async () => { await j.setClipboard('"two\nlines"\tafter'); await j.select("Orders", "K10"); await j.chord("v"); }, reads(a, "L10", "after"));
  await all(a, [
    { id: "copy", category: "edit", select: "A1:B2", check: async () => { const text = await page.evaluate(() => navigator.clipboard.readText()); if (!text.startsWith("Item\tQty")) throw new Error(`clipboard ${JSON.stringify(text.slice(0, 40))}`); }, wait: 3_000 },
    { id: "cut", category: "edit", select: "A3:B3", want: { "Orders!A3": "" }, undo: true },
    { id: "paste", category: "edit", select: "K12", before: async () => { await j.setClipboard("from palette"); }, want: { "Orders!K12": "from palette" }, undo: true },
    { id: "undo", category: "history", before: async () => { await j.type("Orders", "K14", "u1"); }, want: { "Orders!K14": "" } },
    { id: "redo", category: "history", want: { "Orders!K14": "u1" } },
  ]);
  await enter("M1", "1")(a);
  await enter("M2", "2")(a);
  await step(a, "drag fill with the mouse M1:M2 to M8", async () => {
    await j.select("Orders", "M1:M2");
    const grip = j.cell("Orders", "M2").locator("[data-table-fill-handle]");
    const from = (await grip.boundingBox({ timeout: 6_000 }))!, to = (await j.cell("Orders", "M8").boundingBox())!;
    await page.mouse.move(from.x + from.width / 2, from.y + from.height / 2);
    await page.mouse.down();
    await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 12 });
    await page.mouse.up();
  }, reads(a, "M8", "8"));
  await step(a, "undo drag fill", () => j.undo(), reads(a, "M8", ""));
  a.saved.push({ id: "TSV paste", expression: "o['K5'].value=='t1' and o['L6'].value==4" }, { id: "HTML paste bold", expression: "o['K8'].value=='bold' and o['K8'].font.b" }, { id: "quoted TSV", expression: "o['K10'].value=='two\\nlines'" });
  await a.save("clipboard.xlsx");
});

const view = orders(async (a) => {
  const { page, j } = a;
  await step(a, "Alt+Q opens the command search from the grid", async () => { await j.select("Orders", "B2"); await page.keyboard.press("Alt+q"); }, async () => page.locator("[role='dialog'] [data-slot='command-input']").first().isVisible(), 4_000);
  await page.keyboard.press("Escape");
  await step(a, "Cmd+P opens the page preview", async () => { await j.select("Orders", "B2"); await j.chord("p"); }, async () => (await page.locator('[data-ui-node-key*="preview-close"]:visible, [id$="/xlsx-preview-close"]:visible').count()) > 0, 8_000);
  await a.tidy();
  await step(a, "freeze first row", async () => { await j.select("Orders", "A1"); await j.sheetTool("Orders", j.labels.freezeRow); }, undefined);
  await step(a, "frozen row stays while scrolling", async () => { await j.scroller("Orders").evaluate((e) => { e.scrollTop = 600; }); await page.waitForTimeout(500); }, async () => j.cell("Orders", "A1").isVisible(), 4_000);
  await j.shot("frozen");
  await j.scroller("Orders").evaluate((e) => { e.scrollTop = 0; });
  await step(a, "merge H1:I1", async () => { await j.select("Orders", "H1:I1"); await j.sheetTool("Orders", j.labels.merge); }, async () => (await j.cell("Orders", "H1").getAttribute("aria-colspan")) === "2");
  await step(a, "undo merge", async () => { await j.select("Orders", "A1"); await j.undo(); }, async () => (await j.cell("Orders", "H1").getAttribute("aria-colspan")) !== "2", 8_000);
  await step(a, "redo merge", () => j.redo(), async () => (await j.cell("Orders", "H1").getAttribute("aria-colspan")) === "2", 8_000);
  await step(a, "hide column B", async () => { await j.select("Orders", "B1"); await j.sheetTool("Orders", j.labels.hideColumns); }, async () => !(await j.cell("Orders", "B1").first().isVisible().catch(() => false)));
  await step(a, "hide row 3", async () => { await j.select("Orders", "A3"); await j.sheetTool("Orders", j.labels.hideRows); }, async () => !(await j.cell("Orders", "A3").first().isVisible().catch(() => false)));
  a.saved.push({ id: "freeze", expression: "o.freeze_panes=='A2'" }, { id: "merge", expression: "'H1:I1' in [str(r) for r in o.merged_cells.ranges]" }, { id: "hide column", expression: "o.column_dimensions['B'].hidden" }, { id: "hide row", expression: "o.row_dimensions[3].hidden" });
  await a.save("view.xlsx");
  await step(a, "unhide column B", async () => { await j.select("Orders", "A1:C1"); await j.sheetTool("Orders", j.labels.unhideColumns); }, async () => j.cell("Orders", "B1").isVisible());
  await step(a, "unfreeze", async () => { await j.select("Orders", "A1"); await j.sheetTool("Orders", j.labels.unfreeze); });
  const tree = page.locator('[id*="framework.window.tree"]');
  await step(a, "switch to sheet Stock in the navigator", () => page.locator('[id*="ui.tree.disclosureLabel"]', { hasText: "Stock" }).first().click({ timeout: 6_000 }), async () => j.grid("Stock").isVisible(), 8_000);
  await j.shot("switched");
  await show(a, "Orders").catch(() => undefined);
  await step(a, "navigator add sheet", () => page.locator('[id$="/xlsx-sheets-add-button"]').first().click({ timeout: 6_000 }), async () => (await tree.locator("input").count()) >= 3);
  await step(a, "navigator rename sheet", async () => { const last = tree.locator("input").last(); await last.fill("Notes"); await last.press("Enter"); }, async () => (await page.locator('[id*="ui.tree.disclosureLabel"]', { hasText: "Notes" }).count()) > 0, 8_000);
  await step(a, "navigator move sheet up", () => page.locator('[id$="-up"]:visible').last().click({ timeout: 6_000 }), async () => (await tree.locator("input").nth(1).inputValue()) === "Notes", 8_000);
  await step(a, "navigator remove sheet", () => page.locator('[id$="-remove"]:visible').nth(1).click({ timeout: 6_000 }), async () => (await tree.locator("input").count()) === 2, 8_000);
  await step(a, "undo sheet removal", async () => { await j.undo(); }, async () => (await tree.locator("input").count()) === 3, 8_000);
  await all(a, [
    { id: "exportArtifactDocument", category: "transfer", wait: 15_000 },
    { id: "saveArtifactFile", category: "transfer", wait: 15_000 },
  ]);
});

const large: (name: string, run: (a: Audit) => Promise<void>, first: Record<string, string>, sheet: string) => ReturnType<typeof orders> = (name, run, first, sheet) => ({ book: () => book(name), sheet, first, run });
const big = large("big.xlsx", async (a) => {
  const { j, page } = a;
  await step(a, "30k: jump to AD1000 by name box", () => j.select("Big", "AD1000"), async () => (await j.shown("Big", "AD1000")) !== null);
  await step(a, "30k: jump back to A1", () => j.select("Big", "A1"), reads(a, "A1", "h1", "Big"));
  await step(a, "30k: wheel scroll 10 screens", async () => {
    const box = (await j.grid("Big").boundingBox())!;
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    for (let at = 0; at < 10; at += 1) { await page.mouse.wheel(0, 800); await page.waitForTimeout(16); }
  }, async () => page.evaluate(() => { const rows = [...document.querySelectorAll('[role="grid"] [data-table-row-index]')]; const s = document.querySelector('[data-slot="table-window-scroll"]') as HTMLElement; const box = s.getBoundingClientRect(); return rows.some((r) => { const b = r.getBoundingClientRect(); return b.top > box.top + box.height / 2 && b.top < box.bottom && (r.textContent ?? "").length > 10; }); }));
  await j.shot("scrolled");
  await j.select("Big", "B500");
  await step(a, "30k: edit B500, dependent AD500 updates", async () => { await page.keyboard.type("1"); await page.keyboard.press("Enter"); }, async () => { await j.reveal("Big", "AD500"); return (await j.shown("Big", "AD500")) === String(1 + 500 * 100 + 3); }, 30_000);
  await step(a, "30k: undo", async () => { await j.select("Big", "B500"); await j.undo(); }, reads(a, "B500", String(500 * 100 + 2), "Big"), 30_000);
  await step(a, "30k: bold column A", async () => { await j.select("Big", "A1:A1000"); await j.press("bold"); }, async () => { await j.reveal("Big", "A2"); return (await j.cell("Big", "A2").evaluate((c) => getComputedStyle([...c.querySelectorAll("*")].find((e) => !e.children.length && e.textContent?.trim()) ?? c).fontWeight)) === "700"; }, 30_000);
  await step(a, "30k: sort descending by B", async () => { await j.select("Big", "B2"); await a.invoke({ id: "sort-descending" }); await a.closePalette(); }, reads(a, "B2", String(1000 * 100 + 2), "Big"), 60_000);
  await a.save("big.xlsx");
}, { A1: "h1", B2: "202" }, "Big");

const chain = (links: number) => large(`chain${links}.xlsx`, async (a) => {
  const { j, page } = a;
  await step(a, `chain ${links}: A1 shows its value after open`, async () => { await j.reveal("Chain", "A1"); }, reads(a, "A1", String(links), "Chain"), 60_000);
  await j.select("Chain", "B1");
  await step(a, `chain ${links}: edit the seed`, async () => { await page.keyboard.type("5"); await page.keyboard.press("Enter"); }, reads(a, "A1", String(links + 4), "Chain"), 90_000);
  await step(a, `chain ${links}: undo`, async () => { await j.select("Chain", "B1"); await j.undo(); }, reads(a, "A1", String(links), "Chain"), 90_000);
  await step(a, `chain ${links}: jump to the last link`, () => j.select("Chain", `A${links}`), reads(a, `A${links}`, "1", "Chain"));
  await a.save(`chain${links}.xlsx`);
}, { B1: "1" }, "Chain");

const PANELS = ["find-open", "replace-open", "sort-open", "filter-open", "table-open", "dedupe-open", "columns-open", "subtotal-open", "note-edit", "link-edit", "comment-open", "rules-conditional", "rules-validation", "rules-special", "insert-chart", "drawing-open", "sparkline-open", "sparkline-insert", "pivot-create", "named-ranges", "page-setup", "protect-sheet", "set-tab-color", "paste-special", "export-delimited", "import-delimited", "export-pdf", "add-worksheet", "custom-number-format", "print-preview"];
const german = orders(async (a) => {
  const { page, j } = a;
  const text = () => page.evaluate(() => [...document.querySelectorAll<HTMLElement>('[role="dialog"], [role="alertdialog"], [data-ui-node-key^="xlsx-"], [data-slot="window-body"], [id^="command-"][id$="-form"], [data-slot="table-selection"]')]
    .filter((e) => e.getClientRects().length > 0 && !e.closest('[role="grid"]') && !e.matches('[data-slot="window-body"]')).map((e) => `${e.innerText ?? ""} ${e.getAttribute("aria-label") ?? ""}`.replace(/\s+/g, " ").trim()).filter(Boolean).join(" § "));
  for (const [at, id] of PANELS.entries()) {
    const seen = (await a.notices()).length;
    try {
      await a.tidy();
      await show(a, "Orders").catch(() => undefined);
      await j.select("Orders", id === "insert-chart" ? "A1:B9" : "A1");
      await a.invoke({ id });
      await a.closePalette();
      await page.waitForTimeout(1_200);
      const form = await page.evaluate((command) => [...document.querySelectorAll<HTMLElement>(`[id^="command-"][id*=".${command}"]`)].filter((e) => e.getClientRects().length > 0).map((e) => e.innerText.replace(/\s+/g, " ")).slice(0, 1).join(""), id);
      a.write({ id: "german", name: id, text: [...new Set((await text()).split(" § "))].join(" § ").slice(0, 1500), controls: (await controls(a)).slice(0, 900), form: form.slice(0, 300), notices: (await a.notices()).slice(seen).slice(-3) });
      if (at % 3 === 0) await j.shot(`de-${id}`);
    } catch (error) {
      a.write({ id: "german", name: id, error: String(error).slice(0, 200) });
    }
  }
  await a.tidy();
  for (const test of [
    { id: "table-convert", select: "A1" },
    { id: "rename-worksheet", args: [["Arbeitsblattname", "Orders"], ["Neuer Name", "Stock"]] },
    { id: "remove-worksheet", args: [["Arbeitsblattname", "Nichts"]] },
    { id: "pivot-refresh", select: "A1" },
    { id: "filter-reapply", select: "A1" },
    { id: "note-delete", select: "G5" },
  ] as Case[]) await a.run({ ...test, wait: 3_000 });
});

export const extraGroups = { typing, clipboard, view, big, chain1024: chain(1024), chain4096: chain(4096), germanPanels: german };
