/** 🧪️ Shared schedule cases, with tile membership checked against a d3-quadtree search. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { quadtree } from "d3-quadtree";
import { TileSchedule, type Tile, type TileItem } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import rows from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/🧩️tiles/🔣️.json";

const run = (schedule: TileSchedule, items: TileItem[], budget: number): Tile[] => {
  const tiles: Tile[] = [];
  for (let step = schedule.step(items, budget); step.kind !== "done"; step = schedule.step(items, budget)) if (step.kind === "tile") tiles.push(step.tile);
  return tiles;
};

const validate = new Ajv({ strict: false }).compile(schema);
for (const row of rows) test(`tiles: ${row.name}`, () => {
  expect(validate(row)).toBe(true);
  const viewport = row.viewport as [number, number, number, number];
  const previous = new Map(run(new TileSchedule(row.size, viewport), row.previous as TileItem[], row.budget).map(tile => [`${tile.at[0]}:${tile.at[1]}`, { at: tile.at, key: tile.key }]));
  const schedule = new TileSchedule(row.size, viewport, previous);
  const tiles = run(schedule, row.items as TileItem[], row.budget).map(({ at, members, visible, reused }) => ({ at, members, visible, reused }));
  expect(tiles).toEqual(row.tiles as never);
  expect(schedule.dropped()).toEqual(row.dropped as never);
});

test("tile membership of 2,000 points agrees with d3-quadtree", () => {
  let seed = 7;
  const random = (limit: number) => (seed = (seed * 48271) % 2147483647) % limit;
  const points = Array.from({ length: 2000 }, () => [random(5000), random(5000)] as [number, number]);
  const items = points.map(([x, y], key) => ({ bounds: [x, y, x, y] as const, key }));
  const tree = quadtree<number>().x(index => points[index]![0]).y(index => points[index]![1]).addAll(points.map((_, index) => index));
  for (const tile of run(new TileSchedule(500, [0, 0, 1000, 1000]), items, 100)) {
    const [x0, y0] = [tile.at[0] * 500, tile.at[1] * 500], inside: number[] = [];
    tree.visit(node => {
      if (!("length" in node)) for (let leaf: typeof node | undefined = node; leaf; leaf = leaf.next) {
        const [x, y] = points[leaf.data]!;
        if (x >= x0 && x < x0 + 500 && y >= y0 && y < y0 + 500) inside.push(leaf.data);
      }
    });
    expect(tile.members).toEqual(inside.sort((a, b) => a - b));
  }
});
