import { installMeshReadProbe } from "./🧪️mesh-read-probe.ts";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, type Locator, type Page } from "playwright";

if (process.argv[2] === "--help") {
  console.log("Usage: bun 🧪️mesh-picker-smoke.ts <loopback-release-origin> [chromium-channel]; SEMIO_MESH_PICK_VARIANT=obj-uv selects the OBJ UV seam; gltf-shared-image checks shared textures; cancel-read tests cancellation; pending-preview holds the import read after preview");
  process.exit(0);
}
const ticket = dirname(fileURLToPath(import.meta.url));
const format = process.env.SEMIO_MESH_PICK_FORMAT ?? "obj";
assert.ok(["glb", "gltf", "obj", "stl", "ply"].includes(format));
const variant = process.env.SEMIO_MESH_PICK_VARIANT ?? "";
assert.ok(variant === "" || variant === "obj-uv" || variant === "obj-rgb" || variant === "obj-companions" || variant === "cancel-read" || variant === "pending-preview" || variant === "ply-rgb" || variant === "gltf-files" || variant === "gltf-textured" || variant === "gltf-textured-drop" || variant === "gltf-shared-image" || variant === "gltf-meshopt", "unknown mesh picker variant");
assert.ok(!variant || (variant === "ply-rgb" ? format === "ply" : variant.startsWith("gltf-") ? format === "gltf" : format === "obj"), "variant and selected format do not match");
const generated = process.env.SEMIO_MESH_PICK_FIXTURES || join(ticket, "🗑️generated", "mesh-formats");
const neutralFixtures = join(ticket, "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json");
function seamFixture(): any {
  const fixtures = JSON.parse(readFileSync(neutralFixtures, "utf8"));
  const row = fixtures.models.find((item: any) => item.case === "obj texture seams and relative indices");
  assert.ok(row, "neutral OBJ UV seam fixture");
  return row;
}
type PickedMeshFile = { name: string; mimeType: string; buffer: Buffer };
const objSet = variant === "obj-companions" ? JSON.parse(readFileSync(join(dirname(neutralFixtures), "obj-companions.cases.json"), "utf8")) as {
  cases: { manifest: { files: { role: string; path: string; byteLength: number; sha256: string; mediaType?: string }[] } }[];
  oracle: { obj: string; mtl: string; textureBase64: string; expected: { materials: { name: string; rgb: number[]; alpha: number; texture: string | null }[] } };
} : undefined;
function objSetFiles(): PickedMeshFile[] {
  assert.ok(objSet);
  return objSet.cases[0]!.manifest.files.map(file => ({
    name: file.path, mimeType: file.mediaType ?? "text/plain",
    buffer: file.role === "obj" ? Buffer.from(objSet.oracle.obj) : file.role === "mtl" ? Buffer.from(objSet.oracle.mtl) : Buffer.from(objSet.oracle.textureBase64, "base64"),
  }));
}

async function checkObjCompanions(url: string): Promise<void> {
  assert.ok(objSet);
  const match = /^data:model\/gltf-binary;base64,(.+)$/u.exec(url);
  assert.ok(match, "OBJ companion import must commit an embedded GLB");
  const bytes = Buffer.from(match[1]!, "base64");
  assert.equal(bytes.toString("ascii", 0, 4), "glTF");
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  const jsonLength = bytes.readUInt32LE(12);
  assert.equal(bytes.readUInt32LE(16), 0x4e4f534a);
  const json = JSON.parse(bytes.subarray(20, 20 + jsonLength).toString("utf8").trim());
  const binHeader = 20 + jsonLength;
  assert.equal(bytes.readUInt32LE(binHeader + 4), 0x004e4942);
  const binLength = bytes.readUInt32LE(binHeader);
  assert.equal(binHeader + 8 + binLength, bytes.length);
  const binary = bytes.subarray(binHeader + 8);
  const extension = json.extensions?.SEMIO_obj_source;
  assert.ok(extension, "committed GLB must retain the selected original files");
  const { default: Ajv2020 } = await import("ajv/dist/2020.js");
  const companions = JSON.parse(readFileSync(join(dirname(neutralFixtures), "obj-companions.schema.json"), "utf8"));
  const schema = JSON.parse(readFileSync(join(dirname(neutralFixtures), "obj-source-extension.schema.json"), "utf8"));
  const valid = new Ajv2020({ allErrors: true, strict: true }).addSchema(companions, "obj-companions.schema.json").compile(schema);
  assert.ok(valid(extension), JSON.stringify(valid.errors));
  const expectedFiles = objSetFiles();
  assert.equal(extension.files.length, expectedFiles.length);
  const seenViews = new Set<number>();
  for (const [index, expected] of expectedFiles.entries()) {
    const source = extension.files.find((entry: { path: string }) => entry.path === expected.name);
    const contract = objSet.cases[0]!.manifest.files[index]!;
    assert.ok(source, "missing source " + expected.name);
    assert.equal(source.role, contract.role);
    assert.equal(source.byteLength, contract.byteLength);
    assert.equal(source.sha256, contract.sha256);
    assert.equal(source.mediaType, contract.mediaType);
    assert.ok(!seenViews.has(source.bufferView), "each original has its own buffer view");
    seenViews.add(source.bufferView);
    const view = json.bufferViews[source.bufferView];
    assert.ok(view && view.buffer === 0 && view.byteLength === expected.buffer.length);
    const start = view.byteOffset ?? 0;
    assert.ok(Number.isSafeInteger(start) && start >= 0 && start + view.byteLength <= binary.length);
    assert.deepEqual(binary.subarray(start, start + view.byteLength), expected.buffer, "source bytes: " + expected.name);
  }
  const { NodeIO } = await import("@gltf-transform/core");
  const { Color, SRGBColorSpace } = await import("three");
  const doc = await new NodeIO().readBinary(Uint8Array.from(bytes));
  const primitives = doc.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
  assert.equal(primitives.length, objSet.oracle.expected.materials.length);
  for (const material of objSet.oracle.expected.materials) {
    const primitive = primitives.find(item => item.getMaterial()?.getName() === material.name);
    assert.ok(primitive, "missing material group " + material.name);
    const rendered = primitive.getMaterial()!;
    const factor = rendered.getBaseColorFactor();
    const linear = new Color().setRGB(material.rgb[0]!, material.rgb[1]!, material.rgb[2]!, SRGBColorSpace);
    [...linear.toArray(), material.alpha].forEach((value, index) => assert.ok(Math.abs(factor[index]! - value) < 1e-6, `material ${material.name} component ${index}`));
    assert.equal(primitive.getAttribute("POSITION")?.getCount(), 3);
    assert.ok(primitive.getAttribute("TEXCOORD_0"), "OBJ UVs must survive conversion");
    const texture = rendered.getBaseColorTexture();
    if (material.texture === null) assert.equal(texture, null);
    else {
      assert.ok(texture && texture.getMimeType() === "image/png");
      assert.deepEqual(Buffer.from(texture.getImage()!), Buffer.from(objSet.oracle.textureBase64, "base64"));
    }
  }
}

type GltfSetFixture = {
  document: unknown; resources: { path: string; bytes: number[] }[]; positions: number[];
  uv?: number[]; image?: { width: number; height: number; rgba: number[] };
};
const gltfSetPath = "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/📥️import/🧪️tests/file-set";
const meshoptVariant = variant === "gltf-meshopt";
const gltfSet = variant.startsWith("gltf-") && !meshoptVariant ? JSON.parse(readFileSync(join(ticket, gltfSetPath +
  (variant.startsWith("gltf-textured") || variant === "gltf-shared-image" ? "-texture.json" : ".json")), "utf8")) as GltfSetFixture : undefined;

