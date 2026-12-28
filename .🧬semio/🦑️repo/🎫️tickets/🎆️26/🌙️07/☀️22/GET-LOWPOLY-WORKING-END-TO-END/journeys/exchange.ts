/** 🔀️ Browser journeys of model exchange with independent geometry checks, CAD round trips, history, reload and a timed 100,000-face import.
 * @see ./exchange.md */
import assert from "node:assert/strict";
import { assertSuccessfulImport } from "../import-notices.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { BufferGeometry, Matrix4, Mesh, Quaternion, Vector3, type Object3D } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import type { Journey, Kit, Seat } from "../lowpoly-journeys.ts";

type Point = [number, number, number];
type Triangle = [Point, Point, Point];
type Part = { name: string; at: Point; positions: Point[]; faces: number[][] };
type Surface = { points: string[]; triangles: number; area: number; volume: number };
type Format = "glb" | "obj" | "ply" | "stl";
type CadFormat = "dwg" | "dxf";
type File = { name: string; bytes: Buffer };

const MOD = process.platform === "darwin" ? "Meta" : "Control";
const GRID = { across: 250, along: 400, side: 4 };
const MODES = { add: ["Add to scene", "Zur Szene hinzufügen"], replace: ["Replace scene", "Szene ersetzen"] } as const;

const BOX_CORNERS: Point[] = [[-1, -1.5, -2], [1, -1.5, -2], [1, 1.5, -2], [-1, 1.5, -2], [-1, -1.5, 2], [1, -1.5, 2], [1, 1.5, 2], [-1, 1.5, 2]];
const BOX_QUADS = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];

/** 🧱️ The reference scene: an asymmetric box of quads and a unit tetrahedron, so swapped axes, lost transforms and flipped winding all show. */
export const reference = (shift = 0): Part[] => [
  { name: "box", at: [1 + shift, 1, -1], positions: BOX_CORNERS, faces: BOX_QUADS },
  { name: "tetra", at: [4 + shift, 0, 0], positions: [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1]], faces: [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]] },
];

const placed = (part: Part): Point[] => part.positions.map(point => [point[0] + part.at[0], point[1] + part.at[1], point[2] + part.at[2]]);
const fan = (face: number[]): [number, number, number][] => face.slice(2).map((last, at) => [face[0]!, face[at + 1]!, last]);
const soup = (parts: Part[]): Triangle[] => parts.flatMap(part => { const points = placed(part); return part.faces.flatMap(fan).map(corners => corners.map(at => points[at]!) as Triangle); });

/** 📐️ Order-free summary of a triangle soup: distinct corners, triangle count, area and signed volume (its sign is the winding). */
export function surfaceOf(triangles: Triangle[]): Surface {
  const points = new Set<string>();
  let area = 0, volume = 0;
  for (const triangle of triangles) {
    for (const point of triangle) points.add(point.map(value => Math.round(value * 1000) / 1000 + 0).join(","));
    const [a, b, c] = triangle.map(point => new Vector3(...point)) as [Vector3, Vector3, Vector3];
    area += new Vector3().subVectors(b, a).cross(new Vector3().subVectors(c, a)).length() / 2;
    volume += a.dot(new Vector3().crossVectors(b, c)) / 6;
  }
  return { points: [...points].sort(), triangles: triangles.length, area: Math.round(area * 100) / 100 + 0, volume: Math.round(volume * 100) / 100 + 0 };
}

function objBytes(parts: Part[]): Buffer {
  let offset = 1;
  const lines: string[] = [];
  for (const part of parts) {
    lines.push(`o ${part.name}`, ...placed(part).map(point => `v ${point.join(" ")}`), ...part.faces.map(face => `f ${face.map(at => at + offset).join(" ")}`));
    offset += part.positions.length;
  }
  return Buffer.from(lines.join("\n") + "\n");
}

