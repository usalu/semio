/** 🧷️ What the three legumes of m06 share beyond the kit: crooked wood, bare leaf stalks, paired spines, swatch tables.
 * @see ../kit/🟦️.ts — the kit */
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { SeasonSwatches } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, axisSolid, cross, DOWN, len, local, mix, mul, rnd, SCALES, smooth, square, sub, sway, turn, unit, UP, type Dress, type Plant, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: Vec): [number, number, number] => [q4(p[0]), q4(p[1]), q4(p[2])];
const lengthOf = (path: readonly Vec[]): number => path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);

function resampled(path: readonly Vec[], radii: readonly number[], count: number): { path: Vec[]; radii: number[] } {
  const total = lengthOf(path);
  const out = { path: [] as Vec[], radii: [] as number[] };
  let [k, run] = [0, 0];
  for (let i = 0; i <= count; i++) {
    const want = (total * i) / count;
    while (k < path.length - 2 && run + len(sub(path[k + 1]!, path[k]!)) < want) run += len(sub(path[k + 1]!, path[k]!)), k++;
    const step = len(sub(path[k + 1]!, path[k]!));
    const t = step < 1e-9 ? 0 : Math.min(1, Math.max(0, (want - run) / step));
    out.path.push(mix(path[k]!, path[k + 1]!, t));
    out.radii.push(radii[k]! + (radii[k + 1]! - radii[k]!) * t);
  }
  return out;
}

const at = (path: readonly Vec[], f: number): Vec => {
  const i = Math.min(path.length - 2, Math.max(0, Math.floor(f)));
  return mix(path[i]!, path[i + 1]!, Math.min(1, Math.max(0, f - i)));
};

/** 〽️ Crooks grown wood the way sympodial shoots grow: every twig is cut into internodes of about `everyM` and kinked from node to node by up to `kinkM` (alternating in one plane that turns slowly by `twistDeg` a node, with `wander` of chance), stouter wood less (`stoutM` is the radius that kinks half as much). A twig keeps its fork: its foot is set on the kinked axis of its parent, so nothing comes loose; wood from the radius `roundM` on is rounded through its kinks, because a limb is sinuous where a shoot is angular, and a pinned axis that began inside the last stretch of its parent begins at its end, so that two stout pieces never lie side by side. `roots` says that no twig given sits on another (end shoots on wood that is already crooked); `bowOf` and `kinkOf` scale the bow and the kinks of single twigs by their key; `overlap` keeps a pinned axis where it begins on its parent, for pieces of one stem that overlap. */
export function crooked(twigs: readonly Twig[], spec: { readonly seed: string; readonly everyM: number; readonly kinkM: number; readonly twistDeg?: number; readonly wander?: number; readonly stoutM?: number; readonly most?: number; readonly bowM?: number; readonly pinned?: boolean; readonly roots?: boolean; readonly roundM?: number; readonly bowOf?: (key: string) => number; readonly overlap?: boolean; readonly kinkOf?: (key: string) => number }): Twig[] {
  const cut = twigs.map((t) => resampled(t.path, t.radii, Math.max(2, Math.min(spec.most ?? 16, Math.round(t.lengthM / spec.everyM)))));
  const made: (Vec[] | undefined)[] = twigs.map(() => undefined);
  const thick: number[][] = cut.map((c) => c.radii);
  const fine: number[] = twigs.map(() => 1);
  const parentOf = twigs.map((t, i) => {
    let best: { j: number; f: number; d: number } | undefined;
    if (t.order <= 1 || spec.roots === true) return best;
    twigs.forEach((other, j) => {
      if (j === i || other.order !== t.order - 1) return;
      const path = cut[j]!.path;
      for (let k = 0; k < path.length - 1; k++) {
        const seg = sub(path[k + 1]!, path[k]!);
        const u = Math.min(1, Math.max(0, ((t.path[0]![0] - path[k]![0]) * seg[0] + (t.path[0]![1] - path[k]![1]) * seg[1] + (t.path[0]![2] - path[k]![2]) * seg[2]) / Math.max(1e-12, seg[0] ** 2 + seg[1] ** 2 + seg[2] ** 2)));
        const d = len(sub(t.path[0]!, add(path[k]!, mul(seg, u))));
        if (best === undefined || d < best.d) best = { j, f: k + u, d };
      }
    });
    if (best === undefined || best.d >= 0.25) return undefined;
    const last = cut[best.j]!.path.length - 1;
    return spec.pinned === true && spec.overlap !== true && best.f > last - 1 ? { ...best, f: last } : best;
  });
  const order = twigs.map((_, i) => i).sort((a, b) => twigs[a]!.order - twigs[b]!.order);
  for (const i of order) {
    const t = twigs[i]!;
    const { path, radii } = cut[i]!;
    const parent = parentOf[i];
    const shift = parent === undefined || made[parent.j] === undefined ? ([0, 0, 0] as Vec) : sub(at(made[parent.j]!, parent.f * fine[parent.j]!), t.path[0]!);
    const axis = unit(sub(path[path.length - 1]!, path[0]!));
    let side = turn(square(axis, UP), axis, rnd(`${spec.seed}/${t.key}/plane`) * 6.283);
    made[i] = path.map((p, k) => {
      if (k === 0) return add(p, shift);
      side = turn(side, axis, ((spec.twistDeg ?? 25) * Math.PI) / 180 * sway(`${spec.seed}/${t.key}/${k}/twist`));
      const soft = ((spec.stoutM ?? 0.03) / ((spec.stoutM ?? 0.03) + radii[k]!)) * (spec.kinkOf?.(t.key) ?? 1);
      const wander = spec.wander ?? 0.5;
      const amount = spec.kinkM * soft * 2 * ((k % 2 === 0 ? 1 : -1) * (1 - wander) * (0.6 + 0.4 * rnd(`${spec.seed}/${t.key}/${k}/a`)) + wander * sway(`${spec.seed}/${t.key}/${k}/w`)) * (k === path.length - 1 ? 0.5 : 1);
      return add(add(p, shift), add(mul(side, amount), mul(cross(axis, side), spec.kinkM * soft * 0.5 * sway(`${spec.seed}/${t.key}/${k}/o`))));
    });
    const bow = (spec.bowM ?? 0) * Math.min(1, t.lengthM / 3) * (spec.bowOf?.(t.key) ?? 1);
    if (bow > 0) {
      const lean = turn(square(axis, UP), axis, rnd(`${spec.seed}/${t.key}/bow`) * 6.283);
      const [a, b] = [0.5 + 0.5 * rnd(`${spec.seed}/${t.key}/bow-a`), sway(`${spec.seed}/${t.key}/bow-b`)];
      made[i] = made[i]!.map((p, k) => { const u = k / (path.length - 1); return add(p, add(mul(lean, bow * a * Math.sin(Math.PI * u)), mul(cross(axis, lean), bow * 0.7 * b * Math.sin(2 * Math.PI * u)))); });
    }
    if (spec.pinned === true) {
      const off = sub(made[i]![path.length - 1]!, add(path[path.length - 1]!, shift));
      made[i] = made[i]!.map((p, k) => sub(p, mul(off, k / (path.length - 1))));
    }
    if (spec.roundM !== undefined && radii[0]! >= spec.roundM && path.length > 2) {
      const rounded = smooth(made[i]!, radii, (path.length - 1) * 3);
      [made[i], thick[i], fine[i]] = [rounded.path, rounded.values, 3];
    }
  }
  return twigs.map((t, i) => ({ ...t, path: made[i]!, radii: thick[i]!, lengthM: lengthOf(made[i]!) }));
}

