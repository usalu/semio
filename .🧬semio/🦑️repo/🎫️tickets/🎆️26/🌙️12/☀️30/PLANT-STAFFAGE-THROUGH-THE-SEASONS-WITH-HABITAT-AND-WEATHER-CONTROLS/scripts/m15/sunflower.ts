/** 🌻️ The seasons of the sunflower group (Helianthus annuus): `node sunflower.ts [out.json]` writes `🗂️catalog/🌳️vegetation/sunflower/🍂️season/🔣️.json`.
 *
 * An annual: stubble, seedling, leafy growth and the bud stage are bodies of their own size, each plant one closed mesh on the lowest bone of its stem that the stage resizes about the foot; from flowering on the authored plant stands and ages.
 *
 * @see ./lib.ts — the meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, cross, look, mul, part, rad, readPlant, dot, rnd, SCALES, stage, sub, sway, tint, turn, unit, world, UP, DOWN, writeSeason, GOLDEN, type Scale, type Vec } from "../kit/🟦️.ts";
import { heightOf, split } from "../f10/lib.ts";
import { meshes } from "../r8/asset.ts";
import { ribbed, turned as wavy, type Mesh } from "../r8/leaf.ts";
import { arc, blade, egg, join, onAxis, shellOf, solid, tube, type Shell } from "./lib.ts";
import { keepSwatches } from "../r8/asset.ts";

const plant = readPlant("sunflower", { wood: ["sunflower-stem"], foliage: ["sunflower-leaf"] });
const PLANTS = [1, 2, 3] as const;
const bodyAt = (s: Scale): readonly VolumeSolid[] => (plant.asset.volumes[`${s}`] as { body: readonly VolumeSolid[] }).body;
const foot = (n: number): Vec => plant.frames[`stem-${n}a`]!.o;
const axis = (n: number): Vec => plant.frames[`stem-${n}a`]!.u;
const around = (n: number, yaw: number): Vec => turn(unit(cross(axis(n), [0.3, 0.1, 1])), axis(n), yaw);
const per = <T>(make: (n: number) => T): T[] => PLANTS.map(make);

/** 🔬️ The smallest printable feature of a scale with a margin, metres (0.2 mm on paper). */
const feat = (s: Scale): number => (0.22 * s) / 1000;

const hill = shellOf(plant, bodyAt(50).filter((s) => s.id === "hill")).v;
const profile = [...new Map(hill.map((p) => [Math.round(Math.hypot(p[0], p[2]) * 200), 0] as [number, number])).keys()].sort((a, b) => a - b).map((k) => [k / 200, Math.max(...hill.filter((p) => Math.round(Math.hypot(p[0], p[2]) * 200) === k).map((p) => p[1]))] as [number, number]);
const groundAt = (x: number, z: number): number => { const r = Math.hypot(x, z); const i = profile.findIndex(([q]) => q >= r); if (i < 0) return 0; if (i === 0) return profile[0]![1]; const [a, b] = [profile[i - 1]!, profile[i]!]; return a[1] + ((b[1] - a[1]) * (r - a[0])) / Math.max(b[0] - a[0], 1e-6); };

/** 🦶️ Where a young plant or a stub of plant `n` leaves the soil: the point of the hill surface over the foot of its stem, so that nothing of it is drawn inside the hill. */
const stand = (n: number): Vec => { const o = foot(n); const up = (Math.max(o[1], groundAt(o[0], o[2])) - o[1]) / axis(n)[1]; return add(o, mul(axis(n), up)); };

const green = { material: "sunflower-young", tone: 0.6 };
const full = { material: "sunflower-leaf", tone: 0.5 };

/** 🌱️ A seedling 20 cm high standing on the hill: a thin hypocotyl, two broad oval cotyledons held out to the sides and tilted so that their faces show, and one or two pairs of small pointed true leaves above them; every plant has its own height, lean and turn. */
function seedling(n: number, s: Scale): Shell {
  const f = feat(s);
  const [o, u] = [stand(n), axis(n)];
  const r = Math.max(0.004, f * 0.45);
  const yaw = [0.35, -0.5, 0.2][n - 1]!;
  const high = [1, 0.84, 0.93][n - 1]!;
  const lean = mul(around(n, yaw + 1.2), 0.012 * sway(`seedling/${n}/lean`));
  const at = (h: number): Vec => add(add(o, mul(u, h * high)), mul(lean, (h / 0.2) ** 2));
  const pair = (h: number, turnBy: number, length: number, half: number, lift: number, bend: number, roll: number, pointed: boolean): Shell[] => [0, Math.PI].map((side, k) => {
    const out = around(n, yaw + turnBy + side);
    const d = unit(add(mul(out, Math.cos(lift)), mul(u, Math.sin(lift))));
    const spine = arc(add(at(h), mul(out, r * 0.4)), d, DOWN, length * (k === 0 ? 1 : 0.9), bend, 5);
    const face = unit(add(mul(u, Math.cos(roll)), mul(cross(out, u), Math.sin(roll) * (k === 0 ? 1 : -1))));
    const widths = pointed ? [half * 0.25, half * 0.9, half, half * 0.75, half * 0.4, half * 0.06] : [half * 0.45, half * 0.92, half, half * 0.97, half * 0.8, half * 0.35];
    return blade(spine, widths, face, Math.max(0.0012, f * 0.12));
  });
  if (s === 500) return egg(at(0.11), u, around(n, yaw), [0.11, 0.07, 0.07], 6, 3, 0.3);
  if (s === 200) return join(tube([at(-0.004), at(0.19)], [r, r * 0.8], 5), ...pair(0.09, 0, 0.1, 0.034, rad(25), 0.2, 0.9, false), ...pair(0.15, Math.PI / 2, 0.085, 0.028, rad(40), 0.2, 0.5, true));
  const wide = s === 100 ? 1.35 : 1;
  return join(
    tube([at(-0.004), at(0.07), at(0.11), at(0.185)], [r, r * 0.9, r * 0.85, r * 0.6], 6),
    ...pair(0.11, 0, 0.05 * wide, 0.016 * wide, rad(24), 0.12, 0.95, false),
    ...pair(0.15, Math.PI / 2 + 0.25, 0.062 * wide, 0.017 * wide, rad(48), 0.3, 0.35, true),
    ...(s === 50 && n !== 2 ? pair(0.185, 0.2, 0.04, 0.011, rad(62), 0.15, 0.8, true) : []),
  );
}

