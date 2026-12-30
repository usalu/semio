/** 🍇️ The seasons of the grapevine row (Vitis vinifera): `node grapevine-row.ts [out.json]` writes `🗂️catalog/🌳️vegetation/grapevine-row/🍂️season/🔣️.json`.
 *
 * A spur-pruned bilateral cordon: every spur on the cordon carries a swelling bud, then a leaf tuft, then one shoot (a mesh the stages resize about its foot on the cordon) and in autumn the bare cane, which winter pruning takes away. The leaf wall of summer is the plant as drawn.
 *
 * @see ./lib.ts — the meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, cross, look, mul, part, readPlant, rnd, SCALES, stage, sway, tint, turn, unit, UP, DOWN, writeSeason, GOLDEN, type Scale, type Vec } from "../kit/🟦️.ts";
import { arc, blade, egg, join, plate, solid, tube, type Shell } from "./lib.ts";

const plant = readPlant("grapevine-row", { wood: ["vine-wood"], foliage: ["vine-leaf"] });
const VINES = [1, 2, 3, 4] as const;
const scales = (make: (s: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as Record<Scale, VolumeSolid[]>;
/** 🔬️ The smallest printable feature of a scale with a margin, metres (0.2 mm on paper). */
const feat = (s: Scale): number => (0.22 * s) / 1000;
const ALONG: Vec = [1, 0, 0];
const ACROSS: Vec = [0, 0, 1];
const CORDON_R = 0.021;
const fine = (s: Scale): boolean => s === 50 || s === 100;

/** 📍️ A spur on a cordon: its foot on the cordon axis, the direction it stands in and the side its first leaf turns to. */
type Spur = { readonly key: string; readonly vine: number; readonly bone: string; readonly foot: Vec; readonly d: Vec; readonly side: number };

/** ✂️ The spurs of the row at a scale: one every 12.5 cm of cordon (wider apart at coarse scales), clear of the head of the vine. */
function spurs(s: Scale): Spur[] {
  const every = s === 50 || s === 100 ? 0.125 : s === 200 ? 0.2 : 0.33;
  return VINES.flatMap((n) => {
    const bone = `cordon-${n}`;
    const frame = plant.frames[bone]!;
    const length = plant.asset.rig.bones.find((b) => b.id === bone)!.lengthM;
    const head = plant.frames[`trunk-${n}`]!.o[0] - frame.o[0];
    const out: Spur[] = [];
    for (let k = 0, u = 0.06; u < length - 0.04; k++, u += every) {
      const key = `spur/${n}/${k}`;
      const at = u + 0.02 * sway(`${key}/u`);
      if (Math.abs(at - head) < 0.05) continue;
      const side = k % 2 === 0 ? 1 : -1;
      out.push({ key, vine: n, bone, foot: add(frame.o, mul(ALONG, at)), d: unit(add(UP, add(mul(ACROSS, 0.16 * side), mul(ALONG, 0.12 * sway(`${key}/lean`))))), side });
    }
    return out;
  });
}
const named = (id: string, spur: Spur): string => `${id}-${spur.key.split("/").slice(1).join("-")}`;
const SPUR_M = 0.065;

/** 🪵️ A two-bud spur: a short stub of last year's cane with its nodes. */
function spurShell(spur: Spur, s: Scale): Shell {
  const r = Math.max(0.006, fine(s) ? feat(s) * 0.5 : 0.006);
  const top = add(spur.foot, mul(spur.d, CORDON_R + SPUR_M));
  const node = (h: number): Shell => egg(add(spur.foot, mul(spur.d, CORDON_R + h)), spur.d, ACROSS, [r * 0.9, r * 1.35, r * 1.35], 6, 2);
  return join(tube([spur.foot, top], [r * 1.15, r], 6), ...(s === 50 ? [node(0.012), node(0.05)] : []));
}

/** 🌰️ The two swelling woolly buds of a spur and the sap bead at its cut. */
function budShell(spur: Spur, s: Scale): Shell {
  const r = Math.max(0.0055, feat(s) * 0.5);
  const side = unit(cross(spur.d, ALONG));
  const bud = (h: number, turnTo: number): Shell => egg(add(add(spur.foot, mul(spur.d, CORDON_R + h)), mul(side, 0.007 * turnTo)), unit(add(spur.d, mul(side, 0.5 * turnTo))), ALONG, [r * 1.3, r, r], 5, 2, 0.4);
  const top = add(spur.foot, mul(spur.d, CORDON_R + SPUR_M));
  return join(bud(0.008, spur.side), bud(0.048, -spur.side), ...(s === 50 ? [egg(add(top, [0, 0.002, 0]), UP, ALONG, [0.0055, 0.0055, 0.0055], 5, 2)] : []));
}

/** 🌱️ The leaf tufts of the two buds of a spur at bud burst: three tiny folded leaves each, 4 cm at full size. */
function tuftShell(spur: Spur, s: Scale): Shell {
  const f = feat(s);
  const side = unit(cross(spur.d, ALONG));
  const size = s === 50 ? 1 : s === 100 ? 1.5 : 2.6;
  const tuft = (h: number, turnTo: number): Shell[] => {
    const at = add(add(spur.foot, mul(spur.d, CORDON_R + h)), mul(side, 0.005 * turnTo));
    const lead = unit(add(spur.d, mul(side, 0.45 * turnTo)));
    return (s === 50 ? [0, 1, 2] : [0, 1]).map((k) => {
      const out = turn(unit(cross(lead, [0.3, 0.2, 1])), lead, k * (s === 50 ? 2.1 : 3.1) + rnd(`${spur.key}/tuft/${h}`) * 6);
      const length = (0.028 + 0.014 * rnd(`${spur.key}/tuft/${h}/${k}`)) * size;
      return blade(arc(at, unit(add(lead, mul(out, 0.55))), out, length, 0.3, 3), [length * 0.12, length * 0.3, length * 0.24, 0.0015], out, Math.max(0.0015, f * 0.12), 0.5);
    });
  };
  return join(...tuft(0.008, spur.side), ...tuft(0.048, -spur.side));
}

