/** 🏗️ Prints the product solver's values for the east cantilever of the candidate document of this folder per pose: support moment, shear and tip deflection. `bun solve-courtyard-pool-house.ts [pose,…] [scale]`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
for (const pose of (process.argv[2] ?? "self-weight,live-load,snow,wind").split(",")) {
  const result = solveStructure(evaluate(asset as never, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: Number(process.argv[3] ?? 100) } } as never)) as { members: Record<string, { stations: { s: number; shearN: number; momentNm: number; axialN: number }[]; deflection: { x: number; y: number }[] | null }> };
  const member = result.members["east-cantilever"];
  if (member === undefined) {
    console.log(pose, "no member east-cantilever; members:", Object.keys(result.members).join(", "));
    continue;
  }
  const peak = member.stations.reduce((a, b) => (Math.abs(b.momentNm) > Math.abs(a.momentNm) ? b : a));
  const line = member.deflection;
  console.log(pose, "stations", member.stations.length, "peak M kNm", (peak.momentNm / 1000).toFixed(1), "at s", peak.s.toFixed(2), "V kN", (peak.shearN / 1000).toFixed(1), "deflection first/last", line === null ? "none" : `${JSON.stringify(line[0])} ${JSON.stringify(line[line.length - 1])} n=${line.length}`);
}