const foot = (site: Site): Vec => {
  const side = sub(site.out, mul(site.axis, dot3(site.out, site.axis)));
  return len(side) < 1e-3 ? site.p : add(site.p, mul(unit(side), site.r * 0.6));
};
const dot3 = (a: Vec, b: Vec): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** 🥢️ Bare leaf stalks (the rachis that stays when the leaflets have fallen): one slender capsule of `lengthM` a place, drooping by `droop`. */
export function stalks(plant: Plant, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly radiusM: number; readonly droop: number }): VolumeSolid[] {
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const d = unit(add(add(mul(site.out, 1 - spec.droop), mul(DOWN, spec.droop)), [sway(`${site.key}/sx`) * 0.15, 0, sway(`${site.key}/sz`) * 0.15]));
    const length = spec.lengthM * (0.7 + 0.6 * rnd(`${site.key}/stalk`));
    return { id: `${spec.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: spec.material, role: spec.role ?? "body", tone: spec.tone, slender: true, kind: "capsule", p0: v4(local(frame, site.p)), p1: v4(local(frame, add(foot(site), mul(d, length)))), r0: q4(spec.radiusM), r1: q4(spec.radiusM * 0.7) } as VolumeSolid;
  });
}

/** 🗡️ Paired stipular spines: at every place one slender spindle of twice `lengthM` through the twig, square to it. */
export function spines(plant: Plant, sites: readonly Site[], spec: Dress & { readonly lengthM: number; readonly radiusM: number }): VolumeSolid[] {
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const across = unit(cross(site.axis, site.out));
    const reach = site.r + spec.lengthM;
    return { id: `${spec.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: spec.material, role: spec.role ?? "body", tone: spec.tone, slender: true, kind: "loft", sections: [-1, 0, 1].map((s) => ({ at: v4(local(frame, add(add(site.p, mul(across, reach * s)), mul(site.axis, s === 0 ? 0 : -spec.lengthM * 0.25)))), rx: q4(s === 0 ? spec.radiusM : spec.radiusM * 0.35), ry: q4(s === 0 ? spec.radiusM : spec.radiusM * 0.35) })), capStart: true, capEnd: true } as VolumeSolid;
  });
}

