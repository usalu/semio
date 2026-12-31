/** 🌽️ The seasons of the maize row (Zea mays): `node maize-row.ts [out.json]` writes `🗂️catalog/🌳️vegetation/maize-row/🍂️season/🔣️.json`.
 *
 * An annual: stubble, seedlings, the knee-high funnel and the shooting plant are bodies of their own size, each plant one closed mesh on the lowest bone of its stalk that the stage resizes about the foot; from tasseling on the authored row stands, and when ripe its ears hang tip down in open husks and its leaves break over.
 *
 * @see ./lib.ts — the meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, cross, dot, look, mul, part, rad, readPlant, rnd, SCALES, stage, sub, sway, tint, turn, unit, world, UP, DOWN, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { arc, blade, egg, join, shellOf, solid, tube, type Shell } from "./lib.ts";
import { classes } from "../f10/lib.ts";
import { skin } from "../r6/lib.ts";

const plant = readPlant("maize-row", { wood: ["maize-stalk"], foliage: ["maize-leaf"] });
const PLANTS = [1, 2, 3, 4, 5, 6] as const;
const LEAVES = [1, 2, 3, 4, 5, 6, 7, 8] as const;
const bodyAt = (s: Scale): readonly VolumeSolid[] => (plant.asset.volumes[`${s}`] as { body: readonly VolumeSolid[] }).body;
const per = <T>(make: (n: number) => T): T[] => PLANTS.map(make);
const scales = (make: (s: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as Record<Scale, VolumeSolid[]>;
/** 🔬️ The smallest printable feature of a scale with a margin, metres (0.2 mm on paper). */
const feat = (s: Scale): number => (0.22 * s) / 1000;
/** 🦶️ Where a plant leaves the soil: the crest of the ridge above the foot of its stalk. */
const foot = (n: number): Vec => add(plant.frames[`stalk-${n}-lo`]!.o, [0, 0.1, 0]);
/** ↔️ The horizontal direction the leaves of a plant with an odd number point to: its leaf plane, turned from plant to plant. */
const plane = (n: number): Vec => unit([plant.frames[`leaf-${n}-1`]!.u[0], 0, plant.frames[`leaf-${n}-1`]!.u[2]]);
const flat = (v: Vec): Vec => unit([v[0], 0, v[2]]);
const RIDGE: readonly (readonly [number, number])[] = [[-0.21, 0], [-0.16, 0.05], [-0.09, 0.09], [0, 0.1], [0.09, 0.09], [0.16, 0.05], [0.21, 0]];
/** ⛰️ The height of the ridge surface at the distance `z` from the row. */
function ridgeAt(z: number): number {
  for (let i = 1; i < RIDGE.length; i++) if (z <= RIDGE[i]![0]) return RIDGE[i - 1]![1] + ((RIDGE[i]![1] - RIDGE[i - 1]![1]) * (z - RIDGE[i - 1]![0])) / (RIDGE[i]![0] - RIDGE[i - 1]![0]);
  return 0;
}
const young = { material: "maize-young", tone: 0.62 };

/** 🎗️ A strap leaf: `length` long, `half` wide at its broadest, rising at `liftDeg` towards `out` and arching over by `bend`. */
function strap(base: Vec, out: Vec, liftDeg: number, length: number, half: number, bend: number, s: Scale, sections = 6, round = false): Shell {
  const d = unit(add(mul(out, Math.cos(rad(liftDeg))), mul(UP, Math.sin(rad(liftDeg)))));
  const spine = arc(base, d, unit(add(DOWN, mul(out, 0.35))), length, bend, sections);
  const widths = spine.map((_, i) => {
    const t = i / sections;
    return half * Math.max(0.06, round ? Math.sin(Math.PI * Math.min(1, 0.2 + 0.8 * t)) ** 0.6 : Math.min(1, 0.55 + 1.6 * t) * Math.min(1, 2.6 * (1 - t) ** 0.8));
  });
  const roll = 0.55 + 0.6 * rnd(`maize-strap/${Math.round(length * 1e4)}/${Math.round(liftDeg * 10)}`);
  const side = cross(UP, out);
  return blade(spine, widths, unit(add(mul(UP, Math.cos(roll)), mul(side, (side[2] > 0 ? 1 : -1) * Math.sin(roll)))), Math.max(0.0015, feat(s) * 0.1), 0.25);
}

