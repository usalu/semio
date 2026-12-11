/** 📸️ Solves every catalog asset and pose with the solver before (compatibility off) and after the indeterminate-member extension and lists what differs: `snapshot.ts <out>`. */
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { solveStructure as solveBefore } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️before-tmp.ts";

const root = join(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const files: string[] = [];
const walk = (dir: string): void => {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name === "🔣️.json") files.push(path);
  }
};
walk(root);
const same = (a: unknown, b: unknown): boolean => JSON.stringify(a) === JSON.stringify(b);
const changed: Record<string, string[]> = {};
let total = 0;
const residuals: Record<string, number> = {};
const flagged: Record<string, string[]> = {};
for (const file of files.sort()) {
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  if (!asset?.structure || !asset?.rig) continue;
  for (const pose of (asset.poses ?? []) as { id: string }[]) {
    const state = () => evaluate(asset, { kind: "pose", pose: pose.id } as never, { kind: "scale", scale: { denominator: 100 } } as never);
    try {
      const before = solveBefore(state()) as never as Record<string, unknown>;
      const after = solveStructure(state()) as never as Record<string, unknown>;
      total++;
      const rr = after.residual as Record<string, number>;
      const flagsOf = (r: Record<string, unknown>): string[] => ((r.notes as { en: string }[]) ?? []).map((n) => n.en).filter((n) => /not solved by compatibility|Unbalanced/.test(n)).map((n) => n.slice(0, 160));
      const [flagsBefore, flagsAfter] = [flagsOf(before), flagsOf(after)];
      if (flagsAfter.length > 0 || flagsBefore.length > 0) flagged[`${asset.id}/${pose.id}`] = [`before: ${flagsBefore.length}`, `after: ${flagsAfter.length}`, ...flagsAfter];
      residuals[`${asset.id}/${pose.id}`] = Math.hypot(rr.fxN!, rr.fyN!, rr.fzN!);
      const keys = Object.keys(after).filter((k) => k !== "notes" && !same(before[k], after[k]));
      const mag = (r: unknown): number => Math.hypot(...Object.values(r as Record<string, number>).slice(0, 3));
      if (keys.length > 0) changed[`${asset.id}/${pose.id}`] = [...keys, `residualN ${mag(before.residual).toFixed(1)} -> ${mag(after.residual).toFixed(1)}`, `reactionsFy ${(before.reactions as { fyN: number }[]).map((x) => Math.round(x.fyN)).join(",")} -> ${(after.reactions as { fyN: number }[]).map((x) => Math.round(x.fyN)).join(",")}`];
    } catch (e) {
      changed[`${asset.id}/${pose.id}`] = [`error ${(e as Error).message.slice(0, 80)}`];
    }
  }
}
writeFileSync(process.argv[2]!, JSON.stringify({ total, changed, houseResidualsN: Object.fromEntries(Object.entries(residuals).filter(([k]) => /house/.test(k))), flagged, worstResidualN: Math.max(...Object.values(residuals)) }, null, 1));
console.log(total, "solves,", Object.keys(changed).length, "changed");
