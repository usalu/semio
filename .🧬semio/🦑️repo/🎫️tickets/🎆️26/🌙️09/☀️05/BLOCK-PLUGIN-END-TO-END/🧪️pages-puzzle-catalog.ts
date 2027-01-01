import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { exportCatalogFromTransfer } from "./🧪️catalog-transfer-download.ts";
import { savedDocumentReceipt, verifyOfflineSavedDocument } from "./🧪️browser-saved-document.ts";
import { assemblyFormats, assertSelectedAssemblyTriangle, type AssemblyFormat } from "./🧪️browser-assembly-geometry.ts";
import { chromium, type Locator, type Page } from "playwright";
import { unzipSync, zipSync } from "fflate";
import validator from "gltf-validator";
import { blake3 } from "@noble/hashes/blake3.js";
import { indexedFixtureGlb, DECOY_FACES, SELECTED } from "./🧪️stl-stream-fixture.ts";
import { writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json", "utf8"));
const raw = structuredClone(fixture.source);
const word = (value: number) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return { bits: view.getBigUint64(0).toString(16).padStart(16, "0") };
};
type NativeObject = Record<string, unknown>;
function scalars(row: NativeObject, keys: string[]) {
  for (const key of keys) {
    if (typeof row[key] === "number") row[key] = word(row[key]);
  }
}
function vectors(row: NativeObject, keys: string[]) {
  for (const key of keys) {
    const value = row[key];
    if (Array.isArray(value)) row[key] = value.map(word);
  }
}
scalars(raw.part2d, ["radius", "width", "height"]);
vectors(raw.part3d, ["orientation", "scale"]);
for (const grip of raw.grips) {
  scalars(grip, ["angle", "radius2d", "radius3d"]);
  vectors(grip, ["position", "direction"]);
}
scalars(raw.camera2d, ["x", "y", "zoom"]);
scalars(raw.camera3d, ["zoom"]);
vectors(raw.camera3d, ["position", "target"]);
assert.equal(raw.part2d.width.bits, fixture.wire.presentation2d.width.bits);
const streamMode = process.env.SEMIO_PUZZLE_CATALOG_STREAM_STL === "1";
const archiveMode = streamMode || process.env.SEMIO_PUZZLE_CATALOG_BUNDLE === "1";
type Triangle = { readonly vertices: readonly number[]; readonly paddingBytes: number };
type CatalogAttachment = { readonly index: number; readonly member: string; readonly reference: string };
type AdditionalRepresentation = { readonly source: NativeObject; readonly wire: NativeObject; readonly attachment?: CatalogAttachment; readonly mesh?: Triangle };
const attachment: CatalogAttachment = fixture.bundle.representations[0];
const additions: readonly AdditionalRepresentation[] = fixture.bundle.additionalRepresentations;
function triangleGlb(shape: Triangle): Buffer {
  const extent = (project: (...values: number[]) => number) => [0, 1, 2].map(axis =>
    project(...shape.vertices.filter((_, index) => index % 3 === axis)));

  const binary = Buffer.alloc(shape.vertices.length * Float32Array.BYTES_PER_ELEMENT);
  for (const [index, coordinate] of shape.vertices.entries()) binary.writeFloatLE(coordinate, index * Float32Array.BYTES_PER_ELEMENT);
  const model = {
    asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
    accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3", min: extent(Math.min), max: extent(Math.max) }],
    bufferViews: [{ buffer: 0, byteLength: binary.length, target: 34962 }],
    buffers: [{ byteLength: binary.length }], extras: { padding: "x".repeat(shape.paddingBytes) },
  };
  const encoded = Buffer.from(JSON.stringify(model));
  const metadata = Buffer.alloc(Math.ceil(encoded.length / 4) * 4, 0x20);
  encoded.copy(metadata);
  const output = Buffer.alloc(28 + metadata.length + binary.length);
  output.write("glTF", 0);
  output.writeUInt32LE(2, 4);
  output.writeUInt32LE(output.length, 8);
  output.writeUInt32LE(metadata.length, 12);
  output.write("JSON", 16);
  metadata.copy(output, 20);
  const binaryHeader = 20 + metadata.length;
  output.writeUInt32LE(binary.length, binaryHeader);
  output.write("BIN", binaryHeader + 4);
  binary.copy(output, binaryHeader + 8);
  return output;
}
const attachments = new Map<string, Buffer>();
const contentRoot = (body: Buffer) => Buffer.from(blake3(body)).toString("hex");
const asMeshUrl = (body: Buffer) => "data:model/gltf-binary;base64," + body.toString("base64");
let meshUrl: string | undefined;
if (archiveMode) {
  const addMesh = async (target: CatalogAttachment, mesh: Buffer) => {
    const validation = await validator.validateBytes(new Uint8Array(mesh));
    assert.equal(validation.issues.numErrors, 0);
    attachments.set(target.member, mesh);
    raw.representations[target.index].meshUrl = asMeshUrl(mesh);
    return mesh;
  };
  const primary = await addMesh(attachment, triangleGlb(fixture.bundle.mesh));
  assert.ok(primary.length > fixture.download.maximumBytes);
  meshUrl = asMeshUrl(primary);
  for (const row of additions) {
    raw.representations.push(structuredClone(row.source));
    if (row.attachment && row.mesh) {
      assert.equal(row.attachment.index, raw.representations.length - 1);
      await addMesh(row.attachment, streamMode ? Buffer.from(indexedFixtureGlb()) : triangleGlb(row.mesh));
    }
  }
  assert.equal(attachments.size, 2);
}
const source = JSON.stringify(raw);