/** 🌿️ A leafy plant `height` high with `count` heart-shaped leaves on petioles in a spiral, the youngest small and steep at the top. */
function herb(n: number, s: Scale, height: number, count: number, longest: number): Shell {
  const f = feat(s);
  const [o, u] = [stand(n), axis(n)];
  const r = Math.max(0.011, f * 0.5);
  const at = (h: number): Vec => add(o, mul(u, h));
  const yaw = rnd(`herb/${n}`) * 6.283;
  const sections = s === 50 ? 6 : s === 100 ? 5 : 4;
  const shells: Shell[] = [tube([at(-0.004), at(height * 0.5), at(height * 0.97)], [r, r * 0.85, Math.max(r * 0.5, f * 0.3)], s === 50 ? 8 : 6)];
  for (let k = 0; k < count; k++) {
    const t = count === 1 ? 0 : k / (count - 1);
    const key = `herb/${n}/${k}`;
    const out = around(n, yaw + k * GOLDEN);
    const length = longest * (1 - 0.62 * t ** 1.6) * (k < 2 ? 0.72 : 1) * (0.92 + 0.16 * rnd(key));
    const lift = rad(38 + 34 * t ** 2 + 8 * sway(`${key}/lift`));
    const stalk = length * 0.38;
    const d = unit(add(mul(out, Math.cos(lift)), mul(u, Math.sin(lift))));
    const base = add(at(height * (0.14 + 0.8 * t)), mul(out, r * 0.6));
    const tip = add(base, mul(d, stalk));
    const pr = Math.max(0.0035, f * 0.3);
    if (s !== 500) shells.push(tube([base, tip], [pr, pr * 0.85], 5));
    const spine = arc(s === 500 ? base : tip, unit(add(d, mul(DOWN, 0.25))), DOWN, s === 500 ? length + stalk : length, 0.3 + 0.25 * (1 - t), sections);
    const half = length * 0.43;
    const widths = Array.from({ length: sections + 1 }, (_, i) => half * Math.max(0.08, Math.sin(Math.PI * Math.min(1, (i / sections) ** 0.62 * 0.97 + 0.03)) ** 0.85));
    shells.push(blade(spine, widths, unit(add(UP, mul(cross(out, UP), 0.7 * sway(`${key}/roll`)))), Math.max(0.0012, f * 0.12), -0.06));
  }
  if (s === 50 || s === 100) for (let k = 0; k < 3; k++) {
    const out = around(n, yaw + 1 + (k * 2 * Math.PI) / 3);
    const spine = arc(at(height * 0.95), unit(add(mul(u, 0.9), mul(out, 0.45))), out, longest * 0.3, 0.25, 3);
    shells.push(blade(spine, [0.006, longest * 0.07, longest * 0.055, 0.002], out, Math.max(0.0012, f * 0.12)));
  }
  return join(...shells);
}

/** 🟢️ The authored plant without its head, with an upright closed bud wrapped in pointed bracts at the stem end. */
function budded(n: number, s: Scale): Shell {
  const f = feat(s);
  const own = bodyAt(s).filter((x) => [`stem-${n}`, `petiole-${n}-`, `leaf-${n}-`].some((p) => x.id.startsWith(p)));
  const top = onAxis(plant, `stem-${n}b`, plant.asset.rig.bones.find((b) => b.id === `stem-${n}b`)!.lengthM);
  const u = plant.frames[`stem-${n}b`]!.u;
  const sun = unit(add(u, [0.18, 0, 0]));
  const side = around(n, 0);
  const r = Math.max(0.07, f * 0.6);
  const heart = add(top, mul(sun, 0.03 + r * 0.55));
  const shells: Shell[] = [shellOf(plant, own), tube([sub(top, mul(u, 0.02)), add(top, mul(sun, 0.04))], [0.011, 0.016], 6), egg(heart, sun, side, [r * 0.62, r, r], s === 50 ? 12 : 8, 4, 0.2)];
  const count = s === 50 ? 11 : 7;
  if (s === 50 || s === 100) for (let k = 0; k < count; k++) {
    const out = turn(unit(cross(sun, [0.2, 0.3, 1])), sun, (k * 2 * Math.PI) / count + 0.2);
    const from = add(heart, add(mul(sun, -r * 0.2), mul(out, r * 0.97)));
    const length = r * (0.95 + 0.25 * rnd(`bud/${n}/${k}`));
    shells.push(blade(arc(from, unit(add(mul(sun, 0.9), mul(out, 0.25))), unit(add(mul(out, -1), mul(sun, 0.4))), length, 0.42, 4), [r * 0.3, r * 0.3, r * 0.22, r * 0.1, 0.002], out, Math.max(0.003, f * 0.2)));
  }
  return join(...shells);
}

/** ✂️ A cut stem stub standing on the hill, 12 to 20 cm high, a little thicker at the root collar, leaning its own way and cut on the slant. */
function stub(n: number, s: Scale): Shell {
  const f = feat(s);
  const [o, u] = [stand(n), axis(n)];
  const r = Math.max(0.014, f * 0.62);
  const h = [0.19, 0.125, 0.16][n - 1]!;
  const lean = around(n, rnd(`stub/${n}/lean`) * 6.283);
  const slant = around(n, [0.3, 2.6, -0.4][n - 1]!);
  const top = add(add(o, mul(u, h)), mul(lean, h * 0.12));
  return tube([sub(o, mul(u, 0.004)), add(o, mul(u, 0.02)), add(add(o, mul(u, h * 0.6)), mul(lean, h * 0.04)), top, add(add(top, mul(u, r * 0.22)), mul(slant, r * 0.2))], [r * 1.35, r * 1.08, r, r * 0.96, r * 0.96], s === 50 ? 8 : 6);
}

/** 🍂️ Dry leaves and seed husks lying on the hill: `count` curled leaves that follow the slope under them, each one solid with its husks. */
function litter(s: Scale): VolumeSolid[] {
  const f = feat(s);
  const count = s === 50 ? 9 : s === 100 ? 7 : s === 200 ? 3 : 0;
  return Array.from({ length: count }, (_, i) => {
    const key = `litter/${s}/${i}`;
    const a = i * GOLDEN + rnd(key);
    const length = Math.max(0.1 + 0.07 * rnd(`${key}/l`), f * 1.6);
    const ring = Math.min(0.05 + 0.17 * Math.sqrt((i + 0.5) / count), 0.3 - length / 2);
    const [x, z] = [Math.cos(a) * ring, Math.sin(a) * ring];
    const lay: Vec = [Math.cos(a * 3.1), 0, Math.sin(a * 3.1)];
    const steps = 5;
    const curl = 0.012 + 0.02 * rnd(`${key}/curl`);
    const spine = Array.from({ length: steps + 1 }, (_, k) => { const t = k / steps - 0.5; const p: Vec = [x + lay[0] * length * t, 0, z + lay[2] * length * t]; return [p[0], groundAt(p[0], p[2]) + 0.006 + curl * (2 * Math.abs(t)) ** 2, p[2]] as Vec; });
    const half = Math.max(length * 0.3, f * 0.6);
    const leaf = blade(spine, [half * 0.25, half * 0.85, half, half * 0.8, half * 0.5, half * 0.08], UP, Math.max(0.006, f * 0.3), 0.35);
    if (s !== 50) return solid(plant, "root-plate", `litter-${i + 1}`, leaf, { material: "sunflower-litter", tone: 0.55 });
    const husks = [1, 2].map((k) => {
      const b = a + k * 2.1;
      const p: Vec = [x + Math.cos(b) * 0.04, 0, z + Math.sin(b) * 0.04];
      return egg([p[0], groundAt(p[0], p[2]) + 0.004, p[2]], [Math.cos(b * 2), 0, Math.sin(b * 2)], UP, [0.009, 0.005, 0.005], 5, 2);
    });
    return solid(plant, "root-plate", `litter-${i + 1}`, join(leaf, ...husks), { material: "sunflower-litter", tone: 0.55 });
  });
}

/** 🥀️ The two ages of a head after flowering: `nod` while the seeds fill, `droop` when ripe and dry. */
const AGES = ["nod", "droop"] as const;
type Age = (typeof AGES)[number];

/** 🧭️ Gravity as the head bones see it in the `ripening` pose, which hangs every head 40 degrees lower: what points along it at rest hangs plumb there. */
const HUNG: Vec = [0.64, -0.77, 0];

