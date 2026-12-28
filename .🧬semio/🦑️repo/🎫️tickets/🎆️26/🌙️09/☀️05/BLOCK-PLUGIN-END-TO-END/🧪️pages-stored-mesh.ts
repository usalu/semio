import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { chromium, type Locator, type Page } from "playwright";
import { Mesh } from "three";
import { blake3 } from "@noble/hashes/blake3.js";
import { unzipSync, zipSync } from "fflate";
import { block3dSnapshotFromJsonText, block3dSnapshotToJsonText } from "../../../../../../../✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🔣️json/🟦️.ts";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { decodePortableDocumentArchive } from "../../../../../../../🧰️framework/🔨️modules/🗃️portable-document-archive/🟦️.ts";
import fixture from "./🔣️stored-mesh-release.json" with { type: "json" };

const vertexCount = fixture.columns * fixture.rows * 3;
const componentCount = vertexCount * 3;

function modelBytes(): Buffer {
  const positions = Buffer.alloc(componentCount * Float32Array.BYTES_PER_ELEMENT);
  let offset = 0;
  for (let y = 0; y < fixture.rows; y++) {
    for (let x = 0; x < fixture.columns; x++) {
      const z = (x + y) % 4;
      for (const component of [x, y, z, x + 0.5, y, z, x, y + 0.5, z]) {
        offset = positions.writeFloatLE(component, offset);
      }
    }
  }
  const header = Buffer.from(JSON.stringify({
    asset: { version: "2.0" },
    buffers: [{ byteLength: positions.length }],
    bufferViews: [{ buffer: 0, byteLength: positions.length, target: 34962 }],
    accessors: [{
      bufferView: 0, componentType: 5126, count: vertexCount, type: "VEC3",
      min: [0, 0, 0], max: [fixture.columns - 0.5, fixture.rows - 0.5, 3],
    }],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }],
    nodes: [{ mesh: 0 }], scenes: [{ nodes: [0] }], scene: 0,
  }));
  const json = Buffer.concat([header, Buffer.alloc((4 - header.length % 4) % 4, 0x20)]);
  const glb = Buffer.alloc(28 + json.length + positions.length);
  glb.write("glTF");
  glb.writeUInt32LE(2, 4);
  glb.writeUInt32LE(glb.length, 8);
  glb.writeUInt32LE(json.length, 12);
  glb.writeUInt32LE(0x4e4f534a, 16);
  json.copy(glb, 20);
  glb.writeUInt32LE(positions.length, 20 + json.length);
  glb.writeUInt32LE(0x004e4942, 24 + json.length);
  positions.copy(glb, 28 + json.length);
  return glb;
}

async function inspectGeometry(bytes: ArrayBuffer) {
  const model = await new GLTFLoader().parseAsync(bytes, "");
  const meshes = model.scene.getObjectsByProperty("isMesh", true);
  assert.equal(meshes.length, 1);
  const position = (meshes[0] as Mesh).geometry.getAttribute("position");
  const index = (meshes[0] as Mesh).geometry.index;
  assert.equal(index?.count ?? position.count, vertexCount);
  let vertex = 0;
  for (let y = 0; y < fixture.rows; y++) {
    for (let x = 0; x < fixture.columns; x++) {
      const z = (x + y) % 4;
      for (const [px, py, pz] of [[x, y, z], [x + 0.5, y, z], [x, y + 0.5, z]]) {
        const positionIndex = index?.getX(vertex) ?? vertex;
        assert.equal(position.getX(positionIndex), px);
        assert.equal(position.getY(positionIndex), py);
        assert.equal(position.getZ(positionIndex), pz);
        vertex += 1;
      }
    }
  }
}

type BlockRoute = keyof typeof fixture.catalog.routes;
type FilePick = { name: string; mimeType: string; buffer: Buffer };

function referenceOf(bytes: Uint8Array) {
  const links: Uint8Array[] = [];
  for (let at = 0; at < bytes.length; at += 65_536) links.push(blake3(bytes.subarray(at, at + 65_536)));
  const root = links.length === 1 ? links[0] : blake3(Buffer.concat(links));
  return `semio-blob:${Buffer.from(root).toString("hex")}:${bytes.length}b`;
}

