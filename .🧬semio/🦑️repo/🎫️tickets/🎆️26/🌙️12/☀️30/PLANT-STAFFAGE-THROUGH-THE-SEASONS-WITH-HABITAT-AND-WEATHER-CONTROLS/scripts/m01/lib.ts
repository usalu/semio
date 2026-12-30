/** 🌳️ Helpers of modeller m01 (beech and oaks) on top of the season kit: the true centre lines of limbs authored as polyhedra, and the swatches of the five styles.
 *
 * @see ../kit/🟦️.ts — the kit
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { Quaternion, Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, cross, dot, len, mul, rnd, SCALES, sub, unit, world, type Frame, type Level, type Plant, type Scale, type Vec, type Wood } from "../kit/🟦️.ts";

const spin = (q: Quaternion, v: Vec): Vec => {
  const u: Vec = [q[0], q[1], q[2]];
  const t = mul(cross(u, v), 2);
  return add(add(v, mul(t, q[3])), cross(u, t));
};

function placed(solid: VolumeSolid, frame: Frame, p: Vec): Vec {
  const t = solid.transform;
  const s = t?.scale ?? [1, 1, 1];
  const scaled: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]];
  return world(frame, add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]));
}

/** 🧭️ The direction of the largest spread of points (power iteration on their covariance). */
function principal(points: readonly Vec[]): Vec {
  const mean = mul(points.reduce((s, p) => add(s, p), [0, 0, 0] as Vec), 1 / points.length);
  let axis: Vec = unit(sub(points.reduce((far, p) => (len(sub(p, mean)) > len(sub(far, mean)) ? p : far), points[0]!), mean));
  for (let i = 0; i < 24; i++) axis = unit(points.reduce((s, p) => add(s, mul(sub(p, mean), dot(sub(p, mean), axis))), [0, 0, 0] as Vec));
  return axis;
}

/** 🪵️ The centre line of a limb authored as a polyhedron: the mesh is cut square to its principal axis every `everyM`, each cut gives the centre and mean radius of the edge crossings; the two ends are the extreme vertices with the radius of the nearest cut. Runs from the end nearer `towards` (the stem) to the other. */
export function centreLine(solid: VolumeSolid & { readonly kind: "polyhedron" }, frame: Frame, towards: Vec, everyM = 0.35): { readonly path: Vec[]; readonly radii: number[] } {
  const points = solid.vertices.map((v) => placed(solid, frame, v as Vec));
  const axis = principal(points);
  const along = points.map((p) => dot(p, axis));
  const [lo, hi] = [Math.min(...along), Math.max(...along)];
  const cuts = Math.max(2, Math.min(12, Math.round((hi - lo) / everyM)));
  const edges = new Map<string, readonly [number, number]>();
  for (const t of solid.triangles) for (const [a, b] of [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] as const) edges.set(a < b ? `${a}.${b}` : `${b}.${a}`, [a, b]);
  const path: Vec[] = [];
  const radii: number[] = [];
  for (let i = 0; i < cuts; i++) {
    const at = lo + ((i + 0.5) / cuts) * (hi - lo);
    const crossings: Vec[] = [];
    for (const [a, b] of edges.values()) {
      const [ta, tb] = [along[a]!, along[b]!];
      if ((ta - at) * (tb - at) < 0) crossings.push(add(points[a]!, mul(sub(points[b]!, points[a]!), (at - ta) / (tb - ta))));
    }
    if (crossings.length < 3) continue;
    const centre = mul(crossings.reduce((s, p) => add(s, p), [0, 0, 0] as Vec), 1 / crossings.length);
    path.push(centre);
    radii.push(crossings.reduce((s, p) => s + len(sub(p, centre)), 0) / crossings.length);
  }
  if (path.length === 0) return { path: [points[along.indexOf(lo)]!, points[along.indexOf(hi)]!], radii: [0.01, 0.01] };
  const first = add(path[0]!, mul(axis, lo - dot(path[0]!, axis)));
  const last = add(path.at(-1)!, mul(axis, hi - dot(path.at(-1)!, axis)));
  const line = { path: [first, ...path, last], radii: [radii[0]!, ...radii, radii.at(-1)!] };
  return len(sub(first, towards)) <= len(sub(last, towards)) ? line : { path: line.path.reverse(), radii: line.radii.reverse() };
}

