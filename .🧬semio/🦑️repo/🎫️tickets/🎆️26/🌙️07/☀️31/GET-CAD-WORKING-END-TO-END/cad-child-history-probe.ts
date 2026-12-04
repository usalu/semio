import { mkdir } from "node:fs/promises";
import { basename, extname, join } from "node:path";
import managedCad from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/📐️cad-managed-browser/🔣️.json" with { type: "json" };
import { assert, boot, cad, names, out, panelNames, runJourneys, session, type Browser, type Page, type Locator } from "./journey-kit.ts";

type ChildBranch = { id: string; position: number[] };

async function switchChildBranch(page: Page, world: Locator, selectedId: string, branch: ChildBranch, language: "en" | "de", eventually: (check: () => Promise<void>, timeout?: number) => Promise<void>) {
  const history = language === "en" ? "History" : "Verlauf";
  await cad(page).openPanel(history);
  const row = page.locator(`[id$=${JSON.stringify(branch.id)}]`);
  await row.waitFor({ state: "visible", timeout: 15_000 });
  await row.click();
  await eventually(async () => {
    const text = await row.innerText();
    const current = language === "en" ? /\bCurrent\b/u : /\bAktuell\b/u;
    assert.ok(current.test(text) || await row.getAttribute("aria-selected") === "true" || ["true", "page"].includes((await row.getAttribute("aria-current")) ?? ""), `alternative is not current: ${text}`);
    const instances = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string; position: number[] }[];
    assert.deepEqual(instances.find(entry => entry.id === selectedId)?.position, branch.position, "the selected child must render this alternative's exact position");
  }, 30_000);
}

