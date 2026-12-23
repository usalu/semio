/** 🖱️ The marquee, arrow-step and hand-collapse vectors, checked against an independent reference model. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

type Cell = [number, number];
type Pin = [number, number, number];

const fixture = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/🖱️hand-selection/🔣️.json"), "utf8"));
const { width, height } = fixture.output as { width: number; height: number };
const everyCell: Cell[] = Array.from({ length: width * height }, (_, index) => [index % width, Math.floor(index / width)]);
const inside = (corner: Cell, other: Cell): Cell[] =>
  everyCell.filter(([x, y]) => x >= Math.min(corner[0], other[0]) && x <= Math.max(corner[0], other[0]) && y >= Math.min(corner[1], other[1]) && y <= Math.max(corner[1], other[1]));
const rowMajor = (a: number[], b: number[]) => a[1]! - b[1]! || a[0]! - b[0]! || (a[2] ?? 0) - (b[2] ?? 0);

for (const row of fixture.marquee) {
  test("marquee: " + row.id, () => {
    const release = row.release as Cell;
    const press = release.map((value, axis) => Math.floor(value + row.pressDelta[axis] / row.zoom)) as Cell;
    expect(inside(press, release.map(Math.floor) as Cell)).toEqual(row.cells);
    expect(row.shift ? (row.toggle ? "invertive" : "additive") : row.toggle ? "subtractive" : "replace").toBe(row.merge);
  });
}

for (const row of fixture.step) {
  test("step: " + row.id, () => {
    const selected = row.selected as Cell[];
    const anchor = (row.anchor ?? selected[0]) as Cell | undefined;
    if (!anchor) return expect(row.cells).toEqual([[0, 0]]);
    const farthest = (axis: number) => selected.reduce((held, cell) => (Math.abs(cell[axis]! - anchor[axis]!) > Math.abs(held - anchor[axis]!) ? cell[axis]! : held), anchor[axis]!);
    const from: Cell = row.extend ? [farthest(0), farthest(1)] : anchor;
    const to: Cell = [Math.min(width - 1, Math.max(0, from[0] + row.delta[0])), Math.min(height - 1, Math.max(0, from[1] + row.delta[1]))];
    expect((row.extend ? inside(anchor, to) : [to]).sort(rowMajor)).toEqual([...row.cells].sort(rowMajor));
  });
}

for (const row of fixture.hand) {
  test("hand: " + row.id, () => {
    const pins = new Map<string, Pin>((row.pinned as Pin[]).map((pin) => [`${pin[0]}:${pin[1]}`, pin]));
    const allowed = new Map<string, number[]>();
    for (const [x, y, color] of row.restricted as Pin[]) allowed.set(`${x}:${y}`, [...(allowed.get(`${x}:${y}`) ?? []), color]);
    const cells = (row.cells ?? everyCell) as Cell[];
    const wanted = ([x, y]: Cell): number | null => (row.op === "keep" ? (row.shown[y * width + x] as number | null) : (row.color as number));
    const refused = row.op === "pin" || row.op === "keep" ? cells.filter((cell) => wanted(cell) !== null && allowed.has(`${cell[0]}:${cell[1]}`) && !allowed.get(`${cell[0]}:${cell[1]}`)!.includes(wanted(cell)!)).length : 0;
    expect(refused).toBe(row.refused ?? 0);
    for (const [x, y] of refused ? [] : cells) {
      const key = `${x}:${y}`;
      if (row.op === "keep" || row.op === "pin") {
        const color = wanted([x, y]);
        if (color !== null) pins.set(key, [x, y, color]);
      } else {
        const colors = row.op === "restrict" ? [...new Set(row.colors as number[])] : [];
        if (!colors.length || !colors.includes(pins.get(key)?.[2] ?? -1)) pins.delete(key);
        colors.length ? allowed.set(key, colors) : allowed.delete(key);
      }
    }
    const restricted = [...allowed].flatMap(([key, colors]) => colors.map((color) => [...key.split(":").map(Number), color] as number[]));
    expect([...pins.values()].sort(rowMajor)).toEqual(row.after.pinned);
    expect(restricted.sort(rowMajor)).toEqual(row.after.restricted);
  });
}
