import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";
import { readFile, mkdir } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { blake3 } from "@noble/hashes/blake3.js";

const [url, bridgePath] = process.argv.slice(2);
const bridge = bridgePath ? await readFile(bridgePath) : null;
if (bridge) {
  assert.equal(bridge.length, 367772);
  assert.equal(createHash("sha256").update(bridge).digest("hex"), "92f82534b483e6cbe45a6adfd2ea2c6f534f09d90e55f785101c0ee9f837dd26");
}
function verifyContainer(file: Buffer, original: Buffer) {
  const magic = Buffer.from("semio-document\n");
  assert(file.subarray(0, magic.length).equals(magic), "Invalid container magic");
  const end = file.indexOf(10, magic.length);
  assert(end > magic.length);
  const number = file.subarray(magic.length, end).toString();
  assert(/^\d+$/.test(number));
  const size = Number(number), start = end + 1;
  const header = JSON.parse(file.subarray(start, start + size).toString());
  assert.equal(header.format, 1);
  assert.equal(header.schema, "shooting.shooting");
  assert(Number.isSafeInteger(header.archive) && header.archive > 0);
  assert(Array.isArray(header.blobs));
  let at = start + size + header.archive;
  const parts = new Map<string, Buffer>();
  for (const part of header.blobs) {
    assert(Number.isSafeInteger(part.bytes) && part.bytes > 0 && at + part.bytes <= file.length);
    const bytes = file.subarray(at, at += part.bytes);
    const hash = Buffer.from(blake3(bytes)).toString("hex");
    assert.equal(hash, part.hash, "Stored blob hash mismatch");
    assert(!parts.has(hash));
    parts.set(hash, bytes);
  }
  assert.equal(at, file.length, "Container extent mismatch");
  const hashes: Buffer[] = [];
  for (let offset = 0; offset < original.length; offset += 65536) hashes.push(Buffer.from(blake3(original.subarray(offset, offset + 65536))));
  const root = Buffer.concat(hashes), rootHash = Buffer.from(blake3(root)).toString("hex");
  assert.deepEqual(parts.get(rootHash), root, "Bridge byte-tree root absent or changed");
  const restored = Buffer.concat(hashes.map(hash => {
    const bytes = parts.get(hash.toString("hex"));
    assert(bytes, "Bridge byte-tree leaf absent");
    return bytes;
  }));
  assert.deepEqual(restored, original, "Bridge bytes differ");
  return { blobs: header.blobs.length, root: rootHash, bytes: restored.length };
}
if (!url || new URL(url).hostname !== "127.0.0.1") throw Error("Pass a local site URL");
const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
const browser = await chromium.launch({ ...browserLaunchOptionsV1(), args: ["--use-angle=metal", "--ignore-gpu-blocklist"], channel: "chromium" });
const makeContext = async () => {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: true });
  await context.addInitScript(() => {
    delete (window as any).showSaveFilePicker;
    delete (window as any).showOpenFilePicker;
    const get = IDBObjectStore.prototype.get;
    IDBObjectStore.prototype.get = function(key) {
      const request = get.call(this, key);
      const target = sessionStorage.getItem("backup-smoke:hold");
      if (target && this.name === "checkpoints" && Array.isArray(key) && key[0] === target) {
        sessionStorage.removeItem("backup-smoke:hold");
        sessionStorage.setItem("backup-smoke:held", target);
        request.addEventListener("success", event => event.stopImmediatePropagation(), { capture: true, once: true });
      }
      return request;
    };
  });
  return context;
};
const preview = ".semio-icon-render-host img";
const start = async (context: Awaited<ReturnType<typeof makeContext>>) => {
  const page = await context.newPage();
  assert((await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 }))?.ok());
  await page.locator(preview).first().waitFor({ timeout: 120000 });
  const skip = page.getByRole("button", { name: "Skip", exact: true });
  if (await skip.isVisible()) await skip.click();
  return page;
};
try {
  const context = await makeContext(), page = await start(context);
  const before = await page.locator(preview).first().getAttribute("src");
  const chooser = page.waitForEvent("filechooser");
  await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+i`);
  await (await chooser).setFiles(bridgePath ?? { name: "backup-smoke.obj", mimeType: "text/plain", buffer: Buffer.from("o BackupSmoke\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n") });
  if (bridge) await page.waitForFunction(() => [...document.querySelectorAll("[data-world-geometry-revision][data-viewport-camera-json]")].some(surface => surface.getAttribute("data-meshes-json")?.includes("semio-blob:")), null, { timeout: 120000 });
  const result = await page.waitForFunction(({ selector, before }) => {
    const img = document.querySelector<HTMLImageElement>(selector);
    return img?.complete && img.naturalWidth > 0 && img.src !== before ? img.src : null;
  }, { selector: preview, before }, { timeout: 120000 });
  const expected = await result.jsonValue();
  await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 120000 });
  const id = await page.evaluate(() => localStorage.getItem("semio-local-documents:last"));
  assert.equal(typeof id, "string", "The shell did not remember its stored document");
  await page.evaluate(id => sessionStorage.setItem("backup-smoke:hold", id), id);
  await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 });
  const cover = page.locator("[data-semio-starting-cover]");
  await cover.getByRole("button", { name: "Download the stored file", exact: true }).waitFor({ timeout: 120000 });
  assert.equal(await page.evaluate(() => sessionStorage.getItem("backup-smoke:held")), id, "The checkpoint read was not held");
  const pending = page.waitForEvent("download", { timeout: 30000 });
  await cover.getByRole("button", { name: "Download the stored file", exact: true }).click();
  const download = await pending;
  const out = join(import.meta.dir, "🗑️generated", "backup-smoke");
  await mkdir(out, { recursive: true });
  const path = join(out, bridge ? "bridge.semio-document" : "backup.semio-document");
  await download.saveAs(path);
  const bytes = await readFile(path);
  assert(bytes.length > 0);
  const tree = bridge ? verifyContainer(bytes, bridge) : null;
  const fresh = await makeContext();
  try {
    const reopened = await start(fresh);
    await reopened.getByText("File", { exact: true }).first().click();
    const picker = reopened.waitForEvent("filechooser");
    await reopened.getByText("Open file…", { exact: true }).first().click();
    await (await picker).setFiles({ name: download.suggestedFilename(), mimeType: "application/octet-stream", buffer: bytes });
    await reopened.waitForFunction(({ selector, expected }) => {
      const img = document.querySelector<HTMLImageElement>(selector);
      return img?.complete && img.naturalWidth > 0 && img.src === expected;
    }, { selector: preview, expected }, { timeout: 120000 });
    console.log(JSON.stringify({ startupStoredBackup: "pass", bytes: bytes.length, sameDrawing: true, tree }));
  } finally { await fresh.close(); }
} finally { await browser.close(); }
