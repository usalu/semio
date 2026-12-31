import { presentComponentSample } from "../../../../🧪️tests/🧩️component/present-component-sample.ts";
/** 🧪️ Incremental component geometry against Three.js's complete normal oracle. */
import { expect, test } from "bun:test";
import { BufferGeometry, Float32BufferAttribute, Group, Mesh, Vector3 } from "three";
import { LineSegmentsGeometry } from "three/addons/lines/LineSegmentsGeometry.js";
import { bindWorldComponentVertices, createWorldComponentPreview } from "../../🟦️.ts";
import indexedNormals from "./indexed-normals.json";

test("indexed normal adjacency and conservative bounds survive repeated updates and reset", () => {
  const c = indexedNormals;
  const mesh = new BufferGeometry();
  mesh.setAttribute("position", new Float32BufferAttribute(c.positions, 3));
  mesh.setIndex(c.indices);
  mesh.computeVertexNormals();
  for (const index of [4, 5, 6]) mesh.getAttribute("normal").setXYZ(index, ...c.authoredNormal as [number, number, number]);
  const originalNormals = [...mesh.getAttribute("normal").array];
  bindWorldComponentVertices(mesh, Array.from({ length: c.positions.length / 3 }, (_, i) => i));
  const node = new Mesh(mesh), root = new Group().add(node), preview = createWorldComponentPreview([c.selected]);
  const expected = mesh.clone();
  for (const dz of [1, -2, 0.3]) {
    presentComponentSample(preview, root, { kind: "translate", dx: 0, dy: 0, dz }, [0, 0, 0]);
    expected.getAttribute("position").setXYZ(c.selected, 0, 0, dz);
    expected.computeVertexNormals();
    const actual = node.geometry.getAttribute("normal"), oracle = expected.getAttribute("normal");
    for (const index of [0, 1, 2]) expect(new Vector3().fromBufferAttribute(actual, index).distanceTo(new Vector3().fromBufferAttribute(oracle, index))).toBeLessThan(1e-6);
    for (const index of [3, 4, 5, 6]) expect(new Vector3().fromBufferAttribute(actual, index).toArray()).toEqual(originalNormals.slice(index * 3, index * 3 + 3));
    const box = node.geometry.boundingBox, sphere = node.geometry.boundingSphere;
    expect(box).not.toBeNull(); expect(sphere).not.toBeNull();
    for (let index = 0; index < node.geometry.getAttribute("position").count; index++) {
      const point = new Vector3().fromBufferAttribute(node.geometry.getAttribute("position"), index);
      expect(box!.containsPoint(point)).toBe(true); expect(sphere!.containsPoint(point)).toBe(true);
    }
  }
  presentComponentSample(preview, root, null, [0, 0, 0]);
  expect([...node.geometry.getAttribute("normal").array]).toEqual(originalNormals);
  preview.dispose(); expected.dispose();
});

test("narrow and wide edge preview bounds contain each stored endpoint", () => {
  const points = [0, 0, 0, 1, 0, 0, 3, 0, 0, 4, 0, 0];
  const source = new BufferGeometry(); source.setAttribute("position", new Float32BufferAttribute(points, 3));
  bindWorldComponentVertices(source, [0, 1, 2, 3]);
  const narrow = new Mesh(source), wide = new Mesh(new LineSegmentsGeometry().setPositions(points));
  wide.userData.worldComponentLineSource = source;
  const root = new Group().add(narrow, wide), preview = createWorldComponentPreview([1]);
  presentComponentSample(preview, root, { kind: "translate", dx: 0.2, dy: 1, dz: -0.5 }, [0, 0, 0]);
  for (const node of [narrow, wide]) {
    const geometry = node.geometry;
    expect(geometry.boundingBox).not.toBeNull(); expect(geometry.boundingSphere).not.toBeNull();
    for (let i = 0; i < 4; i++) {
      const attribute = node === wide ? geometry.getAttribute(i % 2 ? "instanceEnd" : "instanceStart") : geometry.getAttribute("position");
      const point = new Vector3().fromBufferAttribute(attribute, node === wide ? Math.floor(i / 2) : i);
      expect(geometry.boundingBox!.containsPoint(point)).toBe(true); expect(geometry.boundingSphere!.containsPoint(point)).toBe(true);
    }
  }
  preview.dispose();
});
