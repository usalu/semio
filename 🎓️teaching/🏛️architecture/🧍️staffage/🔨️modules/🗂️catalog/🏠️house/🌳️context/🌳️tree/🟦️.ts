/** 🌳️ Trained garden trees. All proportions are fractions of the managed spread and height. */
import type { Vector2, Vector3 } from "../../../../../🧬️schema/🟦️.ts";

type Form = readonly [limbs: number, clear: number, breadth: number, reach: number, lift: number, thickness: number, bark: string];
const forms: Readonly<Record<string,Form>> = {
  "Acer campestre": [5, 0.29, 0.97, 0.49, 0.17, 0.021, "#735947"],
  "Quercus ilex": [6, 0.23, 1, 0.46, 0.12, 0.026, "#5e5045"],
  "Betula pendula": [5, 0.36, 0.77, 0.52, -0.18, 0.014, "#bdb7aa"],
  "Quercus pubescens": [6, 0.25, 1, 0.54, 0.15, 0.025, "#6f5c50"],
  "Quercus rotundifolia": [6, 0.19, 1, 0.53, 0.1, 0.029, "#55493c"],
  "Sorbus aucuparia": [4, 0.28, 0.88, 0.45, 0.21, 0.018, "#766457"]
};

type Crown = { at: Vector3; radius: number; height: number };

/** 🌿️ Outermost intersection of each radial plan ray with the ellipsoids’ horizontal projections. */
function perimeter(x: number, z: number, crowns: Crown[]) {
  return Array.from({ length: 28 }, (_, i): Vector2 => {
    const a = i * Math.PI / 14, u = Math.cos(a), v = Math.sin(a);
    let extent = 0;
    for (const { at, radius } of crowns) {
      const dx = at[0] - x, dz = at[2] - z;
      const chord = radius ** 2 - (dx * v - dz * u) ** 2;
      if (chord >= 0) extent = Math.max(extent, dx * u + dz * v + Math.sqrt(chord));
    }
    return [x + extent * u, z + extent * v];
  });
}

/** 🌱️ A permanent branching scaffold supports a leader and radial leaf clusters. */
export function treeForm(species: string, origin: Vector3, index: number, h: number, r: number, foliage: number) {
  const [count, clear, breadth, reach, lift, thickness, bark] = forms[species]!;
  const [x, y, z] = origin, spread = r * breadth, leaf = Math.sqrt(foliage);
  const girth = h * thickness;
  const leader: Vector3 = [x, y + h * 0.84, z];
  const crowns: Crown[] = foliage ? [{ at: leader, radius: spread * 0.45 * leaf, height: 0.16 * h }] : [];
  const limbs = Array.from({ length: count }, (_, k) => {
    const a = index * 2.4 + k * 2 * Math.PI / count + 0.13 * Math.sin(k + index);
    const length = spread * (0.95 + 0.05 * Math.sin(k * 4 + index));
    const at = (radial: number, level: number, turn = 0): Vector3 =>
      [x + radial * length * Math.cos(a + turn), y + h * level, z + radial * length * Math.sin(a + turn)];
    const level = clear + 0.24 + 0.2 * k / (count - 1);
    const base = at(0, clear + 0.04 * k);
    const elbow = at(reach, level, 0.16);
    const tip = at(0.82, level + lift);
    const lateral = at(0.68, level + 0.13, 0.49);
    if (foliage) crowns.push({ at: at(reach, level + lift * 0.32), radius: length * (1 - reach) * leaf, height: h * Math.min(0.23, 0.98 - level - lift * 0.32) });
    return { base, elbow, tip, lateral };
  });
  return { bark, girth, leader, limbs, crowns, outline: crowns.length ? perimeter(x, z, crowns) : [] };
}
