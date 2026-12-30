import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { decodeWorldMeshData, sameWorldMeshGeometry } from "../🟦️.ts";
import { buildMeshVisuals, disposeMeshVisuals } from "../../🔺️mesh-geometry-and-appearance/🟦️.ts";

const { encoded, decoded, ...body } = fixture;

describe("mesh geometry identity", () => {
  it("keeps shared geometry through a material edit", () => expect(sameWorldMeshGeometry(body, { ...body, materials: { red: { color: "red" } } })).toBe(true));
  it("does not reuse geometry after changing positions or component identities", () => {
    expect(sameWorldMeshGeometry(body, { ...body, positions: [...body.positions] })).toBe(false);
    expect(sameWorldMeshGeometry(body, { ...body, vertexIds: [1, 2, 3] })).toBe(false);
  });
  it("compares decoded typed buffers by value while tracking skin and edge identities", () => {
    const typed = { ...body, positions: Float32Array.from(body.positions), joints: Uint32Array.from([0, 1, 0, 0]), weights: Float32Array.from([0.75, 0.25, 0, 0]), edgeVertexIds: [1, 2] };
    expect(sameWorldMeshGeometry(typed, { ...typed, positions: typed.positions.slice() })).toBe(true);
    expect(sameWorldMeshGeometry(typed, { ...typed, joints: Uint32Array.from([0, 2, 0, 0]) })).toBe(false);
    expect(sameWorldMeshGeometry(typed, { ...typed, edgeVertexIds: [1, 3] })).toBe(false);
  });
  it("reuses actual visuals for material-only edits and replaces changed edge ownership", () => {
    const data = { ...body, edgePositions: [0, 0, 0, 1, 0, 0], edgeVertexIds: [1, 2] };
    const first = buildMeshVisuals({ id: "mesh", data });
    const second = buildMeshVisuals({ id: "mesh", data: { ...data, materials: { red: { color: "red" } } } }, undefined, first);
    expect(second.geometry).toBe(first.geometry);
    expect(second.edge).toBe(first.edge);
    const third = buildMeshVisuals({ id: "mesh", data: { ...data, edgeVertexIds: [1, 3] } }, undefined, second);
    expect(third.edge).not.toBe(second.edge);
    disposeMeshVisuals(first); disposeMeshVisuals(second); disposeMeshVisuals(third);
  });
  it("decodes little endian binary buffers and retains the decoded body", () => {
    const result = decodeWorldMeshData(encoded as never);
    expect([...result.positions]).toEqual(decoded.positions);
    expect([...result.indices]).toEqual(decoded.indices);
    expect(decodeWorldMeshData(encoded as never)).toBe(result);
  });
});
