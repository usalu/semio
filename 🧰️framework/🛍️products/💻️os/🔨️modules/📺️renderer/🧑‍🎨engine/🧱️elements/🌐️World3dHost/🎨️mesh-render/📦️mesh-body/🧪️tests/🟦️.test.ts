import { describe, expect, it } from "vitest";
import fixture from "./🔣️.json";
import { decodeWorldMeshData, sameWorldMeshGeometry } from "../🟦️.ts";

const { encoded, decoded, ...body } = fixture;

describe("mesh geometry identity", () => {
  it("keeps shared geometry through a material edit", () => expect(sameWorldMeshGeometry(body, { ...body, materials: { red: { color: "red" } } })).toBe(true));
  it("does not reuse geometry after changing positions or component identities", () => {
    expect(sameWorldMeshGeometry(body, { ...body, positions: [...body.positions] })).toBe(false);
    expect(sameWorldMeshGeometry(body, { ...body, vertexIds: [1, 2, 3] })).toBe(false);
  });
  it("decodes little endian binary buffers and retains the decoded body", () => {
    const result = decodeWorldMeshData(encoded as never);
    expect([...result.positions]).toEqual(decoded.positions);
    expect([...result.indices]).toEqual(decoded.indices);
    expect(decodeWorldMeshData(encoded as never)).toBe(result);
  });
});