function gltfSetFiles(): PickedMeshFile[] {
  assert.ok(gltfSet);
  let name = "local-triangle.gltf";
  const document = structuredClone(gltfSet.document) as { buffers: { uri: string }[]; images: { uri: string }[] };
  let paths = gltfSet.resources.map(resource => resource.path);
  if (variant === "gltf-shared-image") {
    const law = JSON.parse(readFileSync(join(dirname(neutralFixtures), "gltf-shared-image.json"), "utf8")) as { imageCount: number };
    const shared = document as typeof document & { textures: { source: number }[]; materials: { pbrMetallicRoughness: { baseColorTexture: { index: number }; metallicFactor: number; roughnessFactor: number } }[]; meshes: { primitives: Record<string, unknown>[] }[] };
    const uri = document.images[0]!.uri, primitive = shared.meshes[0]!.primitives[0]!;
    document.images = Array.from({ length: law.imageCount }, () => ({ uri }));
    shared.textures = document.images.map((_, source) => ({ source }));
    shared.materials = document.images.map((_, index) => ({ pbrMetallicRoughness: { baseColorTexture: { index }, metallicFactor: 0, roughnessFactor: 1 } }));
    shared.meshes[0]!.primitives = document.images.map((_, material) => ({ ...primitive, material }));
  }
  if (variant === "gltf-textured-drop") {
    const literal = JSON.parse(readFileSync(join(ticket, gltfSetPath + "-literal-names.json"), "utf8")) as {
      documentFile: string; references: { uri: string; file: string }[];
    };
    name = literal.documentFile;
    paths = literal.references.map(resource => resource.file);
    document.buffers[0]!.uri = literal.references[0]!.uri;
    document.images[0]!.uri = literal.references[1]!.uri;
  }
  return [
    { name, mimeType: "model/gltf+json", buffer: Buffer.from(JSON.stringify(document)) },
    ...gltfSet.resources.map((resource, index) => ({ name: paths[index]!, mimeType: "application/octet-stream", buffer: Buffer.from(resource.bytes) })),
  ];
}

const meshoptFixture = meshoptVariant ? JSON.parse(readFileSync(join(ticket, gltfSetPath + "-meshopt.json"), "utf8")) as {
  positions: number[]; prefixBytes: number; count: number; stride: number; document: Record<string, unknown>;
} : undefined;

async function meshoptFiles(): Promise<PickedMeshFile[]> {
  assert.ok(meshoptFixture);
  const { MeshoptEncoder } = await import("meshoptimizer");
  const { positions, count, stride, prefixBytes } = meshoptFixture;
  const extension = "EXT_meshopt_compression";
  await MeshoptEncoder.ready;
  const compressed = MeshoptEncoder.encodeGltfBuffer(new Uint8Array(Float32Array.from(positions).buffer), count, stride, "ATTRIBUTES");
  const document = {
    ...meshoptFixture.document, extensionsRequired: [extension],
    buffers: [
      { byteLength: count * stride, extensions: { [extension]: { fallback: true } } },
      { byteLength: compressed.length + prefixBytes, uri: "triangle-stream.bin" },
    ],
    bufferViews: [{
      buffer: 0, byteLength: count * stride, byteStride: stride,
      extensions: { [extension]: { buffer: 1, byteOffset: prefixBytes, byteLength: compressed.length, byteStride: stride, count, mode: "ATTRIBUTES" } },
    }],
  };
  return [
    { name: "compressed-triangle.gltf", mimeType: "model/gltf+json", buffer: Buffer.from(JSON.stringify(document)) },
    { name: "triangle-stream.bin", mimeType: "application/octet-stream", buffer: Buffer.concat([Buffer.alloc(prefixBytes), Buffer.from(compressed)]) },
  ];
}

async function checkMeshoptGeometry(url: string) {
  assert.ok(meshoptFixture);
  const { MeshoptDecoder } = await import("meshoptimizer");
  const { EXTMeshoptCompression } = await import("@gltf-transform/extensions");
  const { NodeIO } = await import("@gltf-transform/core");
  await MeshoptDecoder.ready;
  const io = new NodeIO().registerExtensions([EXTMeshoptCompression]).registerDependencies({ "meshopt.decoder": MeshoptDecoder });
  const doc = await io.readBinary(Uint8Array.from(Buffer.from(url.slice(url.indexOf(",") + 1), "base64")));
  const meshes = doc.getRoot().listMeshes();
  assert.equal(meshes.length, 1);
  assert.deepEqual(Array.from(meshes[0]!.listPrimitives()[0]!.getAttribute("POSITION")!.getArray()!), meshoptFixture.positions);
}

async function checkExportedMeshoptGeometry(format: "glb" | "gltf" | "obj", bytes: Buffer) {
  assert.ok(meshoptFixture);
  const { Vector3 } = await import("three");
  const { MeshoptDecoder } = await import("meshoptimizer");
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  const { OBJLoader } = await import("three/examples/jsm/loaders/OBJLoader.js");
  globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
  const scene = format === "obj"
    ? new OBJLoader().parse(bytes.toString("utf8"))
    : (await new GLTFLoader().setMeshoptDecoder(MeshoptDecoder).parseAsync(format === "gltf" ? bytes.toString("utf8") : Uint8Array.from(bytes).buffer, "")).scene;
  scene.updateMatrixWorld(true);
  const key = (values: number[]) => values.map(value => Math.round(value * 1_000_000) / 1_000_000).join(",");
  const corners = meshoptFixture.positions;
  const expected = new Set([key(corners.slice(0, 3)), key(corners.slice(3, 6)), key(corners.slice(6, 9))]);
  let found = false;
  scene.traverse(object => {
    const mesh = object as import("three").Mesh;
    if (!mesh.isMesh) return;
    const position = mesh.geometry.getAttribute("position"), index = mesh.geometry.getIndex();
    if (!position) return;
    for (let at = 0; at + 2 < (index?.count ?? position.count); at += 3) {
      const actual = new Set(Array.from({ length: 3 }, (_, corner) => {
        const vertex = index ? index.getX(at + corner) : at + corner;
        return key(new Vector3().fromBufferAttribute(position, vertex).applyMatrix4(mesh.matrixWorld).toArray());
      }));
      if (actual.size === 3 && [...actual].every(point => expected.has(point))) { found = true; break; }
    }
  });
  assert.ok(found, `The exported ${format} scene lost the imported compressed triangle`);
}

async function exportCompressedMeshScene(page: Page) {
  const exportCommand = /^\d?Export( Mesh or Block File)?…/u;
  for (const format of ["glb", "gltf", "obj"] as const) {
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    await page.getByRole("menuitem", { name: exportCommand }).first().click();
    await page.getByRole("combobox", { name: /format/iu }).first().click();
    await page.getByRole("option", { name: new RegExp(`^${format}\\b`, "iu") }).first().click();
    const [download] = await Promise.all([page.waitForEvent("download", { timeout: 90_000 }), page.getByRole("button", { name: /^(Export|Run|Apply|Execute)/u }).last().click()]);
    assert.equal(await download.failure(), null);
    const stream = await download.createReadStream();
    assert.ok(stream);
    const chunks: Buffer[] = [];
    for await (const chunk of stream) chunks.push(Buffer.from(chunk));
    await checkExportedMeshoptGeometry(format, Buffer.concat(chunks));
  }
}

