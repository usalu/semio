/** 🪵️ Helpers of modeller m03 on top of the season kit: reading wood that the asset draws as swept polyhedron tubes as true axes.
 * @see ../kit/🟦️.ts — the kit */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, cross, len, mul, readPlant, SCALES, sub, world, type Frame, type Level, type Plant, type Scale, type Vec, type Wood } from "../kit/🟦️.ts";

const spin = (q: readonly number[], v: Vec): Vec => {
  const u: Vec = [q[0]!, q[1]!, q[2]!];
  const t = mul(cross(u, v), 2);
  return add(add(v, mul(t, q[3]!)), cross(u, t));
};

const placed = (solid: VolumeSolid, frame: Frame, p: Vec): Vec => {
  const t = solid.transform;
  const s = t?.scale ?? [1, 1, 1];
  const scaled: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]];
  return world(frame, add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]));
};

/** 🧵️ The axis of a polyhedron that is a tube: where it is swept from rings of equal size (the first triangle names the ring size), the ring centres and mean ring radii; else the centres and mean radii of slices across its principal axis. Nothing for other solids. */
export function tubeAxis(solid: VolumeSolid, frame: Frame): { readonly path: Vec[]; readonly radii: number[] } | undefined {
  if (solid.kind !== "polyhedron") return undefined;
  const points = solid.vertices.map((v) => placed(solid, frame, v as Vec));
  const mean = (set: readonly Vec[]): Vec => mul(set.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / set.length);
  const n = solid.triangles[0]?.[2] ?? 0;
  const rings = Math.floor(points.length / Math.max(n, 1));
  if (n >= 5 && rings >= 2 && points.length - rings * n <= 2) {
    const centres = Array.from({ length: rings }, (_, k) => mean(points.slice(k * n, (k + 1) * n)));
    const radii = centres.map((c, k) => points.slice(k * n, (k + 1) * n).reduce((sum, p) => sum + len(sub(p, c)), 0) / n);
    const round = centres.every((c, k) => {
      const d = sub(centres[Math.min(k + 1, rings - 1)]!, centres[Math.max(k - 1, 0)]!);
      const along = len(d) < 1e-9 ? 1 : 1 / len(d);
      return points.slice(k * n, (k + 1) * n).every((p) => Math.abs(len(sub(p, c)) - radii[k]!) <= 0.3 * radii[k]! + 1e-6 && Math.abs((sub(p, c)[0] * d[0] + sub(p, c)[1] * d[1] + sub(p, c)[2] * d[2]) * along) <= 0.6 * radii[k]! + 1e-6);
    });
    if (round) return { path: centres, radii };
  }
  const centre = mean(points);
  let axis: Vec = [0.577, 0.577, 0.577];
  for (let i = 0; i < 40; i++) {
    const next = points.reduce((sum, p) => { const d = sub(p, centre); return add(sum, mul(d, d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2])); }, [0, 0, 0] as Vec);
    axis = len(next) < 1e-12 ? axis : mul(next, 1 / len(next));
  }
  if (axis[1] < 0) axis = mul(axis, -1);
  const ts = points.map((p) => { const d = sub(p, centre); return d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2]; });
  const [lo, hi] = [Math.min(...ts), Math.max(...ts)];
  const bins = Math.max(2, Math.min(6, Math.round(points.length / 10)));
  const path: Vec[] = [];
  const radii: number[] = [];
  for (let k = 0; k < bins; k++) {
    const inside = points.filter((_, i) => { const u = ((ts[i]! - lo) / Math.max(hi - lo, 1e-9)) * bins; return u >= k - 0.25 && u <= k + 1.25; });
    if (inside.length < 3) continue;
    const c = mean(inside);
    const t = lo + ((k + 0.5) / bins) * (hi - lo);
    const on = add(c, mul(axis, t - ((c[0] - centre[0]) * axis[0] + (c[1] - centre[1]) * axis[1] + (c[2] - centre[2]) * axis[2])));
    const reach = inside.map((p) => { const d = sub(p, on); return len(sub(d, mul(axis, d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2]))); });
    path.push(k === 0 ? add(on, mul(axis, -(hi - lo) / bins / 2)) : k === bins - 1 ? add(on, mul(axis, (hi - lo) / bins / 2)) : on);
    radii.push(reach.reduce((sum, r) => sum + r, 0) / reach.length);
  }
  return path.length < 2 ? undefined : { path, radii };
}

