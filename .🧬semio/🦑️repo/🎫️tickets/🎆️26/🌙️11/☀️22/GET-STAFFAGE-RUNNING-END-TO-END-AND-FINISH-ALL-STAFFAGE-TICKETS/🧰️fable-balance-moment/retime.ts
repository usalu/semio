/** ⏱️ Re-times a looping gait clip to a longer stance: every contact limb keeps its own stance and swing motion and its place in the cycle, the stance takes the share `duty` of the cycle and the swing the rest, so the stride shortens to `advanceM·β₀/β`. By default the cycle shortens by the same factor: the stance lasts as long in seconds as before, the swing is quicker and the speed (which the thermal model of the asset is written for) stays; `cycle` sets another cycle time and with it another speed. With a duty factor of 0.75 or more a four-footed walk never stands on fewer than three feet, which a quasi-static asset (no inertia) needs: two feet span only a line.
 *
 * `bun retime.ts --asset <id> --clip <id> --duty 0.78 [--density 2] [--cycle <seconds>] [--forward <m>] [--track <m>] [--steer] [body.ts options] [--write] [--out <file>]`
 *
 * The body runs at constant speed at the height the clip had; every stance foot is solved onto the place where it touched down, every swing foot follows its own swing path, corrected at lift-off and touchdown so the path is continuous. `forward` sets every foot down that much further ahead under the body and `track` is the largest sideways distance of a planted foot from the midline (a narrower track brings the feet under the centre of mass). `density` is the number of keys per key interval of the clip: between keys the joints are splined, so a planted foot keeps its place only as closely as the keys are dense. Phases, events and tracks keep their place in the cycle; contact events move with their spans.
 *
 * @see ./body.ts — `limbsOf`, `solveLimb`, `steer`
 * @see https://doi.org/10.1126/science.150.3697.701 — Hildebrand: symmetrical gaits, duty factor and the support sequence of the walk
 * @see https://doi.org/10.1016/0025-5564(68)90090-4 — McGhee, Frank: the statically stable creeping gaits of a quadruped */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument, BoneOffset, Clip, ClipKey } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { type Limb, editsOf, failures, limbsOf, solveLimb, steer } from "./body.ts";
import { splice } from "./splice.ts";

type Offsets = Record<string, { angleDeg: number; abductionDeg: number; twistDeg: number; dx: number; dy: number; dz: number }>;
const round = (value: number, digits: number): number => Number(value.toFixed(digits));
const frac = (value: number): number => value - Math.floor(value);
const smoothstep = (u: number): number => u * u * (3 - 2 * u);

/** 🦶️ The stance of a limb in the cycle: start and length as fractions of the cycle, from the union of the contact spans of its anchors. */
export function stanceOf(clip: Clip, limb: Limb): { start: number; duty: number } {
  const n = 4096, on = new Uint8Array(n);
  for (const span of clip.contacts) if (limb.anchors.includes(span.anchor)) for (let k = Math.ceil((span.fromS / clip.durationS) * n - 1e-9); k < (span.toS / clip.durationS) * n - 1e-9; k++) on[((k % n) + n) % n] = 1;
  const count = on.reduce((a, b) => a + b, 0);
  let start = 0;
  for (let k = 0; k < n; k++) if (on[k] && !on[(k + n - 1) % n]) start = k;
  const exact = clip.contacts.filter((span) => limb.anchors.includes(span.anchor)).map((span) => span.fromS / clip.durationS).find((f) => Math.abs(f - start / n) < 1 / n) ?? start / n;
  const total = clip.contacts.filter((span) => limb.anchors.includes(span.anchor)).reduce((sum, span) => sum + span.toS - span.fromS, 0) / clip.durationS;
  return { start: exact, duty: Math.abs(total - count / n) < 2 / n ? total : count / n };
}

