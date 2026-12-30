import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { chromium, type Locator, type Page } from "playwright";
import { validateBytes } from "gltf-validator";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { blake3 } from "@noble/hashes/blake3.js";
import model from "./🔣️retained-brep-glb.json" with { type: "json" };
import { readLargeBrepCarrier } from "./🧪️large-brep-carrier.ts";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const contract = JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️carrier-boundaries.json", "utf8"));
const pack = await readFile(contract.packPath);
assert.equal(createHash("sha256").update(pack).digest("hex"), contract.packSha256);
const source = Buffer.from(model.sourceId);
const header = Buffer.alloc(13);
header.write("SBRP"); header.set([1, 2, 2], 4); header.writeUInt16LE(source.length, 7); header.writeUInt32LE(pack.length, 9);
const largeSource = process.env.SEMIO_LARGE_BREP_SOURCE === "1";
let carrier = Buffer.concat([header, source, pack]);
let expectedCarrierHash = createHash("sha256").update(carrier).digest("hex");
if (largeSource) {
  const large = await readLargeBrepCarrier();
  carrier = large.carrier;
  expectedCarrierHash = large.hash;
}
assert.equal(createHash("sha256").update(carrier).digest("hex"), expectedCarrierHash);
if (process.env.SEMIO_BREP_FIXTURE_ONLY === "1") { console.log(JSON.stringify({ carrierBytes: carrier.length, carrierSha256: expectedCarrierHash })); process.exit(0); }
const binary = Buffer.alloc(Math.ceil((model.attachmentOffset + carrier.length) / 4) * 4);
model.positions.flat().forEach((value, i) => binary.writeFloatLE(value, i * 4));
model.indices.forEach((value, i) => binary.writeUInt16LE(value, 36 + i * 2));
carrier.copy(binary, model.attachmentOffset);
const doc = Buffer.from(JSON.stringify({ asset: { version: "2.0" }, extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: 2 } }, buffers: [{ byteLength: model.attachmentOffset + carrier.length }], bufferViews: [{ buffer: 0, byteLength: 36, target: 34962 }, { buffer: 0, byteOffset: 36, byteLength: 6, target: 34963 }, { buffer: 0, byteOffset: model.attachmentOffset, byteLength: carrier.length }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }, { bufferView: 1, componentType: 5123, count: 3, type: "SCALAR", min: [0], max: [2] }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], nodes: [{ mesh: 0 }], scenes: [{ nodes: [0] }], scene: 0 }));
const json = Buffer.alloc(Math.ceil(doc.length / 4) * 4, 32); doc.copy(json);
const glb = Buffer.alloc(28 + json.length + binary.length); glb.write("glTF"); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8); glb.writeUInt32LE(json.length, 12); glb.write("JSON", 16); json.copy(glb, 20); glb.writeUInt32LE(binary.length, 20 + json.length); glb.write("BIN", 24 + json.length); binary.copy(glb, 28 + json.length);
assert.ok(glb.length > 750_000);
const report = await validateBytes(glb, { uri: "retained.glb" });
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
const parsed = await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer, "");
assert.equal(parsed.scene.getObjectsByProperty("isMesh", true).length, 1);
assert.deepEqual(glb.subarray(28 + json.length + model.attachmentOffset, 28 + json.length + model.attachmentOffset + carrier.length), carrier);
const links = []; for (let at = 0; at < glb.length; at += 65_536) links.push(blake3(glb.subarray(at, at + 65_536)));
const root = links.length === 1 ? links[0] : blake3(Buffer.concat(links));
const expected = `semio-blob:${Buffer.from(root).toString("hex")}:${glb.length}b`;
async function command(page: Page, world: Locator, id: string, label: string) {
  await world.focus(); await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill(label);
  return dialog.locator(`[data-command-item-id$=".${id}"]`);
}
async function storedRevision(page: Page, id: string): Promise<number> {
  return page.evaluate(async (id) => {
    const request = indexedDB.open("semio-local-documents");
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    try {
      return await new Promise<number>((resolve, reject) => {
        const query = db.transaction("heads", "readonly").objectStore("heads").get([id]);
        query.onsuccess = () => resolve(query.result?.revision ?? 0);
        query.onerror = () => reject(query.error);
      });
    } finally { db.close(); }
  }, id);
}

async function documentLibrary(page: Page, world: Locator) {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await palette.getByRole("combobox").fill("Documents");
  await palette.locator('[data-command-item-id="documents.show"]').click({ timeout: 15_000 });
  const library = page.locator("[data-semio-document-library]");
  await library.waitFor({ timeout: 30_000 });
  return library;
}

async function selectedRepresentation(page: Page, id: string) {
  const panel = page.locator('button[data-slot="panel-tab-button"][id="framework.panel.artifact"]:visible');
  const group = page.locator('[id="panel:framework.panel.artifact/block3d-play-document.representations"]:visible');
  if (!await group.isVisible()) await panel.click({ timeout: 15_000 });
  await group.waitFor({ timeout: 15_000 });
  if (await group.getAttribute("aria-expanded") === "false") await group.click();
  const row = page.locator('[role="treeitem"][data-ui-node-key=' + JSON.stringify("surface:" + id) + ']:visible');
  await row.click({ timeout: 20_000 });
  await row.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 15_000 });
}

async function checkOriginal(download: import("playwright").Download) {
  assert.equal(download.suggestedFilename(), largeSource ? "forest.sbrep" : "ImportedMesh.sbrep");
  const stream = await download.createReadStream();
  assert.ok(stream);
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const downloaded = Buffer.concat(chunks);
  assert.deepEqual(downloaded, carrier);
  assert.equal(createHash("sha256").update(downloaded).digest("hex"), expectedCarrierHash);
}

