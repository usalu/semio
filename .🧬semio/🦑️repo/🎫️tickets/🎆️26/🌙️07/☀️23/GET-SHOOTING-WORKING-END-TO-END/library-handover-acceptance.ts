import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { type Page } from "playwright";

const [url] = process.argv.slice(2);
assert(url && new URL(url).hostname === "127.0.0.1", "Pass a loopback Pages URL");

const state = "[data-semio-save-state]";
const saveDeadline = { timeout: 120000 };
const takeOver = "Edit here (take over from the other tab)";

async function exportDrawing(page: Page) {
  await page.getByRole("menuitem", { name: "File", exact: true }).click();
  const action = page.getByRole("menuitem", { name: "Export Active Shot", exact: true });
  await action.waitFor({ timeout: 30000 });
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await action.click();
  const stream = await (await pending).createReadStream();
  assert(stream, "Drawing has no readable bytes");
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const result = Buffer.concat(chunks).toString("utf8");
  assert.match(result, /<svg\b/u);
  return result;
}

async function saved(page: Page, step: string, timeout = saveDeadline.timeout) {
  try {
    await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout });
  } catch (error) {
    const status = await page.locator(state).evaluateAll(rows => rows.map(row => ({ state: row.getAttribute("data-semio-save-state"), text: row.textContent })));
    throw new Error(`${step} did not reach saved state: ${JSON.stringify(status)}`, { cause: error });
  }
  console.log(step);
}

async function documentId(page: Page) {
  const id = await page.evaluate(() => localStorage.getItem("semio-local-documents:last"));
  assert(id, "Current document has no browser-library identity");
  return id;
}

async function storedHead(page: Page, id: string) {
  return page.evaluate(async key => {
    const name = "semio-local-documents";
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open(name);
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
      request.onupgradeneeded = () => request.transaction?.abort();
    });
    try {
      const tx = database.transaction(["heads", "meta", "catalogue"], "readonly");
      const read = <T>(request: IDBRequest<T>) => new Promise<T>((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const [head, epoch, entries, locks] = await Promise.all([
        read(tx.objectStore("heads").get([key])),
        read(tx.objectStore("meta").get(["epoch", key])),
        read(tx.objectStore("catalogue").getAll()),
        navigator.locks.query(),
      ]);
      return { revision: head?.revision ?? null, epoch: epoch ?? null, held: locks.held?.filter(lock => lock.name === `${name}:${key}`).length ?? 0,
        entries: entries.map(({ id, name, origin, deleted }) => ({ id, name, origin, deleted })) };
    } finally { database.close(); }
  }, id);
}

async function traceBaselineWriter(page: Page, tab: string) {
  const asset = process.env.SEMIO_HANDOVER_TRACE_ASSET;
  if (!asset) return;
  const source = await Bun.file(asset).text();
  const client = await page.context().newCDPSession(page);
  await client.send("Debugger.enable");
  await client.send("Debugger.setAsyncCallStackDepth", { maxDepth: 10 });
  const phaseById = new Map<string, string>();
  client.on("Debugger.paused", event => {
    const phases = event.hitBreakpoints?.map(id => phaseById.get(id));
    const frames = event.callFrames.slice(0, 8).map(frame => [frame.functionName, frame.location.lineNumber + 1, frame.location.columnNumber === undefined ? null : frame.location.columnNumber + 1]);
    const asyncFrames = event.asyncStackTrace?.callFrames.slice(0, 6).map(frame => [frame.functionName, frame.lineNumber + 1, frame.columnNumber + 1]);
    console.log(JSON.stringify({ tab, phases, frames, asyncFrames }));
    void client.send("Debugger.resume").catch(() => undefined);
  });
  const targets = [
    { phase: "release", text: "h=m=>{const g=s.get(m);s.delete(m),g?.free()}", start: "s.delete(m)" },
    { phase: "lost", text: "s.get(m)===w&&(s.delete(m),i.lost(m))", start: "s.delete(m)" },
    { phase: "registry-release", text: 'const{key:s,epoch:a}=o;await r(s,async()=>{if(e.get(s)?.binding!==o)return;', start: "await r(s" },
  ];
  for (const { phase, text, start } of targets) {
    const index = source.indexOf(text);
    assert(index >= 0, `Cannot find the installed writer's ${phase} path`);
    const position = index + text.indexOf(start);
    const lines = source.slice(0, position).split("\n");
    const result = await client.send("Debugger.setBreakpointByUrl", {
      urlRegex: "/assets/chunk-Bifmq_We[.]js$", lineNumber: lines.length - 1, columnNumber: lines.at(-1)!.length,
    });
    phaseById.set(result.breakpointId, phase);
  }
}

const browser = await launchBrowserV1({
  headless: true, executablePath: process.env.CHROME_PATH, args: ["--enable-unsafe-swiftshader"],
});