/** 🌱️ A seedling 20 cm high: a short sheath, the first round-tipped leaf and two to three narrow leaves unrolling from the whorl, all in one plane. */
function seedling(n: number, s: Scale): Shell {
  const f = feat(s);
  const [o, a] = [foot(n), plane(n)];
  const r = Math.max(0.005, f * 0.3);
  const wide = s === 50 ? 1 : s === 100 ? 1.5 : s === 200 ? 2.4 : 4.5;
  const at = (h: number): Vec => add(o, mul(UP, h));
  const tilt = 6 * sway(`maize-seedling/${n}`);
  if (s === 500) return egg(at(0.1), UP, a, [0.11, 0.065, 0.065], 6, 3, 0.4);
  return join(
    tube([at(-0.01), at(0.06)], [r, r * 0.9], 5),
    strap(at(0.03), a, 28 + tilt, 0.065, 0.0085 * wide, 0.15, s, 4, true),
    strap(at(0.045), mul(a, -1), 62 + tilt, 0.17, 0.0075 * wide, 0.45, s, 5),
    strap(at(0.055), a, 70 - tilt, 0.19, 0.007 * wide, 0.4, s, 5),
    ...(s === 50 || s === 100 ? [strap(at(0.06), mul(a, -1), 84, 0.13, 0.005 * wide, 0.1, s, 4)] : []),
  );
}

/** 🌿️ A knee-high plant of 0.7 m: six arching leaves in two ranks from a funnel of sheaths, no stalk showing. */
function funnel(n: number, s: Scale): Shell {
  const f = feat(s);
  const [o, a] = [foot(n), plane(n)];
  const r = Math.max(0.013, f * 0.35);
  const wide = s === 50 || s === 100 ? 1 : s === 200 ? 1.3 : 2.4;
  const count = s === 500 ? 4 : 6;
  const at = (h: number): Vec => add(o, mul(UP, h));
  const shells: Shell[] = [tube([at(-0.01), at(0.12), at(0.26)], [r, r * 0.95, r * 0.6], s === 50 ? 8 : 6)];
  for (let k = 0; k < count; k++) {
    const t = k / (count - 1);
    const key = `maize-funnel/${n}/${k}`;
    const out = turn(mul(a, k % 2 === 0 ? 1 : -1), UP, 0.8 * sway(`${key}/yaw`));
    const length = (0.3 + 0.36 * Math.sin(Math.PI * (0.25 + 0.6 * t))) * (0.93 + 0.14 * rnd(key));
    shells.push(strap(at(0.04 + 0.2 * t), out, 44 + 38 * t + 10 * sway(`${key}/lift`), length, 0.032 * wide * (0.75 + 0.35 * Math.sin(Math.PI * (0.2 + 0.6 * t))), 0.62 - 0.3 * t, s, s === 50 ? 7 : 5));
  }
  return join(...shells);
}

/** 🎋️ The plant of this scale without tassel and ear, a spindle of rolled young leaves at its top: the shooting plant. */
function shooting(n: number, s: Scale): Shell {
  const own = bodyAt(s).filter((x) => [`stalk-${n}-`, `node-${n}-`, `leaf-${n}-`].some((p) => x.id.startsWith(p)));
  const top = add(plant.frames[`tassel-${n}`]!.o, [0, -0.02, 0]);
  const a = plane(n);
  const wide = s === 50 || s === 100 ? 1 : s === 200 ? 1.5 : 3;
  return join(shellOf(plant, own), strap(top, a, 80, 0.42, 0.02 * wide, 0.22, s, 5), strap(top, mul(a, -1), 86, 0.3, 0.014 * wide, 0.1, s, 4));
}

/** ✂️ A cut stalk stub of 15 to 30 cm with a frayed end. */
function stub(n: number, s: Scale): Shell {
  const f = feat(s);
  const o = foot(n);
  const r = 0.0154;
  const h = 0.15 + 0.15 * rnd(`maize-stub/${n}`);
  const lean: Vec = [0.05 * sway(`maize-stub/${n}/x`), 1, 0.08 * sway(`maize-stub/${n}/z`)];
  const top = add(o, mul(unit(lean), h));
  const frays = s === 50 || s === 100 ? [0, 1, 2].map((k) => {
    const out = turn([1, 0, 0], UP, k * 2.1 + rnd(`maize-stub/${n}/fray`) * 6);
    return blade(arc(add(top, mul(out, r * 0.5)), unit(add(UP, mul(out, 0.5))), out, Math.max(0.035 + 0.03 * rnd(`maize-stub/${n}/${k}`), f * 1.2), 0.4, 3), [r * 0.7, r * 0.6, r * 0.4, 0.002], out, Math.max(0.003, f * 0.2));
  }) : [];
  const props = s === 50 || s === 100 ? [0, 1, 2].map((k) => {
    const out = turn([1, 0, 0], UP, k * 2.09 + rnd(`maize-stub/${n}/prop`) * 6);
    return tube([add(o, [0, 0.05, 0]), add(add(o, mul(out, 0.035)), [0, 0.015, 0]), add(add(o, mul(out, 0.05)), [0, -0.008, 0])], [Math.max(0.0045, f * 0.3), Math.max(0.0045, f * 0.3), Math.max(0.004, f * 0.28)], 5);
  }) : [];
  return join(tube([sub(o, [0, 0.005, 0]), top], [r * 1.05, r], s === 50 ? 8 : 6), ...frays, ...props);
}

