/** 🌳️ The seasons of the golden weeping willow (Salix alba 'Tristis'): `node weeping-willow.ts [out.json]` writes `🗂️catalog/🌳️vegetation/weeping-willow/🍂️season/🔣️.json`.
 *
 * Winter habit: a short massive trunk, wide arching boughs, and from them hundreds of unbranched golden-yellow whips that hang plumb almost to the ground. The whips are the tree: they are drawn inside every leaf curtain of the asset, from wood down to the curtain's end. First tree in leaf (narrow leaves along the yellow whips), slender catkins with the leaves, last to lose its pale yellow leaves.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m04/tube.ts — centre lines of the asset's curtains
 * @see https://mortonarb.org/?p=3167 — The Morton Arboretum, golden weeping willow
 * @see https://en.wikipedia.org/wiki/Salix_alba — Wikipedia, Salix alba
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, census, DOWN, featureOf, GOLDEN, len, litter, local, look, mix, mul, outline, part, rad, readPlant, rnd, SCALES, smooth, snow, square, stage, stepped, sub, sway, tint, turn, twigSolids, unit, UP, writeSeason, type Scale, type Twig, type Vec, type Wood } from "./kit/🟦️.ts";
import { lot, marksOf, scatter, tissueOf } from "./f04/lib.ts";
import { swatches } from "./m04/swatch.ts";
import { centreLine, nearest } from "./m04/tube.ts";

const plant = readPlant("weeping-willow");
const each = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;
const lengthOf = (path: readonly Vec[]): number => path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);
const limbsOf = (s: Scale): Wood[] => plant.levels[s].wood.filter((w) => !/^(switch|root)/u.test(w.id));
const curtainIds = (s: Scale, pattern: RegExp): string[] => plant.levels[s].masses.map((m) => m.id).filter((id) => pattern.test(id));

/** 🌈️ Arching boughs: one through every leaf arch of the asset, from the nearest limb up into the arch and along it to its end, `every`-th arch only at coarse scales. */
function arches(s: Scale, every: number, tipRadiusM: number): Twig[] {
  const limbs = limbsOf(s);
  return curtainIds(s, /-arch$/u).filter((_, i) => i % every === 0).map((id, i) => {
    const line = centreLine(plant, s, id, 8);
    const from = line.path.map((p) => nearest(limbs, p).d).reduce((best, d, k) => (k <= 5 && d < best.d ? { d, k } : best), { d: Infinity, k: 0 }).k;
    const foot = nearest(limbs, line.path[from]!);
    const rise = Math.min(foot.d * 0.5, 1.2);
    const raw: Vec[] = [foot.p, ...(foot.d > 0.5 ? [add(mix(foot.p, line.path[from]!, 0.5), mul(UP, rise * 0.35))] : []), ...line.path.slice(from, 7), add(line.path[6]!, mul(sub(line.path[7]!, line.path[6]!), 1.6))];
    for (let pass = 0; pass < 6; pass++) for (let k = 1; k < raw.length - 1; k++) raw[k] = mix(raw[k]!, mix(raw[k - 1]!, raw[k + 1]!, 0.5), 0.6);
    const r0 = Math.max(tipRadiusM * 1.6, Math.min(foot.r * 0.6, 0.02 + lengthOf(raw) * 0.007));
    const curve = smooth(raw, raw.map((_, k) => r0 + (tipRadiusM - r0) * (k / (raw.length - 1)) ** 0.8), 8);
    return { key: `willow-arch/${s}/${i}`, bone: line.bone, order: 1, path: curve.path, radii: curve.values, lengthM: lengthOf(curve.path) };
  });
}

