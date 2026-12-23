/** 🧪️ Independent oracle of the failure cases: exhaustive enumeration decides satisfiability without any propagation or search. */
import { describe, expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🧯️failure-cases.json";

type Case = (typeof fixture.cases)[number];

/** 🧱️ The unmasked cells of a case and its directed neighbour pairs, x wrapping and y open. */
function problem(entry: Case): { cells: string[]; arcs: { from: number; to: number; unlike: boolean }[] } {
  const cells: string[] = [];
  for (let y = 0; y < entry.height; y++) for (let x = 0; x < entry.width; x++) if (!entry.masked.some(([mx, my]) => mx === x && my === y)) cells.push(`${x}:${y}`);
  const arcs = cells.flatMap((key, from) => {
    const [x, y] = key.split(":").map(Number) as [number, number];
    return [{ to: cells.indexOf(`${(x + 1) % entry.width}:${y}`), unlike: true }, { to: cells.indexOf(`${x}:${y + 1}`), unlike: false }].filter((arc) => arc.to >= 0).map((arc) => ({ from, ...arc }));
  });
  return { cells, arcs };
}

/** 🔢️ Every assignment of the tiles to the cells that keeps every neighbour pair allowed. */
function solutions(entry: Case): string[][] {
  const { cells, arcs } = problem(entry);
  const all = Array.from({ length: fixture.tiles.length ** cells.length }, (_, code) => cells.map((_, cell) => fixture.tiles[Math.floor(code / fixture.tiles.length ** cell) % fixture.tiles.length]!));
  return all.filter((assignment) => arcs.every((arc) => !arc.unlike || assignment[arc.from] !== assignment[arc.to]));
}

describe("grid3d solve failure cases", () => {
  for (const entry of fixture.cases) {
    test(entry.id, () => {
      expect(solutions(entry).length > 0).toBe(entry.satisfiable);
      expect(entry.failure === null).toBe(entry.satisfiable);
      const { arcs } = problem(entry);
      for (const arc of arcs) for (const tile of fixture.tiles) expect(fixture.tiles.some((other) => !arc.unlike || other !== tile)).toBe(true);
    });
  }
});