async function catalogSource(route: BlockRoute): Promise<FilePick> {
  const { id, label } = fixture.catalog;
  const root = "✏️s/🔌️plugins/🧱️block";
  const three = `${root}/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any`;
  let text: string;
  if (route === "block3d") {
    const source = JSON.parse(await readFile(`${three}/🧪️tests/🧫️fixtures/🧬️mutations/📃️change-object-kind-description/🧪️rewrites/🔣️.before.json`, "utf8"));
    const { source: catalogue } = JSON.parse(await readFile(`${three}/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json`, "utf8"));
    Object.assign(source, {
      objectKind: { ...catalogue.objectKind, id, label, variant: null },
      representations: [], vortices: catalogue.vortices, attributes: catalogue.attributes,
      authors: catalogue.authors, compatibility: catalogue.compatibility,
    });
    text = block3dSnapshotToJsonText(await block3dSnapshotFromJsonText(JSON.stringify(source)));
  } else {
    const { source } = JSON.parse(await readFile(`${root}/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json`, "utf8"));
    Object.assign(source, { representations: [], partKind: { ...source.partKind, id, label, variant: null } });
    const word = (value: number) => {
      const bytes = Buffer.alloc(8);
      bytes.writeDoubleBE(value);
      return { bits: bytes.toString("hex") };
    };
    const encode = (row: Record<string, unknown>, fields: readonly string[]) => {
      for (const key of fields) {
        const value = row[key];
        if (typeof value === "number") row[key] = word(value);
        else if (Array.isArray(value)) row[key] = value.map(word);
      }
    };
    encode(source.part2d, ["radius", "width", "height"]);
    encode(source.part3d, ["orientation", "scale"]);
    encode(source.camera2d, ["x", "y", "zoom"]);
    encode(source.camera3d, ["zoom", "position", "target"]);
    for (const grip of source.grips) encode(grip, ["angle", "radius2d", "radius3d", "position", "direction"]);
    text = JSON.stringify(source);
  }
  return { name: `stored-grid.${route}.json`, mimeType: "application/json", buffer: Buffer.from(text) };
}

function checkCatalogArchive(file: FilePick, route: BlockRoute, expected: Uint8Array) {
  assert.match(file.name, /\.puzzle-catalog\.zip$/);
  assert.ok(file.buffer.length <= 16 * 1024 * 1024);
  const members = unzipSync(file.buffer);
  const member = fixture.catalog.member;
  assert.deepEqual(Object.keys(members).sort(), ["catalog.json", member].sort());
  assert.deepEqual(Buffer.from(members[member]!), Buffer.from(expected));
  const manifest = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(members["catalog.json"]!));
  const kind = route === "block3d" ? manifest.objectKinds[0] : manifest.partKind;
  assert.equal(kind.id, fixture.catalog.id);
  assert.equal(kind.label, fixture.catalog.label);
  const rows = route === "block3d" ? kind.representations : manifest.representations;
  assert.equal(rows.length, 1);
  assert.equal(rows[0].url, `semio-catalog:${member}`);
}

async function localPuzzleCatalogOracle(route: BlockRoute, model: Uint8Array) {
  const source = JSON.parse((await catalogSource(route)).buffer.toString("utf8"));
  const kind = route === "block3d" ? source.objectKind : source.partKind;
  assert.equal(kind.id, fixture.catalog.id);
  assert.equal(kind.label, fixture.catalog.label);
  assert.deepEqual(source.representations, []);
  const rows = [{ url: `semio-catalog:${fixture.catalog.member}` }];
  const valid = route === "block3d" ? { objectKinds: [{ ...kind, representations: rows }] } : { partKind: kind, representations: rows };
  const manifest = (value: object, bytes: Uint8Array = model): FilePick => ({
    name: "stored-grid.puzzle-catalog.zip", mimeType: "application/zip",
    buffer: Buffer.from(zipSync({ "catalog.json": Buffer.from(JSON.stringify(value)), [fixture.catalog.member]: bytes }, { level: 0 })),
  });
  checkCatalogArchive(manifest(valid), route, model);
  const wrong = Uint8Array.from(model);
  wrong[wrong.length - 1] ^= 1;
  assert.throws(() => checkCatalogArchive(manifest(valid, wrong), route, model));
  rows[0]!.url = referenceOf(model);
  assert.throws(() => checkCatalogArchive(manifest(valid), route, model));
}

async function command(page: Page, world: Locator, label: string, verb: string) {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await palette.getByRole("combobox").fill(label);
  return palette.locator(`[data-command-item-id$=".${verb}"]`);
}

async function chooseFile(page: Page, action: Locator, file: FilePick) {
  await action.waitFor({ timeout: 15_000 });
  const chooser = page.waitForEvent("filechooser", { timeout: 25_000 });
  void chooser.catch(() => undefined);
  const retry = page.getByRole("button", { name: "Try again", exact: true })
    .waitFor({ timeout: 8_000 }).then(() => true, () => false);
  await action.click();
  const required = await Promise.race([chooser.then(() => false), retry]);
  if (required) await page.getByRole("button", { name: "Try again", exact: true }).click();
  await (await chooser).setFiles(file);
}