/** 🌲️ The plant with every polyhedron of its wood read as a true centre line instead of the long axis of its box; `stem` is the world point the limbs leave from (default the crown axis at mid height). */
export function tubed(plant: Plant, stem?: (wood: Wood) => Vec): Plant {
  const levels = Object.fromEntries(SCALES.map((scale) => {
    const level = plant.levels[scale];
    const volume = plant.asset.volumes[`${scale}`];
    const body = new Map((volume.status === "authored" ? volume.body : []).map((s) => [s.id, s]));
    const wood = level.wood.map((w): Wood => {
      const solid = body.get(w.id);
      if (solid === undefined || solid.kind !== "polyhedron") return w;
      const mid = mul(add(w.path[0]!, w.path.at(-1)!), 0.5);
      return { ...w, ...centreLine(solid, plant.frames[w.bone]!, stem?.(w) ?? [plant.crown.centre[0], Math.min(mid[1], plant.crown.centre[1]) - 2, plant.crown.centre[2]]) };
    });
    return [scale, { ...level, wood } satisfies Level];
  })) as unknown as Record<Scale, Level>;
  return { ...plant, levels };
}

/** 🖍️ What a seasonal or asset material is to a style that paints with a few swatches. */
export type Hue = "bark" | "bark-pale" | "wood" | "green" | "green-pale" | "yellow" | "straw" | "orange" | "copper" | "red" | "pink" | "brown" | "dark" | "snow";
const STYLE_SWATCHES: Readonly<Record<"aquarell" | "futuristic" | "goofy" | "manga" | "retro", Readonly<Record<Hue, Slug>>>> = {
  aquarell: { bark: "neutral-tint", "bark-pale": "neutral-tint-pale", wood: "yellow-ochre-pale", green: "sap-green", "green-pale": "sap-green-pale", yellow: "yellow-ochre", straw: "yellow-ochre-pale", orange: "burnt-sienna-pale", copper: "burnt-sienna", red: "alizarin", pink: "alizarin-pale", brown: "burnt-sienna", dark: "sepia", snow: "paper" },
  futuristic: { bark: "hull-deep", "bark-pale": "hull", wood: "hull-lift", green: "visor", "green-pale": "holo", yellow: "glow", straw: "hull-lift", orange: "magenta", copper: "magenta", red: "magenta", pink: "holo", brown: "hull", dark: "hull-deep", snow: "glow" },
  goofy: { bark: "shade", "bark-pale": "shade", wood: "cream", green: "grass", "green-pale": "grass", yellow: "sunflower", straw: "sunflower", orange: "sunflower", copper: "cherry", red: "cherry", pink: "cherry", brown: "shade", dark: "ink", snow: "cream" },
  manga: { bark: "tone-dark", "bark-pale": "tone-light", wood: "white", green: "tone-light", "green-pale": "white", yellow: "white", straw: "white", orange: "tone-light", copper: "tone-dark", red: "tone-dark", pink: "tone-light", brown: "tone-dark", dark: "black", snow: "white" },
  retro: { bark: "brown-black", "bark-pale": "cream", wood: "cream", green: "teal-flat", "green-pale": "teal-flat", yellow: "mustard-flat", straw: "mustard", orange: "burnt-orange-flat", copper: "burnt-orange-flat", red: "burnt-orange-flat", pink: "burnt-orange", brown: "burnt-orange-flat", dark: "brown-black", snow: "cream" },
};
/** 🎭️ The swatches of the five styles for materials given by their {@link Hue}. */
export const swatchesFor = (hues: Readonly<Record<Slug, Hue>>): Record<string, Record<Slug, Slug>> => Object.fromEntries(Object.entries(STYLE_SWATCHES).map(([style, table]) => [style, Object.fromEntries(Object.entries(hues).map(([material, hue]) => [material, table[hue]]))]));

/** 💾️ The result of `make` under a name and the numbers it depends on, kept in `🗑️generated/m01/cache` between runs: growing a crown takes most of a minute on the shared machine, where long processes are often terminated; `--fresh` on the command line ignores what is kept. */
export function kept<T>(name: string, depends: unknown, make: () => T): T {
  const folder = resolve(import.meta.dirname, "../../🗑️generated/m01/cache");
  const file = join(folder, `${name}-${Math.floor(rnd(JSON.stringify(depends)) * 1e9)}.json`);
  if (existsSync(file) && !process.argv.includes("--fresh")) return JSON.parse(readFileSync(file, "utf8")) as T;
  const t0 = performance.now();
  const made = make();
  mkdirSync(folder, { recursive: true });
  writeFileSync(file, JSON.stringify(made));
  console.error(`${name}: ${Math.round(performance.now() - t0)} ms`);
  return made;
}
