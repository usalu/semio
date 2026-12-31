/** 🧱️ Independent glTF and schema checks for the reusable building example. */
import { describe, expect, test } from "bun:test";
import { NodeIO } from "@gltf-transform/core";
import Ajv from "ajv";

const assembly = await Bun.file(new URL("../🏠️two-dwellings.json", import.meta.url)).json();
const schema = await Bun.file(new URL("../🧬️assembly.schema.json", import.meta.url)).json();
const picker = await Bun.file(new URL("../../../✏️editor/📚️examples/🧪️tests/🧫️picker/🔣️.json", import.meta.url)).json();
const source = new Uint8Array(await Bun.file(new URL("../🏠️two-dwellings-source.glb", import.meta.url)).arrayBuffer());
const document = await new NodeIO().readBinary(source);
const root = document.getRoot();
const nodes = root.listNodes();
const meshes = root.listMeshes();
const vectors = picker.components as { id: string; bounds: number[]; instances?: Record<string, number>; triangles?: number }[];
const close = (a: number, b: number) => expect(Math.abs(a - b)).toBeLessThan(0.00001);

describe("reusable building component example", () => {
  test("assembly follows its language-neutral schema and has distinct placement identities", () => {
    const validate = new Ajv().compile(schema);
    expect(validate(assembly), JSON.stringify(validate.errors)).toBe(true);
    expect(new Set(assembly.instances.map((instance: { id: string }) => instance.id)).size).toBe(assembly.instances.length);
  });

  test("glTF nodes reuse the definitions at the declared placements", () => {
    const expected = vectors.find((vector) => vector.id === "authored-two-dwellings")!;
    expect(meshes.length).toBe(Object.keys(expected.instances!).length);
    const scene = root.listScenes()[0];
    const basis = scene.listChildren()[0];
    const rotation = basis.getRotation();
    [-Math.SQRT1_2, 0, 0, Math.SQRT1_2].forEach((value, axis) => close(rotation[axis], value));
    const children = basis.listChildren();
    expect(children.length).toBe(assembly.instances.length);
    const bounds = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
    let triangles = 0;
    for (const instance of assembly.instances) {
      const node = children.find((child) => child.getName() === instance.id);
      expect(node).toBeDefined();
      const mesh = meshes.find((candidate) => candidate.getName() === instance.component);
      expect(mesh).toBeDefined();
      expect(node!.getMesh()).toBe(mesh!);
      node!.getTranslation().forEach((value, axis) => close(value, instance.translation[axis]));
      const expectedRotation = instance.quarterTurn ? [0, 0, Math.SQRT1_2, Math.SQRT1_2] : [0, 0, 0, 1];
      node!.getRotation().forEach((value, axis) => close(value, expectedRotation[axis]));
      const primitive = mesh!.listPrimitives()[0];
      const position = primitive.getAttribute("POSITION")!;
      const indices = primitive.getIndices()!;
      expect(indices.getCount() % 3).toBe(0);
      triangles += indices.getCount() / 3;
      const point = [0, 0, 0];
      for (let i = 0; i < position.getCount(); i++) {
        position.getElement(i, point);
        const rotated = instance.quarterTurn ? [-point[1], point[0], point[2]] : point;
        for (let axis = 0; axis < 3; axis++) {
          const value = rotated[axis] + instance.translation[axis];
          expect(Number.isFinite(value)).toBe(true);
          bounds[axis] = Math.min(bounds[axis], value);
          bounds[axis + 3] = Math.max(bounds[axis + 3], value);
        }
      }
    }
    expect(nodes.filter((node) => node.getMesh()).length).toBe(assembly.instances.length);
    for (const [id, count] of Object.entries(expected.instances!)) {
      const mesh = meshes.find((candidate) => candidate.getName() === id)!;
      expect(children.filter((node) => node.getMesh() === mesh).length).toBe(count);
      const vector = vectors.find((candidate) => candidate.id === id)!;
      const position = mesh.listPrimitives()[0].getAttribute("POSITION")!;
      const min = [0, 0, 0];
      const max = [0, 0, 0];
      position.getMin(min);
      position.getMax(max);
      [...min, ...max].forEach((value, axis) => close(value, vector.bounds[axis]));
    }
    expect(triangles).toBe(expected.triangles!);
    bounds.forEach((value, axis) => close(value, expected.bounds[axis]));
  });
});
