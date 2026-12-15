/** 🧭️ Steers the zero-moment point of a clip into its support with the controls a fix names (a lean of the trunk, a shift of the body over its planted feet, a sway of the root): the smallest and smoothest change of the keys that puts the point where the ground force must act inside the hull of the loaded patches at every judged instant.
 *
 * Physics: the ground can hold the body when the point `p` at which its force must act (the zero-moment point: weight plus the inertia of every segment, `p_x = M_z / F_y`, `p_z = -M_x / F_y` about a ground point) lies in the convex hull of the patches in contact. `p` depends on the keys almost linearly (positions enter through the joint chain, accelerations through the second difference of the same positions), so the keys are found by a sequence of linearised problems: the response of `p` to every control of every key is measured by a small change of that key, and the change `δ` of all controls is the least-squares solution that is small (`weight`), smooth over the keys (`smooth`) and brings every violated hull edge back by `margin`; violated edges found in the linear prediction are added and the problem solved again, then the true response is measured and the step repeated.
 * The measurement here follows the structure solver (weights at the segment centres, d'Alembert forces from the second difference of the mass centres at the kinematic step when the asset is inertial) but skips the drawing; what applied loads add is taken once from the structure solver and kept, and the verdict is always the rule itself ({@link failing}).
 *
 * @see ./kit.ts — states, limbs, keys
 * @see ../🧰️fable-balance-moment/body.ts — the cart-table steering this replaces where it does not converge
 * @see https://doi.org/10.1142/S0219843604000083 — Vukobratović, Borovac: zero-moment point */
import type { Asset, Clip, ClipKey } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { contactsAt, sampleClip } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { KINEMATIC_STEP_S } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveChain } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { type State, failing, fresh, instantOf, judgedTimes, keyBefore, keyOf, pointOf, stateAt } from "./kit.ts";

type V2 = readonly [number, number];

/** 🎛️ A control: what one unit of it does to the state of a key (`apply` edits `state.offsets`; `base` is the state as the clip has it), how much a unit costs (`weight`, per unit), how much its change from key to key costs (`smooth`, per unit), its largest size (`limit`) and the spans of clip time in which it may act (`window`, everywhere when absent). */
export type Control = { readonly name: string; readonly apply: (state: State, value: number, base: State) => void; readonly weight: number; readonly smooth: number; readonly limit?: number; readonly window?: readonly (readonly [number, number])[] };

/** ⚙️ What {@link steer} needs: the controls, the key times (the keys of the clip when absent), the window of keys that may change, the margin inside the hull in metres, whether sideways (`z`), along (`x`), both or neither (`""`) are steered by the hull, and whether the shortfall of the rule itself is steered too (`rule`: what the wrench cone cannot hold, in metres of the weight, which also sees yaw and friction). */
export type Plan = { readonly controls: readonly Control[]; readonly times?: readonly number[]; readonly from?: number; readonly to?: number; readonly margin: number; readonly axes: string; readonly rule?: boolean; readonly passes?: number; readonly samples?: number; readonly say?: (line: string) => void; readonly after?: (state: State, base: State) => number | void };

/** 📍️ One measured instant: the zero-moment point, the vertical ground force over the weight, and the hull of the patches in contact (counter-clockwise in x, z). */
export type Measured = { readonly t: number; readonly zmp: V2; readonly load: number; readonly hull: readonly V2[] };

function hullOf(points: V2[]): V2[] {
  const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const turn = (o: V2, a: V2, b: V2): number => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (list: V2[]): V2[] => { const out: V2[] = []; for (const p of list) { while (out.length >= 2 && turn(out[out.length - 2]!, out[out.length - 1]!, p) <= 1e-15) out.pop(); out.push(p); } return out.slice(0, -1); };
  return [...half(sorted), ...half(sorted.reverse())];
}

