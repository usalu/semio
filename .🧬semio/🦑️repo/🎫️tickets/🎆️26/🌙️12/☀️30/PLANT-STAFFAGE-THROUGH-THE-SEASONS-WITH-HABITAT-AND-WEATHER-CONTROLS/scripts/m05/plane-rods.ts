/** 🧹️ The rods of the pollarded plane: those the asset draws, those between them and the side shoots of the second summer, for the asset (`../r9b/plane-asset.ts`) and the seasons (`../london-plane-pollarded.ts`) alike. */
import { add, ends, GOLDEN, mul, rad, rnd, SCALES, sub, unit, UP, type Mass, type Plant, type Scale, type Twig } from "../kit/🟦️.ts";
import { farEnd, reach, shootAxis, tilted, whip } from "./lib.ts";

export const KNUCKLES = ["e", "ne", "nw", "w", "s", "c"] as const;
const RODS: Record<Scale, { extra: number; r0: number; r1: number; toMasses: boolean }> = { 50: { extra: 12, r0: 0.015, r1: 0.0055, toMasses: false }, 100: { extra: 9, r0: 0.016, r1: 0.0075, toMasses: false }, 200: { extra: 5, r0: 0.032, r1: 0.015, toMasses: true }, 500: { extra: 2, r0: 0.07, r1: 0.0375, toMasses: true } };
export function rodsOf(plant: Plant): Readonly<Record<"own" | "rods" | "laterals", Record<Scale, Twig[]>>> {
  const shootIds = (s: Scale): string[] => { const v = plant.asset.volumes[`${s}`]; return (v.status === "authored" ? v.body : []).filter((x) => x.material === "plane-twig").map((x) => x.id); };
  const own = Object.fromEntries(SCALES.map((s) => [s, shootIds(s).map((id) => shootAxis(plant, s, id, 14)).map((t) => ({ ...t, radii: t.radii.map((r) => r * 0.35) }))])) as unknown as Record<Scale, Twig[]>;
  const massesOf = (s: Scale, k: string): Mass[] => plant.levels[s].masses.filter((m) => m.bone === `s-${k}a` || m.bone === `s-${k}b`);

  function broom(s: Scale): Twig[] {
    const spec = RODS[s];
    const rods: Twig[] = [];
    for (const k of KNUCKLES) {
      const bone = `s-${k}a`;
      const frame = plant.frames[bone]!;
      const masses = massesOf(s, k);
      if (spec.toMasses) for (const m of masses.filter((m) => m.bone === bone && !m.id.endsWith("heart"))) rods.push(reach(`rod/${k}/${m.id}`, bone, add(frame.o, mul(frame.u, -0.05)), farEnd(m, frame.o, 0.86), unit(add(frame.u, mul(unit(sub(m.centre, frame.o)), 0.6))), spec.r0, spec.r1));
      for (let i = 0; i < spec.extra; i++) {
        const key = `rod/${k}/${i}`;
        const dir = tilted(unit(add(frame.u, mul(UP, 0.35))), rad(7 + 34 * Math.sqrt((i + 0.5) / spec.extra)), i * GOLDEN + rnd(`${key}/az`) * 0.9);
        rods.push(whip(key, bone, add(frame.o, add(mul(frame.u, -0.04), mul(dir, 0.03))), dir, { lengthM: 1.9 + 1.3 * rnd(`${key}/len`), r0: spec.r0 * (0.8 + 0.4 * rnd(`${key}/r`)), r1: spec.r1, bend: 0.28, wobble: 0.08, inside: masses, minM: 1.3 }));
      }
    }
    return rods;
  }
  const rods = Object.fromEntries(SCALES.map((s) => [s, broom(s)])) as unknown as Record<Scale, Twig[]>;
  const laterals = {
    50: ends(plant, 50, [...own[50].filter((t) => !/\/s-\w+a$/u.test(t.key))], { seed: "plane", phyllotaxis: "alternate", nodes: 3, everyM: 0.5, angleDeg: 27, lengthM: 0.6, radiusM: 0.006, lift: 0.3, keep: 0.36 }),
    100: ends(plant, 100, [...own[100].filter((t) => !/\/s-\w+a$/u.test(t.key))], { seed: "plane", phyllotaxis: "alternate", nodes: 2, everyM: 0.7, angleDeg: 27, lengthM: 0.8, radiusM: 0.0075, lift: 0.3, keep: 0.4 }),
    200: [], 500: [],
  } as Record<Scale, Twig[]>;
  return { own, rods, laterals };
}
