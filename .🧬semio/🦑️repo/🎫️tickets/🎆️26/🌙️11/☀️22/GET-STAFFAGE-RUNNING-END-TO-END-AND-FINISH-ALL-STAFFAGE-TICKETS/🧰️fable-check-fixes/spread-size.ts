/** 📏 Prints the largest number of arguments any `Math.max` call receives while the structure of one pose is solved, to size a spread call against the stack of a thread.
 * Usage: `bun spread-size.ts <asset document json> <pose id>`. */
import { readFileSync } from "node:fs";
import type { Asset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [file, pose] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(file!, "utf8")).asset as Asset;
const max = Math.max;
let most = 0;
Math.max = (...values: number[]): number => {
  if (values.length > most) most = values.length;
  let top = -Infinity;
  for (const value of values) top = max(top, value);
  return top;
};
solveStructure(evaluate(asset, { kind: "pose", pose: pose! }));
console.log(`${asset.id} ${pose}: largest Math.max call has ${most} arguments`);