/** 🍂️ Chopped leaf and stalk pieces lying on the ridge. */
function litter(s: Scale): VolumeSolid[] {
  const f = feat(s);
  const count = s === 50 ? 22 : s === 100 ? 14 : s === 200 ? 8 : 4;
  return Array.from({ length: count }, (_, i) => {
    const key = `maize-litter/${s}/${i}`;
    const x = -0.52 + (1.04 * (i + 0.5)) / count + 0.03 * sway(`${key}/x`);
    const z = 0.1 * sway(`${key}/z`);
    const yaw = rnd(`${key}/yaw`) * Math.PI;
    const lay: Vec = [Math.cos(yaw), 0, Math.sin(yaw)];
    const length = Math.max(0.08 + 0.09 * rnd(`${key}/l`), f * 1.6);
    const half = Math.max(0.016 + 0.012 * rnd(`${key}/w`), f * 0.6);
    const ends = [-1, 1].map((e) => add([x, 0, z], mul(lay, (e * length) / 2))).map((p) => [p[0], Math.max(-0.18, Math.min(0.18, p[2]))] as const).map(([px, pz]) => [px, ridgeAt(pz) + 0.012, pz] as Vec);
    const mid: Vec = [x, ridgeAt(z) + 0.02, z];
    return solid(plant, "ridge", `litter-${i + 1}`, blade([ends[0]!, mid, ends[1]!], [half * 0.8, half, half * 0.7], UP, Math.max(0.003, f * 0.2), 0.3 * sway(`${key}/curl`)), { material: "maize-litter", tone: 0.6 }, { sheet: true });
  });
}

/** 🌽️ The tip of a ripe ear about the axis of the ear as drawn, so that the `ripe-ears` pose tilts it with the ear: the papery husks split open and laid back, and the golden kernels of the cob tip showing between them. */
function ripe(n: number, s: Scale): Record<"husks" | "cobs", VolumeSolid> {
  const f = feat(s);
  const bone = `ear-${n}`;
  const frame = plant.frames[bone]!;
  const own = shellOf(plant, bodyAt(s).filter((x) => x.bone === bone && x.material === "maize-husk" && !x.id.endsWith("-3"))).v.map((p) => [dot(sub(p, frame.o), frame.u), dot(sub(p, frame.o), frame.v), dot(sub(p, frame.o), frame.w)] as Vec);
  const end = Math.max(...own.map((p) => p[0]));
  const near = own.filter((p) => p[0] > end - 0.1);
  const [cy, cz] = [1, 2].map((i) => (Math.min(...near.map((p) => p[i as 1 | 2])) + Math.max(...near.map((p) => p[i as 1 | 2]))) / 2) as [number, number];
  const girth = Math.max(...own.filter((p) => p[0] > end - 0.14 && p[0] < end - 0.06).map((p) => Math.hypot(p[1] - cy, p[2] - cz)), 0.02);
  const r = Math.max(girth, f * 0.56);
  const at = (x: number): Vec => world(frame, [x, cy, cz]);
  const [u, side] = [frame.u, frame.w];
  const fine = s === 50 || s === 100;
  const start = Math.min(...own.map((p) => p[0]));
  const husks = (fine ? [0, 1, 2, 3, 4] : [0, 2, 4]).map((k) => {
    const out = turn(unit(cross(u, side)), u, 0.5 + k * 1.257);
    const open = 0.25 + 0.3 * rnd(`maize-husk/${n}/${k}`);
    const length = (end - start) * (0.95 + 0.2 * rnd(`maize-husk/${n}/${k}/l`));
    const half = Math.max(r * (fine ? 0.8 : 1.3), f * 0.55);
    return blade(arc(add(at(start + 0.015), mul(out, r * 0.8)), unit(add(u, mul(out, 0.1))), out, length, open, 5), [half * 0.7, half, half, half * 0.85, half * 0.5, 0.003], out, Math.max(0.003, f * 0.2), -0.3);
  });
  return {
    husks: solid(plant, bone, `ripe-husk-${n}`, join(...husks), { material: "maize-husk-dry", tone: 0.8 }),
    cobs: solid(plant, bone, `ripe-cob-${n}`, egg(at(end - 0.05), u, side, [0.075, r * 0.92, r * 0.92], s === 50 ? 10 : 8, 5, 0.45), { material: "maize-kernel", tone: 0.7 }),
  };
}

