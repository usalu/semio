/** 🧱️ Oracle for the retained instance buffer writes of the wgpu renderer: three.js merges the same per-record update ranges when it uploads a buffer attribute. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { BufferAttribute } from "three";
import { WebGLAttributes } from "three/src/renderers/webgl/WebGLAttributes.js";
import { describe, expect, it } from "vitest";

const model = resolve(import.meta.dirname, "../../../../♾️infinite/🌍️world/🗃️model");
const law = JSON.parse(readFileSync(resolve(model, "🧪️tests/🧫️fixtures/🧱️instance-runs.json"), "utf8")) as { cases: { id: string; changed: number[]; count: number; runs: [number, number][] }[] };

function threeWrites(changed: number[], count: number): [number, number][] {
  const writes: [number, number][] = [];
  const gl = { createBuffer: () => ({}), bindBuffer: () => {}, bufferData: () => {}, bufferSubData: (_target: number, _offset: number, _array: unknown, start: number, length: number) => writes.push([start, start + length]), FLOAT: 0 };
  const attributes = (WebGLAttributes as unknown as (context: unknown) => { update(attribute: BufferAttribute, type: number): void })(gl);
  const attribute = new BufferAttribute(new Float32Array(count), 1);
  attributes.update(attribute, 0);
  const inside = changed.filter((index) => index < count);
  if (inside.length === 0) return writes;
  for (const index of inside) attribute.addUpdateRange(index, 1);
  attribute.needsUpdate = true;
  attributes.update(attribute, 0);
  return writes;
}

describe("retained instance buffer writes", () => {
  it("match the three.js update range merge", () => {
    for (const row of law.cases) expect(threeWrites(row.changed, row.count), row.id).toEqual(row.runs);
  });
});
