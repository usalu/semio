import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { basename, dirname, join } from "node:path";

const root = process.cwd();
const old = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR");
const { session } = await import(join(old, "e2e-harness.ts"));
const out = join(import.meta.dir, "🗑️generated");
const conformance = process.env.XLSX_REPLAY_PROFILE ?? "strict";
assert.ok(conformance === "strict" || conformance === "transitional");
const fixture = process.env.XLSX_REPLAY_INPUT ?? join(out, `schema-${conformance}-pool.xlsx`);
const expected = process.env.XLSX_REPLAY_VALUE ?? "  XLSX round trip  ";
const initial = process.env.XLSX_REPLAY_INITIAL ?? "ID";
const dependent = process.env.XLSX_REPLAY_DEPENDENT;
const sharedUndoPath = process.env.XLSX_REPLAY_SHARED_UNDO_PATH;
const sharedClearedPath = process.env.XLSX_REPLAY_SHARED_CLEARED_PATH;
const label = process.env.XLSX_REPLAY_CELL_LABEL ?? "A1";
const sentinel = process.env.XLSX_REPLAY_SENTINEL ?? "Unsaved sentinel";
const guardedCell = process.env.XLSX_REPLAY_GUARDED_CELL;
const createArray = process.env.XLSX_REPLAY_CREATE_ARRAY === "1";
const pasteArray = process.env.XLSX_REPLAY_PASTE_ARRAY === "1";
const coreSha = process.env.XLSX_REPLAY_CORE_SHA256;
assert.ok(coreSha && /^[a-f0-9]{64}$/u.test(coreSha), "The published Office digest is required");
const replayUrl = new URL(process.env.XLSX_REPLAY_URL ?? "http://127.0.0.1:6274/");
const path = process.env.XLSX_REPLAY_OUTPUT ?? join(out, `schema-${conformance}-saved.xlsx`);
async function bootReplaySession() {
  for (let attempt = 1; attempt <= 2; attempt++) {
    const current = await session("en", replayUrl.href, dirname(path));
    const diagnostics = new Set<string>();
    const coreUrls = new Set<string>();
    let localModuleFailure = false;
    const retain = (message: string) => {
      if (diagnostics.size < 12) diagnostics.add(message);
    };
    const report = (kind: string, value: string) => {
      const url = new URL(value);
      if (url.origin === replayUrl.origin) retain(kind + " " + url.pathname);
    };
    current.page.on("pageerror", error => {
      const prefix = "Failed to fetch dynamically imported module: ";
      if (!error.message.startsWith(prefix)) return;
      const moduleUrl = new URL(error.message.slice(prefix.length), replayUrl);
      if (moduleUrl.origin !== replayUrl.origin || !moduleUrl.pathname.startsWith("/@fs/")) return;
      localModuleFailure = true;
      retain("module import " + moduleUrl.pathname);
    });
    current.page.on("requestfailed", request => report("request failed " + (request.failure()?.errorText ?? "unknown"), request.url()));
    current.page.on("response", response => {
      const url = new URL(response.url());
      if (url.pathname.endsWith("/semio_hub_stdio_office_component.core.wasm") && response.ok()) coreUrls.add(url.href);
      if (response.status() >= 400) report("response " + response.status(), response.url());
    });
    try {
      await current.boot();
      return { s: current, coreUrls };
    } catch (error) {
      console.log("shell startup diagnostics", JSON.stringify([...diagnostics]));
      await current.shot(basename(path, ".xlsx") + "-boot-" + attempt + "-failure").catch(() => undefined);
      await current.browser.close().catch(() => undefined);
      if (!localModuleFailure || attempt === 2) throw error;
      console.log("Retrying shell startup after a local module import failure");
    }
  }
  throw new Error("shell startup retry exhausted");
}

