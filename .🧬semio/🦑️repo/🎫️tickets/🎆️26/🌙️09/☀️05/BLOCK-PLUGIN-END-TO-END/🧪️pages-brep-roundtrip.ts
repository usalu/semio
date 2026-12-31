import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { chromium, type Locator, type Page } from "playwright";
import gltfValidator from "gltf-validator";
import { type Mesh, Vector3 } from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { verifyThroughHoleTriangles } from "./🧪️brep-through-hole-oracle.mjs";
import { verifyWindowBrepLines } from "./🧪️brep-window-linework-oracle.mjs";
import { verifyExactSimplexBrepLines, verifyTetrahedronTriangles } from "./🧪️brep-tetrahedron-oracle.mjs";
import { catalogBrep3dKind } from "./🧪️puzzle3d-brep-catalog.ts";
import { verifyBrepOffline } from "./🧪️browser-raw-brep-offline.ts";
import { watchRawBrepPreview } from "./🧪️browser-brep-pending.ts";

const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const puzzle3dText = process.env.SEMIO_BREP_PUZZLE3D_CONSUMER;
const puzzle3d = puzzle3dText ? new URL(puzzle3dText) : undefined;
if (puzzle3d) assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(puzzle3d.hostname));
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️carrier-boundaries.json", "utf8"));
const solidFixturePath = "✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-solid";
const solidFixture = JSON.parse(await readFile(solidFixturePath + "/🔣️.json", "utf8"));
const pack = await readFile(solidFixturePath + "/🎒️.pack.semio");
assert.equal(createHash("sha256").update(pack).digest("hex"), solidFixture.portablePackSha256);
function makeCarrier(name: string) {
  const sourceId = Buffer.from(name, "utf8");
  const header = Buffer.alloc(13);
  header.write("SBRP", "ascii");
  header.set([1, 2, 2], 4);
  header.writeUInt16LE(sourceId.length, 7);
  header.writeUInt32LE(pack.length, 9);
  return Buffer.concat([header, sourceId, pack]);
}

const throughHolePath = process.env.SEMIO_BREP_THROUGH_HOLE_CARRIER;
const tetraPcurvePath = process.env.SEMIO_BREP_TETRA_PCURVE_CARRIER;
const periodicPath = process.env.SEMIO_BREP_PERIODIC_CARRIER;
const spherePath = process.env.SEMIO_BREP_SPHERE_CARRIER;
const openFacePath = process.env.SEMIO_BREP_OPEN_FACE_CARRIER;
const dropOriginal = process.env.SEMIO_BREP_DROP === "1";
const meshFixture = process.env.SEMIO_BREP_IMPORT_GLB === "1" ?
  JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-imported-mesh/🔣️.json", "utf8")) : undefined;
assert.ok([throughHolePath, periodicPath, spherePath, openFacePath, tetraPcurvePath].filter(Boolean).length <= 1, "A fixture run accepts one native carrier");
const nativeCarrier = throughHolePath || periodicPath || spherePath || openFacePath || tetraPcurvePath;
const rawOffline = process.env.SEMIO_BREP_RAW_OFFLINE === "1";
assert.ok(!(meshFixture && (nativeCarrier || dropOriginal)), "A mesh import uses the portable inline source fixture");
assert.ok(!rawOffline || (!meshFixture && !nativeCarrier && !dropOriginal && !puzzle3d), "The offline original check requires the default raw picker fixture");
const cases = throughHolePath || periodicPath || openFacePath ? JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-admission/🔣️.json", "utf8")) : undefined;
const perforated = throughHolePath ? cases.throughHole : undefined;
const periodic = periodicPath ? cases.periodicCylinder : undefined;
const sphere = spherePath ? JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🧪️tests/🧫️fixtures/🧊️brep-sphere/🔣️.json", "utf8")).completeSphere : undefined;
const tetraPcurve = tetraPcurvePath ? JSON.parse(await readFile("✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🔣️tetra-pcurve.json", "utf8")) : undefined;
const sourceName = tetraPcurve ? tetraPcurve.sourceId : openFacePath ? "triangle-source" : meshFixture ? meshFixture.sourceId : sphere ? "Sphere" : periodic ? "Cylinder" : perforated ? "Window" : "Panel";
const carrier = nativeCarrier ? await readFile(nativeCarrier) : makeCarrier(sourceName);
const exportName = sourceName + ".sbrep";