async function ready(page: Page, origin: URL, route: string) {
  assert.ok((await page.goto(new URL(`/${route}/`, origin).href))?.ok());
  const world = page.locator(`[data-surface-id="window:${route}-world"]:visible`).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  return world;
}

type MeshProjection = { id: string; url: string };
async function storedMesh(page: Page, world: Locator, expected?: string): Promise<MeshProjection> {
  const surface = await world.getAttribute("data-surface-id");
  assert.ok(surface);
  const handle = await page.waitForFunction(({ surface, expected, minimumBytes }) => {
    const node = document.querySelector(`[data-surface-id="${surface}"][data-meshes-json]`);
    const meshes: MeshProjection[] = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]");
    const instances: { meshId: string }[] = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]");
    const retained = meshes.filter(mesh => {
      const url = /^semio-blob:[a-f0-9]{64}:([1-9][0-9]*)b$/.exec(mesh.url);
      return url && Number(url[1]) >= minimumBytes && (!expected || mesh.url === expected);
    });
    if (retained.length !== 1) return false;
    return instances.filter(instance => instance.meshId === retained[0].id).length === 1 && retained[0];
  }, { surface, expected, minimumBytes: fixture.minimumBytes }, { timeout: 45_000 });
  const mesh = await handle.jsonValue();
  assert.ok(mesh);
  const diagnostics = world.locator('[data-slot="world-mesh-failed"]');
  await diagnostics.waitFor({ state: "attached", timeout: 20_000 });
  await world.getByRole("progressbar", { name: "Loading meshes" }).waitFor({ state: "hidden", timeout: 30_000 });
  assert.equal(await diagnostics.getAttribute("data-failed-meshes"), "0");
  assert.ok(await world.locator("canvas").first().isVisible());
  return mesh;
}

async function download(page: Page, world: Locator, label: string, verb: string): Promise<FilePick> {
  const action = await command(page, world, label, verb);
  await action.waitFor({ timeout: 15_000 });
  const pending = page.waitForEvent("download", { timeout: 45_000 });
  void pending.catch(() => undefined);
  await action.click();
  const completed = await pending;
  const path = await completed.path();
  assert.ok(path);
  const name = completed.suggestedFilename();
  return { name, mimeType: name.endsWith(".zip") ? "application/zip" : "application/octet-stream", buffer: await readFile(path) };
}

async function consumeCatalog(page: Page, origin: URL, route: BlockRoute, file: FilePick, reference: string) {
  const fixtureRoute = fixture.catalog.routes[route];
  const destination = new URL(origin);
  destination.searchParams.set("plugin", fixtureRoute.consumer);
  assert.ok((await page.goto(destination.href))?.ok());
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  const selector = `[data-slot="window"][id="${fixtureRoute.window}"] [data-instances-json]`;
  const world = page.locator(selector).first();
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  const baseline = await world.evaluate(node =>
    JSON.parse(node.getAttribute("data-instances-json") ?? "[]").map((row: { id: string }) => row.id) as string[]);
  assert.ok(baseline.length > 0);
  await chooseFile(page, await command(page, world, "Import", "openImportSnapshot"), file);
  const row = page.getByText(fixture.catalog.label, { exact: true }).filter({ visible: true }).first();
  if (!await row.isVisible()) {
    await page.locator('button[data-slot="panel-tab-button"][id="framework.panel.catalogue"]:visible').first().click({ timeout: 15_000 });
  }
  await row.waitFor({ timeout: 30_000 });
  assert.deepEqual(await world.evaluate(node =>
    JSON.parse(node.getAttribute("data-instances-json") ?? "[]").map((entry: { id: string }) => entry.id).sort()), baseline.slice().sort());
  await row.click();
  const board = "board" in fixtureRoute ? `[data-slot="window"][id="${fixtureRoute.board}"] [data-board-positions-json]` : null;
  const placed = await page.waitForFunction(({ selector, board, baseline, reference }) => {
    const surface = document.querySelector(selector);
    const meshes: { id: string; url: string }[] = JSON.parse(surface?.getAttribute("data-meshes-json") ?? "[]");
    const instances: { id: string; meshId: string; provisional?: boolean }[] = JSON.parse(surface?.getAttribute("data-instances-json") ?? "[]");
    const mesh = meshes.find(entry => entry.url === reference);
    const positions = board === null ? null : JSON.parse(document.querySelector(board)?.getAttribute("data-board-positions-json") ?? "{}");
    return mesh && instances.find(instance => instance.meshId === mesh.id && !instance.provisional &&
      !baseline.includes(instance.id) && (positions === null || instance.id in positions));
  }, { selector, board, baseline, reference }, { timeout: 45_000 });
  assert.ok(await placed.jsonValue());
  const diagnostics = world.locator('[data-slot="world-mesh-failed"]');
  await diagnostics.waitFor({ state: "attached", timeout: 20_000 });
  await world.getByRole("progressbar", { name: "Loading meshes" }).waitFor({ state: "hidden", timeout: 30_000 });
  assert.equal(await diagnostics.getAttribute("data-failed-meshes"), "0");
}

