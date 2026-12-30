/** 🌲️ Conifer helpers of modeller m09 on top of the season kit: the true surfaces of the crown polyhedra as places for organs, snow lying on them, and the swatches of the five styles.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import type { Quaternion, Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, cross, dot, exposure, len, local, mul, rnd, sub, unit, world, type Dress, type Plant, type Scale, type Site, type Vec } from "../kit/🟦️.ts";

const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const spin = (q: Quaternion, v: Vec): Vec => {
  const u: Vec = [q[0], q[1], q[2]];
  const t = mul(cross(u, v), 2);
  return add(add(v, mul(t, q[3])), cross(u, t));
};

/** 🧊️ A crown polyhedron in the world: its points, triangles (wound outwards), area per triangle, centre and reach from the plumb line through the centre. */
export type Hull = { readonly id: Slug; readonly bone: Slug; readonly material: Slug; readonly points: readonly Vec[]; readonly triangles: readonly (readonly [number, number, number])[]; readonly areas: readonly number[]; readonly area: number; readonly centre: Vec; readonly reach: number; readonly lo: Vec; readonly hi: Vec };

/** 📦️ Every polyhedron of a scale that `pick` takes, in the world rest frame. */
export function hulls(plant: Plant, scale: Scale, pick: (solid: VolumeSolid) => boolean): Hull[] {
  const volume = plant.asset.volumes[`${scale}`];
  const body = volume.status === "authored" ? volume.body : [];
  return body.filter((s) => s.kind === "polyhedron" && pick(s)).map((s) => {
    if (s.kind !== "polyhedron") throw new Error("no polyhedron");
    const frame = plant.frames[s.bone]!;
    const t = s.transform;
    const k = t?.scale ?? [1, 1, 1];
    const points = s.vertices.map((p) => {
      const scaled: Vec = [p[0] * k[0], p[1] * k[1], p[2] * k[2]];
      return world(frame, add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]));
    });
    const volumeOf = s.triangles.reduce((sum, [a, b, c]) => sum + dot(points[a]!, cross(points[b]!, points[c]!)), 0);
    const triangles = s.triangles.map(([a, b, c]) => (volumeOf >= 0 ? [a, b, c] : [a, c, b]) as [number, number, number]);
    const areas = triangles.map(([a, b, c]) => len(cross(sub(points[b]!, points[a]!), sub(points[c]!, points[a]!))) / 2);
    const lo = [0, 1, 2].map((i) => Math.min(...points.map((p) => p[i]!))) as unknown as Vec;
    const hi = [0, 1, 2].map((i) => Math.max(...points.map((p) => p[i]!))) as unknown as Vec;
    const centre = mul(add(lo, hi), 0.5);
    return { id: s.id, bone: s.bone, material: s.material, points, triangles, areas, area: areas.reduce((x, y) => x + y, 0), centre, reach: Math.max(...points.map((p) => Math.hypot(p[0] - centre[0], p[2] - centre[2]))), lo, hi };
  });
}

/** 📍️ A place on the surface of a crown polyhedron: `normal` points out of it, `rim` is 0 on the plumb line through its centre and 1 at its widest, `height` 0 at its lowest point and 1 at its highest. */
export type Spot = Site & { readonly normal: Vec; readonly hull: Slug; readonly rim: number; readonly height: number };

/** 🎯️ Places spread evenly by area over the surfaces of hulls: `perM2` of them a square metre (at least `least` a hull), each from a hash of the hull id and its number. */
export function spots(plant: Plant, all: readonly Hull[], spec: { readonly seed: string; readonly perM2: number; readonly least?: number; readonly most?: number }): Spot[] {
  const made: Spot[] = [];
  for (const h of all) {
    const count = Math.min(spec.most ?? 1e9, Math.max(spec.least ?? 0, Math.round(h.area * spec.perM2)));
    const steps: number[] = [];
    h.areas.reduce((sum, a, i) => (steps[i] = sum + a), 0);
    for (let i = 0; i < count; i++) {
      const key = `${spec.seed}/${h.id}/${i}`;
      const at = rnd(`${key}/t`) * h.area;
      let lo = 0;
      let hi = steps.length - 1;
      while (lo < hi) { const mid = (lo + hi) >> 1; if (steps[mid]! < at) lo = mid + 1; else hi = mid; }
      const [a, b, c] = h.triangles[lo]!.map((k) => h.points[k]!) as [Vec, Vec, Vec];
      let [u, v] = [rnd(`${key}/u`), rnd(`${key}/v`)];
      if (u + v > 1) [u, v] = [1 - u, 1 - v];
      const p = add(a, add(mul(sub(b, a), u), mul(sub(c, a), v)));
      const normal = unit(cross(sub(b, a), sub(c, a)));
      made.push({ key, p, axis: normal, out: normal, r: 0, bone: h.bone, order: 1, exposure: exposure(plant, p), normal, hull: h.id, rim: Math.hypot(p[0] - h.centre[0], p[2] - h.centre[2]) / Math.max(h.reach, 1e-6), height: (p[1] - h.lo[1]) / Math.max(h.hi[1] - h.lo[1], 1e-6) });
    }
  }
  return made;
}

