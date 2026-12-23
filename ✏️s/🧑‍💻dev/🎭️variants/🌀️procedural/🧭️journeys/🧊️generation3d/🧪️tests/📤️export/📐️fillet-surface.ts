import cases from "./📐️stl-cases.json" with { type: "json" };
import fixture from "../../../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📐️box-fillet-preview/🧪️tests/🧫️fixtures/🧩️example/🔣️.json" with { type: "json" };

/** 📐️ Requires a closed triangle soup (nine coordinates per triangle) on the authored rounded box. */
export function assertBoxFilletSurfaceV1(positions: ArrayLike<number>): void {
  const triangles = positions.length / 9;
  if (!Number.isInteger(triangles) || triangles < fixture.delivery.minTriangles || !Array.from(positions).every(Number.isFinite)) throw new Error("Invalid Box Fillet triangles");
  const minimum = [Infinity, Infinity, Infinity], maximum = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < positions.length; i++) {
    minimum[i % 3] = Math.min(minimum[i % 3]!, positions[i]!);
    maximum[i % 3] = Math.max(maximum[i % 3]!, positions[i]!);
  }
  if (![minimum, maximum].every((point, side) => point.every((coordinate, axis) => Math.abs(coordinate - [fixture.delivery.boundingBoxMin, fixture.delivery.boundingBoxMax][side]![axis]!) <= fixture.delivery.boundingBoxTolerance))) throw new Error("Mesh bounds differ from Box Fillet");
  const edges = new Map<string, number>();
  const bounds = [fixture.expect.boundingBoxMin, fixture.expect.boundingBoxMax];
  const key = (point: number[]) => point.map(value => Math.round(value / cases.topologyWeld)).join(",");
  for (let i = 0; i < positions.length; i += 9) {
    const vertices = [0, 3, 6].map(offset => [positions[i + offset]!, positions[i + offset + 1]!, positions[i + offset + 2]!]);
    for (const vertex of vertices) {
      const distance = Math.hypot(...vertex.map((value, axis) => Math.max(bounds[0]![axis]! + cases.radius - value, 0, value - (bounds[1]![axis]! - cases.radius))));
      if (Math.abs(distance - cases.radius) > fixture.expect.boundingBoxTolerance) throw new Error("Mesh vertices differ from Box Fillet surface");
    }
    for (let edge = 0; edge < 3; edge++) {
      const a = key(vertices[edge]!), b = key(vertices[(edge + 1) % 3]!);
      if (a === b) throw new Error("Mesh has a degenerate triangle");
      const pair = a < b ? a + ":" + b : b + ":" + a;
      edges.set(pair, (edges.get(pair) ?? 0) + 1);
    }
  }
  if ([...edges.values()].some(count => count !== 2)) throw new Error("Mesh surface is not closed");
}