/** 🥀️ A dry leaf broken over: it leaves the stalk as the living leaf does, snaps and hangs. */
function broken(s: Scale): VolumeSolid[] {
  const f = feat(s);
  return per((n) => LEAVES.map((k) => {
    const bone = `leaf-${n}-${k}`;
    const frame = plant.frames[bone]!;
    const length = plant.asset.rig.bones.find((b) => b.id === bone)!.lengthM;
    const key = `maize-broken/${n}/${k}`;
    const snap = (k <= 2 ? 0.16 : k >= 7 ? 0.5 : 0.3) + 0.12 * rnd(key);
    const out = flat(frame.u);
    const knee = add(add(frame.o, mul(frame.u, length * snap)), mul(UP, length * snap * 0.25));
    const fall = unit(add(DOWN, mul(out, 0.18 + 0.2 * rnd(`${key}/fall`))));
    const rest = Math.min(length * (1 - snap) * 0.92, (knee[1] - 0.13) / -fall[1]);
    const spine = [frame.o, add(frame.o, mul(unit(sub(knee, frame.o)), length * snap * 0.55)), knee, add(knee, add(mul(out, 0.02), mul(fall, rest * 0.12))), add(knee, mul(fall, rest * 0.5)), add(knee, add(mul(fall, rest), mul(out, -0.03 * sway(`${key}/tip`))))];
    const half = Math.max(0.034, f * 0.55);
    return solid(plant, bone, `broken-${n}-${k}`, blade(spine, [half * 0.6, half * 0.9, half * 0.75, half * 0.8, half * 0.6, half * 0.12], unit(add(UP, mul(out, 0.3))), Math.max(0.003, f * 0.2), 0.45 * sway(`${key}/curl`)), { material: "maize-straw", tone: 0.72 }, { sheet: true });
  })).flat();
}

/** ❄️ A snow blanket over the ridge. */
const blanket = (): VolumeSolid[] => {
  const across = [[-0.235, 0], [-0.17, 0.075], [-0.09, 0.128], [0, 0.142], [0.09, 0.128], [0.17, 0.075], [0.235, 0]] as const;
  return [skin(plant.frames as never, { id: "snow-ridge", bone: "ridge", material: "season-snow", tone: 0.96 }, Array.from({ length: 15 }, (_, i) => { const x = -0.73 + (1.46 * i) / 14; const end = Math.min(1, 0.1 + (0.73 - Math.abs(x)) / 0.16); return across.map(([z, y], k): Vec => [x, y * end * (1 + 0.05 * sway(`maize/snow/${i}/${k}`)), z * (0.6 + 0.4 * end)]); })).solid as VolumeSolid];
};

const whole = (id: string, make: (n: number, s: Scale) => Shell, dress: { material: string; tone: number }, s: Scale, flags = {}): VolumeSolid[] => per((n) => solid(plant, `stalk-${n}-lo`, `${id}-${n}`, make(n, s), dress, flags));