function expectedManifest() {
  const expected = structuredClone(fixture.wire);
  expected.representations[attachment.index].url = attachment.reference;
  expected.representations.push(...additions.map(row => row.wire));
  return expected;
}

function checkArchive(bytes: Uint8Array) {
  assert.ok(bytes.length <= 3 * 1024 * 1024);
  const members = unzipSync(bytes);
  assert.deepEqual(Object.keys(members).sort(), [fixture.bundle.manifestMember, ...attachments.keys()].sort());
  for (const [member, mesh] of attachments) assert.deepEqual(Buffer.from(members[member]), mesh, member);
  const manifest = members[fixture.bundle.manifestMember];
  assert.ok(manifest.length <= fixture.download.maximumBytes);
  assert.deepEqual(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(manifest)), expectedManifest());
}

if (process.env.SEMIO_PUZZLE_CATALOG_CHECK_FIXTURE === "1") {
  assert.equal(attachments.size, 2);
  const referenceMembers = Object.fromEntries(attachments);
  const archive = (catalog: object, meshes: Record<string, Uint8Array> = referenceMembers) =>
    zipSync({ [fixture.bundle.manifestMember]: Buffer.from(JSON.stringify(catalog)), ...meshes }, { level: 0 });
  checkArchive(archive(expectedManifest()));
  const [first, second] = [...attachments];
  assert.notEqual(contentRoot(first[1]), contentRoot(second[1]));
  assert.throws(() => checkArchive(archive(expectedManifest(), { [first[0]]: second[1], [second[0]]: first[1] })));
  const reordered = expectedManifest();
  [reordered.representations[1], reordered.representations[3]] = [reordered.representations[3], reordered.representations[1]];
  assert.throws(() => checkArchive(archive(reordered)));
  assert.throws(() => checkArchive(archive(expectedManifest(), { ...referenceMembers, "meshes/2.glb": second[1] })));
  console.log("The archive verifier accepts two reference meshes and rejects swapped bytes, reordered representations and an extra member");
  process.exit(0);
}

const selector = '[data-surface-id="window:block5d-world"]';

async function command(page: Page, world: Locator, id: string, search: string) {
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  const input = dialog.getByRole("combobox");
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const opened = await input.waitFor({ timeout: 3500 }).then(() => true, () => false);
  if (!opened) {
    for (const dismiss of await page.locator("[data-semio-transient-notice]").getByRole("button", { name: "Close", exact: true }).all()) {
      if (await dismiss.isVisible()) await dismiss.click({ timeout: 3000 });
    }
    const point = await world.evaluate(surface => {
      const canvas = surface.querySelector("canvas");
      if (!canvas) return null;
      const bounds = canvas.getBoundingClientRect();
      const x = bounds.x + bounds.width / 2;
      const y = bounds.y + bounds.height / 2;
      if (!surface.contains(document.elementFromPoint(x, y))) return null;
      return { x, y };
    });
    assert.ok(point, "The active World is obscured or lacks a canvas");
    await page.mouse.click(point.x, point.y);
    await page.keyboard.press("ControlOrMeta+P");
  }
  await input.fill(search, { timeout: 8000 });
  return dialog.locator(`[data-command-item-id="${id}"], [data-command-item-id$=".${id}"]`);
}

