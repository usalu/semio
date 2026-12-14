/** 🔦️ A diagnosis, never a write: `bun scan.ts <file.json> <grid>…` evaluates every clip of the asset on each named grid — a number is that many evenly spaced times, `fine` is every key, contact, phase and event time of the clip with the midpoints between them — and solves the structure as the check CLI does (a time without an active support counts only outside a phase the clip declares ballistic). Per clip and grid it prints one line: the times above the tolerance of the check with their force residual, or `clean`; the last line is the seconds the asset took and the solves made. Run it through `run.sh` of lane A.
 * @see ../🧰️refit-D/residual.ts — one clip in detail */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const [file, ...grids] = process.argv.slice(2) as string[];
const asset = JSON.parse(readFileSync(file!, "utf8")).asset;
const started = performance.now();
let solves = 0;
const fine = (clip: any): number[] => {
  const marks = [0, clip.durationS, ...clip.keys.map((k: any) => k.t), ...clip.contacts.flatMap((s: any) => [s.fromS, s.toS]), ...clip.phases.flatMap((p: any) => [p.fromS, p.toS]), ...(clip.events ?? []).map((e: any) => e.t)].filter((t: number) => t >= 0 && t <= clip.durationS);
  const sorted = [...new Set(marks)].sort((a, b) => a - b);
  return sorted.flatMap((t, i) => (i === 0 ? [t] : [(sorted[i - 1]! + t) / 2, t]));
};
for (const clip of asset.clips) {
  for (const grid of grids) {
    const times = grid === "fine" ? fine(clip) : Array.from({ length: Number(grid) }, (_, i) => (clip.durationS * i) / Math.max(1, Number(grid) - 1));
    const above: string[] = [];
    for (const timeS of times) {
      try {
        const state = evaluate(asset, { kind: "clip", clip: clip.id, timeS } as any) as any;
        const s = solveStructure(state) as any;
        solves++;
        const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
        const supported = s.reactions.some((r: any) => r.active);
        const flight = clip.phases.some((p: any) => p.id === state.phase && p.ballistic === true);
        if (supported ? Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance : !flight) above.push(`${timeS.toFixed(4)}:${supported ? `${s.residual.fxN.toFixed(1)},${s.residual.fyN.toFixed(1)}` : "unsupported"}`);
      } catch (error) {
        above.push(`${timeS.toFixed(4)}:ERROR ${(error as Error).message.slice(0, 80)}`);
      }
    }
    console.log(`${asset.id} ${clip.id} ${grid} ${above.length}/${times.length} ${above.length ? above.slice(0, 12).join(" ") + (above.length > 12 ? " …" : "") : "clean"} [${asset.structure.dynamics}${clip.loop ? " loop" : ""} ${clip.rootMotion ?? "none"} ${[...new Set(clip.keys.map((k: any) => k.ease))].join("+")}]`);
  }
}
console.log(`${asset.id} seconds ${((performance.now() - started) / 1000).toFixed(1)} solves ${solves}`);