const parts = [
  part("stubs", { en: "Cut stalk stubs", de: "Halmstümpfe" }, "base", 0.5, { 50: whole("stub", stub, { material: "maize-stub", tone: 0.7 }, 50), 100: whole("stub", stub, { material: "maize-stub", tone: 0.7 }, 100), 200: whole("stub", stub, { material: "maize-stub", tone: 0.7 }, 200, { slender: true }), 500: whole("stub", stub, { material: "maize-stub", tone: 0.7 }, 500, { slender: true }) }, { en: "Six stubs of 15 to 30 cm at their true 31 mm. 1:50 and 1:100: each with three frayed splinters at the cut; 1:200 and 1:500: plain rods, declared slender.", de: "Sechs Stümpfe von 15 bis 30 cm in wahren 31 mm. 1:50 und 1:100: jeder mit drei ausgefransten Splittern am Schnitt; 1:200 und 1:500: glatte Stäbe, als schlank deklariert." }, "stalks"),
  part("litter", { en: "Chopped leaf litter", de: "Gehäckseltes Laub" }, "centre", 0.4, scales(litter), { en: "1:50: 22 curled pieces of 8 to 17 cm on the ridge; 1:100: 14; 1:200: 8 and 1:500: 4, raised to the printable size.", de: "1:50: 22 gewellte Stücke von 8 bis 17 cm auf dem Damm; 1:100: 14; 1:200: 8 und 1:500: 4, auf die druckbare Grösse angehoben." }, "ridge-soil"),
  part("seedlings", { en: "Seedlings", de: "Keimpflanzen" }, "base", 0.03, scales((s) => whole("seedling", seedling, young, s)), { en: "Each seedling is one mesh, 20 cm high at full size, that the stage resizes about its foot. 1:50: sheath of 10 mm, the first round-tipped leaf and three narrow leaves of 15 mm unrolling in one plane; 1:100: leaves half as wide again; 1:200: three leaves of 36 mm width; 1:500: two blades of 7 cm width.", de: "Jede Keimpflanze ist ein Netz, in voller Grösse 20 cm hoch, das die Phase um seinen Fusspunkt skaliert. 1:50: Scheide von 10 mm, das erste Blatt mit runder Spitze und drei schmale Blätter von 15 mm, die sich in einer Ebene entrollen; 1:100: Blätter um die Hälfte breiter; 1:200: drei Blätter von 36 mm Breite; 1:500: zwei Spreiten von 7 cm Breite." }, "leaves"),
  part("knee-high-plants", { en: "Knee-high plants", de: "Kniehohe Pflanzen" }, "base", 0.6, scales((s) => whole("knee", funnel, young, s)), { en: "Each plant is one mesh, 0.7 m high at full size, resized about its foot: six arching strap leaves of 30 to 66 cm in two ranks from a funnel of sheaths, the leaf planes turned from plant to plant as in the row. 1:200: leaves a third wider; 1:500: four leaves of 11 cm width.", de: "Jede Pflanze ist ein Netz, in voller Grösse 0,7 m hoch, um den Fusspunkt skaliert: sechs überhängende Bandblätter von 30 bis 66 cm in zwei Zeilen aus einer Tüte von Blattscheiden, die Blattebenen von Pflanze zu Pflanze gedreht wie in der Reihe. 1:200: Blätter um ein Drittel breiter; 1:500: vier Blätter von 11 cm Breite." }, "leaves"),
  part("shooting-plants", { en: "Shooting plants", de: "Schossende Pflanzen" }, "base", 2.5, scales((s) => whole("shooting", shooting, { material: "maize-leaf", tone: 0.45 }, s)), { en: "Each plant is one mesh of the stalk, nodes and eight leaves of the plant itself at this scale, without tassel and ear, ending in a spindle of two rolled young leaves; resized about its foot.", de: "Jede Pflanze ist ein Netz aus Halm, Knoten und acht Blättern der Pflanze selbst in diesem Massstab, ohne Fahne und Kolben, und endet in einer Spindel aus zwei gerollten jungen Blättern; um den Fusspunkt skaliert." }, "leaves"),
  part("ripe-husks", { en: "Papery husks split open at the ear tips", de: "Papierige, an den Kolbenspitzen aufgeplatzte Lieschen" }, "base", 0.1, scales((s) => per((n) => ripe(n, s).husks)), { en: "Each one mesh about the axis of the ear as drawn: the papery husks along the whole ear, loosened and spreading at the tip. 1:50 and 1:100: five husks as long as the ear; 1:200 and 1:500: three broader ones.", de: "Je ein Netz um die Achse des gezeichneten Kolbens: die papierigen Lieschen entlang des ganzen Kolbens, gelockert und an der Spitze gespreizt. 1:50 und 1:100: fünf Lieschen von Kolbenlänge; 1:200 und 1:500: drei breitere." }, "ears"),
  part("ripe-cobs", { en: "Golden kernels at the ear tips", de: "Goldgelbe Körner an den Kolbenspitzen" }, "base", 0.3, scales((s) => per((n) => ripe(n, s).cobs)), { en: "The last 12 cm of the cob with golden kernels, showing between the opened husks, as thick as the ear of the plant at this scale; raised to the printable size at 1:500.", de: "Die letzten 12 cm des Kolbens mit goldgelben Körnern, zwischen den geöffneten Lieschen sichtbar, so dick wie der Kolben der Pflanze in diesem Massstab; bei 1:500 auf die druckbare Grösse angehoben." }, "ears"),
  part("broken-leaves", { en: "Dry leaves broken over", de: "Dürre, abgeknickte Blätter" }, "base", 0.8, scales(broken), { en: "One blade for every leaf of the plant on its own bone: it leaves the stalk as the living leaf, snaps after a sixth (lowest) to half (highest) of its length and hangs; raised to the printable width at 1:200 and 1:500.", de: "Eine Spreite für jedes Blatt der Pflanze an dessen eigenem Knochen: sie verlässt den Halm wie das lebende Blatt, knickt nach einem Sechstel (unterste) bis zur Hälfte (oberste) ihrer Länge und hängt; bei 1:200 und 1:500 auf die druckbare Breite angehoben." }, "leaves"),
  part("snow", { en: "Snow on the ridge", de: "Schnee auf dem Damm" }, "centre", 40, scales(blanket), { en: "One blanket about 4 cm deep over the ridge at every scale; stalks and stubs stand through it.", de: "Eine etwa 4 cm hohe Decke über dem Damm in jedem Massstab; Halme und Stümpfe ragen hindurch." }, "ridge-soil"),
];

