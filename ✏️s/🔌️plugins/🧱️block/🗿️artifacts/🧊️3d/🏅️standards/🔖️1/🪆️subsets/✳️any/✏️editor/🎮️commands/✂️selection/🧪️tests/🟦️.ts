/** 🧮️ Independent oracle of the block selection fixture: Three.js vectors compute what each operation leaves behind. */
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "bun:test";
import { Vector3 } from "three";

type Row = { id: string; position: number[]; direction: number[]; radius: number };
type Case = { vortices?: Row[]; name: string; operation: string; ids: string[]; delta?: number[]; field?: string; value?: string; expected: Row[] };

const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "🔣️selection.json"), "utf8")) as { vortices: Row[]; cases: Case[] };

function apply(rows: Row[], row: Case): Row[] {
  const names = new Set(row.ids.filter((id) => !id.startsWith("surface:")).map((id) => id.slice(id.lastIndexOf(":") + 1)));
  const copy = rows.map(({ id, position, direction, radius }) => ({ id, position: [...position], direction: [...direction], radius }));
  if (row.operation === "delete") return copy.filter((vortex) => !names.has(vortex.id));
  if (row.operation === "duplicate") {
    const added = copy.filter((vortex) => names.has(vortex.id)).map((vortex, index) => {
      const tangent = new Vector3(-vortex.direction[1]!, vortex.direction[0]!, 0);
      if (tangent.lengthSq() < 1e-18) tangent.set(1, 0, 0);
      const step = tangent.normalize().multiplyScalar(2 * vortex.radius);
      const position = new Vector3(...(vortex.position as [number, number, number]));
      for (let turn = 0; turn < copy.length && copy.some((other) => position.equals(new Vector3(...(other.position as [number, number, number])))); turn++) {
        const next = position.clone().add(step);
        if (next.equals(position)) break;
        position.copy(next);
      }
      return { ...vortex, id: `vortex-${copy.length + index}`, position: position.toArray() };
    });
    return [...copy, ...added];
  }
  const value = Number(row.value?.replace(",", "."));
  for (const vortex of copy.filter((candidate) => names.has(candidate.id))) {
    if (row.operation === "translate") vortex.position = vortex.position.map((axis, index) => axis + row.delta![index]!);
    else if (row.field === "flip") vortex.direction = vortex.direction.map((axis) => (axis === 0 ? 0 : -axis));
    else if (!Number.isFinite(value)) continue;
    else if (row.field === "radius") vortex.radius = value;
    else if (row.field === "directionX") vortex.direction = new Vector3(value, vortex.direction[1], vortex.direction[2]).normalize().toArray();
    else vortex.position[["x", "y", "z"].indexOf(row.field!)] = value;
  }
  return copy;
}

describe("block selection operations", () => {
  for (const row of fixture.cases) {
    it(row.name, () => {
      const actual = apply(row.vortices ?? fixture.vortices, row);
      expect(actual.map((vortex) => vortex.id)).toEqual(row.expected.map((vortex) => vortex.id));
      actual.forEach((vortex, index) => {
        const expected = row.expected[index]!;
        [...vortex.position, ...vortex.direction, vortex.radius].forEach((number, axis) => expect(number).toBeCloseTo([...expected.position, ...expected.direction, expected.radius][axis]!, 12));
      });
    });
  }
});