/** 〰️ The line of the shoot of a spur, `length` long: up between the catch wires with a kink at every node. */
function shootLine(spur: Spur, length: number, step: number): Vec[] {
  const path: Vec[] = [spur.foot, add(spur.foot, mul(spur.d, CORDON_R + SPUR_M))];
  const drift = 0.09 * sway(`${spur.key}/drift`);
  for (let i = 1, run = CORDON_R + SPUR_M; run < length; i++, run += step) {
    const last = path[path.length - 1]!;
    const pull = -last[2] * 0.35;
    path.push(add(last, mul(unit([drift * (1 - i / 12) + 0.09 * sway(`${spur.key}/x/${i}`), 1, pull + 0.1 * (i % 2 === 0 ? 1 : -1) * spur.side]), Math.min(step, length - run + 0.001))));
  }
  return path;
}

/** 🍁️ The outline of a vine leaf `length` long from the end of its stalk stub to the tip: five lobes about the stalk end, the middle one longest, an open sinus at the stalk. */
function LEAF(length: number, plain = false): [number, number][] {
  const hub = length * 0.2;
  const reach = length - hub;
  const h = Math.max(0.0012, length * 0.02);
  const rim: readonly (readonly [number, number])[] = plain ? [[150, 0.5], [122, 0.72], [92, 0.6], [58, 0.93], [30, 0.72]] : [[150, 0.5], [126, 0.74], [98, 0.62], [74, 0.86], [56, 0.94], [34, 0.74], [15, 0.92]];
  const upper: [number, number][] = [[0, h], [hub * 0.8, h], ...rim.map(([deg, r]): [number, number] => [hub + reach * r * Math.cos((deg * Math.PI) / 180), reach * r * Math.sin((deg * Math.PI) / 180)])];
  return [...upper, [length, 0], ...upper.slice().reverse().map(([x, y]): [number, number] => [x, -y])];
}

/** 🍃️ A lobed vine leaf hanging from a node, its face turned out of the row. */
function leafShell(at: Vec, side: number, length: number, key: string, s: Scale): Shell {
  const out = unit(add(mul(ACROSS, side), mul(ALONG, 0.7 * sway(`${key}/yaw`))));
  const x = unit(add(mul(DOWN, 0.75 + 0.2 * sway(`${key}/hang`)), add(mul(out, 0.45), mul(ALONG, 0.55 * sway(`${key}/swing`)))));
  return plate(LEAF(length, s !== 50), add(at, mul(out, 0.004)), x, unit(add(out, mul(UP, 0.5))), Math.max(0.0015, feat(s) * 0.1), [length * 0.2, 0]);
}

/** 🌼️ A flower cluster opposite a leaf: a cone of knots on a stalk, `length` long, standing off the shoot. */
function clusterShell(at: Vec, side: number, length: number, key: string, s: Scale): Shell {
  const out = unit(add(mul(ACROSS, side), mul(ALONG, 0.5 * sway(`${key}/yaw`))));
  const lead = unit(add(mul(out, 0.8), mul(UP, 0.45)));
  const knots = s === 50 ? 5 : 3;
  const r = Math.max(length * 0.13, feat(s) * 0.3);
  return join(tube([at, add(at, mul(lead, length * 0.35))], [r * 0.35, r * 0.3], 4), ...Array.from({ length: knots }, (_, k) => {
    const t = (k + 0.5) / knots;
    const off = turn(unit(cross(lead, UP)), lead, k * GOLDEN);
    return egg(add(add(at, mul(lead, length * (0.35 + 0.65 * t))), mul(off, r * 1.1 * (1 - t))), lead, off, [r * 1.2, r * (1.25 - 0.6 * t), r * (1.25 - 0.6 * t)], 4, 1);
  }));
}

/** 🌿️ The shoot of a spur, 60 cm at full size: a thin cane with a lobed leaf at every node on alternating sides, flower clusters opposite the third and fourth leaf, small folded leaves at the tip. */
function shootShell(spur: Spur, s: Scale): Shell {
  const f = feat(s);
  const step = s === 50 ? 0.076 : s === 100 ? 0.076 : s === 200 ? 0.13 : 0.2;
  const length = 0.6 * (0.88 + 0.24 * rnd(`${spur.key}/length`));
  const line = shootLine(spur, length, step);
  const r = Math.max(0.0042, fine(s) ? f * 0.3 : 0.0042);
  const leaf = s === 50 ? 0.098 : s === 100 ? 0.125 : s === 200 ? 0.2 : 0.3;
  const shells: Shell[] = [tube(line, line.map((_, i) => r * (1 - 0.45 * (i / (line.length - 1)))), 5)];
  for (let i = 2; i < line.length; i++) {
    if (s === 100 && i % 2 === 1 && i < line.length - 1) continue;
    const t = (i - 2) / Math.max(1, line.length - 3);
    const side = (i % 2 === 0 ? 1 : -1) * spur.side;
    const key = `${spur.key}/leaf/${i}`;
    shells.push(leafShell(line[i]!, side, leaf * (i === line.length - 1 ? 0.45 : 1 - 0.38 * t ** 2) * (0.9 + 0.2 * rnd(key)), key, s));
    if (fine(s) && (i === 4 || i === 5) && rnd(`${spur.key}/fruitful`) < 0.75) shells.push(clusterShell(line[i]!, -side, 0.04, `${spur.key}/cluster/${i}`, s));
  }
  return join(...shells);
}

/** 🌼️ The flower clusters of a spur in bloom on the stalk that follows its shoot from the cordon, so that they grow with the shoot. */
function bloomShell(spur: Spur, s: Scale): Shell | undefined {
  if (rnd(`${spur.key}/fruitful`) >= 0.75) return undefined;
  const line = shootLine(spur, 0.6 * (0.88 + 0.24 * rnd(`${spur.key}/length`)), 0.076);
  if (line.length < 6) return undefined;
  const stalk = line.slice(0, 6);
  return join(tube(stalk, stalk.map(() => 0.002), 4), ...[4, 5].map((i) => clusterShell(line[i]!, -(i % 2 === 0 ? 1 : -1) * spur.side, s === 50 ? 0.065 : 0.085, `${spur.key}/cluster/${i}`, s)));
}

