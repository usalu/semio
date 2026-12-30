/** 🧪️ Runs the subject of the house model test and compares it with the expected codes. */
import adapter from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🏠️house-model/🟦️.ts";
import fixture from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🏠️house-model/🔣️.json";

const t = performance.now();
const { projection } = (adapter as any).scenarios["vector-verdicts"].subject();
let wrong = 0;
projection.forEach((row: any, i: number) => {
  const expected = [...fixture.vectors[i]!.expectCodes].sort().join();
  if (row.codes.join() !== expected) wrong++;
  console.log(row.codes.join() === expected ? "ok  " : "FAIL", row.name, row.codes.join(" "));
});
console.log(wrong, "wrong,", Math.round(performance.now() - t), "ms");