function largeGlb(attachment: Buffer, model: { positions: number[][]; indices: number[]; attachmentOffset: number }) {
  const { positions, indices, attachmentOffset } = model;
  const positionBytes = positions.length * 12;
  const indexBytes = indices.length * 2;
  const extent = attachmentOffset + attachment.length;
  const binary = Buffer.alloc(Math.ceil(extent / 4) * 4);
  positions.flat().forEach((value, index) => binary.writeFloatLE(value, 4 * index));
  indices.forEach((value, index) => binary.writeUInt16LE(value, positionBytes + 2 * index));
  attachment.copy(binary, attachmentOffset);
  const bytes = Buffer.from(JSON.stringify({
    asset: { version: "2.0" },
    extensionsUsed: ["SEMIO_brep"],
    extensions: { SEMIO_brep: { bufferView: 2 } },
    buffers: [{ byteLength: extent }],
    bufferViews: [
      { buffer: 0, byteLength: positionBytes, target: 34962 },
      { buffer: 0, byteOffset: positionBytes, byteLength: indexBytes, target: 34963 },
      { buffer: 0, byteOffset: attachmentOffset, byteLength: attachment.length },
    ],
    accessors: [
      { bufferView: 0, componentType: 5126, count: positions.length, type: "VEC3",
        min: [0, 1, 2].map(axis => Math.min(...positions.map(row => row[axis]))),
        max: [0, 1, 2].map(axis => Math.max(...positions.map(row => row[axis]))) },
      { bufferView: 1, componentType: 5123, count: indices.length, type: "SCALAR",
        min: [Math.min(...indices)], max: [Math.max(...indices)] },
    ],
    meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }],
    nodes: [{ mesh: 0 }], scenes: [{ nodes: [0] }], scene: 0,
  }));
  const metadata = Buffer.alloc(Math.ceil(bytes.length / 4) * 4, 32);
  bytes.copy(metadata);
  const header = Buffer.alloc(20);
  header.write("glTF"); header.writeUInt32LE(2, 4); header.writeUInt32LE(28 + metadata.length + binary.length, 8);
  header.writeUInt32LE(metadata.length, 12); header.write("JSON", 16);
  const binaryHeader = Buffer.alloc(8);
  binaryHeader.writeUInt32LE(binary.length); binaryHeader.write("BIN", 4);
  return Buffer.concat([header, metadata, binaryHeader, binary]);
}

const importedGlb = meshFixture ? largeGlb(carrier, meshFixture) : undefined;
if (nativeCarrier) {
  assert.ok(carrier.readUInt32LE(9) <= fixture.inlinePackLimit);
  assert.deepEqual([...carrier.subarray(0, 7)], openFacePath || tetraPcurve ? [83, 66, 82, 80, 1, 2, 2] : [83, 66, 82, 80, 1, 1, 2]);
  assert.equal(carrier.toString("utf8", 13, 13 + carrier.readUInt16LE(7)), sourceName);
  assert.equal(13 + carrier.readUInt16LE(7) + carrier.readUInt32LE(9), carrier.length);
}
const worldSelector = '[data-surface-id="window:block3d-world"]';

async function command(page: Page, world: Locator, id: string, search: string) {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill(search);
  return dialog.locator(`[data-command-item-id$=".${id}"]`);
}