/** 🎋️ The ripened cane of a spur after leaf fall, about 1 m: tan, kinked at the nodes, with a side stub or two. */
function caneShell(spur: Spur, s: Scale): Shell {
  const length = 0.9 * (0.82 + 0.26 * rnd(`${spur.key}/length`));
  const line = shootLine(spur, length, s === 50 ? 0.105 : 0.16);
  const r = 0.0048;
  const stubs = s === 50 ? [3, 6].filter((i) => i < line.length - 1).map((i) => {
    const out = unit(add(mul(ACROSS, i % 2 === 0 ? 1 : -1), [0.3 * sway(`${spur.key}/stub/${i}`), 0.6, 0]));
    return tube([line[i]!, add(line[i]!, mul(out, 0.07 + 0.06 * rnd(`${spur.key}/stub/${i}/l`)))], [r * 0.6, r * 0.35], 4);
  }) : [];
  return join(tube(line, line.map((_, i) => r * (1 - 0.5 * (i / (line.length - 1)))), 5), ...stubs);
}

/** 🍇️ A bunch of berries hanging from the cordon on a bunch bone: a shouldered cone of `rows` rings of berries. */
function bunchShell(bone: string, s: Scale): Shell {
  const frame = plant.frames[bone]!;
  const side = bone.endsWith("a") ? 1 : -1;
  const berry = s === 50 ? 0.0078 : s === 100 ? 0.012 : s === 200 ? 0.024 : 0.05;
  const hang = unit(add(DOWN, mul(ACROSS, 0.05 * side)));
  const top = add(frame.o, add(mul(ACROSS, 0.045 * side), [0, -0.015, 0]));
  const shells: Shell[] = [tube([add(frame.o, [0, 0.005, 0]), add(frame.o, add(mul(ACROSS, 0.03 * side), [0, 0.012, 0])), add(top, mul(hang, 0.03))], [0.0035, 0.003, 0.003], 4)];
  if (s === 500) return join(shells[0]!, egg(add(top, mul(hang, 0.11)), hang, ACROSS, [0.1, 0.05, 0.045], 8, 4, 0.4));
  const length = 0.16;
  const rows = Math.max(3, Math.round(length / (berry * 1.75)));
  for (let i = 0; i < rows; i++) {
    const t = (i + 0.5) / rows;
    const ring = 0.046 * Math.sin(Math.PI * Math.min(1, 0.22 + 0.85 * t) ** 0.8) * (1 - 0.45 * t);
    const count = Math.max(1, Math.round((2 * Math.PI * ring) / (berry * 2.05)));
    for (let k = 0; k < count; k++) {
      const out = turn(ALONG, hang, (k * 2 * Math.PI) / count + i * 1.3 + 0.5 * sway(`${bone}/${s}/${i}/${k}`));
      shells.push(egg(add(add(top, mul(hang, 0.025 + length * t)), mul(out, count === 1 ? 0 : ring)), hang, out, [berry, berry, berry], 4, 1));
    }
  }
  return join(...shells);
}

/** 🎨️ Patches of leaves that turn before the rest: flat masses on the two faces of the leaf wall, over the leaf masses of the plant chosen by `pick`. */
function patches(s: Scale, id: string, pick: (centreY: number, key: string) => boolean): VolumeSolid[] {
  return plant.levels[s].masses.flatMap((m) => [1, -1].flatMap((side) => (s === 50 ? [0, 1] : [0]).flatMap((k) => {
    const key = `${id}/${m.id}/${side}/${k}`;
    if (!pick(m.centre[1], key)) return [];
    const long = Math.max(0.07 + 0.07 * rnd(key), feat(s) * 0.8);
    const short = Math.max(long * (0.45 + 0.35 * rnd(`${key}/w`)), feat(s) * 0.6);
    const [x, y] = [m.centre[0] + 0.16 * sway(`${key}/x`), Math.min(1.7, Math.max(0.92, m.centre[1] + 0.13 * sway(`${key}/y`)))];
    const skin = Math.max(0, ...plant.levels[s].masses.map((other) => {
      const reach = (axis: number): number => Math.abs(other.axes[0]![axis]!) * other.radii[0] + Math.abs(other.axes[1]![axis]!) * other.radii[1] + Math.abs(other.axes[2]![axis]!) * other.radii[2];
      const inside = 1 - ((x - other.centre[0]) / reach(0)) ** 2 - ((y - other.centre[1]) / reach(1)) ** 2;
      return inside <= 0 ? 0 : side * other.centre[2] + reach(2) * Math.sqrt(inside);
    }));
    if (skin < 0.08) return [];
    const centre: Vec = [x, y, side * (skin - 0.025)];
    const lay = unit([Math.cos(3 * rnd(`${key}/turn`)), Math.sin(3 * rnd(`${key}/turn`)), 0]);
    return [solid(plant, m.bone, `${id}-${m.id.replace("canopy-", "")}-${side > 0 ? "l" : "r"}${k}`, egg(centre, ACROSS, lay, [0.042, long, short], s === 50 ? 9 : 7, 3, 0.25 * rnd(`${key}/pinch`)), { material: "vine-leaf-yellow", tone: 0.7 })];
  })));
}