try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  const first = await context.newPage();
  await traceBaselineWriter(first, "first");
  assert((await first.goto(url, { waitUntil: "domcontentloaded" }))?.ok());
  await first.locator(".semio-icon-render-host img").first().waitFor(saveDeadline);
  await saved(first, "The first tab saved its drawing");
  const id = await documentId(first);
  const beforeHead = await storedHead(first, id);
  console.log(JSON.stringify({ initialLibrary: beforeHead.entries }));
  const before = await exportDrawing(first);
  const second = await context.newPage();
  await traceBaselineWriter(second, "second");
  assert((await second.goto(url, { waitUntil: "domcontentloaded" }))?.ok());
  const follower = second.locator('[data-semio-save-state="browser-follower"]');
  await follower.waitFor(saveDeadline);
  assert.equal(await documentId(second), id);
  console.log(JSON.stringify({ followerLibrary: (await storedHead(second, id)).entries }));
  await follower.getByRole("button", { name: takeOver, exact: true }).click();
  await second.locator(':is([data-semio-save-state="saved"], [data-semio-save-state="saving"])').waitFor(saveDeadline);
  console.log("The second tab left follower mode");
  const takeoverHead = await storedHead(second, id);
  const image = second.locator(".semio-icon-render-host img").first();
  const original = await image.getAttribute("src");
  const chooser = second.waitForEvent("filechooser");
  await second.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+i`);
  await (await chooser).setFiles({
    name: "handover.obj", mimeType: "text/plain",
    buffer: Buffer.from("o Handover\nv 0 0 0\nv 3 0 0\nv 1 2 0\nv 0 0 2\nf 1 2 3\nf 1 4 2\nf 2 4 3\nf 3 4 1\n"),
  });
  await second.waitForFunction(previous => {
    const preview = document.querySelector<HTMLImageElement>(".semio-icon-render-host img");
    return preview?.complete && preview.naturalWidth > 0 && preview.src !== previous;
  }, original, { timeout: 30000 });
  const changed = await exportDrawing(second);
  assert.notEqual(changed, before, "The new model exported the original drawing");
  const savePending = saved(second, "The second tab saved its imported model", 30000).then(() => null, (error: Error) => error.message);
  const oldOwnershipPending = first.locator(':is([data-semio-save-state="browser-follower"], [data-semio-save-state="lost"])')
    .waitFor({ timeout: 30000 }).then(() => null, async () => {
      const current = await first.locator(state).evaluateAll(rows => rows.map(row => ({ state: row.getAttribute("data-semio-save-state"), text: row.textContent })));
      return `The first tab did not announce loss of writer ownership: ${JSON.stringify(current)}`;
    });
  const [saveError, oldOwnershipError] = await Promise.all([savePending, oldOwnershipPending]);
  const editedHead = await storedHead(second, id);
  console.log(JSON.stringify({ takeoverLibrary: takeoverHead.entries, editedLibrary: editedHead.entries }));
  await first.close();
  second.once("dialog", dialog => { void dialog.accept(); });
  assert((await second.reload({ waitUntil: "domcontentloaded" }))?.ok());
  await second.locator(".semio-icon-render-host img").first().waitFor(saveDeadline);
  assert.equal(await documentId(second), id);
  const reopened = await exportDrawing(second);
  const reopenedEditedDrawing = reopened === changed;
  console.log(JSON.stringify({ reopenedEditedDrawing, saveError, oldOwnershipError, beforeHead, takeoverHead, editedHead }));
  assert(reopenedEditedDrawing, "The edited drawing changed or went missing after reopen");
  assert.equal(saveError, null);
  assert.equal(oldOwnershipError, null);
  assert.equal(beforeHead.held, 1);
  assert.equal(takeoverHead.held, 1);
  assert.equal(editedHead.held, 1);
  assert(takeoverHead.epoch > beforeHead.epoch && editedHead.epoch === takeoverHead.epoch, "The writer epoch changed outside the handover");
  assert(takeoverHead.revision === beforeHead.revision && editedHead.revision > takeoverHead.revision, "Only the import should advance the saved revision");
  assert.deepEqual(takeoverHead.entries.filter(row => !row.deleted).map(row => row.id), [id], "A clean handover must not create a recovered copy");
  await saved(second, "The edited drawing reopened after reload");
  console.log(JSON.stringify({ reopenedLibrary: (await storedHead(second, id)).entries }));
  await second.getByRole("menuitem", { name: "File", exact: true }).click();
  await second.getByText("Documents in this browser…", { exact: true }).click();
  const library = second.locator("[data-semio-document-library]");
  await library.waitFor(saveDeadline);
  assert.deepEqual(await library.locator("[data-semio-document-id]").evaluateAll(rows => rows.map(row => row.getAttribute("data-semio-document-id"))), [id]);
  console.log(JSON.stringify({ handover: true, savedAndReopened: true, svgBytes: Buffer.byteLength(reopened), libraryDocuments: 1 }));
} finally {
  await browser.close();
}
