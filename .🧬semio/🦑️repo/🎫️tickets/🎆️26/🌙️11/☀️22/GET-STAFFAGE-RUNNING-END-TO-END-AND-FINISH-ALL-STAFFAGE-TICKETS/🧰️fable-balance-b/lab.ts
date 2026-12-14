/** 🧪️ The bench of the lane `fable-balance-b`: `bun lab.ts <asset id> <clip id> [--write] [--profile <from s> <to s> <count>]` reads the catalog file of the person, hands its clip to the recipe `recipes/<asset id>.ts` (a handcrafted re-keying of that one clip), solves the structure of the result as the check CLI does on the grids 9, `fine` (every key, contact, phase and event time with the midpoints), `near` (1 ms and 5 ms either side of those) and `dense` (every 1/480 s), prints the times above the tolerance of the check, the largest drift of a planted contact anchor, the deepest contact anchor under the ground and the largest change of a joint angle against the clip as it was, and with `--write` writes the catalog file with the text of that one clip replaced as `landing/👤️humans/<asset id>/🔣️.json` and the file as read as `before/…` beside this tool (nothing else of the file differs; refused when a grid is not clean). The catalog itself is not written: the coordinator lands the `landing` folder.
 * @see ./scan.ts — the same solve without a recipe */
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { evaluate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { sampleClip } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";

const CHANNELS = ["angleDeg", "abductionDeg", "twistDeg", "dx", "dy"] as const;
type Offsets = Record<string, Record<(typeof CHANNELS)[number], number>>;
type Key = { t: number; pose: string; ease: string; bones?: Record<string, Record<string, number>> };
/** 🧰️ What a recipe gets: the asset, the clip to change in place, the clip as it was, and the tools to sample it and to state keys. */
export type Bench = {
  readonly asset: any;
  readonly clip: any;
  readonly before: any;
  /** 🎞️ The joint offsets of the clip as it was at a time. */
  readonly was: (timeS: number) => Offsets;
  /** 🧭️ The root of the clip as it was at a time. */
  readonly wasRoot: (timeS: number) => { x: number; y: number; angleDeg: number };
  /** 🔑️ A key that states every channel that differs from its pose. */
  readonly key: (t: number, pose: string, offsets: Offsets, ease?: string) => Key;
  /** 📍️ The world place of an anchor under offsets and a root. */
  readonly anchor: (offsets: Offsets, id: string, root?: { x: number; y: number; angleDeg: number }) => { x: number; y: number };
  /** 🧮️ The whole centre of mass along x relative to the root at angle 0 … not needed by every recipe: the mass-weighted mean of the bone origins is no centre of mass, so recipes solve through `trial`. */
  readonly round: (value: number, digits?: number) => number;
};

const argv = process.argv.slice(2);
const [id, clipId] = argv as [string, string];
const write = argv.includes("--write");
const at = argv.indexOf("--profile");
const file = `/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/${id}/🔣️.json`;
const text = readFileSync(file, "utf8");
const asset = JSON.parse(text).asset;
const index = asset.clips.findIndex((c: any) => c.id === clipId);
const before = asset.clips[index];
const clip = structuredClone(before);
const round = (value: number, digits = 5): number => Number(value.toFixed(digits)) + 0;
const poseOf = (pose: string): any => asset.poses.find((p: any) => p.id === pose);
const bench: Bench = {
  asset,
  clip,
  before,
  was: (timeS) => sampleClip(asset, before, timeS).offsets as Offsets,
  wasRoot: (timeS) => sampleClip(asset, before, timeS).root as { x: number; y: number; angleDeg: number },
  key: (t, pose, offsets, ease = "smooth") => {
    const base = poseOf(pose).bones ?? {};
    const bones: Record<string, Record<string, number>> = {};
    for (const bone of asset.rig.bones) {
      const stated: Record<string, number> = {};
      for (const channel of CHANNELS) {
        const value = round(offsets[bone.id]![channel]);
        if (Math.abs(value - (base[bone.id]?.[channel] ?? 0)) > 5e-6) stated[channel] = value;
      }
      if (Object.keys(stated).length) bones[bone.id] = stated;
    }
    return { t: round(t, 6), pose, ease, ...(Object.keys(bones).length ? { bones } : {}) };
  },
  anchor: (offsets, anchorId, root = { x: 0, y: 0, angleDeg: 0 }) => {
    const a = asset.anchors.find((x: any) => x.id === anchorId);
    const { o, u, v, w } = (solveChain(asset.rig, offsets as any, root) as any)[a.bone].frame;
    return { x: o[0] + u[0] * a.x + v[0] * a.y + w[0] * (a.z ?? 0), y: o[1] + u[1] * a.x + v[1] * a.y + w[1] * (a.z ?? 0) };
  },
  round,
};
const recipe = (await import(`./recipes/${id}.ts`)).default as (bench: Bench) => void;
recipe(bench);
const after = { ...asset, clips: asset.clips.map((c: any, i: number) => (i === index ? clip : c)) };

const marks = [...new Set([0, clip.durationS, ...clip.keys.map((k: any) => k.t), ...clip.contacts.flatMap((s: any) => [s.fromS, s.toS]), ...clip.phases.flatMap((p: any) => [p.fromS, p.toS]), ...(clip.events ?? []).map((e: any) => e.t)].filter((t: number) => t >= 0 && t <= clip.durationS))].sort((a, b) => a - b) as number[];
const grids: Record<string, number[]> = {
  "9": Array.from({ length: 9 }, (_, i) => (clip.durationS * i) / 8),
  fine: marks.flatMap((t, i) => (i === 0 ? [t] : [(marks[i - 1]! + t) / 2, t])),
  near: [...new Set(marks.flatMap((t) => [t - 0.005, t - 0.001, t + 0.001, t + 0.005]).filter((t) => t >= 0 && t <= clip.durationS))],
  dense: Array.from({ length: Math.round(clip.durationS * 480) + 1 }, (_, i) => Math.min(clip.durationS, i / 480)),
};
const solve = (timeS: number) => {
  const state = evaluate(after, { kind: "clip", clip: clip.id, timeS } as any) as any;
  const s = solveStructure(state) as any;
  const tolerance = Math.max(1e-6, s.totalMassKg * s.gravityMS2 * 1e-6);
  const supported = s.reactions.some((r: any) => r.active);
  const flight = clip.phases.some((p: any) => p.id === state.phase && p.ballistic === true);
  return { state, s, supported, bad: supported ? Math.abs(s.residual.fxN) > tolerance || Math.abs(s.residual.fyN) > tolerance : !flight };
};
let clean = true;
let peak = { use: 0, t: 0 };
for (const [name, times] of Object.entries(grids)) {
  const above: string[] = [];
  for (const timeS of times) {
    try {
      const r = solve(timeS);
      if (r.bad) above.push(`${timeS.toFixed(4)}:${r.supported ? `${r.s.residual.fxN.toFixed(2)},${r.s.residual.fyN.toFixed(2)}` : "unsupported"}`);
      if (name === "dense") {
        const fx = Math.abs(r.s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0));
        const n = r.s.reactions.filter((x: any) => x.active).reduce((sum: number, x: any) => sum + Math.max(0, x.fyN), 0);
        if (n > 0 && fx / n > peak.use) peak = { use: fx / n, t: timeS };
      }
    } catch (error) {
      above.push(`${timeS.toFixed(4)}:ERROR ${(error as Error).message.slice(0, 100)}`);
    }
  }
  if (above.length) clean = false;
  console.log(`${id} ${clip.id} ${name} ${above.length}/${times.length} ${above.length ? above.slice(0, 30).join(" ") : "clean"}`);
}
console.log(`largest horizontal inertia over the summed normal force: ${peak.use.toFixed(3)} at ${peak.t.toFixed(4)} s`);