/** 🔬️ The zero-moment point and the hull at one time of a clip, or `null` when nothing is in contact. */
export function measure(asset: Asset, clip: Clip, t: number): Measured | null {
  const wrapped = clip.loop ? ((t % clip.durationS) + clip.durationS) % clip.durationS : Math.max(0, Math.min(clip.durationS, t));
  const ids = [...new Set([...contactsAt(clip, wrapped), ...asset.structure.supports])];
  if (ids.length === 0) return null;
  const h = KINEMATIC_STEP_S, g = asset.structure.gravityMS2, inertial = asset.structure.dynamics === "inertial";
  const framesAt = (time: number) => { const sample = sampleClip(asset, clip, time); return solveChain(asset.rig, sample.offsets, sample.root); };
  const now = framesAt(t), before = inertial ? framesAt(t - h) : now, after = inertial ? framesAt(t + h) : now;
  const patches = ids.map((id) => { const anchor = asset.anchors.find((candidate) => candidate.id === id)!; return { anchor, at: pointOf(now[anchor.bone]!, anchor.x, anchor.y, anchor.z ?? 0) }; });
  const groundY = patches.reduce((sum, patch) => sum + patch.at[1], 0) / patches.length;
  let [fx, fy, fz, mx, mz, kg] = [0, 0, 0, 0, 0, 0];
  for (const bone of asset.rig.bones) {
    const mass = bone.mass;
    if (!mass || !(mass.kg > 0)) continue;
    const centre = (frames: typeof now) => pointOf(frames[bone.id]!, mass.comX, mass.comY);
    const b = centre(now), a = centre(before), c = centre(after);
    const at = mass.distribution === "uniform" && bone.lengthM > 0 ? pointOf(now[bone.id]!, bone.lengthM / 2, mass.comY) : b;
    const force: [number, number, number] = [(-mass.kg * (c[0] - 2 * b[0] + a[0])) / (h * h), -mass.kg * g - (mass.kg * (c[1] - 2 * b[1] + a[1])) / (h * h), (-mass.kg * (c[2] - 2 * b[2] + a[2])) / (h * h)];
    const r = [at[0], at[1] - groundY, at[2]];
    fx += force[0]; fy += force[1]; fz += force[2]; kg += mass.kg;
    mx += r[1]! * force[2] - r[2]! * force[1];
    mz += r[0]! * force[1] - r[1]! * force[0];
  }
  const corners = patches.flatMap(({ anchor, at }) => { const [l, w] = [(anchor.footprintLengthM ?? 0) / 2, (anchor.footprintWidthM ?? 0) / 2]; return [[at[0] - l, at[2] - w], [at[0] + l, at[2] - w], [at[0] + l, at[2] + w], [at[0] - l, at[2] + w]] as V2[]; });
  return { t, zmp: [mz / fy, -mx / fy], load: -fy / (kg * g), hull: hullOf(corners) };
}

/** 📏️ How far a measured instant leaves its hull per edge: the outward distances (positive is outside) with the outward normals, after the hull is shrunk by `margin` where it is wide enough; a hull that is a point or a segment gives the distances to it along the axes steered. */
function edges(measured: Measured, margin: number, axes: string): { n: V2; d: number }[] {
  const out: { n: V2; d: number }[] = [];
  const hull = measured.hull, p = measured.zmp;
  const slack = 0.0007 * Math.max(0, 1 / Math.max(measured.load, 0.05) - 1);
  const spanOf = (n: V2): number => Math.max(...hull.map((q) => q[0] * n[0] + q[1] * n[1])) - Math.min(...hull.map((q) => q[0] * n[0] + q[1] * n[1]));
  const add = (n: V2, a: V2): void => {
    if ((Math.abs(n[0]) > 0.999 && !axes.includes("x")) || (Math.abs(n[1]) > 0.999 && !axes.includes("z"))) return;
    const inset = Math.min(margin, 0.35 * spanOf(n));
    out.push({ n, d: (p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1] + inset - slack });
  };
  if (hull.length < 3) {
    const xs = hull.map((q) => q[0]), zs = hull.map((q) => q[1]);
    add([1, 0], [Math.max(...xs), 0]); add([-1, 0], [Math.min(...xs), 0]); add([0, 1], [0, Math.max(...zs)]); add([0, -1], [0, Math.min(...zs)]);
    return out;
  }
  hull.forEach((a, i) => {
    const b = hull[(i + 1) % hull.length]!, length = Math.hypot(b[0] - a[0], b[1] - a[1]);
    if (length < 1e-9) return;
    add([(b[1] - a[1]) / length, -(b[0] - a[0]) / length], a);
  });
  return out;
}