async function pickFile(page: Page, item: Locator, file: { name: string; mimeType: string; buffer: Buffer }) {
  const picker = page.waitForEvent("filechooser", { timeout: 20_000 });
  const blocked = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true })
    .waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false);
  await item.click();
  const first = await Promise.race([picker.then(value => ({ value })), blocked.then(retry => ({ retry }))]);
  if ("retry" in first && first.retry) await page.getByRole("button", { name: "Try again", exact: true }).click();
  await ("value" in first ? first.value : await picker).setFiles(file);
}

async function downloadAssembly(page: Page, format: AssemblyFormat): Promise<Buffer> {
  await page.getByRole("menuitem", { name: "File", exact: true }).click({ timeout: 15_000 });
  await page.getByRole("menuitem", { name: /^\d*\s*Export( Mesh or Block File)?…/u }).first().click({ timeout: 15_000 });
  await page.getByRole("combobox", { name: /format/iu }).first().click({ timeout: 15_000 });
  await page.getByRole("option", { name: new RegExp("^" + format + "\\b", "iu") }).first().click();
  const [download] = await Promise.all([
    page.waitForEvent("download", { timeout: 60_000 }),
    page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click(),
  ]);
  assert.equal(download.suggestedFilename().split(".").at(-1), format);
  const stream = await download.createReadStream();
  assert.ok(stream);
  const parts: Buffer[] = [];
  for await (const chunk of stream) parts.push(Buffer.from(chunk));
  return Buffer.concat(parts);
}

