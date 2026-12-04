import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { verifyBrowserComponent } from "./browser-component-identity.mjs";

const url = new URL(process.argv[2] ?? "http://127.0.0.1:6080/");
const out = fileURLToPath(new URL("./🗑️generated/note-text-archive/", import.meta.url));
const seed = "Welcome to semio note";
const revision = "Verified note update — archive round trip";
const browser = await chromium.launch();
const evidence = { origin: url.origin, stages: [], pageErrors: [], consoleErrors: [], failedRequests: [] };

async function open() {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  page.on("pageerror", error => evidence.pageErrors.push(error.message));
  page.on("console", message => { if (message.type() === "error") evidence.consoleErrors.push(message.text()); });
  page.on("requestfailed", request => evidence.failedRequests.push({ url: request.url(), error: request.failure()?.errorText }));
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 90000 });
  return page;
}

const canvas = page => page.getByRole("tabpanel", { name: "Canvas", exact: true });
const block = page => canvas(page).locator('[data-ink-block-id="text-semio"]');

async function expectText(page, text, step) {
  await block(page).getByText(text, { exact: true }).waitFor({ state: "visible", timeout: 120000 });
  evidence.stages.push(step);
}

async function action(page, name) {
  const model = canvas(page);
  const item = model.getByRole("button", { name, exact: true });
  if (!await item.isVisible()) await model.getByRole("button", { name: /^Actions/ }).first().click({ timeout: 15000 });
  await item.click({ timeout: 20000 });
}

await mkdir(out, { recursive: true });
let original;
let reopened;
try {
  evidence.issuedComponent = await verifyBrowserComponent(url.origin, "note", "🗒️note");
  original = await open();
  await expectText(original, seed, "demo");
  await block(original).dblclick();
  const editing = canvas(original).locator("[data-ink-editor-overlay] [contenteditable=true]");
  await editing.waitFor({ timeout: 15000 });
  await editing.fill(revision);
  await editing.press("Tab");
  await expectText(original, revision, "text committed");
  await action(original, "Undo");
  await expectText(original, seed, "undo");
  await action(original, "Redo");
  await expectText(original, revision, "redo");

  const [download] = await Promise.all([original.waitForEvent("download", { timeout: 90000 }), action(original, "Export Document")]);
  assert.match(download.suggestedFilename(), /\.semio-archive$/u);
  const archive = out + "/note.semio-archive";
  await download.saveAs(archive);
  const bytes = await readFile(archive);
  assert.ok(bytes.length > 0);
  evidence.archive = { bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };

  reopened = await open();
  await expectText(reopened, seed, "independent browser context");
  const [chooser] = await Promise.all([reopened.waitForEvent("filechooser", { timeout: 30000 }), action(reopened, "Import Document…")]);
  await chooser.setFiles(archive);
  await expectText(reopened, revision, "reopened edited text");
  assert.deepEqual(evidence.pageErrors, []);
  const after = await verifyBrowserComponent(url.origin, "note", "🗒️note");
  assert.deepEqual(after, evidence.issuedComponent, "Note publication changed during the browser replay");
  console.log(JSON.stringify(evidence));
} catch (error) {
  evidence.failure = String(error);
  if (reopened || original) await (reopened ?? original).screenshot({ path: out + "/failure.png" }).catch(() => undefined);
  throw error;
} finally {
  await writeFile(out + "/evidence.json", JSON.stringify(evidence, null, 2));
  await browser.close();
}

