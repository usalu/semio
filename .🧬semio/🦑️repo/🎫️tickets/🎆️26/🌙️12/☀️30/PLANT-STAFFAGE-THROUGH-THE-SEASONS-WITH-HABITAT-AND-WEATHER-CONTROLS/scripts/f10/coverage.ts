/** 🧮️ Which solids of an asset and its five renditions the tissues of its season file hold: `node coverage.ts <asset>` prints, per source, the id families (digits as N) with material and bone family, and the tissue that holds them (`-` none, `!` several). */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { SCALES, STAFFAGE } from "../kit/🟦️.ts";
import { STYLES } from "./lib.ts";
const id = process.argv[2]!;
const folder = join(STAFFAGE, "🗂️catalog/🌳️vegetation", id);
const read = (path: string): any => JSON.parse(readFileSync(join(folder, path), "utf8"));
const tissues = read("🍂️season/🔣️.json").season.tissues as { id: string; materials: string[]; ids?: string[] }[];
const holds = (t: (typeof tissues)[number], s: { id: string; material: string }): boolean => t.materials.includes(s.material) && (t.ids === undefined || t.ids.some((p) => (p.endsWith("$") ? s.id === p.slice(0, -1) : s.id.startsWith(p))));
const sources: [string, any][] = [["asset", read("🔣️.json").asset.volumes], ...STYLES.map((style): [string, any] => [style, read(`🎭️styles/${style}/🔣️.json`).rendition.volumes])];
for (const [name, volumes] of sources) {
  const rows = new Map<string, number>();
  for (const s of SCALES) for (const solid of (volumes[`${s}`]?.body ?? []) as { id: string; material: string; bone: string }[]) {
    const held = tissues.filter((t) => holds(t, solid)).map((t) => t.id);
    const key = `${solid.id.replace(/\d+/gu, "N")} | ${solid.material} | ${solid.bone.replace(/\d+/gu, "N")} → ${held.length === 0 ? "-" : held.length > 1 ? `! ${held.join(",")}` : held[0]}`;
    rows.set(key, (rows.get(key) ?? 0) + 1);
  }
  console.log(`== ${name}`);
  for (const [key, count] of rows) console.log(`  ${count} ${key}`);
}
