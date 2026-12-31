/** 🌿️ The seasons of the ivy on a trellis (Hedera helix): `node ivy-on-trellis.ts [out.json]` writes `🗂️catalog/🌳️vegetation/ivy-on-trellis/🍂️season/🔣️.json`.
 *
 * Evergreen and backwards in the year: the leaf mats stay, bronzed in the cold; the adult shoots that stand out of the top carry unlobed leaves and globe umbels that flower in autumn, hang green through winter and ripen blue-black in early spring; then light-green shoot tips cover the mats and a few old leaves yellow and drop.
 *
 * @see ./lib.ts — organs as single meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { measureOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧊️solids/🟦️.ts";
import { qualityOf } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
import { add, census, cross, extentAlong, look, mul, part, readPlant, rnd, SCALES, stage, stepped, sway, tint, unit, world, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { cone, egg, plate, provenance, swatches } from "./lib.ts";

const plant = readPlant("ivy-on-trellis", { wood: ["ivy-stem"], foliage: ["ivy-leaf"] });
const quality = qualityOf(plant.asset);
const UP: Vec = [0, 1, 0];
const [BASE, TOP] = [0.71, 2.05];

/** 🍃️ The single leaves (or, at coarse scales, sprays) of a scale with the world centre of each. */
const leavesOf = (scale: Scale) => {
  const volume = plant.asset.volumes[`${scale}`];
  const body = volume.status === "authored" ? volume.body : [];
  return body.filter((s) => s.id.startsWith("leaf-") || s.id.startsWith("spray-")).map((solid) => ({ solid, centre: world(plant.frames[solid.bone]!, measureOf(solid, quality).centre as Vec) }));
};

/** 🎭️ Copies of a chosen share of the leaves of a scale, lifted `proud` metres off the mat and scaled by `size` about their stalk: the same leaves in another dress. `chance` is the share at a leaf, from its height 0..1 and whether it trails at an edge. */
function overlay(scale: Scale, seed: string, prefix: string, material: string, tone: number, proud: number, size: number, chance: (height: number, edge: boolean) => number): VolumeSolid[] {
  return leavesOf(scale).flatMap(({ solid, centre }, i) => {
    const edge = /trail|stem/.test(solid.id);
    if (rnd(`${seed}/${solid.id}`) >= chance((centre[1] - BASE) / (TOP - BASE), edge)) return [];
    const foot = (solid as unknown as { vertices: Vec[] }).vertices[0]!;
    const shift = foot.map((v, k) => Math.round((v * (1 - size) + (k === 2 ? (centre[2] < 0 ? -1 : 1) * proud : 0)) * 1e4) / 1e4);
    const { id: _id, material: _material, tone: _tone, texture: _texture, ...rest } = solid as VolumeSolid & { texture?: boolean };
    return [{ ...rest, id: `${prefix}-${String(i).padStart(4, "0")}`, material, tone, role: "detail", transform: { translation: shift, ...(size === 1 ? {} : { scale: [size, size, size] }) } } as VolumeSolid];
  });
}

const boneAt = (x: number): string => `fol-${[-0.62, -0.2, 0.22, 0.64].reduce((best, at, i) => (Math.abs(at - x) < Math.abs([-0.62, -0.2, 0.22, 0.64][best]! - x) ? i : best), 0) + 1}-hi`;

/** 🌳️ The adult, flowering shoots: where each leaves the plant, the way it points and its length. Sixteen stand out of the top from the top rail the ivy rides on. */
const shoots = [
  ...Array.from({ length: 16 }, (_, i) => {
    const x = -0.84 + (1.68 * (i + 0.5)) / 16 + 0.03 * sway(`top/x/${i}`);
    const side = i % 2 === 0 ? -1 : 1;
    return { foot: [x, 1.98, side * 0.03] as Vec, dir: unit([0.75 * sway(`top/lean/${i}`), 1, side * (0.25 + 0.5 * rnd(`top/out/${i}`))]), length: 0.1 + 0.09 * rnd(`top/len/${i}`) };
  }),
];
const tip = (s: (typeof shoots)[number]): Vec => add(s.foot, mul(s.dir, s.length));

