import { expect, test } from "bun:test";
import { Box3, BufferAttribute, Matrix4, Mesh, MeshBasicMaterial, Object3D, SphereGeometry } from "three";
import { Slices } from "../../⏱️slices/🟦️.ts";
import { certifiedEdgeBounds } from "./🟦️.ts";
import unitSphere from "../../../../../../../🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json" with { type: "json" };
import { decodePayload } from "../../../../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import cases from "./sphere.cases.json" with { type: "json" };

test("certified sphere fit encloses an independently tessellated affine sphere", async () => {
  const payload = decodePayload(new TextEncoder().encode(JSON.stringify(unitSphere)));
  expect(payload.sphere).toEqual({ frame: { origin: [0, 0, 0], x: [1, 0, 0], y: [0, 1, 0], z: [0, 0, 1] }, radius: 1 });
  for (const row of cases) {
    const center = row.center as [number, number, number];
    const matrix = new Matrix4().set(...row.matrix as Parameters<Matrix4["set"]>);
    const local = new Matrix4().makeScale(row.radius, row.radius, row.radius).setPosition(...center);
    const world = matrix.clone().multiply(local);
    const source = { source: new Object3D(), payload, matrixWorld: () => world.toArray() };
    const bounds = await certifiedEdgeBounds([source], new Set(), new Slices());
    const geometry = new SphereGeometry(row.radius, 256, 128).translate(...center).applyMatrix4(matrix);
    try {
      const positions = geometry.getAttribute("position");
      expect(positions).toBeInstanceOf(BufferAttribute);
      const oracle = new Box3().setFromBufferAttribute(positions as BufferAttribute);
      for (const [component, axis] of (["x", "y", "z"] as const).entries()) {
        expect(bounds.min[axis], row.name).toBeCloseTo(row.min[component]!, 10);
        expect(bounds.max[axis], row.name).toBeCloseTo(row.max[component]!, 10);
        expect(bounds.min[axis]).toBeLessThanOrEqual(oracle.min[axis] + 1e-6);
        expect(bounds.max[axis]).toBeGreaterThanOrEqual(oracle.max[axis] - 1e-6);
        expect(oracle.min[axis] - bounds.min[axis]).toBeLessThan(0.001);
        expect(bounds.max[axis] - oracle.max[axis]).toBeLessThan(0.001);
      }
    } finally { geometry.dispose(); }
    const hidden = await certifiedEdgeBounds([source], new Set([""]), new Slices());
    expect(hidden.isEmpty()).toBe(true);
    const hiddenParent = new Object3D();
    hiddenParent.visible = false;
    hiddenParent.add(source.source);
    expect((await certifiedEdgeBounds([source], new Set(), new Slices())).isEmpty()).toBe(true);
  }
});


test("filled solid bounds exclude unrelated analytic edges and line-only sources", async () => {
  const payload = decodePayload(new TextEncoder().encode(JSON.stringify(unitSphere)));
  const source = new Mesh(new SphereGeometry(1, 8, 4), new MeshBasicMaterial());
  const detached = { source, payload: { ...payload, edges: [...payload.edges, { id: "outside", curve: { kind: "line" as const, origin: [100, 0, 0] as [number, number, number], direction: [1, 0, 0] as [number, number, number], range: [0, 1] as [number, number] } }] }, matrixWorld: () => new Matrix4().toArray() };
  const bounds = await certifiedEdgeBounds([detached], new Set(), new Slices(), false);
  expect(bounds.min.toArray()).toEqual([-1, -1, -1]);
  expect(bounds.max.toArray()).toEqual([1, 1, 1]);
  expect((await certifiedEdgeBounds([{ ...detached, source: new Object3D() }], new Set(), new Slices(), false)).isEmpty()).toBe(true);
  expect((await certifiedEdgeBounds([detached], new Set([""]), new Slices(), false)).isEmpty()).toBe(true);
  source.visible = false;
  expect((await certifiedEdgeBounds([detached], new Set(), new Slices(), false)).isEmpty()).toBe(true);
  source.visible = true;
  source.material.visible = false;
  expect((await certifiedEdgeBounds([detached], new Set(), new Slices(), false)).isEmpty()).toBe(true);
  const visible = new MeshBasicMaterial(), hidden = new MeshBasicMaterial({ visible: false });
  const grouped = new Mesh(source.geometry, [hidden, visible]);
  grouped.geometry.clearGroups();
  grouped.geometry.addGroup(0, 3, 0);
  expect((await certifiedEdgeBounds([{ ...detached, source: grouped }], new Set(), new Slices(), false)).isEmpty()).toBe(true);
  grouped.geometry.addGroup(3, 3, 1);
  expect((await certifiedEdgeBounds([{ ...detached, source: grouped }], new Set(), new Slices(), false)).isEmpty()).toBe(false);
  visible.dispose(); hidden.dispose(); source.material.dispose(); source.geometry.dispose();
});