async function verifyPuzzleImport(page: Page, candidate: URL, file: { name: string; mimeType: string; buffer: Buffer }) {
  const mesh = attachments.get(attachment.member);
  assert.ok(mesh && mesh.byteLength <= 65_536);
  const roots = new Map(await Promise.all(Array.from(attachments, async ([member, body]) => {
    const reference = await writeByteFile(body.byteLength, async (from, to) => body.subarray(from, to), async () => {});
    return [member, reference.root] as const;
  })));
  const meshRoots = [...roots.values()];
  assert.equal(new Set(meshRoots).size, 2);
  const root = roots.get(attachment.member);
  assert.ok(root);
  const retainedMesh = `semio-blob:${root}:${mesh.byteLength}b`;
  const alternate = additions.find(row => row.attachment);
  assert.ok(alternate?.attachment && alternate.mesh && typeof alternate.wire.id === "string");
  const alternateVertices = streamMode ? SELECTED.flat() : alternate.mesh.vertices;
  const alternateMesh = attachments.get(alternate.attachment.member);
  assert.ok(alternateMesh);
  assert.equal(alternateMesh.byteLength > 65_536, streamMode);
  const alternateRoot = roots.get(alternate.attachment.member);
  assert.ok(alternateRoot);
  const retainedAlternate = `semio-blob:${alternateRoot}:${alternateMesh.byteLength}b`;
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  const destination = new URL(candidate.href);
  destination.searchParams.set("plugin", "puzzle5d");
  assert.ok((await page.goto(destination.href))?.ok());
  const ready = async () => {
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await Promise.all(["[data-semio-document-switch]", "[data-semio-document-opening]"].map(selector =>
      page.locator(selector).waitFor({ state: "hidden", timeout: 45_000 })));
  };
  await ready();
  const worldSelector = '[data-slot="window"][id="puzzle5d-3d"] [data-instances-json]';
  const boardSelector = '[data-slot="window"][id="puzzle5d-2d"] [data-board-positions-json]';
  const world = page.locator(worldSelector).first();
  const board = page.locator(boardSelector).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await board.waitFor({ timeout: 45_000 });
  const positions = async () => JSON.parse((await board.getAttribute("data-board-positions-json")) ?? "{}");
  const baseline = await positions();
  const baselineIds = Object.keys(baseline);
  if (streamMode) assert.equal(baselineIds.length, 0, "Streamed STL requires an empty starting assembly");
  const importItem = await command(page, world, "openImportSnapshot", "Import");
  await importItem.waitFor({ timeout: 15_000 });
  await pickFile(page, importItem, file);

  const label = fixture.wire.partKind.label;
  const row = page.getByText(label, { exact: true }).filter({ visible: true }).first();
  if (!await row.isVisible()) {
    await page.locator('button[data-slot="panel-tab-button"][id="framework.panel.catalogue"]:visible').first().click({ timeout: 15_000 });
  }
  await row.waitFor({ timeout: 30_000 });
  assert.deepEqual(await positions(), baseline, "The catalog import must preserve the board");
  const imported = await savedDocumentReceipt(page, meshRoots);
  const waitForPlacement = async (id?: string, meshUrl = retainedMesh) => {
    const placed = await page.waitForFunction(({ id, baselineIds, boardSelector, worldSelector, retainedMesh }) => {
      const world = document.querySelector(worldSelector);
      const board = document.querySelector(boardSelector);
      const positions = JSON.parse(board?.getAttribute("data-board-positions-json") ?? "{}");
      const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as {
        id: string; meshId: string; position: number[]; scale: number[]; rotation: number[]; provisional?: boolean;
      }[];
      const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url?: string }[];
      const part = instances.find(part => (id ? part.id === id : !baselineIds.includes(part.id)) &&
        part.id in positions && !part.provisional &&
        meshes.some(entry => entry.id === part.meshId && entry.url === retainedMesh));
      return part && { id: part.id, scale: part.scale, rotation: part.rotation, worldPosition: part.position, position: positions[part.id] };
    }, { id, baselineIds, boardSelector, worldSelector, retainedMesh: meshUrl }, { timeout: 30_000 });
    try {
      const result = await placed.jsonValue();
      assert.ok(result);
      const current = await positions();
      const { [result.id]: inserted, ...unchanged } = current;
      assert.deepEqual(inserted, result.position);
      assert.deepEqual(unchanged, baseline);
      return result;
    } finally {
      await placed.dispose();
    }
  };
  const rendered = async () => {
    const failure = world.locator('[data-slot="world-mesh-failed"]');
    await failure.waitFor({ state: "attached", timeout: 20_000 });
    await world.getByRole("progressbar", { name: "Loading meshes" }).waitFor({ state: "hidden", timeout: 30_000 });
    assert.equal(await failure.getAttribute("data-failed-meshes"), "0");
  };
  await row.click();
  const instance = await waitForPlacement();
  assert.deepEqual(instance.scale, fixture.placement.scale);
  for (const [index, target] of [0, 0, Math.SQRT1_2, Math.SQRT1_2].entries()) {
    assert.ok(Math.abs(instance.rotation[index] - target) < 1e-12, "Puzzle must place the authored rotation");
  }
  await rendered();
  const placed = await savedDocumentReceipt(page, meshRoots, imported);

  const inspection = page.locator('button[data-slot="panel-tab-button"][id="framework.panel.inspection"]:visible').first();
  await inspection.click({ timeout: 15_000 });
  const alternateRow = page.locator('[role="treeitem"][data-ui-node-key^="puzzle5d-play-inspector.representations."][data-ui-node-key$=' + JSON.stringify("." + alternate.wire.id) + ']:visible');
  await alternateRow.waitFor({ timeout: 15_000 });
  assert.equal(await alternateRow.count(), 1);
  await alternateRow.focus();
  await alternateRow.press("Enter");
  assert.deepEqual(await waitForPlacement(instance.id, retainedAlternate), instance);
  await rendered();
  const selected = await savedDocumentReceipt(page, meshRoots, placed);
  await world.focus();
  await page.keyboard.press("ControlOrMeta+Z");
  assert.deepEqual(await waitForPlacement(instance.id), instance);
  const primaryRestored = await savedDocumentReceipt(page, meshRoots, selected);

  await world.focus();
  await page.keyboard.press("ControlOrMeta+Z");
  await page.waitForFunction(({ id, worldSelector, boardSelector }) => {
    const world = document.querySelector(worldSelector);
    const board = document.querySelector(boardSelector);
    if (!world || !board) return false;
    const instances = JSON.parse(world.getAttribute("data-instances-json") ?? "[]") as { id: string }[];
    const positions = JSON.parse(board.getAttribute("data-board-positions-json") ?? "{}");
    return !(id in positions) && !instances.some(part => part.id === id);
  }, { id: instance.id, worldSelector, boardSelector }, { timeout: 30_000 });
  assert.deepEqual(await positions(), baseline);
  const undone = await savedDocumentReceipt(page, meshRoots, primaryRestored);

  await world.focus();
  await page.keyboard.press("ControlOrMeta+Shift+Z");
  assert.deepEqual(await waitForPlacement(instance.id), instance);
  const placementRestored = await savedDocumentReceipt(page, meshRoots, undone);
  await world.focus();
  await page.keyboard.press("ControlOrMeta+Shift+Z");
  assert.deepEqual(await waitForPlacement(instance.id, retainedAlternate), instance);
  const saved = await savedDocumentReceipt(page, meshRoots, placementRestored);

  const library = async () => {
    await (await command(page, world, "documents.show", "Documents")).click({ timeout: 15_000 });
    const panel = page.locator("[data-semio-document-library]");
    await panel.waitFor({ timeout: 30_000 });
    return panel;
  };
  await verifyOfflineSavedDocument(page, library, ready, saved, meshRoots, async () => {
    assert.deepEqual(await waitForPlacement(instance.id, retainedAlternate), instance);
    await rendered();
    if (streamMode) {
      const file = await downloadAssembly(page, "stl");
      assert.equal(file.byteLength, 600_134);
      assert.equal(file.readUInt32LE(80), DECOY_FACES + 1);
      await assertSelectedAssemblyTriangle("stl", file, instance, alternateVertices, fixture.bundle.mesh.vertices);
      return;
    }
    for (const format of assemblyFormats) {
      const file = await downloadAssembly(page, format);
      await assertSelectedAssemblyTriangle(format, file, instance, alternateVertices, fixture.bundle.mesh.vertices);
    }
  });
  const viewer = page.locator('[id="playground.navbar.roles.viewer"]');
  await viewer.click({ timeout: 15_000 });
  await viewer.and(page.locator('[aria-pressed="true"]')).waitFor({ timeout: 30_000 });
  const viewSelector = '[data-app-id="s.puzzle.puzzle5d@1/*#viewer"] [data-slot="window"] [data-instances-json]';
  const viewed = await page.waitForFunction(({ selector, id, url }) => {
    for (const surface of document.querySelectorAll(selector)) {
      if (surface.getClientRects().length === 0) continue;
      const instances = JSON.parse(surface.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string; scale: number[]; rotation: number[] }[];
      const meshes = JSON.parse(surface.getAttribute("data-meshes-json") ?? "[]") as { id: string; url?: string }[];
      const part = instances.find(part => part.id === id && meshes.some(mesh => mesh.id === part.meshId && mesh.url === url));
      if (part) return { scale: part.scale, rotation: part.rotation };
    }
    return false;
  }, { selector: viewSelector, id: instance.id, url: retainedAlternate }, { timeout: 30_000 });
  try {
    assert.deepEqual(await viewed.jsonValue(), { scale: instance.scale, rotation: instance.rotation });
  } finally { await viewed.dispose(); }
  assert.deepEqual(errors, []);
  console.log(streamMode
    ? "Puzzle 5D exported a 600,134 byte STL from a two-page selected GLB after reopening offline"
    : "Puzzle 5D retained both GLB roots and showed the selected representation through history, offline reopening, offline assembly export and Viewer");
}