const none = look(0);
const gone = { stalks: none, braces: none, shanks: none, leaves: none, "leaves-lower": none, ears: none, silks: none, tassels: none };
const all = { stalks: look(1), braces: look(1), shanks: look(1), leaves: look(1), "leaves-lower": look(1), ears: look(1), silks: look(1), tassels: look(1) };
const woody = classes(plant, "maize-stalk", (x) => (x.id.startsWith("brace-") ? "braces" : x.bone.startsWith("ear-") ? "shanks" : "stalks"), "stalks");
const leafy = classes(plant, "maize-leaf", (x) => (/^leaf-\d+-[12]$/u.test(x.bone) ? "lower" : "upper"), "upper");
const husky = classes(plant, "maize-husk", (x) => (/^ear-\d+-3$/u.test(x.id) ? "silks" : "ears"), "ears");
const season: Season = {
  asset: "maize-row",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Stages after the BBCH scale of maize and the habitat calendar; young stages and stubble are meshes of their own size on the lowest stalk bones, later stages age the row as drawn.", de: "Phasen nach der BBCH-Skala des Maises und dem Standortkalender; junge Stadien und Stoppeln sind Netze eigener Grösse auf den untersten Halmknochen, spätere Phasen lassen die gezeichnete Reihe altern." } },
  summary: { en: "A 1 m piece of a field row of maize (Zea mays): six plants 0.2 m apart on an earthed-up ridge, up to 2.5 m high. Every plant has eight arching strap leaves in alternating ranks (the leaf planes of neighbouring plants turned against each other, as in a sown row), an ear at 1 m and a branched tassel. A C4 crop.", de: "Ein Stück von 1 m einer Feldreihe Mais (Zea mays): sechs Pflanzen im Abstand von 0,2 m auf einem angehäufelten Damm, bis 2,5 m hoch. Jede Pflanze hat acht überhängende Bandblätter in wechselnden Zeilen (die Blattebenen benachbarter Pflanzen gegeneinander gedreht, wie in einer gesäten Reihe), einen Kolben in 1 m Höhe und eine verzweigte Rispe. Eine C4-Kultur." },
  poses: { "tasseling-calm": { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Storm", de: "Sturm" } },
  materials: [
    tint("maize-young", { en: "Young light-green maize leaf", de: "Junges hellgrünes Maisblatt" }, "#8db454"),
    tint("maize-leaf-yellow", { en: "Yellowing maize leaf", de: "Vergilbendes Maisblatt" }, "#c2b356"),
    tint("maize-leaf-rolled", { en: "Rolled grey-green maize leaf", de: "Eingerolltes graugrünes Maisblatt" }, "#7f9366"),
    tint("maize-leaf-frosted", { en: "Frost-bleached maize leaf", de: "Frostgebleichtes Maisblatt" }, "#b5b08b"),
    tint("maize-straw", { en: "Straw-yellow dry maize", de: "Strohgelber dürrer Mais" }, "#d0b878"),
    tint("maize-straw-tan", { en: "Tan dry maize stalk", de: "Hellbrauner dürrer Maishalm" }, "#b79a63", { densityKgM3: 250 }),
    tint("maize-silk-dry", { en: "Dry brown silk", de: "Dürre braune Narbenfäden" }, "#6d4a33"),
    tint("maize-tassel-faded", { en: "Faded tan tassel", de: "Verblasste Fahne" }, "#b9a273"),
    tint("maize-husk-dry", { en: "Papery bleached husk", de: "Papierige, gebleichte Lieschen" }, "#dbcfa3"),
    tint("maize-kernel", { en: "Golden maize kernels", de: "Goldgelbe Maiskörner" }, "#dba63a", { densityKgM3: 720 }),
    tint("maize-stub", { en: "Pale tan stalk stub", de: "Hellbrauner Halmstumpf" }, "#c3aa7b"),
    tint("maize-litter", { en: "Chopped dry maize leaves", de: "Gehäckseltes dürres Maislaub" }, "#b39a6c"),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f0f2f3", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
  ],
  colours: { "maize-leaf": "#4d7c3a", "maize-stalk": "#86a25a", "maize-husk": "#9fbd66", "maize-tassel": "#c8bd7c", "ridge-soil": "#6d5a48" },
  tissues: [
    { id: "stalks", title: { en: "Stalks and nodes", de: "Halme und Knoten" }, materials: ["maize-stalk"], ids: woody.stalks, pivot: "base" },
    { id: "braces", title: { en: "Brace roots", de: "Stützwurzeln" }, materials: ["maize-stalk"], ids: woody.braces, pivot: "base" },
    { id: "shanks", title: { en: "Ear shanks", de: "Kolbenstiele" }, materials: ["maize-stalk"], ids: woody.shanks, pivot: "base" },
    { id: "leaves-lower", title: { en: "Lowest leaves", de: "Unterste Blätter" }, materials: ["maize-leaf"], ids: leafy.lower, pivot: "base" },
    { id: "leaves", title: { en: "Leaves", de: "Blätter" }, materials: ["maize-leaf"], ids: leafy.upper, pivot: "base" },
    { id: "ears", title: { en: "Ears in their husks", de: "Kolben in Lieschen" }, materials: ["maize-husk"], ids: husky.ears, pivot: "centre" },
    { id: "silks", title: { en: "Silk", de: "Narbenfäden" }, materials: ["maize-husk"], ids: husky.silks, pivot: "base" },
    { id: "tassels", title: { en: "Tassels", de: "Fahnen" }, materials: ["maize-tassel"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "stubble", gone, { stubs: look(1), litter: look([1, 0.5]) }, { en: "Harvested: the ridge with six frayed stubs on their brace roots and chopped litter that weathers away.", de: "Abgeerntet: der Damm mit sechs ausgefransten Stümpfen auf ihren Stützwurzeln und gehäckseltem Laub, das verwittert." }),
    stage(plant, "seedling", gone, { seedlings: look(1, [0.4, 1]) }, { en: "Seedlings grow from 8 to 20 cm.", de: "Keimpflanzen wachsen von 8 auf 20 cm." }),
    stage(plant, "leaf-growth", gone, { "knee-high-plants": look(1, [0.3, 0.7, 1.1]) }, { en: "Funnel-shaped plants grow from 0.2 to 0.75 m.", de: "Trichterförmige Pflanzen wachsen von 0,2 auf 0,75 m." }),
    stage(plant, "stem-elongation", gone, { "shooting-plants": look(1, [0.34, 0.92], ["maize-young", "maize-leaf"]) }, { en: "The stalks shoot from 0.85 to 2.3 m, the leaves darken.", de: "Die Halme schossen von 0,85 auf 2,3 m, die Blätter werden dunkler." }),
    stage(plant, "tasseling", { ...all, ears: { ...look(1), girth: [0.4, 0.8, 1, 1, 1] }, silks: look([0, 0.5, 1, 1, 1]) }, {}, { en: "The tassels stand above the top leaves, the ears thicken at the stalk and silk shows; from the middle of the stage the row as drawn.", de: "Die Fahnen stehen über den obersten Blättern, die Kolben werden am Halm dicker und die Narbenfäden erscheinen; ab der Mitte des Stadiums die Reihe wie gezeichnet." }),
    { ...stage(plant, "milk-ripe", { ...all, "leaves-lower": look(1, 1, ["maize-leaf", "maize-leaf-yellow"]), ears: look(1, [1, 1.2]), silks: look(1, 1, ["maize-husk", "maize-silk-dry"]), tassels: look(1, 1, ["maize-tassel", "maize-tassel-faded"]) }, {}, { en: "The ears swell in green husks and tilt away from the stalk, the silk dries brown, the tassels fade, the lowest leaves yellow.", de: "Die Kolben schwellen in grünen Lieschen und neigen sich vom Halm, die Narbenfäden trocknen braun, die Fahnen verblassen, die untersten Blätter vergilben." }), pose: "ripe-ears" },
    { ...stage(plant, "ripe", { stalks: look(1, 1, ["maize-stalk", "maize-straw-tan"]), braces: look(1, 1, ["maize-stalk", "maize-straw-tan"]), shanks: look(1, 1, ["maize-stalk", "maize-straw-tan"]), leaves: look([1, 0.5, 0], 1, ["maize-leaf", "maize-straw"]), "leaves-lower": look([1, 0.3, 0], 1, ["maize-leaf-yellow", "maize-straw"]), ears: look(1, 1.2, ["maize-husk", "maize-husk-dry"]), silks: look([1, 0.4], 1, "maize-silk-dry"), tassels: look(1, 1, ["maize-tassel-faded", "maize-straw-tan"]) }, { "ripe-husks": look([0, 1, 1], [0.5, 1, 1], ["maize-husk", "maize-husk-dry"]), "ripe-cobs": look([0, 1, 1], [0.6, 1, 1]), "broken-leaves": look([0, 0.6, 1], 1, ["maize-leaf-yellow", "maize-straw"]) }, { en: "The plants dry to straw: the leaves break over and hang, the ears hang slightly in papery, bleached husks that split open at the tips and show golden kernels.", de: "Die Pflanzen werden zu Stroh: die Blätter knicken ab und hängen, die Kolben hängen leicht in papierigen, gebleichten Lieschen, die an den Spitzen aufplatzen und goldgelbe Körner zeigen." }), pose: "ripe-ears" },
  ],
  weather: {
    snow: { tissues: { leaves: { share: 1, size: 0.92 }, "leaves-lower": { share: 1, size: 0.92 } }, parts: ["snow"], notes: { en: "A blanket on the ridge.", de: "Eine Decke auf dem Damm." } },
    drought: { tissues: { leaves: { share: 1, size: 0.86, material: "maize-leaf-rolled" }, "leaves-lower": { share: 0.7, size: 0.8, material: "maize-leaf-yellow" } }, parts: [], notes: { en: "The leaves roll up grey-green, the lowest fire and dry.", de: "Die Blätter rollen sich graugrün ein, die untersten verbrennen und verdorren." } },
    frost: { tissues: { leaves: { share: 1, size: 0.88, material: "maize-leaf-frosted" }, "leaves-lower": { share: 1, size: 0.88, material: "maize-leaf-frosted" }, silks: { share: 1, size: 1, material: "maize-silk-dry" } }, parts: [], notes: { en: "Frost below -2 °C kills the leaves, which bleach to a pale grey straw.", de: "Frost unter -2 °C tötet die Blätter, die zu blassem, grauem Stroh ausbleichen." } },
  },
  swatches: {
    goofy: { "maize-young": "grass", "maize-leaf-yellow": "sunflower", "maize-leaf-rolled": "grass", "maize-leaf-frosted": "cream", "maize-straw": "sunflower", "maize-straw-tan": "shade", "maize-silk-dry": "shade", "maize-tassel-faded": "shade", "maize-husk-dry": "cream", "maize-kernel": "sunflower", "maize-stub": "shade", "maize-litter": "shade", "season-snow": "cream" },
    aquarell: { "maize-young": "sap-green-pale", "maize-leaf-yellow": "yellow-ochre", "maize-leaf-rolled": "sap-green-pale", "maize-leaf-frosted": "neutral-tint-pale", "maize-straw": "yellow-ochre-pale", "maize-straw-tan": "yellow-ochre", "maize-silk-dry": "burnt-sienna", "maize-tassel-faded": "yellow-ochre", "maize-husk-dry": "yellow-ochre-pale", "maize-kernel": "yellow-ochre", "maize-stub": "burnt-sienna-pale", "maize-litter": "burnt-sienna-pale", "season-snow": "paper" },
    manga: { "maize-young": "white", "maize-leaf-yellow": "tone-light", "maize-leaf-rolled": "tone-light", "maize-leaf-frosted": "tone-light", "maize-straw": "white", "maize-straw-tan": "tone-light", "maize-silk-dry": "black", "maize-tassel-faded": "tone-dark", "maize-husk-dry": "white", "maize-kernel": "tone-dark", "maize-stub": "tone-light", "maize-litter": "tone-light", "season-snow": "white" },
    futuristic: { "maize-young": "holo", "maize-leaf-yellow": "hull-lift", "maize-leaf-rolled": "visor", "maize-leaf-frosted": "hull-lift", "maize-straw": "hull-lift", "maize-straw-tan": "hull", "maize-silk-dry": "hull-deep", "maize-tassel-faded": "hull", "maize-husk-dry": "holo", "maize-kernel": "magenta", "maize-stub": "hull", "maize-litter": "hull", "season-snow": "glow" },
    retro: { "maize-young": "teal-flat", "maize-leaf-yellow": "mustard-flat", "maize-leaf-rolled": "teal-flat", "maize-leaf-frosted": "cream", "maize-straw": "mustard-flat", "maize-straw-tan": "burnt-orange-flat", "maize-silk-dry": "brown-black", "maize-tassel-faded": "burnt-orange-flat", "maize-husk-dry": "cream", "maize-kernel": "mustard-flat", "maize-stub": "cream", "maize-litter": "burnt-orange-flat", "season-snow": "cream" },
  },
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