/** 🌻️ The measures of a head as drawn at a scale: the points on its axis, its radius, its depth and the directions of its face and side. */
function headOf(n: number, s: Scale) {
  const bone = `head-${n}`;
  const frame = plant.frames[bone]!;
  const own = bodyAt(s).find((x) => x.id === bone)!;
  const mesh = shellOf(plant, [own]).v.map((p) => [dot(sub(p, frame.o), frame.u), dot(sub(p, frame.o), frame.v), dot(sub(p, frame.o), frame.w)] as Vec);
  const mid = (i: 1 | 2): number => (Math.min(...mesh.map((p) => p[i])) + Math.max(...mesh.map((p) => p[i]))) / 2;
  const [cy, cz] = [mid(1), mid(2)];
  const R = Math.max(...mesh.map((p) => Math.hypot(p[1] - cy, p[2] - cz)));
  const [back, front] = [Math.min(...mesh.map((p) => p[0])), Math.max(...mesh.map((p) => p[0]))];
  const at = (x: number): Vec => world(frame, [x, cy, cz]);
  const face = frame.u;
  const side = frame.w;
  const spoke = (k: number, of: number, phase: number): Vec => turn(unit(cross(face, side)), face, (k * 2 * Math.PI) / of + phase);
  return { bone, R, back, front, at, face, side, spoke, rim: at(back + (front - back) * 0.72), fine: s === 50 || s === 100 };
}

/** 🌻️ A head from behind and after flowering, as meshes about the axis of the head as drawn, so that the `ripening` pose of the plant hangs them with the neck: the cone-shaped back of the receptacle, the ring of pointed bracts laid back over it, and, per age, the domed seed face. */
function hanging(n: number, s: Scale, age: Age): Record<"heads" | "bracts" | "faces", VolumeSolid[]> {
  const f = feat(s);
  const { bone, R, back, front, at, face, side, spoke, rim, fine } = headOf(n, s);
  const deep = front - back;
  const count = s === 50 ? 16 : 9;
  const bracts = !fine ? [] : Array.from({ length: count }, (_, k) => {
    const out = spoke(k, count, 0.13);
    const half = Math.max(((R * Math.PI) / count) * 0.95, f * 0.5);
    const length = Math.max(0.05 + 0.02 * rnd(`bract/${n}/${k}`), f * 1.2);
    return blade(arc(add(at(back + deep * 0.62), mul(out, R * 0.95)), unit(add(out, mul(face, -0.65))), mul(face, -1), length, 0.3, 3), [half, half * 0.85, half * 0.45, 0.002], mul(face, -1), Math.max(0.004, f * 0.2));
  });
  const cone = tube([add(rim, mul(face, 0.006)), rim, at(back + deep * 0.45), at(back + deep * 0.1), at(back - deep * 0.25), at(back - deep * 0.42)], [R * 1.0, R * 1.04, R * 0.95, R * 0.66, R * 0.3, R * 0.1], s === 50 ? 16 : 10);
  return {
    heads: [solid(plant, bone, `head-${age}-${n}`, cone, { material: "sunflower-back", tone: 0.62 })],
    bracts: bracts.length === 0 ? [] : [solid(plant, bone, `bract-${age}-${n}`, join(...bracts), { material: "sunflower-bract", tone: 0.5 })],
    faces: [solid(plant, bone, `face-${age}-${n}`, egg(add(rim, mul(face, 0.004)), face, side, [Math.max(0.034, deep * 0.5), R * 0.95, R * 0.95], s === 50 ? 16 : 10, 3), { material: "sunflower-disc-seed", tone: 0.25 })],
  };
}
const hung = (nod: Age, what: "heads" | "bracts" | "faces") => scales((s) => per((n) => hanging(n, s, nod)[what]).flat());

/** 🌼️ The corolla of a head in flower: `count` ray florets on the rim, each a tongue that stands forward out of the plane of the disc by its own angle and bends back at the tip, so that the head shows a yellow cup also when it is seen from the side. Every ray is one solid that a stage lengthens from the rim. */
function corolla(s: Scale): VolumeSolid[] {
  const f = feat(s);
  if (s === 500) return per((n) => { const { bone, R, rim, face } = headOf(n, s); return solid(plant, bone, `corolla-${n}-1`, tube([rim, add(rim, mul(face, 0.05)), add(rim, mul(face, 0.11))], [R * 1.05, R * 1.3, R * 1.5], 8), { material: "sunflower-ray", tone: 0.82 }); });
  const count = s === 50 ? 26 : s === 100 ? 16 : 10;
  return per((n) => {
    const { bone, R, rim, face, spoke } = headOf(n, s);
    return Array.from({ length: count }, (_, k) => {
      const key = `corolla/${n}/${k}`;
      const out = spoke(k, count, 0.07 + 0.1 * sway(key));
      const cup = rad(26 + 26 * rnd(`${key}/cup`));
      const length = Math.max(0.075 + 0.02 * rnd(`${key}/l`), f * 1.6);
      const half = Math.max(0.013, f * 0.55, s === 200 ? (R * Math.PI) / count : 0);
      const spine = arc(add(rim, add(mul(out, R * 0.84), mul(face, 0.002))), unit(add(mul(out, Math.cos(cup)), mul(face, Math.sin(cup)))), unit(add(out, mul(face, -0.4))), length, 0.3, 4);
      return solid(plant, bone, `corolla-${n}-${k + 1}`, blade(spine, [half * 0.6, half, half, half * 0.7, half * 0.12], unit(add(face, mul(out, -0.3))), Math.max(0.002, f * 0.14), 0.25), { material: "sunflower-ray", tone: 0.82 }, { sheet: true });
    });
  }).flat();
}

/** 🥀️ What is left of the rays while the seeds fill: short, shrivelled tongues that hang limp from the rim of the bent head, about half of them, each its own solid so that they drop one by one. */
function tatters(s: Scale): VolumeSolid[] {
  const f = feat(s);
  if (s !== 50 && s !== 100) return [];
  const count = s === 50 ? 20 : 11;
  return per((n) => {
    const { bone, R, rim, face, spoke } = headOf(n, s);
    return Array.from({ length: count }, (_, k) => k).filter((k) => rnd(`tatter/${n}/${k}/stays`) < 0.6).map((k) => {
      const key = `tatter/${n}/${k}`;
      const out = spoke(k, count, 0.4);
      const length = Math.max(0.03 + 0.03 * rnd(key), f * 1.3);
      const half = Math.max(0.007, f * 0.5);
      const spine = arc(add(rim, add(mul(out, R * 0.9), mul(face, 0.008))), unit(add(mul(out, 0.8), mul(HUNG, 0.6))), HUNG, length, 0.9, 4);
      return solid(plant, bone, `tatter-${n}-${k + 1}`, blade(spine, [half, half * 0.9, half * 0.7, half * 0.5, 0.002], out, Math.max(0.003, f * 0.2), 0.6 * sway(`${key}/curl`)), { material: "sunflower-ray-wilted", tone: 0.5 }, { sheet: true });
    });
  }).flat();
}

/** 💛️ The ring of open florets on the disc of a head in flower: a low band that a stage shrinks from the rim towards the centre. */
const ring = (s: Scale): VolumeSolid[] => (s === 500 ? [] : per((n) => ({ id: `ring-${n}`, bone: `head-${n}`, material: "sunflower-floret", role: "body" as const, tone: 0.7, kind: "revolve" as const, profile: [[0.066, 0.08], [0.094, 0.086], [0.094, 0.104], [0.066, 0.11], [0.066, 0.08]] as [number, number][], axis: [1, 0, 0] as Vec, origin: [0, 0.045, 0.001] as Vec })));