const consumer = process.env.SEMIO_PUZZLE_CATALOG_CONSUMER ? new URL(process.env.SEMIO_PUZZLE_CATALOG_CONSUMER) : undefined;
if (consumer) {
  assert.ok(archiveMode && meshUrl && ["localhost", "127.0.0.1", "[::1]"].includes(consumer.hostname));
  assert.notEqual(consumer.origin, origin.origin, "The Puzzle adopter must have separate origin storage");
}

if (streamMode) assert.ok(consumer, "Streamed STL requires a mounted Puzzle 5D consumer");
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    if (streamMode && consumer) {
      const buffer = Buffer.from(zipSync({
        [fixture.bundle.manifestMember]: Buffer.from(JSON.stringify(expectedManifest())),
        ...Object.fromEntries(attachments),
      }, { level: 0 }));
      checkArchive(buffer);
      await verifyPuzzleImport(page, consumer, { name: fixture.bundle.filename, mimeType: "application/zip", buffer });
    } else {
      await verifyBlockCatalog(page, context);
    }
  } finally { await context.close(); }
} finally { await browser.close(); }

async function verifyBlockCatalog(page: Page, context: Awaited<ReturnType<typeof browser.newContext>>) {
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  assert.ok((await page.goto(new URL("/block5d/", origin).href))?.ok());
  const world = page.locator(`${selector}:visible`).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });

  const importItem = await command(page, world, "openImportSnapshot", "Import");
  await importItem.waitFor({ timeout: 15_000 });
  await page.evaluate(() => {
    const printed = new Set<string>();
    new MutationObserver(() => {
      for (const element of document.querySelectorAll('[role="alert"], [role="status"]')) {
        const message = element.textContent?.trim() ?? "";
        if (message && !printed.has(message)) {
          printed.add(message);
          console.info("puzzle-catalog-status", message);
        }
      }
    }).observe(document.body, { childList: true, subtree: true, characterData: true });
  });
  page.on("console", message => {
    if (message.text().startsWith("puzzle-catalog-status")) console.log(message.text());
  });
  await pickFile(page, importItem, {
    name: "Bracket.block5d.json", mimeType: "application/json", buffer: Buffer.from(source, "utf8"),
  });
  try {
    await page.waitForFunction(({ selector, id }) => {
      const feed = document.querySelector(selector)?.getAttribute("data-vortices-json") ?? "[]";
      return JSON.parse(feed).some((marker: { interactionId?: string }) => marker.interactionId === `grip:${id}`);
    }, { selector, id: fixture.placement.gripId }, { timeout: 20_000 });
  } catch (error) {
    console.error(JSON.stringify({
      visible: (await page.locator("body").innerText({ timeout: 2000 })).slice(-1800),
      grips: await world.getAttribute("data-vortices-json"),
      meshes: (await world.getAttribute("data-meshes-json"))?.slice(0, 1000),
      errors,
    }));
    throw error;
  }
  await page.locator("[data-semio-document-switch]:visible, [data-semio-browser-document-opening]:visible").first()
    .waitFor({ state: "hidden", timeout: 45_000 });
  console.log("The editor loaded the shared signed-zero Block source through its file picker");
  if (meshUrl) {
    await page.waitForFunction(({ selector, meshUrl }) => {
      return document.querySelector(selector)?.getAttribute("data-meshes-json")?.includes(meshUrl);
    }, { selector, meshUrl }, { timeout: 20_000 });
    console.log("The mounted Block world has the imported GLB representation");
  }

  const exportItem = await command(page, world, archiveMode ? "exportSnapshot" : fixture.download.actionId, archiveMode ? "Export" : fixture.download.actionLabel);
  await exportItem.waitFor({ timeout: 15_000 });
  const completed = archiveMode ? await exportCatalogFromTransfer(page, exportItem) : await (async () => {
    assert.equal(await exportItem.getAttribute("aria-label"), fixture.download.actionLabel);
    const download = page.waitForEvent("download", { timeout: 25_000 });
    await exportItem.click();
    return download;
  })();
  assert.equal(completed.suggestedFilename(), archiveMode ? fixture.bundle.filename : fixture.download.filename);
  const stream = await completed.createReadStream();
  assert.ok(stream);
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const bytes = Buffer.concat(chunks);
  const decoder = new TextDecoder("utf-8", { fatal: true });
  if (archiveMode) {
    checkArchive(bytes);
    console.log("Block 5D downloaded the ordered catalog and both original GLBs through Transfer");
  } else {
    assert.ok(bytes.length <= fixture.download.maximumBytes);
    assert.deepEqual(JSON.parse(decoder.decode(bytes)), fixture.wire);
    console.log("Block 5D downloaded the exact inline JSON Puzzle catalog");
  }
  assert.deepEqual(errors, []);
  if (consumer) {
    const puzzle = await context.newPage();
    await verifyPuzzleImport(puzzle, consumer, {
      name: completed.suggestedFilename(), mimeType: "application/zip", buffer: bytes,
    });
  }
}
