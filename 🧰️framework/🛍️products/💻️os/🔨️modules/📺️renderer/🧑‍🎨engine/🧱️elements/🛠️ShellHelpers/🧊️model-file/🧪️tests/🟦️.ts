/** 🔮️ three.js reads the shared model files and states what has to come out of them; the TypeScript converter writes the
 * document and bytes the Rust converter recorded, and refuses the same files with the same statements. */
import { describe, expect, test } from "vitest";
import { Box3, type BufferGeometry, type Object3D, Vector3 } from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { OBJLoader } from "three/examples/jsm/loaders/OBJLoader.js";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import { ModelFault, modelGlbStepsV1 } from "../🔄️conversion/🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json";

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