async function scene(world: Locator) {
  return world.evaluate(node => ({
    meshes: JSON.parse(node.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[],
    instances: JSON.parse(node.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string }[],
  }));
}

async function assertAttachedPreview(url: string) {
  assert.ok(url.startsWith("data:model/gltf-binary;base64,"));
  const bytes = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
  assert.equal(bytes.toString("ascii", 0, 4), "glTF");
  if (importedGlb) assert.deepEqual(bytes, importedGlb);
  const report = await gltfValidator.validateBytes(bytes, { uri: "preview.glb" });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues.messages));
  const jsonEnd = 20 + bytes.readUInt32LE(12);
  const json = JSON.parse(bytes.toString("utf8", 20, jsonEnd));
  assert.ok(json.extensionsUsed.includes("SEMIO_brep"));
  const mesh = json.meshes[0].primitives[0];
  const triangleCount = openFacePath ? 1 : meshFixture ? meshFixture.indices.length / 3 : sphere ? sphere.expectedTriangles : periodic ? periodic.solidTriangles : perforated ? perforated.faces.reduce((count: number, face: { vertices: number[]; holes?: number[][] }) => {
    const holes = face.holes ?? [];
    return count + face.vertices.length + holes.reduce((total, ring) => total + ring.length + 2, 0) - 2;
  }, 0) : solidFixture.topology.faces.length;
  assert.equal(json.accessors[mesh.indices].count, triangleCount * 3);
  const attachment = json.bufferViews[json.extensions.SEMIO_brep.bufferView];
  const start = jsonEnd + 8 + (attachment.byteOffset ?? 0);
  assert.deepEqual(bytes.subarray(start, start + attachment.byteLength), carrier);
  if (perforated) verifyWindowBrepLines(bytes, json, jsonEnd + 8, carrier);
  if (!meshFixture && (!nativeCarrier || tetraPcurve)) {
    verifyExactSimplexBrepLines(bytes, json, jsonEnd + 8, solidFixture.expected.previewVerticesMetresYUp);
  }
  if (openFacePath) {
    const expected = cases.positions.map(([x, y, z]: number[]) => [x * 0.001, z * 0.001, -y * 0.001]);
    verifyExactSimplexBrepLines(bytes, json, jsonEnd + 8, expected);
  }
  if (!meshFixture) {
    const gltf = await new GLTFLoader().parseAsync(Uint8Array.from(bytes).buffer, "");
    const rendered = gltf.scene.getObjectsByProperty("isMesh", true);
    assert.equal(rendered.length, 1);
    const geometry = (rendered[0] as Mesh).geometry;
    assert.ok(geometry.index);
    const positions = geometry.getAttribute("position");
    const indices = geometry.index;
    const triangles = Array.from({ length: indices.count / 3 }, (_, triangle) =>
      [0, 1, 2].map(corner => new Vector3().fromBufferAttribute(positions, indices.getX(triangle * 3 + corner))));
    if (openFacePath) {
      assert.equal(positions.count, 3);
      const expected = cases.positions.map(([x, y, z]: number[]) => new Vector3(x * 0.001, z * 0.001, -y * 0.001));
      assert.ok(expected.every((point: Vector3) => triangles[0].some(vertex => vertex.distanceTo(point) < 1e-8)));
      const [a, b, c] = triangles[0];
      const normal = b.clone().sub(a).cross(c.clone().sub(a)).normalize();
      assert.ok(normal.distanceTo(new Vector3(0, 1, 0)) < 1e-6);
      const normals = geometry.getAttribute("normal"); assert.equal(normals.count, 3);
      for (let i = 0; i < normals.count; i++) assert.ok(new Vector3().fromBufferAttribute(normals, i).distanceTo(normal) < 1e-6);
    }
    if (sphere) {
      assert.equal(positions.count, sphere.expectedVertices);
      const normals = geometry.getAttribute("normal");
      const [x, y, z] = sphere.center;
      const center = new Vector3(x, z, -y);
      for (let i = 0; i < positions.count; i++) {
        const radial = new Vector3().fromBufferAttribute(positions, i).sub(center);
        assert.ok(Math.abs(radial.length() - sphere.radius) < 1e-7);
        assert.ok(radial.normalize().dot(new Vector3().fromBufferAttribute(normals, i)) > 0.99999);
      }
      const edges = new Map<string, number>();
      for (let row = 0; row < indices.count; row += 3) {
        const face = [0, 1, 2].map(corner => indices.getX(row + corner));
        for (let corner = 0; corner < 3; corner++) {
          const a = face[corner];
          const b = face[(corner + 1) % 3];
          const edge = JSON.stringify([Math.min(a, b), Math.max(a, b)]);
          edges.set(edge, (edges.get(edge) ?? 0) + 1);
        }
      }
      assert.equal(positions.count - edges.size + triangles.length, 2);
      assert.ok([...edges.values()].every(count => count === 2));
      const volume = triangles.reduce((sum, points) => {
        const [a, b, c] = points.map(point => point.clone().sub(center));
        return sum + a.dot(b.cross(c)) / 6;
      }, 0);
      assert.ok(Math.abs(volume - sphere.analyticVolume) < sphere.analyticVolume * sphere.maximumRelativeVolumeError);
    }
    if (!nativeCarrier || tetraPcurve) verifyTetrahedronTriangles(triangles, solidFixture.expected);
    if (perforated) verifyThroughHoleTriangles(triangles, perforated.expectedVolume);
    if (periodic) {
      assert.equal(positions.count, periodic.solidVertices);
      const sideTriangles = periodic.subdivisions * 2;
      assert.ok(Array.from({ length: sideTriangles }, (_, row) => [0, 1, 2].map(corner => indices.getX(row * 3 + corner)))
        .some(face => face.includes(0) && face.includes(periodic.sideVertices - 2)));
      const actual = triangles.reduce((volume, [a, b, c]) => volume + a.dot(b.clone().cross(c)) / 6, 0);
      const expected = Math.PI * periodic.radius ** 2 * (periodic.height[1] - periodic.height[0]);
      assert.ok(Math.abs(actual - expected) < expected * 0.02);
    }
  }
}