async function dropMeshFiles(world: Locator, files: readonly PickedMeshFile[]): Promise<void> {
  const members = files.map(file => ({ name: file.name, type: file.mimeType, bytes: Array.from(file.buffer) }));
  await world.locator("canvas").first().evaluate((canvas, dropped) => {
    const target = new DataTransfer();
    for (const file of dropped) target.items.add(new File([Uint8Array.from(file.bytes)], file.name, { type: file.type }));
    const bounds = canvas.getBoundingClientRect();
    const init = { dataTransfer: target, bubbles: true, cancelable: true, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
    canvas.dispatchEvent(new DragEvent("dragover", init));
    canvas.dispatchEvent(new DragEvent("drop", init));
  }, members);
}

async function checkTexturedGltfSet(page: Page, bytes: Buffer, fixture: GltfSetFixture) {
  assert.ok(fixture.image && fixture.uv);
  const { NodeIO } = await import("@gltf-transform/core");
  const document = await new NodeIO().readBinary(bytes);
  const primitives = document.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
  assert.equal(primitives.length, 1);
  assert.deepEqual(Array.from(primitives[0]!.getAttribute("POSITION")!.getArray()!), fixture.positions);
  assert.deepEqual(Array.from(primitives[0]!.getAttribute("TEXCOORD_0")!.getArray()!), fixture.uv);
  const texture = primitives[0]!.getMaterial()?.getBaseColorTexture();
  const png = texture?.getImage();
  assert.ok(png && texture?.getMimeType() === "image/png");
  const expected = fixture.resources.find(resource => resource.path.endsWith(".png"));
  assert.ok(expected);
  assert.deepEqual([...png], expected.bytes);
  const decoded = await page.evaluate(async (data) => {
    const bitmap = await createImageBitmap(new Blob([Uint8Array.from(data)], { type: "image/png" }));
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    const context = canvas.getContext("2d");
    if (!context) throw Error("Browser image decoder has no 2D context");
    context.drawImage(bitmap, 0, 0);
    const { width, height } = bitmap;
    bitmap.close();
    return { width, height, rgba: [...context.getImageData(0, 0, width, height).data] };
  }, [...png]);
  assert.deepEqual(decoded, fixture.image);
}

function sharedImageLayout(json: any, count: number): void {
  assert.equal(json.images.length, count);
  assert.equal(new Set(json.images.map((image: { bufferView: number }) => image.bufferView)).size, 1, "repeated selected URI must share one embedded image view");
  assert.deepEqual(json.textures.map((texture: { source: number }) => texture.source), Array.from({ length: count }, (_, index) => index));
  assert.deepEqual(json.meshes[0].primitives.map((primitive: { material: number }) => primitive.material), Array.from({ length: count }, (_, index) => index));
}

async function checkSharedGltfSet(bytes: Buffer, fixture: GltfSetFixture, page?: Page) {
  assert.ok(fixture.image && fixture.uv);
  const law = JSON.parse(readFileSync(join(dirname(neutralFixtures), "gltf-shared-image.json"), "utf8")) as { imageCount: number };
  assert.equal(bytes.toString("ascii", 0, 4), "glTF");
  const length = bytes.readUInt32LE(12);
  const json = JSON.parse(bytes.subarray(20, 20 + length).toString("utf8").trim());
  sharedImageLayout(json, law.imageCount);
  const negative = structuredClone(json);
  negative.images[1].bufferView = negative.bufferViews.length;
  negative.bufferViews.push({ ...negative.bufferViews[json.images[0].bufferView] });
  assert.throws(() => sharedImageLayout(negative, law.imageCount), "the oracle must reject duplicated image views");
  const { default: validator } = await import("gltf-validator");
  const report = await validator.validateBytes(Uint8Array.from(bytes), { maxIssues: 20 });
  assert.equal(report.issues.numErrors, 0, JSON.stringify(report.issues));
  const { NodeIO } = await import("@gltf-transform/core");
  const document = await new NodeIO().readBinary(Uint8Array.from(bytes));
  const primitives = document.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives());
  assert.equal(primitives.length, law.imageCount);
  const original = fixture.resources.find(resource => resource.path.endsWith(".png"));
  assert.ok(original);
  for (const primitive of primitives) {
    assert.deepEqual(Array.from(primitive.getAttribute("POSITION")!.getArray()!), fixture.positions);
    assert.deepEqual(Array.from(primitive.getAttribute("TEXCOORD_0")!.getArray()!), fixture.uv);
    const texture = primitive.getMaterial()?.getBaseColorTexture();
    assert.equal(texture?.getMimeType(), "image/png");
    assert.deepEqual([...texture!.getImage()!], original.bytes);
  }
  if (page) {
    const decoded = await page.evaluate(async (data) => {
      const bitmap = await createImageBitmap(new Blob([Uint8Array.from(data)], { type: "image/png" }));
      const canvas = new OffscreenCanvas(bitmap.width, bitmap.height), context = canvas.getContext("2d");
      if (!context) throw Error("Browser image decoder has no 2D context");
      context.drawImage(bitmap, 0, 0);
      const result = { width: bitmap.width, height: bitmap.height, rgba: [...context.getImageData(0, 0, bitmap.width, bitmap.height).data] };
      bitmap.close();
      return result;
    }, original.bytes);
    assert.deepEqual(decoded, fixture.image);
  }
}

async function checkGltfSet(page: Page, url: string) {
  assert.ok(gltfSet);
  const bytes = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
  if (variant === "gltf-shared-image") return checkSharedGltfSet(bytes, gltfSet, page);
  if (gltfSet.image) return checkTexturedGltfSet(page, bytes, gltfSet);
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
  const content = await new GLTFLoader().parseAsync(Uint8Array.from(bytes).buffer, "");
  const positions = content.scene.getObjectsByProperty("isMesh", true).map(object => Array.from((object as import("three").Mesh).geometry.getAttribute("position").array));
  assert.deepEqual(positions, [gltfSet.positions], "glTF companion bytes must project the authored triangle");
}

const objColors = variant === "obj-rgb" ? JSON.parse(readFileSync(join(dirname(neutralFixtures), "obj-vertex-colors.json"), "utf8")) as { colored: string; invalid: string } : undefined;
function colorObj(source: string): PickedMeshFile {
  const mesh = source.split("\n").filter(line => !/^(?:mtllib|usemtl)\s/u.test(line)).join("\n");
  return { name: "color-triangle.obj", mimeType: "text/plain", buffer: Buffer.from(mesh) };
}

async function checkObjColors(url: string, selected: PickedMeshFile) {
  const { NodeIO } = await import("@gltf-transform/core");
  const { OBJLoader } = await import("three/examples/jsm/loaders/OBJLoader.js");
  const { Mesh } = await import("three");
  const data = Buffer.from(url.slice(url.indexOf(",") + 1), "base64");
  const source = new OBJLoader().parse(selected.buffer.toString("utf8"));
  const expected: string[] = [], actual: string[] = [];
  const key = (values: number[]) => values.map(value => Math.round(value * 1_000_000)).join(",");
  source.traverse(object => {
    if (!(object instanceof Mesh)) return;
    const position = object.geometry.getAttribute("position"), color = object.geometry.getAttribute("color");
    assert.ok(color);
    for (let index = 0; index < position.count; index++) {
      expected.push(key([position.getX(index), position.getY(index), position.getZ(index), color.getX(index), color.getY(index), color.getZ(index)]));
    }
  });
  const doc = await new NodeIO().readBinary(Uint8Array.from(data));
  for (const primitive of doc.getRoot().listMeshes().flatMap(mesh => mesh.listPrimitives())) {
    const position = primitive.getAttribute("POSITION"), color = primitive.getAttribute("COLOR_0");
    assert.ok(position && color, "The committed OBJ GLB must carry vertex colors");
    const indices = primitive.getIndices();
    for (let corner = 0; corner < (indices?.getCount() ?? position.getCount()); corner++) {
      const index = indices ? indices.getScalar(corner) : corner;
      actual.push(key([...position.getElement(index, []), ...color.getElement(index, [])]));
    }
  }
  assert.ok(expected.length > 0);
  assert.deepEqual(actual.sort(), expected.sort(), "OBJ colors must stay attached to their authored corners");
}

