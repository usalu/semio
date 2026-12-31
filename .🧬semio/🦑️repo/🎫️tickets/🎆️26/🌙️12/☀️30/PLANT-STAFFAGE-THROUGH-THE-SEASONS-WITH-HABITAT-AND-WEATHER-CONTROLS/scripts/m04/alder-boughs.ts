/** 🌲️ The branches of the black alder that stand on its stem between the limbs of the asset, for the asset (`../r9b/alder-asset.ts`) and the seasons (`../black-alder.ts`) alike. */
import { SCALES, type Plant, type Scale, type Twig } from "../kit/🟦️.ts";
import { scaffold } from "./scaffold.ts";

export const boughsOf = (plant: Plant): Record<Scale, Twig[]> => Object.fromEntries(SCALES.map((s) => [s, scaffold(plant, s, {
  seed: "alder-bough", stem: plant.levels[s].wood.filter((w) => /^(stem-|leader)/u.test(w.id)), taken: plant.levels[s].wood.filter((w) => /^limb-\d+$/u.test(w.id)),
  fromM: 4.2, toM: 18.2, everyM: { 50: 0.36, 100: 0.5, 200: 0.8, 500: 1.5 }[s], divergenceDeg: 137.5, clearM: { 50: 0.7, 100: 0.8, 200: 1, 500: 1.6 }[s], clearDeg: 38,
  limb: (t) => ({ riseDeg: 14 + 36 * t ** 1.2, sagDeg: 12 * (1 - t), upturnDeg: 20 * (1 - 0.5 * t), reach: 0.93 - 0.25 * t ** 4, slender: 70, jitterDeg: 7 }),
  tipRadiusM: { 50: 0.007, 100: 0.01, 200: 0.02, 500: 0.05 }[s], wander: 0.2, minLengthM: { 50: 0.5, 100: 0.6, 200: 0.9, 500: 1.4 }[s],
})]))  as unknown as Record<Scale, Twig[]>;