/** 🌳️ {@link readPlant}, with every wood solid that is a swept polyhedron tube read as its true axis (the kit reads a polyhedron as the long axis of its box). `skip` leaves out wood by id. */
export function readTubes(id: string, skip: (id: string) => boolean = () => false): Plant {
  const plant = readPlant(id);
  const levels = Object.fromEntries(SCALES.map((scale) => {
    const level = plant.levels[scale];
    const volume = plant.asset.volumes[`${scale}`];
    const body = new Map((volume.status === "authored" ? volume.body : []).map((s) => [s.id, s]));
    const wood: Wood[] = level.wood.filter((w) => !skip(w.id)).map((w) => {
      const axis = tubeAxis(body.get(w.id)!, plant.frames[w.bone]!);
      if (axis === undefined) return w;
      const thin = axis.radii[0]! < axis.radii[axis.radii.length - 1]! * 0.8 && !w.id.startsWith("root");
      return thin ? { ...w, path: axis.path.slice().reverse(), radii: axis.radii.slice().reverse() } : { ...w, ...axis };
    });
    return [scale, { ...level, wood } satisfies Level];
  })) as unknown as Record<Scale, Level>;
  return { ...plant, levels };
}

/** 🎭️ The swatches of a season from one row a material: [aquarell, futuristic, goofy, manga, retro]. */
export const swatchTable = (rows: Readonly<Record<string, readonly [string, string, string, string, string]>>): Record<"aquarell" | "futuristic" | "goofy" | "manga" | "retro", Record<string, string>> => Object.fromEntries((["aquarell", "futuristic", "goofy", "manga", "retro"] as const).map((style, i) => [style, Object.fromEntries(Object.entries(rows).map(([material, row]) => [material, row[i]!]))])) as Record<"aquarell" | "futuristic" | "goofy" | "manga" | "retro", Record<string, string>>;

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;

/** 🕯️ Bodies of revolution standing on places: one solid a place from a `profile` of [share of the length, share of the half width] pairs, `lengthM` long and `widthM` wide, along the direction the place points turned towards the sky by `upright` (0..1), its foot sunk in the twig. `vary` spreads the size by that share. */
export function spindles(plant: Plant, sites: readonly { readonly key: string; readonly p: Vec; readonly out: Vec; readonly bone: string }[], spec: { readonly material: string; readonly tone: number; readonly prefix: string; readonly lengthM: number; readonly widthM: number; readonly upright: number; readonly profile: readonly (readonly [number, number])[]; readonly vary?: number }): VolumeSolid[] {
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const d = add(mul(site.out, 1 - spec.upright), [0, spec.upright, 0]);
    const n = len(d) < 1e-9 ? ([0, 1, 0] as Vec) : mul(d, 1 / len(d));
    const size = 1 + (spec.vary ?? 0) * (hash(`${site.key}/size`) * 2 - 1);
    const o = sub(site.p, mul(n, 0.012));
    const [lo, ld] = [sub(o, frame.o), n];
    const at = (v: Vec): [number, number, number] => [q4(v[0] * frame.u[0] + v[1] * frame.u[1] + v[2] * frame.u[2]), q4(v[0] * frame.v[0] + v[1] * frame.v[1] + v[2] * frame.v[2]), q4(v[0] * frame.w[0] + v[1] * frame.w[1] + v[2] * frame.w[2])];
    return { id: `${spec.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: spec.material, role: "body", tone: spec.tone, kind: "revolve", profile: spec.profile.map(([a, r]) => [q4(a * spec.lengthM * size), q4((r * spec.widthM * size) / 2)] as [number, number]), axis: at(ld), origin: at(lo) } as VolumeSolid;
  });
}

const hash = (key: string): number => {
  let h = 0x811c9dc5;
  for (let i = 0; i < key.length; i++) h = Math.imul(h ^ key.charCodeAt(i), 0x01000193);
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b);
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};

/** 🪜️ A plant whose wood at every scale is `keep` of its own plus grown twigs taken as wood: the start of a second {@link grow} pass (a scaffold first, the shoots on it after). */
export function onto(plant: Plant, twigs: Readonly<Record<Scale, readonly { readonly key: string; readonly bone: string; readonly path: readonly Vec[]; readonly radii: readonly number[] }[]>>, material: string, keep: (wood: Wood) => boolean = () => true): Plant {
  const levels = Object.fromEntries(SCALES.map((scale) => [scale, { ...plant.levels[scale], wood: [...plant.levels[scale].wood.filter(keep), ...twigs[scale].map((t, i): Wood => ({ id: `scaffold-${i}`, bone: t.bone, material, path: t.path, radii: t.radii }))] } satisfies Level])) as unknown as Record<Scale, Level>;
  return { ...plant, levels };
}