const fixture = objColors ? colorObj(objColors.colored) : variant === "pending-preview" ? { name: "preview-triangle.obj", mimeType: "text/plain", buffer: readFileSync(join(ticket, "🧪️smoke-triangle.obj")) } : variant === "ply-rgb" ? { name: "rgb-triangle.ply", mimeType: "application/octet-stream", buffer: Buffer.from(JSON.parse(readFileSync(join(ticket, "🧫️ply-rgb.json"), "utf8")).text) } : variant === "cancel-read" ? { name: "cancel-read.obj", mimeType: "text/plain", buffer: Buffer.from(readFileSync(join(ticket, "🧪️smoke-triangle.obj"), "utf8") + "#" + "x".repeat(800_000)) } : variant === "obj-uv" ? { name: "seam.obj", mimeType: "text/plain", buffer: Buffer.from(seamFixture().text) } : format === "obj" ? join(ticket, "🧪️smoke-triangle.obj") : join(generated, `triangle.${format}`);
if (variant === "pending-preview") assert.ok(typeof fixture !== "string" && fixture.buffer.byteLength > 0 && fixture.buffer.byteLength < 256 * 1024, "preview gate requires one normalization slice");
const materialPath = join(dirname(neutralFixtures), "obj-material.json");
function materialObj(): PickedMeshFile {
  const { obj } = JSON.parse(readFileSync(materialPath, "utf8")) as { obj: string };
  return { name: "material.obj", mimeType: "text/plain", buffer: Buffer.from(obj) };
}
const invalid = objColors ? colorObj(objColors.invalid) : variant === "obj-uv" ? materialObj() :
  format === "obj" ? join(ticket, "🧪️smoke-invalid.obj") : join(generated, `invalid.${format}`);
const editors = [
  { route: "block3d", world: "window:block3d-world" },
  { route: "block5d", world: "window:block5d-world" },
];

type Mesh = { id: string; url: string };
type Instance = { id: string; meshId: string };
type Scene = { meshes: Mesh[]; instances: Instance[] };
async function scene(page: Page, selector: string): Promise<Scene> {
  return page.locator(selector).first().evaluate(node => {
    const meshes = node.getAttribute("data-meshes-json");
    const instances = node.getAttribute("data-instances-json");
    if (meshes === null || instances === null) throw new Error("World3d scene membership unavailable");
    return { meshes: JSON.parse(meshes), instances: JSON.parse(instances) };
  });
}

/** 🧊️ Verify the returned GLB contains the source triangle, independently of its data URL name. */
function checkTriangle(url: string, sourceFormat = format): void {
  const match = /^data:model\/gltf-binary;base64,(.+)$/u.exec(url);
  assert.ok(match, "imported mesh must be an embedded GLB");
  const bytes = Buffer.from(match[1]!, "base64");
  assert.equal(bytes.toString("ascii", 0, 4), "glTF");
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  let at = 12, json: any, bin: Buffer | undefined;
  while (at + 8 <= bytes.length) {
    const length = bytes.readUInt32LE(at), type = bytes.readUInt32LE(at + 4);
    at += 8;
    assert.ok(at + length <= bytes.length);
    const chunk = bytes.subarray(at, at + length);
    if (type === 0x4e4f534a) json = JSON.parse(chunk.toString("utf8").trim());
    if (type === 0x004e4942) bin = chunk;
    at += length;
  }
  assert.equal(at, bytes.length);
  assert.ok(json, "GLB JSON chunk");
  const primitives = json.meshes.flatMap((mesh: any) => mesh.primitives);
  assert.equal(primitives.length, 1);
  const accessor = json.accessors[primitives[0].attributes.POSITION];
  assert.equal(accessor.componentType, 5126);
  assert.equal(accessor.type, "VEC3");
  assert.equal(accessor.count, 3);
  const view = json.bufferViews[accessor.bufferView];
  assert.equal(view.buffer, 0);
  const uri = json.buffers[view.buffer].uri;
  const inline = typeof uri === "string" ? /^data:[^,]*;base64,(.+)$/u.exec(uri) : null;
  const storage = uri === undefined ? bin : inline && Buffer.from(inline[1]!, "base64");
  assert.ok(storage, "The GLB supplies its position buffer internally.");
  const offset = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
  const stride = view.byteStride ?? 12;
  const points = Array.from({ length: 3 }, (_, i) => Array.from({ length: 3 }, (_, j) => storage.readFloatLE(offset + i * stride + j * 4)));
  const canonical = (rows: number[][]) => rows.map(row => row.map(n => Math.abs(n) < 1e-6 ? 0 : n).join(",")).sort();
  const thirdPoint = sourceFormat === "stl" || sourceFormat === "ply" ? [0, 0, -1] : [0, 1, 0];
  assert.deepEqual(canonical(points), canonical([[0, 0, 0], [2, 0, 0], thirdPoint]));
}

/** 🧵️ Compare the indexed positions and texture coordinates with the shared neutral seam fixture. */
function checkUvSeam(url: string): void {
  const match = /^data:model\/gltf-binary;base64,(.+)$/u.exec(url);
  assert.ok(match, "imported seam must be an embedded GLB");
  const bytes = Buffer.from(match[1]!, "base64");
  assert.equal(bytes.toString("ascii", 0, 4), "glTF");
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  const length = bytes.readUInt32LE(12);
  assert.equal(bytes.readUInt32LE(16), 0x4e4f534a);
  const document = JSON.parse(bytes.subarray(20, 20 + length).toString("utf8").trim());
  const binaryStart = 20 + length;
  assert.equal(bytes.readUInt32LE(binaryStart + 4), 0x004e4942);
  const binaryLength = bytes.readUInt32LE(binaryStart);
  assert.equal(binaryStart + 8 + binaryLength, bytes.length);
  const binary = bytes.subarray(binaryStart + 8);
  const expanded = (doc: any, data: Buffer) => {
    const primitives = doc.meshes.flatMap((mesh: any) => mesh.primitives);
    assert.equal(primitives.length, 1);
    const primitive = primitives[0];
    assert.notEqual(primitive.attributes.TEXCOORD_0, undefined, "imported OBJ UVs must survive normalization");
    const position = doc.accessors[primitive.attributes.POSITION], uv = doc.accessors[primitive.attributes.TEXCOORD_0], index = primitive.indices === undefined ? undefined : doc.accessors[primitive.indices];
    assert.equal(position.type, "VEC3"); assert.equal(position.componentType, 5126);
    assert.equal(uv.type, "VEC2"); assert.equal(uv.componentType, 5126); assert.equal(uv.count, position.count);
    if (index !== undefined) { assert.equal(index.type, "SCALAR"); assert.ok([5121, 5123, 5125].includes(index.componentType)); assert.equal(index.count, 6); }
    else assert.equal(position.count, 6);
    const values = (accessor: any, components: number, at: number) => {
      const view = doc.bufferViews[accessor.bufferView]; assert.equal(view.buffer, 0);
      const offset = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0) + at * (view.byteStride ?? components * 4);
      return Array.from({ length: components }, (_, axis) => data.readFloatLE(offset + axis * 4));
    };
    const iv = index === undefined ? undefined : doc.bufferViews[index.bufferView];
    if (iv !== undefined) assert.equal(iv.buffer, 0);
    const start = iv === undefined ? 0 : (iv.byteOffset ?? 0) + (index.byteOffset ?? 0);
    const width = index === undefined ? 0 : index.componentType === 5121 ? 1 : index.componentType === 5123 ? 2 : 4;
    return Array.from({ length: index?.count ?? position.count }, (_, i) => {
      const offset = start + i * (iv?.byteStride ?? width);
      const vertex = index === undefined ? i : width === 1 ? data.readUInt8(offset) : width === 2 ? data.readUInt16LE(offset) : data.readUInt32LE(offset);
      assert.ok(vertex < position.count && vertex < uv.count);
      return { position: values(position, 3, vertex), uv: values(uv, 2, vertex) };
    });
  };
  const expected = seamFixture().glb;
  assert.deepEqual(expanded(document, binary), expanded(expected.document, Buffer.from(expected.binary, "base64")));
}