function plyBytes(parts: Part[], binary: boolean): Buffer {
  const points = parts.flatMap(placed);
  let offset = 0;
  const faces = parts.flatMap(part => { const moved = part.faces.map(face => face.map(at => at + offset)); offset += part.positions.length; return moved; });
  const header = ["ply", `format ${binary ? "binary_little_endian" : "ascii"} 1.0`, `element vertex ${points.length}`, "property float x", "property float y", "property float z", `element face ${faces.length}`, "property list uchar int vertex_indices", "end_header", ""].join("\n");
  if (!binary) return Buffer.from(header + [...points.map(point => point.join(" ")), ...faces.map(face => `${face.length} ${face.join(" ")}`), ""].join("\n"));
  const body = Buffer.alloc(points.length * 12 + faces.reduce((sum, face) => sum + 1 + face.length * 4, 0));
  let at = 0;
  for (const point of points) for (const value of point) at = body.writeFloatLE(value, at);
  for (const face of faces) {
    at = body.writeUInt8(face.length, at);
    for (const index of face) at = body.writeInt32LE(index, at);
  }
  return Buffer.concat([Buffer.from(header), body]);
}

function stlBytes(parts: Part[], binary: boolean): Buffer {
  const triangles = soup(parts).map(triangle => {
    const [a, b, c] = triangle.map(point => new Vector3(...point)) as [Vector3, Vector3, Vector3];
    return { normal: new Vector3().subVectors(b, a).cross(new Vector3().subVectors(c, a)).normalize().toArray(), corners: triangle };
  });
  if (!binary) return Buffer.from(["solid reference", ...triangles.flatMap(({ normal, corners }) => [`facet normal ${normal.join(" ")}`, "outer loop", ...corners.map(point => `vertex ${point.join(" ")}`), "endloop", "endfacet"]), "endsolid reference", ""].join("\n"));
  const bytes = Buffer.alloc(84 + triangles.length * 50);
  bytes.writeUInt32LE(triangles.length, 80);
  triangles.forEach(({ normal, corners }, index) => [normal, ...corners].flat().forEach((value, at) => bytes.writeFloatLE(value, 84 + index * 50 + at * 4)));
  return bytes;
}

/** 🧊️ A GLB container with one node per part, the part's position as node translation. */
function glbBytes(parts: Part[]): Buffer {
  const chunks: Buffer[] = [];
  const bufferViews: object[] = [];
  const accessors: object[] = [];
  let size = 0;
  const accessor = (bytes: Buffer, target: number, rest: object) => {
    bufferViews.push({ buffer: 0, byteOffset: size, byteLength: bytes.length, target });
    chunks.push(bytes);
    size += bytes.length;
    return accessors.push({ bufferView: bufferViews.length - 1, ...rest }) - 1;
  };
  const meshes = parts.map(part => {
    const positions = Buffer.from(new Float32Array(part.positions.flat()).buffer);
    const indices = part.faces.flatMap(fan).flat();
    const low = [0, 1, 2].map(axis => Math.min(...part.positions.map(point => point[axis]!)));
    const high = [0, 1, 2].map(axis => Math.max(...part.positions.map(point => point[axis]!)));
    const position = accessor(positions, 34962, { componentType: 5126, count: part.positions.length, type: "VEC3", min: low, max: high });
    const index = accessor(Buffer.from(new Uint32Array(indices).buffer), 34963, { componentType: 5125, count: indices.length, type: "SCALAR" });
    return { name: part.name, primitives: [{ attributes: { POSITION: position }, indices: index }] };
  });
  const document = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: parts.map((_, at) => at) }], nodes: parts.map((part, at) => ({ name: part.name, mesh: at, translation: part.at })), meshes, accessors, bufferViews, buffers: [{ byteLength: size }] };
  const text = JSON.stringify(document);
  const json = Buffer.from(text + " ".repeat((4 - (Buffer.byteLength(text) % 4)) % 4));
  const head = Buffer.alloc(20), tail = Buffer.alloc(8);
  head.writeUInt32LE(0x46546c67, 0);
  head.writeUInt32LE(2, 4);
  head.writeUInt32LE(28 + json.length + size, 8);
  head.writeUInt32LE(json.length, 12);
  head.writeUInt32LE(0x4e4f534a, 16);
  tail.writeUInt32LE(size, 0);
  tail.writeUInt32LE(0x004e4942, 4);
  return Buffer.concat([head, json, tail, ...chunks]);
}

/** 📦️ The reference scene as an input file of one format; only PLY and STL have a binary variant. */
export function sample(format: Format, binary = false, shift = 0): File {
  const parts = reference(shift);
  const bytes = format === "glb" ? glbBytes(parts) : format === "obj" ? objBytes(parts) : format === "ply" ? plyBytes(parts, binary) : stlBytes(parts, binary);
  return { name: `reference.${format}`, bytes };
}

function loaded(root: Object3D): Triangle[] {
  const triangles: Triangle[] = [];
  root.updateMatrixWorld(true);
  root.traverse(node => { if (node instanceof Mesh) triangles.push(...corners(node.geometry as BufferGeometry, node.matrixWorld)); });
  return triangles;
}

function corners(geometry: BufferGeometry, matrix = new Matrix4()): Triangle[] {
  const positions = geometry.getAttribute("position");
  const index = geometry.getIndex();
  const count = index?.count ?? positions.count;
  assert.equal(count % 3, 0, "incomplete triangle");
  const point = (at: number) => new Vector3().fromBufferAttribute(positions, index ? index.getX(at) : at).applyMatrix4(matrix).toArray() as Point;
  return Array.from({ length: count / 3 }, (_, at) => [point(at * 3), point(at * 3 + 1), point(at * 3 + 2)]);
}

/** 🗜️ Walks the GLB container itself: header, chunks, accessors and node transforms, without any glTF library. */
function container(bytes: Buffer): { triangles: Triangle[]; names: string[]; images: number } {
  assert.equal(bytes.readUInt32LE(0), 0x46546c67, "GLB magic");
  assert.equal(bytes.readUInt32LE(4), 2, "GLB version");
  assert.equal(bytes.readUInt32LE(8), bytes.length, "GLB length");
  const length = bytes.readUInt32LE(12);
  assert.equal(bytes.readUInt32LE(16), 0x4e4f534a, "first chunk is JSON");
  assert.equal(length % 4, 0, "JSON chunk alignment");
  const document = JSON.parse(bytes.subarray(20, 20 + length).toString("utf8"));
  assert.equal(bytes.readUInt32LE(24 + length), 0x004e4942, "second chunk is BIN");
  const bin = bytes.subarray(28 + length, 28 + length + bytes.readUInt32LE(20 + length));
  assert(document.buffers[0].byteLength <= bin.length, "buffer exceeds the BIN chunk");
  const values = (at: number): number[] => {
    const accessor = document.accessors[at], view = document.bufferViews[accessor.bufferView];
    const width = ({ SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4 } as Record<string, number>)[accessor.type]!;
    const [step, read] = ({ 5121: [1, (o: number) => bin.readUInt8(o)], 5123: [2, (o: number) => bin.readUInt16LE(o)], 5125: [4, (o: number) => bin.readUInt32LE(o)], 5126: [4, (o: number) => bin.readFloatLE(o)] } as Record<number, [number, (o: number) => number]>)[accessor.componentType]!;
    const stride = view.byteStride ?? width * step, start = (view.byteOffset ?? 0) + (accessor.byteOffset ?? 0);
    return Array.from({ length: accessor.count * width }, (_, i) => read(start + Math.floor(i / width) * stride + (i % width) * step));
  };
  const triangles: Triangle[] = [], names: string[] = [];
  const visit = (at: number, parent: Matrix4) => {
    const node = document.nodes[at];
    const local = node.matrix ? new Matrix4().fromArray(node.matrix) : new Matrix4().compose(new Vector3(...((node.translation ?? [0, 0, 0]) as Point)), new Quaternion(...((node.rotation ?? [0, 0, 0, 1]) as [number, number, number, number])), new Vector3(...((node.scale ?? [1, 1, 1]) as Point)));
    const world = parent.clone().multiply(local);
    if (node.mesh !== undefined) {
      names.push(node.name ?? document.meshes[node.mesh].name);
      for (const primitive of document.meshes[node.mesh].primitives) {
        assert.equal(primitive.mode ?? 4, 4, "triangle primitives");
        const positions = values(primitive.attributes.POSITION);
        const indices = primitive.indices === undefined ? Array.from({ length: positions.length / 3 }, (_, i) => i) : values(primitive.indices);
        const point = (i: number) => new Vector3().fromArray(positions, indices[i]! * 3).applyMatrix4(world).toArray() as Point;
        for (let i = 0; i < indices.length; i += 3) triangles.push([point(i), point(i + 1), point(i + 2)]);
      }
    }
    for (const child of node.children ?? []) visit(child, world);
  };
  for (const at of document.scenes[document.scene ?? 0].nodes) visit(at, new Matrix4());
  return { triangles, names, images: document.images?.length ?? 0 };
}

const arrayBuffer = (bytes: Buffer): ArrayBuffer => new Uint8Array(bytes).buffer;

/** 🔭️ Reads a file without the app: three.js loaders, and for GLB the container walk cross-checked by GLTFLoader when no image needs a DOM. */
export async function read(format: Format, bytes: Buffer): Promise<{ surface: Surface; names: string[] }> {
  if (format === "glb") {
    const own = container(bytes);
    const surface = surfaceOf(own.triangles);
    if (!own.images) assert.deepEqual(surfaceOf(loaded((await new GLTFLoader().parseAsync(arrayBuffer(bytes), "")).scene)), surface, "GLTFLoader and the container walk disagree");
    return { surface, names: own.names };
  }
  if (format === "obj") {
    const root = new OBJLoader().parse(bytes.toString("utf8"));
    return { surface: surfaceOf(loaded(root)), names: root.children.map(child => child.name) };
  }
  const geometry = (format === "ply" ? new PLYLoader() : new STLLoader()).parse(arrayBuffer(bytes));
  return { surface: surfaceOf(corners(geometry)), names: [] };
}

/** 🕸️ An upward-facing height field in OBJ text. */
export function grid(across: number = GRID.across, along: number = GRID.along): File {
  const { side } = GRID;
  const lines = ["o grid"];
  for (let j = 0; j <= along; j += 1) for (let i = 0; i <= across; i += 1) lines.push(`v ${((i / across - 0.5) * side).toFixed(4)} ${(0.05 * Math.sin(i / 10) * Math.sin(j / 16)).toFixed(4)} ${((j / along - 0.5) * side).toFixed(4)}`);
  const at = (i: number, j: number) => j * (across + 1) + i + 1;
  for (let j = 0; j < along; j += 1) for (let i = 0; i < across; i += 1) lines.push(`f ${at(i, j)} ${at(i, j + 1)} ${at(i + 1, j + 1)} ${at(i + 1, j)}`);
  return { name: "grid.obj", bytes: Buffer.from(lines.join("\n") + "\n") };
}