function solveSymmetric(a: number[][], b: number[]): number[] {
  const n = b.length, m = a.map((row, i) => [...row, b[i]!]);
  for (let c = 0; c < n; c++) {
    let p = c;
    for (let r = c + 1; r < n; r++) if (Math.abs(m[r]![c]!) > Math.abs(m[p]![c]!)) p = r;
    [m[c], m[p]] = [m[p]!, m[c]!];
    const pivot = m[c]![c]!;
    if (Math.abs(pivot) < 1e-300) continue;
    for (let r = c + 1; r < n; r++) { const f = m[r]![c]! / pivot; if (f !== 0) for (let k = c; k <= n; k++) m[r]![k]! -= f * m[c]![k]!; }
  }
  const x = new Array<number>(n).fill(0);
  for (let r = n - 1; r >= 0; r--) { let sum = m[r]![n]!; for (let k = r + 1; k < n; k++) sum -= m[r]![k]! * x[k]!; x[r] = Math.abs(m[r]![r]!) < 1e-300 ? 0 : sum / m[r]![r]!; }
  return x;
}

/** 🧭️ Re-keys the clip so that its zero-moment point stays inside its support: the clip of the asset is replaced by the re-keyed one, which is returned with the number of instants the rule still refuses, the largest value `after` returned (a limb miss) and the control values per key. */
export function steer(asset: Asset, clip: Clip, plan: Plan): { clip: Clip; failing: number; miss: number; values: number[][] } {
  const say = plan.say ?? (() => {});
  const source: Clip = { ...clip, keys: [...clip.keys] };
  const times = [...(plan.times ?? clip.keys.map((key) => key.t))];
  const bases = times.map((t) => stateAt(asset, source, t));
  const templates = times.map((t) => { const from = keyBefore(source, t); return Math.abs(from.t - t) < 1e-9 ? from : ({ ...from, ease: from.ease === "step" ? "step" : "smooth" } as ClipKey); });
  const C = plan.controls.length, K = times.length, n = K * C;
  const closing = clip.loop && Math.abs(times[K - 1]! - clip.durationS) < 1e-9, N = closing ? K - 1 : K;
  const free = times.flatMap((t, k) => plan.controls.map((control) => k < N && t >= (plan.from ?? -Infinity) - 1e-9 && t <= (plan.to ?? Infinity) + 1e-9 && (control.window === undefined || control.window.some(([a, b]) => t >= a - 1e-9 && t <= b + 1e-9))));
  const weightN = asset.rig.bones.reduce((sum, bone) => sum + (bone.mass?.kg ?? 0), 0) * asset.structure.gravityMS2;
  let values = times.map(() => plan.controls.map(() => 0));
  let miss = 0;
  const keyAt = (k: number, row: readonly number[]): ClipKey => {
    const base = bases[k]!;
    const state: State = { ...base, offsets: Object.fromEntries(Object.entries(base.offsets).map(([id, o]) => [id, { ...o }])) };
    plan.controls.forEach((control, c) => { if (row[c] !== 0) control.apply(state, row[c]!, base); });
    if (row.some((value) => value !== 0)) miss = Math.max(miss, plan.after?.(state, base) ?? 0);
    return keyOf(asset, templates[k]!, times[k]!, state.offsets);
  };
  const built = (list: ClipKey[]): { asset: Asset; clip: Clip } => { const next: Clip = { ...clip, keys: list }; return { asset: { ...asset, clips: asset.clips.map((candidate) => (candidate.id === clip.id ? next : candidate)) }, clip: next }; };
  let keys = times.map((_, k) => keyAt(k, values[k]!));
  const judged = judgedTimes(built(keys).clip, plan.samples ?? 9);
  const reach = (k: number): [number, number] => {
    const at = (i: number): number => (clip.loop ? times[((i % N) + N) % N]! + Math.floor(i / N) * clip.durationS : times[Math.max(0, Math.min(K - 1, i))]!);
    return [at(k - 2) - 2 * KINEMATIC_STEP_S, at(k + 2) + 2 * KINEMATIC_STEP_S];
  };
  const inReach = (t: number, k: number): boolean => { const [a, b] = reach(k); return clip.loop ? [-1, 0, 1].some((turn) => t + turn * clip.durationS >= a && t + turn * clip.durationS <= b) : t >= a && t <= b; };
  const relative = (m: Measured): V2 => { const cx = m.hull.reduce((sum, q) => sum + q[0], 0) / m.hull.length, cz = m.hull.reduce((sum, q) => sum + q[1], 0) / m.hull.length; return [m.zmp[0] - cx, m.zmp[1] - cz]; };
  const shortOf = (at: { asset: Asset; clip: Clip }, t: number): number => Math.min(0.5, instantOf(at.asset, at.clip, t).normNm / weightN);
  const start = built(keys);
  const bias: V2[] = judged.map((t) => {
    const mine = plan.axes === "" ? null : measure(start.asset, start.clip, t);
    if (mine === null) return [0, 0];
    const real = instantOf(start.asset, start.clip, t).zmp;
    return [real[0] - mine.zmp[0], real[1] - mine.zmp[1]];
  });
  say(`applied loads and what this measurement leaves out move the zero-moment point by up to ${(Math.max(0, ...bias.map((b) => Math.hypot(b[0], b[1]))) * 1000).toFixed(1)} mm (kept as measured at the start)`);
  const measureAt = (at: { asset: Asset; clip: Clip }, i: number): Measured | null => { const m = measure(at.asset, at.clip, judged[i]!); return m === null ? null : { ...m, zmp: [m.zmp[0] + bias[i]![0], m.zmp[1] + bias[i]![1]] }; };
  const look = (at: { asset: Asset; clip: Clip }): { measured: (Measured | null)[]; short: number[]; worst: number; count: number } => {
    const measured = plan.axes === "" ? judged.map(() => null) : judged.map((_, i) => measureAt(at, i));
    const short = plan.rule ? judged.map((t) => shortOf(at, t)) : judged.map(() => 0);
    let worst = 0, count = 0;
    judged.forEach((_, i) => {
      const m = measured[i], out = Math.max(short[i]! > 0.0005 ? short[i]! : 0, m && m.load > 0 ? Math.max(0, ...edges(m, plan.margin, plan.axes).map((edge) => edge.d)) : 0);
      if (out > 0) count++;
      worst = Math.max(worst, out);
    });
    return { measured, short, worst, count };
  };
  const passes = plan.passes ?? 6;
  for (let pass = 0; pass <= passes; pass++) {
    const now = built(keys), seen = look(now);
    type Row = { i: number; d: number; n?: V2 };
    const rows: Row[] = [];
    seen.measured.forEach((m, i) => { if (m && m.load > 0) for (const edge of edges(m, plan.margin, plan.axes)) rows.push({ i, ...edge }); });
    seen.short.forEach((value, i) => { if (value > 0.0003) rows.push({ i, d: value - 0.0003 }); });
    say(`pass ${pass}: ${seen.count} of ${judged.length} instants outside by up to ${(seen.worst * 1000).toFixed(1)} mm; controls ${plan.controls.map((control, c) => `${control.name} ${Math.min(...values.map((row) => row[c]!)).toFixed(4)}..${Math.max(...values.map((row) => row[c]!)).toFixed(4)}`).join(", ")}; limb miss ${(miss * 1000).toFixed(2)} mm`);
    if (seen.count === 0 || pass === passes) break;
    const wanted = new Set(rows.filter((row) => row.n !== undefined || row.d > 0).map((row) => row.i));
    const response: ({ zmp: V2 | null; short: number } | null)[][] = judged.map(() => new Array<{ zmp: V2 | null; short: number } | null>(n).fill(null));
    for (let k = 0; k < K; k++)
      for (let c = 0; c < C; c++) {
        if (!free[k * C + c]) continue;
        const step = 0.02 / Math.max(plan.controls[c]!.weight, 1e-9);
        const row = [...values[k]!];
        row[c] = row[c]! + step;
        const keep = miss;
        const trial = built(keys.map((key, index) => (index === k ? keyAt(k, row) : closing && k === 0 && index === K - 1 ? keyAt(K - 1, row) : key)));
        miss = keep;
        judged.forEach((t, i) => {
          if (!wanted.has(i) || !inReach(t, k)) return;
          const base = seen.measured[i] ?? null, moved = base ? measureAt(trial, i) : null;
          const [a, b] = base && moved ? [relative(base), relative(moved)] : [null, null];
          response[i]![k * C + c] = { zmp: a && b ? [(b[0] - a[0]) / step, (b[1] - a[1]) / step] : null, short: plan.rule && seen.short[i]! > 0.0003 ? (shortOf(trial, t) - seen.short[i]!) / step : 0 };
        });
      }
    const gradOf = (row: Row): number[] => response[row.i]!.map((r) => (r === null ? 0 : row.n !== undefined ? (r.zmp ? r.zmp[0] * row.n[0] + r.zmp[1] * row.n[1] : 0) : r.short));
    const grads = rows.map(gradOf), flat = values.flat();
    const active = new Set(rows.map((row, index) => (row.d > 0 ? index : -1)).filter((index) => index >= 0));
    let delta = new Array<number>(n).fill(0);
    for (let round = 0; round < 12; round++) {
      const A = Array.from({ length: n }, () => new Array<number>(n).fill(0)), rhs = new Array<number>(n).fill(0);
      for (let k = 0; k < K; k++)
        for (let c = 0; c < C; c++) {
          const j = k * C + c, control = plan.controls[c]!;
          A[j]![j]! += control.weight ** 2;
          rhs[j]! -= control.weight ** 2 * flat[j]!;
          const [p, q] = clip.loop ? [((k - 1 + N) % N) * C + c, ((k + 1) % N) * C + c] : [k > 0 ? (k - 1) * C + c : -1, k < K - 1 ? (k + 1) * C + c : -1];
          if (p < 0 || q < 0 || k >= N) continue;
          const stencil: [number, number][] = [[p, 1], [j, -2], [q, 1]], s2 = control.smooth ** 2;
          const current = stencil.reduce((sum, [index, w]) => sum + w * flat[index]!, 0);
          for (const [ia, wa] of stencil) { rhs[ia]! -= s2 * wa * current; for (const [ib, wb] of stencil) A[ia]![ib]! += s2 * wa * wb; }
        }
      const rho = 3000;
      for (const index of active) {
        const row = rows[index]!, grad = grads[index]!, nonzero = grad.map((value, j) => (value !== 0 ? j : -1)).filter((j) => j >= 0);
        for (const a of nonzero) { rhs[a]! -= rho ** 2 * grad[a]! * row.d; for (const b of nonzero) A[a]![b]! += rho ** 2 * grad[a]! * grad[b]!; }
      }
      for (let j = 0; j < n; j++) {
        if (free[j]) continue;
        for (let i = 0; i < n; i++) { A[j]![i] = 0; A[i]![j] = 0; }
        A[j]![j] = 1;
        rhs[j] = 0;
      }
      delta = solveSymmetric(A, rhs);
      if (delta.some((value) => !Number.isFinite(value))) { delta = delta.map(() => 0); break; }
      let added = 0;
      rows.forEach((row, index) => {
        if (active.has(index)) return;
        if (row.d + grads[index]!.reduce((sum, value, j) => sum + value * delta[j]!, 0) > 0) { active.add(index); added++; }
      });
      if (added === 0) break;
    }
    let taken = false;
    for (const scale of [1, 0.5, 0.25, 0.1]) {
      const next = values.map((row, k) => row.map((value, c) => { const control = plan.controls[c]!, v = value + scale * delta[k * C + c]!; return control.limit === undefined ? v : Math.max(-control.limit, Math.min(control.limit, v)); }));
      if (closing) next[K - 1] = [...next[0]!];
      const keep = miss;
      const trialKeys = times.map((_, k) => keyAt(k, next[k]!));
      const after = look(built(trialKeys));
      if (after.worst < seen.worst || after.count < seen.count) { values = next; keys = trialKeys; taken = true; break; }
      miss = keep;
    }
    if (!taken) break;
  }
  const next = fresh(asset, clip, { keys });
  return { clip: next, failing: failing(asset, next, plan.samples ?? 9).length, miss, values };
}