/** 🎨️ Verify the neutral PLY's expanded corner colors and white glTF material through independent loaders. */
async function checkPlyRgb(url: string): Promise<void> {
  const match = /^data:model\/gltf-binary;base64,(.+)$/u.exec(url);
  assert.ok(match, "imported RGB mesh must be an embedded GLB");
  const { PLYLoader } = await import("three/examples/jsm/loaders/PLYLoader.js");
  const { GLTFLoader } = await import("three/examples/jsm/loaders/GLTFLoader.js");
  globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;
  const row = JSON.parse(readFileSync(join(ticket, "🧫️ply-rgb.json"), "utf8"));
  const original = new PLYLoader().parse(new TextEncoder().encode(row.text).buffer);
  const positions = original.getAttribute("position"), colors = original.getAttribute("color");
  assert.ok(colors);
  const expected = Array.from({ length: positions.count }, (_, i) => ({
    p: [positions.getX(i), positions.getZ(i), -positions.getY(i)],
    c: [colors.getX(i), colors.getY(i), colors.getZ(i)],
  }));
  const bytes = Uint8Array.from(Buffer.from(match[1]!, "base64"));
  const gltf = await new GLTFLoader().parseAsync(bytes.buffer, "");
  let found = false;
  gltf.scene.traverse((node: any) => {
    if (!node.isMesh || !node.geometry) return;
    const p = node.geometry.getAttribute("position"), c = node.geometry.getAttribute("color"), index = node.geometry.getIndex();
    if (!p || !c) return;
    const material = Array.isArray(node.material) ? node.material[0] : node.material;
    if (!material?.color || material.color.toArray().some((value: number) => Math.abs(value - 1) > 1e-6)) return;
    const count = index?.count ?? p.count;
    for (let at = 0; at + 2 < count; at += 3) {
      const vertices = Array.from({ length: 3 }, (_, i) => {
        const v = index ? index.getX(at + i) : at + i;
        return { p: [p.getX(v), p.getY(v), p.getZ(v)], c: [c.getX(v), c.getY(v), c.getZ(v)] };
      });
      const same = (left: number[], right: number[]) => left.every((value, i) => Math.abs(value - right[i]!) < 1e-5);
      if (expected.every((target: any) => vertices.some((actual) => same(actual.p, target.p) && same(actual.c, target.c)))) found = true;
    }
  });
  assert.ok(found, "PLY RGB triangle or neutral white base missing from exported GLB");
}

async function verifyArtifactRepresentation(page: Page, id: string, before: number) {
  const panel = page.locator('button[data-slot="panel-tab-button"][id="framework.panel.artifact"]:visible');
  const section = page.locator('[id="panel:framework.panel.artifact/block3d-play-document.representations"]:visible');
  if (!await section.isVisible()) await panel.click({ timeout: 15_000 });
  await section.waitFor({ timeout: 15_000 });
  if (await section.getAttribute("aria-expanded") === "false") await section.click();
  const representations = page.locator('[data-tree-window-key="block3d-play-document.representations"]:visible');
  const item = page.locator('[role="treeitem"][data-ui-node-key=' + JSON.stringify("surface:" + id) + ']:visible');
  try {
    await item.waitFor({ timeout: 20_000 });
    assert.ok(Number(await representations.getAttribute("data-tree-window-total", { timeout: 5_000 })) > before);
    await item.click({ timeout: 10_000 });
    await item.and(page.locator('[aria-selected="true"]')).waitFor({ timeout: 10_000 });
  } catch (error) {
    const trace = await page.locator("[data-tree-window-key]").evaluateAll(nodes => nodes.map(node =>
      Object.fromEntries([...node.attributes].filter(attr => attr.name.startsWith("data-tree-window-")).map(attr => [attr.name, attr.value]))));
    const geometry = await representations.evaluate((node) => {
      const chain = []; let current: Element | null = node;
      while (current) { const rect = current.getBoundingClientRect(); const style = getComputedStyle(current); chain.push({ tag: current.tagName, slot: current.getAttribute("data-slot"), top: rect.top, height: rect.height, client: current.clientHeight, scroll: current.scrollHeight, overflow: style.overflowY }); current = current.parentElement; }
      return chain;
    });
    const original = page.viewportSize();
    await representations.evaluate(node => { for (let current: Element | null = node; current; current = current.parentElement) current.dispatchEvent(new Event("scroll")); window.dispatchEvent(new Event("scroll")); window.dispatchEvent(new Event("resize")); });
    if (original) await page.setViewportSize({ width: original.width + 1, height: original.height });
    const afterTrigger = await item.waitFor({ timeout: 5_000 }).then(() => true, () => false);
    const after = await representations.evaluate(node => Object.fromEntries([...node.attributes].filter(attr => attr.name.startsWith("data-tree-window-")).map(attr => [attr.name, attr.value])));
    if (original) await page.setViewportSize(original);
    throw new Error("Missing selectable imported representation " + id + " with window stamps " + JSON.stringify(trace) + " geometry " + JSON.stringify(geometry) + " after scroll/resize " + JSON.stringify({ afterTrigger, after }), { cause: error });
  }
}

/** 📂️ Invoke the real localized shell command and intercept its native file chooser. */
async function pick(page: Page, surface: Locator, path: string | PickedMeshFile | PickedMeshFile[]): Promise<void> {
  await page.locator("html[data-semio-os-ready]").waitFor({ state: "attached", timeout: 45_000 });
  await page.locator("[data-semio-document-switch]:visible, [data-semio-browser-document-opening]:visible").first().waitFor({ state: "hidden", timeout: 45_000 });
  await surface.focus();
  await page.keyboard.press("ControlOrMeta+P");
  const dialog = page.getByRole("dialog").filter({ has: page.getByRole("combobox") });
  await dialog.getByRole("combobox").fill("Import");
  const command = dialog.locator("[data-command-item-id$=\".openImportMesh\"]");
  await command.waitFor({ state: "visible" });
  assert.equal(await command.getAttribute("role"), "option");
  assert.equal(await command.getAttribute("aria-label"), "Import Mesh…");
  const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
  const blocked = page.getByText("The browser did not open the file chooser. Select “Try again” to pick a file.", { exact: true }).waitFor({ state: "visible", timeout: 8_000 }).then(() => true, () => false);
  await command.click();
  const first = await Promise.race([chooser.then(value => ({ kind: "chooser" as const, value })), blocked.then(value => ({ kind: "blocked" as const, value }))]);
  if (first.kind === "blocked" && first.value) await page.getByRole("button", { name: "Try again", exact: true }).click();
  const picker = first.kind === "chooser" ? first.value : await chooser;
  if (Array.isArray(path)) {
    assert.ok(picker.isMultiple(), "The real Block mesh chooser must allow explicit companion selection");
    const accept = (await picker.element().getAttribute("accept") ?? "").split(",");
    for (const extension of objSet ? [".obj", ".mtl", ".png", ".glb"] : [".gltf", ".bin", ...(gltfSet?.image ? [".png"] : [])]) assert.ok(accept.includes(extension), "Chooser must accept " + extension);
  }
  await picker.setFiles(path);
}