async function reopenRetainedDocument(page: Page, world: Locator, document: { id: string; initial: number }, representation: string) {
  const deadline = Date.now() + 30_000;
  let revision = await storedRevision(page, document.id);
  while (revision <= document.initial && Date.now() < deadline) {
    await page.waitForTimeout(100);
    revision = await storedRevision(page, document.id);
  }
  assert.ok(revision > document.initial, "The retained representation never reached a durable document revision");

  const library = await documentLibrary(page, world);
  await library.locator('[data-semio-action="create"]').click({ timeout: 15_000 });
  await library.waitFor({ state: "hidden", timeout: 30_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 30_000 });
  await page.locator("[data-semio-document-opening]").waitFor({ state: "hidden", timeout: 30_000 });

  const otherLibrary = await documentLibrary(page, world);
  const entry = otherLibrary.locator('[data-semio-document-id=' + JSON.stringify(document.id) + ']');
  const open = entry.locator('[data-semio-action="open"]');
  assert.notEqual(await open.getAttribute("aria-current"), "true");
  await open.click({ timeout: 15_000 });
  try {
    await otherLibrary.waitFor({ state: "hidden", timeout: 30_000 });
  } catch (error) {
    const details = await otherLibrary.getByRole("alert").allTextContents();
    throw new Error("The browser library refused the retained document. " + details.join(" "), { cause: error });
  }
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 30_000 });
  await selectedRepresentation(page, representation);
  const item = await command(page, world, "exportBrepSource", "Export Semio BRep");
  const download = page.waitForEvent("download", { timeout: 30_000 });
  await item.click({ timeout: 15_000 });
  await checkOriginal(await download);
  console.log("The retained BRep source survived opening a different document and reopening the saved browser archive");
}

const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage(); const errors: string[] = []; page.on("pageerror", error => errors.push(error.message));
    assert.ok((await page.goto(new URL("/block3d/", origin).href))?.ok());
    const selector = '[data-surface-id="window:block3d-world"]'; const world = page.locator(`${selector}:visible`).first();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 }); await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 }); await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    let savedDocument: { id: string; initial: number } | undefined;
    if (process.env.SEMIO_RETAINED_BREP_REOPEN === "1") {
      assert.equal(process.env.SEMIO_EXPECT_RETAINED_BREP_EXPORT, "1");
      await page.locator('[data-semio-save-state="saved"]').waitFor({ timeout: 30_000 });
      const library = await documentLibrary(page, world);
      const current = library.locator('[data-semio-action="open"][aria-current="true"]');
      const id = await current.locator('xpath=ancestor::*[@data-semio-document-id][1]').getAttribute("data-semio-document-id");
      assert.ok(id);
      savedDocument = { id, initial: await storedRevision(page, id) };
      const close = library.locator('[data-semio-focus="close"]');
      if (await close.count()) await close.click();
      else await current.click();
      await library.waitFor({ state: "hidden", timeout: 30_000 });
    }
    const action = await command(page, world, "openImportMesh", "Import Mesh");
    const chooser = page.waitForEvent("filechooser", { timeout: 25_000 }); const retry = page.getByRole("button", { name: "Try again", exact: true }).waitFor({ timeout: 8000 }).then(() => true, () => false);
    await action.click(); if (await Promise.race([chooser.then(() => false), retry])) await page.getByRole("button", { name: "Try again", exact: true }).click();
    await (await chooser).setFiles({ name: "ImportedMesh.glb", mimeType: "model/gltf-binary", buffer: glb });
    const instance = await page.waitForFunction(({ selector, expected }) => { const node = document.querySelector(selector); const meshes = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]"); const instances = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]"); const mesh = meshes.find((row: {url: string}) => row.url === expected); return mesh && instances.find((row: {meshId: string}) => row.meshId === mesh.id)?.id; }, { selector, expected }, { timeout: 45_000 });
    const id = await instance.jsonValue(); assert.ok(typeof id === "string" && id.length > 0);
    await selectedRepresentation(page, id);
    const exportAction = await command(page, world, "exportBrepSource", "Export Semio BRep");
    const expectExport = process.env.SEMIO_EXPECT_RETAINED_BREP_EXPORT === "1";
    const sourceMissing = page.getByText("The selected representation has no original Semio BRep source.", { exact: true });
    let downloads = 0;
    page.on("download", () => downloads++);
    const answer = Promise.race([
      page.waitForEvent("download", { timeout: 25_000 }).then(download => ({ download })),
      sourceMissing.waitFor({ timeout: 25_000 }).then(() => ({ missing: true })),
    ]);
    await exportAction.click();
    const result = await answer;
    if (expectExport) {
      assert.ok("download" in result, "The selected retained GLB was refused as having no original BRep source");
      await checkOriginal(result.download);
      if (savedDocument) await reopenRetainedDocument(page, world, savedDocument, id);
    } else {
      assert.ok("missing" in result, "The installed release unexpectedly downloaded the retained BRep");
      await page.waitForTimeout(1000);
      assert.equal(downloads, 0);
    }
    assert.deepEqual(errors, []);
    console.log(JSON.stringify({ retained: expected, selected: id, glbBytes: glb.length, carrierBytes: carrier.length, carrierSha256: expectedCarrierHash, result: expectExport ? "exact-export" : "selected-source-missing" }));
  } finally { await context.close(); }
} finally { await browser.close(); }