/** 🥀️ The leaves of a ripe plant: limp, shrivelled blades hanging from the ends of the petioles; the lowest `gone` of every stem have dropped. */
function limp(s: Scale, gone: number): VolumeSolid[] {
  const f = feat(s);
  return bodyAt(s).filter((x) => x.id.startsWith("petiole-") && Number(x.id.split("-")[2]) > gone).map((petiole) => {
    const v = shellOf(plant, [petiole]).v;
    const ringOf = (from: number): Vec => mul(v.slice(from, from + 8).reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / 8);
    const [base, tip] = [ringOf(0), ringOf(v.length - 8)];
    const leaf = shellOf(plant, bodyAt(s).filter((x) => x.id === petiole.id.replace("petiole", "leaf"))).v;
    const size = leaf.length === 0 ? 0.15 : Math.max(...leaf.map((p) => Math.hypot(...sub(p, tip))));
    const out = unit(sub(tip, base));
    const length = Math.max(size * (0.6 + 0.2 * rnd(petiole.id)), f * 2);
    const half = Math.max(length * 0.2, f * 0.55);
    const spine = arc(sub(tip, mul(out, 0.004)), unit(add(out, mul(DOWN, 0.9))), unit(add(DOWN, mul(out, -0.25 * rnd(`${petiole.id}/in`)))), length, 0.85, 5);
    return solid(plant, petiole.bone, petiole.id.replace("petiole", "limp"), blade(spine, [half * 0.35, half * 0.9, half, half * 0.75, half * 0.45, half * 0.1], out, Math.max(0.003, f * 0.2), 0.7 * sway(`${petiole.id}/curl`)), { material: "sunflower-leaf-dry", tone: 0.35 }, { sheet: true });
  });
}

/** ❄️ A snow blanket that follows the hill down to the ground, about 3 cm deep. */
const blanket = (s: Scale): VolumeSolid[] => [solid(plant, "root-plate", "snow-hill", tube([[0, -0.004, 0], [0, 0.03, 0], [0, 0.07, 0], [0, 0.1, 0], [0, 0.114, 0], [0, 0.118, 0]], [0.37, 0.358, 0.325, 0.265, 0.14, 0.03], s === 50 ? 24 : 14), { material: "season-snow", tone: 0.96 })];

/** 🧩️ A mesh as one solid of an organ that grows, falls and scales together. */
const piece = (id: string, bone: string, material: string, tone: number, organ: string, mesh: Mesh): VolumeSolid => ({ ...meshes(plant, { material, tone, prefix: id }, [{ bone, mesh }])[0], id, tags: [`organ-${organ}`] }) as VolumeSolid;
const asMesh = (shell: Shell): Mesh => ({ points: shell.v, faces: shell.t }) as unknown as Mesh;
const yawOf = (d: Vec): number => (Math.atan2(d[2], d[0]) * 180) / Math.PI;

/** 🌱️ The seedlings of 1:50 and 1:100, leaf by leaf: a stout pale hypocotyl, two thick oval cotyledons spread level, and above them crossed pairs of pointed heart-shaped leaves in two halves about their midrib, the youngest still folded upright. */
function seedlings(s: 50 | 100): VolumeSolid[] {
  const wide = s === 100 ? 1.25 : 1;
  return per((n) => {
    const [o, bone, high] = [stand(n), `stem-${n}a`, [1, 0.82, 0.92][n - 1]!];
    const lean: Vec = unit(add(UP, [0.1 * sway(`sprout/${n}/x`), 0, 0.1 * sway(`sprout/${n}/z`)]));
    const at = (h: number): Vec => add(o, mul(lean, h * high));
    const yaw = [20, -35, 8][n - 1]!;
    const organ = `seedling-${n}`;
    const stem = piece(`seedling-${n}-stem`, bone, "sunflower-sprout", 0.7, organ, asMesh(tube([at(-0.006), at(0.09), at(0.2), at(0.27)], [0.0085 * wide, 0.0078 * wide, 0.006 * wide, 0.005 * wide], 8)));
    const seedLeaves = [0, 180].map((side, k) => { const d: Vec = [Math.cos(rad(yaw + side)), 0.22, Math.sin(rad(yaw + side))]; const spine = arc(at(0.092), unit(d), DOWN, 0.075 * wide, 0.35, 6); return piece(`seedling-${n}-seedleaf-${k + 1}`, bone, "sunflower-seedleaf", 0.55, organ, asMesh(blade(spine, [0.008, 0.017, 0.022, 0.023, 0.021, 0.015, 0.005].map((w) => w * wide), unit(add(UP, mul(cross(unit(d), UP), 0.75))), 0.009 * wide))); });
    const pairs = [[0.17, 92, 0.12, 26, 62], [0.225, 6, 0.1, 44, 50], ...(n === 2 ? [] : [[0.265, 96, 0.062, 72, 20]])] as const;
    const leaves = pairs.flatMap(([h, turnBy, long, lift, bend], j) => [0, 180].flatMap((side, k) => {
      const { strips } = ribbed(at(h), { turnDeg: yaw + turnBy + side + 12 * sway(`sprout/${n}/${j}/${k}`), stalkM: 0.012, riseDeg: lift, lengthM: long * wide * (k === 0 ? 1 : 0.9), liftDeg: lift, arcDeg: bend, cupDeg: 24, broad: 0.82, edges: [-1, 0, 1] }, 0.008 * wide);
      return strips.map((mesh, half) => piece(`seedling-${n}-leaf-${j + 1}${"ab"[k]}${half + 1}`, bone, half === 0 ? "sunflower-young" : "sunflower-young-lit", half === 0 ? 0.55 : 0.7, organ, mesh));
    }));
    return [stem, ...seedLeaves, ...leaves];
  }).flat();
}

/** ✂️ The stubs of 1:50 and 1:100: hollow-looking stems cut on the slant so that the pale pith shows, thicker at the root collar, with the scars of the fallen leaves as knobs. */
function stubs(s: 50 | 100): VolumeSolid[] {
  const r = s === 50 ? 0.019 : 0.024;
  return per((n) => {
    const [o, bone, high] = [stand(n), `stem-${n}a`, [0.24, 0.15, 0.2][n - 1]!];
    const lean = unit(add(UP, [0.14 * sway(`stump/${n}/x`), 0, 0.14 * sway(`stump/${n}/z`)]));
    const at = (h: number): Vec => add(o, mul(lean, h));
    const organ = `stub-${n}`;
    const slant = unit(add(lean, [n === 2 ? 0.5 : -0.45, 0, -0.75]));
    const trunk = [piece(`stub-${n}-stem`, bone, "sunflower-stub", 0.45, organ, wavy(at(-0.006), lean, high * 0.42, r * 2, 6, [[0, 0.78, 0.66, 0], [0.2, 0.58, 0.52, 0], [1, 0.5, 0.45, 0]])), piece(`stub-${n}-top`, bone, "sunflower-stub", 0.45, organ, wavy(at(high * 0.38), lean, high * 0.62, r * 2, 6, [[0, 0.5, 0.45, 0], [1, 0.47, 0.43, 0]]))];
    const pith = piece(`stub-${n}-pith`, bone, "sunflower-pith", 0.85, organ, asMesh(egg(at(high * 0.995), unit(cross(slant, [0, 0, 1])), slant, [r * 1.02, r * 0.32, r * 0.92], 10, 5)));
    const scars = [0.3, 0.55, 0.78].map((t, k) => { const out = around(n, k * GOLDEN + n); return piece(`stub-${n}-scar-${k + 1}`, bone, "sunflower-stub", 0.35, organ, asMesh(egg(add(at(high * t), mul(out, r * 0.86)), out, UP, [r * 0.5, r * 0.36, r * 0.5], 8, 4))); });
    return [...trunk, pith, ...scars];
  }).flat();
}