export async function runChildHistory(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually } = s;
  const n = names[language], c = cad(page);
  try {
    await boot(s);
    await c.awaitDocumentLoaded();
    await c.openPanel(panelNames[language].artifact);
    const object = c.buildingObject(n.buildingObjects[0]);
    await object.click();
    await eventually(async () => assert.equal(await object.getAttribute("aria-selected"), "true"));
    const world = c.window(n.windows[1]).locator("[data-instances-json]").first();
    let selectedId = "";
    let mutationId = "";
    let originalBranch: ChildBranch | undefined;
    let editedBranch: ChildBranch | undefined;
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
      const history = page.getByRole("button", { name: language === "en" ? "History" : "Verlauf", exact: true }).or(page.getByRole("tab", { name: language === "en" ? "History" : "Verlauf", exact: true })).first();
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
      const entry = page.getByRole("treeitem").filter({ hasText: language === "en" ? /Drag 1 element by/ : /1 Element um .* ziehen/ }).first();
      await entry.click({ timeout: 5000 });
      await page.waitForTimeout(1000);
      const mutations = page.locator('[id*="framework.history.mutation."]');
      const rows = await mutations.evaluateAll(elements => elements.map(e => ({ id: e.id, text: (e.textContent ?? "").trim(), html: e.outerHTML.slice(0, 2500) })));
      console.log("[child-history-mutations]", JSON.stringify(rows));
      assert.ok(rows.length, "no mutation row appeared after expanding the actual move");
      mutationId = (await mutations.first().getAttribute("id")) ?? "";
      assert.ok(mutationId, "the moved child mutation must have an identity");
      await mutations.first().click({ timeout: 5000 });
      await page.locator('[id$="framework.history.editor.input.offset.0"]').waitFor({ state: "visible", timeout: 15_000 });
      const editor = await page.evaluate(() => Array.from(document.querySelectorAll('[id*="framework.history.editor"],input,textarea,[role=dialog]'), e => ({ tag: e.tagName, id: e.id, role: e.getAttribute("role"), type: e.getAttribute("type"), value: e instanceof HTMLInputElement ? e.value : null, text: (e.textContent ?? "").trim().slice(0, 300), html: e.outerHTML.slice(0, 1000) })).filter(x => x.id.includes("history") || x.role === "dialog"));
      console.log("[child-history-editor]", JSON.stringify(editor));
      assert.ok(editor.some(e => e.id.includes("framework.history.editor")), "activating the child mutation did not expose a history editor");
      return { rows, editor };
    });
    let overwriteVerified = false;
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
      await dialog.getByRole("button", { name: language === "en" ? "Overwrite" : "Überschreiben", exact: true }).click({ timeout: 5000 });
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
        const evidence = { selectedId, world: await world.getAttribute("data-instances-json").catch(() => null), guest: await world.getAttribute("data-guest-selection-json").catch(() => null), history: await page.locator('[id*="framework.history.timeTravel"]').allTextContents().catch(() => []), faults: s.faults };
        console.log("[child-history-overwrite-witness]", JSON.stringify(evidence));
      }
    });
    await step("create and switch the child history alternative", async () => {
      assert.ok(overwriteVerified && mutationId, "the alternative requires the completed overwrite and its mutation identity");
      const originalInstances = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string; position: number[] }[];
      const originalPosition = originalInstances.find(item => item.id === selectedId)?.position;
      assert.equal(originalPosition?.length, 3);
      assert.equal(originalPosition?.[0], 1.5);
      await c.openPanel(language === "en" ? "History" : "Verlauf");
      const entry = page.getByRole("treeitem").filter({ hasText: language === "en" ? /Drag 1 element by/ : /1 Element um .* ziehen/ }).first();
      if (await entry.getAttribute("aria-expanded") !== "true") await entry.click({ timeout: 5000 });
      const mutation = page.locator(`[id=${JSON.stringify(mutationId)}]`);
      await mutation.click({ timeout: 5000 });
      const x = page.locator('input[id$="framework.history.editor.input.offset.0"]');
      await x.waitFor({ state: "visible", timeout: 15_000 });
      await x.fill("2.5");
      await x.press("Tab");
      const accept = page.locator('[role=treeitem][id$="framework.history.editor.accept.row"]');
      await eventually(async () => assert.equal(await accept.isEnabled(), true), 10_000);
      await accept.click();
      const finalize = page.locator('[id$="framework.history.timeTravel.finalize.row"]');
      await finalize.waitFor({ state: "visible", timeout: 15_000 });
      await eventually(async () => assert.equal(await finalize.isEnabled(), true), 30_000);
      await finalize.click();
      const dialog = page.getByRole("dialog");
      const name = "CAD Child Alternative";
      await dialog.locator('input[id="name"]').fill(name);
      await dialog.locator('[id="ui.dialog.submit"]').click();
      await dialog.waitFor({ state: "hidden", timeout: 20_000 });
      await eventually(async () => assert.equal(await page.locator('[id$="framework.history.timeTravel.status"]').count(), 0), 30_000);
      const rows = page.locator('[role="treeitem"][id*="framework.history.alternative."]');
      const main = rows.filter({ has: page.getByText(language === "en" ? "Main line" : "Hauptlinie", { exact: true }) });
      const alternative = rows.filter({ has: page.getByText(name, { exact: true }) });
      await eventually(async () => { assert.equal(await main.count(), 1); assert.equal(await alternative.count(), 1); }, 30_000);
      const mainDomId = await main.getAttribute("id"), alternativeDomId = await alternative.getAttribute("id");
      const key = "framework.history.alternative.";
      assert.ok(mainDomId?.includes(key) && alternativeDomId?.includes(key), "both alternatives must expose their authored identities");
      const mainId = mainDomId.slice(mainDomId.indexOf(key)), alternativeId = alternativeDomId.slice(alternativeDomId.indexOf(key));
      assert.notEqual(mainId, alternativeId, "the two actual alternative IDs must differ");
      let alternativePosition: number[] | undefined;
      await eventually(async () => {
        const instances = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string; position: number[] }[];
        alternativePosition = instances.find(item => item.id === selectedId)?.position;
        assert.equal(alternativePosition?.[0], 2.5, "the new alternative must project the new child edit");
        assert.equal(alternativePosition?.length, 3);
      }, 30_000);
      const current = language === "en" ? /\bCurrent\b/u : /\bAktuell\b/u;
      await eventually(async () => assert.match(await alternative.innerText(), current), 15_000);
      editedBranch = { id: alternativeId, position: alternativePosition! };
      originalBranch = { id: mainId, position: originalPosition! };
      await switchChildBranch(page, world, selectedId, originalBranch, language, eventually);
      await switchChildBranch(page, world, selectedId, editedBranch, language, eventually);
      await switchChildBranch(page, world, selectedId, originalBranch, language, eventually);
      return { selectedId, originalBranch, editedBranch };
    });
    await step("export and reopen the overwritten child archive", async () => {
      assert.ok(overwriteVerified && originalBranch && editedBranch, "archive reopen requires both verified child alternatives");
      await c.openPanel(panelNames[language].artifact);
      const savedCount = await c.stableCount(1000);
      const beforeIds = JSON.parse((await world.getAttribute("data-instances-json")) ?? "[]") as { id: string; position: number[] }[];
      const savedTranslation = beforeIds.find(entry => entry.id === selectedId)?.position;
      assert.equal(savedTranslation?.length, 3, "the edited Building instance must have three coordinates");
      assert.equal(savedTranslation?.[0], 1.5, "the edited Building instance must render the overwritten X coordinate");
      const download = page.waitForEvent("download", { timeout: 30_000 });
      await c.palette(n.exportDocument, "editor.exportArtifactDocument");
      const file = await download;
      const directory = join(out, "child-history-archive");
      await mkdir(directory, { recursive: true });
      const archive = join(directory, `overwritten-${language}${extname(file.suggestedFilename())}`);
      await file.saveAs(archive);
      if (process.env.CAD_CHILD_CAPTURE_POST_HISTORY_ADD === "1") {
        const snapshot = async () => ({
          tree: await c.treeCount(),
          panes: await Promise.all(n.windows.map(async name => ({ name, instances: JSON.parse((await c.window(name).locator("[data-instances-json]").first().getAttribute("data-instances-json").catch(() => null)) ?? "[]") }))),
          faults: [...s.faults],
        });
        const beforeAdd = await snapshot();
        let activeRow: unknown = null;
        let diagnosticError: string | null = null;
        try {
          await page.keyboard.press("Escape");
          await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
          await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
          const input = page.locator("[role=dialog] [data-slot=command-input]").first();
          await input.waitFor({ state: "visible", timeout: 15_000 });
          await input.fill(n.addObject);
          const row = page.getByRole("option").filter({ hasText: new RegExp(`^\\s*${n.addObject}(?![a-z])`, "u") }).first();
          await row.waitFor({ state: "visible", timeout: 10_000 });
          await page.waitForTimeout(400);
          for (let i = 0; i < 12; i++) {
            const active = page.locator("[role=option][aria-selected=true]").first();
            if (await active.evaluate((element, expected) => element === expected, await row.elementHandle())) break;
            await page.keyboard.press("ArrowDown");
          }
          activeRow = await page.locator("[role=option][aria-selected=true]").first().evaluate(element => ({ id: element.getAttribute("data-command-item-id"), text: element.textContent, html: element.outerHTML.slice(0, 1500) }));
          await page.keyboard.press("Enter");
          await page.waitForTimeout(20_000);
        } catch (error) { diagnosticError = String(error); }
        const afterAdd = await snapshot();
        console.log("[post-history-add-diagnostic]", JSON.stringify({ activeRow, before: beforeAdd, after: afterAdd, error: diagnosticError }));
      }
      await object.click();
      await c.openPanel(panelNames[language].inspection);
      const savedPosition = await c.selectedPosition(n.position);
      assert.match(savedPosition, /1[.,]5(?:0+)?[, ]/);
      await s.context.close();
      const fresh = await session(browser, language);
      const freshPage = fresh.page, freshCad = cad(freshPage);
      try {
        await boot(fresh);
        await freshCad.awaitDocumentLoaded();
        await freshCad.openPanel(panelNames[language].artifact);
        const freshWorld = freshCad.window(n.windows[1]).locator("[data-instances-json]").first();
        const freshObject = freshCad.buildingObject(n.buildingObjects[0]);
        await freshObject.click();
        await fresh.eventually(async () => {
          const selection = JSON.parse((await freshWorld.getAttribute("data-guest-selection-json")) ?? "{}") as { selectedIds?: string[] };
          assert.deepEqual(selection.selectedIds, [selectedId], "fresh baseline must select the same Building object");
        });
        await freshCad.openPanel(panelNames[language].inspection);
        const baselinePosition = await freshCad.selectedPosition(n.position);
        assert.notEqual(baselinePosition, savedPosition, "fresh baseline must differ from the exported child edit");
        const baselineCount = await freshCad.treeCount();
        const notices = managedCad.languages.find(row => row.language === language);
        assert.ok(notices, `missing archive import notice for ${language}`);
        const importNotice = notices.opened.replace("{file}", basename(archive));
        const opened = freshPage.getByText(importNotice, { exact: true }).waitFor({ state: "visible", timeout: 120_000 });
        void opened.catch(() => {});
        const chooser = freshPage.waitForEvent("filechooser", { timeout: 20_000 });
        await freshCad.palette(notices.importDocument, "editor.importArtifactDocument");
        await (await chooser).setFiles(archive);
        await opened;
        await freshCad.openPanel(panelNames[language].artifact);
        let afterIds: { id: string; position: number[] }[] = [];
        await fresh.eventually(async () => {
          afterIds = JSON.parse((await freshWorld.getAttribute("data-instances-json")) ?? "[]") as typeof afterIds;
          assert.deepEqual(afterIds.map(entry => entry.id).sort(), beforeIds.map(entry => entry.id).sort(), "reopen must restore the exact Building instance IDs");
          assert.deepEqual(afterIds.find(entry => entry.id === selectedId)?.position, savedTranslation, "reopen must render the exact saved Building translation");
        }, 30_000);
        const selectedIds = async () => (JSON.parse((await freshWorld.getAttribute("data-guest-selection-json")) ?? "{}") as { selectedIds?: string[] }).selectedIds;
        const selection = await selectedIds();
        if (selection?.length !== 1 || selection[0] !== selectedId) await freshObject.click();
        await fresh.eventually(async () => assert.deepEqual(await selectedIds(), [selectedId], "the restored Building identity remains selectable"));
        await freshCad.openPanel(panelNames[language].inspection);
        await fresh.eventually(async () => assert.equal(await freshCad.selectedPosition(n.position), savedPosition), 30_000);
        const reopenedCount = await freshCad.treeCount();
        await switchChildBranch(freshPage, freshWorld, selectedId, originalBranch, language, fresh.eventually);
        await switchChildBranch(freshPage, freshWorld, selectedId, editedBranch, language, fresh.eventually);
        await switchChildBranch(freshPage, freshWorld, selectedId, originalBranch, language, fresh.eventually);
        return { selectedId, beforeIds: beforeIds.map(entry => entry.id).sort(), afterIds: afterIds.map(entry => entry.id).sort(), savedCount, baselineCount, reopenedCount, savedPosition, baselinePosition, savedTranslation, originalBranch, editedBranch, archiveName: file.suggestedFilename(), freshFaults: fresh.faults };
      } finally {
        console.log("[child-history-fresh-context-faults]", JSON.stringify(fresh.faults));
        await fresh.context.close();
      }
    });
  } finally { await s.context.close(); }
}
if (import.meta.main) await runJourneys("cad-child-history-probe", runChildHistory);
