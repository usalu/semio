import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { type Page } from "playwright";
import { createHash } from "node:crypto";
import { crashShootingWorker, exportDrawing, findShootingWorker, observeShootingWorkersV1 } from "./recovery-browser-support.ts";

const [url] = process.argv.slice(2);
assert(url && new URL(url).hostname === "127.0.0.1", "Pass a loopback Pages URL");
const browser = await launchBrowserV1({
  executablePath: process.env.CHROME_PATH, headless: true, args: ["--enable-unsafe-swiftshader"],
});
const modifier = process.platform === "darwin" ? "Meta" : "Control";
async function exportAssetIds(page: Page) {
  const command = "Export Document as JSON";
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press(`${modifier}+p`);
  const search = page.locator('[role="dialog"] [data-slot="command-input"]').first();
  await search.fill(command, { timeout: 30000 });
  const pending = page.waitForEvent("download", { predicate: download => download.suggestedFilename() === "shooting.snapshot.json", timeout: 30000 });
  await page.getByText(command, { exact: true }).last().click();
  const stream = await (await pending).createReadStream();
  assert(stream, "Snapshot JSON export has no readable bytes");
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const { assets } = JSON.parse(Buffer.concat(chunks).toString("utf8")) as { assets: { id: string }[] };
  return assets.map(asset => asset.id);
}

async function importModel(page: Page, name: string, model: string) {
  const image = page.locator(".semio-icon-render-host img").first();
  const baseline = await image.getAttribute("src");
  const chooser = page.waitForEvent("filechooser");
  await page.keyboard.press(`${modifier}+i`);
  const selected = await chooser;
  const input = selected.element();
  await input.evaluate(node => {
    if (!(node instanceof HTMLInputElement)) throw new Error("Expected a file input");
    node.addEventListener("change", () => {
      const file = node.files?.[0];
      if (file) node.dataset.fixtureSelection = JSON.stringify({ name: file.name, size: file.size });
    }, { once: true });
  });
  const buffer = Buffer.from(model);
  await selected.setFiles({ name, mimeType: "text/plain", buffer });
  const delivered = await input.evaluate(node => {
    if (!(node instanceof HTMLInputElement)) throw new Error("Expected a file input");
    return JSON.parse(node.dataset.fixtureSelection ?? "null");
  });
  assert.deepEqual(delivered, { name, size: buffer.length }, "The browser input must deliver the exact selected model");

  try {
    await page.waitForFunction(previous => {
      const preview = document.querySelector<HTMLImageElement>(".semio-icon-render-host img");
      return preview?.complete && preview.naturalWidth > 0 && preview.src !== previous;
    }, baseline, { timeout: 30000 });
  } catch (error) {
    const state = await page.locator('[data-semio-save-state]').first().getAttribute('data-semio-save-state', { timeout: 1000 }).catch(() => null);
    throw new Error(`The preview did not change after importing ${name} (save state ${state})`, { cause: error });
  }
  await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
}

