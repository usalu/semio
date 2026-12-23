/** 🧭️ End-to-end journey of the XLSX editor on the standalone pane, as a user drives it: boot layout, mode tools and the array line, cell edits in two grids, a window option pin, the navigator worksheet lifecycle, the Source window and a saved workbook read back with openpyxl.
 * Usage: `bun xlsx-window-model-journey.ts [en] [de] [--url=http://localhost:6272/] [--spawned]` (no locale means both).
 * @see ./xlsx-window-model-journey.md
 * @see ./xlsx-window-model-oracle.py */
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import type { Locator } from "playwright";
import { matrix, session } from "./xlsx-window-model-harness.ts";

const args = process.argv.slice(2);
const url = args.find(arg => arg.startsWith("--url="))?.slice("--url=".length) ?? process.env.XLSX_PANE_URL ?? "http://localhost:6272/";
const spawned = args.includes("--spawned");
const wanted = args.filter(arg => arg === "en" || arg === "de") as ("en" | "de")[];
const locales = wanted.length > 0 ? wanted : (["en", "de"] as const);
const generated = join(import.meta.dir, "🗑️generated", "journey");
const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");

/** 🏷️ Visible labels per locale, copied from the sources named in the markdown (`app_labels!`, `ToolDefinition`, the engagement and the window kinds). */
const labels = {
  en: { select: "Select", arrayTool: "Array formula", arrayLine: "Array formula for", selectRangeFirst: "Select a cell range first.", rename: "Rename worksheet", moveUp: "Move worksheet up", moveDown: "Move worksheet down", remove: "Remove worksheet", removeLast: "A workbook must contain at least one worksheet.", add: "Add worksheet", stem: "Sheet", worksheet: "Worksheet", follow: "Follow Navigator", details: "Details", source: "Source", apply: "Apply", discard: "Discard", worksheets: "Worksheets" },
  de: { select: "Auswählen", arrayTool: "Matrixformel", arrayLine: "Matrixformel für", selectRangeFirst: "Wählen Sie zuerst einen Zellbereich aus.", rename: "Arbeitsblatt umbenennen", moveUp: "Arbeitsblatt nach oben", moveDown: "Arbeitsblatt nach unten", remove: "Arbeitsblatt entfernen", removeLast: "Eine Arbeitsmappe muss mindestens ein Arbeitsblatt enthalten.", add: "Arbeitsblatt hinzufügen", stem: "Tabelle", worksheet: "Arbeitsblatt", follow: "Navigator folgen", details: "Details", source: "Quelle", apply: "Anwenden", discard: "Verwerfen", worksheets: "Arbeitsblätter" },
} as const;

/** 🏷️ The first free `{stem}{n}` from the worksheet count plus one, compared case-insensitively (`lifecycle.rs::default_name`). */
const defaultName = (order: readonly string[], stem: string) => {
  for (let number = order.length + 1; ; number += 1) {
    const candidate = `${stem}${number}`;
    if (!order.some(name => name.toLowerCase() === candidate.toLowerCase())) return candidate;
  }
};

type Verdict = { locale: string; step: string; status: "pass" | "fail"; detail: string };
const verdicts: Verdict[] = [];

/** 🧾️ Runs the oracle on a saved workbook (`XLSX_ORACLE_PYTHON` names a Python with openpyxl, else uv through the repo tool). */
function oracle(file: string, expectation: unknown) {
  const expectationFile = `${file}.expect.json`;
  writeFileSync(expectationFile, JSON.stringify(expectation));
  const script = join(import.meta.dir, "xlsx-window-model-oracle.py");
  const python = process.env.XLSX_ORACLE_PYTHON;
  const run = python
    ? spawnSync(python, ["-I", "-W", "ignore", script, file, expectationFile], { encoding: "utf8" })
    : spawnSync("repo", ["tools", "exec", "--light", "uv", "--", "run", "-q", "--no-project", "--with", "openpyxl", "python", "-I", "-W", "ignore", script, file, expectationFile], { encoding: "utf8" });
  if (run.error) throw run.error;
  writeFileSync(`${file}.oracle.json`, run.stdout);
  assert.equal(run.status, 0, `openpyxl oracle disagrees with the editor for ${file}: ${run.stdout.slice(0, 1500)} ${run.stderr.slice(0, 500)}`);
  return JSON.parse(run.stdout) as { sheetNames: string[]; arrays: { ref: string; formula: string; cached: unknown[] }[] };
}

