/** 🌳️ The box tree answers as a walk over every box does, over seeded random boxes. */
import { describe, expect, it } from "vitest";
import { buildWorldBoxTree, queryWorldBoxTreeRay, queryWorldBoxTreeSmall } from "../../🧱️instance-layers/🌳️box-tree/🟦️.ts";

let seed = 7;
const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
const boxes: number[] = [];
for (let item = 0; item < 2000; item += 1) {
  const low = [random() * 200 - 100, random() * 200 - 100, random() * 20 - 10], edge = random() ** 3 * 8;
  boxes.push(low[0]!, low[1]!, low[2]!, low[0]! + (item % 97 === 0 ? -1 : edge), low[1]! + edge * random(), low[2]! + edge * random());
}
const items = Array.from({ length: 2000 }, (_, item) => item);
const real = items.filter((item) => boxes[item * 6 + 3]! >= boxes[item * 6]!);
const tree = buildWorldBoxTree(boxes, items);
const sorted = (found: number[]) => found.sort((a, b) => a - b);

describe("box tree", () => {
  it("finds what a ray passes through", () => {
    for (let round = 0; round < 40; round += 1) {
      const origin = [random() * 300 - 150, random() * 300 - 150, 60], direction = round === 0 ? [0, 0, -1] : [random() - 0.5, random() - 0.5, -random()];
      const found: number[] = [];
      queryWorldBoxTreeRay(tree, boxes, origin, direction, (item) => found.push(item));
      const alone = real.filter((item) => {
        let hit = false;
        queryWorldBoxTreeRay(buildWorldBoxTree(boxes, [item]), boxes, origin, direction, () => (hit = true));
        return hit;
      });
      expect(sorted(found)).toEqual(alone);
    }
  });

  it("finds what is too small to see", () => {
    const found: number[] = [];
    queryWorldBoxTreeSmall(tree, boxes, () => [8, 8], 1.5, (item) => found.push(item));
    expect(sorted(found)).toEqual(real.filter((item) => Math.max(...[0, 1, 2].map((axis) => boxes[item * 6 + axis + 3]! - boxes[item * 6 + axis]!)) * 8 < 1.5));
    expect(buildWorldBoxTree(boxes, [0])).toBeNull();
  });
});