const place = (c: any, timeS: number, anchorId: string) => {
  const q = sampleClip(c === clip ? after : asset, c, timeS);
  return bench.anchor(q.offsets as Offsets, anchorId, q.root as any);
};
let drift = { d: 0, what: "" };
for (const span of clip.contacts) {
  const from = place(clip, span.fromS + 1e-6, span.anchor);
  for (let i = 0; i <= 200; i++) {
    const t = span.fromS + 1e-6 + ((span.toS - span.fromS - 2e-6) * i) / 200;
    const p = place(clip, t, span.anchor);
    const d = Math.max(Math.abs(p.x - from.x), Math.abs(p.y));
    if (d > drift.d) drift = { d, what: `${span.anchor} at ${t.toFixed(3)} s (x ${(p.x - from.x).toFixed(4)}, y ${p.y.toFixed(4)})` };
  }
}
console.log(`largest drift of a planted contact anchor: ${(drift.d * 1000).toFixed(2)} mm ${drift.what}`);
for (const [name, c] of [["as it was", before], ["now", clip]] as const) {
  let buried = { d: 0, what: "" };
  for (let i = 0; i <= 1200; i++) {
    const t = (clip.durationS * i) / 1200;
    for (const a of asset.anchors.filter((x: any) => x.kind === "contact" && x.support === "contact")) {
      const y = place(c, t, a.id).y;
      if (-y > buried.d) buried = { d: -y, what: `${a.id} at ${t.toFixed(3)} s` };
    }
  }
  console.log(`deepest contact anchor under the ground, ${name}: ${(buried.d * 1000).toFixed(2)} mm ${buried.what}`);
}
let moved = { d: 0, what: "" };
for (let i = 0; i <= 600; i++) {
  const t = (clip.durationS * i) / 600;
  const a = sampleClip(asset, before, t).offsets as Offsets;
  const b = sampleClip(after, clip, t).offsets as Offsets;
  for (const bone of asset.rig.bones) for (const channel of CHANNELS.slice(0, 3)) {
    const d = Math.abs(a[bone.id]![channel] - b[bone.id]![channel]);
    if (d > moved.d) moved = { d, what: `${bone.id}.${channel} at ${t.toFixed(3)} s` };
  }
}
console.log(`largest change of a joint angle against the clip as it was: ${moved.d.toFixed(2)}° ${moved.what}; keys ${before.keys.length} -> ${clip.keys.length}`);

