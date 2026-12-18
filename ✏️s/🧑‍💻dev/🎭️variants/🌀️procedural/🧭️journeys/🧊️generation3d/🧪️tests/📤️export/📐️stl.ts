import cases from "./📐️stl-cases.json" with { type: "json" };
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";
import fixture from "../../../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📐️box-fillet-preview/🧪️tests/🧫️fixtures/🧩️example/🔣️.json" with { type: "json" };

/** 📐️ Verifies the downloaded Box Fillet against its authored geometry. */
export function verifyBoxFilletStlV1({ filename, content }: { filename: string; content: Uint8Array }): void {
  if (!filename.toLowerCase().endsWith(".stl") || content.byteLength < 84) throw new Error("Expected a non-empty STL download");
  const bytes = Uint8Array.from(content).buffer;
  let triangles = new DataView(bytes).getUint32(80, true);
  if (bytes.byteLength !== 84 + 50 * triangles) {
    const ascii = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    const facets = ascii.match(/^\s*facet normal /gm) ?? [];
    const vertices = ascii.match(/^\s*vertex /gm) ?? [];
    if (!ascii.startsWith("solid ") || !/^endsolid\b/m.test(ascii) || !facets.length || vertices.length !== facets.length * 3) throw new Error("Invalid STL facet structure");
    triangles = facets.length;
  }
  const geometry = new STLLoader().parse(bytes);
  try {
    const positions = geometry.getAttribute("position");
    if (triangles < fixture.delivery.minTriangles || !positions || positions.count !== triangles * 3 || !positions.array.every(Number.isFinite)) throw new Error("Invalid STL triangles");
    geometry.computeBoundingBox();
    const box = geometry.boundingBox;
    if (!box || ![box.min.toArray(), box.max.toArray()].every((point, side) => point.every((coordinate, axis) => Math.abs(coordinate - [fixture.delivery.boundingBoxMin, fixture.delivery.boundingBoxMax][side][axis]) <= fixture.delivery.boundingBoxTolerance))) throw new Error("STL bounds differ from Box Fillet");
    const edges = new Map<string, number>();
    const bounds = [fixture.expect.boundingBoxMin, fixture.expect.boundingBoxMax];
    const point = (index: number) => [positions.getX(index), positions.getY(index), positions.getZ(index)];
    const key = (point: number[]) => point.map(value => Math.round(value / cases.topologyWeld)).join(",");
    for (let i = 0; i < positions.count; i += 3) {
      const vertices = [point(i), point(i + 1), point(i + 2)];
      for (const vertex of vertices) {
        const distance = Math.hypot(...vertex.map((value, axis) => Math.max(bounds[0][axis] + cases.radius - value, 0, value - (bounds[1][axis] - cases.radius))));
        if (Math.abs(distance - cases.radius) > fixture.expect.boundingBoxTolerance) throw new Error("STL vertices differ from Box Fillet surface");
      }
      for (let edge = 0; edge < 3; edge++) {
        const a = key(vertices[edge]), b = key(vertices[(edge + 1) % 3]);
        if (a === b) throw new Error("STL has a degenerate triangle");
        const pair = a < b ? a + ":" + b : b + ":" + a;
        edges.set(pair, (edges.get(pair) ?? 0) + 1);
      }
    }
    if ([...edges.values()].some(count => count !== 2)) throw new Error("STL surface is not closed");
  } finally {
    geometry.dispose();
  }
}