const stalks = () => shoots.map((s, i) => cone(plant, boneAt(s.foot[0]), s.foot, tip(s), 0.003, 0.0022, { material: "ivy-shoot", tone: 0.4, prefix: "adult-shoot", role: "detail" }, i + 1, { slender: true }));

const rhombic = [[0, 0], [0.012, -0.018], [0.032, -0.03], [0.058, -0.02], [0.088, 0], [0.058, 0.02], [0.032, 0.03], [0.012, 0.018]] as [number, number][];
const adultLeaves = () => shoots.flatMap((s, i) => [0.12, 0.3, 0.48, 0.66, 0.84].map((share, k) => {
  const side = unit(cross(s.dir, UP));
  const out = unit(add(mul(side, k % 2 === 1 ? -1 : 1), add(mul(s.dir, 0.55), mul(cross(s.dir, side), k > 2 ? 0.8 : 0))));
  return plate(plant, boneAt(s.foot[0]), add(s.foot, mul(s.dir, s.length * share)), out, cross(out, cross(s.dir, side)), rhombic, 0.0012, { material: "ivy-adult-leaf", tone: 0.34, prefix: `adult-leaf-${"abcde"[k]}` }, i + 1, { sheet: true });
}));

/** 🫐️ The globe umbels of the adult shoots: one at the end of every shoot on its peduncle, which runs inside the shoot down to the mat, and on the sixteen shoots of the top two smaller ones on side peduncles below it (ivy flowers in a raceme of umbels, the end one first and largest). At 1:50 an umbel is a wreath of eight flowers or berries about one at the pole, coarser one globe. */
function umbels(scale: Scale): VolumeSolid[] {
  const dress = { material: "ivy-berry", tone: 0.3, prefix: "umbel" };
  const globe = (bone: string, from: Vec, centre: Vec, axis: Vec, size: number, n: number, whole = false): VolumeSolid[] => {
    const peduncle = cone(plant, bone, from, centre, 0.0022, 0.002, { ...dress, prefix: "umbel-peduncle", role: "detail" }, n, { slender: true, ...(whole ? { tags: [`organ-umbel-${n}`] } : {}) });
    if (scale !== 50) return [peduncle, egg(plant, bone, centre, axis, UP, (scale === 100 ? [0.024, 0.024, 0.024] : [0.028, 0.028, 0.028]).map((r) => r * size) as unknown as Vec, dress, n, whole ? { tags: [`organ-umbel-${n}`] } : {})];
    const berry = 0.0068 * size;
    const ring = add(centre, mul(unit(cross(axis, UP)), 0.0152 * size));
    return [
      peduncle,
      { ...egg(plant, bone, ring, axis, UP, [berry, berry, berry], { ...dress, prefix: "umbel-wreath" }, n), repeat: stepped(plant.frames[bone]!, 8, centre, axis, Math.PI / 4), tags: [`organ-umbel-${n}`] } as VolumeSolid,
      egg(plant, bone, add(centre, mul(axis, 0.0128 * size)), axis, UP, [berry * 1.04, berry * 1.04, berry * 1.04], { ...dress, prefix: "umbel-pole" }, n, { tags: [`organ-umbel-${n}`] }),
      egg(plant, bone, centre, axis, UP, [0.0098 * size, 0.0098 * size, 0.0098 * size], { ...dress, prefix: "umbel-heart" }, n, { tags: [`organ-umbel-${n}`] }),
    ];
  };
  return shoots.flatMap((s, i) => {
    const bone = boneAt(s.foot[0]);
    const side = unit(cross(s.dir, UP));
    const laterals = i >= 16 || scale === 200 ? [] : [0.62, 0.84].flatMap((share, k) => {
      const from = add(s.foot, mul(s.dir, s.length * share));
      const axis = unit(add(mul(side, k === 0 ? 1 : -1), mul(s.dir, 0.7)));
      return globe(bone, from, add(from, mul(axis, 0.05 + 0.012 * rnd(`umbel/side/${i}/${k}`))), axis, 0.78, 101 + 2 * i + k, true);
    });
    return [...globe(bone, s.foot, add(tip(s), mul(s.dir, 0.014)), s.dir, 1, i + 1), ...laterals];
  });
}

