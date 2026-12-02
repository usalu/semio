/** 🏗️ Prints the structural result (supports, member extremes, residual) and the thermal surface temperatures of catalog objects in a pose.
 * Run: `repo tools exec bun -- <this file> <asset-id> <pose-id>`. Nothing is written.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluate } = await import(join(S, "🔨️modules/🧮️evaluation/🟦️.ts"));
const { solveStructure } = await import(join(S, "🔨️modules/🏗️structure/🟦️.ts"));
const { solveThermalAt } = await import(join(S, "🔨️modules/🌡️thermal/🟦️.ts"));
const [id, pose] = process.argv.slice(2);
const asset = JSON.parse(readFileSync(join(S, "🗂️catalog/🪑️objects", id!, "🔣️.json"), "utf8")).asset;
const query = { kind: "pose", pose: pose! };
const state = evaluate(asset, query);
const structure = solveStructure(state) as any;
const short = (value: unknown): string => JSON.stringify(value, (_, v) => (typeof v === "number" ? Number(v.toPrecision(5)) : v))?.slice(0, 700) ?? "";
console.log("keys", Object.keys(structure));
for (const key of Object.keys(structure)) if (key !== "members") console.log(key, short(structure[key]));
for (const [bone, member] of Object.entries(structure.members ?? {}) as [string, any][]) {
  const stations = member.stations ?? [];
  const peak = (name: string): number => Math.max(0, ...stations.map((s: any) => Math.abs(s[name] ?? 0)));
  console.log(bone, "stations", stations.length, "N", peak("axialN").toFixed(1), "M", peak("momentNm").toFixed(1), "stressMax", (peak("stressMaxPa") / 1e6).toFixed(1), "MPa", Object.keys(stations[0] ?? {}).join(","));
}
try {
  const thermal = solveThermalAt(asset, query) as any;
  for (const [region, value] of Object.entries(thermal.regions ?? {}) as [string, any][]) console.log("thermal", region, short(value).slice(0, 200));
} catch (error) {
  console.log("thermal failed", String(error).slice(0, 300));
}