async function chooseFile(page: Page, item: Locator) {
  const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
  const blocked = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true })
    .waitFor({ state: "visible", timeout: 8000 }).then(() => true, () => false);
  await item.click();
  const first = await Promise.race([chooser.then(value => ({ value })), blocked.then(retry => ({ retry }))]);
  if ("retry" in first && first.retry) await page.getByRole("button", { name: "Try again", exact: true }).click();
  return "value" in first ? first.value : await chooser;
}

async function pick(page: Page, world: Locator, bytes: Buffer, name = exportName) {
  const mesh = importedGlb !== undefined;
  const item = await command(page, world, mesh ? "openImportMesh" : "openImportBrep", mesh ? "Import Mesh" : "Import Semio BRep");
  await item.waitFor({ timeout: 15_000 });
  const dialog = await chooseFile(page, item);
  assert.match(await dialog.element().getAttribute("accept") ?? "", mesh ? /(^|,)\.glb(,|$)/ : /(^|,)\.sbrep(,|$)/);
  await dialog.setFiles({ name, mimeType: "application/octet-stream", buffer: bytes });
}

async function downloadOriginal(page: Page, world: Locator, name: string, original: Buffer) {
  const item = await command(page, world, "exportBrepSource", "Export Semio BRep");
  await item.waitFor({ timeout: 15_000 });
  const download = page.waitForEvent("download", { timeout: 25_000 });
  await item.click();
  const completed = await download;
  assert.equal(completed.suggestedFilename(), name);
  const stream = await completed.createReadStream();
  assert.ok(stream);
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  assert.deepEqual(Buffer.concat(chunks), original);
}