/** ❄️ Snow: a ridge on the top of every upper mat, a cap on both posts, and at the fine scales little shelves on single leaves. */
function snow(scale: Scale): VolumeSolid[] {
  const white = { material: "ivy-snow", tone: 0.96 };
  const head = leavesOf(scale).filter(({ solid }) => solid.id.includes("-f-"));
  const crest = (x: number): number => Math.max(...head.filter((leaf) => Math.abs(leaf.centre[0] - x) < 0.16).map((leaf) => leaf.centre[1])) + (scale === 500 ? 0.02 : 0.045);
  const xs = [-0.84, -0.62, -0.4, -0.18, 0.04, 0.26, 0.48, 0.68, 0.86];
  const [flat, high] = scale === 500 ? [0.105, 0.06] : [0.07, 0.03];
  const ridges = xs.map((x, i) => egg(plant, scale === 500 ? "panel" : boneAt(x), [x, crest(x), 0], [1, 0.12 * sway(`snow/r/${i}`), 0], UP, [0.15 + 0.02 * sway(`snow/l/${i}`), high * (0.85 + 0.3 * rnd(`snow/h/${i}`)), flat], { ...white, prefix: "snow-ridge" }, i + 1));
  const caps = scale === 500 ? [] : ["post-l", "post-r"].map((bone, i) => egg(plant, bone, world(plant.frames[bone]!, [2.108, 0, 0]), [1, 0, 0], UP, [0.05, scale === 200 ? 0.022 : 0.018, 0.05], { ...white, prefix: "snow-cap" }, i + 1));
  const radii: Vec = scale === 50 ? [0.034, 0.011, 0.022] : [0.046, 0.014, 0.032];
  const shelves = scale > 100 ? [] : leavesOf(scale).filter(({ solid }) => rnd(`snow/${solid.id}`) < (scale === 50 ? 0.07 : 0.1)).map(({ solid, centre }, i) => egg(plant, solid.bone, [centre[0], centre[1] + 0.012, centre[2] + (centre[2] < 0 ? -0.008 : 0.008)], [1, 0, 0], UP, radii, { ...white, prefix: "snow-shelf" }, i + 1));
  return [...ridges, ...caps, ...shelves];
}

