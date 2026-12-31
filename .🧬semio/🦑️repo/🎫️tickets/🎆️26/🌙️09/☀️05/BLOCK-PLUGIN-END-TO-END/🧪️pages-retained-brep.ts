import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { chromium, type Locator, type Page } from "playwright";
import gltfValidator from "gltf-validator";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { blake3 } from "@noble/hashes/blake3.js";
import model from "./🔣️retained-brep-glb.json" with { type: "json" };
import { verifyBrepOffline } from "./🧪️browser-raw-brep-offline.ts";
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
const attachmentOffset = largeSource ? model.largeAttachmentOffset : model.attachmentOffset;
const binary = Buffer.alloc(Math.ceil((attachmentOffset + carrier.length) / 4) * 4);
model.positions.flat().forEach((value, i) => binary.writeFloatLE(value, i * 4));
model.indices.forEach((value, i) => binary.writeUInt16LE(value, 36 + i * 2));
carrier.copy(binary, attachmentOffset);
const doc = Buffer.from(JSON.stringify({ asset: { version: "2.0" }, extensionsUsed: ["SEMIO_brep"], extensions: { SEMIO_brep: { bufferView: 2 } }, buffers: [{ byteLength: attachmentOffset + carrier.length }], bufferViews: [{ buffer: 0, byteLength: 36, target: 34962 }, { buffer: 0, byteOffset: 36, byteLength: 6, target: 34963 }, { buffer: 0, byteOffset: attachmentOffset, byteLength: carrier.length }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: [0, 0, 0], max: [1, 1, 0] }, { bufferView: 1, componentType: 5123, count: 3, type: "SCALAR", min: [0], max: [2] }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], nodes: [{ mesh: 0 }], scenes: [{ nodes: [0] }], scene: 0 }));
const json = Buffer.alloc(Math.ceil(doc.length / 4) * 4, 32); doc.copy(json);
const glb = Buffer.alloc(28 + json.length + binary.length); glb.write("glTF"); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8); glb.writeUInt32LE(json.length, 12); glb.write("JSON", 16); json.copy(glb, 20); glb.writeUInt32LE(binary.length, 20 + json.length); glb.write("BIN", 24 + json.length); binary.copy(glb, 28 + json.length);
assert.ok(glb.length > 750_000);
const report = await gltfValidator.validateBytes(glb, { uri: "retained.glb" });
assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
const parsed = await new GLTFLoader().parseAsync(Uint8Array.from(glb).buffer, "");
assert.equal(parsed.scene.getObjectsByProperty("isMesh", true).length, 1);
const attachmentStart = 28 + json.length + attachmentOffset;
assert.deepEqual(glb.subarray(attachmentStart, attachmentStart + carrier.length), carrier);
if (largeSource) assert.notEqual(Math.floor(attachmentStart / 65_536), Math.floor((attachmentStart + carrier.length - 1) / 65_536));
const links = []; for (let at = 0; at < glb.length; at += 65_536) links.push(blake3(glb.subarray(at, at + 65_536)));
const root = links.length === 1 ? links[0] : blake3(Buffer.concat(links));
const expected = `semio-blob:${Buffer.from(root).toString("hex")}:${glb.length}b`;
if (process.env.SEMIO_BREP_FIXTURE_ONLY === "1") {
  console.log(JSON.stringify({ carrierBytes: carrier.length, carrierSha256: expectedCarrierHash, glbBytes: glb.length, retained: expected }));
  process.exit(0);
}
async function command(page: Page, world: Locator, id: string, label: string) {
  await world.focus(); await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill(label);
  return dialog.locator(`[data-command-item-id$=".${id}"]`);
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
  const group = page.locator(`[id="panel:framework.panel.artifact/${variant}-play-document.representations"]:visible`);
  if (!await group.isVisible()) await panel.click({ timeout: 15_000 });
  await group.waitFor({ timeout: 15_000 });
  if (await group.getAttribute("aria-expanded") === "false") await group.click();
  const row = page.locator('[role="treeitem"][data-ui-node-key=' + JSON.stringify((variant === "block3d" ? "surface:" : "representation:") + id) + ']:visible');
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

const variant = process.env.SEMIO_RETAINED_BREP_BLOCK_VARIANT ?? "block3d";
assert.ok(variant === "block3d" || variant === "block5d");
const selector = `[data-surface-id="window:${variant}-world"]`;

async function activateWorld(page: Page) {
  if (variant === "block3d") return;
  const tab = page.getByRole("tab", { name: "World", exact: true });
  if (await tab.isVisible()) await tab.click();
}

async function mount(page: Page) {
  assert.ok((await page.goto(new URL(`/${variant}/`, origin).href))?.ok());
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  await activateWorld(page);
  const world = page.locator(`${selector}:visible`).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  return world;
}

async function pickRetained(page: Page, world: Locator) {
  const action = await command(page, world, "openImportMesh", "Import Mesh");
  const chooser = page.waitForEvent("filechooser", { timeout: 25_000 });
  void chooser.catch(() => undefined);
  const retry = page.getByRole("button", { name: "Try again", exact: true }).waitFor({ timeout: 8_000 }).then(() => true, () => false);
  await action.click();
  if (await Promise.race([chooser.then(() => false), retry])) await page.getByRole("button", { name: "Try again", exact: true }).click();
  await (await chooser).setFiles({ name: "ImportedMesh.glb", mimeType: "model/gltf-binary", buffer: glb });
  const result = await page.waitForFunction(({ selector, expected }) => {
    const node = document.querySelector(selector);
    const meshes = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
    const instances = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string; provisional?: boolean }[];
    const mesh = meshes.find(row => row.url === expected);
    return mesh && instances.find(row => row.meshId === mesh.id && !row.provisional)?.id;
  }, { selector, expected }, { timeout: 45_000 });
  const id = await result.jsonValue();
  assert.ok(typeof id === "string" && id.length > 0);
  return { id, url: expected, root: Buffer.from(root).toString("hex") };
}