/** 🎋️ Whips: `count(id)` in every hanging curtain of the asset, each from the nearest wood into the top of the curtain and then straight down inside it to between 72 and 100 % of its length, on the bone of the curtain. */
function whips(s: Scale, wood: readonly { readonly path: readonly Vec[]; readonly radii: readonly number[] }[], count: (id: string) => number, radiusM: number): Twig[] {
  const out: Twig[] = [];
  for (const id of curtainIds(s, /spray|^inner|^fringe/u)) {
    const line = centreLine(plant, s, id, 8);
    const [top, shoulder, end] = [line.path[0]!, line.path[1]!, line.path[7]!];
    const width = Math.max(...line.widths.slice(1, 6));
    for (let j = 0; j < count(id); j++) {
      const key = `willow-whip/${id}/${j}`;
      const [phi, reach] = [rnd(`${key}/phi`) * 2 * Math.PI, 0.5 * Math.sqrt(rnd(`${key}/r`))];
      const off: Vec = [Math.cos(phi) * reach, 0, Math.sin(phi) * reach];
      const [a, b] = [add(top, mul(off, line.widths[0]! * 0.8)), add(shoulder, mul(off, line.widths[1]!))];
      const foot = nearest(wood, a);
      const share = 0.72 + 0.28 * rnd(`${key}/length`);
      const tip = add(mix(shoulder, end, share), add(mul(off, width * 0.9), [sway(`${key}/x`) * 0.12, 0, sway(`${key}/z`) * 0.12]));
      const head = smooth([foot.p, ...(foot.d > 0.25 ? [add(mix(foot.p, a, 0.55), mul(UP, Math.min(0.3, foot.d * 0.2)))] : []), a, b, mix(b, tip, 0.12)], [0, 0, 0, 0, 0], 5).path;
      const path = [...head, ...[0.3, 0.5, 0.75, 1].map((t) => mix(b, tip, t))];
      out.push({ key, bone: line.bone, order: 2, path, radii: path.map((_, k) => radiusM * (k < 3 ? 1.25 : 1)), lengthM: lengthOf(path) });
    }
  }
  return out;
}

const tipR = each((s) => Math.max(0.012, featureOf(s) / 2));
const boughs = each((s) => arches(s, { 50: 1, 100: 1, 200: 1, 500: 2 }[s], tipR[s]));
const strands = each((s) => whips(s, [...limbsOf(s), ...boughs[s]], (id) => ({ 50: /^inner/u.test(id) ? 3 : 2, 100: /spray-2$/u.test(id) ? 2 : 1, 200: /spray-2$/u.test(id) ? 0 : 1, 500: /spray-1$/u.test(id) && /tress-[ab]/u.test(id) ? 1 : 0 })[s], Math.max(0.005, featureOf(s) / 2)));

/** 🍃️ One solid a whip: `spec.make` repeated down the straight hanging part of the whip on a spiral, every `pitchM`. */
function strung(s: Scale, chosen: readonly Twig[], prefix: string, pitchM: number, make: (foot: Vec, down: Vec, side: Vec, frame: (typeof plant.frames)[string], key: string) => Omit<VolumeSolid, "id" | "bone" | "repeat">): VolumeSolid[] {
  return chosen.map((whip, i) => {
    const frame = plant.frames[whip.bone]!;
    const [from, to] = [whip.path[whip.path.length - 5]!, whip.path[whip.path.length - 1]!];
    const down = unit(sub(to, from));
    const side = turn(square(down, [1, 0, 0]), down, rnd(`${whip.key}/${prefix}`) * 6.283);
    const first = add(from, mul(down, pitchM * rnd(`${whip.key}/${prefix}/first`)));
    const count = Math.max(1, Math.min(200, Math.floor((len(sub(to, first)) - pitchM * 0.3) / pitchM)));
    return { ...make(first, down, side, frame, whip.key), id: `${prefix}-${String(i + 1).padStart(3, "0")}`, bone: whip.bone, repeat: stepped(frame, count, first, down, GOLDEN, pitchM) } as VolumeSolid;
  });
}
const pick = (s: Scale, share: number, seed: string): Twig[] => strands[s].filter((w) => rnd(`${seed}/${w.key}`) < share);
/** 🌿️ Leaf strands: the narrow leaves of a whip as slim bodies about it, one after the other down its hanging part; the single leaf of 2 to 10 cm is below what a drawing of the whole tree shows. */
const sprigs = (s: Scale, share: number, lengthM: number, widthM: number, pitchM: number): VolumeSolid[] => strung(s, pick(s, share, "sprig"), "sprig", pitchM, (foot, down, side, frame, key) => {
  const bone = Object.keys(plant.frames).find((id) => plant.frames[id] === frame)!;
  const wide = widthM * (0.8 + 0.4 * rnd(`${key}/strand`));
  const { id: _id, bone: _bone, ...body } = blob(plant, bone, add(foot, mul(down, lengthM * 0.45)), down, side, [lengthM / 2, wide / 2, wide * 0.36], { material: "willow-leaf-young", tone: 0.66, prefix: "sprig" }, 1);
  return body as Omit<VolumeSolid, "id" | "bone" | "repeat">;
});
const tassels = (s: Scale, share: number, lengthM: number, widthM: number, pitchM: number): VolumeSolid[] => strung(s, pick(s, share, "catkin"), "catkin", pitchM, (foot, down, side, frame) => {
  const d = unit(add(mul(down, Math.cos(rad(60))), mul(side, Math.sin(rad(60)))));
  const q = (p: Vec): [number, number, number] => local(frame, p).map((v) => Math.round(v * 1e4) / 1e4) as unknown as [number, number, number];
  return { material: "willow-catkin", role: "body", tone: 0.7, kind: "capsule", p0: q(foot), p1: q(add(foot, mul(d, lengthM))), r0: widthM / 2, r1: widthM * 0.4 } as Omit<VolumeSolid, "id" | "bone" | "repeat">;
});

