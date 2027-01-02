// 🧪️ Independently check the authored closed tetrahedron with three.js.
import { describe, expect, it } from "bun:test";
import { Vector3 } from "three";
import mesh from "../🖼️assets/🔣️mesh.json";
import { childId, id, slot } from "../🟦️.ts";

describe("linked-mesh", () => {
  it("identifies a closed, positively oriented tetrahedron", () => {
    expect([id, slot, childId]).toEqual(["linked-mesh", "containers", "linked-tetrahedron"]);
    const primitive = mesh.meshes[0].primitives[0];
    const points = primitive.positions.map(({ x, y, z }) => new Vector3(x, y, z));
    const edges = new Map<string, number>();
    let volume = 0;
    for (let i = 0; i < primitive.indices.length; i += 3) {
      const [a, b, c] = primitive.indices.slice(i, i + 3);
      volume += points[a].dot(points[b].clone().cross(points[c])) / 6;
      for (const [u, v] of [[a, b], [b, c], [c, a]]) {
        const key = [u, v].sort((x, y) => x - y).join(":");
        edges.set(key, (edges.get(key) ?? 0) + 1);
      }
    }
    expect(points).toHaveLength(4);
    expect([...edges.values()]).toEqual([2, 2, 2, 2, 2, 2]);
    expect(volume).toBeCloseTo(1000 / 6);
  });
});