/** ↗️ A place with another direction for its organ; the foot stays. */
export const aimed = <S extends Site>(site: S, d: Vec): S => ({ ...site, axis: unit(d), out: unit(d) });

/** ❄️ Snow on a crown polyhedron: the polyhedron itself, drawn in by `shrink` towards the plumb line through its centre and lifted by `depthM`, so that it stands proud on top and hides inside elsewhere. */
export function cap(plant: Plant, h: Hull, dress: Dress, n: number, depthM: number, shrink = 0.93): VolumeSolid {
  const frame = plant.frames[h.bone]!;
  const vertices = h.points.map((p) => local(frame, [h.centre[0] + (p[0] - h.centre[0]) * shrink, p[1] + depthM, h.centre[2] + (p[2] - h.centre[2]) * shrink]).map(q4) as unknown as [number, number, number]);
  return { id: `${dress.prefix}-${String(n).padStart(3, "0")}`, bone: h.bone, material: dress.material, role: dress.role ?? "body", tone: dress.tone, kind: "polyhedron", vertices, triangles: h.triangles.map((t) => [...t] as [number, number, number]) };
}

/** 🎨️ The kind of colour a seasonal material is, for choosing its swatch in every style. */
export type Hue = "green" | "fresh" | "yellow" | "red" | "pink" | "brown" | "dark" | "snow";
const SWATCH: Record<string, Record<Hue, string>> = {
  goofy: { green: "grass", fresh: "grass", yellow: "sunflower", red: "cherry", pink: "cherry", brown: "shade", dark: "ink", snow: "cream" },
  aquarell: { green: "sap-green", fresh: "sap-green-pale", yellow: "yellow-ochre", red: "alizarin", pink: "alizarin-pale", brown: "burnt-sienna", dark: "sepia", snow: "paper" },
  manga: { green: "black", fresh: "tone-light", yellow: "tone-light", red: "tone-dark", pink: "tone-light", brown: "tone-dark", dark: "black", snow: "white" },
  futuristic: { green: "visor", fresh: "holo", yellow: "glow", red: "magenta", pink: "magenta", brown: "hull", dark: "hull-deep", snow: "hull-lift" },
  retro: { green: "teal-flat", fresh: "mustard-flat", yellow: "mustard", red: "burnt-orange", pink: "burnt-orange-flat", brown: "burnt-orange-flat", dark: "brown-black", snow: "cream" },
};
/** 🖌️ The swatches of the five styles for seasonal materials by their {@link Hue}. */
export const swatches = (hues: Readonly<Record<Slug, Hue>>): Record<string, Record<Slug, string>> => Object.fromEntries(Object.entries(SWATCH).map(([style, by]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, by[hue]]))]));

/** 🦴️ The centre line of a limb polyhedron that runs outwards from the stem: its points binned by their distance from the plumb line through the origin, each bin's centroid and its mean distance square to the run. */
export function axisOf(h: Hull, bins = 6): { readonly path: Vec[]; readonly radii: number[] } {
  const rho = (p: Vec): number => Math.hypot(p[0], p[2]);
  const [lo, hi] = [Math.min(...h.points.map(rho)), Math.max(...h.points.map(rho))];
  const groups = Array.from({ length: bins }, (_, i) => h.points.filter((p) => { const k = Math.min(bins - 1, Math.floor(((rho(p) - lo) / Math.max(hi - lo, 1e-9)) * bins)); return k === i; })).filter((g) => g.length >= 3);
  const path = groups.map((g) => mul(g.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / g.length));
  const run = unit(sub(path[path.length - 1]!, path[0]!));
  const radii = groups.map((g, i) => g.reduce((sum, p) => { const d = sub(p, path[i]!); return sum + len(sub(d, mul(run, dot(d, run)))); }, 0) / g.length);
  return { path, radii };
}