const gold = { material: "willow-whip", tone: 0.62 };
const fallen = { material: "willow-litter", tone: 0.66 };
const white = { material: "willow-snow", tone: 0.96 };

const parts = [
  part("whips", { en: "Arching boughs and hanging golden whips", de: "Bogenäste und hängende, goldgelbe Ruten" }, "base", 180, {
    50: [...twigSolids(plant, boughs[50], { material: "willow-bark", tone: 0.4, prefix: "arch" }, false), ...twigSolids(plant, strands[50], { ...gold, prefix: "whip" }, false)],
    100: [...twigSolids(plant, boughs[100], { material: "willow-bark", tone: 0.4, prefix: "arch" }, false), ...twigSolids(plant, strands[100], { ...gold, prefix: "whip" }, false)],
    200: [...twigSolids(plant, boughs[200], { material: "willow-bark", tone: 0.4, prefix: "arch" }, false), ...twigSolids(plant, strands[200], { ...gold, prefix: "whip" }, false)],
    500: [...twigSolids(plant, boughs[500], { material: "willow-bark", tone: 0.4, prefix: "arch" }, false), ...twigSolids(plant, strands[500], { ...gold, prefix: "whip" }, false)],
  }, { en: "1:50: a bough through each of the 24 leaf arches and two whips of 10 mm in every hanging curtain (three in the inner ones), each from the wood down to the curtain's end; 1:100: one to two whips of 20 mm a curtain; 1:200: two whips of 40 mm for three curtains; 1:500: every second bough and one whip of 10 cm a tress, enough to draw the bell of the bare crown.", de: "1:50: ein Bogenast durch jeden der 24 Laubbögen und zwei Ruten von 10 mm in jedem hängenden Vorhang (drei in den inneren), jede vom Holz bis zum Ende des Vorhangs; 1:100: ein bis zwei Ruten von 20 mm je Vorhang; 1:200: zwei Ruten von 40 mm auf drei Vorhänge; 1:500: jeder zweite Bogenast und eine Rute von 10 cm je Strähne, genug für die Glocke der kahlen Krone." }, "limb-bark"),
  part("sprigs", { en: "Strands of narrow leaves along the whips", de: "Stränge schmaler Blätter entlang der Ruten" }, "base", 30, {
    50: sprigs(50, 0.8, 0.5, 0.15, 0.52),
    100: sprigs(100, 0.8, 0.7, 0.15, 0.74),
    200: sprigs(200, 0.85, 1.1, 0.26, 1.16),
    500: sprigs(500, 1, 2, 0.6, 2.1),
  }, { en: "1:50: on four whips in five the leaves as slim bodies of 50 by 15 cm about the whip, one after the other down its hanging part, one repeated solid a whip (a leaf of 2 to 10 cm is 0.4 to 2 mm on paper; the strand is what reads); the stages grow them from the bud; 1:100: strands of 70 by 15 cm; 1:200: of 110 by 26 cm; 1:500: of 2 m by 60 cm on every whip, so that leafing out shows at these scales too.", de: "1:50: an vier von fünf Ruten das Laub als schlanke Körper von 50 auf 15 cm um die Rute, einer nach dem anderen ihren hängenden Teil hinab, je Rute ein wiederholter Körper (ein Blatt von 2 bis 10 cm misst auf dem Papier 0,4 bis 2 mm; lesbar ist der Strang); die Stadien lassen sie aus der Knospe wachsen; 1:100: Stränge von 70 auf 15 cm; 1:200: von 110 auf 26 cm; 1:500: von 2 m auf 60 cm an jeder Rute, damit der Austrieb auch in diesen Maßstäben sichtbar ist." }, "leaf-curtain"),
  part("catkins", { en: "Slender catkins along the whips", de: "Schlanke Kätzchen entlang der Ruten" }, "base", 3, {
    50: tassels(50, 0.3, 0.045, 0.011, 0.32),
    100: tassels(100, 0.3, 0.06, 0.02, 0.6),
  }, { en: "1:50: on three whips in ten catkins of 45 by 11 mm, one every 32 cm; 1:100: drawn 60 by 20 mm, one every 60 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: an drei von zehn Ruten Kätzchen von 45 auf 11 mm, alle 32 cm eines; 1:100: 60 auf 20 mm gezeichnet, alle 60 cm eines; 1:200 und 1:500: unter der druckbaren Größe." }),
  part("litter", { en: "Fallen narrow leaves under the bell", de: "Abgefallene schmale Blätter unter der Glocke" }, "centre", 18, {
    50: scatter(plant, 50, { ...fallen, prefix: "litter", radiusM: 8, handfuls: 170, leafM: 0.085, widthM: 0.014 }),
    100: scatter(plant, 100, { ...fallen, prefix: "litter", radiusM: 8, handfuls: 90, leafM: 0.13, widthM: 0.026 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 7, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 7.4, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 170 loose handfuls of two to five narrow leaves of 85 mm; 1:100: 90 handfuls, drawn 13 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 170 lose Handvoll zu je zwei bis fünf Stück schmaler Blätter von 85 mm; 1:100: 90 Handvoll, 13 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on limbs and boughs", de: "Schnee auf Ästen und Bogenästen" }, "centre", 150, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbsOf(50), ...boughs[50]], depthM: 0.05, minRadiusM: 0.014 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbsOf(100), ...boughs[100]], depthM: 0.06, minRadiusM: 0.016 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...limbsOf(200), ...boughs[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbsOf(500), depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50 and 1:100: a ridge on every stretch of limb and bough that rises less than 50 degrees; the plumb whips hold none; 1:200: on wood from 6 cm; 1:500: on the limbs.", de: "1:50 und 1:100: ein Grat auf jedem Abschnitt von Ast und Bogenast, der flacher als 50 Grad steigt; die lotrechten Ruten halten keinen; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen." }),
];

const yellow = look(1, 1, "willow-whip");
/** 🔗️ The tress a leaf solid (`<tress>-arch`, `<tress>-spray-<n>`) or a strand mark (`<tress>-strands`, `<tress>-arch-strands`, `<tress>-arc`) of the plant belongs to: a tress turns and falls as one. */
const tressOf = (id: string): string => id.replace(/-(arch-strands|strands|arch|arc|spray-\d+)$/u, "");
/** 🌿️ Whether a leaf solid or mark hangs (a spray of whips with its strand lines) rather than lies on a bough (arch, inner fill, fringe, crown tuft): only what hangs can grow down from its bough. */
const hangs = (id: string): boolean => /-(spray-\d+|strands)$/u.test(id) && !id.endsWith("-arch-strands");
const veil = <T>(early: T, mid: T = early, late: T = mid, canopy: readonly [T, T, T] = [early, mid, late]) => ({ "curtains-early": early, "curtains-mid": mid, "curtains-late": late, "canopy-early": canopy[0], "canopy-mid": canopy[1], "canopy-late": canopy[2], switches: yellow });
const season: Season = {
  asset: "weeping-willow",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Boughs and whips drawn through the leaf arches and curtains of the asset, leaves and catkins strung along the whips, tuned by eye against descriptions of the golden weeping willow (sources in the ticket report).", de: "Bogenäste und Ruten durch die Laubbögen und Vorhänge des Assets gezogen, Blätter und Kätzchen an den Ruten aufgereiht, nach Augenmaß an Beschreibungen der Gold-Trauerweide abgestimmt (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature weeping willow (Salix alba 'Tristis') of about 12 m: a short, massive, buttressed trunk that divides at 3.5 m into arching limbs, from which long curtains of pendulous whips cascade almost to the ground and form a wide, bell-shaped crown.", de: "Eine ausgewachsene Trauerweide (Salix alba 'Tristis') von etwa 12 m: kurzer, mächtiger, wulstiger Stamm, der sich in 3,5 m Höhe in Bogenäste teilt, von denen lange Vorhänge hängender Ruten bis fast zum Boden fallen und eine weite, glockenförmige Krone bilden." },
  materials: [
    tint("willow-whip", { en: "Golden-yellow to olive bark of the whips", de: "Goldgelbe bis olivfarbene Rinde der Ruten" }, "#b9a549", { emissivity: 0.95 }),
    tint("willow-leaf-young", { en: "Silky, pale yellow-green young leaves", de: "Seidige, blass gelbgrüne junge Blätter" }, "#b3bf63"),
    tint("willow-leaf-fresh", { en: "Fresh light green leaves", de: "Frische, hellgrüne Blätter" }, "#8fae58"),
    tint("willow-leaf-late", { en: "Late-summer leaves, grey-green", de: "Spätsommerblätter, graugrün" }, "#6f8d55"),
    tint("willow-leaf-lime", { en: "Leaves paling to a light yellowish green", de: "Zu hellem Gelbgrün verblassende Blätter" }, "#b5c462"),
    tint("willow-leaf-autumn", { en: "Pale yellow autumn leaves", de: "Blassgelbe Herbstblätter" }, "#d2c45e"),
    tint("willow-leaf-lingering", { en: "Leaves still green late in autumn", de: "Spät im Herbst noch grüne Blätter" }, "#8aa35a"),
    tint("willow-leaf-turning", { en: "Leaves turning, yellow-green", de: "Umfärbende, gelbgrüne Blätter" }, "#a8b25a"),
    tint("willow-leaf-last", { en: "Last leaves, dull yellow-brown", de: "Letzte Blätter, stumpf gelbbraun" }, "#b3a052"),
    tint("willow-leaf-dry", { en: "Leaves yellowing in drought", de: "Bei Trockenheit vergilbende Blätter" }, "#a9a458"),
    tint("willow-catkin", { en: "Yellowish catkins", de: "Gelbliche Kätzchen" }, "#c9c06a"),
    tint("willow-catkin-spent", { en: "Spent greenish catkins", de: "Verblühte, grünliche Kätzchen" }, "#a3a468"),
    tint("willow-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#b09a55"),
    tint("willow-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "willow-bark": "#6b6257", "willow-leaf": "#7c9c58", "willow-wood": "#d6c39a" },
  tissues: [
    { ...tissueOf(plant, "curtains-early", { en: "Hanging leaf curtains that turn first", de: "Hängende Laubvorhänge, die zuerst färben" }, ["willow-leaf"], (id) => hangs(id) && lot("willow", tressOf(id), 3) === 0, "base"), strokes: marksOf(plant, (id) => /-(strands|arc)$/u.test(id) && hangs(id) && lot("willow", tressOf(id), 3) === 0) },
    { ...tissueOf(plant, "canopy-early", { en: "Leaf arches and fill on the boughs that turn first", de: "Laubbögen und Füllung auf den Bogenästen, die zuerst färben" }, ["willow-leaf"], (id) => !hangs(id) && lot("willow", tressOf(id), 3) === 0), strokes: marksOf(plant, (id) => /-(strands|arc)$/u.test(id) && !hangs(id) && lot("willow", tressOf(id), 3) === 0) },
    { ...tissueOf(plant, "curtains-mid", { en: "Hanging leaf curtains that turn next", de: "Hängende Laubvorhänge, die danach färben" }, ["willow-leaf"], (id) => hangs(id) && lot("willow", tressOf(id), 3) === 1, "base"), strokes: marksOf(plant, (id) => /-(strands|arc)$/u.test(id) && hangs(id) && lot("willow", tressOf(id), 3) === 1) },
    { ...tissueOf(plant, "canopy-mid", { en: "Leaf arches and fill on the boughs that turn next", de: "Laubbögen und Füllung auf den Bogenästen, die danach färben" }, ["willow-leaf"], (id) => !hangs(id) && lot("willow", tressOf(id), 3) === 1), strokes: marksOf(plant, (id) => /-(strands|arc)$/u.test(id) && !hangs(id) && lot("willow", tressOf(id), 3) === 1) },
    { ...tissueOf(plant, "curtains-late", { en: "Hanging leaf curtains that stay green longest", de: "Hängende Laubvorhänge, die am längsten grün bleiben" }, ["willow-leaf"], (id) => hangs(id) && lot("willow", tressOf(id), 3) === 2, "base"), strokes: marksOf(plant, (id) => /-(strands|arc)$/u.test(id) && hangs(id) && lot("willow", tressOf(id), 3) === 2) },
    { ...tissueOf(plant, "canopy-late", { en: "Leaf arches and fill on the boughs that stay green longest", de: "Laubbögen und Füllung auf den Bogenästen, die am längsten grün bleiben" }, ["willow-leaf"], (id) => !hangs(id) && lot("willow", tressOf(id), 3) === 2), strokes: marksOf(plant, (id) => /-(strands|arc)$/u.test(id) && !hangs(id) && lot("willow", tressOf(id), 3) === 2) },
    { id: "switches", title: { en: "The whips the plant draws itself", de: "Die Ruten, die die Pflanze selbst zeichnet" }, materials: ["willow-bark"], ids: ["switch-"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", veil(look(0)), { whips: look(1), litter: look([0.6, 0]) }, { en: "Bare bell of golden-yellow whips over the grey trunk.", de: "Kahle Glocke goldgelber Ruten über dem grauen Stamm." }),
    stage(plant, "leaf-out", veil(look(0)), { whips: look(1), sprigs: look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.3, 0.75, 1], "willow-leaf-young"), catkins: look([0, 0, 0.5], [0.4, 0.8]) }, { en: "First green of the year: the whips glow yellow with short strands of silky young leaves.", de: "Erstes Grün des Jahres: Die Ruten leuchten gelb, besetzt mit kurzen Strängen seidiger junger Blätter." }),
    stage(plant, "flowering", veil({ ...look([0.2, 0.6, 0.85, 1, 1, 1, 1], [0.66, 0.7, 0.76, 0.84, 0.91, 0.96, 1], ["willow-leaf-young", "willow-leaf-fresh"]), girth: [0.9, 0.9, 0.9, 0.9, 0.93, 0.97, 1] }, { ...look([0.1, 0.6, 0.85, 1, 1, 1, 1], [0.66, 0.7, 0.76, 0.84, 0.91, 0.96, 1], ["willow-leaf-young", "willow-leaf-fresh"]), girth: [0.9, 0.9, 0.9, 0.9, 0.93, 0.97, 1] }, { ...look([0, 0.6, 0.85, 1, 1, 1, 1], [0.66, 0.7, 0.76, 0.84, 0.91, 0.96, 1], ["willow-leaf-young", "willow-leaf-fresh"]), girth: [0.9, 0.9, 0.9, 0.9, 0.93, 0.97, 1] }, [look([0, 0.3, 0.7, 1, 1, 1, 1], 1, ["willow-leaf-young", "willow-leaf-fresh"]), look([0, 0.2, 0.7, 1, 1, 1, 1], 1, ["willow-leaf-young", "willow-leaf-fresh"]), look([0, 0.1, 0.7, 1, 1, 1, 1], 1, ["willow-leaf-young", "willow-leaf-fresh"])]), { whips: look(1), sprigs: look([1, 0.5, 0.35, 0.35], 1, ["willow-leaf-young", "willow-leaf-fresh"]), catkins: look([0.5, 1, 1], [0.8, 1], ["willow-catkin", "willow-catkin-spent"]) }, { en: "Slender yellowish catkins among the lengthening leaves; curtain after curtain closes.", de: "Schlanke, gelbliche Kätzchen zwischen den sich streckenden Blättern; Vorhang um Vorhang schließt sich." }),
    stage(plant, "full-leaf", veil(look(1, 1, ["willow-leaf-fresh", "willow-leaf"])), { whips: look(1), sprigs: look(0.35, 1, ["willow-leaf-fresh", "willow-leaf"]), catkins: look([1, 0, 0], 1, "willow-catkin-spent") }, { en: "Dense cascades of narrow leaves, light green above and silvery beneath.", de: "Dichte Kaskaden schmaler Blätter, oben hellgrün, unten silbrig." }),
    stage(plant, "autumn-colour", veil(look(1, 1, ["willow-leaf", "willow-leaf-lime", "willow-leaf-autumn", "willow-leaf-autumn"]), look(1, 1, ["willow-leaf", "willow-leaf", "willow-leaf-lingering", "willow-leaf-turning"]), look(1, 1, ["willow-leaf", "willow-leaf", "willow-leaf-lingering"])), { whips: look(1), sprigs: look(0.35, 1, ["willow-leaf", "willow-leaf-lime", "willow-leaf-autumn"]) }, { en: "Late and pale: curtain by curtain turns yellow while part is still green.", de: "Spät und blass: Vorhang um Vorhang wird gelb, ein Teil bleibt noch grün." }),
    stage(plant, "leaf-fall", veil({ ...look([1, 0.4, 0.1, 0], 1, ["willow-leaf-autumn", "willow-leaf-last"]), girth: [1, 0.8, 0.68, 0.62, 0.6] }, { ...look([1, 0.7, 0.25, 0], 1, ["willow-leaf-turning", "willow-leaf-lime", "willow-leaf-autumn"]), girth: [1, 0.8, 0.68, 0.62, 0.6] }, { ...look([1, 0.85, 0.4, 0], 1, ["willow-leaf-lingering", "willow-leaf-lime", "willow-leaf-autumn", "willow-leaf-autumn"]), girth: [1, 0.8, 0.68, 0.62, 0.6] }, [look([1, 1, 0.6, 0], 1, ["willow-leaf-autumn", "willow-leaf-last"]), look([1, 1, 0.7, 0], 1, ["willow-leaf-turning", "willow-leaf-lime", "willow-leaf-autumn"]), look([1, 1, 0.8, 0], 1, ["willow-leaf-lingering", "willow-leaf-lime", "willow-leaf-autumn", "willow-leaf-autumn"])]), { whips: look(1), sprigs: look([0.35, 0.5, 0.3, 0], [1, 0.8], ["willow-leaf-autumn", "willow-leaf-last"]), litter: look([0, 0.6]) }, { en: "Narrow yellow leaves drift down, curtain after curtain goes and the golden whips show again.", de: "Schmale gelbe Blätter rieseln herab, Vorhang um Vorhang geht, und die goldenen Ruten kommen wieder hervor." }),
  ],
  weather: {
    snow: { tissues: { "curtains-early": { share: 1, size: 1, material: "willow-snow" }, "curtains-mid": { share: 1, size: 1, material: "willow-snow" }, "curtains-late": { share: 1, size: 1, material: "willow-snow" }, "canopy-early": { share: 1, size: 1, material: "willow-snow" }, "canopy-mid": { share: 1, size: 1, material: "willow-snow" }, "canopy-late": { share: 1, size: 1, material: "willow-snow" } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and boughs; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Bogenästen; Laub, wo vorhanden, wird weiß." } },
    drought: { tissues: { "curtains-early": { share: 0.45, size: 1, material: "willow-leaf-autumn" }, "curtains-mid": { share: 0.7, size: 1, material: "willow-leaf-dry" }, "curtains-late": { share: 0.85, size: 1, material: "willow-leaf-dry" }, "canopy-early": { share: 1, size: 1, material: "willow-leaf-autumn" }, "canopy-mid": { share: 1, size: 1, material: "willow-leaf-dry" }, "canopy-late": { share: 1, size: 1, material: "willow-leaf-dry" } }, parts: [], notes: { en: "Away from water the willow yellows and sheds leaves in midsummer.", de: "Ohne Wasser vergilbt die Weide und wirft im Hochsommer Laub ab." } },
  },
  swatches: swatches({
    "willow-bark": "bark", "willow-leaf": "leaf", "willow-wood": "pale-wood", "willow-whip": "yellow-twig", "willow-leaf-young": "leaf-young", "willow-leaf-fresh": "leaf", "willow-leaf-late": "leaf-shade",
    "willow-leaf-lime": "leaf-young", "willow-leaf-autumn": "leaf-yellow", "willow-leaf-turning": "leaf-young", "willow-leaf-lingering": "leaf", "willow-leaf-last": "leaf-brown", "willow-leaf-dry": "leaf-yellow", "willow-catkin": "catkin-yellow", "willow-catkin-spent": "fruit-green", "willow-litter": "leaf-brown", "willow-snow": "snow",
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
