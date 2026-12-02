import { mkdir } from "node:fs/promises";
import { extname, join } from "node:path";
import { assert, boot, cad, names, observeArchiveLoads, out, panelNames, readArchiveLoads, runJourneys, session, type Browser } from "./journey-kit.ts";

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually } = s;
  const n = names[language], c = cad(page);
  try {
    await observeArchiveLoads(page);
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🧰️framework/🔨️modules/🧾️app-channel/🎚️interaction-commands/🟦️.ts"), async route => {
      const response = await route.fetch();
      const source = await response.text();
      if (!response.ok() || !source.includes("export class InteractionCommands")) throw new Error("history command instrumentation source missing");
      await route.fulfill({ response, body: source + `
const childTraceCommand = InteractionCommands.prototype.command;
InteractionCommands.prototype.command = function(bytes, viewState, dispatch) {
  const trace = globalThis.__childHistoryTrace;
  const index = trace?.push({ kind: "command", bytes: Array.from(bytes.slice(0, 256)), windowId: viewState?.windowId ?? null, dispatch }) - 1;
  return childTraceCommand.call(this, bytes, viewState, dispatch).then(frames => {
    if (trace) trace.push({ kind: "reply", index, frames: frames.map(frame => Object.keys(frame)), faults: frames.filter(frame => "Fault" in frame).map(frame => frame.Fault) });
    return frames;
  }, error => { if (trace) trace.push({ kind: "error", index, error: String(error) }); throw error; });
};
` });
    });
    await boot(s);
    await c.awaitDocumentLoaded();
    await c.openPanel(panelNames[language].artifact);
    const object = c.buildingObject(n.buildingObjects[0]);
    await object.click();
    await eventually(async () => assert.equal(await object.getAttribute("aria-selected"), "true"));
    const world = c.window(n.windows[1]).locator("[data-instances-json]").first();
    let selectedId = "";
    await eventually(async () => {
      const selection = JSON.parse((await world.getAttribute("data-guest-selection-json")) ?? "{}") as { selectedIds?: string[] };
      assert.equal(selection.selectedIds?.length, 1);
      selectedId = selection.selectedIds![0]!;
    });
    await c.openPanel(panelNames[language].inspection);
    const before = await c.selectedPosition(n.position);
    await c.activateDislocate(n.windows[1], n);
    await c.dragGumball(n.windows[1]);
    await eventually(async () => assert.notEqual(await c.selectedPosition(n.position), before), 15_000);
    const moved = await c.selectedPosition(n.position);
    await step("discover child history editor", async () => {
      const history = page.getByRole("button", { name: "History", exact: true }).or(page.getByRole("tab", { name: "History", exact: true })).first();
      const count = await history.count();
      if (count) await history.click({ timeout: 5000 });
      await page.waitForTimeout(1200);
      const evidence = await page.evaluate(() => ({
        buttons: Array.from(document.querySelectorAll("button,[role=tab]"), e => ({ text: (e.textContent ?? "").trim().slice(0, 100), id: e.id, label: e.getAttribute("aria-label") })).filter(x => /history|undo|redo|edit/i.test(`${x.text} ${x.id} ${x.label}`)).slice(0, 50),
        history: Array.from(document.querySelectorAll('[id*="framework.history"],[data-element-id*="framework.history"]'), e => ({ tag: e.tagName, id: e.id, role: e.getAttribute("role"), text: (e.textContent ?? "").trim().slice(0, 200), html: e.outerHTML.slice(0, 700) })).slice(0, 60),
        text: document.body.innerText.slice(-7000)
      }));
      console.log("[child-history-discovery]", JSON.stringify({ before, moved, historyButtonCount: count, ...evidence }));
      assert.ok(count && evidence.history.length, "History surface or history entry controls are not discoverable");
      return { before, moved, ...evidence };
    });
    await step("open the moved child mutation", async () => {
      const entry = page.getByRole("treeitem").filter({ hasText: /Drag 1 element by/ }).first();
      await entry.click({ timeout: 5000 });
      await page.waitForTimeout(1000);
      const mutations = page.locator('[id*="framework.history.mutation."]');
      const rows = await mutations.evaluateAll(elements => elements.map(e => ({ id: e.id, text: (e.textContent ?? "").trim(), html: e.outerHTML.slice(0, 2500) })));
      console.log("[child-history-mutations]", JSON.stringify(rows));
      assert.ok(rows.length, "no mutation row appeared after expanding the actual move");
      await mutations.first().click({ timeout: 5000 });
      await page.locator('[id$="framework.history.editor.input.offset.0"]').waitFor({ state: "visible", timeout: 15_000 });
      const editor = await page.evaluate(() => Array.from(document.querySelectorAll('[id*="framework.history.editor"],input,textarea,[role=dialog]'), e => ({ tag: e.tagName, id: e.id, role: e.getAttribute("role"), type: e.getAttribute("type"), value: e instanceof HTMLInputElement ? e.value : null, text: (e.textContent ?? "").trim().slice(0, 300), html: e.outerHTML.slice(0, 1000) })).filter(x => x.id.includes("history") || x.role === "dialog"));
      console.log("[child-history-editor]", JSON.stringify(editor));
      assert.ok(editor.some(e => e.id.includes("framework.history.editor")), "activating the child mutation did not expose a history editor");
      return { rows, editor };
    });
    let overwriteVerified = false;
    await page.evaluate(() => { (window as typeof window & { __childHistoryTrace?: unknown[] }).__childHistoryTrace = []; });
    await step("edit and review the moved child", async () => {
      const x = page.locator('input[id$="framework.history.editor.input.offset.0"]');
      await x.fill("1.5");
      await page.waitForTimeout(1000);
      console.log("[child-history-after-fill]", await page.evaluate(() => ({ text: document.body.innerText.slice(-6000), editor: Array.from(document.querySelectorAll('[id*="framework.history.editor"]'), e => ({id:e.id,text:(e.textContent ?? "").trim().slice(0,200), value:e instanceof HTMLInputElement ? e.value : undefined})), active: document.activeElement?.outerHTML.slice(0,600) })));
      await x.press("Tab").catch(() => undefined);
      await page.waitForTimeout(1000);
      console.log("[child-history-after-blur]", await page.evaluate(() => ({ text: document.body.innerText.slice(-6000), editor: Array.from(document.querySelectorAll('[id*="framework.history.editor"]'), e => ({id:e.id,text:(e.textContent ?? "").trim().slice(0,200), value:e instanceof HTMLInputElement ? e.value : undefined})), active: document.activeElement?.outerHTML.slice(0,600) })));
      const accept = page.locator('[role=treeitem][id$="framework.history.editor.accept.row"]');
      await accept.waitFor({ state: "visible", timeout: 5000 });
      await eventually(async () => assert.equal(await accept.isEnabled(), true, "edited offset must be accepted"), 5000);
      await accept.click();
      await page.waitForTimeout(2500);
      const review = await page.evaluate(() => Array.from(document.querySelectorAll('[id*="framework.history"], [role=dialog]'), e => ({ tag:e.tagName,id:e.id,role:e.getAttribute("role"),text:(e.textContent ?? "").trim().slice(0,200), disabled:e.getAttribute("aria-disabled") })).filter(x => /timeTravel|finalize|review|dialog/i.test(`${x.id} ${x.text} ${x.role}`)));
      console.log("[child-history-review]", JSON.stringify(review));
      const finalize = page.locator('[id$="framework.history.timeTravel.finalize.row"]');
      await finalize.waitFor({ state: "visible", timeout: 15_000 });
      await finalize.click();
      await page.waitForTimeout(1000);
      const dialog = page.getByRole("dialog");
      console.log("[child-history-finalize]", await dialog.allTextContents());
      await dialog.getByRole("button", { name: /Overwrite/i }).click({ timeout: 5000 });
      try {
        await dialog.waitFor({ state: "hidden", timeout: 20_000 });
        await eventually(async () => {
          const status = page.locator('[id$="framework.history.timeTravel.status"]');
          assert.equal(await status.count(), 0, `finalization remains in History: ${await status.allTextContents()}`);
        }, 30_000);
        await c.openPanel(panelNames[language].artifact);
        await object.click();
        await c.openPanel(panelNames[language].inspection);
        await eventually(async () => assert.match(await c.selectedPosition(n.position), /1[.,]5(?:0+)?[, ]/), 30_000);
        overwriteVerified = true;
        return { before, moved, edited: await c.selectedPosition(n.position), review };
      } finally {
        const evidence = { selectedId, world: await world.getAttribute("data-instances-json").catch(() => null), guest: await world.getAttribute("data-guest-selection-json").catch(() => null), history: await page.locator('[id*="framework.history.timeTravel"]').allTextContents().catch(() => []), faults: s.faults, commands: await page.evaluate(() => (window as typeof window & { __childHistoryTrace?: unknown[] }).__childHistoryTrace ?? []) };
        console.log("[child-history-overwrite-witness]", JSON.stringify(evidence));
      }
    });
    await step("export and reopen the overwritten child archive", async () => {
      assert.ok(overwriteVerified, "archive reopen requires a completed, geometry-verified overwrite");
      await c.openPanel(panelNames[language].artifact);
      const savedCount = await c.stableCount(1000);
      const beforeIds = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string }[];
      assert.ok(beforeIds.some(entry => entry.id === selectedId), "the edited object must still belong to the Building scene");
      const download = page.waitForEvent("download", { timeout: 30_000 });
      await c.palette("Export Document", "editor.exportArtifactDocument");
      const file = await download;
      const directory = join(out, "child-history-archive");
      await mkdir(directory, { recursive: true });
      const archive = join(directory, `overwritten-${language}${extname(file.suggestedFilename())}`);
      await file.saveAs(archive);
      await c.palette(n.addObject);
      await eventually(async () => assert.equal(await c.treeCount(), savedCount + 1), 20_000);
      const priorLoads = (await readArchiveLoads(page)).length;
      const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
      await c.palette("Import Document", "editor.importArtifactDocument");
      await (await chooser).setFiles(archive);
      await eventually(async () => {
        const loads = await readArchiveLoads(page);
        assert.ok(loads.length > priorLoads, "the archive must start a fresh load");
        const terminal = loads.at(-1)?.terminal;
        assert.equal(terminal?.state, "ready", "the exact archive load must finish successfully");
        assert.equal(terminal?.completed, terminal?.total);
      }, 120_000);
      await c.openPanel(panelNames[language].artifact);
      await eventually(async () => assert.equal(await c.treeCount(), savedCount), 30_000);
      let afterIds: { id: string }[] = [];
      await eventually(async () => {
        afterIds = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string }[];
        assert.deepEqual(afterIds.map(entry => entry.id).sort(), beforeIds.map(entry => entry.id).sort(), "reopen must restore the exact Building instance IDs");
      }, 30_000);
      await object.click();
      await eventually(async () => {
        const selection = JSON.parse((await world.getAttribute("data-guest-selection-json")) ?? "{}") as { selectedIds?: string[] };
        assert.deepEqual(selection.selectedIds, [selectedId], "the selected object identity survives archive reopen");
      });
      await c.openPanel(panelNames[language].inspection);
      await eventually(async () => assert.match(await c.selectedPosition(n.position), /1[.,]5(?:0+)?[, ]/), 30_000);
      return { selectedId, beforeIds: beforeIds.map(entry => entry.id).sort(), afterIds: afterIds.map(entry => entry.id).sort(), savedCount, reopenedPosition: await c.selectedPosition(n.position), archiveName: file.suggestedFilename() };
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-child-history-probe", journey);
