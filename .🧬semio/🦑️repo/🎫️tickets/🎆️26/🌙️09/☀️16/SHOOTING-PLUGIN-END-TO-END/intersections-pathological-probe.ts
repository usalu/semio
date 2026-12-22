/** 🧨️ Times how fast quadratic input reaches the explicit work limit, and the longest single step. */
import { Intersections } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️surface-intersections/🟦️.ts";

const kernel = new Intersections();
for (let index = 0; index < 100_000; index++) kernel.insert([[0, 0, 0], [1, 0, 0], [0, 1, index * 1e-12]], 0);
const started = performance.now();
let longest = 0;
try {
  for (;;) {
    const before = performance.now();
    const step = kernel.step();
    longest = Math.max(longest, performance.now() - before);
    if (step.kind === "finished") break;
  }
  console.log("finished");
} catch (error) {
  console.log(String(error));
}
console.log(`${(performance.now() - started).toFixed(0)} ms, longest step ${longest.toFixed(1)} ms`);
