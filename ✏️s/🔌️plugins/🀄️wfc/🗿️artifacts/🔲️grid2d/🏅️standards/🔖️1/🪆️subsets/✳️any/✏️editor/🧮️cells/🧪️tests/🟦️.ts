/** 🧪️ The TypeScript half of the cell and hand fixtures: an independent record builder on Node's `Buffer`, modular neighbour arithmetic and set algebra must reproduce what Rust committed. */

import { describe, expect, it } from "bun:test";
import { Buffer } from "node:buffer";
import Ajv from "ajv";
import cellFixtures from "./🧫️fixtures/🎞️cells.json";
import tickRecords from "./🧫️fixtures/🎞️ticks.json";
import restrictFixtures from "../../✋️hand/🧪️tests/🧫️fixtures/🎞️restrict.json";
import tickSchema from "../../🎭️modes/✏️edit/🛠️tools/🪣fill/🧬️schema/🔣️.json";
import tickFixture from "../../🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🧫️fixtures/🎞️partial-tick.json";

/** 🔐️ Narrowed cells only: little-endian u16 index, then a little-endian candidate mask. */
function maskRecords(tiles: number, cells: { index: number; tiles: number[] }[]): string {
  const width = Math.ceil(tiles / 8);
  const narrowed = cells.filter((cell) => tiles < 2 || cell.tiles.length < tiles);
  const bytes = Buffer.alloc(narrowed.length * (width + 2));
  narrowed.forEach((cell, record) => {
    const at = record * (width + 2);
    bytes.writeUInt16LE(cell.index, at);
    for (const tile of cell.tiles) bytes[at + 2 + (tile >> 3)]! |= 1 << (tile & 7);
  });
  return bytes.toString("base64");
}

describe("grid2d cell fixtures", () => {
  it("keeps tick records that equal an independent replay", () => {
    const narrowed = new Map<number, number[]>();
    for (const step of tickRecords.steps) {
      const before = JSON.stringify(narrowed.get(step.cell));
      if (step.tiles.length < tickRecords.tiles) narrowed.set(step.cell, step.tiles);
      else narrowed.delete(step.cell);
      expect(JSON.stringify(narrowed.get(step.cell)) !== before).toBe(step.changed);
      expect([...narrowed.values()].filter((tiles) => tiles.length === 1).length).toBe(step.decided);
      expect(narrowed.size).toBe(step.recorded);
    }
  });

  it("builds the committed domain records", () => {
    for (const fixture of cellFixtures.domains) expect(maskRecords(fixture.tiles, fixture.cells), fixture.id).toBe(fixture.records);
  });

  it("wraps neighbours only on periodic axes", () => {
    const offsets = { LEFT: [-1, 0], RIGHT: [1, 0], TOP: [0, -1], BOTTOM: [0, 1] } as const;
    for (const fixture of cellFixtures.neighbours) {
      for (const [direction, [dx, dy]] of Object.entries(offsets)) {
        const step = (value: number, extent: number, periodic: boolean): number | null => (periodic ? (value + extent) % extent : value >= 0 && value < extent ? value : null);
        const x = step(fixture.cell[0]! + dx, fixture.width, fixture.periodicX);
        const y = step(fixture.cell[1]! + dy, fixture.height, fixture.periodicY);
        expect(x === null || y === null ? null : [x, y], `${fixture.id} ${direction}`).toEqual(fixture.expected[direction as keyof typeof offsets]);
      }
    }
  });

  it("takes every cell a marquee touches", () => {
    for (const fixture of cellFixtures.rects) {
      const touched: number[][] = [];
      for (let y = 0; y < fixture.height; y += 1) {
        for (let x = 0; x < fixture.width; x += 1) {
          const overlaps = (cell: number, size: number, a: number, b: number): boolean => Math.min(a, b) < (cell + 1) * size && Math.max(a, b) >= cell * size;
          if (overlaps(x, fixture.cellWidth, fixture.from[0]!, fixture.to[0]!) && overlaps(y, fixture.cellHeight, fixture.from[1]!, fixture.to[1]!)) touched.push([x, y]);
        }
      }
      expect(touched, fixture.id).toEqual(fixture.expected);
    }
  });
});

describe("grid2d restrict fixtures", () => {
  it("toggles candidates as sets", () => {
    for (const fixture of restrictFixtures.cases) {
      const masked = new Set<number>(fixture.masked);
      const pinned = new Map(fixture.pinned.map((cell) => [cell.x, cell.tileId] as const));
      const restricted = new Map(fixture.restricted.map((cell) => [cell.x, cell.tileIds] as const));
      const allowed = (x: number): Set<string> => new Set(pinned.has(x) ? [pinned.get(x)!] : (restricted.get(x) ?? restrictFixtures.tiles));
      const targets = fixture.cells.filter((x) => !masked.has(x)).sort((a, b) => a - b);
      const remove = targets.every((x) => allowed(x).has(fixture.tile));
      let refused = false;
      const changed = targets.flatMap((x) => {
        const next = allowed(x);
        if (remove) next.delete(fixture.tile);
        else next.add(fixture.tile);
        refused ||= next.size === 0;
        const ordered = restrictFixtures.tiles.filter((tile) => next.has(tile));
        const list = ordered.length === restrictFixtures.tiles.length ? [] : ordered;
        const unchanged = !pinned.has(x) && JSON.stringify(restricted.get(x) ?? []) === JSON.stringify(list);
        return unchanged ? [] : [{ x, y: 0, ...(list.length === 0 ? {} : { allowed: list }) }];
      });
      if ("refusal" in fixture) expect(refused, fixture.id).toBe(true);
      else expect(changed, fixture.id).toEqual((fixture as { expected: unknown[] }).expected as typeof changed);
    }
  });
});

describe("grid2d pin fixtures", () => {
  it("keeps the restriction and refuses an excluded tile", () => {
    for (const fixture of restrictFixtures.pins) {
      const masked = new Set<number>(fixture.masked);
      const restricted = new Map(fixture.restricted.map((cell) => [cell.x, cell.tileIds] as const));
      const targets = fixture.cells.filter((x) => !masked.has(x)).sort((a, b) => a - b);
      if ("refusal" in fixture) expect(targets.filter((x) => !(restricted.get(x)?.includes(fixture.tile) ?? true)).length, fixture.id).toBe((fixture as { excluded: number }).excluded);
      else expect(targets.map((x) => ({ x, y: 0, pinned: fixture.tile, ...(restricted.has(x) ? { allowed: restricted.get(x) } : {}) })), fixture.id).toEqual((fixture as { expected: unknown[] }).expected as { x: number; y: number; pinned: string }[]);
    }
  });
});

describe("grid2d fill tick fixture", () => {
  it("validates against its schema and carries the records Buffer builds", () => {
    const validate = new Ajv({ strict: false }).compile(tickSchema);
    expect(validate(tickFixture), JSON.stringify(validate.errors)).toBe(true);
    expect(tickFixture.cells).toBe(maskRecords(tickFixture.tiles.length, [{ index: 0, tiles: [0] }, { index: 2, tiles: [1] }]));
  });
});