const input = modelBytes();
assert.ok(input.length >= fixture.minimumBytes);
await inspectGeometry(Uint8Array.from(input).buffer);
const expected = referenceOf(input);
if (process.argv[2] === "--fixture-only") {
  for (const route of fixture.routes as BlockRoute[]) await localPuzzleCatalogOracle(route, input);
  console.log(JSON.stringify({ meshBytes: input.length, vertexCount, reference: expected, independentLoader: "three", catalogChecks: ["block3d", "block5d"] }));
  process.exit(0);
}

const origin = new URL(process.argv[2] ?? "");
assert.equal(origin.hostname, "127.0.0.1");
const consumers = process.env.SEMIO_STORED_MESH_PUZZLE3D || process.env.SEMIO_STORED_MESH_PUZZLE5D ? {
  block3d: new URL(process.env.SEMIO_STORED_MESH_PUZZLE3D ?? ""),
  block5d: new URL(process.env.SEMIO_STORED_MESH_PUZZLE5D ?? ""),
} : undefined;
for (const consumer of Object.values(consumers ?? {})) assert.equal(consumer.hostname, "127.0.0.1");
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  for (const route of fixture.routes as BlockRoute[]) {
    const writer = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
    const reader = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
    try {
      const errors: string[] = [];
      const page = await writer.newPage();
      page.on("pageerror", error => errors.push(error.message));
      const world = await ready(page, origin, route);
      if (consumers) await chooseFile(page, await command(page, world, "Import", "openImportSnapshot"), await catalogSource(route));
      await chooseFile(page, await command(page, world, "Import Mesh", fixture.catalog.publicPicker), {
        name: fixture.file, mimeType: "model/gltf-binary", buffer: input,
      });
      const mesh = await storedMesh(page, world, expected);
      const completed = await download(page, world, "Export", "exportArtifactDocument");
      const archive = completed.buffer;
      const portable = await decodePortableDocumentArchive(new Blob([archive]));
      const attachments = portable.files.filter(file => file.reference === mesh.url);
      assert.equal(attachments.length, 1);
      assert.equal(attachments[0].bytes.size, Number(mesh.url.split(":")[2].slice(0, -1)));
      const restored = await attachments[0]!.bytes.arrayBuffer();
      assert.deepEqual(Buffer.from(restored), input);
      await inspectGeometry(restored);

      await writer.close();
      const reopened = await reader.newPage();
      reopened.on("pageerror", error => errors.push(error.message));
      const freshWorld = await ready(reopened, origin, route);
      assert.equal(await freshWorld.evaluate((node, url) =>
        JSON.parse(node.getAttribute("data-meshes-json") ?? "[]").some((item: MeshProjection) => item.url === url), mesh.url), false);
      await chooseFile(reopened, await command(reopened, freshWorld, "Import Document", "importArtifactDocument"), {
        name: completed.name, mimeType: "application/octet-stream", buffer: archive,
      });
      assert.deepEqual(await storedMesh(reopened, freshWorld, mesh.url), mesh);
      await reopened.reload({ waitUntil: "domcontentloaded" });
      assert.deepEqual(await storedMesh(reopened, freshWorld, mesh.url), mesh);
      let catalogBytes: number | undefined;
      if (consumers) {
        const catalog = await download(reopened, freshWorld, "Export Puzzle Catalog", "exportPuzzleCatalog");
        checkCatalogArchive(catalog, route, input);
        catalogBytes = catalog.buffer.length;
        const consumer = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 } });
        try {
          const puzzle = await consumer.newPage();
          puzzle.on("pageerror", error => errors.push(error.message));
          await consumeCatalog(puzzle, consumers[route], route, catalog, mesh.url);
        } finally {
          await consumer.close();
        }
      }
      assert.deepEqual(errors, []);
      console.log(JSON.stringify({ route, points: vertexCount, reference: mesh.url, archiveBytes: archive.length, freshContext: true, reload: true, catalogBytes }));
    } finally {
      await reader.close();
      await writer.close();
    }
  }
} finally {
  await browser.close();
}
