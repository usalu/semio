import assert from "node:assert/strict";
import { NodeIO } from "@gltf-transform/core";
import { BufferAttribute, BufferGeometry, DoubleSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import fixture from "./surface-hover-scenes.json" with { type: "json" };
import { surfaceHoverScene } from "./surface-hover-scenes.ts";
import { instancePlacer, rayTriangleDistance, raycastSurfaceHit } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/📐️working-plane/🧱️surface/🟦️.ts";

const spec = fixture.scenes[0]!;
const root = (await new NodeIO().readBinary(await surfaceHoverScene(spec))).getRoot();
const primitive = root.listMeshes()[0]!.listPrimitives()[0]!;
const positions = primitive.getAttribute("POSITION")!.getArray()!;
const indices = primitive.getIndices()!.getArray()!;
const instance = { id: "front", meshId: "front", position: [1, 2, 0.5], scale: [1.5, 0.8, 2] } as const;
const meshes = [{ id: "front", data: { positions, indices } }] as unknown as Parameters<typeof raycastSurfaceHit>[2];
const ray = { origin: new Vector3(1.115, 2.329, 10), direction: new Vector3(0, 0, -1) };

const geometry = new BufferGeometry().setAttribute("position", new BufferAttribute(positions, 3)).setIndex(new BufferAttribute(indices, 1));
const reference = new Mesh(geometry, new MeshBasicMaterial({ side: DoubleSide }));
reference.position.fromArray(instance.position);
reference.scale.fromArray(instance.scale);
reference.updateMatrixWorld(true);
const expected = new Raycaster(ray.origin, ray.direction).intersectObject(reference)[0]?.distance;
assert.ok(expected !== undefined);

const place = instancePlacer(instance);
const worldCorner = (at: number) => {
  const offset = indices[at]! * 3;
  return place([positions[offset]!, positions[offset + 1]!, positions[offset + 2]!]);
};
const oldScan = () => {
  let nearest = Infinity;
  for (let at = 0; at < indices.length; at += 3) {
    const distance = rayTriangleDistance(ray.origin, ray.direction, worldCorner(at), worldCorner(at + 1), worldCorner(at + 2));
    if (distance !== null) nearest = Math.min(nearest, distance);
  }
  return nearest;
};
const revisedScan = () => raycastSurfaceHit(ray, [instance], meshes, null)?.distance;
for (const [label, scan] of [["prior-world-transform-per-corner", oldScan], ["current-local-ray", revisedScan]] as const) {
  const samples = [];
  for (let run = 0; run < 3; run++) {
    const start = performance.now();
    const distance = scan();
    samples.push(performance.now() - start);
    assert.ok(distance !== undefined && Math.abs(distance - expected) < 1e-8);
  }
  console.log(JSON.stringify({ label, triangles: indices.length / 3, milliseconds: samples }));
}
reference.material.dispose();
geometry.dispose();