const { s, coreUrls } = await bootReplaySession();
const { page } = s;
page.on("console", event => {
  const message = event.text();
  if (event.type() === "warning" && message.startsWith("[os-shell] shell.documentTransfer.file-open-failed")) {
    console.log("picked-file diagnostic", message.slice(0, 600));
  }
});
try {
  assert.ok(s.verdicts.every((v: {status: string}) => v.status === "pass"));
  page.removeAllListeners("filechooser");
  const open = async (path: string) => {
    const seen = (await s.notices()).length;
    const [chooser] = await Promise.all([page.waitForEvent("filechooser", {timeout: 30_000}), s.clickAction("openArtifactFile")]);
    await chooser.setFiles(path);
    const notice = await s.waitFor(120_000, async () => (await s.notices()).slice(seen).find((n: string) => n.startsWith("shell.documentTransfer.file-opened|") || n.startsWith("shell.documentTransfer.file-open-failed|") || n.startsWith("shell.openFile.")));
    console.log("open notice", notice);
    assert.ok(notice?.startsWith("shell.documentTransfer.file-opened|"));
  };
  await open(fixture);
  const textbox = (name: string) => page.getByRole("textbox", { name, exact: true }).last();
  const grid = page.getByRole("grid", { name: "Sheet1", exact: true }).last();
  const pick = (address: string) => grid.locator(`[data-table-cell-id="Sheet1!${address}"]`);
  const showRow = async (row: number) => {
    const visible = await s.waitFor(30_000, async () => {
      await grid.locator('[data-slot="table-window-scroll"]').evaluate((viewport: HTMLElement, row: number) => {
        const header = viewport.querySelector<HTMLElement>('[role="row"][aria-rowindex="1"]');
        const rowHeight = Number.parseFloat(header?.style.height ?? "");
        if (!(rowHeight > 0)) throw new Error("The worksheet viewport has no fixed row height");
        const candidates: HTMLElement[] = [];
        for (let node: HTMLElement | null = viewport; node; node = node.parentElement) {
          const overflow = getComputedStyle(node).overflowY;
          if (overflow === "auto" || overflow === "scroll" || overflow === "overlay") candidates.push(node);
        }
        const scroller = candidates.find(node => node.scrollHeight - node.clientHeight > 1) ?? viewport;
        if (scroller === viewport) scroller.scrollTop = (row - 1) * rowHeight;
        else scroller.scrollTop += viewport.getBoundingClientRect().top + (row - 1) * rowHeight - scroller.getBoundingClientRect().top;
      }, row);
      return await pick(`A${row}`).count() > 0;
    });
    if (!visible) console.error("worksheet viewport", JSON.stringify(await grid.evaluate((element: HTMLElement) => {
      const viewport = element.querySelector<HTMLElement>('[data-slot="table-window-scroll"]');
      const describe = (node: HTMLElement) => ({ tag: node.tagName, slot: node.dataset.slot, scrollTop: node.scrollTop, scrollHeight: node.scrollHeight, clientHeight: node.clientHeight, overflowY: getComputedStyle(node).overflowY, attributes: Object.fromEntries([...node.attributes].filter(attribute => attribute.name.startsWith("data-tree-window"))) });
      const ancestors: object[] = [];
      for (let node = viewport; node; node = node.parentElement) ancestors.push(describe(node));
      return { ancestors, windows: [...element.querySelectorAll<HTMLElement>('[data-tree-window-axis]')].map(describe), rows: [...element.querySelectorAll<HTMLElement>('[data-table-row-index]')].map(node => node.dataset.tableRowIndex) };
    })));
    assert.ok(visible, `Worksheet row ${row} must become available`);
  };
  let cellPhase = "initial workbook";
  const waitForCell = async (label: string, value: string, clean = true) => {
    try {
      const row = Number(/^[A-Z]+(\d+)/u.exec(label)?.[1]);
      const matched = await s.waitFor(120_000, async () => {
        if (row && await textbox(label).count() === 0) await showRow(row);
        return await page.evaluate(({ label, value, clean }) =>
          [...document.querySelectorAll<HTMLInputElement>("input[aria-label]")].some(input =>
            input.getAttribute("aria-label") === label && input.value === value && (!clean || !input.hasAttribute("data-draft-dirty"))
          ), { label, value, clean });
      });
      assert.ok(matched, `Worksheet cell ${label} must contain ${value}`);
      assert.equal(await textbox(label).inputValue(), value);
    } catch (error) {
      const actual = await textbox(label).evaluate((input: HTMLInputElement) => ({
        value: input.value,
        dirty: input.hasAttribute("data-draft-dirty"),
      }), undefined, {timeout: 1000}).catch(() => undefined);
      console.error("cell replay failure", JSON.stringify({phase: cellPhase, label, value, clean, actual}));
      throw error;
    }
  };
  const cell = textbox(label);
  const checkDependent = async () => {
    if (dependent !== undefined) await waitForCell("B1", dependent);
  };
  const submitArray = async (value: string) => {
    await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
    await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
    const search = page.locator("[role='dialog'] [data-slot='command-input']").first();
    await search.fill("Create array formula");
    await page.locator('[data-command-item-id="window-action.create-array-formula"]').click();
    const pane = page.locator('[data-slot="window-action-pane"]').filter({has: page.locator('input[id$=".action.createArrayFormula.arg.sheetName.input"]')}).last();
    await pane.getByRole("textbox", { name: "Worksheet", exact: true }).fill("Sheet1");
    await pane.getByRole("textbox", { name: "Array range", exact: true }).fill("B2:B4");
    await pane.getByRole("textbox", { name: "Formula beginning with =", exact: true }).fill(value);
    await pane.locator('[id$=".action.createArrayFormula.execute"]').click();
  };
  await waitForCell(createArray ? "B2" : pasteArray ? "B2 array formula B2:B4" : label, initial, false);
  await checkDependent();
  assert.ok((await page.locator("body").innerText()).includes(`stdio · xlsx · ${conformance}`));
  cellPhase = "edit workbook";
  if (guardedCell) {
    await waitForCell(guardedCell, "4");
    const seen = (await s.notices()).length;
    await textbox(guardedCell).fill("99");
    await textbox(guardedCell).press("Enter");
    const notice = await s.waitFor(120_000, async () =>
      (await s.notices()).slice(seen).find((notice: string) => notice.startsWith("stdio.xlsx.array-partial|"))
    );
    assert.ok(notice, "Editing a follower must emit the array-range restriction");
    await textbox(guardedCell).press("Escape");
    await waitForCell(guardedCell, "4");
  }
  if (pasteArray) {
    for (const [row, value] of [[6, "4"], [7, "5"], [8, "6"]] as const) {
      const input = textbox(`A${row}`);
      if (await input.count() === 0) await showRow(row);
      await input.fill(value);

      await input.press("Enter");
      await waitForCell(`A${row}`, value);
    }
    await page.context().grantPermissions(["clipboard-read", "clipboard-write"], { origin: new URL(page.url()).origin });
    await page.evaluate(() => navigator.clipboard.writeText("No array copied yet"));
    const mod = process.platform === "darwin" ? "Meta" : "Control";
    const press = async (key: string) => {
      await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
      await page.keyboard.press(`${mod}+${key}`);
    };
    await showRow(2);
    await pick("B3").click();
    await page.waitForFunction(() => document.querySelector('[aria-selected="true"][data-table-cell-id="Sheet1!B3"]') !== null);
    const seen = (await s.notices()).length;
    await press("c");
    const refusal = await s.waitFor(20_000, async () =>
      (await s.notices()).slice(seen).find((notice: string) => notice.startsWith("stdio.xlsx.clipboard.array-partial|")));
    assert.ok(refusal, "Copying only an array follower must be refused");
    assert.equal(await page.evaluate(() => navigator.clipboard.readText()), "No array copied yet");
    await pick("B2").click();
    await pick("B4").click({ modifiers: ["Shift"] });
    for (const row of [2, 3, 4]) await page.waitForFunction(row =>
      document.querySelector(`[aria-selected="true"][data-table-cell-id="Sheet1!B${row}"]`) !== null, row);
    await press("c");
    const copied = await s.waitFor(20_000, () => page.evaluate(async () =>
      (await navigator.clipboard.readText()).replaceAll("\r\n", "\n") === "2\n4\n6"));
    assert.ok(copied, "The complete source selection must publish the expected clipboard text");
    await showRow(6);
    await pick("B6").click();
    await page.waitForFunction(() => document.querySelector('[aria-selected="true"][data-table-cell-id="Sheet1!B6"]') !== null);
    await press("v");
    for (const [row, value] of [[7, "10"], [8, "12"]] as const) await waitForCell(`B${row}`, value);
  } else if (createArray) {
    await submitArray(expected);
    await waitForCell(label, expected);
    const seen = (await s.notices()).length;
    await submitArray("=A2:A4*13");
    const notice = await s.waitFor(120_000, async () =>
      (await s.notices()).slice(seen).find((notice: string) => notice.startsWith("stdio.xlsx.array-create-unavailable|"))
    );
    assert.ok(notice, "Creating a second array over the same range must be refused");
  } else {
    await cell.fill(expected);
    await cell.press("Enter");
  }
  await waitForCell(label, expected);
  await checkDependent();
  if (sharedUndoPath) {
    assert.ok(sharedClearedPath, "The cleared workbook needs its own capture");
    const historyKey = async (redo = false) => {
      await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
      await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+${redo ? "Shift+" : ""}z`);
    };
    cellPhase = "undo shared formula clear before save";
    await historyKey();
    await waitForCell(label, initial);
    await checkDependent();
    cellPhase = "redo shared formula clear before save";
    await historyKey(true);
    await waitForCell(label, expected);
    await checkDependent();
    const cleared = await s.download(() => s.clickAction("saveArtifactFile"), sharedClearedPath);
    assert.ok(cleared.ok);
    cellPhase = "undo shared formula clear after save";
    await historyKey();
    await waitForCell(label, initial);
    await checkDependent();
    const restored = await s.download(() => s.clickAction("saveArtifactFile"), sharedUndoPath);
    assert.ok(restored.ok);
    cellPhase = "redo shared formula clear after save";
    await historyKey(true);
    await waitForCell(label, expected);
    await checkDependent();
  }
  const saved = await s.download(() => s.clickAction("saveArtifactFile"), path);
  console.log("saved", JSON.stringify(saved));
  assert.ok(saved.ok);
  cellPhase = "unsaved sentinel";
  await cell.fill(sentinel);
  await cell.press("Enter");
  await waitForCell(label, sentinel);
  cellPhase = "reopened workbook";
  await open(path);

  await waitForCell(label, expected);
  if (pasteArray) {
    await waitForCell("B2 array formula B2:B4", initial);
    await waitForCell("B7", "10");
    await waitForCell("B8", "12");
  }
  await checkDependent();
  assert.ok(coreUrls.size, "Chromium must fetch the Office core during the journey");
  for (const url of coreUrls) {
    assert.equal(new URL(url).origin, replayUrl.origin, "The Office core must come from the replay host");
    const response = await fetch(url, { cache: "no-store", redirect: "error" });
    assert.equal(response.status, 200, "The replay host must return the complete Office core");
    assert.ok(response.body);
    const hash = createHash("sha256");
    for await (const chunk of response.body) hash.update(chunk);
    const digest = hash.digest("hex");
    console.log("served-office", url, digest);
    assert.equal(digest, coreSha);
  }
  const expectedRefusals: RegExp[] = [];
  if (guardedCell) expectedRefusals.push(/^warning: input #\d+ set-cell refused: dispatch-failed \(user window=framework\.window\.table\) — stdio\.xlsx\.array-partial$/);
  if (createArray) expectedRefusals.push(/^warning: input #\d+ create-array-formula refused: dispatch-failed \(user window=framework\.window\.table\) — stdio\.xlsx\.array-create-unavailable$/);
  if (pasteArray) expectedRefusals.push(/^warning: input #\d+ copy refused: dispatch-failed \(user window=framework\.window\.table\) — stdio\.xlsx\.clipboard\.array-partial$/);
  const unexpectedFaults = s.faults.filter((fault: string) => {
    const index = expectedRefusals.findIndex(pattern => pattern.test(fault));
    if (index === -1) return true;
    expectedRefusals.splice(index, 1);
    return false;
  });
  assert.deepEqual(unexpectedFaults, []);

  console.log(`PASS ${conformance} open edit save reopen`);
} catch (error) {
  const notices = await s.notices().catch(() => undefined);
  console.log("notices", JSON.stringify(notices), "faults", JSON.stringify(s.faults));
  await s.shot(`${basename(path, ".xlsx")}-failure`);
  await s.browser.close().catch(() => undefined);
  throw error;
}
await s.browser.close();