/** ⏱️ The clip with the duty factor `duty` and the asset that carries it. */
export function retime(source: Asset, clipId: string, duty: number, abduct: readonly string[], log: (line: string) => void, density = 1, cycle?: number, forward = 0, track = Infinity): { asset: Asset; clip: Clip } {
  const base = source.clips.find((clip) => clip.id === clipId)!;
  if (!base.loop || base.rootMotion !== "plant") throw new Error("retime needs a looping clip with planted root motion");
  const limbs = limbsOf(source, base, abduct);
  const stances = limbs.map((limb) => stanceOf(base, limb));
  const before = stances.reduce((sum, stance) => sum + stance.duty, 0) / stances.length;
  const T = base.durationS, T2 = cycle ?? round((T * before) / duty, 4), speed = ((base.advanceM ?? 0) * before) / (duty * T2);
  limbs.forEach((limb, i) => log(`limb ${limb.foot}: stance from ${(stances[i]!.start * 100).toFixed(1)} % for ${(stances[i]!.duty * 100).toFixed(1)} % of the cycle`));
  log(`duty ${before.toFixed(3)} → ${duty}, cycle ${T} s → ${T2} s, speed ${((base.advanceM ?? 0) / T).toFixed(3)} m/s → ${speed.toFixed(3)} m/s, stride ${(base.advanceM ?? 0).toFixed(3)} m → ${(speed * T2).toFixed(3)} m`);
  const parents = new Map(source.rig.bones.map((bone) => [bone.id, bone.parent]));
  const limbOfBone = new Map<string, number>();
  for (const bone of source.rig.bones) for (let at: string | null | undefined = bone.id; at; at = parents.get(at)) { const i = limbs.findIndex((limb) => limb.top === at); if (i >= 0) { limbOfBone.set(bone.id, i); break; } }
  const sourceTime = (i: number, t: number): { tau: number; psi: number } => {
    const psi = frac(t / T2 - stances[i]!.start + 1e-12) - 1e-12, b0 = stances[i]!.duty;
    return { psi, tau: frac(stances[i]!.start + (psi < duty ? (psi / duty) * b0 : b0 + ((psi - duty) / (1 - duty)) * (1 - b0))) * T };
  };
  const anchors = limbs.map((limb) => source.anchors.find((a) => a.id === limb.anchors[0])!);
  const seed = (t: number): { offsets: Offsets; rootAngleDeg: number; height: number; feet: { x: number; y: number; z: number; pitch: number; roll: number }[] } => {
    const trunk = sampleClip(source, base, frac(t / T2) * T);
    const samples = limbs.map((_, i) => sampleClip(source, base, sourceTime(i, t).tau));
    const offsets = Object.fromEntries(source.rig.bones.map((bone) => [bone.id, { ...(limbOfBone.has(bone.id) ? samples[limbOfBone.get(bone.id)!]! : trunk).offsets[bone.id]! }])) as Offsets;
    const frames = solveChain(source.rig, offsets, { x: 0, y: 0, angleDeg: trunk.root.angleDeg });
    const feet = anchors.map((anchor) => { const f = frames[anchor.bone]!.frame, z = anchor.z ?? 0; return { x: f.o[0] + anchor.x * f.u[0] + anchor.y * f.v[0] + z * f.w[0], y: f.o[1] + anchor.x * f.u[1] + anchor.y * f.v[1] + z * f.w[1], z: f.o[2] + anchor.x * f.u[2] + anchor.y * f.v[2] + z * f.w[2], pitch: f.u[1], roll: f.w[1] }; });
    return { offsets, rootAngleDeg: trunk.root.angleDeg, height: trunk.root.y, feet };
  };
  const spacing = [...base.keys.map((key, i) => (i ? key.t - base.keys[i - 1]!.t : Infinity))].sort((a, b) => a - b)[Math.floor(base.keys.length / 2)]!;
  const steps = Math.round((T2 / spacing) * density), switches = limbs.flatMap((_, i) => [frac(stances[i]!.start) * T2, frac(stances[i]!.start + duty) * T2]);
  const times = [...Array.from({ length: steps }, (_, k) => (T2 * k) / steps).filter((t) => switches.every((s) => Math.abs(s - t) > 0.3 * (T2 / steps) && Math.abs(Math.abs(s - t) - T2) > 0.3 * (T2 / steps))), ...switches].map((t) => round(t, 4)).filter((t) => t < T2 - 1e-6).sort((a, b) => a - b).filter((t, i, all) => i === 0 || t - all[i - 1]! > 1e-6);
  let miss = 0;
  const keys: ClipKey[] = times.map((t) => {
    const now = seed(t);
    const offsets = now.offsets;
    limbs.forEach((limb, i) => {
      const { psi } = sourceTime(i, t), down = seed(t - psi * T2 + (psi < 0 ? 0 : 0)), foot = now.feet[i]!;
      const narrow = Math.min(1, track / Math.max(1e-9, Math.abs(down.feet[i]!.z)));
      const planted = { x: down.feet[i]!.x + forward, z: down.feet[i]!.z * narrow };
      let target: [number, number, number];
      if (psi < duty) target = [planted.x - speed * psi * T2, -now.height, planted.z];
      else {
        const u = (psi - duty) / (1 - duty), lift = seed(t - (psi - duty) * T2 + 1e-9), next = seed(t + (1 - psi) * T2);
        const s = smoothstep(u);
        target = [foot.x + forward + (1 - s) * (planted.x - forward - speed * duty * T2 - lift.feet[i]!.x), foot.y + (1 - s) * (-lift.height - lift.feet[i]!.y) + s * (-next.height - next.feet[i]!.y), foot.z * narrow];
      }
      miss = Math.max(miss, solveLimb(source, limb, offsets, now.rootAngleDeg, target, foot.pitch, foot.roll));
    });
    const scaled = (t / T2) * T;
    let from = base.keys[0]!;
    for (const key of base.keys) if (key.t <= scaled + 1e-9) from = key;
    const pose = source.poses.find((p) => p.id === from.pose)!;
    const bones: Record<string, BoneOffset> = {};
    for (const bone of source.rig.bones) {
      const posed = (pose.bones[bone.id] ?? {}) as Record<string, number>, out: Record<string, number> = {};
      for (const [channel, digits] of [["angleDeg", 4], ["abductionDeg", 4], ["twistDeg", 4], ["dx", 5], ["dy", 5], ["dz", 5]] as const) if (Math.abs(offsets[bone.id]![channel] - (posed[channel] ?? 0)) > 5e-5) out[channel] = round(offsets[bone.id]![channel], digits);
      if (Object.keys(out).length) bones[bone.id] = out;
    }
    return { t, pose: from.pose, ease: "smooth", ...(Object.keys(bones).length ? { bones } : {}) } as ClipKey;
  });
  log(`keys ${base.keys.length} → ${keys.length}, largest limb miss ${(miss * 1000).toFixed(4)} mm`);
  const scale = (t: number): number => round((t / T) * T2, 4);
  const contacts = limbs.flatMap((limb, i) => limb.anchors.flatMap((anchor) => { const from = round(frac(stances[i]!.start) * T2, 4), to = round(from + duty * T2, 4); return to <= T2 + 1e-9 ? [{ anchor, fromS: from, toS: Math.min(to, T2) }] : [{ anchor, fromS: from, toS: T2 }, { anchor, fromS: 0, toS: round(to - T2, 4) }]; }));
  const switchOf = (target: string | undefined, kind: string): number | null => { const i = limbs.findIndex((limb) => target !== undefined && limb.anchors.includes(target)); return i < 0 ? null : kind === "contact-on" ? round(frac(stances[i]!.start) * T2, 4) : kind === "contact-off" ? round(frac(stances[i]!.start + duty) * T2, 4) : null; };
  const clip: Clip = { ...base, durationS: T2, advanceM: round(speed * T2, 4), keys, contacts, phases: base.phases.map((phase) => ({ ...phase, fromS: scale(phase.fromS), toS: scale(phase.toS) })), events: base.events.map((event) => ({ ...event, t: switchOf((event as { target?: string }).target, event.kind) ?? scale(event.t) })), tracks: base.tracks.map((track) => ({ ...track, keys: track.keys.map((key) => ({ ...key, t: scale(key.t) })) })) };
  return { asset: { ...source, clips: source.clips.map((c) => (c.id === clipId ? clip : c)) }, clip };
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, clip: { type: "string" }, file: { type: "string" }, duty: { type: "string", default: "0.78" }, density: { type: "string", default: "2" }, cycle: { type: "string" }, forward: { type: "string", default: "0" }, track: { type: "string" }, steer: { type: "boolean", default: false }, margin: { type: "string", default: "0.01" }, firm: { type: "string", default: "0.05" }, passes: { type: "string", default: "5" }, subdivide: { type: "string", default: "1" }, axes: { type: "string", default: "xz" }, limit: { type: "string", default: "0.15" }, abduct: { type: "string", default: "" }, samples: { type: "string", default: "9" }, gain: { type: "string", default: "1" }, smooth: { type: "string", default: "0.05" }, smoothing: { type: "string", default: "40" }, write: { type: "boolean", default: false }, out: { type: "string" } } });
  const path = values.file ?? (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const text = readFileSync(path, "utf8");
  const document = JSON.parse(text) as AssetDocument;
  const log = (line: string): void => console.log(line);
  const abduct = values.abduct!.split(",").filter(Boolean);
  let result = retime(document.asset, values.clip!, Number(values.duty), abduct, log, Number(values.density), values.cycle === undefined ? undefined : Number(values.cycle), Number(values.forward), values.track === undefined ? Infinity : Number(values.track));
  let failing = failures(result.asset, result.clip, Number(values.samples));
  console.log(`after re-timing: rule failing ${failing.length}${failing.length ? ` (worst ${Math.max(...failing.map((f) => f.normNm)).toFixed(2)} N·m; ${failing.slice(0, 16).map((f) => `${f.timeS.toFixed(3)}${f.cause[0]}`).join(" ")})` : ""}`);
  if (values.steer && failing.length) {
    const steered = steer(result.asset, values.clip!, { margin: Number(values.margin), firm: Number(values.firm), passes: Number(values.passes), subdivide: Number(values.subdivide), axes: values.axes!, limit: Number(values.limit), abduct, samples: Number(values.samples), gain: Number(values.gain), smooth: Number(values.smooth), smoothing: Number(values.smoothing), log });
    result = steered;
    failing = failures(result.asset, result.clip, Number(values.samples));
  }
  const issues = validateAsset(result.asset);
  console.log(`${document.asset.id} ${values.clip}: failing ${failing.length}, validate ${issues.length} issue(s)${issues.slice(0, 8).map((issue) => `\n  ${issue.code} ${issue.path}: ${issue.message.en}`).join("")}`);
  if ((values.write || values.out) && failing.length === 0 && issues.length === 0) {
    if (readFileSync(path, "utf8") !== text) throw new Error("the file changed while it was keyed: run again");
    const out = splice(text, editsOf(document.asset, result.asset, [values.clip!]), { ...document, asset: result.asset });
    writeFileSync(values.out ?? path, out);
    console.log(`written ${values.out ?? path} (${out.length - text.length} characters more)`);
  }
}
