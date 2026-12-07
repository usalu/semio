/** 🏁 Verifies the workbook editor's separate worksheet navigator, grid and app command form. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { budgetWorkbook, strictWorkbook } from "./e2e-fixture.ts";
import { session } from "./e2e-harness.ts";
import { oracle, workbook } from "./e2e-workbook.ts";

const [locale, url = "http://127.0.0.1:6272/", ...options] = process.argv.slice(2);
assert(options.every(option => ["--boot-only", "--strict", "--base", "--spawned"].includes(option)), "Unknown worksheet journey option.");
assert(locale === "en" || locale === "de", "Provide a locale.");
const bootOnly = options.includes("--boot-only");
const strict = options.includes("--strict");
const base = options.includes("--base");
const spawned = options.includes("--spawned");
assert(!strict || !base, "Choose one workbook editor.");
const dialect = base ? "base" : strict ? "strict" : "transitional";
const out = join(import.meta.dir, "🗑️generated", `worksheet-windows-${dialect}-${locale}`);
const s = await session(locale, url, out);
const { page, waitFor } = s;
const bootDiagnostics: Promise<string>[] = [];
page.on("console", message => {
  if (message.type() !== "error") return;
  const detail = Promise.all(message.args().map(arg => arg.evaluate(value => {
    return value instanceof Error ? (value.stack ?? value.message) : String(value);
  }).catch(() => ""))).then(args => args.join(" | ") || message.text());
  bootDiagnostics.push(detail);
  void detail.then(error => console.error("Browser error", error));
});
page.on("pageerror", error => console.error("Page error", error.stack ?? error.message));
const { setCell, value } = workbook(s);
const workbookWindows = (ids: string[]) => page.locator(ids.map(id => `[data-slot="window"][id=${JSON.stringify(id)}]`).join(","));
const programOwnsWindows = (appId: string, ids: string[]) => waitFor(15_000, () => {
  if (!spawned) {
    const role = appId.endsWith("#viewer") ? "viewer" : "editor";
    return page.locator(`[id="playground.navbar.roles.${role}"][data-app-id=${JSON.stringify(appId)}]`).isVisible();
  }
  return page.evaluate(({ appId, ids }) =>
    (window as unknown as {__semioOsCatalogProbe?: {spawned: {id: string, appId: string}[]}})
      .__semioOsCatalogProbe?.spawned.some(app => app.appId === appId && ids.every(id => id.startsWith(`${app.id}::`))),
    { appId, ids }
  );
});
const command = async (id: string, args: Record<string, string>) => {
  assert(await s.clickAppCommand(id, true), `The app command panel contains ${id}.`);
  for (const [name, value] of Object.entries(args)) {
    const field = page.locator(`[id^="command."][id$=".${id}.arg.${name}.input"]`);
    await field.fill(value, { timeout: 15_000 });
    await field.press("Tab");
  }
  await page.locator(`[id^="command-"][id$=".${id}-execute"]`).click({ timeout: 15_000 });
  await s.closeCommandPanel();
};

try {
  await s.boot();
  assert.deepEqual(s.verdicts.filter(verdict => verdict.status === "fail"), []);
  if (!bootOnly) await worksheetJourney();
  assert.deepEqual(s.faults, []);
  if (!bootOnly) console.log(`XLSX ${dialect} window journey passed in ${locale}.`);
} catch (error) {
  if (!bootOnly) await s.shot("failure");
  console.error(JSON.stringify({ notices: (await s.notices().catch(() => [])).slice(-8), faults: s.faults, bootErrors: await Promise.all(bootDiagnostics) }, null, 2));
  throw error;
} finally {
  await s.browser.close();
}

async function worksheetJourney() {
  const sourceSheet = base ? "Sheet1" : strict ? "Märkte" : "Data";
  const targetSheet = strict ? "Länder" : "Notes";
  const expectedValue = strict || base ? 20 : 350.25;
  const sourceHeader = strict ? "Name" : "Amount";
  const editorId = `s.stdio.xlsx@ecma-376/${base ? "*" : dialect}#editor`;
  const opened = base
    ? spawned
      ? await s.spawnFromPalette("xlsx", `spawn.stdio-office.${editorId}`, 2)
      : await waitFor(15_000, async () => {
        const ids = [...new Set(await s.windowIds())];
        return ids.length >= 2 ? ids : null;
      }) ?? []
    : (await s.openViaPicker(strict ? strictWorkbook() : budgetWorkbook(true), "Worksheet UI.xlsx", 2, spawned ? undefined : editorId)).opened;
  assert(opened.length >= 2, JSON.stringify(opened));
  const windows = workbookWindows(opened);
  const grids = windows.locator('[role="grid"]:visible');
  const grid = (name: string) => windows.getByRole("grid", { name, exact: true });
  const showsOnly = (name: string) => waitFor(45_000, async () => await grids.count() === 1 && await grid(name).isVisible());
  const worksheetRows = windows.locator('[data-ui-node-key="xlsx-sheets"]:visible').getByRole("treeitem");
  const sheet = (name: string) => worksheetRows.filter({ has: page.getByText(name, { exact: true }) });
  const sheetVisible = (name: string) => waitFor(45_000, () => sheet(name).isVisible());
  const gridWindow = windows.filter({ has: page.getByRole("grid") });
  const chooseWorksheet = async (label: string, owner = gridWindow) => {
    const measures = owner.locator('[data-slot="window-measures-overlay"]');
    const worksheetChoice = measures.getByRole("combobox", { name: locale === "de" ? "Arbeitsblatt" : "Worksheet", exact: true });
    if (!(await worksheetChoice.isVisible())) {
      await measures.locator('[id$=".measures.unfold"]').click({ timeout: 15_000 });
    }
    await worksheetChoice.click({ timeout: 15_000 });
    await page.getByRole("option", { name: label, exact: true }).click({ timeout: 15_000 });
    const fold = measures.locator('[id$=".measures.fold"]');
    if (await fold.isVisible()) await fold.click({ timeout: 15_000 });
  };
  assert(await programOwnsWindows(editorId, opened), `Opening selected the ${dialect} editor.`);
  assert(await showsOnly(sourceSheet), "Opening the workbook displays only its first worksheet grid.");
  if (base) {
    assert(await setCell(sourceSheet, "B1", sourceHeader), "The new workbook accepts text.");
    assert(await setCell(sourceSheet, "B3", String(expectedValue)), "The new workbook accepts numbers.");
    await command("add-worksheet", { name: targetSheet });
    await sheet(sourceSheet).click();
    assert(await showsOnly(sourceSheet), "The seeded worksheet remains available.");
  }
  const activityTab = page.locator('[data-slot="panel-tab-button"][id="s.stdio.xlsx.activity"]');
  await activityTab.waitFor({ state: "visible", timeout: 15_000 });
  const activity = page.locator('[data-ui-node-key="framework.operations"]:visible');
  const openedActivity = await activity.count() === 0;
  if (openedActivity) await activityTab.click();
  assert(await waitFor(15_000, async () => await activity.count() === 1), "Workbook activity has one app surface.");
  assert.equal(await page.locator('[data-slot="window-body"] [data-ui-node-key="framework.operations"]').count(), 0);
  if (openedActivity) await activityTab.click();

  assert(await sheetVisible(targetSheet), "The navigator lists the second worksheet.");
  const sourceValue = await value(sourceSheet, "B3");
  assert(sourceValue, "The original worksheet has a copyable cell.");
  const blurEditable = () => page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  const selectCell = async (name: string, address: string) => {
    const cell = grid(name).locator(`[data-table-cell-id$="!${address}"]`);
    await cell.click();
    assert(await waitFor(15_000, async () => await cell.getAttribute("aria-selected") === "true"), `${name}!${address} is selected.`);
    await blurEditable();
  };
  await selectCell(sourceSheet, "B3");
  const modifier = process.platform === "darwin" ? "Meta" : "Control";
  await page.keyboard.press(`${modifier}+c`);
  await sheet(targetSheet).click();
  assert(await showsOnly(targetSheet), "Selecting a worksheet replaces the grid without adding another grid.");
  await chooseWorksheet(targetSheet);
  await sheet(sourceSheet).click();
  assert(await showsOnly(targetSheet), "A pinned grid keeps its worksheet when the navigator selects another.");
  await grid(targetSheet).getByRole("columnheader").first().click();
  await blurEditable();
  await page.keyboard.press(`${modifier}+v`);
  assert(await waitFor(45_000, async () => await value(targetSheet, "A1") === sourceValue),
    "Pasting addresses the pinned worksheet even while the navigator points to another.");
  const cutValue = "Clipboard text";
  assert(await setCell(targetSheet, "C3", cutValue), "The pinned grid accepts text.");
  await selectCell(targetSheet, "C3");
  await page.keyboard.press(`${modifier}+x`);
  assert(await waitFor(45_000, async () => await value(targetSheet, "C3") === ""),
    "Cut clears the selected cell in the pinned worksheet.");
  await selectCell(targetSheet, "C4");
  await page.keyboard.press(`${modifier}+v`);
  assert(await waitFor(45_000, async () => await value(targetSheet, "C4") === cutValue),
    "Paste places the cut text at the selected coordinate in the pinned worksheet.");
  const arrayInput = gridWindow.getByRole("textbox", { name: locale === "de" ? /^Matrixformel erstellen/ : /^Create array formula/ });
  const openArrayInput = async () => {
    if (!(await arrayInput.isVisible())) await gridWindow.locator('[data-slot="window-search-overlay"] [id$=".search.toggle"]').click({ timeout: 15_000 });
  };
  await openArrayInput();
  await arrayInput.pressSequentially("B1:B2 =A1:A2*2", { timeout: 15_000 });
  await arrayInput.press("Enter");
  const arrayAnchor = grid(targetSheet).getByRole("textbox", { name: locale === "de" ? /^B1 Matrixformel/ : /^B1 array formula/ });
  assert(await waitFor(45_000, () => arrayAnchor.isVisible()), "Array creation addresses the pinned worksheet.");
  await arrayInput.fill("C1:C2 =A1:A2*3");
  await chooseWorksheet(locale === "de" ? "Navigator folgen" : "Follow Navigator");
  assert(await showsOnly(sourceSheet), "Clearing the pin returns this grid to the navigator worksheet.");
  await openArrayInput();
  assert(await waitFor(15_000, async () => await arrayInput.inputValue() === ""), "Changing the displayed worksheet clears the action draft.");
  await sheet(targetSheet).click();
  assert(await showsOnly(targetSheet), "The grid follows further navigator selections.");
  await command("rename-worksheet", { name: targetSheet, newName: "Journal" });
  assert(await showsOnly("Journal"), "Renaming a worksheet retains its grid selection.");
  await command("move-worksheet", { name: "Journal", position: "1" });
  assert(await showsOnly("Journal"), "Moving a worksheet retains its grid selection.");
  await command("add-worksheet", { name: "Extra" });
  assert(await sheetVisible("Extra"), "Adding a worksheet updates the navigator.");
  const originalExtra = await sheet("Extra").getAttribute("id");
  assert(originalExtra, "The navigator assigns the worksheet a stable row identity.");
  await sheet("Extra").click();
  assert(await showsOnly("Extra"), "The new worksheet can be selected.");
  await command("remove-worksheet", { name: "Extra" });
  assert(await waitFor(45_000, async () => !(await sheet("Extra").isVisible())), "The removed worksheet leaves the navigator.");
  assert(await showsOnly("Journal"), "Removing the selected worksheet falls back to the first worksheet.");
  await command("add-worksheet", { name: "Extra" });
  assert(await sheetVisible("Extra"), "A worksheet name can be reused after removal.");
  assert.notEqual(await sheet("Extra").getAttribute("id"), originalExtra, "A new worksheet has a distinct row identity.");
  assert(await showsOnly("Journal"), "Reusing a worksheet name preserves the current selection.");
  await command("remove-worksheet", { name: "Extra" });
  assert(await waitFor(45_000, async () => !(await sheet("Extra").isVisible())), "The replacement worksheet can also be removed.");
  await sheet(sourceSheet).click();
  assert(await showsOnly(sourceSheet), "The unchanged worksheet is still available.");
  assert.equal(await value(sourceSheet, "B3"), sourceValue, "Clipboard mutations leave the navigator's worksheet unchanged.");
  assert(await setCell(sourceSheet, "B3", "888"), "The source worksheet remains editable.");

  const secondGridText = "Edited in the second grid";
  if (base) {
    const display = page.locator('[id="framework.category.display"]');
    const templates = page.locator('[id="framework.display.windows"]:visible');
    if (!(await templates.isVisible())) await display.click({ timeout: 15_000 });
    const section = "framework.display.windows.frameworkWindowTable";
    const sectionRow = page.locator(`[id="${section}"]`);
    const handle = page.locator(`[id="${section}.kind"] [data-slot="drag-handle"]`);
    if (!(await sectionRow.isVisible())) await templates.click({ timeout: 15_000 });
    if (!(await handle.isVisible())) await sectionRow.click({ timeout: 15_000 });
    const existing = new Set(await s.windowIds());
    const stack = gridWindow.locator('xpath=ancestor::*[@data-slot="mode-dock-stack"][1]');
    const body = await stack.locator('[data-slot="mode-dock-stack-body"]').boundingBox({ timeout: 15_000 });
    const grip = await handle.boundingBox({ timeout: 15_000 });
    assert(body && grip, "The grid and its Display template have visible drag targets.");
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
    assert(secondId, "Dropping the template creates a distinct worksheet window.");
    if (spawned) assert(await programOwnsWindows(editorId, [...opened, secondId]), "The duplicate belongs to the same workbook program.");
    const second = workbookWindows([secondId]);
    const shows = (owner: typeof second, name: string) => owner.getByRole("grid", { name, exact: true }).isVisible();
    assert(await waitFor(45_000, async () => await shows(gridWindow, sourceSheet) && await shows(second, sourceSheet)),
      "Both worksheet grids render concurrently.");
    if (await templates.isVisible()) await display.click();
    await chooseWorksheet("Journal", second);
    assert(await waitFor(45_000, async () => await shows(gridWindow, sourceSheet) && await shows(second, "Journal")),
      "Pinning the new grid leaves the original grid on the navigator worksheet.");
    await chooseWorksheet(sourceSheet, gridWindow);
    await sheet("Journal").click();
    assert(await waitFor(45_000, async () => await shows(gridWindow, sourceSheet) && await shows(second, "Journal")),
      "Both grids keep their individual pins when the navigator changes.");
    assert(await setCell("Journal", "D3", secondGridText), "The second grid edits its pinned worksheet.");
    assert.equal(await value(sourceSheet, "D3"), "", "The original grid's worksheet is unchanged by the edit.");
    await s.closeWindows([secondId]);
    assert(await waitFor(15_000, async () => !(await s.windowIds()).includes(secondId)), "The duplicate grid closes independently.");
    await chooseWorksheet(locale === "de" ? "Navigator folgen" : "Follow Navigator");
  }

  const saved = await s.download(async () => {
    assert(await s.clickAppCommand("saveArtifactFile"), "Save File is listed as an app command.");
  }, join(out, "worksheet-ui.xlsx"));
  assert(saved.ok, JSON.stringify(saved.notes));
  const decoded = oracle(saved.path);
  assert.equal(decoded.strict, strict);
  assert.deepEqual(decoded.sheetNames, ["Journal", sourceSheet]);
  assert.equal(Number(decoded.sheets.Journal?.cells.A1?.value), expectedValue);
  assert.equal(Number(decoded.sheets.Journal?.cells.B1?.cached), expectedValue * 2);
  assert.equal(decoded.sheets.Journal?.cells.C3?.value ?? null, null);
  assert.equal(decoded.sheets.Journal?.cells.C4?.value, cutValue);
  if (base) assert.equal(decoded.sheets.Journal?.cells.D3?.value, secondGridText);
  assert.equal(decoded.sheets[sourceSheet]?.cells.B1?.value, sourceHeader);
  assert.equal(String(decoded.sheets[sourceSheet]?.cells.B3?.value), "888");

  const savedDialect = strict ? "strict" : "transitional";
  const reopenedId = `s.stdio.xlsx@ecma-376/${savedDialect}#editor`;
  const reopened = await s.openViaPicker(new Uint8Array(readFileSync(saved.path)), "Worksheet UI Reload.xlsx", 2, spawned ? undefined : reopenedId);
  assert(reopened.opened.length >= 2, JSON.stringify(reopened));
  assert(await programOwnsWindows(reopenedId, reopened.opened), "The stored workbook opens in its spreadsheet dialect's editor.");
  const reopenedWindows = workbookWindows(reopened.opened);
  assert(await waitFor(45_000, async () => await reopenedWindows.locator('[role="grid"]:visible').count() === 1
    && await reopenedWindows.getByRole("grid", { name: "Journal", exact: true }).isVisible()), "The reopened workbook displays its first worksheet.");

  const viewerId = `s.stdio.xlsx@ecma-376/${savedDialect}#viewer`;
  const viewerRole = page.locator('[id="playground.navbar.roles.viewer"]');
  await viewerRole.click({ timeout: 15_000 });
  assert(await programOwnsWindows(viewerId, reopened.opened), `The stored workbook switches to its ${savedDialect} viewer.`);
  const namespace = `${reopened.opened[0].split("::")[0]}::`;
  const viewingWindows = spawned
    ? page.locator(`[data-slot="window"][id^=${JSON.stringify(namespace)}]`)
    : page.locator('[data-slot="window"]');
  const viewingGridWindow = viewingWindows.filter({ has: page.getByRole("grid") });
  const viewerGrid = (name: string) => viewingGridWindow.getByRole("grid", { name, exact: true });
  const viewerSheet = (name: string) => viewingWindows.locator('[data-ui-node-key="xlsx-sheets"]:visible').getByRole("treeitem")
    .filter({ has: page.getByText(name, { exact: true }) });
  await viewerSheet("Journal").click({ timeout: 15_000 });
  assert(await waitFor(45_000, async () => await viewerGrid("Journal").isVisible()
    && await viewerGrid("Journal").getByRole("gridcell").count() > 0), "The viewer navigator opens the saved worksheet.");
  assert.equal(await viewerGrid("Journal").locator('input:not([readonly]), textarea:not([readonly]), [contenteditable="true"]').count(), 0);
  await chooseWorksheet("Journal", viewingGridWindow);
  await viewerSheet(sourceSheet).click();
  assert(await waitFor(45_000, () => viewerGrid("Journal").isVisible()), "The pinned viewer retains its worksheet.");
  await chooseWorksheet(locale === "de" ? "Navigator folgen" : "Follow Navigator", viewingGridWindow);
  assert(await waitFor(45_000, () => viewerGrid(sourceSheet).isVisible()), "The viewer resumes following its navigator.");

  await page.locator('[id="playground.navbar.roles.editor"]').click({ timeout: 15_000 });
  assert(await programOwnsWindows(reopenedId, reopened.opened), "The document returns to the editor.");
}