async function exportOriginal(page: Page, world: Locator, id: string, expectExport: boolean) {
  await selectedRepresentation(page, id);
  const action = await command(page, world, "exportBrepSource", "Export Semio BRep");
  const sourceMissing = page.getByText("The selected representation has no original Semio BRep source.", { exact: true });
  const answer = Promise.race([
    page.waitForEvent("download", { timeout: 30_000 }).then(download => ({ download })),
    sourceMissing.waitFor({ timeout: 30_000 }).then(() => ({ missing: true })),
  ]);
  void answer.catch(() => undefined);
  await action.click();
  const result = await answer;
  if (expectExport) {
    assert.ok("download" in result, "The selected retained GLB did not export its original BRep");
    await checkOriginal(result.download);
  } else {
    assert.ok("missing" in result, "The installed release unexpectedly downloaded the retained BRep");
  }
}

const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const expectExport = process.env.SEMIO_EXPECT_RETAINED_BREP_EXPORT === "1";
  if (process.env.SEMIO_RETAINED_BREP_REOPEN === "1") {
    assert.ok(expectExport);
    await verifyBrepOffline(browser, selector, mount, documentLibrary, pickRetained,
      (page, world, placement) => exportOriginal(page, world, placement.id, true), activateWorld);
  } else {
    const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
    try {
      const page = await context.newPage();
      const errors: string[] = [];
      page.on("pageerror", error => errors.push(error.message));
      const world = await mount(page);
      const placement = await pickRetained(page, world);
      await exportOriginal(page, world, placement.id, expectExport);
      assert.deepEqual(errors, []);
    } finally { await context.close(); }
  }
  console.log(JSON.stringify({ variant, retained: expected, glbBytes: glb.length, carrierBytes: carrier.length, carrierSha256: expectedCarrierHash, result: expectExport ? "exact-export" : "selected-source-missing" }));
} finally { await browser.close(); }
