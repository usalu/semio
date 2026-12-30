import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { exportCatalogFromTransfer } from "./🧪️catalog-transfer-download.ts";
import { chromium, type Locator, type Page } from "playwright";
import { unzipSync, zipSync } from "fflate";
import { validateBytes } from "gltf-validator";
import { blake3 } from "@noble/hashes/blake3.js";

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
const archiveMode = process.env.SEMIO_PUZZLE_CATALOG_BUNDLE === "1";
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
const asMeshUrl = (body: Buffer) => "data:model/gltf-binary;base64," + body.toString("base64");
let meshUrl: string | undefined;
if (archiveMode) {
  const addMesh = async (target: CatalogAttachment, shape: Triangle) => {
    const mesh = triangleGlb(shape);
    const validation = await validateBytes(new Uint8Array(mesh));
    assert.equal(validation.issues.numErrors, 0);
    attachments.set(target.member, mesh);
    raw.representations[target.index].meshUrl = asMeshUrl(mesh);
    return mesh;
  };
  const primary = await addMesh(attachment, fixture.bundle.mesh);
  assert.ok(primary.length > fixture.download.maximumBytes);
  meshUrl = asMeshUrl(primary);
  for (const row of additions) {
    raw.representations.push(structuredClone(row.source));
    if (row.attachment && row.mesh) {
      assert.equal(row.attachment.index, raw.representations.length - 1);
      await addMesh(row.attachment, row.mesh);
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
  return dialog.locator(`[data-command-item-id$=".${id}"]`);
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

async function verifyPuzzleImport(page: Page, candidate: URL, file: { name: string; mimeType: string; buffer: Buffer }, mesh: Buffer) {
  assert.ok(mesh.byteLength <= 65_536);
  const primaryMesh = asMeshUrl(mesh);
  const retainedMesh = `semio-blob:${Buffer.from(blake3(mesh)).toString("hex")}:${mesh.byteLength}b`;
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  const destination = new URL(candidate.href);
  destination.searchParams.set("plugin", "puzzle5d");
  assert.ok((await page.goto(destination.href))?.ok());
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  const worldSelector = '[data-slot="window"][id="puzzle5d-3d"] [data-instances-json]';
  const boardSelector = '[data-slot="window"][id="puzzle5d-2d"] [data-board-positions-json]';
  const world = page.locator(worldSelector).first();
  const board = page.locator(boardSelector).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await board.waitFor({ timeout: 45_000 });
  const baseline = Object.keys(JSON.parse((await board.getAttribute("data-board-positions-json")) ?? "{}"));
  const importItem = await command(page, world, "openImportSnapshot", "Import");
  await importItem.waitFor({ timeout: 15_000 });
  await pickFile(page, importItem, file);

  const label = fixture.wire.partKind.label;
  const row = page.getByText(label, { exact: true }).filter({ visible: true }).first();
  if (!await row.isVisible()) {
    await page.locator('button[data-slot="panel-tab-button"][id="framework.panel.catalogue"]:visible').first().click({ timeout: 15_000 });
  }
  await row.waitFor({ timeout: 30_000 });
  const afterImport = Object.keys(JSON.parse((await board.getAttribute("data-board-positions-json")) ?? "{}"));
  assert.deepEqual(afterImport.sort(), baseline.slice().sort(), "The catalog import must preserve the board");
  await row.click();
  const placed = await page.waitForFunction(({ baseline, boardSelector, worldSelector, primaryMesh, retainedMesh }) => {
    const world = document.querySelector(worldSelector);
    const board = document.querySelector(boardSelector);
    const positions = JSON.parse(board?.getAttribute("data-board-positions-json") ?? "{}");
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as {
      id: string; meshId: string; scale: number[]; rotation: number[]; provisional?: boolean;
    }[];
    const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url?: string }[];
    return instances.find(part => !baseline.includes(part.id) && part.id in positions && !part.provisional &&
      meshes.some(entry => entry.id === part.meshId && (entry.url === primaryMesh || entry.url === retainedMesh)));
  }, { baseline, boardSelector, worldSelector, primaryMesh, retainedMesh }, { timeout: 30_000 });
  const instance = await placed.jsonValue();
  assert.ok(instance);
  const { scale, rotation } = instance;
  assert.deepEqual(scale, fixture.placement.scale);
  const component = Math.SQRT1_2;
  for (const [index, target] of [0, 0, component, component].entries()) {
    assert.ok(Math.abs(rotation[index] - target) < 1e-12, "Puzzle must place the authored rotation");
  }
  const rendering = world.locator('[data-slot="world-mesh-failed"]');
  await rendering.waitFor({ state: "attached", timeout: 20_000 });
  await world.getByRole("progressbar", { name: "Loading meshes" }).waitFor({ state: "hidden", timeout: 30_000 });
  assert.equal(await rendering.getAttribute("data-failed-meshes"), "0");
  assert.deepEqual(errors, []);
  console.log("Puzzle 5D picked the downloaded ZIP and placed the imported kind in both views with its original GLB, rotation and scale");
}

const consumer = process.env.SEMIO_PUZZLE_CATALOG_CONSUMER ? new URL(process.env.SEMIO_PUZZLE_CATALOG_CONSUMER) : undefined;
if (consumer) {
  assert.ok(archiveMode && meshUrl && ["localhost", "127.0.0.1", "[::1]"].includes(consumer.hostname));
  assert.notEqual(consumer.origin, origin.origin, "The Puzzle adopter must have separate origin storage");
}

const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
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
      const primary = attachments.get(attachment.member);
      assert.ok(primary);
      const puzzle = await context.newPage();
      await verifyPuzzleImport(puzzle, consumer, {
        name: completed.suggestedFilename(), mimeType: "application/zip", buffer: bytes,
      }, primary);
    }
  } finally { await context.close(); }
} finally { await browser.close(); }