/** 🍂️ Fallen leaves at the foot of every trunk: one mesh a vine, a leaf against the trunk and the rest lying around it. */
function litter(s: Scale): VolumeSolid[] {
  const f = feat(s);
  const count = s === 50 ? 12 : s === 100 ? 8 : s === 200 ? 5 : 3;
  const length = Math.max(0.11, f * 1.6);
  return VINES.map((n) => {
    const o = plant.frames[`trunk-${n}`]!.o;
    return solid(plant, `trunk-${n}`, `fallen-${n}`, join(...Array.from({ length: count }, (_, i) => {
      const key = `fallen/${n}/${s}/${i}`;
      const a = i * GOLDEN + rnd(key);
      const ring = i === 0 ? 0.05 : 0.08 + 0.32 * Math.sqrt(i / count);
      const at: Vec = [o[0] + Math.cos(a) * ring, 0.004 + 0.004 * rnd(`${key}/y`), Math.sin(a) * ring * 0.8];
      const lay: Vec = unit([Math.cos(a * 2.7), 0.06 * sway(`${key}/tilt`), Math.sin(a * 2.7)]);
      return plate(LEAF(length * (0.8 + 0.4 * rnd(`${key}/l`)), true), at, lay, UP, Math.max(0.003, f * 0.15), [length * 0.2, 0]);
    })), { material: "vine-litter", tone: 0.6, role: "ground" }, { sheet: true });
  });
}

/** 🎗️ The ties that hold a cordon on the fruiting wire. */
const ties = (s: Scale): VolumeSolid[] => (!fine(s) ? [] : VINES.flatMap((n) => [0.18, 0.5, 0.82].map((t, k) => {
  const length = plant.asset.rig.bones.find((b) => b.id === `cordon-${n}`)!.lengthM;
  const w = s === 50 ? 0.012 : 0.022;
  return { id: `tie-${n}-${k + 1}`, bone: `cordon-${n}`, material: "vine-tie", role: "detail" as const, tone: 0.75, kind: "revolve" as const, profile: [[0, 0.02], [0, 0.027], [w, 0.027], [w, 0.02], [0, 0.02]] as [number, number][], axis: [1, 0, 0] as Vec, origin: [length * t, -0.004, 0] as Vec };
})));

/** ❄️ Snow on the post heads and along the top of the cordons. */
function snow(s: Scale): VolumeSolid[] {
  const white = { material: "season-snow", tone: 0.96 };
  const posts = ["post-l", "post-r"].map((bone) => solid(plant, bone, `snow-${bone}`, egg(add(plant.frames[bone]!.o, [0, 1.8 + 0.02, 0]), UP, ALONG, [0.045, 0.058, 0.058], 10, 3), white));
  const cordons = VINES.map((n) => {
    const frame = plant.frames[`cordon-${n}`]!;
    const length = plant.asset.rig.bones.find((b) => b.id === `cordon-${n}`)!.lengthM;
    const half = Math.max(0.03, feat(s) * 0.55);
    return solid(plant, `cordon-${n}`, `snow-cordon-${n}`, egg(add(frame.o, [length / 2, CORDON_R + half * 0.55, 0]), ALONG, UP, [length / 2, half, half * 1.1], 8, 6), white);
  });
  return [...posts, ...cordons];
}

const spurSolids = (id: string, make: (spur: Spur, s: Scale) => Shell | undefined, dress: { material: string; tone: number }, flags: (s: Scale) => { slender?: boolean; sheet?: boolean } = () => ({})) => (s: Scale): VolumeSolid[] => spurs(s).flatMap((spur) => {
  const shell = make(spur, s);
  return shell === undefined ? [] : [solid(plant, spur.bone, named(id, spur), shell, dress, flags(s))];
});
const bunchBones = VINES.flatMap((n) => [`bunch-${n}a`, `bunch-${n}b`]);