const each = <T,>(make: (scale: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as Record<Scale, T>;
const bronze = each((s) => overlay(s, "bronze", "bronzed-leaf", "ivy-bronze", 0.3, s <= 100 ? 0.004 : 0.006, 1, (h, edge) => (s === 50 ? 0.03 + 0.11 * h + (edge ? 0.1 : 0) : s === 100 ? 0.04 + 0.16 * h + (edge ? 0.1 : 0) : 0.12 + 0.3 * h)));
const tips = each((s) => overlay(s, "tips", "shoot-tip", "ivy-young", 0.6, s <= 100 ? 0.004 : 0.008, s <= 100 ? 0.62 : 0.7, (h, edge) => (s === 50 ? (edge ? 0.5 : 0.16) : s === 100 ? (edge ? 0.5 : 0.1) : edge ? 0.7 : 0.3)));
const yellow = each((s) => overlay(s, "yellow", "yellow-leaf", "ivy-yellow", 0.7, s <= 100 ? 0.004 : 0.007, 1, (h) => (s === 50 ? 0.028 - 0.018 * h : s === 100 ? 0.04 - 0.025 * h : 0.06 - 0.03 * h)));

const parts = [
  part("adult-shoots", { en: "Adult shoots standing out of the mats", de: "Altersform-Triebe, die aus den Matten ragen" }, "base", 0.5, { 50: [...stalks(), ...adultLeaves()], 100: [...stalks(), ...adultLeaves()], 200: stalks() }, {
    en: "1:50 and 1:100: sixteen stiff shoots of 10 to 19 cm by 6 mm out of the top, as slender rods, each with five rhombic, unlobed leaves of 9 by 6 cm; 1:200: the rods alone; 1:500: below the printable feature.",
    de: "1:50 und 1:100: sechzehn steife Triebe von 10 bis 19 cm auf 6 mm aus der Oberkante, als schlanke Stäbe, jeder mit fünf rautenförmigen, ungelappten Blättern von 9 auf 6 cm; 1:200: nur die Stäbe; 1:500: unter der druckbaren Größe.",
  }, "stems"),
  part("umbels", { en: "Globe umbels of flowers, then berries", de: "Kugeldolden mit Blüten, dann Beeren" }, "base", 0.3, { 50: umbels(50), 100: umbels(100), 200: umbels(200) }, {
    en: "1:50: one umbel of 4.4 cm at every shoot end, a wreath of eight flowers or berries drawn 14 mm about one at the pole and the heart of rays that holds them, on a peduncle that runs inside the shoot, and on the sixteen shoots of the top two side umbels of 3.4 cm on peduncles of 5 to 6 cm below it; 1:100: the same umbels as globes of 4.8 and 3.7 cm; 1:200: one globe of 5.6 cm a shoot; 1:500: below the printable feature.",
    de: "1:50: eine Dolde von 4,4 cm an jedem Triebende, ein Kranz aus acht Blüten oder Beeren, 14 mm gezeichnet, um eine am Pol und das Herz aus Strahlen, das sie hält, an einem Stiel, der im Trieb verläuft, und an den sechzehn Trieben der Oberkante darunter zwei Seitendolden von 3,4 cm an Stielen von 5 bis 6 cm; 1:100: dieselben Dolden als Kugeln von 4,8 und 3,7 cm; 1:200: eine Kugel von 5,6 cm je Trieb; 1:500: unter der druckbaren Größe.",
  }, "leaves-upper"),
  part("bronzed-leaves", { en: "Leaves bronzed by cold", de: "Von Kälte bronzierte Blätter" }, "centre", 0, bronze, {
    en: "Every scale: a share of the plant's own leaves (sprays at 1:200 and 1:500), rising towards the exposed top and edges, repeated 4 to 6 mm proud of the mat in bronze-purple.",
    de: "Alle Maßstäbe: ein Anteil der eigenen Blätter der Pflanze (Zweige bei 1:200 und 1:500), der zur exponierten Oberkante und zu den Rändern zunimmt, 4 bis 6 mm vor der Matte in Bronze-Violett wiederholt.",
  }, "leaves-upper"),
  part("shoot-tips", { en: "Light-green shoot tips", de: "Hellgrüne Triebspitzen" }, "centre", 0.2, tips, {
    en: "Every scale: young leaves at 0.6 of the size of the plant's own, 4 mm proud of leaves all over both faces (one in six at 1:50, one in ten at 1:100) and of half the leaves of the trailing and overhanging shoots; at 1:200 and 1:500 leaves at 0.7.",
    de: "Alle Maßstäbe: junge Blätter in 0,6-facher Größe der eigenen, 4 mm vor Blättern auf beiden Flächen (jedes sechste bei 1:50, jedes zehnte bei 1:100) und vor der Hälfte der Blätter der hängenden und überhängenden Triebe; bei 1:200 und 1:500 Blätter in 0,7-facher Größe.",
  }, "leaves-upper"),
  part("yellow-leaves", { en: "Old yellow leaves", de: "Alte gelbe Blätter" }, "centre", 0, yellow, {
    en: "Every scale: a few of the plant's own leaves, more of them low down, repeated in yellow before they drop.",
    de: "Alle Maßstäbe: einige der eigenen Blätter der Pflanze, unten mehr, in Gelb wiederholt, bevor sie fallen.",
  }, "leaves-lower"),
  part("snow", { en: "Snow on the top, the posts and single leaves", de: "Schnee auf Oberkante, Pfosten und einzelnen Blättern" }, "centre", 6, each(snow), {
    en: "1:50 and 1:100: a ridge 12 cm high on every upper mat, a cap on both posts and shelves of 7 to 9 cm on single leaves of both faces; 1:200: ridges and caps; 1:500: one ridge along the screen.",
    de: "1:50 und 1:100: ein 12 cm hoher Grat auf jeder oberen Matte, eine Haube auf beiden Pfosten und Polster von 7 bis 9 cm auf einzelnen Blättern beider Flächen; 1:200: Grate und Hauben; 1:500: ein Grat entlang der Wand.",
  }),
];

/** 🌗️ The curtain in three greens: the leaves between light and shade in `mid`, those in the light and in the shade a step beside it. */
const leafy = (mid: string | readonly [string, string], lit: string | readonly [string, string], dim: string | readonly [string, string]) => ({ leaves: look(1, 1, mid), "leaves-lit": look(1, 1, lit), "leaves-dim": look(1, 1, dim) });
const adult = { "adult-shoots": look(1) };
const season: Season = {
  asset: plant.id,
  provenance: provenance("Handcrafted from the habitat calendar; adult shoots, umbels and winter colour after the floras in the references of the habitat file.", "Von Hand nach dem Standortkalender gebaut; Altersform-Triebe, Dolden und Winterfärbung nach den Floren in den Quellen der Standortdatei."),
  poses: {
    "summer-calm": { en: "Calm", de: "Windstill" },
    "summer-night": { en: "Calm night", de: "Windstille Nacht" },
    breezy: { en: "Fresh breeze", de: "Frische Brise" },
    storm: { en: "Storm", de: "Sturm" },
  },
  summary: { en: "English ivy (Hedera helix) on a freestanding timber trellis, 1.9 m wide and 2.1 m high: four main stems woven through the lattice carry evergreen leaf mats 0.25 m thick over the upper three quarters, with adult shoots standing out of the top that flower in autumn and carry berries until spring.", de: "Gemeiner Efeu (Hedera helix) an einem frei stehenden Holzspalier, 1,9 m breit und 2,1 m hoch: vier durch das Gitter geflochtene Hauptsprosse tragen über die oberen drei Viertel 0,25 m dicke, immergrüne Blattmatten; aus der Oberkante ragen Altersform-Triebe, die im Herbst blühen und bis zum Frühling Beeren tragen." },
  materials: [
    tint("ivy-winter", { en: "Ivy leaf in winter (very dark green)", de: "Efeublatt im Winter (sehr dunkles Grün)" }, "#2b4630"),
    tint("ivy-deep", { en: "Ivy leaf in autumn (deep green)", de: "Efeublatt im Herbst (sattgrün)" }, "#2e5231"),
    tint("ivy-flush", { en: "Ivy mat in the spring flush (brighter green)", de: "Efeumatte im Frühjahrsaustrieb (helleres Grün)" }, "#42682f"),
    tint("ivy-bright", { en: "Ivy leaf in the light (bright green)", de: "Efeublatt im Licht (helles Grün)" }, "#6a8f45"),
    tint("ivy-night", { en: "Ivy leaf in the shade (black-green)", de: "Efeublatt im Schatten (schwarzgrün)" }, "#1f3324"),
    tint("ivy-dry-lit", { en: "Dry ivy leaf in the light (pale olive)", de: "Trockenes Efeublatt im Licht (helles Oliv)" }, "#8b8f5a"),
    tint("ivy-bronze", { en: "Ivy leaf bronzed by cold (bronze-purple)", de: "Kältebronziertes Efeublatt (bronze-violett)" }, "#5e4038"),
    tint("ivy-young", { en: "Young ivy leaf (light green, glossy)", de: "Junges Efeublatt (hellgrün, glänzend)" }, "#93b858"),
    tint("ivy-yellow", { en: "Old ivy leaf (yellow)", de: "Altes Efeublatt (gelb)" }, "#cdb84d"),
    tint("ivy-dry", { en: "Ivy leaf after drought (dull olive)", de: "Efeublatt nach Trockenheit (matt oliv)" }, "#687040"),
    tint("ivy-adult-leaf", { en: "Unlobed leaf of the adult form", de: "Ungelapptes Blatt der Altersform" }, "#385a33"),
    tint("ivy-shoot", { en: "Adult shoot (green-brown)", de: "Altersform-Trieb (grünbraun)" }, "#6a6a45"),
    tint("ivy-flower-bud", { en: "Umbel in bud (green)", de: "Dolde in Knospe (grün)" }, "#8a9a52"),
    tint("ivy-flower", { en: "Ivy flowers (yellow-green, yellow anthers)", de: "Efeublüten (gelbgrün, gelbe Staubbeutel)" }, "#bcbb5c"),
    tint("ivy-berry-green", { en: "Unripe ivy berries (green)", de: "Unreife Efeubeeren (grün)" }, "#6d8845"),
    tint("ivy-berry-brown", { en: "Unripe ivy berries in winter (green-brown)", de: "Unreife Efeubeeren im Winter (grünbraun)" }, "#6a6441"),
    tint("ivy-berry", { en: "Ripe ivy berries (blue-black)", de: "Reife Efeubeeren (blauschwarz)" }, "#25283a"),
    tint("ivy-snow", { en: "Snow", de: "Schnee" }, "#f1f4f7", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "ivy-leaf": "#355a30", "ivy-stem": "#6b5a47", "timber-c24": "#a08a68", "steel-s235": "#9ea3a6" },
  tissues: [
    { id: "leaves", title: { en: "Leaves", de: "Blätter" }, materials: ["ivy-leaf"], ids: ["leaf-mid"], pivot: "centre" },
    { id: "leaves-lit", title: { en: "Leaves in the light", de: "Blätter im Licht" }, materials: ["ivy-leaf"], ids: ["leaf-lit"], pivot: "centre" },
    { id: "leaves-dim", title: { en: "Leaves in the shade", de: "Blätter im Schatten" }, materials: ["ivy-leaf"], ids: ["leaf-dim", "mat-"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-hue", leafy("ivy-winter", "ivy-deep", "ivy-night"), { ...adult, umbels: look(1, [0.74, 0.86], ["ivy-berry-green", "ivy-berry-brown"]), "bronzed-leaves": look([0.45, 1]) }, { en: "Very dark mats, more and more leaves bronze-purple towards the exposed top; unripe green-brown berries on the top shoots.", de: "Sehr dunkle Matten, zur exponierten Oberkante hin immer mehr bronze-violette Blätter; unreife grünbraune Beeren an den oberen Trieben." }),
    stage(plant, "ripe-berries", leafy(["ivy-winter", "ivy-leaf"], ["ivy-deep", "ivy-flush"], ["ivy-night", "ivy-winter"]), { ...adult, umbels: look(1, [0.86, 1], ["ivy-berry-brown", "ivy-berry"]), "bronzed-leaves": look([1, 0.1]) }, { en: "Blue-black berries in globes above the dark leaves; the bronze fades as it warms.", de: "Blauschwarze Beeren in Kugeln über dem dunklen Laub; die Bronzefärbung vergeht mit der Wärme." }),
    stage(plant, "new-shoots", leafy(["ivy-leaf", "ivy-flush"], ["ivy-flush", "ivy-bright"], ["ivy-winter", "ivy-deep"]), { ...adult, umbels: look([0.75, 0], 1, "ivy-berry"), "shoot-tips": look([0.12, 1], [0.6, 1]), "yellow-leaves": look([1, 0.25]) }, { en: "Light-green shoot tips all over the mats and along the trailing shoots; the last berries are taken by birds, a few old leaves yellow and drop.", de: "Hellgrüne Triebspitzen auf den ganzen Matten und an den hängenden Trieben; die letzten Beeren holen die Vögel, einzelne alte Blätter vergilben und fallen." }),
    stage(plant, "summer-leaf", leafy(["ivy-flush", "ivy-leaf"], ["ivy-bright", "ivy-flush"], ["ivy-deep", "ivy-winter"]), { ...adult, "shoot-tips": look([1, 0], 1, ["ivy-young", "ivy-leaf"]), "yellow-leaves": look([0.25, 0]) }, { en: "The authored closed mats; the young leaves darken into them; no flowers.", de: "Die gezeichneten geschlossenen Matten; die jungen Blätter dunkeln in sie hinein; keine Blüten." }),
    stage(plant, "flowering", leafy(["ivy-leaf", "ivy-deep"], ["ivy-flush", "ivy-leaf"], "ivy-winter"), { ...adult, umbels: look([0.3, 1, 1], [0.76, 1, 1], ["ivy-flower-bud", "ivy-flower"]) }, { en: "Yellow-green globe umbels open on the adult shoots among their unlobed leaves.", de: "Gelbgrüne Kugeldolden öffnen sich an den Altersform-Trieben zwischen ihren ungelappten Blättern." }),
    stage(plant, "green-fruit", leafy(["ivy-deep", "ivy-winter"], ["ivy-leaf", "ivy-deep"], ["ivy-winter", "ivy-night"]), { ...adult, umbels: look(1, [1, 0.74], ["ivy-flower", "ivy-berry-green"]), "bronzed-leaves": look([0, 0.45]) }, { en: "Flowers over: umbels of small hard green berries, deep-green foliage, the first leaves bronzing.", de: "Blüte vorbei: Dolden kleiner, harter grüner Beeren, sattgrünes Laub, erste Blätter bronzieren." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow ridges on the top of the mats and the posts, shelves on single leaves; the leaves stay.", de: "Schneegrate auf der Oberkante der Matten und den Pfosten, Polster auf einzelnen Blättern; das Laub bleibt." } },
    drought: { tissues: { leaves: { share: 1, size: 1, material: "ivy-dry" }, "leaves-lit": { share: 1, size: 1, material: "ivy-dry-lit" }, "leaves-dim": { share: 1, size: 1, material: "ivy-deep" } }, parts: ["yellow-leaves"], notes: { en: "The mats turn dull olive and old leaves yellow.", de: "Die Matten werden matt oliv, alte Blätter vergilben." } },
    frost: { tissues: { leaves: { share: 1, size: 1, material: "ivy-winter" }, "leaves-lit": { share: 1, size: 1, material: "ivy-deep" }, "leaves-dim": { share: 1, size: 1, material: "ivy-night" } }, parts: ["bronzed-leaves"], notes: { en: "Hard frost darkens the leaves and bronzes the exposed ones; nothing is shed.", de: "Strenger Frost dunkelt das Laub und bronziert die exponierten Blätter; nichts fällt ab." } },
  },
  swatches: swatches({ "ivy-leaf": "leaf", "ivy-stem": "wood", "timber-c24": "timber", "steel-s235": "steel", "ivy-winter": "leaf", "ivy-deep": "leaf", "ivy-flush": "leaf", "ivy-bronze": "bronze", "ivy-bright": "young", "ivy-night": "leaf", "ivy-dry-lit": "dry", "ivy-young": "young", "ivy-yellow": "yellow", "ivy-dry": "dry", "ivy-adult-leaf": "leaf", "ivy-shoot": "brown", "ivy-flower-bud": "young", "ivy-flower": "yellow", "ivy-berry-green": "young", "ivy-berry-brown": "brown", "ivy-berry": "berry", "ivy-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
