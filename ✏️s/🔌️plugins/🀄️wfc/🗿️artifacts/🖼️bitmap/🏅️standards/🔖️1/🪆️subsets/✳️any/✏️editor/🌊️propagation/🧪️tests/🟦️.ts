/** 🌊️ The candidate colours, shares and blends of propagated pixels, checked against an independent overlapping-model solver. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const fixture = JSON.parse(readFileSync(resolve(import.meta.dir, "../../../🧪️tests/🧫️fixtures/🌊️candidates/🔣️.json"), "utf8"));
const { sample, palette, patternSize: n, output } = fixture;
const offsets = Array.from({ length: n * n }, (_, index) => [index % n, Math.floor(index / n)] as const);
const learned = new Map<string, number>();
for (let y = 0; y < sample.height; y++) {
  for (let x = 0; x < sample.width; x++) {
    const window = offsets.map(([dx, dy]) => sample.indices[((y + dy) % sample.height) * sample.width + ((x + dx) % sample.width)]).join(",");
    learned.set(window, (learned.get(window) ?? 0) + 1);
  }
}
const patterns = [...learned].map(([key, weight]) => ({ tiles: key.split(",").map(Number), weight }));
const fits = (a: number[], b: number[], dx: number, dy: number) => offsets.every(([x, y]) => x - dx < 0 || x - dx >= n || y - dy < 0 || y - dy >= n || a[y * n + x] === b[(y - dy) * n + (x - dx)]);

for (const row of fixture.cases) {
  test("candidates: " + row.id, () => {
    const { width, height } = output;
    const domains = Array.from({ length: width * height }, (_, cell) => {
      const x = cell % width;
      const y = Math.floor(cell / width);
      const pins = (row.pinned as number[][]).filter(([px, py]) => px === x && py === y).map((pin) => pin[2]);
      const allowed = (row.restricted as number[][]).filter(([px, py]) => px === x && py === y).map((entry) => entry[2]);
      const shown = row.assigned?.[cell] ?? null;
      return patterns.filter(({ tiles }) => pins.every((color) => tiles[0] === color) && (!allowed.length || allowed.includes(tiles[0])) && (shown === null || tiles[0] === shown));
    });
    for (let changed = true; changed; ) {
      changed = false;
      domains.forEach((domain, cell) => {
        const x = cell % width;
        const y = Math.floor(cell / width);
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
          if (x + dx < 0 || x + dx >= width || y + dy < 0 || y + dy >= height) continue;
          const kept = domains[cell]!.filter((pattern) => domains[(y + dy) * width + x + dx]!.some((other) => fits(pattern.tiles, other.tiles, dx, dy)));
          if (kept.length !== domains[cell]!.length) {
            domains[cell] = kept;
            changed = true;
          }
        }
      });
    }
    expect(domains.some((domain) => domain.length === 0)).toBe(row.contradiction);
    if (row.contradiction) return;
    domains.forEach((domain, cell) => {
      const total = domain.reduce((sum, pattern) => sum + pattern.weight, 0);
      const colors = [...new Set(domain.map((pattern) => pattern.tiles[0]!))].sort((a, b) => a - b);
      const shares = colors.map((color) => {
        const given = domain.filter((pattern) => pattern.tiles[0] === color);
        return [color, given.reduce((sum, pattern) => sum + pattern.weight, 0) / total, given.length] as const;
      });
      const expected = row.pixels[cell];
      expect(shares.map(([color, , count]) => [color, count])).toEqual(expected.colors.map((entry: number[]) => [entry[0], entry[2]]));
      shares.forEach(([, share], index) => expect(share).toBeCloseTo(expected.colors[index][1], 6));
      expect([0, 1, 2, 3].map((channel) => Math.floor(shares.reduce((sum, [color, share]) => sum + palette[color][channel] * share, 0) + 0.5))).toEqual(expected.blend);
    });
  });
}
