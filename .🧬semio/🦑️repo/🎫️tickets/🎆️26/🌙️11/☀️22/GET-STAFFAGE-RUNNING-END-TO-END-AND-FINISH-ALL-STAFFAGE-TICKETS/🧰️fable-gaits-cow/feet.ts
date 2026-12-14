/** 🦶️ A diagnosis, never a write: `bun feet.ts <id|file.json> <clip id> [steps] [tsv out]` evaluates the clip on a dense grid over two cycles and prints, per contact span, how far its anchor travels along x and how high it rises above the ground while the span is active (a planted foot does neither), then the root travel per cycle against `advanceM`, the range of the speed of the centre of mass and the largest step of that speed between neighbouring times; the optional file gets one row per time with the root, the centre of mass and every contact anchor.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts — planted root motion */
import { writeFileSync } from "node:fs";
import { readDoc } from "../🧰️matrix/MR/lib.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [name, clipId, count, out] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const clip = asset.clips.find((c: any) => c.id === clipId) as { durationS: number; contacts: { anchor: string; fromS: number; toS: number }[]; advanceM?: number };
const steps = Number(count ?? 240);
const anchors = [...new Set(clip.contacts.map((c) => c.anchor))];
const rows: string[] = [["t", "rootX", "rootY", "comX", "comY", ...anchors.flatMap((a) => [`${a}.x`, `${a}.y`]), "contacts"].join("\t")];
const samples: { t: number; rootX: number; comX: number; comY: number; at: Record<string, { x: number; y: number }>; contacts: string[] }[] = [];
for (let i = 0; i <= 2 * steps; i++) {
  const t = (clip.durationS * i) / steps;
  const state = evaluate(asset, { kind: "clip", clip: clipId, timeS: t } as any) as any;
  const s = solveStructure(state) as any;
  const at: Record<string, { x: number; y: number }> = {};
  for (const a of anchors) at[a] = { x: state.anchors[a].at.x, y: state.anchors[a].at.y };
  samples.push({ t, rootX: state.root.x, comX: s.centreOfMass.x, comY: s.centreOfMass.y, at, contacts: state.contacts });
  rows.push([t.toFixed(5), state.root.x.toFixed(5), state.root.y.toFixed(5), s.centreOfMass.x.toFixed(5), s.centreOfMass.y.toFixed(5), ...anchors.flatMap((a) => [at[a]!.x.toFixed(5), at[a]!.y.toFixed(5)]), state.contacts.join(",")].join("\t"));
}
for (const span of clip.contacts) {
  for (const cycle of [0, 1]) {
    const inside = samples.filter((s) => s.t >= cycle * clip.durationS + span.fromS - 1e-9 && s.t <= cycle * clip.durationS + span.toS + 1e-9 && s.contacts.includes(span.anchor));
    if (inside.length === 0) continue;
    const xs = inside.map((s) => s.at[span.anchor]!.x);
    const ys = inside.map((s) => s.at[span.anchor]!.y);
    console.log(`${span.anchor} ${span.fromS}-${span.toS} cycle ${cycle}: x travel ${((Math.max(...xs) - Math.min(...xs)) * 1000).toFixed(2)} mm, highest ${(Math.max(...ys) * 1000).toFixed(2)} mm, lowest ${(Math.min(...ys) * 1000).toFixed(2)} mm`);
  }
}
const dt = clip.durationS / steps;
const speeds = samples.slice(1).map((s, i) => (s.comX - samples[i]!.comX) / dt);
const jumps = speeds.slice(1).map((v, i) => Math.abs(v - speeds[i]!));
const worst = jumps.indexOf(Math.max(...jumps));
console.log(`root travel per cycle ${(samples[steps]!.rootX - samples[0]!.rootX).toFixed(6)} and ${(samples[2 * steps]!.rootX - samples[steps]!.rootX).toFixed(6)} m, advanceM ${clip.advanceM}`);
console.log(`centre of mass speed ${Math.min(...speeds).toFixed(3)} to ${Math.max(...speeds).toFixed(3)} m/s, height ${Math.min(...samples.map((s) => s.comY)).toFixed(4)} to ${Math.max(...samples.map((s) => s.comY)).toFixed(4)} m, largest speed step ${jumps[worst]!.toFixed(4)} m/s (${(jumps[worst]! / dt).toFixed(1)} m/s²) at ${samples[worst + 1]!.t.toFixed(4)} s`);
if (out !== undefined) writeFileSync(out, rows.join("\n") + "\n");