const parts = [
  part("spurs", { en: "Two-bud spurs", de: "Zapfen zu zwei Augen" }, "base", 0.3, { 50: spurSolids("spur", spurShell, { material: "vine-cane", tone: 0.5 })(50), 100: spurSolids("spur", spurShell, { material: "vine-cane", tone: 0.5 })(100), 200: spurSolids("spur", spurShell, { material: "vine-cane", tone: 0.5 }, () => ({ slender: true }))(200) }, { en: "1:50: a stub of 65 mm with two nodes every 12.5 cm of cordon, 31 in the row; 1:100: plain stubs raised to 22 mm; 1:200: every 20 cm at their true 12 mm, declared slender; 1:500: shorter than the printable 100 mm, left out.", de: "1:50: ein Stummel von 65 mm mit zwei Knoten alle 12,5 cm Kordon, 31 in der Zeile; 1:100: glatte Stummel, auf 22 mm angehoben; 1:200: alle 20 cm in wahren 12 mm, als schlank deklariert; 1:500: kürzer als die druckbaren 100 mm, weggelassen." }, "vine-wood"),
  part("ties", { en: "Ties on the fruiting wire", de: "Bindungen am Biegedraht" }, "centre", 0.01, scales(ties), { en: "1:50: three bands of 12 mm around every cordon and the wire; 1:100: 22 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: drei Bänder von 12 mm um jeden Kordon und den Draht; 1:100: 22 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "vine-wood"),
  part("buds", { en: "Swelling woolly buds and sap at the cuts", de: "Schwellende wollige Augen und Saft an den Schnitten" }, "base", 0.01, { 50: spurSolids("bud", budShell, { material: "vine-bud", tone: 0.8 })(50), 100: spurSolids("bud", budShell, { material: "vine-bud", tone: 0.8 })(100) }, { en: "1:50: the two buds of every spur as woolly cones of 14 by 11 mm (true 8 mm, raised) and the bead of sap at the pruning cut (the vine bleeds); 1:100: buds of 22 mm without the bead; 1:200 and 1:500: below the printable feature.", de: "1:50: die zwei Augen jedes Zapfens als wollige Kegel von 14 auf 11 mm (wahr 8 mm, angehoben) und der Safttropfen am Schnitt (die Rebe blutet); 1:100: Augen von 22 mm ohne Tropfen; 1:200 und 1:500: unter der druckbaren Grösse." }, "vine-wood"),
  part("leaf-tufts", { en: "Leaf tufts at bud burst", de: "Blattbüschel beim Austrieb" }, "base", 0.05, { 50: spurSolids("tuft", tuftShell, { material: "vine-flush", tone: 0.7 })(50), 100: spurSolids("tuft", tuftShell, { material: "vine-flush", tone: 0.7 })(100) }, { en: "Each spur one mesh that the stage resizes about its foot: two tufts of three folded leaves, 3 to 4 cm at full size at 1:50, half as large again at 1:100; 1:200 and 1:500: below the printable feature.", de: "Jeder Zapfen ein Netz, das die Phase um seinen Fusspunkt skaliert: zwei Büschel aus drei gefalteten Blättern, in voller Grösse 3 bis 4 cm bei 1:50, um die Hälfte grösser bei 1:100; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaves"),
  part("shoots", { en: "Green shoots with lobed leaves", de: "Grüne Triebe mit gelappten Blättern" }, "base", 6, scales(spurSolids("shoot", shootShell, { material: "vine-shoot", tone: 0.6 })), { en: "Each spur carries one shoot as one mesh, 60 cm at full size, resized about its foot on the cordon: a cane of 8 mm kinked at the nodes, a five-lobed leaf of 6 to 9 cm at every node on alternating sides, small flower clusters opposite the third and fourth leaf. 1:100: a leaf of 12 cm at every second node; 1:200: shoots every 20 cm with leaves of 20 cm; 1:500: every 33 cm with leaves of 30 cm.", de: "Jeder Zapfen trägt einen Trieb als ein Netz, in voller Grösse 60 cm, um seinen Fusspunkt am Kordon skaliert: eine Rute von 8 mm mit Knick an den Knoten, an jedem Knoten wechselständig ein fünflappiges Blatt von 6 bis 9 cm, kleine Gescheine gegenüber dem dritten und vierten Blatt. 1:100: ein Blatt von 12 cm an jedem zweiten Knoten; 1:200: Triebe alle 20 cm mit Blättern von 20 cm; 1:500: alle 33 cm mit Blättern von 30 cm." }, "leaves"),
  part("flower-clusters", { en: "Flower clusters", de: "Gescheine in Blüte" }, "base", 0.2, { 50: spurSolids("bloom", bloomShell, { material: "vine-flower", tone: 0.78 })(50), 100: spurSolids("bloom", bloomShell, { material: "vine-flower", tone: 0.78 })(100) }, { en: "1:50: on three of four shoots two loose cones of six knots, 6.5 cm at full size and 10 cm when the stage has grown them, on a stalk that follows the shoot from the cordon; 1:100: three knots, 8.5 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: an drei von vier Trieben zwei lockere Kegel aus sechs Knäueln, in voller Grösse 6,5 cm und 10 cm, wenn die Phase sie hat wachsen lassen, an einem Stiel, der dem Trieb vom Kordon aus folgt; 1:100: drei Knäuel, 8,5 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "bunches"),
  part("bunches", { en: "Bunches of berries", de: "Trauben aus Beeren" }, "base", 2.4, scales((s) => bunchBones.map((bone) => solid(plant, bone, `berries-${bone.replace("bunch-", "")}`, bunchShell(bone, s), { material: "grape-berry", tone: 0.2 }))), { en: "Each bunch one mesh on its stalk from the cordon, 16 cm long, shouldered. 1:50: about fifty berries of 15.6 mm (true 14 mm); 1:100: berries of 24 mm; 1:200: of 48 mm; 1:500: one mass of 20 by 10 cm.", de: "Jede Traube ein Netz an ihrem Stiel vom Kordon, 16 cm lang, geschultert. 1:50: rund fünfzig Beeren von 15,6 mm (wahr 14 mm); 1:100: Beeren von 24 mm; 1:200: von 48 mm; 1:500: eine Masse von 20 auf 10 cm." }, "bunches"),
  part("turning-leaves", { en: "Lower leaves turning first", de: "Untere Blätter, die zuerst färben" }, "centre", 0.5, scales((s) => patches(s, "turning", (y, key) => y < 1.15 && rnd(key) < 0.6)), { en: "Flat masses on both faces of the leaf wall over the lower leaf lobes of the plant at this scale: irregular ovals of 14 to 28 cm, two a lobe at 1:50, one at coarser scales, three of five kept.", de: "Flache Massen auf beiden Seiten der Laubwand über den unteren Blattlappen der Pflanze in diesem Massstab: unregelmässige Ovale von 14 bis 28 cm, zwei je Lappen bei 1:50, eines bei gröberen Massstäben, drei von fünf behalten." }, "leaves"),
  part("red-leaves", { en: "Red-brown leaf patches", de: "Rotbraune Laubflecken" }, "centre", 0.5, scales((s) => patches(s, "red", (y, key) => y >= 1.15 && rnd(key) < 0.4)), { en: "Flat masses on both faces of the leaf wall over the upper leaf lobes of the plant at this scale: irregular ovals of 14 to 28 cm, two of five kept.", de: "Flache Massen auf beiden Seiten der Laubwand über den oberen Blattlappen der Pflanze in diesem Massstab: unregelmässige Ovale von 14 bis 28 cm, zwei von fünf behalten." }, "leaves"),
  part("canes", { en: "Bare canes in the wires", de: "Kahle Ruten in den Drähten" }, "base", 3, { 50: spurSolids("cane", caneShell, { material: "vine-cane", tone: 0.62 }, () => ({ slender: true }))(50), 100: spurSolids("cane", caneShell, { material: "vine-cane", tone: 0.62 }, () => ({ slender: true }))(100), 200: spurSolids("cane", caneShell, { material: "vine-cane", tone: 0.62 }, () => ({ slender: true }))(200), 500: spurSolids("cane", caneShell, { material: "vine-cane", tone: 0.62 }, () => ({ slender: true }))(500) }, { en: "One ripened cane of about 1 m and 10 mm on every spur, kinked at the nodes, declared slender at every scale. 1:50: with two side stubs; 1:200: every 20 cm; 1:500: every 33 cm.", de: "Eine ausgereifte Rute von etwa 1 m und 10 mm auf jedem Zapfen, mit Knick an den Knoten, in jedem Massstab als schlank deklariert. 1:50: mit zwei Geiztriebstummeln; 1:200: alle 20 cm; 1:500: alle 33 cm." }, "vine-wood"),
  part("fallen-leaves", { en: "Fallen leaves at the trunks", de: "Falllaub an den Stämmen" }, "centre", 0.6, scales(litter), { en: "One mesh a vine: lobed leaves of 11 cm lying around the trunk foot, one against the trunk. 1:50: twelve; 1:100: eight; 1:200: five and 1:500: three, raised to the printable size.", de: "Ein Netz je Stock: gelappte Blätter von 11 cm um den Stammfuss, eines am Stamm. 1:50: zwölf; 1:100: acht; 1:200: fünf und 1:500: drei, auf die druckbare Grösse angehoben." }),
  part("snow", { en: "Snow on posts and cordons", de: "Schnee auf Pfählen und Kordons" }, "centre", 6, scales(snow), { en: "A cap on each post head and a ridge along the top of every cordon at every scale.", de: "Eine Haube auf jedem Pfahlkopf und ein Grat auf jedem Kordon in jedem Massstab." }),
];

const none = look(0);
type L = ReturnType<typeof look>;
const wall = (low: L, mid: L = low, top: L = mid) => ({ "canopy-low": low, canopy: mid, "canopy-top": top });
const GREEN = "vine-leaf", LIME = "vine-leaf-lime", LEMON = "vine-leaf-lemon", YELLOW = "vine-leaf-yellow", OCHRE = "vine-leaf-ochre", ORANGE = "vine-leaf-orange", RED = "vine-leaf-red", BROWN = "vine-leaf-brown";
const season: Season = {
  asset: "grapevine-row",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Stages after the Eichhorn-Lorenz and BBCH scales of the grapevine and the habitat calendar, for a spur-pruned cordon in vertical shoot positioning: spurs, buds, tufts, shoots and canes are meshes on the cordon bones, the summer leaf wall is the plant as drawn.", de: "Phasen nach den Skalen von Eichhorn-Lorenz und BBCH der Rebe und dem Standortkalender, für einen Kordon mit Zapfenschnitt in senkrechter Triebführung: Zapfen, Augen, Büschel, Triebe und Ruten sind Netze auf den Kordonknochen, die sommerliche Laubwand ist die gezeichnete Pflanze." } },
  summary: { en: "A 4 m segment of a vineyard row of grapevine (Vitis vinifera) trained as bilateral cordons on a vertical-shoot-positioned wire trellis: two round pine posts 1.8 m high, a fruiting wire at 0.8 m, two pairs of catch wires and a top wire. Four vines 1.0 m apart, spur-pruned, carry their shoots up between the wires. Trellis and vines are one asset.", de: "Ein Abschnitt von 4 m einer Weinbergzeile aus Weinreben (Vitis vinifera), als zweiarmige Kordons an einem Drahtrahmen mit senkrechter Triebführung erzogen: zwei Kiefern-Rundpfähle von 1,8 m Höhe, ein Biegedraht in 0,8 m, zwei Heftdrahtpaare und ein Kopfdraht. Vier Rebstöcke im Abstand von 1,0 m, auf Zapfen geschnitten, führen ihre Triebe zwischen den Drähten hoch. Drahtrahmen und Reben sind ein Asset." },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, breezy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Storm", de: "Sturm" } },
  materials: [
    tint("vine-cane", { en: "Tan ripened cane", de: "Hellbraune ausgereifte Rute" }, "#a9825a", { densityKgM3: 600 }),
    tint("vine-tie", { en: "Raffia tie", de: "Bastbindung" }, "#bba983"),
    tint("vine-bud", { en: "Woolly swelling bud", de: "Wolliges schwellendes Auge" }, "#cdb894"),
    tint("vine-flush", { en: "Pink-edged young vine leaf", de: "Rosa gerandetes junges Rebblatt" }, "#b9a468"),
    tint("vine-shoot", { en: "Light green vine shoot", de: "Hellgrüner Rebtrieb" }, "#8eae50"),
    tint("vine-flower", { en: "Yellow-green vine flowers", de: "Gelbgrüne Rebblüten" }, "#bcc26c"),
    tint("grape-ripe", { en: "Blue-black berry with a grey bloom", de: "Blauschwarze Beere mit grauem Duftfilm" }, "#3c3b58", { emissivity: 0.95 }),
    tint("grape-veraison", { en: "Berry at veraison, flushed red-violet", de: "Beere im Farbumschlag, rotviolett überlaufen" }, "#99697c", { emissivity: 0.95 }),
    tint("grape-purple", { en: "Purple colouring berry", de: "Purpurn färbende Beere" }, "#5e4373", { emissivity: 0.95 }),
    tint("vine-leaf-lime", { en: "Vine leaf paling to yellow-green", de: "Rebblatt, das zu Gelbgrün verblasst" }, "#93a640"),
    tint("vine-leaf-lemon", { en: "Greenish yellow vine leaf", de: "Grünlich gelbes Rebblatt" }, "#c2bc48"),
    tint("vine-leaf-ochre", { en: "Ochre vine leaf drying at the edge", de: "Ockerfarbenes, am Rand trocknendes Rebblatt" }, "#bd9443"),
    tint("vine-leaf-orange", { en: "Orange vine leaf reddening from the veins", de: "Oranges, von den Adern her rötendes Rebblatt" }, "#c47e38"),
    tint("vine-leaf-yellow", { en: "Yellow vine leaf", de: "Gelbes Rebblatt" }, "#cfb64c"),
    tint("vine-leaf-red", { en: "Red-brown vine leaf", de: "Rotbraunes Rebblatt" }, "#93502f"),
    tint("vine-leaf-brown", { en: "Withered vine leaf", de: "Welkes Rebblatt" }, "#80603c"),
    tint("vine-leaf-dull", { en: "Drought-dulled vine leaf", de: "Trockenmattes Rebblatt" }, "#75854c"),
    tint("vine-leaf-frosted", { en: "Frost-scorched vine leaf", de: "Frostverbranntes Rebblatt" }, "#6c5a3d"),
    tint("vine-litter", { en: "Fallen vine leaves", de: "Abgefallenes Reblaub" }, "#9c7c4a"),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f0f2f3", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
  ],
  colours: { "vine-leaf": "#4d7836", "vine-wood": "#5c4b3d", "grape-berry": "#8fa850", "pine-post": "#a59375", "trellis-wire": "#8b9095" },
  tissues: [
    { id: "canopy-low", title: { en: "Lower leaves of the wall, about the fruit zone", de: "Untere Blätter der Laubwand, um die Traubenzone" }, materials: ["vine-leaf"], ids: VINES.flatMap((v) => [`canopy-${v}-low`, `canopy-${v}-skirt`]), pivot: "centre" },
    { id: "canopy", title: { en: "Leaf wall", de: "Laubwand" }, materials: ["vine-leaf"], ids: [...VINES.flatMap((v) => [`canopy-${v}$`, `canopy-${v}-band`, `canopy-${v}-core`, `canopy-${v}-end`, `canopy-${v}-join`, `canopy-${v}-mid`]), "leaves"], strokes: ["canopy-"], pivot: "centre" },
    { id: "canopy-top", title: { en: "Hedged top of the wall", de: "Gegipfelte Oberkante der Laubwand" }, materials: ["vine-leaf"], ids: VINES.flatMap((v) => [`canopy-${v}-top`, `canopy-${v}-crest`]), pivot: "centre" },
    { id: "berries", title: { en: "Bunches as drawn", de: "Trauben wie gezeichnet" }, materials: ["grape-berry"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", { ...wall(none), berries: none }, { spurs: look(1), ties: look(1), canes: look([1, 0]), buds: look([0, 1], [0.6, 1]), "fallen-leaves": look([1, 0.3]) }, { en: "Winter pruning takes the canes back to two-bud spurs on the tied cordons; towards spring the buds swell woolly and the cuts bleed.", de: "Der Winterschnitt nimmt die Ruten auf Zapfen zu zwei Augen an den gebundenen Kordons zurück; gegen das Frühjahr schwellen die Augen wollig, und die Schnitte bluten." }),
    stage(plant, "bud-burst", { ...wall(none), berries: none }, { spurs: look(1), ties: look(1), buds: look([1, 0.4]), "leaf-tufts": look(1, [0.3, 1]) }, { en: "The buds open into pink-edged leaf tufts of 1 to 4 cm.", de: "Die Augen brechen zu rosa gerandeten Blattbüscheln von 1 bis 4 cm auf." }),
    stage(plant, "shooting", { ...wall(none), berries: none }, { spurs: look(1), ties: look(1), shoots: look(1, [0.33, 1], ["vine-flush", "vine-shoot"]) }, { en: "Light green shoots grow from 20 to 60 cm between the wires; small green flower clusters show.", de: "Hellgrüne Triebe wachsen von 20 auf 60 cm zwischen den Drähten hoch; kleine grüne Gescheine zeigen sich." }),
    stage(plant, "flowering", { ...wall(look([0, 0, 0, 0.35, 0.8])), berries: none }, { spurs: look(1), shoots: look(1, [1, 1.6], ["vine-shoot", "vine-leaf"]), "flower-clusters": look(1, [1, 1.6]) }, { en: "The shoots reach the top wire and close to a leaf wall, which thickens to the hedged masses only at the end; loose yellow-green flower clusters of 8 to 12 cm stand in the fruit zone.", de: "Die Triebe erreichen den Kopfdraht und schliessen sich zur Laubwand, die sich erst am Ende zu den gegipfelten Massen verdichtet; lockere gelbgrüne Gescheine von 8 bis 12 cm stehen in der Traubenzone." }),
    stage(plant, "fruit-green", { ...wall(look([0.8, 1, 1, 1])), berries: look([0, 1, 1, 1, 1, 1, 1, 1, 1]) }, { shoots: look([1, 0.3, 0, 0, 0], 1.6, "vine-leaf"), "flower-clusters": look([1, 0, 0, 0, 0], 1.6) }, { en: "The hedged leaf wall with hard green bunches, the plant as drawn.", de: "Die gegipfelte Laubwand mit harten grünen Trauben, die Pflanze wie gezeichnet." }),
    stage(plant, "fruit-ripe", { ...wall(look(1, 1, [GREEN, GREEN, GREEN, LIME]), look(1)), berries: none }, { bunches: look(1, [0.85, 1.05], ["grape-berry", "grape-berry", "grape-veraison", "grape-purple", "grape-ripe"]), "turning-leaves": look([0, 1]) }, { en: "Veraison to harvest: the berries swell and turn from green to blue-black, the lower leaves begin to yellow.", de: "Vom Farbumschlag zur Lese: die Beeren schwellen und färben von grün nach blauschwarz, die unteren Blätter beginnen zu vergilben." }),
    stage(plant, "autumn-colour", { ...wall(look(1, 1, [LIME, LEMON, YELLOW, YELLOW, OCHRE]), look(1, 1, [GREEN, LIME, LEMON, YELLOW]), look(1, 1, [GREEN, GREEN, LIME, LEMON, YELLOW])), berries: none }, { "turning-leaves": look(1, 1, [YELLOW, ORANGE, RED, RED]), "red-leaves": look([0.2, 1], 1, [YELLOW, YELLOW, ORANGE, RED]), shoots: look([0, 0, 1], 1.6, YELLOW) }, { en: "After the harvest the leaf wall turns yellow with red-brown patches.", de: "Nach der Lese färbt sich die Laubwand gelb mit rotbraunen Flecken." }),
    stage(plant, "leaf-fall", { ...wall(look([1, 1, 0.8, 0.55, 0.35, 0.15, 0.05, 0, 0], 1, [OCHRE, OCHRE, BROWN]), look([1, 1, 0.55, 0.15, 0], 1, [YELLOW, OCHRE, BROWN]), look([1, 1, 0.65, 0.2, 0], 1, [YELLOW, YELLOW, OCHRE, BROWN])), berries: none }, { "turning-leaves": look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "vine-leaf-red"), "red-leaves": look([1, 0, 0, 0, 0], 1, ["vine-leaf-red", "vine-leaf-brown"]), shoots: look([1, 1, 1, 0.7, 0.25, 0], 1.6, [YELLOW, YELLOW, OCHRE, BROWN]), spurs: look(1), ties: look(1), canes: look([0, 0, 0.3, 0.7, 1]), "fallen-leaves": look([0.2, 1]) }, { en: "The red patches go first, then the leaf masses thin to single withered leaves on the shoots and these drop; long tan canes stay standing in the wires.", de: "Die roten Flecken gehen zuerst, dann lichten sich die Laubmassen zu einzelnen welken Blättern an den Trieben, und diese fallen; lange hellbraune Ruten bleiben in den Drähten stehen." }),
  ],
  weather: {
    snow: { tissues: { "canopy-low": { share: 1, size: 0.96 }, canopy: { share: 1, size: 0.96 }, "canopy-top": { share: 1, size: 0.96 } }, parts: ["snow"], notes: { en: "Caps on the posts, a ridge on the cordons.", de: "Hauben auf den Pfählen, ein Grat auf den Kordons." } },
    drought: { tissues: { "canopy-low": { share: 0.8, size: 0.92, material: "vine-leaf-dull" }, canopy: { share: 0.95, size: 0.92, material: "vine-leaf-dull" }, "canopy-top": { share: 0.95, size: 0.92, material: "vine-leaf-dull" }, berries: { share: 1, size: 0.85 } }, parts: [], notes: { en: "The leaves dull and the basal ones drop; the berries stay small.", de: "Die Blätter werden matt, die untersten fallen; die Beeren bleiben klein." } },
    frost: { tissues: { "canopy-low": { share: 0.8, size: 0.85, material: "vine-leaf-frosted" }, canopy: { share: 0.8, size: 0.85, material: "vine-leaf-frosted" }, "canopy-top": { share: 0.8, size: 0.85, material: "vine-leaf-frosted" } }, parts: [], notes: { en: "Frost below -1.5 °C scorches green leaves brown.", de: "Frost unter -1,5 °C verbrennt grünes Laub braun." } },
  },
  swatches: {
    goofy: { "grape-veraison": "cherry", "grape-purple": "sky", "vine-leaf-lime": "grass", "vine-leaf-lemon": "sunflower", "vine-leaf-ochre": "sunflower", "vine-leaf-orange": "sunflower", "vine-cane": "shade", "vine-tie": "cream", "vine-bud": "cream", "vine-flush": "sunflower", "vine-shoot": "grass", "vine-flower": "sunflower", "grape-ripe": "sky", "vine-leaf-yellow": "sunflower", "vine-leaf-red": "cherry", "vine-leaf-brown": "shade", "vine-leaf-dull": "grass", "vine-leaf-frosted": "shade", "vine-litter": "shade", "season-snow": "cream" },
    aquarell: { "grape-veraison": "alizarin-pale", "grape-purple": "ultramarine", "vine-leaf-lime": "sap-green-pale", "vine-leaf-lemon": "yellow-ochre-pale", "vine-leaf-ochre": "yellow-ochre", "vine-leaf-orange": "burnt-sienna-pale", "vine-cane": "burnt-sienna-pale", "vine-tie": "yellow-ochre-pale", "vine-bud": "yellow-ochre-pale", "vine-flush": "alizarin-pale", "vine-shoot": "sap-green-pale", "vine-flower": "yellow-ochre-pale", "grape-ripe": "ultramarine", "vine-leaf-yellow": "yellow-ochre", "vine-leaf-red": "alizarin", "vine-leaf-brown": "burnt-sienna", "vine-leaf-dull": "sap-green-pale", "vine-leaf-frosted": "sepia", "vine-litter": "burnt-sienna-pale", "season-snow": "paper" },
    manga: { "grape-veraison": "tone-light", "grape-purple": "tone-dark", "vine-leaf-lime": "tone-light", "vine-leaf-lemon": "white", "vine-leaf-ochre": "tone-light", "vine-leaf-orange": "tone-light", "vine-cane": "tone-light", "vine-tie": "white", "vine-bud": "white", "vine-flush": "white", "vine-shoot": "white", "vine-flower": "white", "grape-ripe": "black", "vine-leaf-yellow": "tone-light", "vine-leaf-red": "tone-dark", "vine-leaf-brown": "tone-dark", "vine-leaf-dull": "tone-light", "vine-leaf-frosted": "tone-dark", "vine-litter": "tone-light", "season-snow": "white" },
    futuristic: { "grape-veraison": "magenta", "grape-purple": "hull", "vine-leaf-lime": "holo", "vine-leaf-lemon": "cyan", "vine-leaf-ochre": "hull-lift", "vine-leaf-orange": "magenta", "vine-cane": "hull-lift", "vine-tie": "cyan", "vine-bud": "glow", "vine-flush": "magenta", "vine-shoot": "holo", "vine-flower": "glow", "grape-ripe": "magenta", "vine-leaf-yellow": "hull-lift", "vine-leaf-red": "magenta", "vine-leaf-brown": "hull", "vine-leaf-dull": "visor", "vine-leaf-frosted": "hull-deep", "vine-litter": "hull", "season-snow": "glow" },
    retro: { "grape-veraison": "burnt-orange-flat", "grape-purple": "brown-black", "vine-leaf-lime": "teal-flat", "vine-leaf-lemon": "mustard-flat", "vine-leaf-ochre": "mustard-flat", "vine-leaf-orange": "burnt-orange-flat", "vine-cane": "burnt-orange-flat", "vine-tie": "cream", "vine-bud": "cream", "vine-flush": "mustard-flat", "vine-shoot": "teal-flat", "vine-flower": "cream", "grape-ripe": "brown-black", "vine-leaf-yellow": "mustard-flat", "vine-leaf-red": "burnt-orange-flat", "vine-leaf-brown": "burnt-orange-flat", "vine-leaf-dull": "teal-flat", "vine-leaf-frosted": "brown-black", "vine-litter": "burnt-orange-flat", "season-snow": "cream" },
  },
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
