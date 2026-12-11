/** 🏋️ Prints the joint moments, reactions and deflection lines (metres, a few stations per member) the product's structure solver gives for every pose of the candidate at 1:100.
 *
 * `bun structure-garden-veranda-house.ts` */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const asset = JSON.parse(readFileSync(join(import.meta.dir, "🔣️.json"), "utf8")).asset;
for (const pose of asset.poses as { id: string }[]) {
  const solved = solveStructure(evaluate(asset as never, { kind: "pose", pose: pose.id } as never, { kind: "scale", scale: { denominator: 100 } } as never)) as Record<string, unknown>;
  const { segmentWeights: _weights, ...rest } = solved;
  const brief = (value: unknown): string => JSON.stringify(value, (key, entry) => (typeof entry === "number" ? Math.round(entry * 10) / 10 : key === "title" || key === "description" ? undefined : entry));
  console.log(pose.id, Object.keys(rest).join(","));
  for (const key of ["joints", "reactions", "deflections", "members"]) if (rest[key] !== undefined) console.log(" ", key, brief(rest[key]).slice(0, Number(process.argv[2] ?? 900)));
  for (const [bone, member] of Object.entries((rest.members ?? {}) as Record<string, { deflection?: { x: number; y: number }[] | null }>)) if (member.deflection) console.log("  deflection", bone, JSON.stringify(member.deflection.map((point) => [Math.round(point.x * 1000) / 1000, Math.round(point.y * 1e6) / 1e6]).filter((_, n, all) => n === 0 || n === all.length - 1 || n % Math.ceil(all.length / 6) === 0)));
}
