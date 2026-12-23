/** ⏱️ Times the TypeScript section cut on 100k triangles: one sphere and 8333 boxes, warm. */
import { cutSection } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️section-cut/🟦️.ts";

const sides = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
const boxes: number[] = [], owners: number[] = [];
for (let index = 0; index < 8333; index++) {
  const x = (index % 91) * 1.5, y = Math.floor(index / 91) * 1.5;
  const corner = (at: number) => [x + (at & 1), y + ((at >> 1) & 1), at & 4 ? 1 : -1];
  for (const [a, b, c, d] of sides) for (const triangle of [[a!, b!, c!], [a!, c!, d!]]) {
    boxes.push(...triangle.flatMap(corner));
    owners.push(index);
  }
}
const points = Float64Array.from(boxes), ids = Int32Array.from(owners);
for (let run = 0; run < 6; run++) {
  const start = performance.now();
  cutSection({ origin: [0, 0, 0.01], normal: [0, 0, 1] }, points, ids);
  console.log(`boxes ${ids.length}: ${(performance.now() - start).toFixed(1)} ms`);
}