if (at >= 0) {
  const [t0, t1, count] = argv.slice(at + 1).map(Number) as [number, number, number];
  for (let i = 0; i < count; i++) {
    const timeS = t0 + ((t1 - t0) * i) / Math.max(1, count - 1);
    const { state, s, bad } = solve(timeS);
    const fx = s.inertialForces.reduce((sum: number, f: any) => sum + f.fxN, 0) as number;
    const fy = s.inertialForces.reduce((sum: number, f: any) => sum + f.fyN, 0) as number;
    const reactions = s.reactions.filter((r: any) => r.active).map((r: any) => `${r.anchor} ${r.fxN.toFixed(0)}/${r.fyN.toFixed(0)}`).join(" ");
    console.log(`${timeS.toFixed(4)} ${state.phase ?? "-"} root ${state.root.x.toFixed(4)},${state.root.y.toFixed(4)},${state.root.angleDeg.toFixed(2)} v ${state.kinematics.comVelocity.x.toFixed(3)},${state.kinematics.comVelocity.y.toFixed(3)} inertia ${fx.toFixed(0)},${fy.toFixed(0)} | ${reactions} | residual ${s.residual.fxN.toFixed(2)},${s.residual.fyN.toFixed(2)} ${bad ? "ABOVE" : "ok"}`);
  }
}

if (write) {
  if (!clean) throw new Error("a grid is not clean: nothing written");
  const open = text.indexOf('"clips": [');
  const spans: [number, number][] = [];
  let depth = 0;
  let start = -1;
  let inString = false;
  for (let i = text.indexOf("[", open); i < text.length; i++) {
    const ch = text[i]!;
    if (inString) {
      if (ch === "\\") i++;
      else if (ch === '"') inString = false;
      continue;
    }
    if (ch === '"') inString = true;
    else if (ch === "{" || ch === "[") {
      if (ch === "{" && depth === 1) start = i;
      depth++;
    } else if (ch === "}" || ch === "]") {
      depth--;
      if (ch === "}" && depth === 1) spans.push([start, i + 1]);
      if (depth === 0) break;
    }
  }
  const [from, to] = spans[index]!;
  if (JSON.parse(text.slice(from, to)).id !== clip.id) throw new Error("the clip was not found in the text");
  const lineStart = text.lastIndexOf("\n", from) + 1;
  const indent = text.slice(lineStart, from);
  const unit = /\n( +)"/.exec(text)![1]!;
  const body = JSON.stringify(clip, null, unit).replace(/\n/g, `\n${indent}`);
  const next = text.slice(0, from) + body + text.slice(to);
  const parsed = JSON.parse(next);
  if (JSON.stringify({ ...parsed.asset, clips: parsed.asset.clips.filter((_: any, i: number) => i !== index) }) !== JSON.stringify({ ...asset, clips: asset.clips.filter((_: any, i: number) => i !== index) })) throw new Error("the splice changed more than the clip");
  if (JSON.stringify(parsed.asset.clips[index]) !== JSON.stringify(clip)) throw new Error("the spliced clip differs from the recipe's");
  const home = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️fable-balance-b`;
  for (const [folder, content] of [["before", text], ["landing", next]] as const) {
    mkdirSync(`${home}/${folder}/👤️humans/${id}`, { recursive: true });
    const target = `${home}/${folder}/👤️humans/${id}/🔣️.json`;
    if (existsSync(target)) rmSync(target);
    writeFileSync(target, content);
  }
  console.log(`landing/👤️humans/${id}/🔣️.json written: clip ${clip.id} only, ${text.length} -> ${next.length} characters (before/ holds the catalog file as read)`);
}