if (process.argv[2] === "--obj-color-oracle") {
  assert.ok(objColors);
  const { normalizedOriginalModelV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts");
  const picked = colorObj(objColors.colored);
  const input = new File([Uint8Array.from(picked.buffer)], picked.name, { type: picked.mimeType });
  const model = await normalizedOriginalModelV1(input, 8 * 1024 * 1024, { signal: new AbortController().signal, progress() {} });
  await checkObjColors("data:model/gltf-binary;base64," + Buffer.from(await model.arrayBuffer()).toString("base64"), picked);
  console.log("The current converter preserves the exact OBJ vertex colors against Three.js");
  process.exit(0);
}

if (process.argv[2] === "--obj-companion-oracle") {
  assert.ok(objSet, "set SEMIO_MESH_PICK_VARIANT=obj-companions");
  const { modelObjFileSetV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts");
  const files = objSetFiles().map(file => new File([Uint8Array.from(file.buffer)], file.name, { type: file.mimeType }));
  const [model] = await modelObjFileSetV1(files, 8 * 1024 * 1024, { signal: new AbortController().signal, progress() {} });
  assert.ok(model && "file" in model, JSON.stringify(model));
  await checkObjCompanions("data:model/gltf-binary;base64," + Buffer.from(await model.file.arrayBuffer()).toString("base64"));
  console.log("Source OBJ set conversion retains exact sources and independently decoded materials");
  process.exit(0);
}

if (process.argv[2] === "--meshopt-oracle") {
  const { modelFileSetV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts");
  const files = (await meshoptFiles()).map(file => new File([Uint8Array.from(file.buffer)], file.name, { type: file.mimeType }));
  const [model] = await modelFileSetV1(files, 8 * 1024 * 1024, { signal: new AbortController().signal, progress() {} });
  assert.ok(model && "file" in model);
  const geometry = Buffer.from(await model.file.arrayBuffer());
  await checkMeshoptGeometry("data:model/gltf-binary;base64," + geometry.toString("base64"));
  await checkExportedMeshoptGeometry("glb", geometry);
  console.log("The current converter produced the exact required-Meshopt triangle through glTF-Transform");
  process.exit(0);
}

if (process.argv[2] === "--shared-image-oracle") {
  assert.ok(variant === "gltf-shared-image" && gltfSet);
  const { modelFileSetV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts");
  const files = gltfSetFiles().map(file => new File([Uint8Array.from(file.buffer)], file.name, { type: file.mimeType }));
  const [model] = await modelFileSetV1(files, 8 * 1024 * 1024, { signal: new AbortController().signal, progress() {} });
  assert.ok(model && "file" in model);
  await checkSharedGltfSet(Buffer.from(await model.file.arrayBuffer()), gltfSet);
  console.log("Shared-image fixture and independent GLB oracle passed; no browser execution");
  process.exit(0);
}

if (process.argv[2] === "--texture-oracle") {
  assert.ok(gltfSet?.image);
  const { modelFileSetV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts");
  const files = gltfSetFiles().map(file => new File([Uint8Array.from(file.buffer)], file.name, { type: file.mimeType }));
  const [model] = await modelFileSetV1(files, 8 * 1024 * 1024, { signal: new AbortController().signal, progress() {} });
  assert.ok(model && "file" in model);
  const bytes = Buffer.from(await model.file.arrayBuffer());
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    await checkTexturedGltfSet(await browser.newPage(), bytes, gltfSet);
    console.log("Independent glTF-Transform and Chrome decoding matched the exact texture and UVs");
  } finally { await browser.close(); }
  process.exit(0);
}

if (process.argv[2] === "--self-check") {
  assert.equal(readFileSync(join(ticket, "🧪️smoke-triangle.obj"), "utf8"), "v 0 0 0\nv 2 0 0\nv 0 1 0\nf 1 2 3\n");
  const body = Buffer.alloc(36);
  [0,0,0,2,0,0,0,1,0].forEach((value, index) => body.writeFloatLE(value, index * 4));
  const document = { asset: { version: "2.0" }, buffers: [{ byteLength: body.length }], bufferViews: [{ buffer: 0, byteLength: body.length }], accessors: [{ bufferView: 0, componentType: 5126, count: 3, type: "VEC3" }], meshes: [{ primitives: [{ attributes: { POSITION: 0 } }] }] };
  const json = Buffer.from(JSON.stringify(document));
  const padded = Buffer.concat([json, Buffer.alloc((4 - json.length % 4) % 4, 0x20)]);
  const glb = Buffer.alloc(12 + 8 + padded.length + 8 + body.length);
  glb.write("glTF", 0); glb.writeUInt32LE(2, 4); glb.writeUInt32LE(glb.length, 8);
  glb.writeUInt32LE(padded.length, 12); glb.writeUInt32LE(0x4e4f534a, 16); padded.copy(glb, 20);
  const binary = 20 + padded.length; glb.writeUInt32LE(body.length, binary); glb.writeUInt32LE(0x004e4942, binary + 4); body.copy(glb, binary + 8);
  checkTriangle(`data:model/gltf-binary;base64,${glb.toString("base64")}`, "obj");
  assert.throws(() => checkTriangle("data:model/gltf-binary;base64,Z2xURg=="));
  const seam = seamFixture().glb;
  const packed = (source: any, body: Buffer) => {
    const text = Buffer.from(JSON.stringify(source));
    const padded = Buffer.concat([text, Buffer.alloc((4 - text.length % 4) % 4, 0x20)]);
    const result = Buffer.alloc(20 + padded.length + 8 + body.length);
    result.write("glTF", 0); result.writeUInt32LE(2, 4); result.writeUInt32LE(result.length, 8);
    result.writeUInt32LE(padded.length, 12); result.writeUInt32LE(0x4e4f534a, 16); padded.copy(result, 20);
    const start = 20 + padded.length; result.writeUInt32LE(body.length, start); result.writeUInt32LE(0x004e4942, start + 4); body.copy(result, start + 8);
    return `data:model/gltf-binary;base64,${result.toString("base64")}`;
  };
  const seamBytes = Buffer.from(seam.binary, "base64");
  checkUvSeam(packed(seam.document, seamBytes));
  const withoutUv = structuredClone(seam.document);
  delete withoutUv.meshes[0].primitives[0].attributes.TEXCOORD_0;
  assert.throws(() => checkUvSeam(packed(withoutUv, seamBytes)));
  const sourcePrimitive = seam.document.meshes[0].primitives[0];
  const sourcePosition = seam.document.accessors[sourcePrimitive.attributes.POSITION], sourceUv = seam.document.accessors[sourcePrimitive.attributes.TEXCOORD_0], sourceIndex = seam.document.accessors[sourcePrimitive.indices];
  const sourceOffset = (accessor: any) => (seam.document.bufferViews[accessor.bufferView].byteOffset ?? 0) + (accessor.byteOffset ?? 0);
  const vertexIndices = Array.from({ length: sourceIndex.count }, (_, i) => seamBytes.readUInt32LE(sourceOffset(sourceIndex) + i * 4));
  for (const indexWidth of [0, 1, 2, 4]) {
    const positions = Buffer.alloc(6 * 12), uvs = Buffer.alloc(6 * 8);
    vertexIndices.forEach((vertex, i) => { seamBytes.copy(positions, i * 12, sourceOffset(sourcePosition) + vertex * 12, sourceOffset(sourcePosition) + vertex * 12 + 12); seamBytes.copy(uvs, i * 8, sourceOffset(sourceUv) + vertex * 8, sourceOffset(sourceUv) + vertex * 8 + 8); });
    const indices = Buffer.alloc(indexWidth * 6);
    if (indexWidth) for (let i = 0; i < 6; i++) indexWidth === 1 ? indices.writeUInt8(i, i) : indexWidth === 2 ? indices.writeUInt16LE(i, i * 2) : indices.writeUInt32LE(i, i * 4);
    const body = Buffer.concat([positions, uvs, indices, Buffer.alloc((4 - indices.length % 4) % 4)]);
    const document = { asset: { version: "2.0" }, buffers: [{ byteLength: body.length }], bufferViews: [{ buffer: 0, byteLength: positions.length }, { buffer: 0, byteOffset: positions.length, byteLength: uvs.length }, { buffer: 0, byteOffset: positions.length + uvs.length, byteLength: indices.length }], accessors: [{ bufferView: 0, componentType: 5126, count: 6, type: "VEC3" }, { bufferView: 1, componentType: 5126, count: 6, type: "VEC2" }, { bufferView: 2, componentType: indexWidth === 1 ? 5121 : indexWidth === 2 ? 5123 : 5125, count: 6, type: "SCALAR" }], meshes: [{ primitives: [{ attributes: { POSITION: 0, TEXCOORD_0: 1 }, ...(indexWidth ? { indices: 2 } : {}) }] }] };
    checkUvSeam(packed(document, body));
  }
  const { modelGlbStepsV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts");
  const rgbFixture = JSON.parse(readFileSync(join(ticket, "🧫️ply-rgb.json"), "utf8"));
  const rgbSteps = modelGlbStepsV1(rgbFixture.name, "", new TextEncoder().encode(rgbFixture.text), 1_000_000);
  let rgbResult = rgbSteps.next(); while (!rgbResult.done) rgbResult = rgbSteps.next();
  const rgbBytes = Buffer.from(rgbResult.value);
  await checkPlyRgb(`data:model/gltf-binary;base64,${rgbBytes.toString("base64")}`);
  const rgbJsonLength = rgbBytes.readUInt32LE(12), rgbDocument = JSON.parse(rgbBytes.subarray(20, 20 + rgbJsonLength).toString("utf8").trim());
  const rgbAccessor = rgbDocument.accessors[rgbDocument.meshes[0].primitives[0].attributes.COLOR_0];
  const missingRgb = structuredClone(rgbDocument); delete missingRgb.meshes[0].primitives[0].attributes.COLOR_0;
  await assert.rejects(checkPlyRgb(packed(missingRgb, rgbBytes.subarray(28 + rgbJsonLength))));
  const tintedRgb = structuredClone(rgbDocument); tintedRgb.materials[0].pbrMetallicRoughness.baseColorFactor = [0.8, 0.8, 0.8, 1];
  await assert.rejects(checkPlyRgb(packed(tintedRgb, rgbBytes.subarray(28 + rgbJsonLength))));
  const brokenRgb = Buffer.from(rgbBytes); brokenRgb.writeFloatLE(0.5, 28 + rgbJsonLength + (rgbDocument.bufferViews[rgbAccessor.bufferView].byteOffset ?? 0));
  await assert.rejects(checkPlyRgb(`data:model/gltf-binary;base64,${brokenRgb.toString("base64")}`));
  const wrongUv = Buffer.from(seamBytes);
  const uv = seam.document.accessors[seam.document.meshes[0].primitives[0].attributes.TEXCOORD_0];
  wrongUv.writeFloatLE(0.75, seam.document.bufferViews[uv.bufferView].byteOffset);
  assert.throws(() => checkUvSeam(packed(seam.document, wrongUv)));
  console.log("Smoke fixture, seam accessor assertions, missing and corrupt UV and PLY RGB checks passed; no browser execution");
  process.exit(0);
}
const origin = new URL(process.argv[2] ?? "");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname), "use the local official release");
const browser = await chromium.launch({ channel: process.argv[3] });
try {
  for (const editor of variant === "cancel-read" ? editors.slice(0, 1) : editors) {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1440, height: 900 }, acceptDownloads: meshoptVariant });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    const companionFetches: string[] = [];
    const inputFiles = objSet ? objSetFiles() : meshoptVariant ? await meshoptFiles() : gltfSet ? gltfSetFiles() : undefined;
    const companionNames = inputFiles?.slice(1).map(file => file.name) ?? [];
    if (variant === "obj-uv") companionNames.push("surface.mtl");
    if (companionNames.length) page.on("request", request => {
      const path = new URL(request.url()).pathname;
      if (companionNames.some(name => path.endsWith("/" + encodeURIComponent(name.split("/").at(-1)!)))) companionFetches.push(path);
    });
    const diagnosticAsset = process.env.SEMIO_DIAGNOSE_AUTHORED_PICKER_ASSET;
    if (diagnosticAsset) {
      await page.route(new URL(`/assets/${diagnosticAsset}`, origin).href, async route => {
        const response = await route.fetch();
        const source = await response.text();
        const startMarker = 'if(Vt==="openImportSnapshot")return Z1e("application/json,.json","text",!1)';
        const nextMarker = "const rr=async";
        const start = source.indexOf(startMarker);
        const end = source.indexOf(nextMarker, start);
        assert.ok(start >= 0 && end > start && end - start < 700);
        const body = source.slice(0, start) + source.slice(end);
        const headers = {...response.headers(), "content-length": String(Buffer.byteLength(body))};
        await route.fulfill({ response, headers, body });
      });
      console.log("Diagnostic-only browser probe of the editor picker with the exact shell shortcut removed.");
    }

    if (process.env.SEMIO_TRACE_MESH_PICKER === "1") {
      page.on("console", event => {
        if (event.text().startsWith("mesh-picker-trace")) console.log(event.text());
      });
      const wireProbe = process.env.SEMIO_TRACE_MESH_EFFECT_ASSET !== undefined;
      if (wireProbe) {
        const debuggerSession = await context.newCDPSession(page);
        debuggerSession.on("Debugger.paused", async event => {
          try {
            const frame = event.callFrames.find(value => value.functionName === "Xnt");
            if (frame) {
              const observed = await debuggerSession.send("Debugger.evaluateOnCallFrame", {
                callFrameId: frame.callFrameId,
                expression: "JSON.stringify({readAs: e ?? null, name: l.name})",
                returnByValue: true,
              });
              console.log("mesh-picker-trace actual read mode", observed.result.value);
              const stack = [];
              for (let parent = event.asyncStackTrace; parent && stack.length < 6; parent = parent.parent) {
                stack.push(parent.callFrames.slice(0, 5).map(value => [value.functionName, value.url, value.lineNumber, value.columnNumber]));
              }
              console.log("mesh-picker-trace async callers", JSON.stringify(stack));
            }
          } finally {
            await debuggerSession.send("Debugger.resume");
          }
        });
        await debuggerSession.send("Debugger.enable");
        await debuggerSession.send("Debugger.setAsyncCallStackDepth", { maxDepth: 16 });
      }
      const length = typeof fixture === "string" ? readFileSync(fixture).byteLength : fixture.buffer.byteLength;
      await page.addInitScript(({ length, wireProbe }) => {
        const originalDecode = TextDecoder.prototype.decode;
        TextDecoder.prototype.decode = function (input, options) {
          if (input?.byteLength === length) {
            console.log("mesh-picker-trace decoding selected byte extent as text", new Error().stack);
            if (wireProbe) debugger;
          }
          return originalDecode.call(this, input, options);
        };
        const originalBtoa = globalThis.btoa;
        globalThis.btoa = text => {
          if (text.length === length) console.log("mesh-picker-trace base64 for selected byte extent", new Error().stack);
          return originalBtoa(text);
        };
      }, { length, wireProbe });
    }

    if (variant === "cancel-read") await page.addInitScript(installMeshReadProbe, "cancel-read.obj");
    if (variant === "pending-preview") await page.addInitScript(installMeshReadProbe, { fileName: "preview-triangle.obj", exactResume: true });
    try {
      const response = await page.goto(new URL(`/${editor.route}/`, origin).href);
      assert.ok(response?.ok());
      const selector = `[data-surface-id="${editor.world}"]`;
      const world = page.locator(`${selector}:visible`).first();
      await world.locator("canvas").first().waitFor({ timeout: 45_000 });
      await page.locator("html[data-semio-os-ready]").waitFor({state: "attached", timeout: 45_000});
      await page.locator("[data-semio-document-switch]").waitFor({state: "hidden", timeout: 45_000});
      const before = await scene(page, selector);
      await page.evaluate(() => {
        const state = window as unknown as { meshImportObservations: string[] };
        state.meshImportObservations = [];
        const observer = new MutationObserver(() => {
          const notices = document.querySelectorAll('[role="alert"], [role="status"]');
          for (const element of notices) {
            const line = element.textContent?.trim() ?? "";
            if (/file|import|opening|fail|error/i.test(line) && !state.meshImportObservations.includes(line)) state.meshImportObservations.push(line);
          }
        });
        observer.observe(document.body, { childList: true, subtree: true, characterData: true });
      });
      if (variant === "cancel-read") {
        const tasks = page.getByText("Tasks", { exact: true }).first();
        await tasks.click();
        await page.evaluate(() => { window.__meshReadProbe.armed = true; });
      }
      if (variant === "pending-preview") await page.evaluate(() => { window.__meshReadProbe.armed = true; });
      const files = inputFiles;
      const standalone = objSet ? {
        name: "independent.glb", mimeType: "model/gltf-binary", buffer: readFileSync(join(generated, "triangle.glb")),
      } : undefined;
      const useDrop = variant === "gltf-textured-drop";
      let chooserOpened = false;
      if (useDrop) page.on("filechooser", () => { chooserOpened = true; });
      if (useDrop) await dropMeshFiles(world, files!.slice(1).concat(files![0]!));
      else await pick(page, world, standalone ? [standalone, ...files!] : files ?? fixture);
      if (variant === "pending-preview") {
        await page.waitForFunction(() => window.__meshReadProbe.pending && window.__meshReadProbe.count === 2, undefined, { timeout: 10_000 });
        const pending = world.locator('[data-slot="world-pending-mesh"]');
        await pending.waitFor({ state: "attached", timeout: 10_000 });
        assert.deepEqual(await scene(page, selector), before, "preview must precede committed scene changes");
        await page.evaluate(() => { window.__meshReadProbe.resume?.(); });
        await pending.waitFor({ state: "detached", timeout: 45_000 });
      }
      if (variant === "cancel-read") {
        await page.waitForFunction(() => window.__meshReadProbe.pending, undefined, { timeout: 10_000 });
        const row = page.locator('[data-semio-task-manager-lane="documentTransfer"]').filter({ hasText: "cancel-read.obj" });
        const progress = row.locator('[data-semio-task-manager-progress]');
        await progress.waitFor({ state: "visible" });
        assert.ok(Number(await progress.getAttribute("data-semio-task-manager-progress")) > 0, "read progress must advance");
        const button = row.locator('[data-semio-task-manager-cancel]');
        await button.waitFor({ state: "visible" });
        const path = await button.evaluate((element) => {
          const probe = window.__meshReadProbe;
          if (probe.pending === "reader") probe.resume?.();
          (element as HTMLButtonElement).click();
          if (probe.pending === "blob") probe.resume?.();
          return probe.pending;
        });
        if (path === "reader") await page.waitForFunction(() => window.__meshReadProbe.nativeAbort, undefined, { timeout: 10_000 });
        await row.waitFor({ state: "hidden", timeout: 10_000 });
        const afterCancel = await scene(page, selector);
        assert.deepEqual(afterCancel.meshes, before.meshes);
        assert.deepEqual(afterCancel.instances, before.instances);
        assert.deepEqual(errors, []);
        console.log(`${editor.route}: progress advanced, UI Cancel stopped the ${path} transfer and left the scene unchanged`);
        continue;
      }
      const expectedMeshes = standalone ? 2 : 1;
      await page.waitForFunction(({ selector, oldUrls, expectedMeshes }) => {
        const raw = document.querySelector(selector)?.getAttribute("data-meshes-json");
        if (!raw) return false;
        return JSON.parse(raw).filter((mesh: {url:string}) => mesh.url.startsWith("data:model/gltf-binary;base64,") && !oldUrls.includes(mesh.url)).length >= expectedMeshes;
      }, { selector, oldUrls: before.meshes.map(mesh => mesh.url), expectedMeshes }, { timeout: 45_000 });
      const after = await scene(page, selector);
      const added = after.meshes.filter(mesh => !before.meshes.some(old => old.url === mesh.url));
      assert.equal(added.length, expectedMeshes, "only the selected primary models must be projected");
      const independent = standalone && added.find(mesh =>
        Buffer.from(mesh.url.split(",")[1]!, "base64").equals(standalone.buffer));
      if (standalone) assert.ok(independent, "the picker must retain the exact independent GLB");
      const primary = added.find(mesh => mesh !== independent);
      assert.ok(primary);
      for (const mesh of added) {
        const instances = after.instances.filter(instance => instance.meshId === mesh.id);
        assert.equal(instances.length, 1, "one projected instance per imported model");
        assert.ok(instances[0]!.id.startsWith("representation-"));
      }
      const diagnostics = process.env.SEMIO_BROWSER_DIAGNOSTICS;
      if (diagnostics && process.env.SEMIO_CAPTURE_MESH_FORMATS === "1") {
        mkdirSync(diagnostics, { recursive: true });
        writeFileSync(join(diagnostics, `${editor.route}-${format}.glb`), Buffer.from(primary.url.split(",")[1]!, "base64"));
      }
      if (variant === "obj-uv") checkUvSeam(primary.url);
      else if (objColors) await checkObjColors(primary.url, colorObj(objColors.colored));
      else if (variant === "ply-rgb") await checkPlyRgb(primary.url);
      else if (meshoptVariant) await checkMeshoptGeometry(primary.url);
      else if (objSet) await checkObjCompanions(primary.url);
      else if (files) await checkGltfSet(page, primary.url);
      else checkTriangle(primary.url);
      if (variant === "gltf-shared-image") {
        await page.waitForFunction((surface) => {
          const world = document.querySelector(surface);
          const mesh = world?.querySelector('[data-slot="world-mesh-loading"]');
          const failure = world?.querySelector('[data-slot="world-mesh-failed"]');
          const material = world?.querySelector('[data-slot="world-surface-status"]');
          return mesh?.getAttribute("data-pending-meshes") === "0" && failure?.getAttribute("data-failed-meshes") === "0" && material?.getAttribute("data-surface-pending") === "0" && material?.getAttribute("data-surface-failed") === "0";
        }, selector, { timeout: 45_000 });
      }
      if (format === "glb") {
        assert.deepEqual(Buffer.from(primary.url.split(",")[1]!, "base64"), readFileSync(fixture as string));
      }
      const projected = after.instances.find(instance => instance.meshId === primary.id)!;
      if (meshoptVariant) await exportCompressedMeshScene(page);
      if (editor.route === "block3d" && process.env.SEMIO_MESH_PICK_INCLUDE_PANEL === "1") {
        await verifyArtifactRepresentation(page, projected.id, before.meshes.length);
      }
      await page.evaluate(() => {
        const state = window as unknown as { meshImportObservations: string[] };
        state.meshImportObservations = [];
        const observer = new MutationObserver(() => {
          const text = document.body.innerText.split("\n").map(line => line.trim()).filter(line => /file|import|read|invalid|fail|error/i.test(line));
          for (const line of text) if (!state.meshImportObservations.includes(line)) state.meshImportObservations.push(line);
        });
        observer.observe(document.body, { childList: true, subtree: true, characterData: true });
      });
      if (useDrop) await dropMeshFiles(world, files!.slice(0, -1));
      else await pick(page, world, (gltfSet?.image || objSet) && files ? files.slice(0, -1) : files?.[0] ?? invalid);
      const expectedRefusal = files || variant === "obj-uv" ? "The mesh needs further files." : "The file could not be read; the document is unchanged.";
      try { await page.waitForFunction((expected) => (window as unknown as { meshImportObservations: string[] }).meshImportObservations.some(line => line.includes(expected)), expectedRefusal, { timeout: 15_000 }); }
      catch (error) { console.error("invalid-file observations", await page.evaluate(() => (window as unknown as { meshImportObservations: string[] }).meshImportObservations)); throw error; }
      const refused = await scene(page, selector);
      assert.deepEqual(refused.meshes, after.meshes);
      assert.deepEqual(refused.instances, after.instances);
      assert.deepEqual(companionFetches, [], "Explicitly selected companions must not be fetched over the network");
      assert.deepEqual(errors, []);
      assert.equal(chooserOpened, false, "Dropped companions must not open a file chooser");
      console.log(`${editor.route}: ${useDrop ? "drop" : "picker"} imported ${variant === "obj-uv" ? "OBJ UV seam" : objColors ? "OBJ vertex colors" : variant === "ply-rgb" ? "PLY RGB triangle" : objSet ? "OBJ and explicit material companions alongside an exact independent GLB" : files ? "glTF and explicit companions" : "triangle"} and refused ${variant === "obj-uv" ? "an unavailable OBJ material library" : "invalid " + format.toUpperCase()}; scene membership verified`);
    } catch (error) {
      const visibleText = await page.locator("body").innerText({ timeout: 2_000 }).catch(() => "");
      const notices = await page.evaluate(() => (window as unknown as { meshImportObservations?: string[] }).meshImportObservations).catch(() => undefined);
      const readProbe = await page.evaluate(() => window.__meshReadProbe && ({ armed: window.__meshReadProbe.armed, count: window.__meshReadProbe.count, observed: window.__meshReadProbe.observed, pending: window.__meshReadProbe.pending, nativeAbort: window.__meshReadProbe.nativeAbort })).catch(() => undefined);
      console.error(JSON.stringify({ editor: editor.route, format, variant, url: page.url(), errors, notices, readProbe, visibleText: visibleText.trim().slice(0, 2000) }));
      throw error;
    } finally {
      await context.close();
    }
  }
} finally {
  await browser.close();
}
