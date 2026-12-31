/** 🎋️ The hanging shoots of the multi-stem birch, for the asset (`../r9b/birch-asset.ts`) and the seasons (`../multi-stem-birch.ts`) alike. */
import { add, cross, DOWN, ends, grow, mul, rnd, SCALES, smooth, sub, sway, unit, UP, type Habit, type Plant, type Scale, type Twig, type Vec } from "../kit/🟦️.ts";
import { reattached } from "./tube.ts";

const each = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;
/** 🌿️ `plant` read with its true axes (`./tube.ts`). */
export function birchTwigs(plant: Plant): Record<Scale, { readonly grown: Twig[]; readonly forked: Twig[]; readonly tops: Twig[] }> {
  const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("strand-");

  const habit: Habit = { seed: "birch", spacingM: 0.42, stepM: 0.16, killM: 0.34, inertia: 0.8, light: -0.1, hostRadiusM: 0.045, tipRadiusM: 0.005, maxLengthM: 1.6, reachM: 0.9, coneDeg: 80, turnDeg: 12, forkDeg: 50, slender: 60, lateralShare: 0.5, tip: "weeping", tipLift: 0.22, tipShare: 0.6, lofts: 240, minLengthM: 0.35, sections: 6 };
  const habits: Record<Scale, Habit> = {
    50: habit,
    100: { ...habit, spacingM: 0.5, stepM: 0.2, killM: 0.36, tipRadiusM: 0.01, lofts: 150, minLengthM: 0.5 },
    200: { ...habit, spacingM: 0.7, stepM: 0.26, killM: 0.45, tipRadiusM: 0.02, reachM: 1.2, lofts: 70, minLengthM: 0.6, sections: 5 },
    500: { ...habit, spacingM: 1.0, stepM: 0.4, killM: 0.6, tipRadiusM: 0.05, reachM: 1.6, maxLengthM: 2.2, hostRadiusM: 0.12, lofts: 46, minLengthM: 0.7, sections: 4 },
  };
  const grown = each((s) => reattached(plant.levels[s].wood.filter(limbs), grow(plant, s, habits[s], { from: limbs })));
  const forked: Record<Scale, Twig[]> = {
    50: ends(plant, 50, grown[50], { seed: "birch", phyllotaxis: "alternate", nodes: 3, everyM: 0.17, angleDeg: 40, lengthM: 0.52, radiusM: 0.005, lift: -0.9, keep: 0.62 }),
    100: ends(plant, 100, grown[100], { seed: "birch", phyllotaxis: "alternate", nodes: 2, everyM: 0.26, angleDeg: 40, lengthM: 0.6, radiusM: 0.01, lift: -0.9, keep: 0.55 }),
    200: ends(plant, 200, grown[200], { seed: "birch", phyllotaxis: "alternate", nodes: 1, everyM: 0.4, angleDeg: 40, lengthM: 0.7, radiusM: 0.02, lift: -0.9, keep: 0.5 }),
    500: [],
  };
  /** 🎋️ The hanging shoots of the tops: the thin top branches of the plant carry leaf sprays too slim for the grower to fill, so each gets its own shoots, leaving at half its length, beyond and at its end, arching out and ending plumb. */
  const topShoots = (s: Scale): Twig[] => plant.levels[s].wood.filter((w) => /^(branch-t|tip-)/u.test(w.id)).flatMap((w) => (s === 50 ? [0.45, 0.7, 1] : s === 500 ? [1] : [0.6, 1]).map((share, k) => {
    const i = Math.min(w.path.length - 1, Math.round(share * (w.path.length - 1)));
    const key = `top/${w.id}/${k}`;
    const d = unit(sub(w.path[i]!, w.path[i - 1]!));
    const side = mul(unit(cross(d, UP)), k % 2 === 0 ? 1 : -1);
    const scale = (0.75 + 0.6 * rnd(`${key}/length`)) * (s === 50 ? 1 : s === 500 ? 2 : 1.25);
    const steps: Vec[] = [unit(add(d, mul(side, 0.7))), unit(add(mul(d, 0.25), side)), unit(add(mul(side, 0.7), mul(DOWN, 0.5))), unit(add(mul(side, 0.25), DOWN)), unit(add(mul(side, 0.05 * sway(`${key}/sway`)), DOWN))];
    const bent = steps.reduce<Vec[]>((points, step, n) => [...points, add(points.at(-1)!, mul(step, [0.12, 0.12, 0.13, 0.15, 0.2][n]! * scale))], [w.path[i]!]);
    const path = smooth(bent, bent.map(() => 0), s === 50 ? 8 : 6).path;
    const tip = habits[s].tipRadiusM;
    return { key, bone: w.bone, order: 2, path, radii: path.map((_, n) => Math.max(tip, Math.min(w.radii[i]!, tip * (1.5 - (0.5 * n) / (path.length - 1))))), lengthM: 0.72 * scale };
  }));
  return each((s) => ({ grown: grown[s], forked: forked[s], tops: topShoots(s) }));
}
