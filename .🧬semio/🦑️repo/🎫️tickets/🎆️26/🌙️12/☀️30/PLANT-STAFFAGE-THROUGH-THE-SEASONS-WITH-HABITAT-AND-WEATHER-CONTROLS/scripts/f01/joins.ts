/** 🔗️ Lists where a stage of a season file does not end as the next begins: `node joins.ts <asset|season.json>…`. For every tissue and part the share, size, girth and material at the end of a stage are compared with the begin of the following one (the year is a ring); a thing absent on one side counts as share 0, size and material are compared only where both sides show it, and a look without a material wears the first material of its tissue or of its part at 1:50.
 *
 * @see ../../finisher-brief.md — question 3
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Course, Look, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { STAFFAGE } from "../kit/🟦️.ts";

const first = (c: Course | undefined, fallback: number): number => (c === undefined ? fallback : typeof c === "number" ? c : c[0]!);
const last = (c: Course | undefined, fallback: number): number => (c === undefined ? fallback : typeof c === "number" ? c : c.at(-1)!);
const ends = (look: Look | undefined, at: (c: Course | undefined, fallback: number) => number, which: 0 | 1, own: string | undefined) => ({ share: look === undefined ? 0 : at(look.share, 1), size: at(look?.size, 1), girth: at(look?.girth, 1), material: look?.material === undefined ? own : typeof look.material === "string" ? look.material : look.material[which === 0 ? 0 : look.material.length - 1] });

for (const name of process.argv.slice(2)) {
  const season = (JSON.parse(readFileSync(name.endsWith(".json") ? name : join(STAFFAGE, "🗂️catalog/🌳️vegetation", name, "🍂️season/🔣️.json"), "utf8")) as { season: Season }).season;
  let found = 0;
  season.stages.forEach((stage, i) => {
    const next = season.stages[(i + 1) % season.stages.length]!;
    for (const kind of ["tissues", "parts"] as const) for (const id of new Set([...Object.keys(stage[kind]), ...Object.keys(next[kind])])) {
      const own = kind === "tissues" ? season.tissues.find((t) => t.id === id)?.materials[0] : season.parts.find((p) => p.id === id)?.scales["50"].body[0]?.material;
      const [a, b] = [ends(stage[kind][id], last, 1, own), ends(next[kind][id], first, 0, own)];
      const gaps = [Math.abs(a.share - b.share) > 0.051 ? `share ${a.share} → ${b.share}` : "", a.share > 0.05 && b.share > 0.05 && Math.abs(a.size - b.size) > 0.051 ? `size ${a.size} → ${b.size}` : "", a.share > 0.05 && b.share > 0.05 && Math.abs(a.girth - b.girth) > 0.051 ? `girth ${a.girth} → ${b.girth}` : "", a.share > 0.05 && b.share > 0.05 && a.material !== b.material ? `material ${a.material ?? "own"} → ${b.material ?? "own"}` : ""].filter(Boolean);
      if (gaps.length > 0) { found++; console.log(`${season.asset}: ${stage.stage} → ${next.stage}: ${id}: ${gaps.join(", ")}`); }
    }
  });
  console.log(`${season.asset}: ${found} joins open`);
}