/** 🍂️ What the harvest left on the hill at 1:50 and 1:100: a dry seed head lying on the soil, its dark face up and a crown of dry bracts about it, and shrivelled heart-shaped leaves arched over the soil. */
function harvest(s: 50 | 100): VolumeSolid[] {
  const wide = s === 100 ? 1.15 : 1;
  const [x, z] = [-0.05, -0.15];
  const face = unit([0.22, 0.88, -0.42]);
  const R = 0.068 * wide;
  const middle: Vec = [x, groundAt(x, z) + 0.052 * wide, z];
  const side = unit(cross(face, UP));
  const bracts = Array.from({ length: 14 }, (_, k): VolumeSolid => { const out = turn(side, face, (k * 2 * Math.PI) / 14 + 0.15 * sway(`dryhead/${k}`)); return piece(`dryhead-bract-${k + 1}`, "root-plate", "sunflower-bract-dry", 0.4, "dryhead", asMesh(blade(arc(add(middle, mul(out, R * 0.86)), unit(add(out, mul(face, 0.1))), mul(face, -1), 0.042 * wide * (0.8 + 0.4 * rnd(`dryhead/${k}/l`)), 0.5, 3), [0.017, 0.015, 0.009, 0.0015].map((w) => w * wide), face, 0.008 * wide))); });
  const head = [
    piece("dryhead-back", "root-plate", "sunflower-back-ripe", 0.45, "dryhead", wavy(add(middle, mul(face, -0.045)), face, 0.06, R * 2, 8, [[0, 0.16, 0.15, 0], [0.45, 0.42, 0.4, 0], [0.85, 0.53, 0.51, 0], [1, 0.5, 0.48, 0]])),
    piece("dryhead-face", "root-plate", "sunflower-disc-ripe", 0.2, "dryhead", asMesh(egg(add(middle, mul(face, 0.014)), face, side, [0.018, R * 0.92, R * 0.92], 14, 5))),
    piece("dryhead-eye", "root-plate", "sunflower-disc-seed", 0.5, "dryhead", asMesh(egg(add(middle, mul(face, 0.026)), face, side, [0.011, R * 0.45, R * 0.45], 12, 5))),
  ];
  const leaves = ([[-0.19, -0.13, 200, 0.17], [-0.06, 0.15, 120, 0.15], [0.21, 0.08, 20, 0.16], [-0.13, 0.05, 250, 0.13]] as const).flatMap(([a, b, turnDeg, long], i) => {
    const foot: Vec = [a, groundAt(a, b) + 0.004, b];
    return ribbed(foot, { turnDeg, stalkM: 0.02, riseDeg: 20, lengthM: long * wide, liftDeg: 40, arcDeg: 92, cupDeg: -26, broad: 0.72, skew: 0.14 * sway(`dryleaf/${i}`), edges: [-1, 0, 1] }, 0.008 * wide).strips.map((mesh, half) => piece(`dryleaf-${i + 1}-${half + 1}`, "root-plate", half === 0 ? "sunflower-litter" : "sunflower-litter-shade", half === 0 ? 0.6 : 0.45, `dryleaf-${i + 1}`, mesh));
  });
  return [...head, ...bracts, ...leaves];
}

