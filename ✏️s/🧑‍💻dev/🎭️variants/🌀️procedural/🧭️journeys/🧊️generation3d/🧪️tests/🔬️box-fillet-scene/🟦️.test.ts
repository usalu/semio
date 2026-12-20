import { expect, test } from "bun:test";
import { BufferAttribute, Box3, Vector3 } from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import fixture from "./🔣️.json";
import example from "../../../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📐️box-fillet-preview/🧪️tests/🧫️fixtures/🧩️example/🔣️.json";
import { assertBoxFilletScene, verifyBoxFilletScene } from "./🟦️.ts";
import type { MatrixPageV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🟦️.ts";

test("box fillet scene requires a linked solid with valid bounded triangles", () => {
  const geometry = new RoundedBoxGeometry(2, 2, 2, 4, 0.15).translate(1, 1, 1);
  const points = geometry.getAttribute("position") as BufferAttribute;
  const positions = Array.from(points.array);
  const indices = geometry.index ? Array.from(geometry.index.array) : Array.from({ length: points.count }, (_, i) => i);
  const box = new Box3().setFromBufferAttribute(points);
  expect(fixture.minTriangles).toBe(example.delivery.minTriangles);
  expect(fixture.min).toEqual(example.delivery.boundingBoxMin);
  expect(fixture.max).toEqual(example.delivery.boundingBoxMax);
  expect(box.min.distanceTo(new Vector3(...fixture.min as [number, number, number]))).toBeLessThan(fixture.tolerance);
  expect(box.max.distanceTo(new Vector3(...fixture.max as [number, number, number]))).toBeLessThan(fixture.tolerance);
  const scene = { meshes: [{ id: fixture.mesh, role: "solid", data: { positions, indices } }], instances: [{ id: fixture.instance, meshId: fixture.mesh }] };
  expect(() => assertBoxFilletScene(scene)).not.toThrow();
  for (const kind of fixture.negative) {
    const value = structuredClone(scene);
    if (kind === "empty") value.meshes[0]!.data.indices = [];
    if (kind === "unreferenced") value.instances[0]!.meshId = "missing";
    if (kind === "wrong-instance") value.instances[0]!.id = "box@solid#0";
    if (kind === "wrong-role") value.meshes[0]!.role = "wire";
    if (kind === "wrong-bounds") value.meshes[0]!.data.positions = positions.map(v => v + 3);
    if (kind === "invalid-index") value.meshes[0]!.data.indices[0] = points.count;
    expect(() => assertBoxFilletScene(value), kind).toThrow();
  }
  geometry.dispose();
});

test("the page probe requires a visible host and honors cancellation", async () => {
  let expression = "";
  const page = { probe: async (source: string) => { expression = source; return []; } } as unknown as MatrixPageV1;
  await expect(verifyBoxFilletScene(page, new AbortController().signal)).rejects.toThrow("no mounted world host");
  expect(expression).toContain("getClientRects");
  expect(expression).toContain("data-instances-json");
  const aborted = new AbortController();
  aborted.abort();
  await expect(verifyBoxFilletScene(page, aborted.signal)).rejects.toThrow();
});
