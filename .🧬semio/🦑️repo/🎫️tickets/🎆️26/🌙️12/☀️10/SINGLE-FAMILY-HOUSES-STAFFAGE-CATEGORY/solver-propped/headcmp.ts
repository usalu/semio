/** 🔬️ Compares the chest-wall stations of leaning-person/leaning-shoulder-wall between the HEAD solver and the current one: `headcmp.ts`. */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveStructure as solveHead } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️head-tmp.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/leaning-person/🔣️.json"), "utf8")).asset;
const state = () => evaluate(asset, { kind: "pose", pose: "leaning-shoulder-wall", timeS: 0 } as never, { kind: "scale", scale: { denominator: 100 } } as never);
for (const [name, solve] of [["head", solveHead], ["now", solveStructure]] as const) {
  const r = solve(state());
  const m = r.members["chest-wall"];
  console.log(name, "members", Object.keys(r.members).length, "chest-wall", m ? m.stations.map((s) => s.axialN.toFixed(3)).slice(0, 4).join(",") + " n=" + m.stations.length : "none");
}
const [a, b] = [solveHead(state()), solveStructure(state())] as never as Record<string, unknown>[];
console.log("identical result", JSON.stringify({ ...a, notes: 0 }) === JSON.stringify({ ...b, notes: 0 }));