const whole = (id: string, make: (n: number, s: Scale) => Shell, dress: { material: string; tone: number }, s: Scale): VolumeSolid[] => per((n) => solid(plant, `stem-${n}a`, `${id}-${n}`, make(n, s), dress));
const scales = (make: (s: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as Record<Scale, VolumeSolid[]>;

const parts = [
  part("stubs", { en: "Cut stem stubs", de: "Stängelstümpfe" }, "base", 0.3, scales((s) => (s <= 100 ? stubs(s as 50 | 100) : whole("stub", stub, { material: "sunflower-stub", tone: 0.5 }, s))), { en: "1:50 and 1:100: three stubs of 15 to 24 cm, 38 and 48 mm thick, cut on the slant so that the pale pith shows, with leaf scars; 1:200 and 1:500: raised to the printable 30 and 75 mm.", de: "1:50 und 1:100: drei Stümpfe von 15 bis 24 cm, 38 und 48 mm dick, schräg geschnitten, sodass das helle Mark zu sehen ist, mit Blattnarben; 1:200 und 1:500: auf die druckbaren 30 und 75 mm angehoben." }, "stems"),
  part("litter", { en: "Dry leaf litter and seed husks", de: "Dürres Laub und Samenschalen" }, "centre", 0.2, scales((s) => (s <= 100 ? harvest(s as 50 | 100) : litter(s))), { en: "1:50 and 1:100: a dry seed head of 14 cm lying on the soil with its bracts and four shrivelled heart-shaped leaves; 1:200: three leaves raised to the printable size, husks left out; 1:500: left out.", de: "1:50 und 1:100: ein dürrer Samenkorb von 14 cm, am Boden liegend, mit seinen Hüllblättern und vier eingeschrumpfte, herzförmige Blätter; 1:200: drei Blätter, auf die druckbare Grösse angehoben, ohne Schalen; 1:500: weggelassen." }, "soil"),
  part("seedlings", { en: "Seedlings", de: "Keimlinge" }, "base", 0.02, scales((s) => (s <= 100 ? seedlings(s as 50 | 100) : whole("seedling", seedling, green, s))), { en: "Each seedling is one organ that the stage resizes about its foot. 1:50 and 1:100: hypocotyl of 17 mm, two thick cotyledons of 7.5 cm and two or three crossed pairs of heart-shaped leaves in two halves about the midrib, 27 cm high; 1:200: stem of 27 mm with two pairs of blades of 6 cm width; 1:500: one bud-shaped mass of 22 by 14 cm.", de: "Jeder Keimling ist ein Organ, das die Phase um seinen Fusspunkt skaliert. 1:50 und 1:100: Hypokotyl von 17 mm, zwei dicke Keimblätter von 7,5 cm und zwei bis drei gekreuzte Paare herzförmiger Blätter in zwei Hälften um die Mittelrippe, 27 cm hoch; 1:200: Stängel von 27 mm mit zwei Spreitenpaaren von 6 cm Breite; 1:500: eine knospenförmige Masse von 22 auf 14 cm." }, "leaves"),
  part("young-plants", { en: "Young leafy plants", de: "Junge Blattpflanzen" }, "base", 1.5, scales((s) => whole("young", (n, at) => herb(n, at, 1.2, at === 500 ? 5 : at === 200 ? 7 : 10, at === 500 ? 0.3 : at === 200 ? 0.27 : 0.25), green, s)), { en: "Each plant is one mesh, 1.2 m high at full size, resized about its foot. 1:50 and 1:100: stem of 22 mm, ten heart-shaped leaves of 10 to 25 cm on petioles in a 137.5 degree spiral, three steep young leaves at the tip; 1:200: seven leaves, stem 30 mm; 1:500: five blades without petioles on a stem of 75 mm.", de: "Jede Pflanze ist ein Netz, in voller Grösse 1,2 m hoch, um den Fusspunkt skaliert. 1:50 und 1:100: Stängel von 22 mm, zehn herzförmige Blätter von 10 bis 25 cm an Stielen in einer Spirale von 137,5 Grad, drei steile junge Blätter an der Spitze; 1:200: sieben Blätter, Stängel 30 mm; 1:500: fünf Spreiten ohne Stiele an einem Stängel von 75 mm." }, "leaves"),
  part("budded-plants", { en: "Plants in bud", de: "Pflanzen mit Knospe" }, "base", 3.5, scales((s) => whole("budded", budded, full, s)), { en: "Each plant is one mesh of the stem, petioles and leaves of the plant itself at this scale, ending in an upright closed head of 14 cm turned to the sun; resized about its foot. 1:50: twelve pointed bracts around the head; 1:100: eight; 1:200 and 1:500: the head alone, at 1:500 raised to 9 cm.", de: "Jede Pflanze ist ein Netz aus Stängel, Blattstielen und Blättern der Pflanze selbst in diesem Massstab und endet in einem aufrechten, geschlossenen, zur Sonne gewandten Kopf von 14 cm; um den Fusspunkt skaliert. 1:50: zwölf spitze Hüllblätter um den Kopf; 1:100: acht; 1:200 und 1:500: nur der Kopf, bei 1:500 auf 9 cm angehoben." }, "leaves"),
  part("floret-ring", { en: "Ring of open disc florets", de: "Ring offener Röhrenblüten" }, "centre", 0.02, scales(ring), { en: "1:50 to 1:200: one band 24 mm wide on the disc of every head, which flowering shrinks from the rim to the centre; 1:500: below the printable feature.", de: "1:50 bis 1:200: ein 24 mm breites Band auf der Scheibe jedes Kopfs, das die Blüte vom Rand zur Mitte schrumpfen lässt; 1:500: unter der druckbaren Grösse." }, "heads"),
  part("corolla", { en: "Ray florets standing out of the disc", de: "Zungenblüten, die aus der Scheibe vorstehen" }, "base", 0.05, scales(corolla), { en: "1:50: 26 tongues of 7.5 to 9.5 cm on the rim of every head, each standing 26 to 52 degrees forward out of the plane of the disc and bent back at the tip, so that a head seen from the side shows a yellow cup in front of its green back; 1:100: 16 tongues; 1:200: 10 broad ones; 1:500: one yellow cup a head.", de: "1:50: 26 Zungen von 7,5 bis 9,5 cm am Rand jedes Kopfs, jede 26 bis 52 Grad nach vorn aus der Scheibenebene gestellt und an der Spitze zurückgebogen, sodass ein Kopf von der Seite einen gelben Kelch vor seiner grünen Rückseite zeigt; 1:100: 16 Zungen; 1:200: 10 breite; 1:500: ein gelber Kelch je Kopf." }, "heads"),
  part("tatters", { en: "Shrivelled ray tatters", de: "Verschrumpelte Blütenfetzen" }, "base", 0.01, scales(tatters), { en: "1:50: about twelve of twenty limp tongues of 3 to 6 cm that hang from the rim of every bent head and drop one by one; 1:100: about six of eleven; 1:200 and 1:500: below the printable feature.", de: "1:50: etwa zwölf von zwanzig schlaffen Zungen von 3 bis 6 cm, die vom Rand jedes geneigten Kopfs hängen und einzeln abfallen; 1:100: etwa sechs von elf; 1:200 und 1:500: unter der druckbaren Grösse." }, "heads"),
  ...AGES.flatMap((age) => [
    part(`heads-${age}`, age === "nod" ? { en: "Backs of the heads in flower and while the seeds fill", de: "Rückseiten der Köpfe in Blüte und Kornfüllung" } : { en: "Backs of the hanging ripe heads", de: "Rückseiten der hängenden reifen Köpfe" }, "base", 1.5, hung(age, "heads"), { en: "Each back is one mesh about the axis of the head as drawn, so that it hangs with the neck in the ripening pose: the cone-shaped receptacle that runs into the neck, as wide as the head of the plant at this scale, at every scale.", de: "Jede Rückseite ist ein Netz um die Achse des gezeichneten Kopfs, sodass sie in der Reifepose mit dem Hals hängt: der kegelförmige Blütenboden, der in den Hals übergeht, so breit wie der Kopf der Pflanze in diesem Massstab, in jedem Massstab." }, "heads"),
    part(`bracts-${age}`, age === "nod" ? { en: "Green bracts around the heads", de: "Grüne Hüllblätter um die Köpfe" } : { en: "Dry bracts around the ripe heads", de: "Dürre Hüllblätter um die reifen Köpfe" }, "base", 0.1, hung(age, "bracts"), { en: "1:50: sixteen pointed bracts of 5 to 7 cm in a ring at the rim of every head, laid back over the receptacle, one mesh a head; 1:100: nine broader ones; 1:200 and 1:500: left out.", de: "1:50: sechzehn spitze Hüllblätter von 5 bis 7 cm als Kranz am Rand jedes Kopfs, über den Blütenboden zurückgelegt, ein Netz je Kopf; 1:100: neun breitere; 1:200 und 1:500: weggelassen." }, "heads"),
    part(`faces-${age}`, age === "nod" ? { en: "Seed faces of the nodding heads", de: "Kernflächen der nickenden Köpfe" } : { en: "Seed faces of the hanging ripe heads", de: "Kernflächen der hängenden reifen Köpfe" }, "base", 2.4, hung(age, "faces"), { en: "Each face is one mesh: the domed disc packed with seeds on the front of the receptacle, at every scale.", de: "Jede Fläche ist ein Netz: die gewölbte, dicht mit Kernen besetzte Scheibe vorn auf dem Blütenboden, in jedem Massstab." }, "heads"),
  ]),
  part("limp-leaves", { en: "Limp, shrivelled leaves", de: "Schlaffe, verschrumpelte Blätter" }, "base", 0.5, scales((s) => limp(s, 3)), { en: "One hanging, rolled blade at the end of every petiole of the plant at this scale, two thirds as long as the living leaf; the lowest three of every stem have dropped. 1:200 and 1:500: blades raised to the printable width.", de: "Eine hängende, eingerollte Spreite am Ende jedes Blattstiels der Pflanze in diesem Massstab, zwei Drittel so lang wie das lebende Blatt; die untersten drei jedes Stängels sind abgefallen. 1:200 und 1:500: Spreiten auf die druckbare Breite angehoben." }, "leaves"),
  part("snow", { en: "Snow on the hill", de: "Schnee auf dem Damm" }, "centre", 12, scales(blanket), { en: "One blanket about 3 cm deep that follows the soil hill down to the ground at every scale; stems and stubs stand through it.", de: "Eine etwa 3 cm hohe Decke, die dem Erddamm bis zum Boden folgt, in jedem Massstab; Stängel und Stümpfe ragen hindurch." }, "soil"),
];

const none = look(0);
const [lower, upper] = split(plant, "sunflower-leaf", (leaf) => heightOf(plant, leaf) < 0.8);
const gone = { stems: none, leaves: none, "leaves-lower": none, rays: none, discs: none };
const season: Season = {
  asset: "sunflower",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Stages after the BBCH scale of sunflower and the habitat calendar; young stages and stubble are meshes of their own size on the lowest stem bones, later stages age the plant as drawn.", de: "Phasen nach der BBCH-Skala der Sonnenblume und dem Standortkalender; junge Stadien und Stoppeln sind Netze eigener Grösse auf den untersten Stängelknochen, spätere Phasen lassen die gezeichnete Pflanze altern." } },
  summary: { en: "A group of three common sunflowers (Helianthus annuus) on a hilled soil ridge, up to 2.48 m tall: stout bristly stems, sixteen long-petioled, heart-shaped leaves per plant set in a spiral, and nodding heads up to 34 cm across.", de: "Eine Gruppe aus drei Sonnenblumen (Helianthus annuus) auf einem angehäufelten Erddamm, bis 2,48 m hoch: kräftige, borstige Stängel, je Pflanze sechzehn langgestielte, herzförmige Blätter in einer Spirale und nickende Körbe bis 34 cm Durchmesser." },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Wind", de: "Wind" }, storm: { en: "Storm", de: "Sturm" } },
  materials: [
    tint("sunflower-young", { en: "Young sunflower green", de: "Junges Sonnenblumengrün" }, "#86a352"),
    tint("sunflower-young-lit", { en: "Young sunflower green in the light", de: "Junges Sonnenblumengrün im Licht" }, "#a3be69"),
    tint("sunflower-seedleaf", { en: "Thick seed leaf", de: "Dickes Keimblatt" }, "#6c9048"),
    tint("sunflower-sprout", { en: "Pale stem of the seedling", de: "Blasser Keimstängel" }, "#b9c48a"),
    tint("sunflower-pith", { en: "Pale pith of a cut stem", de: "Helles Mark eines geschnittenen Stängels" }, "#e2d7b4"),
    tint("sunflower-litter-shade", { en: "Dry sunflower leaf, shaded half", de: "Dürres Sonnenblumenblatt, schattige Hälfte" }, "#755f42"),
    tint("sunflower-leaf-ageing", { en: "Ageing sunflower leaf", de: "Alterndes Sonnenblumenblatt" }, "#6f7a3c"),
    tint("sunflower-leaf-yellow", { en: "Yellowed sunflower leaf", de: "Vergilbtes Sonnenblumenblatt" }, "#bfa94a"),
    tint("sunflower-leaf-dry", { en: "Shrivelled dark brown sunflower leaf", de: "Verschrumpeltes dunkelbraunes Sonnenblumenblatt" }, "#5f4a33"),
    tint("sunflower-back", { en: "Lemon-yellow back of a ripening head", de: "Zitronengelbe Rückseite eines reifenden Kopfs" }, "#d3c25a"),
    tint("sunflower-back-ripe", { en: "Brown back of a ripe head", de: "Braune Rückseite eines reifen Kopfs" }, "#7a5a36"),
    tint("sunflower-floret", { en: "Open disc florets with pollen", de: "Offene Röhrenblüten mit Pollen" }, "#c08a2a"),
    tint("sunflower-leaf-wilted", { en: "Wilted sunflower leaf", de: "Welkes Sonnenblumenblatt" }, "#77824f"),
    tint("sunflower-leaf-frosted", { en: "Frost-blackened sunflower leaf", de: "Frostgeschwärztes Sonnenblumenblatt" }, "#3f3a2b"),
    tint("sunflower-stem-dry", { en: "Dry sunflower stem", de: "Dürrer Sonnenblumenstängel" }, "#9a7d55", { densityKgM3: 300 }),
    tint("sunflower-ray-wilted", { en: "Wilted ray florets", de: "Verwelkte Zungenblüten" }, "#8d6a33"),
    tint("sunflower-disc-seed", { en: "Disc packed with grey-striped seeds", de: "Scheibe voller grau gestreifter Kerne" }, "#5e554b"),
    tint("sunflower-disc-ripe", { en: "Ripe dark seed head", de: "Reifer dunkler Samenkorb" }, "#3b2e25"),
    tint("sunflower-bract", { en: "Green bract", de: "Grünes Hüllblatt" }, "#7d9147"),
    tint("sunflower-bract-dry", { en: "Dry brown bract", de: "Dürres braunes Hüllblatt" }, "#6b553a"),
    tint("sunflower-stub", { en: "Grey-brown stem stub", de: "Graubrauner Stängelstumpf" }, "#8c7d68"),
    tint("sunflower-litter", { en: "Dry sunflower litter", de: "Dürre Sonnenblumenstreu" }, "#927a58"),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f0f2f3", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
  ],
  colours: { "sunflower-leaf": "#55733a", "sunflower-stem": "#7c9150", "sunflower-ray": "#e6b422", "sunflower-disc": "#4c3626", "sunflower-soil": "#6a5847" },
  tissues: [
    { id: "stems", title: { en: "Stems, petioles and necks", de: "Stängel, Blattstiele und Hälse" }, materials: ["sunflower-stem"], pivot: "base" },
    { id: "leaves-lower", title: { en: "Lower leaves", de: "Untere Blätter" }, materials: ["sunflower-leaf"], ids: lower, pivot: "base" },
    { id: "leaves", title: { en: "Leaves", de: "Blätter" }, materials: ["sunflower-leaf"], ids: upper, pivot: "base" },
    { id: "rays", title: { en: "Ray florets", de: "Zungenblüten" }, materials: ["sunflower-ray"], pivot: "base" },
    { id: "discs", title: { en: "Receptacles with disc", de: "Blütenböden mit Scheibe" }, materials: ["sunflower-disc"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "stubble", gone, { stubs: look(1), litter: look([1, 0.5]) }, { en: "Harvested: the hill with three cut stubs, a dry seed head and shrivelled leaves that weather away.", de: "Abgeerntet: der Damm mit drei Stümpfen, einem dürren Samenkorb und eingeschrumpften Blättern, die verwittern." }),
    stage(plant, "seedling", gone, { seedlings: look(1, [0.5, 1]) }, { en: "Seedlings grow from 13 to 27 cm.", de: "Keimlinge wachsen von 13 auf 27 cm." }),
    stage(plant, "growing", gone, { "young-plants": look(1, [0.18, 0.55, 1], ["sunflower-young", "sunflower-leaf"]) }, { en: "Leafy plants grow from 0.2 to 1.2 m and darken.", de: "Blattpflanzen wachsen von 0,2 auf 1,2 m und werden dunkler." }),
    stage(plant, "budding", gone, { "budded-plants": look(1, [0.55, 1]) }, { en: "Plants with all leaves and an upright green bud grow from 1.3 m to full height.", de: "Pflanzen mit allen Blättern und aufrechter grüner Knospe wachsen von 1,3 m auf volle Höhe." }),
    stage(plant, "flowering", { stems: look(1), leaves: look(1), "leaves-lower": look(1), rays: look(1, [0.45, 1, 1, 1]), discs: look(1) }, { "floret-ring": look(1, [1, 0.35]), corolla: look(1, [0.35, 0.9, 1, 1]), "heads-nod": look(1, 1, "sunflower-bract"), "bracts-nod": look(1) }, { en: "Bloom: the rays unfold into a yellow cup around the dark disc and lengthen to a third of it, the ring of open florets moves from the rim to the centre; behind, the green back with its ring of bracts.", de: "Blüte: die Zungenblüten entfalten sich zu einem gelben Kelch um die dunkle Scheibe und strecken sich auf ein Drittel davon, der Ring offener Röhrenblüten wandert vom Rand zur Mitte; dahinter die grüne Rückseite mit ihrem Kranz aus Hüllblättern." }),
    { ...stage(plant, "seed-filling", { stems: look(1), leaves: look(1, 1, ["sunflower-leaf", "sunflower-leaf-ageing"]), "leaves-lower": look([1, 1, 1, 0.8, 0.6], [1, 0.85], ["sunflower-leaf", "sunflower-leaf-yellow"]), rays: look([1, 0.4, 0, 0, 0], [1, 0.9], ["sunflower-ray", "sunflower-ray-wilted"]), discs: none }, { corolla: look([1, 0.5, 0, 0, 0], [1, 0.7], ["sunflower-ray", "sunflower-ray-wilted"]), tatters: look([0, 0.7, 1, 0.7, 0.4]), "heads-nod": look(1, 1, ["sunflower-bract", "sunflower-back"]), "bracts-nod": look(1), "faces-nod": look(1, 1, ["sunflower-disc", "sunflower-disc-seed"]) }, { en: "The heavy heads hang on bent necks, the back turns from green to pale yellow inside its ring of green bracts, the rays wilt to brown tatters and drop, the lower leaves yellow.", de: "Die schweren Köpfe hängen an gebogenen Hälsen, die Rückseite wird in ihrem Kranz grüner Hüllblätter von grün blassgelb, die Zungenblüten welken zu braunen Fetzen und fallen, die unteren Blätter vergilben." }), pose: "ripening" },
    { ...stage(plant, "ripe-dry", { stems: look(1, 1, ["sunflower-stem", "sunflower-stem-dry"]), leaves: look([1, 0.45, 0], [1, 0.6], ["sunflower-leaf-ageing", "sunflower-leaf-dry"]), "leaves-lower": look([0.6, 0, 0], [0.85, 0.55], ["sunflower-leaf-yellow", "sunflower-leaf-dry"]), rays: none, discs: none }, { tatters: look([0.4, 0, 0]), "heads-droop": look(1, 1, ["sunflower-back", "sunflower-back-ripe"]), "bracts-droop": look(1, 1, ["sunflower-bract", "sunflower-bract-dry"]), "faces-droop": look(1, 1, ["sunflower-disc-seed", "sunflower-disc-ripe"]), "limp-leaves": look([0, 0.6, 1]) }, { en: "The whole plant dries: stems tan, leaves hang limp and dark brown from the stem, the lowest gone, heads hang face down and turn brown.", de: "Die ganze Pflanze verdorrt: Stängel hellbraun, die Blätter hängen schlaff und dunkelbraun am Stängel, die untersten fehlen, die Köpfe hängen nach unten und werden braun." }), pose: "ripening" },
  ],
  weather: {
    snow: { tissues: { leaves: { share: 1, size: 0.9 }, "leaves-lower": { share: 1, size: 0.9 } }, parts: ["snow"], notes: { en: "A blanket on the hill; leaves sag.", de: "Eine Decke auf dem Damm; die Blätter sacken zusammen." } },
    drought: { tissues: { leaves: { share: 1, size: 0.84, material: "sunflower-leaf-wilted" }, "leaves-lower": { share: 0.8, size: 0.75, material: "sunflower-leaf-yellow" }, rays: { share: 1, size: 0.85 } }, parts: [], notes: { en: "Leaves wilt and fold in, the lowest yellow and drop.", de: "Die Blätter welken und rollen sich ein, die untersten vergilben und fallen." } },
    frost: { tissues: { leaves: { share: 1, size: 0.8, material: "sunflower-leaf-frosted" }, "leaves-lower": { share: 1, size: 0.8, material: "sunflower-leaf-frosted" }, rays: { share: 0.8, size: 0.7, material: "sunflower-ray-wilted" } }, parts: [], notes: { en: "Frost below -3 °C blackens leaves and rays.", de: "Frost unter -3 °C schwärzt Blätter und Zungenblüten." } },
  },
  swatches: keepSwatches("sunflower", {
    goofy: { "sunflower-young-lit": "grass", "sunflower-seedleaf": "grass", "sunflower-sprout": "grass", "sunflower-pith": "cream", "sunflower-litter-shade": "shade", "sunflower-bract-dry": "shade", "sunflower-back": "sunflower", "sunflower-back-ripe": "shade", "sunflower-floret": "sunflower", "sunflower-young": "grass", "sunflower-leaf-ageing": "grass", "sunflower-leaf-yellow": "sunflower", "sunflower-leaf-dry": "shade", "sunflower-leaf-wilted": "grass", "sunflower-leaf-frosted": "ink", "sunflower-stem-dry": "shade", "sunflower-ray-wilted": "shade", "sunflower-disc-seed": "shade", "sunflower-disc-ripe": "ink", "sunflower-bract": "grass", "sunflower-stub": "shade", "sunflower-litter": "shade", "season-snow": "cream" },
    aquarell: { "sunflower-young-lit": "sap-green-pale", "sunflower-seedleaf": "sap-green", "sunflower-sprout": "yellow-ochre-pale", "sunflower-pith": "paper", "sunflower-litter-shade": "burnt-sienna", "sunflower-bract-dry": "burnt-sienna", "sunflower-back": "yellow-ochre-pale", "sunflower-back-ripe": "burnt-sienna", "sunflower-floret": "yellow-ochre", "sunflower-young": "sap-green-pale", "sunflower-leaf-ageing": "sap-green", "sunflower-leaf-yellow": "yellow-ochre", "sunflower-leaf-dry": "burnt-sienna", "sunflower-leaf-wilted": "sap-green-pale", "sunflower-leaf-frosted": "sepia", "sunflower-stem-dry": "burnt-sienna-pale", "sunflower-ray-wilted": "burnt-sienna", "sunflower-disc-seed": "neutral-tint", "sunflower-disc-ripe": "sepia", "sunflower-bract": "sap-green", "sunflower-stub": "neutral-tint-pale", "sunflower-litter": "burnt-sienna-pale", "season-snow": "paper" },
    manga: { "sunflower-young-lit": "white", "sunflower-seedleaf": "tone-light", "sunflower-sprout": "white", "sunflower-pith": "white", "sunflower-litter-shade": "tone-dark", "sunflower-bract-dry": "tone-dark", "sunflower-back": "white", "sunflower-back-ripe": "tone-dark", "sunflower-floret": "tone-light", "sunflower-young": "white", "sunflower-leaf-ageing": "tone-light", "sunflower-leaf-yellow": "tone-light", "sunflower-leaf-dry": "tone-dark", "sunflower-leaf-wilted": "tone-light", "sunflower-leaf-frosted": "black", "sunflower-stem-dry": "tone-light", "sunflower-ray-wilted": "tone-dark", "sunflower-disc-seed": "tone-dark", "sunflower-disc-ripe": "black", "sunflower-bract": "tone-light", "sunflower-stub": "tone-light", "sunflower-litter": "tone-light", "season-snow": "white" },
    futuristic: { "sunflower-young-lit": "cyan", "sunflower-seedleaf": "visor", "sunflower-sprout": "hull-lift", "sunflower-pith": "glow", "sunflower-litter-shade": "hull", "sunflower-bract-dry": "hull", "sunflower-back": "glow", "sunflower-back-ripe": "hull", "sunflower-floret": "magenta", "sunflower-young": "holo", "sunflower-leaf-ageing": "visor", "sunflower-leaf-yellow": "hull-lift", "sunflower-leaf-dry": "hull", "sunflower-leaf-wilted": "visor", "sunflower-leaf-frosted": "hull-deep", "sunflower-stem-dry": "hull", "sunflower-ray-wilted": "hull", "sunflower-disc-seed": "hull", "sunflower-disc-ripe": "hull-deep", "sunflower-bract": "visor", "sunflower-stub": "hull", "sunflower-litter": "hull", "season-snow": "glow" },
    retro: { "sunflower-young-lit": "mustard-flat", "sunflower-seedleaf": "teal-flat", "sunflower-sprout": "mustard-flat", "sunflower-pith": "cream", "sunflower-litter-shade": "brown-black", "sunflower-bract-dry": "burnt-orange-flat", "sunflower-back": "mustard-flat", "sunflower-back-ripe": "burnt-orange-flat", "sunflower-floret": "mustard-flat", "sunflower-young": "teal-flat", "sunflower-leaf-ageing": "teal-flat", "sunflower-leaf-yellow": "mustard-flat", "sunflower-leaf-dry": "burnt-orange-flat", "sunflower-leaf-wilted": "teal-flat", "sunflower-leaf-frosted": "brown-black", "sunflower-stem-dry": "mustard-flat", "sunflower-ray-wilted": "burnt-orange-flat", "sunflower-disc-seed": "brown-black", "sunflower-disc-ripe": "brown-black", "sunflower-bract": "teal-flat", "sunflower-stub": "cream", "sunflower-litter": "burnt-orange-flat", "season-snow": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
