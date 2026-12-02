/** 🧊️ Runs the measured volume rules (`checkVolumes`: silhouette, bounds, monotonic, cross-scale, thermal and structure coverage, connected) of catalog objects and prints the findings and the thermal area measurements.
 * Run: `repo tools exec bun -- <this file> <asset-id> [<asset-id> …] [--measures]`; exit code 1 when an asset has findings. Nothing is written.
 */
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const { checkVolumes, measureVolumes } = await import(join(S, "🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts"));
const ids = process.argv.slice(2).filter((arg) => !arg.startsWith("--"));
const measures = process.argv.includes("--measures");
let failed = 0;
for (const id of ids) {
  const asset = JSON.parse(readFileSync(join(S, "🗂️catalog/🪑️objects", id, "🔣️.json"), "utf8")).asset;
  const findings = checkVolumes(asset) as { rule: string; path: string; message: { en: string } }[];
  console.log(`${findings.length === 0 ? "✓" : "✗"} ${id}: ${findings.length} findings`);
  for (const finding of findings) console.log(`  ${finding.rule} ${finding.path}: ${finding.message.en.slice(0, 420)}`);
  if (measures) for (const m of measureVolumes(asset) as { rule: string; scale?: number; list?: string; name: string; value: number; limit?: number; bound?: string }[]) if (/area|iou|bbox|hausdorff/iu.test(m.name)) console.log(`  · ${m.rule} 1:${m.scale} ${m.list ?? ""} ${m.name} = ${m.value.toFixed(4)} (${m.bound ?? ""} ${m.limit ?? ""})`);
  if (findings.length > 0) failed++;
}
process.exit(failed === 0 ? 0 : 1);
