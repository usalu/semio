import type { Browser } from "playwright";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { python } from "./command-python.ts";
import { clickUncovered, consoleVerdict, out, reload, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

type Pane = Awaited<ReturnType<typeof session>>;
type Language = "en" | "de";

/** 🪟️ Shows a window through its exact instance or its uniquely identified display template. */
export async function windowPanel(pane: Pane, kind: string, name: string) {
  const instances = () => pane.page.locator('[data-slot="mode-dock-tab"][data-window-id]').evaluateAll((nodes, kind) => nodes.map(node => node.getAttribute("data-window-id") ?? "").filter(id => id === kind || (id.startsWith(kind + "-") && /^\d+$/.test(id.slice(kind.length + 1)))), kind);
  let id = (await instances())[0];
  if (!id) {
    await pane.page.getByRole("button", { name: /^(Display|Anzeige)$/u }).first().click();
    await pane.page.waitForTimeout(1000);
    if (await pane.page.getByRole("treeitem", { name, exact: true }).count() === 0) await clickUncovered(pane.page, '[id="framework.display.windows"]');
    const node = pane.page.getByRole("treeitem", { name, exact: true }).first();
    if (await node.getAttribute("aria-expanded").catch(() => null) === "false") await node.click();
    const candidates = pane.page.locator('[role="treeitem"][data-drag-mime="application/x-compose-window-template"][data-drag-payload]');
    const matches = [];
    for (let i = 0; i < await candidates.count(); i++) {
      const candidate = candidates.nth(i), payload = await candidate.getAttribute("data-drag-payload");
      if (payload && JSON.parse(payload).windowKindId === kind) matches.push(candidate);
    }
    if (matches.length !== 1) throw new Error(kind + " template count " + matches.length);
    const grip = matches[0]!.locator('[data-slot="drag-handle"][data-drag-role="transfer"]').first();
    await grip.waitFor({ state: "visible", timeout: 12_000 });
    const source = await grip.boundingBox(), target = await pane.page.locator(".semio-canvas-2d-host canvas").first().boundingBox();
    if (!source || !target) throw new Error(kind + " template or canvas has no bounds");
    await pane.page.mouse.move(source.x + source.width / 2, source.y + source.height / 2);
    await pane.page.mouse.down();
    try { await pane.page.mouse.move(target.x + target.width / 2, target.y + target.height / 2, { steps: 24 }); }
    finally { await pane.page.mouse.up(); }
    await pane.page.waitForFunction(kind => [...document.querySelectorAll('[data-slot="mode-dock-tab"][data-window-id]')].some(node => { const id = node.getAttribute("data-window-id") ?? ""; return id === kind || (id.startsWith(kind + "-") && /^\d+$/.test(id.slice(kind.length + 1))); }), kind, { timeout: 15_000 });
    id = (await instances())[0];
  }
  if (!id) throw new Error(kind + " window was not created");
  await pane.showTab(id);
  const body = pane.page.locator('[id="' + id + '"]').first();
  await body.waitFor({ state: "visible", timeout: 15_000 });
  return body;
}

/** 📎️ Shows the actual attachment window. */
export function panel(pane: Pane, language: Language) {
  return windowPanel(pane, "pdf.attachments", language === "en" ? "Attachments" : "Anhänge");
}

/** 📥️ Finds the indexed row by its visible filename before using its indexed action. */
export async function rowIndex(pane: Pane, name: string) {
  const matches: number[] = [];
  for (let i = 0; i < 10; i++) {
    const key = "pdf-attachment-" + i;
    const row = pane.page.locator('[data-ui-node-key="' + key + '"], [id$="/' + key + '"]').first();
    if (await row.count() && (await row.textContent() ?? "").includes(name)) matches.push(i);
  }
  if (matches.length !== 1) throw new Error("expected one attachment row for " + name + ", found " + matches.length);
  return matches[0]!;
}

async function run(browser: Browser, language: Language) {
  const folder = join(out, "attachments-" + language), script = join(import.meta.dir, "attachment-neutral.py");
  const proof = async (path:string) => { const bytes=await readFile(path);return {bytes:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex")}; };
  const invoke = (...args: string[]) => { const result = Bun.spawnSync([...python, script, ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: result.exitCode === 0, output: (result.stdout.toString() + result.stderr.toString()).slice(-1800) }; };
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "attachment-draft-" + language);
  const evidence = { phase: "fixture", source: false, inspected: false, download: false, added: false, removed: false, reloaded: false, priorChanged: false, reopened: false, reopenedDownload: false, reopenNotice: "", artifacts: {} as Record<string,{bytes:number;sha256:string}>, details: [] as string[], error: "" };
  try {
    const source = invoke("fixture", folder); evidence.source = source.ok; evidence.details.push(source.output);
    if (!source.ok) throw new Error("source fixture failed");
    evidence.phase = "open";
    const opened = await pane.open(join(folder, "attachment-source.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("source document was not opened: " + opened.notice);
    let body = await panel(pane, language);
    await body.getByText("original.bin", { exact: false }).first().waitFor({ state: "visible", timeout: 30_000 });
    const original = await rowIndex(pane, "original.bin");
    evidence.inspected = true;
    evidence.phase = "download";
    const downloadButton = await uiControl(pane.page, "pdf-attachment-" + original + "-download");
    const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), downloadButton.click()]);
    const path = join(out, language + "-original.bin");
    await download.saveAs(path);
    const downloaded = invoke("download", folder, "original.bin", path);
    evidence.download = download.suggestedFilename() === "original.bin" && downloaded.ok;
    evidence.details.push(downloaded.output);
    if (!evidence.download) throw new Error("download filename or bytes differ");
    evidence.phase = "add";
    const add = await uiControl(pane.page, "pdf-attachments-add");
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), add.click()]);
    await chooser.setFiles(join(folder, "added.bin"));
    await body.getByText("added.bin", { exact: false }).first().waitFor({ state: "visible", timeout: 60_000 });
    const addedSave = await pane.save(language + "-attachments-added.pdf", 180_000);
    const added = invoke("check", folder, addedSave.path, "added");
    evidence.added = addedSave.bytes.byteLength > 0 && added.ok; evidence.details.push(added.output);
    if (!evidence.added) throw new Error("added attachment failed both-reader check");
    evidence.phase = "remove";
    await panel(pane, language);
    const currentOriginal = await rowIndex(pane, "original.bin");
    await (await uiControl(pane.page, "pdf-attachment-" + currentOriginal + "-remove")).click();
    await body.getByText("original.bin", { exact: false }).first().waitFor({ state: "hidden", timeout: 60_000 });
    const removedSave = await pane.save(language + "-attachments-removed.pdf", 180_000);
    const removed = invoke("check", folder, removedSave.path, "removed");
    evidence.removed = removedSave.bytes.byteLength > 0 && removed.ok; evidence.details.push(removed.output);
    if (!evidence.removed) throw new Error("removed attachment failed both-reader check");
    evidence.phase = "reload";
    await reload(pane.page);
    body = await panel(pane, language);
    await body.getByText("added.bin", { exact: false }).first().waitFor({ state: "visible", timeout: 60_000 });
    evidence.reloaded = await body.getByText("original.bin", { exact: false }).count() === 0;
    if (!evidence.reloaded) throw new Error("removed attachment reappeared after reload");
    const reloadSave = await pane.save(language + "-attachments-reloaded.pdf", 180_000);
    const restored = invoke("check", folder, reloadSave.path, "removed");
    evidence.details.push(restored.output);
    if (!reloadSave.bytes.byteLength || !restored.ok) throw new Error("reloaded document failed both-reader check");
    evidence.phase = "distinguish-reopened-export";
    const priorAdded = await rowIndex(pane, "added.bin");
    await (await uiControl(pane.page, "pdf-attachment-" + priorAdded + "-remove")).click();
    await body.getByText("added.bin", { exact: false }).first().waitFor({ state: "hidden", timeout: 60_000 });
    evidence.priorChanged = true;
    evidence.phase = "reopen-export";
    const reopened = await pane.open(reloadSave.path);
    evidence.reopenNotice = reopened.notice;
    if (!reopened.notice.startsWith("shell.documentTransfer.file-opened|")) throw Error("exported document was not reopened: " + reopened.notice);
    body = await panel(pane, language);
    await body.getByText("added.bin", { exact: false }).first().waitFor({ state: "visible", timeout: 60_000 });
    if (await body.getByText("original.bin", { exact: false }).count() !== 0) throw Error("removed attachment returned in reopened export");
    evidence.reopened = true;
    const addedRow = await rowIndex(pane, "added.bin"), addedDownload = await uiControl(pane.page, "pdf-attachment-" + addedRow + "-download");
    const [downloadAgain] = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), addedDownload.click()]);
    const reopenedPath = join(out, language + "-reopened-added.bin");
    await downloadAgain.saveAs(reopenedPath);
    const checkedAgain = invoke("download", folder, "added.bin", reopenedPath);
    evidence.reopenedDownload = downloadAgain.suggestedFilename() === "added.bin" && checkedAgain.ok;
    evidence.details.push(checkedAgain.output);
    if (!evidence.reopenedDownload) throw Error("reopened attachment filename or bytes differ");
    const paths = {source:join(folder,"attachment-source.pdf"),original:join(folder,"original.bin"),added:join(folder,"added.bin"),
      initialDownload:path,addedSave:addedSave.path,removedSave:removedSave.path,reloadSave:reloadSave.path,reopenedDownload:reopenedPath};
    for (const [name,file] of Object.entries(paths)) evidence.artifacts[name] = await proof(file);
    evidence.phase = "complete";
  } catch (error) { evidence.error = String(error).slice(0, 1000); }
  finally {
    verdicts.push({ step: language + ": attachment panel inspect download add remove and restore", pass: evidence.phase === "complete" && evidence.error === "", evidence });
    try { consoleVerdict(language + " attachment panel", pane); } finally { await pane.context.close(); }
  }
}

if (import.meta.main) await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });
