/** 🔮️ three.js reads the shared model files and states what has to come out of them; the TypeScript converter writes the
 * document and bytes the Rust converter recorded, and refuses the same files with the same statements. */
import { describe, expect, test } from "vitest";
import { Box3, type BufferGeometry, type Object3D, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { MTLLoader } from "three/examples/jsm/loaders/MTLLoader.js";
import materialFixture from "./🧫️fixtures/obj-material.json";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { ModelFault, modelGlbStepsV1 } from "../🔄️conversion/🟦️.ts";
import { modelFilesV1 } from "../🟦️.ts";
import { readBlobSliceV1 } from "../../🔩️plumbing/📥️downloads-and-file-requests/📖️bounded-blob.ts";
import fixtures from "./🧫️fixtures/🔣️.json";
import budget from "./🧫️fixtures/model-size-budget.json";

globalThis.ProgressEvent ??= class extends Event {} as unknown as typeof ProgressEvent;

type Row = (typeof fixtures.models)[number] & { text?: string; base64?: string };
type Drawn = Object3D & { isMesh?: boolean; isLineSegments?: boolean; geometry: BufferGeometry; material: { name: string } | { name: string }[] };
type Read = { objects: { geometry: BufferGeometry; lines: boolean }[]; layers: string[] };

const bytes = (row: Row): ArrayBuffer => Uint8Array.from(row.base64 === undefined ? new TextEncoder().encode(row.text) : Buffer.from(row.base64, "base64")).buffer;

/** 🗂️ The drawn objects of a three.js scene and their layers, several objects by name and one object by its materials. */
function scene(root: Object3D): Read {
  const drawn: Drawn[] = [];
  root.traverse((object) => {
    const candidate = object as Drawn;
    if (candidate.isMesh || candidate.isLineSegments) drawn.push(candidate);
  });
  const names = new Set(drawn.map((object) => object.name));
  const materials = drawn.flatMap((object) => [object.material].flat().map((material) => material.name));
  return { objects: drawn.map((object) => ({ geometry: object.geometry, lines: !object.isMesh })), layers: [...new Set(names.size > 1 ? drawn.map((object) => object.name) : materials)] };
}

const READERS: Record<string, (data: ArrayBuffer) => Promise<Read>> = {
  obj: async (data) => scene(new OBJLoader().parse(new TextDecoder().decode(data))),
  stl: async (data) => {
    const geometry = new STLLoader().parse(data);
    return { objects: [{ geometry, lines: false }], layers: (geometry.userData.groupNames as string[] | undefined) ?? [""] };
  },
  ply: async (data) => ({ objects: [{ geometry: new PLYLoader().parse(data), lines: false }], layers: [""] }),
  gltf: async (data) => {
    const loaded = await new GLTFLoader().parseAsync(new TextDecoder().decode(data).replace(/,\s*"images":\s*\[[^\]]*\]/, ""), "");
    return { ...scene(loaded.scene), layers: ["Tri"] };
  },
};

// PLYLoader reads no `edge` elements, so the converters are the only readers of PLY lines.

/** 🧭️ STL is Z-up millimetres and PLY Z-up metres; OBJ and glTF already are Y-up metres. */
function placed(format: string, point: Vector3): Vector3 {
  if (format === "stl") return new Vector3(point.x, point.z, -point.y).multiplyScalar(0.001);
  if (format === "ply") return new Vector3(point.x, point.z, -point.y);
  return point;
}

describe("shared model files", () => {
  for (const row of fixtures.models as Row[]) {
    test(row.case, async () => {
      const read = await READERS[row.format]!(bytes(row));
      let triangles = 0;
      let lines = 0;
      const box = new Box3();
      for (const { geometry, lines: isLine } of read.objects) {
        const positions = geometry.getAttribute("position");
        const count = geometry.getIndex()?.count ?? positions.count;
        if (isLine) lines += count / 2;
        else triangles += count / 3;
        for (let index = 0; index < positions.count; index++) box.expandByPoint(placed(row.format, new Vector3().fromBufferAttribute(positions, index)));
      }
      expect({ triangles, lines }).toEqual({ triangles: row.triangles, lines: row.format === "ply" ? 0 : row.lines });
      expect(read.layers).toEqual(row.layers);
      for (const [actual, expected] of [[box.min, row.min], [box.max, row.max]] as const) actual.toArray().forEach((value, axis) => expect(value).toBeCloseTo(expected[axis]!, 6));
    });
  }
});

const MAXIMUM = 2 * 1_024 * 1_024;

function converted(name: string, data: ArrayBuffer): Uint8Array {
  const steps = modelGlbStepsV1(name, "", new Uint8Array(data), MAXIMUM);
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
}

test("a mesh that cannot fit the GLB limit stops before output assembly", () => {
  const obj = budget.vertices + budget.face.repeat(budget.triangles);
  const source = new TextEncoder().encode(obj);
  expect(source.byteLength).toBeLessThan(budget.maximumBytes);
  const reference = scene(new OBJLoader().parse(obj));
  const corners = reference.objects.reduce((count, object) => count + object.geometry.getAttribute("position").count, 0);
  expect(corners / 3).toBe(budget.triangles);
  expect(corners * Uint32Array.BYTES_PER_ELEMENT).toBeGreaterThan(budget.maximumBytes);
  const steps = modelGlbStepsV1(budget.name, "", source, budget.maximumBytes);
  expect(() => steps.next()).toThrow("model.too-large");
});

test("a checked GLB obeys the same exact size boundary", () => {
  const by = new TextEncoder().encode(budget.vertices + budget.face);
  const glb = Uint8Array.from(converted(budget.name, by.buffer));
  expect(() => modelGlbStepsV1("bounded.glb", "", glb, glb.length - 1).next()).toThrow("model.too-large");
  const exact = modelGlbStepsV1("bounded.glb", "", glb, glb.length);
  expect(exact.next().done).toBe(false);
  expect(exact.next()).toEqual({ done: true, value: glb });
});

test("the picker refuses an expansion over its limit even when the original fits inline", async () => {
  const file = new File([budget.vertices + budget.face.repeat(budget.triangles)], budget.name);
  const result = await modelFilesV1([file], budget.maximumBytes, budget.maximumBytes, {
    signal: new AbortController().signal, progress: () => {},
  });
  expect(result).toEqual([{ name: budget.name, refusal: "semio-refused:too-large" }]);
});

test("a wide PLY property yields before its unneeded values finish parsing", () => {
  const { header, geometry, values, triangles } = budget.plyList;
  const text = `${header}${geometry}${values + 1} ${"0 ".repeat(values)}`;
  const unreadable = new TextEncoder().encode(text + "bad\n");
  const steps = modelGlbStepsV1("wide.ply", "", unreadable, MAXIMUM);
  expect(steps.next().done).toBe(false);
  expect(() => { for (const _ of steps) {} }).toThrow("model.malformed");
  const valid = new TextEncoder().encode(text + "0\n");
  const expected = new PLYLoader().parse(Uint8Array.from(valid).buffer);
  expect((expected.getIndex()?.count ?? expected.getAttribute("position").count) / 3).toBe(triangles);
  const result = converted("wide.ply", valid.buffer);
  const length = new DataView(result.buffer, result.byteOffset).getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(result.subarray(20, 20 + length)));
  expect(document.accessors[document.meshes[0].primitives[0].indices].count / 3).toBe(triangles);
});

test("a wide OBJ face yields during triangulation and preserves all triangles", () => {
  const { vertices, triangles } = budget.wideObj;
  const ring = Array.from({ length: vertices }, (_, index) => {
    const angle = index * 2 * Math.PI / vertices;
    return `v ${Math.cos(angle)} ${Math.sin(angle)} 0`;
  });
  const face = `f ${ring.map((_, index) => index + 1).join(" ")}`;
  const obj = `${ring.join("\n")}\n${face}\n# ${"padding ".repeat(512)}\n`;
  const source = new TextEncoder().encode(obj);
  const steps = modelGlbStepsV1("wide.obj", "", source, MAXIMUM);
  expect(steps.next().value).toBeLessThan(0.7);
  expect(steps.return(new Uint8Array()).done).toBe(true);
  const reference = scene(new OBJLoader().parse(obj));
  expect(reference.objects[0]!.geometry.getAttribute("position").count / 3).toBe(triangles);
  const result = converted("wide.obj", source.buffer);
  const length = new DataView(result.buffer, result.byteOffset).getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(result.subarray(20, 20 + length)));
  expect(document.accessors[document.meshes[0].primitives[0].indices].count / 3).toBe(triangles);
});

test("OBJ texture seams survive conversion", () => {
  const row = fixtures.models.find((item) => item.case === "obj texture seams and relative indices")!;
  const source = new OBJLoader().parse(row.text!);
  let reference: BufferGeometry | undefined;
  source.traverse((object) => { if ((object as Drawn).geometry) reference = (object as Drawn).geometry; });
  const uv = reference!.getAttribute("uv");
  const glb = converted(row.name, bytes(row));
  const jsonLength = new DataView(glb.buffer, glb.byteOffset).getUint32(12, true);
  const document = JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + jsonLength)));
  const primitive = document.meshes[0].primitives[0], accessor = document.accessors[primitive.attributes.TEXCOORD_0];
  const binary = 28 + jsonLength, uvView = document.bufferViews[accessor.bufferView], indexView = document.bufferViews[document.accessors[primitive.indices].bufferView];
  const values = new DataView(glb.buffer, glb.byteOffset + binary + uvView.byteOffset, uvView.byteLength);
  const indices = new DataView(glb.buffer, glb.byteOffset + binary + indexView.byteOffset, indexView.byteLength);
  expect(accessor.count).toBe(5);
  expect(Array.from({ length: uv.count }, (_, i) => { const at = indices.getUint32(i * 4, true); return [values.getFloat32(at * 8, true), values.getFloat32(at * 8 + 4, true)]; }))
    .toEqual(Array.from({ length: uv.count }, (_, i) => [uv.getX(i), uv.getY(i)]));
});

test("embedded glTF base64 decoding yields between chunks and rejects invalid late bytes", () => {
  const row = fixtures.models.find((item) => item.name === "tri.gltf")!;
  const document = JSON.parse(row.text!), data = Buffer.alloc(300_000);
  document.buffers[0].uri = `data:application/octet-stream;base64,${data.toString("base64")}`;
  document.buffers[0].byteLength = data.length;
  const input = (value: unknown) => new TextEncoder().encode(JSON.stringify(value));
  const steps = modelGlbStepsV1("chunk.gltf", "", input(document), MAXIMUM);
  expect(steps.next().value).toBe(0.2);
  expect(steps.next().value).toBe(0.2);
  steps.return(undefined as never);
  for (const tail of ["!AAA", "=AAA", "AA=A", "A==="]) {
    const invalid = structuredClone(document), uri = invalid.buffers[0].uri as string;
    invalid.buffers[0].uri = uri.slice(0, -4) + tail;
    expect(() => converted("chunk.gltf", input(invalid).buffer)).toThrow();
  }
});

test("PLY uchar RGB is linear vertex color on a white base", async () => {
  for (const row of (fixtures.models as Row[]).filter((entry) => entry.case.startsWith("ply uchar RGB "))) {
    const expected = new PLYLoader().parse(bytes(row)).getAttribute("color");
    const output = converted(row.name, bytes(row));
    const gltf = await new GLTFLoader().parseAsync(Uint8Array.from(output).buffer, "");
    const mesh = gltf.scene.children[0] as unknown as { geometry: BufferGeometry; material: { color: { toArray(): number[] } } };
    expect(Array.from(mesh.geometry.getAttribute("color").array)).toEqual(Array.from(expected.array));
    expect(mesh.material.color.toArray()).toEqual([1, 1, 1]);
  }
});