const diagnostics: string[] = [];
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US", acceptDownloads: true });
  await page.addInitScript(observeShootingWorkersV1);
  page.on("console", event => {
    if (event.type() === "error" || event.type() === "warning") diagnostics.push(event.text());
  });
  page.on("pageerror", error => diagnostics.push(error.message));
  assert((await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
  const image = page.locator(".semio-icon-render-host img").first();
  await image.waitFor({ state: "visible", timeout: 120000 });
  await image.evaluate(element => (element as HTMLImageElement).decode());
  const control = process.env.SEMIO_TEST_RECOVERY_CONTROL === "1";
  const retryBaseline = process.env.SEMIO_TEST_RECOVERY_RETRY_BASELINE === "1";
  assert(!control || !retryBaseline, "The baseline retry diagnostic requires a replacement Worker");
  await importModel(page, "worker-recovery.obj", "o Recovery\nv 0 0 0\nv 3 0 0\nv 1 2 0\nv 0 0 2\nf 1 2 3\nf 1 4 2\nf 2 4 3\nf 3 4 1\n");
  let deletedId: string | undefined;
  if (!control && !retryBaseline) {
    deletedId = (await exportAssetIds(page)).at(-1);
    assert(deletedId, "The first imported model has no asset identity");
    await importModel(page, "worker-recovery-kept.obj", "o Kept\nv 0 0 0\nv 5 0 0\nv 2 3 0\nv 0 0 3\nf 1 2 3\nf 1 4 2\nf 2 4 3\nf 3 4 1\n");
    const row = page.locator(`[role="treeitem"][data-ui-node-key="${deletedId}"]`).first();
    if (!await row.isVisible()) await page.locator('[id="framework.panel.artifact"]').first().click();
    await row.click({ button: "right", timeout: 30000 });
    await page.getByRole("menuitem", { name: "Delete asset", exact: true }).click({ timeout: 30000 });
    await row.waitFor({ state: "detached", timeout: 30000 });
    await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
  }
  const documentId = await page.evaluate(() => localStorage.getItem("semio-local-documents:last"));
  assert(documentId, "The imported drawing has no saved browser identity");
  const before = await exportDrawing(page);
  const savedIds = await exportAssetIds(page);
  assert(savedIds.length > 0, "The saved drawing has no asset identities");
  assert(!deletedId || !savedIds.includes(deletedId), "The deleted model is still in the saved drawing");
  const traceAsset = process.env.SEMIO_WORKER_IMPORT_TRACE_ASSET;
  if (traceAsset) await (await import("./trace-worker-import.ts")).traceInstalledWorkerImport(page, traceAsset);
  let restart = false;
  if (!control) {
    const previousInstance = await image.evaluate(drawing => drawing.closest("[data-surface-session-instance-id]")?.getAttribute("data-surface-session-instance-id"));
    assert(previousInstance, "The visible drawing has no editor instance");
    const notice = page.getByText("The editor was restarted. Your last action was not repeated.", { exact: true });
    const recover = page.locator("[data-semio-browser-recovery]").getByRole("button", { name: "Restart", exact: true });
    const worker = await findShootingWorker(page);
    const choice = Promise.any([
      recover.waitFor({ state: "visible", timeout: 60000 }).then(() => true),
      notice.waitFor({ state: "visible", timeout: 60000 }).then(() => false),
    ]);
    [, restart] = await Promise.all([crashShootingWorker(worker), choice]);
    console.log("The Shooting Worker crashed");
    if (restart) await recover.click();
    await page.waitForFunction(previous => {
      const drawing = document.querySelector<HTMLImageElement>(".semio-icon-render-host img");
      const instance = drawing?.closest("[data-surface-session-instance-id]")?.getAttribute("data-surface-session-instance-id");
      return instance && instance !== previous && drawing?.complete && drawing.naturalWidth > 0
        && !document.querySelector("[data-semio-starting-cover], [data-semio-browser-recovery]");
    }, previousInstance, { timeout: 60000 });
    await image.evaluate(element => (element as HTMLImageElement).decode());
    console.log("The replacement editor rendered its stored document");
  }
  await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
  assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), documentId);
  const after = await exportDrawing(page, "export after worker replacement");
  assert.equal(after, before, "Recovered drawing differs from the saved SVG");
  const editName = "worker-recovery-edit.obj";
  const editModel = "o RecoveryEdit\nv 0 0 0\nv 6 0 0\nv 3 4 0\nv 0 0 5\nf 1 2 3\nf 1 4 2\nf 2 4 3\nf 3 4 1\n";
  const restored = await exportAssetIds(page);
  assert.deepEqual(restored, savedIds, "Recovery changed existing asset identities");
  if (retryBaseline) {
    await assert.rejects(importModel(page, editName, editModel), /The preview did not change after importing/);
    assert.deepEqual(await exportAssetIds(page), restored, "The refused import changed the recovered snapshot");
  }
  await importModel(page, editName, editModel);
  const imported = await exportAssetIds(page);
  assert.equal(imported.length, restored.length + 1);
  assert.deepEqual(imported.slice(0, -1), restored);
  const newId = imported.at(-1)!;
  assert(!restored.includes(newId), "The recovered editor reused an existing asset identity");
  assert.notEqual(newId, deletedId, "The recovered editor reused an asset identity held in undo history");
  if (!control && !retryBaseline) assert.match(newId, /^asset-[0-9a-f]{16}$/u);
  if (retryBaseline) {
    console.log(JSON.stringify({ baselineRetryDiagnostic: true, restoredIds: restored, nextId: newId }));
  }
  assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), documentId);
  const edited = await exportDrawing(page);
  assert.notEqual(edited, after, "Editing the recovered document did not change its drawing");
  assert((await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
  await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
  assert.equal(await page.evaluate(() => localStorage.getItem("semio-local-documents:last")), documentId);
  assert.equal(await exportDrawing(page), edited, "The first edit after recovery did not survive reload");
  assert.deepEqual(await exportAssetIds(page), imported, "The updated asset identities did not survive reload");
  console.log(JSON.stringify({ workerReplaced: !control, usedRestartButton: restart, reopenedSavedDocument: true, sameSvg: true, editedAndPersisted: true, stableAssetIdentities: true,
    checkedDeletedIdentity: deletedId !== undefined, bytes: after.length, sha256: createHash("sha256").update(after).digest("hex") }));
} catch (error) {
  console.error(JSON.stringify({ browserDiagnostics: diagnostics.slice(-16) }));
  throw error;
} finally {
  await browser.close();
}