/** 🚶️ One locale of the journey on a fresh browser. */
async function journey(locale: "en" | "de") {
  const L = labels[locale];
  const out = join(generated, locale);
  mkdirSync(out, { recursive: true });
  const s = await session(locale, url, out);
  const { page, waitFor } = s;
  await page.addInitScript(() => {
    const alerts: string[] = [];
    (window as unknown as { __journeyAlerts: string[] }).__journeyAlerts = alerts;
    new MutationObserver(() => {
      for (const element of document.querySelectorAll('[data-semio-transient-notice][role="alert"]')) {
        const line = `${element.getAttribute("data-notice-code") ?? ""}|${(element.textContent ?? "").trim().slice(0, 240)}`;
        if (!alerts.includes(line)) alerts.push(line);
      }
    }).observe(document, { childList: true, subtree: true, characterData: true, attributes: true });
  });
  page.on("console", message => {
    const text = message.text();
    const matchingWorkTrace = process.env.XLSX_PREBUILT_WORK_TRACE === "1"
      && /^DIAGF semio_framework_value_native_receiving_frame::NativeReceivingEffect reported=Some\((\d+)\) actual=\1$/u.test(text);
    if (message.type() === "error" && !matrix.NOISE.test(text) && !matchingWorkTrace) s.faults.push(`console.error: ${text.slice(0, 300)}`);
  });
  const alerts = () => page.evaluate(() => (window as unknown as { __journeyAlerts?: string[] }).__journeyAlerts ?? []);
  const state = { initial: "", pinned: "", third: "", checkpoint: "", final: "", firstId: "", secondId: "" };
  let shots = 0;
  const shot = (name: string) => s.shot(`${String(++shots).padStart(2, "0")}-${name}`);

  const step = async (name: string, run: () => Promise<string | void>) => {
    try {
      const detail = (await run()) ?? "";
      const toasts = await alerts();
      const probes = s.faults.filter(fault => fault.startsWith("console.error: [stallprobe]"));
      if (probes.length > 0) console.log(`[journey ${locale}] NOTE ignored ${probes.length} [stallprobe] debug lines`);
      assert.deepEqual([s.faults.filter(fault => !probes.includes(fault)), toasts], [[], []], "a console error, page fault or shell fault toast was raised");
      verdicts.push({ locale, step: name, status: "pass", detail });
      console.log(`[journey ${locale}] PASS ${name} ${detail}`);
    } catch (error) {
      await shot(`FAIL-${name.replace(/\W+/gu, "-")}`);
      verdicts.push({ locale, step: name, status: "fail", detail: String(error instanceof Error ? error.message : error).slice(0, 1800) });
      console.log(`[journey ${locale}] FAIL ${name} ${String(error).slice(0, 1200)}`);
      throw error;
    }
  };

  const windows = () => page.locator('[data-slot="window"]');
  const gridWindows = () => windows().filter({ has: page.getByRole("grid") });
  const windowById = (id: string) => page.locator(`[data-slot="window"][id=${JSON.stringify(id)}]`);
  const navigator = () => windows().filter({ has: page.locator('[data-ui-node-key="xlsx-sheets"]') }).first();
  const shows = (owner: Locator, name: string) => owner.getByRole("grid", { name, exact: true }).isVisible();
  const showsEventually = async (owner: Locator, name: string, message: string) => assert(await waitFor(45_000, () => shows(owner, name)), message);
  const press = async (target: Locator) => { try { await target.click({ timeout: 8_000 }); } catch { await target.click({ force: true, timeout: 8_000 }); } };
  const dockTab = (label: string) => page.locator('[data-slot="mode-dock-tabs"]').getByRole("tab", { name: label, exact: true });
  const visibleCount = (target: Locator) => target.evaluateAll(elements => elements.filter(element => element.getClientRects().length > 0).length);

  const gridCell = (owner: Locator, address: string) => owner.getByRole("grid").locator(`[data-table-cell-id$="!${address}"]`).first();
  const cellField = (owner: Locator, address: string) => gridCell(owner, address).locator("input:not([data-table-pending-editor])").first();
  const formulaBar = (owner: Locator) => owner.locator("[data-table-formula-bar] input:not([readonly])");
  const readCell = (owner: Locator, address: string) =>
    gridCell(owner, address).evaluate(element => element.querySelector("input")?.value ?? (element.textContent ?? "").trim(), undefined, { timeout: 5_000 }).catch(() => null);
  const cellEventually = async (owner: Locator, address: string, value: string, message: string) => assert(await waitFor(45_000, async () => (await readCell(owner, address)) === value), `${message} (${address} shows ${JSON.stringify(await readCell(owner, address))}, wanted ${JSON.stringify(value)})`);
  const editCell = async (owner: Locator, address: string, value: string) => {
    const cell = gridCell(owner, address), field = cellField(owner, address);
    await cell.click({ timeout: 15_000 }).catch(async error => {
      const boxes = await owner.locator(`[data-table-cell-id$="!${address}"]`).evaluateAll(elements => elements.map(element => { const box = element.getBoundingClientRect(); return { x: box.x, y: box.y, w: box.width, h: box.height, slot: element.closest("[data-slot]")?.getAttribute("data-slot"), window: element.closest('[data-slot="window"]')?.id }; }));
      console.log(`[journey ${locale}] DEBUG ${address} matches ${JSON.stringify(boxes)} viewport ${JSON.stringify(page.viewportSize())}`);
      throw error;
    });
    console.log(`[journey ${locale}] EDIT ${address} ${new Date().toISOString()}`);
    assert(await waitFor(30_000, async () => (await field.count()) > 0), `${address} gets its editor`);
    await page.keyboard.type(value);
    await page.keyboard.press("Enter");
    const started = Date.now();
    const committed = await waitFor(Number(process.env.XLSX_COMMIT_WAIT_MS ?? 30_000), async () => (await field.count()) === 0 && (await readCell(owner, address)) === value);
    if (!committed) console.log(`[journey ${locale}] DEBUG ${address} shows ${JSON.stringify(await readCell(owner, address))} notices=${JSON.stringify((await s.notices()).slice(-4))} faults=${JSON.stringify(s.faults.slice(-4))}`);
    console.log(`[journey ${locale}] TIMING ${address} commit ${committed ? "settled" : "timed out"} after ${Date.now() - started} ms`);
    assert(committed, `${address} commits ${JSON.stringify(value)}`);
  };
  const selected = async (owner: Locator, address: string) => (await gridCell(owner, address).getAttribute("aria-selected")) === "true";
  const focusRow = (owner: Locator, address: string) => gridCell(owner, address).evaluate((element: Element) => (element.closest('[role="row"]') as HTMLElement).focus());

  const toolButton = (id: string) => page.locator(`[id="tool.${id}"]`);
  const toolOn = async (id: string) => { const button = toolButton(id); if (!(await button.isVisible())) await matrix.clickUncovered(page, '[id="framework.category.tool"]'); if (!(await button.isVisible({ timeout: 5_000 }).catch(() => false))) return false; return (await button.getAttribute("aria-pressed")) === "true" || (await button.getAttribute("aria-selected")) === "true" || (await button.getAttribute("data-state")) === "on"; };
  const openToolArea = async () => {
    if (!(await toolButton("arrayFormula").isVisible())) await matrix.clickUncovered(page, '[id="framework.category.tool"]');
    assert(await waitFor(20_000, () => toolButton("arrayFormula").isVisible()), "the shell tool area lists the Array formula tool");
  };
  const reveal = async (owner: Locator, pane: "search" | "engagement", target: Locator) => {
    if (await waitFor(2_500, () => target.isVisible())) return true;
    const toggle = owner.locator(`[id$=".${pane}.toggle"]`).first();
    if ((await toggle.count()) > 0) await press(toggle);
    return !!(await waitFor(10_000, () => target.isVisible()));
  };
  const arrayLineDom = (owner: Locator) => owner.locator(`input[aria-label^="${L.arrayLine}"]`);
  const arrayLine = (owner: Locator, range: string) => owner.getByRole("textbox", { name: new RegExp(`^${escape(L.arrayLine)} ${escape(range)}\\b`, "u") });
  const rangeStatus = (owner: Locator) => owner.getByText(L.selectRangeFirst, { exact: true });

  const renameBoxes = () => navigator().getByRole("textbox", { name: L.rename, exact: true });
  const navButtons = (name: string) => navigator().getByRole("button", { name, exact: true });
  const addButton = () => navigator().getByRole("button", { name: new RegExp(`^${escape(L.add)} `, "u") }).first();
  const sheetOrder = () => renameBoxes().evaluateAll(boxes => boxes.map(box => (box as HTMLInputElement).value));
  const orderIs = async (expected: string[], message: string) => assert(await waitFor(45_000, async () => JSON.stringify(await sheetOrder()) === JSON.stringify(expected)), `${message} (navigator lists ${JSON.stringify(await sheetOrder())}, wanted ${JSON.stringify(expected)})`);
  const selectSheet = async (name: string) => {
    const row = navigator().getByRole("treeitem").filter({ has: page.getByText(name, { exact: true }) }).first();
    try { await press(row.getByText(name, { exact: true }).first()); }
    catch (error) {
      const boxes = await row.evaluate(element => [element, ...element.querySelectorAll('[data-slot="tree-label"], input, button')].map(node => { const box = node.getBoundingClientRect(); return { tag: node.tagName, slot: node.getAttribute('data-slot'), text: (node.textContent ?? '').trim().slice(0, 60), x: box.x, y: box.y, width: box.width, height: box.height }; })).catch(() => []);
      console.log(`[journey ${locale}] DEBUG worksheet ${JSON.stringify(name)} boxes ${JSON.stringify(boxes)} viewport ${JSON.stringify(page.viewportSize())}`);
      throw error;
    }
  };
  const addSheet = async () => {
    let before: string[] = [];
    assert(await waitFor(30_000, async () => { const first = await sheetOrder(); await page.waitForTimeout(250); const second = await sheetOrder(); before = second; return first.length > 0 && JSON.stringify(first) === JSON.stringify(second); }), "the navigator lists a stable, non-empty worksheet order before adding");
    const label = (await addButton().evaluate(element => element.getAttribute("aria-label") ?? element.textContent ?? "")).trim();
    const name = label.slice(L.add.length).trim();
    assert.equal(name, defaultName(before, L.stem), "the add row offers the first free generated name");
    await press(addButton());
    await orderIs([...before, name], `adding ${name} appends it`);
    return name;
  };
  const chooseWorksheet = async (label: string, owner: Locator) => {
    const measures = owner.locator('[data-slot="window-measures-overlay"]');
    const choice = measures.getByRole("combobox", { name: L.worksheet, exact: true });
    if (!(await choice.isVisible())) await press(measures.locator('[id$=".measures.unfold"]'));
    await press(choice);
    await press(page.getByRole("option", { name: label, exact: true }));
    const fold = measures.locator('[id$=".measures.fold"]');
    if (await fold.isVisible()) await press(fold);
  };
  const save = async (file: string) => {
    const saved = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, join(out, file));
    assert(saved.ok, `Save File downloads a workbook: ${JSON.stringify(saved.notes)}`);
    return saved.path;
  };

  try {
    await s.boot();
    assert.deepEqual(s.verdicts.filter(verdict => verdict.status === "fail"), []);
    if (!(await waitFor(90_000, async () => (await gridWindows().count()) >= 1 && (await navigator().count()) >= 1)) && spawned) await s.spawnFromPalette("xlsx", "spawn.stdio-office.s.stdio.xlsx@ecma-376/*#editor", 2);

    await step("1 boot: navigator, grid, Details and Source tabs, no array line", async () => {
      assert(await waitFor(120_000, async () => (await gridWindows().count()) >= 1 && (await navigator().isVisible()) && (await sheetOrder()).length >= 1), "the editor shows a navigator with worksheets and a grid");
      const [initial] = await sheetOrder();
      state.initial = initial!;
      assert(await dockTab(L.worksheets).isVisible(), `the navigator window tab reads ${L.worksheets}`);
      await showsEventually(gridWindows().first(), state.initial, "the grid shows the first worksheet");
      assert(await dockTab(L.details).isVisible() && await dockTab(L.source).isVisible(), "Details and Source are tabs of the editor");
      assert.equal(await dockTab(L.details).getAttribute("aria-selected"), "true", "Details is the selected tab");
      assert.equal(await dockTab(L.source).getAttribute("aria-selected"), "false", "Source is the other tab");
      const grid = gridWindows().first();
      assert.equal(await arrayLineDom(grid).count(), 0, "no array input exists while Select is active");
      assert.equal(await rangeStatus(grid).count(), 0, "no array status row exists while Select is active");
      const stray = await grid.evaluate(element => [...element.querySelectorAll("input, textarea")].filter(field => !field.closest('[role="grid"], [data-table-name-box], [data-table-formula-bar], details, [data-slot="window-measures-overlay"]') && !field.hasAttribute("data-table-name-box") && (field as HTMLInputElement).type !== "hidden").map(field => field.getAttribute("aria-label") ?? field.id));
      assert.deepEqual(stray, [], "the grid window holds only the table (no field outside the grid)");
      await shot("boot");
      return `worksheet ${state.initial}`;
    });

    await step("2 tools: Select and Array formula, the array line follows the tool", async () => {
      await openToolArea();
      for (const [id, label] of [["selectCells", L.select], ["arrayFormula", L.arrayTool]] as const) assert((await toolButton(id).textContent())?.includes(label), `the tool area offers ${label}`);
      if (!(await toolOn("selectCells"))) await press(toolButton("selectCells"));
      assert(await waitFor(15_000, () => toolOn("selectCells")), "Select is the active tool");
      const grid = gridWindows().first();
      await focusRow(grid, "A2");
      await page.keyboard.press("a");
      assert(await waitFor(20_000, () => toolOn("arrayFormula")), "pressing a with a grid row focused activates Array formula");
      assert(await reveal(grid, "engagement", rangeStatus(grid)), `without a pick the grid says: ${L.selectRangeFirst}`);
      assert.equal(await arrayLineDom(grid).count(), 0, "no input line without a picked range");
      await gridCell(grid, "B2").click();
      await gridCell(grid, "B4").click({ modifiers: ["Shift"] });
      for (const address of ["B2", "B3", "B4"]) assert(await waitFor(15_000, () => selected(grid, address)), `${address} is picked`);
      assert(!(await selected(grid, "A2")), "A2 is not picked");
      const line = arrayLine(grid, "B2:B4");
      assert(await reveal(grid, "search", line), "the array line appears and names the range B2:B4");
      await line.click();
      await line.pressSequentially("=A2:A4*2");
      const typed = await waitFor(5_000, async () => (await line.inputValue().catch(() => "")) === "=A2:A4*2");
      if (!typed) { await shot("array-typing-lost"); console.log(`[journey ${locale}] NOTE array line lost typed text: ${JSON.stringify(await line.inputValue().catch(() => null))}`); await line.fill("=A2:A4*2"); }
      assert.equal(await line.inputValue(), "=A2:A4*2", "the array line keeps the typed formula");
      await line.press("Enter");
      assert(await waitFor(45_000, async () => !!(await readCell(grid, "B2"))), "the array formula is created and anchored in B2");
      await gridCell(grid, "B2").click();
      const anchor = grid.getByRole("textbox", { name: new RegExp(`^B2 ${locale === "de" ? "Matrixformel" : "array formula"}`, "u") }).first();
      assert(await waitFor(45_000, () => anchor.isVisible()), "the anchor B2 offers the array formula editor");
      await shot("array-created");
      for (const [address, value] of [["A2", "1"], ["A3", "2"], ["A4", "3"]]) await editCell(grid, address, value);
      await cellEventually(grid, "B2", "2", "the idle anchor B2 shows its computed value");
      for (const [address, value] of [["B3", "4"], ["B4", "6"]]) await cellEventually(grid, address, value, "the array cells show computed values");
      await gridCell(grid, "B2").click();
      assert(await waitFor(45_000, async () => (await formulaBar(grid).inputValue().catch(() => "")) === "=A2:A4*2"), "the formula bar holds the array formula of the selected anchor B2");
      await page.keyboard.press("Escape");
      await focusRow(grid, "A2");
      await page.keyboard.press("v");
      assert(await waitFor(20_000, () => toolOn("selectCells")), "pressing v activates Select");
      assert(await waitFor(20_000, async () => (await arrayLineDom(grid).count()) === 0 && (await rangeStatus(grid).count()) === 0), "the array line disappears with the Select tool");
      assert(!(await toolOn("arrayFormula")), "Array formula is no longer active");
      await shot("select-again");
    });

    await step("3 cell edit: the edit shows in two grids", async () => {
      const first = gridWindows().first();
      const firstId = (await first.getAttribute("id"))!;
      state.firstId = firstId;
      await editCell(first, "A6", "Hello");
      const display = page.locator('[id="framework.category.display"]');
      const templates = page.locator('[id="framework.display.windows"]:visible');
      if (!(await templates.isVisible())) await press(display);
      const section = "framework.display.windows.frameworkWindowTable";
      const sectionRow = page.locator(`[id="${section}"]`);
      const handle = page.locator(`[id="${section}.kind"] [data-slot="drag-handle"]`);
      if (!(await sectionRow.isVisible())) await press(templates);
      if (!(await handle.isVisible())) await press(sectionRow);
      const existing = new Set(await s.windowIds());
      const body = await first.locator('xpath=ancestor::*[@data-slot="mode-dock-stack"][1]').locator('[data-slot="mode-dock-stack-body"]').boundingBox({ timeout: 15_000 });
      const grip = await handle.boundingBox({ timeout: 15_000 });
      assert(body && grip, "the grid and the Display Windows Table template have drag targets");
      await page.mouse.move(grip.x + grip.width / 2, grip.y + grip.height / 2);
      await page.mouse.down();
      try {
        await page.waitForTimeout(650);
        await page.mouse.move(body.x + body.width * 0.75, body.y + body.height / 2, { steps: 8 });
        await page.locator('[data-slot="mode-dock-drop-indicator"]').waitFor({ state: "visible", timeout: 15_000 });
      } finally {
        await page.mouse.up();
      }
      const secondId = await waitFor(45_000, async () => (await s.windowIds()).find(id => !existing.has(id)));
      assert(secondId, "dropping the template creates a second grid window");
      if (await templates.isVisible()) await press(display);
      state.secondId = secondId;
      const second = windowById(secondId);
      assert(await waitFor(45_000, async () => (await shows(windowById(firstId), state.initial)) && (await shows(second, state.initial))), "both grids show the selected worksheet");
      await cellEventually(second, "A6", "Hello", "the edit made in grid 1 shows in grid 2");
      await editCell(second, "A7", "Typed in the second grid");
      await cellEventually(windowById(firstId), "A7", "Typed in the second grid", "the edit made in grid 2 shows in grid 1");
      await shot("two-grids");
      return `grids ${firstId} and ${secondId}`;
    });

    await step("4 window option: grid 2 pins another worksheet, grid 1 follows the navigator", async () => {
      assert.equal(await gridWindows().count(), 2, "two grids are open");
      const first = windowById(state.firstId), second = windowById(state.secondId);
      state.pinned = await addSheet();
      await chooseWorksheet(state.pinned, second);
      await showsEventually(second, state.pinned, "grid 2 shows the pinned worksheet");
      await showsEventually(first, state.initial, "grid 1 still follows the navigator");
      await selectSheet(state.pinned);
      await showsEventually(first, state.pinned, "grid 1 follows the navigator to the new worksheet");
      await selectSheet(state.initial);
      assert(await waitFor(45_000, async () => (await shows(first, state.initial)) && (await shows(second, state.pinned))), "grid 2 keeps its pin while grid 1 follows the navigator back");
      await editCell(second, "A1", "Pinned");
      await cellEventually(first, "A1", "", "the pinned grid's edit did not land in the followed worksheet");
      await shot("pinned");
      await chooseWorksheet(L.follow, second);
      await showsEventually(second, state.initial, "clearing the pin returns grid 2 to the navigator worksheet");
      await s.closeWindows([state.secondId]);
      assert(await waitFor(30_000, async () => (await gridWindows().count()) === 1), "grid 2 closes on its own");
      return `pinned ${state.pinned}`;
    });

    await step("5 navigator: rename, add, move up and down, remove, last sheet stays", async () => {
      const grid = gridWindows().first();
      const box = renameBoxes().nth(0);
      await box.click();
      await box.fill("Data");
      await box.blur();
      await orderIs(["Data", state.pinned], "the inline rename commits on blur");
      await showsEventually(grid, "Data", "the grid follows the renamed worksheet");
      state.third = await addSheet();
      await press(navButtons(L.moveUp).nth(1));
      await orderIs(["Data", state.third, state.pinned], "move up swaps the new worksheet with the one above");
      await press(navButtons(L.moveUp).nth(0));
      await orderIs([state.third, "Data", state.pinned], "move up again puts it first");
      await press(navButtons(L.moveDown).nth(0));
      await orderIs(["Data", state.third, state.pinned], "move down puts it back in the middle");
      await shot("navigator-ordered");
      state.checkpoint = await save("checkpoint.xlsx");
      await press(navButtons(L.remove).nth(1));
      await orderIs(["Data", state.pinned], "remove deletes the middle worksheet");
      await press(navButtons(L.remove).nth(1));
      await orderIs(["Data"], "remove deletes the last extra worksheet");
      const remove = navButtons(L.remove).first();
      assert(await waitFor(30_000, () => remove.isDisabled()), "Remove is disabled when only one worksheet is left");
      const reason = await remove.evaluate(element => [element.getAttribute("aria-description"), element.getAttribute("title"), ...(element.getAttribute("aria-describedby")?.split(/\s+/u) ?? []).map(id => document.getElementById(id)?.textContent)].filter(Boolean).join(" | "));
      await showsEventually(grid, "Data", "the grid still shows the remaining worksheet");
      await shot("navigator-last");
      return `reason exposed: ${reason.includes(L.removeLast) ? "yes" : `no (${JSON.stringify(reason)})`}`;
    });

    await step("6 source window: text present, Discard restores, Details has no Apply or Discard", async () => {
      await press(dockTab(L.source));
      assert(await waitFor(20_000, async () => (await dockTab(L.source).getAttribute("aria-selected")) === "true"), "the Source tab is selected");
      const host = page.locator('[data-surface-id*="s.stdio.window.snapshot-source"]').first();
      const text = host.locator("textarea:not([disabled])").first();
      assert(await waitFor(45_000, async () => ((await text.inputValue().catch(() => "")).length > 200)), "the Source window holds the document text");
      const original = await text.inputValue();
      assert(original.includes("Data") && original.includes("A2:A4*2"), "the source shows the renamed worksheet and the array formula");
      assert(!original.includes(state.third), "the source no longer mentions the removed worksheet");
      const apply = host.getByRole("button", { name: L.apply, exact: true }), discard = host.getByRole("button", { name: L.discard, exact: true });
      assert(await apply.isDisabled() && await discard.isDisabled(), "Apply and Discard are disabled while the draft is clean");
      assert(original.includes("Typed in the second grid"), "the source shows the text typed in the second grid");
      const discarded = original.replace("Typed in the second grid", "Discard sentinel");
      JSON.parse(discarded);
      await text.fill(discarded);
      await page.keyboard.press("Tab");
      assert(await waitFor(20_000, () => discard.isEnabled()), "editing valid source and leaving the field makes the draft dirty and enables Discard");
      await cellEventually(windowById(state.firstId), "A7", "Typed in the second grid", "the valid draft has not changed the worksheet before Apply");
      await shot("source-dirty");
      await press(discard);
      assert(await waitFor(20_000, () => discard.isDisabled()), "Discard cleans the draft");
      assert(await waitFor(20_000, async () => (await text.inputValue()) === original), `Discard restores the document text (shows ${JSON.stringify((await text.inputValue()).slice(0, 12))})`);
      await cellEventually(windowById(state.firstId), "A7", "Typed in the second grid", "Discard leaves the worksheet unchanged");
      await text.fill(original.replace("Typed in the second grid", "Typed via Source"));
      await page.keyboard.press("Tab");
      assert(await waitFor(20_000, () => apply.isEnabled()), "editing the source and leaving the field enables Apply");
      await press(apply);
      assert(await waitFor(20_000, () => apply.isDisabled()), "Apply cleans the draft");
      assert(await waitFor(45_000, async () => (await text.inputValue()).includes("Typed via Source")), "the Source window shows the applied text");
      await shot("source-applied");
      await press(dockTab(L.details));
      assert(await waitFor(20_000, async () => (await dockTab(L.details).getAttribute("aria-selected")) === "true"), "the Details tab is selected again");
      assert.equal(await visibleCount(page.getByRole("button", { name: new RegExp(`^(${escape(L.apply)}|${escape(L.discard)})$`, "u") })), 0, "the Details window offers no Apply or Discard");
      await shot("details-again");
    });

    await step("7 save: openpyxl reads sheet order, values and the array formula", async () => {
      state.final = await save("final.xlsx");
      const shared = {
        "Data!A2": 1, "Data!A3": 2, "Data!A4": 3, "Data!A6": "Hello", "Data!A7": "Typed via Source",
      };
      const arrays = [{ sheet: "Data", ref: "B2:B4", formula: "A2:A4*2", cached: [2, 4, 6] }];
      const ordered = oracle(state.checkpoint, { sheetNames: ["Data", state.third, state.pinned], cells: { ...shared, "Data!A7": "Typed in the second grid", [`${state.pinned}!A1`]: "Pinned" }, empty: ["Data!A1", "Data!B1"], arrays });
      const final = oracle(state.final, { sheetNames: ["Data"], cells: shared, empty: ["Data!A1", "Data!B1"], arrays });
      return `checkpoint ${JSON.stringify(ordered.sheetNames)}, final ${JSON.stringify(final.sheetNames)}, array ${JSON.stringify(final.arrays.map(array => `${array.ref} ${array.formula}`))}`;
    });

    await step("8 faults: no console error and no shell fault toast", async () => {
      assert.equal(await visibleCount(page.locator('[data-semio-transient-notice][role="alert"]')), 0, "no fault toast is on screen");
      return "none";
    });
  } finally {
    await s.browser.close();
  }
}

let failed = false;
for (const locale of locales) {
  try {
    await journey(locale);
  } catch (error) {
    failed = true;
    console.error(`[journey ${locale}] stopped: ${String(error).slice(0, 600)}`);
  }
}
mkdirSync(generated, { recursive: true });
writeFileSync(join(generated, "journey.json"), `${JSON.stringify(verdicts, null, 2)}\n`);
process.exitCode = failed || verdicts.some(verdict => verdict.status === "fail") ? 1 : 0;