/** 🎭️ Swatches from one table: material → [aquarell, futuristic, goofy, manga, retro]. */
export function swatches(table: Readonly<Record<Slug, readonly [string, string, string, string, string]>>): SeasonSwatches {
  const styles = ["aquarell", "futuristic", "goofy", "manga", "retro"] as const;
  return Object.fromEntries(styles.map((style, k) => [style, Object.fromEntries(Object.entries(table).map(([material, row]) => [material, row[k]!]))])) as SeasonSwatches;
}

/** 🪵️ Replaces straight wood of the asset by crooked wood on the same bones: the axes `pick` chooses are bowed and kinked between their fixed ends (`orderOf` 1 for a limb, 2 for wood that sits on such a limb and follows it). Returns the plant with the new axes as its wood, so that {@link grow} starts from them, and the solids per scale for a part that stands in for the hidden tissue. Wood that `pointed` names ends blunt in the asset and is drawn out to a point. */
export function recrooked(plant: Plant, pick: (wood: Wood) => boolean, orderOf: (wood: Wood) => number, dress: Dress, spec: Readonly<Record<Scale, { readonly everyM: number; readonly kinkM: number; readonly bowM: number }>>, seed: string, pointed: (wood: Wood) => boolean = () => false): { readonly plant: Plant; readonly solids: Readonly<Record<Scale, VolumeSolid[]>> } {
  const levels = { ...plant.levels };
  const solids = {} as Record<Scale, VolumeSolid[]>;
  for (const scale of SCALES) {
    const level = plant.levels[scale];
    const chosen = level.wood.filter(pick);
    const bent = crooked(chosen.map((w) => ({ key: w.id, bone: w.bone, order: orderOf(w), path: w.path, radii: w.radii, lengthM: lengthOf(w.path) })), { seed, ...spec[scale], twistDeg: 40, wander: 0.5, stoutM: 0.08, most: 14, pinned: true, roundM: 0 });
    const made: Wood[] = chosen.map((w, i) => ({ ...w, id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, path: bent[i]!.path, radii: pointed(w) ? bent[i]!.radii.map((r, k, all) => Math.max(level.featureM / 2, r * (1 - (0.8 * k) / (all.length - 1)))) : bent[i]!.radii }));
    solids[scale] = made.map((w, i) => axisSolid(plant, w.bone, w.path, w.radii, dress, i + 1));
    levels[scale] = { ...level, wood: [...level.wood.filter((w) => !pick(w)), ...made] };
  }
  return { plant: { ...plant, levels }, solids };
}

/** 🔬️ The twigs whose foot lies further than `gapM` from every other axis: what would hang in the air. */
export function loose(wood: readonly Wood[], twigs: readonly Twig[], gapM = 0.004): string[] {
  const axes = [...wood.map((w) => ({ key: w.id, path: w.path, radii: w.radii })), ...twigs];
  return twigs.flatMap((t, n) => {
    let best = { d: Infinity, key: "" };
    for (const s of axes) {
      if (s.key === t.key) continue;
      for (let i = 0; i < s.path.length - 1; i++) {
        const seg = sub(s.path[i + 1]!, s.path[i]!);
        const u = Math.min(1, Math.max(0, dot3(sub(t.path[0]!, s.path[i]!), seg) / Math.max(1e-12, dot3(seg, seg))));
        const d = len(sub(t.path[0]!, add(s.path[i]!, mul(seg, u)))) - s.radii[i]!;
        if (d < best.d) best = { d, key: s.key };
      }
    }
    return best.d > gapM ? [`twig-${n + 1} ${t.key} order ${t.order} gap ${best.d.toFixed(3)} to ${best.key}`] : [];
  });
}

/** 🪝️ Spurs: at every place a short stubby side shoot of about `lengthM` that leaves as the place points, sags by `sag` and carries the organs of a spur-bearing climber or fruit tree at its tip. */
export function spurs(sites: readonly Site[], spec: { readonly lengthM: number; readonly radiusM: number; readonly sag: number }): Twig[] {
  return sites.map((site) => {
    const length = spec.lengthM * (0.7 + 0.6 * rnd(`${site.key}/spur`));
    const d = unit(add(site.out, mul(DOWN, spec.sag * rnd(`${site.key}/sag`))));
    const mid = add(site.p, mul(d, length * 0.5));
    const path = [site.p, add(mid, mul(square(d, UP), length * 0.12 * sway(`${site.key}/crook`))), add(add(site.p, mul(d, length)), mul(DOWN, spec.sag * length * 0.2))];
    return { key: `${site.key}/spur`, bone: site.bone, order: site.order + 1, path, radii: [spec.radiusM, spec.radiusM * 0.9, spec.radiusM * 0.85], lengthM: lengthOf(path) };
  });
}