export default (kit: Kit): Record<string, Journey> => {
  const { MODEL, matrix, until, timed, boot, closePanels, shot, scene, worldPoints, sleep } = kit;

  const shownTriangles = async (seat: Seat): Promise<Triangle[]> => {
    const state = await scene(seat);
    return state.instances.flatMap(instance => {
      const mesh = state.meshes.get(instance.meshId);
      if (!mesh) return [];
      const points = worldPoints(instance, mesh.positions).map(([x, y, z]) => [x, z, -y] as Point);
      return Array.from({ length: mesh.indices.length / 3 }, (_, at) => [0, 1, 2].map(corner => points[mesh.indices[at * 3 + corner]!]!) as Triangle);
    });
  };

  const shows = (seat: Seat, what: string, expected: Surface) => until(what, async () => {
    assert.deepEqual(surfaceOf(await shownTriangles(seat)), expected);
    return true;
  });

  const instances = async (seat: Seat) => JSON.parse((await seat.page.locator(MODEL).first().getAttribute("data-instances-json")) ?? "[]") as { id: string; label: string; position: Point }[];
  const labels = async (seat: Seat) => (await instances(seat)).map(instance => instance.label).sort();

  async function stage(seat: Seat, verb: string, values: Record<string, string>, accepted: readonly string[] = []) {
    assert.equal(await matrix.clickCommandRow(seat.page, verb), "ok", `command ${verb}`);
    for (const [key, value] of Object.entries(values)) {
      const seated: string = await matrix.fillStagedArgument(seat.page, key, value, "");
      assert(seated === `${key}=${value}` || accepted.some(label => seated.startsWith(`${key}=${label}`)), `command ${verb} argument ${key}: ${seated}`);
    }
  }

  const submit = async (seat: Seat, verb: string) => assert.equal(await matrix.submitStagedVerb(seat.page, verb), "ok", `execute ${verb}`);

  async function importFile(seat: Seat, file: File, mode: keyof typeof MODES, latency: string, effect: () => Promise<unknown>) {
    seat.picker = file;
    await stage(seat, "loadMeshRequest", { mode }, MODES[mode]);
    await assertSuccessfulImport(seat.page, () => timed(seat, latency, () => submit(seat, "loadMeshRequest"), effect));
    assert.equal(seat.picker, null, "the file picker never opened");
    await closePanels(seat);
  }

  async function importReference(seat: Seat, format: Format, binary = false, shift = 0) {
    const file = sample(format, binary, shift);
    const { surface } = await read(format, file.bytes);
    assert.deepEqual(surface, surfaceOf(soup(reference(shift))), `the generated ${format} file is not the reference`);
    await importFile(seat, file, "replace", `import ${format}${binary ? " binary" : ""}`, () => shows(seat, `the imported ${format}`, surface));
  }

  async function exportFile(seat: Seat, format: Format | CadFormat | "json", variant: string): Promise<File> {
    const labels = format === "dwg" || format === "dxf" ? [format.toUpperCase()] : [];
    await stage(seat, "exportMesh", { format: variant }, labels);
    const waiting = seat.page.waitForEvent("download", { timeout: 90_000 });
    waiting.catch(() => undefined);
    const download = await timed(seat, `export ${variant}`, () => submit(seat, "exportMesh"), () => waiting);
    const suggested = download.suggestedFilename();
    assert(suggested.endsWith(`.${format}`), `download is named ${suggested}`);
    const path = join(seat.out, `io-${variant}.${format}`);
    await download.saveAs(path);
    await closePanels(seat);
    return { name: suggested, bytes: readFileSync(path) };
  }

  const variants = (format: Format) => (format === "ply" || format === "stl" ? [format, `${format}-binary`] : [format]);

  function checkEncoding(format: Format, variant: string, bytes: Buffer) {
    const binary = variant.endsWith("-binary");
    if (format === "ply") assert(bytes.subarray(0, 64).toString("latin1").includes(`format ${binary ? "binary_little_endian" : "ascii"} 1.0`), `${variant} encoding`);
    if (format === "stl") assert.equal(binary ? bytes.length === 84 + 50 * bytes.readUInt32LE(80) : bytes.toString("utf8").startsWith("solid"), true, `${variant} encoding`);
    if (format === "obj") assert.deepEqual([3, 4].map(size => bytes.toString("utf8").split("\n").filter(line => line.startsWith("f ") && line.trim().split(/\s+/u).length === size + 1).length), [4, 6], "OBJ keeps triangles and quads");
  }

  const importJourney = (format: Format): Journey => async seat => {
    await boot(seat);
    await importReference(seat, format);
    if (format === "glb" || format === "obj") assert.deepEqual(await labels(seat), ["box", "tetra"], "object names after import");
    else assert.equal((await instances(seat)).length, 1, "one object named after the file");
    if (format === "ply" || format === "stl") await importReference(seat, format, true, 1);
    await kit.rendered(seat, MODEL, 200);
    await shot(seat, `io-import-${format}`);
  };

  const stagedImport: Journey = async seat => {
    await boot(seat);
    const across = 45;
    const along = 30;
    const file = grid(across, along);
    assert(Math.ceil(file.bytes.length / 3) * 4 > 65_536, "the encoded fixture must cross the ordinary command limit");
    assert(file.bytes.length <= 8 * 1024 * 1024, "the fixture must fit the file picker");
    const { names, surface } = await read("obj", file.bytes);
    assert.deepEqual(names, ["grid"]);
    assert.equal(surface.triangles, across * along * 2);
    assert.equal(surface.points.length, (across + 1) * (along + 1));
    await importFile(seat, file, "replace", "import staged OBJ", () => until("the complete staged OBJ", async () => {
      assert.deepEqual(await labels(seat), names);
      const shown = surfaceOf(await shownTriangles(seat));
      assert.equal(shown.triangles, surface.triangles);
      assert.deepEqual(shown.points, surface.points);
      return true;
    }));
    await kit.rendered(seat, MODEL, 200);
    await shot(seat, "io-import-staged-obj");
  };

  const exportJourney = (format: Format): Journey => async seat => {
    await boot(seat);
    await importReference(seat, "obj");
    for (const variant of variants(format)) {
      const file = await exportFile(seat, format, variant);
      checkEncoding(format, variant, file.bytes);
      const found = await read(format, file.bytes);
      assert.deepEqual(found.surface, surfaceOf(soup(reference())), `exported ${variant}`);
      if (format === "glb" || format === "obj") assert.deepEqual([...found.names].sort(), ["box", "tetra"], "exported object names");
      seat.notes.push(`${variant}: ${file.name}, ${file.bytes.length} bytes, ${found.surface.triangles} triangles`);
    }
    await shot(seat, `io-export-${format}`);
  };

  const exportVisibility: Journey = async seat => {
    await boot(seat);
    await importReference(seat, "obj");
    const hidden = (await instances(seat)).find(instance => instance.label === "tetra");
    assert(hidden, "the imported tetrahedron is present");
    const key = await seat.page.evaluate(id => CSS.escape(`lowpoly-document.${id}`), hidden.id);
    const row = seat.page.locator(`[data-slot="tree-item-row"][data-ui-node-key=${key}]`).first();
    const openOutline = async () => {
      if (!(await row.isVisible())) await kit.press(seat, '[id="framework.panel.artifact"]');
      await row.waitFor({ timeout: 30_000 });
      await row.hover();
    };

    await openOutline();
    await row.getByRole("button", { name: /^(Hide|Ausblenden)$/iu }).click();
    const visibleSurface = surfaceOf(soup(reference().filter(part => part.name === "box")));
    await shows(seat, "only the visible box", visibleSurface);
    await closePanels(seat);

    const geometry = await read("obj", (await exportFile(seat, "obj", "obj")).bytes);
    assert.deepEqual(geometry.surface, visibleSurface, "OBJ contains only visible geometry");
    assert.deepEqual(geometry.names, ["box"]);

    const file = await exportFile(seat, "json", "json");
    const snapshot = JSON.parse(file.bytes.toString("utf8")) as { objects: { name: string }[] };
    assert.deepEqual(snapshot.objects.map(object => object.name).sort(), ["box", "tetra"], "JSON retains the whole document");

    await openOutline();
    await row.getByRole("button", { name: /^(Show|Einblenden)$/iu }).click();
    await shows(seat, "the original two-object model", surfaceOf(soup(reference())));
  };

  const roundTrip = (format: Format): Journey => async seat => {
    await boot(seat);
    await importReference(seat, "obj");
    const expected = surfaceOf(soup(reference()));
    for (const variant of variants(format)) {
      const file = await exportFile(seat, format, variant);
      await importFile(seat, { name: "cube.obj", bytes: kit.cubeObj() }, "replace", "import cube", () => until("the cube", async () => (await shownTriangles(seat)).length === 12 && (await instances(seat)).length === 1));
      await importFile(seat, file, "replace", `reimport ${variant}`, () => shows(seat, `the reimported ${variant}`, expected));
      if (format === "glb" || format === "obj") assert.deepEqual(await labels(seat), ["box", "tetra"], "object names after the round trip");
    }
    await shot(seat, `io-roundtrip-${format}`);
  };

  const cadRoundTrip = (format: CadFormat): Journey => async seat => {
    await boot(seat);
    await importReference(seat, "obj");
    const expected = surfaceOf(soup(reference()));
    const file = await exportFile(seat, format, format);
    if (format === "dwg") assert.equal(file.bytes.subarray(0, 6).toString("ascii"), "AC1024");
    else assert.match(file.bytes.subarray(0, 512).toString("ascii"), /(?:^|\r?\n)\s*0\r?\nSECTION\r?\n/u);
    await importReference(seat, "obj", false, 9);
    await importFile(seat, file, "replace", `reimport ${format}`, () => shows(seat, `the reimported ${format}`, expected));
    await kit.rendered(seat, MODEL, 200);
    await shot(seat, `io-roundtrip-${format}`);
  };

  const press = async (seat: Seat, keys: string) => {
    await seat.page.locator(MODEL).first().focus();
    await seat.page.keyboard.press(keys);
  };

  const undoRedo: Journey = async seat => {
    await boot(seat);
    const before = await shownTriangles(seat);
    const initial = surfaceOf(before);
    const count = (await instances(seat)).length;
    const added = surfaceOf([...before, ...soup(reference())]);
    await importFile(seat, sample("glb"), "add", "import glb (add)", () => shows(seat, "the added reference", added));
    assert.equal((await instances(seat)).length, count + 2, "add mode keeps the existing objects");
    await timed(seat, "undo import", () => press(seat, `${MOD}+z`), () => shows(seat, "the scene before the import", initial));
    assert.equal((await instances(seat)).length, count, "one undo reverts the whole import");
    await timed(seat, "redo import", () => press(seat, `${MOD}+Shift+z`), () => shows(seat, "the added reference again", added));
    await importReference(seat, "stl");
    await timed(seat, "undo replace", () => press(seat, `${MOD}+z`), () => shows(seat, "the scene before the replacement", added));
    assert.equal((await instances(seat)).length, count + 2, "one undo restores every replaced object");
    await timed(seat, "redo replace", () => press(seat, `${MOD}+Shift+z`), () => shows(seat, "the replacement again", surfaceOf(soup(reference()))));
    await shot(seat, "io-import-undo-redo");
  };

  const reloadAfterImport: Journey = async seat => {
    await boot(seat);
    await importReference(seat, "glb");
    const names = await labels(seat);
    await sleep(3_000);
    seat.latencies.push({ name: "reload after import", ms: await boot(seat, () => seat.page.reload({ waitUntil: "commit" })) });
    await shows(seat, "the imported scene after reload", surfaceOf(soup(reference())));
    assert.deepEqual(await labels(seat), names, "object names after reload");
    await shot(seat, "io-import-reload");
  };

  const fingerprint = (seat: Seat) => seat.page.evaluate(host => {
    const element = document.querySelector(host)!;
    const text = (element.getAttribute("data-instances-json") ?? "") + (element.getAttribute("data-meshes-json") ?? "");
    let hash = 2166136261;
    for (let at = 0; at < text.length; at += 1) hash = Math.imul(hash ^ text.charCodeAt(at), 16777619);
    return `${text.length}:${hash >>> 0}`;
  }, MODEL);

  async function orbit(seat: Seat, button: "middle" | "left"): Promise<number[]> {
    const box = (await seat.page.locator(`${MODEL} canvas`).first().boundingBox())!;
    const x = box.x + box.width / 2, y = box.y + box.height / 2;
    await seat.page.evaluate(() => {
      const store = window as unknown as { ioFrames: number[] | null };
      store.ioFrames = [];
      let last: number | undefined;
      const tick = (now: number) => {
        if (!store.ioFrames) return;
        if (last !== undefined) store.ioFrames.push(now - last);
        last = now;
        requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
    });
    await seat.page.mouse.move(x, y);
    await seat.page.mouse.down({ button });
    for (let step = 1; step <= 90; step += 1) {
      await seat.page.mouse.move(x + 220 * Math.sin((step / 90) * Math.PI * 1.5), y + 40 * Math.sin((step / 90) * Math.PI));
      await sleep(16);
    }
    await seat.page.mouse.up({ button });
    return seat.page.evaluate(() => {
      const store = window as unknown as { ioFrames: number[] | null };
      const frames = store.ioFrames ?? [];
      store.ioFrames = null;
      return frames;
    });
  }

  const hundredThousand: Journey = async seat => {
    await boot(seat);
    const file = grid();
    const faces = GRID.across * GRID.along;
    assert.equal(faces, 100_000);
    assert(file.bytes.length <= 8 * 1024 * 1024, `grid file is ${file.bytes.length} bytes, over the import limit`);
    assert.equal((await read("obj", file.bytes)).surface.triangles, faces * 2, "the generated file holds 100,000 quads");
    seat.notes.push(`grid.obj: ${file.bytes.length} bytes, ${faces} quads`);
    await importFile(seat, file, "replace", "import 100k faces", () => until("the 100,000-face object", () => seat.page.evaluate(({ host, triangles }) => {
      const element = document.querySelector(host)!;
      const listed = JSON.parse(element.getAttribute("data-instances-json") ?? "[]") as { label: string }[];
      if (listed.length !== 1 || listed[0]!.label !== "grid") return false;
      const meshes = JSON.parse(element.getAttribute("data-meshes-json") ?? "[]") as { data: { indices: number[] } }[];
      return meshes.length === 1 && meshes[0]!.data.indices.length === triangles * 3;
    }, { host: MODEL, triangles: faces * 2 }), 600_000));
    await kit.rendered(seat, MODEL, 500);
    await shot(seat, "perf-import-100k");

    const view = await kit.camera(seat);
    let button: "middle" | "left" = "middle";
    let frames = await orbit(seat, button);
    if (JSON.stringify((await kit.camera(seat)).position) === JSON.stringify(view.position)) {
      button = "left";
      frames = await orbit(seat, button);
    }
    await until("an orbited camera", async () => JSON.stringify((await kit.camera(seat)).position) !== JSON.stringify(view.position));
    assert(frames.length > 0, "no animation frame while orbiting");
    const sorted = [...frames].sort((left, right) => left - right);
    const quantile = (share: number) => Math.round(sorted[Math.min(sorted.length - 1, Math.floor(share * sorted.length))]! * 10) / 10;
    seat.latencies.push({ name: "orbit frame p50", ms: quantile(0.5) }, { name: "orbit frame p95", ms: quantile(0.95) }, { name: "orbit frame max", ms: quantile(1) });
    seat.notes.push(`orbit with the ${button} button: ${frames.length} frames, software rendering (swiftshader)`);

    await boot(seat, () => seat.page.reload({ waitUntil: "commit" }));
    await kit.engagement(seat, "select-mesh");
    await closePanels(seat);
    await timed(seat, "100k pick object", () => kit.clickWorld(seat, [0, 0, 0]), () => until("a selected object", async () => (await kit.selection(seat)).selectedIds.length > 0));
    const before = await fingerprint(seat);
    await stage(seat, "translateSelection", { dx: "1" });
    await timed(seat, "100k edit (translate)", () => submit(seat, "translateSelection"), () => until("the moved object", async () => (await fingerprint(seat)) !== before, 300_000));
    await closePanels(seat);
    await timed(seat, "100k undo", () => press(seat, `${MOD}+z`), () => until("the object back in place", async () => (await fingerprint(seat)) === before, 300_000));
    await shot(seat, "perf-edit-100k");
  };

  const formats: Format[] = ["glb", "obj", "ply", "stl"];
  return {
    "io-export-visibility": exportVisibility,
    ...Object.fromEntries(formats.flatMap(format => [[`io-import-${format}`, importJourney(format)], [`io-export-${format}`, exportJourney(format)], [`io-roundtrip-${format}`, roundTrip(format)]])),
    "io-roundtrip-dwg": cadRoundTrip("dwg"),
    "io-roundtrip-dxf": cadRoundTrip("dxf"),
    "io-import-staged-obj": stagedImport,
    "io-import-undo-redo": undoRedo,
    "io-import-reload": reloadAfterImport,
    "perf-import-100k": hundredThousand,
  };
};