async function startEmptyBlock(page: Page, world: Locator) {
  await world.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await palette.getByRole("combobox").fill("Documents");
  await palette.locator('[data-command-item-id="documents.show"]').click({ timeout: 15_000 });
  const library = page.locator("[data-semio-document-library]");
  await library.locator('[data-semio-document-id]').first().waitFor({ timeout: 30_000 });
  await library.locator('[data-semio-action="create"]').click({ timeout: 15_000 });
  await library.waitFor({ state: "hidden", timeout: 30_000 });
  await world.locator("canvas").first().waitFor({ timeout: 45_000 });
  await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 30_000 });
  await page.locator("[data-semio-document-opening]").waitFor({ state: "hidden", timeout: 30_000 });
}

async function verifyPuzzle3dBrep(page: Page, world: Locator, destination: URL, previewUrl: string) {
  const exportItem = await command(page, world, "exportPuzzleCatalog", "Export Puzzle Catalog");
  await exportItem.waitFor({ timeout: 15_000 });
  const pending = page.waitForEvent("download", { timeout: 30_000 });
  await exportItem.click();
  const download = await pending;
  const stream = await download.createReadStream();
  assert.ok(stream);
  const chunks: Buffer[] = [];
  for await (const chunk of stream) chunks.push(Buffer.from(chunk));
  const file = Buffer.concat(chunks);
  const { id, label, isZip, preview } = catalogBrep3dKind(file, previewUrl);
  const name = download.suggestedFilename();

  const puzzle = await page.context().newPage();
  const errors: string[] = [];
  puzzle.on("pageerror", error => errors.push(error.message));
  destination.searchParams.set("plugin", "puzzle3d");
  assert.ok((await puzzle.goto(destination.href))?.ok());
  const selector = '[data-slot="window"][id="puzzle3d-main"] [data-instances-json]';
  const puzzleWorld = puzzle.locator(selector).first();
  await puzzleWorld.locator("canvas").first().waitFor({ timeout: 45_000 });
  await puzzle.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await puzzle.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
  const baseline = (await scene(puzzleWorld)).instances.map(instance => instance.id);
  const open = await command(puzzle, puzzleWorld, "openImportSnapshot", "Import");
  await open.waitFor({ timeout: 15_000 });
  const chooser = await chooseFile(puzzle, open);
  await chooser.setFiles({ name, mimeType: isZip ? "application/zip" : "application/json", buffer: file });

  const row = puzzle.locator('[role="treeitem"][data-ui-node-key=' + JSON.stringify(id) + ']:visible');
  if (!await row.isVisible()) {
    await puzzle.locator('button[data-slot="panel-tab-button"][id="framework.panel.catalogue"]:visible').first().click({ timeout: 15_000 });
  }
  await row.waitFor({ timeout: 30_000 });
  assert.equal(await row.count(), 1);
  assert.ok((await row.innerText()).includes(label));
  assert.deepEqual((await scene(puzzleWorld)).instances.map(instance => instance.id).sort(), baseline.slice().sort());
  await row.click();
  await puzzle.waitForFunction(async ({ selector, baseline, previewUrl, preview }) => {
    const world = document.querySelector(selector);
    const meshes = JSON.parse(world?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
    const instances = JSON.parse(world?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string; provisional?: boolean }[];
    for (const mesh of meshes) {
      if (!instances.some(instance => !baseline.includes(instance.id) && !instance.provisional && instance.meshId === mesh.id)) continue;
      if (mesh.url === previewUrl) return true;
      if (!mesh.url.startsWith("blob:")) continue;
      try {
        const response = await fetch(mesh.url);
        if (!response.ok) continue;
        const actual = new Uint8Array(await response.arrayBuffer());
        if (actual.length === preview.length && actual.every((byte, i) => byte === preview[i])) return true;
      } catch {
        continue;
      }
    }
    return false;
  }, { selector, baseline, previewUrl, preview: [...preview] }, { timeout: 30_000 });
  assert.deepEqual(errors, []);
  console.log("Puzzle3D picked the exact Block3D catalog and placed the original BRep preview GLB");
}

const browser = await chromium.launch({ channel: process.argv[3] });
try {
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    assert.ok((await page.goto(new URL("/block3d/", origin).href))?.ok());
    const world = page.locator(`${worldSelector}:visible`).first();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });

    if (puzzle3d) await startEmptyBlock(page, world);
    const before = await scene(world);
    if (puzzle3d) {
      assert.deepEqual(before.instances, [], "the new Block document must have no drawable instances before BRep import");
      assert.deepEqual(before.meshes, [], "the new Block document must have no preview meshes before BRep import");
    }
    const finishPending = process.env.SEMIO_EXPECT_RAW_BREP_PENDING_PREVIEW === "1" && !importedGlb
      ? await watchRawBrepPreview(world, before.instances.map(row => row.id))
      : undefined;
    let pickerCount = 0;
    const countPicker = () => { pickerCount++; };
    if (dropOriginal) {
      page.on("filechooser", countPicker);
      await world.locator("canvas").first().evaluate((canvas, { name, bytes }) => {
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(new File([Uint8Array.from(bytes)], name, { type: "application/octet-stream" }));
        const { x, y, width, height } = canvas.getBoundingClientRect();
        const event = { bubbles: true, cancelable: true, composed: true, dataTransfer, clientX: x + width / 2, clientY: y + height / 2 };
        canvas.dispatchEvent(new DragEvent("dragover", event));
        canvas.dispatchEvent(new DragEvent("drop", event));
      }, { name: exportName, bytes: [...carrier] });
    } else await pick(page, world, importedGlb ?? carrier, importedGlb ? sourceName + ".glb" : exportName);
    await page.waitForFunction(({ selector, old }) => {
      const node = document.querySelector(selector);
      const meshes = JSON.parse(node?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
      const instances = JSON.parse(node?.getAttribute("data-instances-json") ?? "[]") as { meshId: string }[];
      return meshes.some(mesh => !old.includes(mesh.url) && mesh.url.startsWith("data:model/gltf-binary;base64,") &&
        instances.some(instance => instance.meshId === mesh.id));
    }, { selector: worldSelector, old: before.meshes.map(mesh => mesh.url) }, { timeout: 45_000 });
    await finishPending?.();
    const after = await scene(world);
    const added = after.meshes.filter(mesh => !before.meshes.some(item => item.url === mesh.url));
    assert.equal(added.length, 1);
    assert.equal(after.instances.filter(instance => instance.meshId === added[0].id).length, 1);
    await assertAttachedPreview(added[0].url);

    await downloadOriginal(page, world, exportName, carrier);
    if (puzzle3d) await verifyPuzzle3dBrep(page, world, puzzle3d, added[0].url);
    if (dropOriginal) {
      assert.equal(pickerCount, 0, "a drop must not open another chooser");
      page.off("filechooser", countPicker);
    }

    if (!nativeCarrier && !importedGlb && !dropOriginal) {
      await pick(page, world, Buffer.alloc(0), "Empty.sbrep");
      await page.getByText("“Empty.sbrep” is empty. Choose a file that contains data.", { exact: true }).waitFor({ timeout: 15_000 });
      assert.deepEqual(await scene(world), after);
      await pick(page, world, Buffer.alloc(64 * 1024), "Oversized.sbrep");
      await page.getByText("“Oversized.sbrep” was not imported. The original-file limit for this import is 5,133 bytes. Choose a smaller original file.", { exact: true }).waitFor({ timeout: 15_000 });
      assert.deepEqual(await scene(world), after);

      const malformed = Buffer.from(carrier);
      malformed[0] = 0;
      await pick(page, world, malformed, "Malformed.sbrep");
      await page.getByText("“Malformed.sbrep” could not be imported. Check that the file uses a supported format.", { exact: true }).waitFor({ timeout: 15_000 });
      assert.deepEqual(await scene(world), after);

      const secondCarrier = makeCarrier("PanelSecond");
      await pick(page, world, secondCarrier, "PanelSecond.sbrep");
      await page.waitForFunction(({ selector, count }) => {
        const node = document.querySelector(selector);
        return JSON.parse(node?.getAttribute("data-instances-json") ?? "[]").length === count;
      }, { selector: worldSelector, count: after.instances.length + 1 }, { timeout: 45_000 });
      const second = (await scene(world)).instances.find(instance => !after.instances.some(existing => instance.id === existing.id));
      assert.ok(second);

      let ambiguousDownloads = 0;
      const countDownload = () => { ambiguousDownloads++; };
      page.on("download", countDownload);
      const ambiguous = await command(page, world, "exportBrepSource", "Export Semio BRep");
      await ambiguous.click({ timeout: 15_000 });
      await page.getByText("Select one representation with an original Semio BRep source to export.", { exact: true }).waitFor({ timeout: 15_000 });
      page.off("download", countDownload);
      assert.equal(ambiguousDownloads, 0);

      const row = page.locator(`[role="treeitem"][data-ui-node-key=${JSON.stringify(`surface:${second.id}`)}]:visible`);
      if (!await row.count()) {
        const panel = /^(Artifact|Document)$/;
        await page.getByRole("treeitem", { name: panel }).or(page.getByRole("button", { name: panel })).first().click({ timeout: 10_000 });
        const collapsed = page.locator('[role="treeitem"][data-ui-node-key="block3d-play-document.representations"][aria-expanded="false"]');
        if (await collapsed.count()) await collapsed.click();
      }
      await row.click({ timeout: 15_000 });
      await row.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 15_000 });
      await downloadOriginal(page, world, "PanelSecond.sbrep", secondCarrier);
    }
    assert.deepEqual(errors, []);
    console.log(`Block 3D imported and downloaded ${exportName} with an independently validated preview`);
  } finally { await context.close(); }
  if (rawOffline) await verifyBrepOffline(browser, worldSelector, async page => {
    assert.ok((await page.goto(new URL("/block3d/", origin).href))?.ok());
    await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
    await page.locator("[data-semio-document-switch]").waitFor({ state: "hidden", timeout: 45_000 });
    const world = page.locator(`${worldSelector}:visible`).first();
    await world.locator("canvas").first().waitFor({ timeout: 45_000 });
    return world;
  }, async (page, world) => {
    await world.focus();
    await page.keyboard.press("ControlOrMeta+P");
    const palette = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
    await palette.getByRole("combobox").fill("Documents");
    await palette.locator('[data-command-item-id="documents.show"]').click({ timeout: 15_000 });
    const library = page.locator("[data-semio-document-library]");
    await library.waitFor({ timeout: 30_000 });
    return library;
  }, async (page, world) => {
    await pick(page, world, carrier);
    await page.waitForFunction(selector => {
      const view = document.querySelector(selector);
      const meshes = JSON.parse(view?.getAttribute("data-meshes-json") ?? "[]") as { id: string; url: string }[];
      const instances = JSON.parse(view?.getAttribute("data-instances-json") ?? "[]") as { id: string; meshId: string }[];
      return instances.length === 1 && meshes.some(mesh => mesh.id === instances[0].meshId && mesh.url.startsWith("data:model/gltf-binary;base64,"));
    }, worldSelector, { timeout: 45_000 });
    const result = await scene(world);
    assert.equal(result.instances.length, 1);
    const instance = result.instances[0], mesh = result.meshes.find(row => row.id === instance.meshId);
    assert.ok(mesh);
    await assertAttachedPreview(mesh.url);
    return { id: instance.id, url: mesh.url };
  }, (page, world) => downloadOriginal(page, world, exportName, carrier));
} finally { await browser.close(); }
