/** 🧭️ Body steering of a clip onto its support: moves the trunk over the planted feet (sideways through the sway channel of the root joint, fore and aft against the planted anchors) so that the zero-moment point of every instant lies inside the hull of the patches that carry, and solves every contact limb so its foot keeps place, pitch and roll.
 *
 * `bun body.ts --asset <id> --clip <id> [--margin 0.01] [--firm 0.05] [--passes 5] [--subdivide 1] [--axes xz|x|z] [--limit 0.15] [--abduct bone,bone] [--samples 9] [--smooth 0.05] [--smoothing 40] [--gain 1] [--write] [--out <file>]`
 *
 * Physics: with the ground force `R` at the zero-moment point `p` the body is in balance when `p` is inside the hull of the loaded patches. For a body whose centre of mass `c` rides at height `h`, `p = c − (h/g)·c″` (cart-table model), so a wanted shift `d` of the zero-moment point is given by the bounded solution `Δc = (ω/2)·∫ e^(−ω|t−τ|) d(τ) dτ`, `ω = √(g/h)`: the centre of mass sways less and earlier than the point it steers. The wanted point is the nearest point of the hull of the firm patches (those in contact from `firm` seconds before to `firm` seconds after the instant, shrunk by `margin`) to the point the clip has, smoothed by `smoothing` rounds of a Gaussian of `smooth` seconds, each followed by the projection onto the hull; the model error (legs that stay, angular momentum) is removed by measuring the point of the re-keyed clip and repeating. A quasi-static asset has no inertia: its zero-moment point is the ground point under the centre of mass and the shift is applied as it is.
 *
 * @see ./measure.ts — `zeroMomentPoint`
 * @see ../📝️sonnet-moment-design.md — the rule
 * @see https://doi.org/10.1109/ROBOT.2003.1241826 — Kajita et al.: the cart-table model and the zero-moment point */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument, BoneOffset, Clip, ClipKey } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { contactsAt, sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { type SolvedFrame, solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { balanceInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { momentBalanceOf, momentInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";
import { zeroMomentPoint } from "./measure.ts";
import { splice } from "./splice.ts";

type V2 = readonly [number, number];
type V3 = readonly [number, number, number];
type Offsets = Record<string, { angleDeg: number; abductionDeg: number; twistDeg: number; dx: number; dy: number; dz: number }>;

/** 🦵️ A contact limb: its first bone below the trunk (`top`), the bone that carries its anchors, the bone that spreads it (`abduct`) and that bone's child towards the foot. */
export type Limb = { readonly top: string; readonly foot: string; readonly abduct: string; readonly second: string | null; readonly anchors: readonly string[] };

const round = (value: number, digits: number): number => Number(value.toFixed(digits));

function pathOf(asset: Asset, bone: string): string[] {
  const parents = new Map(asset.rig.bones.map((b) => [b.id, b.parent]));
  const path: string[] = [];
  for (let at: string | null | undefined = bone; at; at = parents.get(at)) path.unshift(at);
  return path;
}

/** 🦿️ The contact limbs of a clip: anchors whose bone paths continue each other share a limb; the limb starts below the deepest bone it shares with another limb (or below the root), and spreads at that first bone unless `abduct` names another bone of its path. */
export function limbsOf(asset: Asset, clip: Clip, abduct: readonly string[]): Limb[] {
  const anchors = [...new Set(clip.contacts.map((span) => span.anchor))].map((id) => asset.anchors.find((anchor) => anchor.id === id)!);
  const paths = [...new Set(anchors.map((anchor) => anchor.bone))].map((bone) => pathOf(asset, bone));
  const groups: string[][][] = [];
  for (const path of paths.sort((a, b) => a.length - b.length)) {
    const group = groups.find((g) => g[0]!.every((bone, i) => path[i] === bone));
    if (group) group.push(path);
    else groups.push([path]);
  }
  return groups.map((group) => {
    const short = group[0]!;
    let shared = 1;
    for (const other of groups) if (other !== group) { let n = 0; while (n < short.length && other[0]![n] === short[n]) n++; shared = Math.max(shared, n); }
    const chain = short.slice(Math.min(shared, short.length - 1));
    const named = chain.find((bone) => abduct.includes(bone));
    const wide = (bone: string): boolean => { const joint = asset.rig.bones.find((b) => b.id === bone)!.joint; return joint.type === "revolute" && (joint.maxDeg ?? 180) - (joint.minDeg ?? -180) >= 30 && !/^(scapula|ilium|clavicle)/.test(bone); };
    const top = named ?? chain.find(wide) ?? chain[0]!;
    const at = short.indexOf(top);
    return { top: chain[0]!, foot: short[short.length - 1]!, abduct: top, second: at + 1 < short.length - 1 ? short[at + 1]! : null, anchors: anchors.filter((anchor) => group.some((path) => path[path.length - 1] === anchor.bone)).map((anchor) => anchor.id) };
  });
}

const point = (frame: SolvedFrame, x: number, y: number, z: number): V3 => [frame.frame.o[0] + x * frame.frame.u[0] + y * frame.frame.v[0] + z * frame.frame.w[0], frame.frame.o[1] + x * frame.frame.u[1] + y * frame.frame.v[1] + z * frame.frame.w[1], frame.frame.o[2] + x * frame.frame.u[2] + y * frame.frame.v[2] + z * frame.frame.w[2]];

function solveLinear(a: number[][], b: number[]): number[] {
  const n = b.length, m = a.map((row, i) => [...row, b[i]!]);
  for (let c = 0; c < n; c++) {
    let p = c;
    for (let r = c + 1; r < n; r++) if (Math.abs(m[r]![c]!) > Math.abs(m[p]![c]!)) p = r;
    [m[c], m[p]] = [m[p]!, m[c]!];
    if (Math.abs(m[c]![c]!) < 1e-300) throw new Error("singular limb");
    for (let r = 0; r < n; r++) if (r !== c) { const f = m[r]![c]! / m[c]![c]!; for (let k = c; k <= n; k++) m[r]![k]! -= f * m[c]![k]!; }
  }
  return m.map((row, i) => row[n]! / row[i]!);
}

/** 🎯️ Solves one limb in place: the foot bone keeps the place `target` (root frame), its pitch and its roll. The unknowns are the spread of the spreading bone, the angle of every bone from it down to the foot bone and the spread of the foot bone; the step is the smallest change of the joints that removes the miss (damped least squares), and a joint that reaches its limit stays there. Returns the miss in metres. */
export function solveLimb(asset: Asset, limb: Limb, offsets: Offsets, rootAngleDeg: number, target: V3, pitch: number, roll: number): number {
  const anchor = asset.anchors.find((a) => a.id === limb.anchors[0])!;
  const path = pathOf(asset, limb.foot);
  const chain = path.slice(path.indexOf(limb.abduct)).filter((id) => asset.rig.bones.find((b) => b.id === id)!.joint.type === "revolute");
  const unknowns: [string, "angleDeg" | "abductionDeg"][] = [[limb.abduct, "abductionDeg"], ...chain.map((id) => [id, "angleDeg"] as [string, "angleDeg"]), ...(limb.foot !== limb.abduct ? [[limb.foot, "abductionDeg"] as [string, "abductionDeg"]] : [])];
  const bounds = unknowns.map(([id, channel]) => { const joint = asset.rig.bones.find((b) => b.id === id)!.joint; return channel === "angleDeg" ? [joint.minDeg ?? -Infinity, joint.maxDeg ?? Infinity] : [-45, 45]; });
  const turn = 0.2;
  const residual = (): number[] => {
    const frame = solveChain(asset.rig, offsets, { x: 0, y: 0, angleDeg: rootAngleDeg })[anchor.bone]!;
    const p = point(frame, anchor.x, anchor.y, anchor.z ?? 0);
    return [p[0] - target[0], p[1] - target[1], p[2] - target[2], turn * (frame.frame.u[1] - pitch), turn * (frame.frame.w[1] - roll)];
  };
  let r = residual();
  for (let iteration = 0; iteration < 80 && Math.hypot(...r) > 1e-11; iteration++) {
    const jac = r.map(() => unknowns.map(() => 0));
    unknowns.forEach(([bone, channel], j) => {
      const keep = offsets[bone]![channel];
      offsets[bone]![channel] = keep + 1e-4;
      const moved = residual();
      offsets[bone]![channel] = keep;
      moved.forEach((value, i) => (jac[i]![j] = (value - r[i]!) / 1e-4));
    });
    const free = unknowns.map(() => true);
    let step: number[] = [];
    for (let round = 0; round <= unknowns.length; round++) {
      const gram = r.map((_, i) => r.map((_, k) => unknowns.reduce((sum, _, j) => sum + (free[j] ? jac[i]![j]! * jac[k]![j]! : 0), i === k ? 1e-12 : 0)));
      const y = solveLinear(gram, r.map((value) => -value));
      step = unknowns.map((_, j) => (free[j] ? r.reduce((sum, _, i) => sum + jac[i]![j]! * y[i]!, 0) : 0));
      const blocked = unknowns.findIndex(([bone, channel], j) => free[j] && ((offsets[bone]![channel] <= bounds[j]![0]! + 1e-9 && step[j]! < 0) || (offsets[bone]![channel] >= bounds[j]![1]! - 1e-9 && step[j]! > 0)));
      if (blocked < 0) break;
      free[blocked] = false;
    }
    const scale = Math.min(1, 8 / Math.max(1e-12, ...step.map(Math.abs)));
    unknowns.forEach(([bone, channel], j) => (offsets[bone]![channel] = Math.max(bounds[j]![0]!, Math.min(bounds[j]![1]!, offsets[bone]![channel] + step[j]! * scale))));
    r = residual();
  }
  return Math.hypot(...r.slice(0, 3));
}

function hull(points: V2[]): V2[] {
  const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const turn = (o: V2, a: V2, b: V2): number => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (list: V2[]): V2[] => { const out: V2[] = []; for (const p of list) { while (out.length >= 2 && turn(out[out.length - 2]!, out[out.length - 1]!, p) <= 1e-15) out.pop(); out.push(p); } return out.slice(0, -1); };
  const lower = half(sorted), upper = half(sorted.reverse());
  return [...lower, ...upper];
}

/** 📌️ The point of a convex polygon (counter-clockwise, possibly a segment or a point) nearest to `p`. */
export function nearest(polygon: readonly V2[], p: V2): V2 {
  if (polygon.length === 0) return p;
  if (polygon.length === 1) return polygon[0]!;
  let inside = polygon.length > 2, best: V2 = polygon[0]!, distance = Infinity;
  polygon.forEach((a, i) => {
    const b = polygon[(i + 1) % polygon.length]!;
    const [ex, ez] = [b[0] - a[0], b[1] - a[1]];
    if (ex * (p[1] - a[1]) - ez * (p[0] - a[0]) < 0) inside = false;
    const u = Math.max(0, Math.min(1, ((p[0] - a[0]) * ex + (p[1] - a[1]) * ez) / (ex * ex + ez * ez || 1)));
    const q: V2 = [a[0] + u * ex, a[1] + u * ez], d = Math.hypot(q[0] - p[0], q[1] - p[1]);
    if (d < distance) [best, distance] = [q, d];
  });
  return inside ? p : best;
}

/** 🧮️ The state the planner reads of one instant: zero-moment point, centre of mass, and the patches in contact. */
type Instant = { readonly zmp: V2; readonly com: V3; readonly patches: readonly { readonly id: string; readonly x: number; readonly z: number; readonly length: number; readonly width: number }[]; readonly groundY: number };

function instantOf(asset: Asset, clip: Clip, timeS: number): Instant {
  const physical = evaluate(asset, { kind: "clip", clip: clip.id, timeS });
  const structure = solveStructure(physical);
  const ids = [...new Set([...physical.contacts, ...asset.structure.supports])].filter((id) => physical.anchors[id]);
  const groundY = ids.length ? ids.reduce((sum, id) => sum + physical.anchors[id]!.at.y, 0) / ids.length : 0;
  const zmp = zeroMomentPoint(structure, groundY);
  return { zmp: [zmp.x, zmp.z], com: [structure.centreOfMass.x, structure.centreOfMass.y, structure.centreOfMass.z], groundY, patches: ids.map((id) => ({ id, x: physical.anchors[id]!.at.x, z: physical.anchors[id]!.z, length: physical.anchors[id]!.anchor.footprintLengthM ?? 0, width: physical.anchors[id]!.anchor.footprintWidthM ?? 0 })) };
}

/** 📋️ The failing instants of the rule at the instants of the gate and of the measurement. */
export function failures(asset: Asset, clip: Clip, samples: number): { timeS: number; cause: string; normNm: number }[] {
  const times = [...new Set([...momentInstants(clip, samples), ...balanceInstants(clip, samples)])].sort((a, b) => a - b);
  return times.flatMap((timeS) => {
    const physical = evaluate(asset, { kind: "clip", clip: clip.id, timeS });
    const balance = momentBalanceOf(asset, timeS, physical, solveStructure(physical));
    return balance?.cause ? [{ timeS, cause: balance.cause, normNm: balance.normNm }] : [];
  });
}

/** ⚙️ The options of {@link steer}. */
export type Options = { readonly margin: number; readonly firm: number; readonly passes: number; readonly subdivide: number; readonly axes: string; readonly limit: number; readonly abduct: readonly string[]; readonly samples: number; readonly gain: number; readonly smooth: number; readonly smoothing: number; readonly log?: (line: string) => void };

/** 🧭️ The clip re-keyed so that its zero-moment point stays on its support, with the asset whose root joint opens the sway channel when the body moves sideways. */
export function steer(source: Asset, clipId: string, options: Options): { asset: Asset; clip: Clip; failing: number; report: string[] } {
  const report: string[] = [];
  const say = (line: string): void => { report.push(line); options.log?.(line); };
  const base = source.clips.find((clip) => clip.id === clipId)!;
  const root = source.rig.root;
  const sideways = options.axes.includes("z"), along = options.axes.includes("x");
  const rigged: Asset = sideways ? { ...source, rig: { ...source.rig, bones: source.rig.bones.map((bone) => (bone.id === root ? { ...bone, joint: { ...bone.joint, swayMinM: Math.min(bone.joint.swayMinM ?? 0, -options.limit), swayMaxM: Math.max(bone.joint.swayMaxM ?? 0, options.limit) } } : bone)) } } : source;
  const quasi = source.structure.dynamics === "quasi-static";
  const limbs = limbsOf(source, base, options.abduct);
  for (const limb of limbs) say(`limb ${limb.foot}: spreads at ${limb.abduct}, second ${limb.second}, anchors ${limb.anchors.join(" ")}`);
  const loop = base.loop;
  const closing = loop && Math.abs(base.keys[base.keys.length - 1]!.t - base.durationS) < 1e-9;
  const keyTimes: number[] = [];
  base.keys.forEach((key, i) => {
    keyTimes.push(key.t);
    const next = i + 1 < base.keys.length ? base.keys[i + 1]!.t : loop && !closing ? base.durationS : null;
    if (next !== null) for (let k = 1; k < options.subdivide; k++) keyTimes.push(key.t + ((next - key.t) * k) / options.subdivide);
  });
  const sampled = keyTimes.map((t) => {
    const sample = sampleClip(source, base, t);
    const offsets = Object.fromEntries(Object.entries(sample.offsets).map(([id, o]) => [id, { ...o }])) as Offsets;
    const frames = solveChain(source.rig, offsets, { x: 0, y: 0, angleDeg: sample.root.angleDeg });
    const feet = limbs.map((limb) => { const anchor = source.anchors.find((a) => a.id === limb.anchors[0])!; const frame = frames[anchor.bone]!; return { at: point(frame, anchor.x, anchor.y, anchor.z ?? 0), pitch: frame.frame.u[1], roll: frame.frame.w[1] }; });
    return { t, offsets, rootAngleDeg: sample.root.angleDeg, feet };
  });
  const original = (t: number): ClipKey => { let at = 0; base.keys.forEach((key, i) => { if (key.t <= t + 1e-12) at = i; }); return base.keys[at]!; };
  const n = Math.max(96, Math.round(base.durationS * 120));
  const grid = Array.from({ length: n }, (_, j) => (base.durationS * (loop ? j : j / (n - 1))) / (loop ? n : 1));
  const dt = grid[1]! - grid[0]!;
  const wrap = (j: number): number => (loop ? ((j % n) + n) % n : Math.max(0, Math.min(n - 1, j)));
  const natural = grid.map((t) => instantOf(source, base, t));
  const firmAt = (t: number): Set<string> => {
    const sets = [-1, -0.5, 0, 0.5, 1].map((f) => { const at = t + f * options.firm; return contactsAt(base, loop ? ((at % base.durationS) + base.durationS) % base.durationS : Math.max(0, Math.min(base.durationS, at))); });
    const firm = sets[2]!.filter((id) => sets.every((set) => set.includes(id)));
    return new Set(firm.length ? firm : sets[2]!);
  };
  const hulls = natural.map((instant, j) => {
    const firm = firmAt(grid[j]!);
    const use = instant.patches.filter((patch) => firm.has(patch.id) || source.structure.supports.includes(patch.id));
    return hull(use.flatMap((patch) => { const [l, w] = [Math.max(0, patch.length / 2 - options.margin), Math.max(0, patch.width / 2 - options.margin)]; return [[patch.x - l, patch.z - w], [patch.x + l, patch.z - w], [patch.x + l, patch.z + w], [patch.x - l, patch.z + w]] as V2[]; }));
  });
  const smooth = (values: V2[], sigma: number): V2[] => {
    const reach = Math.max(1, Math.ceil((3 * sigma) / dt));
    const weights = Array.from({ length: 2 * reach + 1 }, (_, k) => Math.exp(-0.5 * (((k - reach) * dt) / sigma) ** 2));
    const total = weights.reduce((a, b) => a + b, 0);
    return values.map((_, j) => weights.reduce<[number, number]>((sum, w, k) => { const v = values[wrap(j + k - reach)]!; return [sum[0] + (w * v[0]) / total, sum[1] + (w * v[1]) / total]; }, [0, 0]));
  };
  const height = natural.reduce((sum, instant) => sum + instant.com[1] - instant.groundY, 0) / n;
  const omega = Math.sqrt(source.structure.gravityMS2 / height);
  const reach = Math.ceil(8 / omega / dt);
  const table = (values: V2[]): V2[] => values.map((_, j) => { let x = 0, z = 0, total = 0; for (let k = -reach; k <= reach; k++) { const w = Math.exp(-omega * Math.abs(k) * dt); const v = values[wrap(j + k)]!; x += w * v[0]; z += w * v[1]; total += w; } return [x / total, z / total] as V2; });
  let shift: V2[] = grid.map(() => [0, 0]);
  let wanted: V2[] = natural.map((instant, j) => nearest(hulls[j]!, instant.zmp));
  for (let i = 0; i < options.smoothing; i++) wanted = smooth(wanted, options.smooth).map((p, j) => nearest(hulls[j]!, p));
  let best: { asset: Asset; clip: Clip; failing: number } | null = null;
  let current = natural;
  for (let pass = 0; pass <= options.passes; pass++) {
    if (pass > 0) {
      const error = wanted.map((p, j) => [along ? p[0] - current[j]!.zmp[0] : 0, sideways ? p[1] - current[j]!.zmp[1] : 0] as V2);
      const more = quasi ? error : table(error);
      shift = shift.map((s, j) => [s[0] + options.gain * more[j]![0], s[1] + options.gain * more[j]![1]] as V2);
    }
    const shiftAt = (t: number): V2 => { const f = loop ? (((t % base.durationS) + base.durationS) % base.durationS) / dt : t / dt; const j = Math.floor(f), u = f - j; const [a, b] = [shift[wrap(j)]!, shift[wrap(j + 1)]!]; return [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]; };
    let miss = 0;
    const keys: ClipKey[] = sampled.map((key) => {
      const s = shiftAt(key.t);
      const offsets = Object.fromEntries(Object.entries(key.offsets).map(([id, o]) => [id, { ...o }])) as Offsets;
      if (sideways) offsets[root]!.dz = round(key.offsets[root]!.dz + s[1], 5);
      limbs.forEach((limb, i) => { const foot = key.feet[i]!; miss = Math.max(miss, solveLimb(rigged, limb, offsets, key.rootAngleDeg, [foot.at[0] - s[0], foot.at[1], foot.at[2]], foot.pitch, foot.roll)); });
      const from = original(key.t), exact = Math.abs(from.t - key.t) < 1e-12;
      const pose = source.poses.find((p) => p.id === from.pose)!;
      const bones: Record<string, BoneOffset> = {};
      for (const bone of source.rig.bones) {
        const now = offsets[bone.id]!, was = key.offsets[bone.id]!, posed = pose.bones[bone.id] ?? {}, kept = exact ? from.bones?.[bone.id] : undefined;
        const out: Record<string, number> = { ...(kept ?? {}) };
        for (const [channel, digits] of [["angleDeg", 4], ["abductionDeg", 4], ["twistDeg", 4], ["dx", 5], ["dy", 5], ["dz", 5]] as const) {
          const changed = Math.abs(now[channel] - was[channel]) > 1e-12;
          if (changed || (!exact && Math.abs(now[channel] - ((posed as Record<string, number>)[channel] ?? 0)) > 1e-9)) out[channel] = round(now[channel], digits);
        }
        if (Object.keys(out).length) bones[bone.id] = out;
      }
      return { t: round(key.t, 6), pose: from.pose, ease: exact ? from.ease : from.ease === "step" ? "step" : "smooth", ...(Object.keys(bones).length ? { bones } : {}) } as ClipKey;
    });
    if (closing) keys[keys.length - 1] = { ...keys[keys.length - 1]!, bones: Object.fromEntries(Object.entries(keys[keys.length - 1]!.bones ?? {}).map(([id, o]) => { const first = keys[0]!.bones?.[id] ?? {}; const last = base.keys[base.keys.length - 1]!.bones?.[id], start = base.keys[0]!.bones?.[id]; const turns = (last?.angleDeg ?? 0) - (start?.angleDeg ?? 0); return [id, Math.abs(turns) > 1 ? o : { ...o, ...first }]; })) };
    const clip: Clip = { ...base, keys };
    const asset: Asset = { ...rigged, clips: rigged.clips.map((c) => (c.id === clipId ? clip : c)) };
    current = grid.map((t) => instantOf(asset, clip, t));
    const outside = current.map((instant, j) => { const q = nearest(hulls[j]!, instant.zmp); return Math.hypot(q[0] - instant.zmp[0], q[1] - instant.zmp[1]); });
    const failing = failures(asset, clip, options.samples);
    say(`pass ${pass}: limb miss ${(miss * 1000).toFixed(3)} mm, body shift along ${(Math.min(...shift.map((s) => s[0])) * 1000).toFixed(1)}..${(Math.max(...shift.map((s) => s[0])) * 1000).toFixed(1)} mm, sideways ${(Math.min(...shift.map((s) => s[1])) * 1000).toFixed(1)}..${(Math.max(...shift.map((s) => s[1])) * 1000).toFixed(1)} mm, grid instants outside the firm hull ${outside.filter((d) => d > 1e-4).length}/${n} (worst ${(Math.max(...outside) * 1000).toFixed(1)} mm), rule failing ${failing.length}${failing.length ? ` (worst ${Math.max(...failing.map((f) => f.normNm)).toFixed(2)} N·m at ${failing.reduce((a, b) => (b.normNm > a.normNm ? b : a)).timeS.toFixed(4)} s; ${failing.slice(0, 12).map((f) => `${f.timeS.toFixed(3)}${f.cause[0]}`).join(" ")})` : ""}`);
    if (best === null || failing.length < best.failing) best = { asset, clip, failing: failing.length };
    if (failing.length === 0) break;
  }
  return { ...best!, report };
}

/** ✏️ The edits that carry the named clips, the root joint and the structural model of `next` into the text of `before`. */
export function editsOf(before: Asset, next: Asset, clips: readonly string[]): { path: (string | number)[]; value: unknown }[] {
  const rootIndex = before.rig.bones.findIndex((bone) => bone.id === before.rig.root);
  const edits: { path: (string | number)[]; value: unknown }[] = [];
  for (const id of clips) {
    const index = before.clips.findIndex((clip) => clip.id === id), was = before.clips[index]! as unknown as Record<string, unknown>, now = next.clips[index]! as unknown as Record<string, unknown>;
    if (Object.keys(was).join() !== Object.keys(now).join()) edits.push({ path: ["asset", "clips", index], value: now });
    else for (const member of Object.keys(now)) if (JSON.stringify(was[member]) !== JSON.stringify(now[member])) edits.push({ path: ["asset", "clips", index, member], value: now[member] });
  }
  if (JSON.stringify(next.rig.bones[rootIndex]!.joint) !== JSON.stringify(before.rig.bones[rootIndex]!.joint)) edits.push({ path: ["asset", "rig", "bones", rootIndex, "joint"], value: next.rig.bones[rootIndex]!.joint });
  return edits;
}

if (import.meta.main) {
  const { values } = parseArgs({ options: { asset: { type: "string" }, clip: { type: "string" }, file: { type: "string" }, margin: { type: "string", default: "0.01" }, firm: { type: "string", default: "0.05" }, passes: { type: "string", default: "5" }, subdivide: { type: "string", default: "1" }, axes: { type: "string", default: "xz" }, limit: { type: "string", default: "0.15" }, abduct: { type: "string", default: "" }, samples: { type: "string", default: "9" }, gain: { type: "string", default: "1" }, smooth: { type: "string", default: "0.05" }, smoothing: { type: "string", default: "40" }, write: { type: "boolean", default: false }, out: { type: "string" } } });
  const path = values.file ?? (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).find((entry) => entry.folder === values.asset)!.path;
  const text = readFileSync(path, "utf8");
  const document = JSON.parse(text) as AssetDocument;
  const result = steer(document.asset, values.clip!, { margin: Number(values.margin), firm: Number(values.firm), passes: Number(values.passes), subdivide: Number(values.subdivide), axes: values.axes!, limit: Number(values.limit), abduct: values.abduct!.split(",").filter(Boolean), samples: Number(values.samples), gain: Number(values.gain), smooth: Number(values.smooth), smoothing: Number(values.smoothing), log: (line) => console.log(line) });
  const issues = validateAsset(result.asset);
  console.log(`${values.asset ?? path} ${values.clip}: failing ${result.failing}, validate ${issues.length} issue(s)${issues.slice(0, 8).map((issue) => `\n  ${issue.code} ${issue.path}: ${issue.message.en}`).join("")}`);
  if ((values.write || values.out) && result.failing === 0 && issues.length === 0) {
    const live = readFileSync(path, "utf8");
    if (live !== text) throw new Error("the file changed while it was keyed: run again");
    const edits = editsOf(document.asset, result.asset, [values.clip!]);
    const out = splice(text, edits, { ...document, asset: result.asset });
    writeFileSync(values.out ?? path, out);
    console.log(`written ${values.out ?? path} (${out.length - text.length} characters more)`);
  }
}