describe("the TypeScript converter", () => {
  for (const row of fixtures.models as (Row & { name: string; glb: { document: unknown; binary: string } })[]) {
    test(row.case, () => {
      const glb = converted(row.name, bytes(row));
      const length = new DataView(glb.buffer, glb.byteOffset).getUint32(12, true);
      expect(JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + length)))).toEqual(JSON.parse(JSON.stringify(row.glb.document)));
      expect(Buffer.from(glb.subarray(28 + length)).toString("base64")).toBe(row.glb.binary);
    });
  }
  for (const row of fixtures.refusals as { case: string; name: string; text?: string; base64?: string; statement: string }[]) {
    test(row.case, () => {
      let statement = "accepted";
      try {
        converted(row.name, bytes(row as unknown as Row));
      } catch (error) {
        if (!(error instanceof ModelFault)) throw error;
        statement = error.statement;
      }
      expect(statement).toBe(row.statement);
    });
  }
  test("no cut or flipped byte of any sample fails other than with a stated fault", () => {
    for (const row of fixtures.models as Row[]) {
      const data = new Uint8Array(bytes(row));
      for (let at = 0; at < data.length; at++) {
        const flipped = data.slice(), digit = data.slice();
        flipped[at]! ^= 0xff;
        digit[at] = 57;
        for (const copy of [data.slice(0, at), flipped, digit]) {
          try {
            converted((row as Row & { name: string }).name, copy.buffer);
          } catch (error) {
            expect(error).toBeInstanceOf(ModelFault);
          }
        }
      }
    }
  });
});

test("OBJ external material library is required by the independent readers", () => {
  const object = new OBJLoader().parse(materialFixture.obj);
  const materials = new MTLLoader().parse(materialFixture.mtl, "");
  expect(object).toHaveProperty("materialLibraries", ["surface.mtl"]);
  expect(materials.materialsInfo.painted).toMatchObject({ kd: [0.2, 0.4, 0.6], map_kd: "texture.png" });
  expect(() => converted("material.obj", new TextEncoder().encode(materialFixture.obj).buffer)).toThrow("model.external");
  const encode = (text: string) => new TextEncoder().encode(text).buffer;
  expect(() => converted("material.obj", encode(materialFixture.obj.replace("mtllib surface.mtl", "mtllib \\\n surface.mtl")))).toThrow("model.external");
  expect(converted("material.obj", encode(materialFixture.obj.replace("mtllib surface.mtl", "# mtllib surface.mtl"))).length).toBeGreaterThan(0);
});


test("pending model preview receives the verified GLB even when the import keeps a small OBJ", async () => {
  const row = (fixtures.models as Row[]).find((candidate) => candidate.format === "obj")!;
  const original = new File([bytes(row)], row.name, { type: "text/plain" });
  const previews: File[] = [];
  const result = await modelFilesV1([original], MAXIMUM, MAXIMUM, { signal: new AbortController().signal, progress() {}, preview: file => previews.push(file) });
  expect(result).toEqual([{ name: row.name, file: original }]);
  expect(previews).toHaveLength(1);
  expect(previews[0]!.type).toBe("model/gltf-binary");
  const loaded = await new GLTFLoader().parseAsync(await readBlobSliceV1(previews[0]!, new AbortController().signal), "");
  const reference = await READERS.obj!(bytes(row));
  expect(scene(loaded.scene).objects.length).toBe(reference.objects.length);
  expect(new Box3().setFromObject(loaded.scene).min.toArray()).toEqual(new Box3().setFromObject(new OBJLoader().parse(row.text!)).min.toArray());
});

test("an aborted or invalid model never publishes a preview", async () => {
  const previews: File[] = [];
  const cancelled = new AbortController();
  cancelled.abort();
  await expect(modelFilesV1([new File(["v 0 0 0"], "invalid.obj")], MAXIMUM, MAXIMUM, { signal: cancelled.signal, progress() {}, preview: file => previews.push(file) })).rejects.toBeDefined();
  await modelFilesV1([new File(["not a mesh"], "invalid.obj")], MAXIMUM, MAXIMUM, { signal: new AbortController().signal, progress() {}, preview: file => previews.push(file) });
  expect(previews).toEqual([]);
});
