/** 🍒️ The seasons of the cherry laurel (Prunus laurocerasus): `node cherry-laurel.ts [out.json]` writes `🗂️catalog/🌳️vegetation/cherry-laurel/🍂️season/🔣️.json`.
 *
 * An evergreen shrub of large glossy leaves: its year stands on the outside of the five leaf masses. Short green bud spikes in the leaf axils through winter, upright creamy candles of 7 to 13 cm in spring, bright yellow-green shoots above the dark old leaves while a few old ones yellow and drop, then loose racemes of drupes that turn from green over red to black.
 *
 * @see ./skin.ts — places on the surface of the leaf masses
 * @see ../kit/🟦️.ts — the season kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, axisSolid, blob, blossom, census, cross, leaves, look, mul, outline, part, readPlant, rnd, SCALES, square, stage, sway, tint, unit, UP, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { mottle, scatter, skinOf, strew, type Skin, type Spot } from "./skin.ts";

import { snowOn } from "../m10/conifer.ts";
const whole = readPlant("cherry-laurel");
const plant = { ...whole, levels: Object.fromEntries(Object.entries(whole.levels).map(([s, level]) => [s, { ...level, masses: level.masses.filter((mass) => mass.id.startsWith("crown")) }])) as unknown as typeof whole.levels };
const skins = Object.fromEntries(SCALES.map((s) => [s, plant.levels[s].masses.map((m) => skinOf(plant, s, m.id))])) as Record<Scale, Skin[]>;

const outer = (floor: number, seed: string, patch = 0.55) => (p: Vec, n: Vec): number => (n[1] < floor ? 0 : (0.3 + 0.7 * Math.min(1, n[1] - floor)) * (1 - patch + patch * mottle(p, 0.9, seed)));
const places = (s: Scale, seed: string, count: number, apartM: number, lift: number, weight: (p: Vec, n: Vec) => number): Spot[] => scatter(plant, skins[s], { seed, count, apartM, lift, weight });

/** 🕯️ Candles: one tapering upright body per place, `lengthM` long (a range), its foot sunk between the leaves, leaning a little each its own way. */
function candles(spots: readonly Spot[], dress: Dress, lengthM: readonly [number, number], widthM: number, tipM: number): VolumeSolid[] {
  return spots.map((spot, i) => {
    const length = lengthM[0] + (lengthM[1] - lengthM[0]) * rnd(`${spot.key}/l`);
    const side = square(spot.out, UP);
    const d = unit(add(spot.out, add(mul(side, sway(`${spot.key}/a`) * 0.22), mul(cross(spot.out, side), sway(`${spot.key}/b`) * 0.22))));
    const foot = add(spot.p, mul(spot.n, -0.045));
    return axisSolid(plant, spot.bone, [foot, add(foot, mul(d, length + 0.05))], [widthM / 2, tipM / 2], dress, i + 1);
  });
}

/** 🥚️ One body per place lying as the place points, sunk by a quarter: the coarse stand-in for a tuft or bunch. */
const lumps = (spots: readonly Spot[], dress: Dress, lengthM: number, widthM: number, hang = 0): VolumeSolid[] => spots.map((spot, i) => {
  const d = unit(add(mul(spot.out, 1 - hang), [sway(`${spot.key}/hx`) * 0.1, -hang, sway(`${spot.key}/hz`) * 0.1]));
  const size = 1 + 0.25 * rnd(`${spot.key}/s`);
  return blob(plant, spot.bone, add(spot.p, mul(d, lengthM * size * 0.25)), d, spot.n, [(lengthM * size) / 2, (widthM * size) / 2, (widthM * size) / 2], dress, i + 1);
});

const bud = { material: "laurel-bud", tone: 0.7 };
const cream = { material: "laurel-flower", tone: 0.92 };
const fresh = { material: "laurel-shoot", tone: 0.78 };
const yellow = { material: "laurel-leaf-yellow", tone: 0.82 };
const drupe = { material: "laurel-fruit-green", tone: 0.6 };
const white = { material: "laurel-snow", tone: 0.96 };

const flowering = (s: Scale, count: number, apartM: number) => places(s, "raceme", count, apartM, 0.72, outer(-0.45, "raceme"));
const fruiting = (s: Scale, seed: string, count: number, apartM: number) => places(s, seed, count, apartM, 0, outer(-0.7, "raceme", 0.4));
const flushing = (s: Scale, count: number, apartM: number) => places(s, "shoot", count, apartM, 0.62, outer(-0.3, "shoot", 0.3)).map((spot) => ({ ...spot, p: add(spot.p, mul(spot.n, -0.02)) }));
const ageing = (s: Scale, count: number, apartM: number) => places(s, "old", count, apartM, 0, (p, n) => (n[1] > 0.45 ? 0 : 0.4 + 0.6 * mottle(p, 0.7, "old")));

const youngLeaf = outline({ kind: "simple", lengthM: 0.15, widthM: 0.048, pointed: 0.55, stalk: 0.08 });
const youngLeafCoarse = outline({ kind: "simple", lengthM: 0.15, widthM: 0.06, pointed: 0.5, stalk: 0.08 });
const oldLeaf = outline({ kind: "simple", lengthM: 0.14, widthM: 0.05, pointed: 0.5, stalk: 0.08 });

const parts = [
  part("bud-spikes", { en: "Short green flower-bud spikes in the leaf axils", de: "Kurze grüne Knospentrauben in den Blattachseln" }, "base", 0.6, {
    50: candles(flowering(50, 220, 0.13), { ...bud, prefix: "bud" }, [0.03, 0.045], 0.012, 0.01),
  }, { en: "1:50: 220 spikes of 3 to 4.5 cm by 12 mm standing between the outer leaves where the candles will open; 1:100 and coarser: a spike 1 cm thick lies below the printable 20 mm.", de: "1:50: 220 Trauben von 3 bis 4,5 cm auf 12 mm zwischen den äusseren Blättern, dort wo sich die Kerzen öffnen werden; ab 1:100: eine 1 cm dicke Traube liegt unter den druckbaren 20 mm." }, "leaf-sun"),
  part("racemes", { en: "Upright creamy white flower candles", de: "Aufrechte cremeweiße Blütenkerzen" }, "base", 4, {
    50: candles(flowering(50, 380, 0.13), { ...cream, prefix: "raceme" }, [0.08, 0.13], 0.03, 0.018),
    100: candles(flowering(100, 260, 0.17), { ...cream, prefix: "raceme" }, [0.09, 0.14], 0.028, 0.02),
    200: candles(flowering(200, 120, 0.26), { ...cream, prefix: "raceme" }, [0.13, 0.17], 0.045, 0.04),
  }, { en: "1:50: 380 candles of 8 to 13 cm, 30 mm at the foot and 18 mm at the tip, standing upright off the outside of the masses in drifts, none beneath; 1:100: 260 candles of 9 to 14 cm by 28 mm; 1:200: 120 candles drawn 13 to 17 cm by 45 mm; 1:500: a candle of 2.5 cm lies far below the printable 100 mm.", de: "1:50: 380 Kerzen von 8 bis 13 cm, 30 mm am Fuss und 18 mm an der Spitze, die in Zügen aufrecht von der Aussenseite der Massen abstehen, keine an der Unterseite; 1:100: 260 Kerzen von 9 bis 14 cm auf 28 mm; 1:200: 120 Kerzen, 13 bis 17 cm auf 45 mm gezeichnet; 1:500: eine 2,5 cm dicke Kerze liegt weit unter den druckbaren 100 mm." }, "leaf-sun"),
  part("new-leaves", { en: "Bright yellow-green new shoots", de: "Leuchtend gelbgrüne Neutriebe" }, "base", 7, {
    50: leaves(plant, 50, flushing(50, 250, 0.17), { ...fresh, prefix: "shoot", blade: youngLeaf, count: 4, spreadDeg: 34 }),
    100: leaves(plant, 100, flushing(100, 190, 0.2), { ...fresh, prefix: "shoot", blade: youngLeafCoarse, count: 3, spreadDeg: 36 }),
    200: lumps(flushing(200, 90, 0.3), { ...fresh, prefix: "shoot" }, 0.17, 0.085),
  }, { en: "1:50: 250 shoots of four upright leaves with the true outline, 15 by 4.8 cm of which the lowest 5 cm stand inside the mass, above the upper and outer skin; 1:100: 190 shoots of three leaves of 15 cm; 1:200: 90 shoot tips as bodies of 17 by 8.5 cm; 1:500: below the printable feature.", de: "1:50: 250 Triebe aus vier aufrechten Blättern mit wahrem Umriss, 15 auf 4,8 cm, von denen die untersten 5 cm in der Masse stecken, über der oberen und äusseren Haut; 1:100: 190 Triebe aus drei Blättern von 15 cm; 1:200: 90 Triebspitzen als Körper von 17 auf 8,5 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("yellow-leaves", { en: "Old leaves turning yellow", de: "Vergilbende alte Blätter" }, "base", 0.5, {
    50: leaves(plant, 50, ageing(50, 50, 0.2), { ...yellow, prefix: "yellow", blade: oldLeaf, count: 1, spreadDeg: 55, droop: 0.6 }),
    100: leaves(plant, 100, ageing(100, 36, 0.3), { ...yellow, prefix: "yellow", blade: oldLeaf, count: 1, spreadDeg: 55, droop: 0.6, size: 1.3 }),
  }, { en: "1:50: 50 single hanging leaves of 14 cm low and inside on the masses; 1:100: 36 leaves drawn 18 cm; 1:200 and 1:500: a few single leaves do not print.", de: "1:50: 50 einzelne hängende Blätter von 14 cm unten und innen an den Massen; 1:100: 36 Blätter, 18 cm gezeichnet; 1:200 und 1:500: wenige Einzelblätter sind nicht druckbar." }, "leaf-shade"),
  part("litter", { en: "Shed old leaves under the shrub", de: "Abgeworfene alte Blätter unter dem Strauch" }, "centre", 0.6, {
    50: strew(plant, skinOf(plant, 50, "mulch"), { ...yellow, prefix: "litter", seed: "litter", count: 46, apartM: 0.1, leafM: 0.14, widthM: 0.05 }),
    100: strew(plant, skinOf(plant, 100, "mulch"), { ...yellow, prefix: "litter", seed: "litter", count: 24, apartM: 0.15, leafM: 0.17, widthM: 0.065 }),
  }, { en: "1:50: 46 single leaves of 14 by 5 cm in drifts on the mulched bed; 1:100: 24 leaves drawn 17 cm; coarser: too few to print.", de: "1:50: 46 einzelne Blätter von 14 auf 5 cm in Zügen auf dem gemulchten Beet; 1:100: 24 Blätter, 17 cm gezeichnet; gröber: zu wenige, um druckbar zu sein." }),
  part("drupes", { en: "Racemes of cherry-like drupes", de: "Trauben kirschartiger Steinfrüchte" }, "base", 6, {
    50: blossom(plant, 50, fruiting(50, "drupe", 240, 0.16), { ...drupe, prefix: "drupe", form: "raceme", flowerM: 0.014, count: 8, lengthM: 0.085, widthM: 0.034, hang: 0.7 }),
    100: lumps(fruiting(100, "drupe", 120, 0.22), { ...drupe, prefix: "drupe" }, 0.09, 0.03, 0.7),
    200: lumps(fruiting(200, "drupe", 56, 0.34), { ...drupe, prefix: "drupe" }, 0.13, 0.045, 0.7),
  }, { en: "1:50: 240 loose racemes of eight drupes of 14 mm on 8.5 cm, hanging half out of the leaves; 1:100: 120 racemes as hanging bodies of 9 by 3 cm; 1:200: 56 bodies drawn 13 by 4.5 cm; 1:500: below the printable feature.", de: "1:50: 240 lockere Trauben aus acht Steinfrüchten von 14 mm auf 8,5 cm, die halb aus dem Laub hängen; 1:100: 120 Trauben als hängende Körper von 9 auf 3 cm; 1:200: 56 Körper, 13 auf 4,5 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("late-drupes", { en: "Racemes that ripen last", de: "Zuletzt reifende Trauben" }, "base", 1.2, {
    50: blossom(plant, 50, fruiting(50, "late", 70, 0.26), { ...drupe, prefix: "late", form: "raceme", flowerM: 0.013, count: 6, lengthM: 0.07, widthM: 0.032, hang: 0.7 }),
    100: lumps(fruiting(100, "late", 30, 0.4), { ...drupe, prefix: "late" }, 0.08, 0.028, 0.7),
  }, { en: "1:50: 70 racemes of six drupes of 13 mm that are still red when the others are black; 1:100: 30 bodies of 8 by 2.8 cm; coarser: left out.", de: "1:50: 70 Trauben aus sechs Steinfrüchten von 13 mm, die noch rot sind, wenn die anderen schwarz sind; 1:100: 30 Körper von 8 auf 2,8 cm; gröber: weggelassen." }, "leaf-sun"),
  part("snow-cap", { en: "Wet snow on the leaf masses", de: "Nassschnee auf den Laubmassen" }, "centre", 70, Object.fromEntries(SCALES.map((s) => [s, snowOn(plant, s, { ...white, prefix: "snow", depthM: s === 500 ? 0.12 : 0.08, patchM: s === 50 ? 0.5 : s === 100 ? 0.55 : s === 200 ? 0.7 : 1.1, perM2: s === 500 ? 1.2 : 3.2, maxSlopeDeg: 52, least: 4, most: 300 })])), { en: "Overlapping drifts of 50 cm (55, 70, 110 cm at the coarser scales), 8 to 12 cm deep, lying in the skin of the five masses wherever it faces the sky within 52 degrees: the broad leaves hold wet snow as lumpy caps.", de: "Überlappende Wehen von 50 cm (55, 70, 110 cm in den gröberen Massstäben), 8 bis 12 cm hoch, die in der Haut der fünf Massen liegen, wo sie bis 52 Grad zum Himmel weist: die breiten Blätter halten Nassschnee als bucklige Hauben." }),
];

const wood = look(1);
const season: Season = {
  asset: "cherry-laurel",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts set on the true surface of the five leaf masses and tuned by eye against descriptions of Prunus laurocerasus through the year (axillary bud spikes, upright racemes, yellow-green flush with shedding of old leaves, drupes from green over red to black); sources in the habitat file.", de: "Teile auf der wahren Oberfläche der fünf Laubmassen gesetzt und nach Augenmass an Beschreibungen von Prunus laurocerasus im Jahreslauf abgestimmt (achselständige Knospentrauben, aufrechte Blütentrauben, gelbgrüner Austrieb mit Abwurf alter Blätter, Steinfrüchte von Grün über Rot nach Schwarz); Quellen in der Habitatdatei." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("laurel-leaf-lit", { en: "Glossy leaves in the light", de: "Glänzende Blätter im Licht" }, "#5f8f4a"),
    tint("laurel-leaf-winter-lit", { en: "Winter leaves in the light", de: "Winterblätter im Licht" }, "#567a4c"),
    tint("laurel-leaf-winter", { en: "Dull dark winter leaves", de: "Stumpfes dunkles Winterlaub" }, "#31482a"),
    tint("laurel-leaf-frost", { en: "Leaves drooping and rolled in hard frost", de: "Bei starkem Frost hängende, eingerollte Blätter" }, "#3a442b"),
    tint("laurel-leaf-dry", { en: "Dull, yellowing leaves in drought", de: "Stumpfes, vergilbendes Laub bei Trockenheit" }, "#6c7740"),
    tint("laurel-leaf-yellow", { en: "Yellow old leaves", de: "Gelbe alte Blätter" }, "#cdb94e"),
    tint("laurel-shoot", { en: "Soft bright yellow-green young leaves", de: "Weiche leuchtend gelbgrüne junge Blätter" }, "#a5c253"),
    tint("laurel-bud", { en: "Greenish flower buds", de: "Grünliche Blütenknospen" }, "#a3b06a"),
    tint("laurel-flower", { en: "Creamy white flowers", de: "Cremeweiße Blüten" }, "#f0ead2"),
    tint("laurel-flower-spent", { en: "Brown spent racemes", de: "Braune verblühte Trauben" }, "#8b6a45"),
    tint("laurel-fruit-green", { en: "Green drupes", de: "Grüne Steinfrüchte" }, "#86a04e"),
    tint("laurel-fruit-red", { en: "Red drupes", de: "Rote Steinfrüchte" }, "#a2342f"),
    tint("laurel-fruit-black", { en: "Glossy black drupes", de: "Glänzend schwarze Steinfrüchte" }, "#221c26"),
    tint("laurel-snow", { en: "Wet snow", de: "Nassschnee" }, "#eef2f5", { emissivity: 0.97, solarAbsorptivity: 0.25 }),
  ],
  colours: { "laurel-bark": "#5b5247", "laurel-leaf": "#2b4d28", "laurel-wood": "#c8a878", "bark-mulch": "#5c4433" },
  tissues: [
    { id: "foliage", title: { en: "Masses of glossy leaves", de: "Massen glänzender Blätter" }, materials: ["laurel-leaf"], ids: ["crown", "leaf-dim"], regions: ["leaf-sun", "leaf-shade"], strokes: ["shrub"], pivot: "centre" },
    { id: "lit-leaves", title: { en: "Leaves that shine in the light", de: "Blätter, die im Licht glänzen" }, materials: ["laurel-leaf"], ids: ["leaf-lit"], pivot: "centre" },
    { id: "wood", title: { en: "Stems and root crown", de: "Stämme und Wurzelstock" }, materials: ["laurel-bark"], regions: ["stem-bark"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { "lit-leaves": look(1, 1, ["laurel-leaf-lit", "laurel-leaf-winter-lit"]), foliage: look(1, 1, ["laurel-leaf", "laurel-leaf-winter"]), wood }, { "bud-spikes": look([0.6, 1], [0.7, 1]) }, { en: "Dark, a little duller; short green bud spikes stand in the axils of the outer leaves.", de: "Dunkel, etwas stumpfer; kurze grüne Knospentrauben stehen in den Achseln der äusseren Blätter." }),
    stage(plant, "flowering", { "lit-leaves": look(1, 1, ["laurel-leaf-winter-lit", "laurel-leaf-lit"]), foliage: look(1, 1, ["laurel-leaf-winter", "laurel-leaf"]), wood }, { "bud-spikes": look([1, 0]), racemes: look([0.3, 1, 1], [0.65, 1, 1], ["laurel-bud", "laurel-flower"]) }, { en: "The spikes stretch into upright creamy candles all over the outside.", de: "Die Trauben strecken sich zu aufrechten cremeweißen Kerzen über die ganze Aussenseite." }),
    stage(plant, "new-shoots", { "lit-leaves": look(1, 1, "laurel-leaf-lit"), foliage: look(1), wood }, { racemes: look([1, 0.4], [1, 0.8], ["laurel-flower", "laurel-flower-spent"]), "new-leaves": look([0.15, 1], [0.6, 1]), "yellow-leaves": look([0, 1]), litter: look([0, 1]) }, { en: "The candles brown; bright yellow-green shoots rise above the dark old leaves, some of which yellow and drop.", de: "Die Kerzen bräunen; leuchtend gelbgrüne Triebe erheben sich über das dunkle alte Laub, von dem einiges vergilbt und fällt." }),
    stage(plant, "fruit-green", { "lit-leaves": look(1, 1, "laurel-leaf-lit"), foliage: look(1), wood }, { racemes: look([0.4, 0], 0.8, "laurel-flower-spent"), "new-leaves": look([1, 0.45], 1, ["laurel-shoot", "laurel-leaf"]), "yellow-leaves": look([1, 0]), litter: look([1, 0.3]), drupes: look([0.6, 1], [0.5, 0.9], ["laurel-fruit-green", "laurel-fruit-red"]), "late-drupes": look([0.6, 1], [0.5, 0.9]) }, { en: "The new leaves darken into the mass; loose racemes of green drupes redden.", de: "Das neue Laub dunkelt in die Masse ein; lockere Trauben grüner Steinfrüchte röten sich." }),
    stage(plant, "fruit-ripe", { "lit-leaves": look(1, 1, "laurel-leaf-lit"), foliage: look(1), wood }, { "new-leaves": look([0.45, 0], 1, "laurel-leaf"), litter: look([0.3, 0]), drupes: look([1, 0.55], [0.9, 1], ["laurel-fruit-red", "laurel-fruit-black"]), "late-drupes": look(1, [0.9, 1], ["laurel-fruit-green", "laurel-fruit-red"]) }, { en: "Glossy black drupes hang among the leaves, a few racemes still red; birds begin to strip them.", de: "Glänzend schwarze Steinfrüchte hängen zwischen den Blättern, einige Trauben noch rot; die Vögel beginnen sie zu holen." }),
    stage(plant, "full-foliage", { "lit-leaves": look(1, 1, "laurel-leaf-lit"), foliage: look(1), wood }, { drupes: look([0.55, 0], 1, "laurel-fruit-black"), "late-drupes": look([1, 0], 1, ["laurel-fruit-red", "laurel-fruit-black"]), "bud-spikes": look([0, 0.6], [0.4, 0.7]) }, { en: "The authored shrub: dense glossy dark green; the last fruit goes and next year's bud spikes form.", de: "Der gezeichnete Strauch: dichtes, glänzendes Dunkelgrün; die letzten Früchte verschwinden, die Knospentrauben fürs nächste Jahr entstehen." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow-cap"], notes: { en: "Wet snow lies as caps on the broad leaves.", de: "Nassschnee liegt als Hauben auf den breiten Blättern." } },
    drought: { tissues: { "lit-leaves": { share: 1, size: 1, material: "laurel-leaf-dry" }, foliage: { share: 1, size: 1, material: "laurel-leaf-dry" } }, parts: ["yellow-leaves", "litter"], notes: { en: "The leaves dull, old ones yellow and are shed early.", de: "Das Laub wird stumpf, alte Blätter vergilben und fallen vorzeitig." } },
    frost: { tissues: { "lit-leaves": { share: 1, size: 1, material: "laurel-leaf-winter-lit" }, foliage: { share: 1, size: 1, material: "laurel-leaf-frost" } }, parts: [], notes: { en: "In hard frost the leaves droop and roll, the shrub looks darker and duller.", de: "Bei starkem Frost hängen die Blätter und rollen sich ein, der Strauch wirkt dunkler und stumpfer." } },
  },
  swatches: {
    goofy: { "laurel-leaf-lit": "grass", "laurel-leaf-winter-lit": "grass", "laurel-leaf-winter": "grass", "laurel-leaf-frost": "sky", "laurel-leaf-dry": "sunflower", "laurel-leaf-yellow": "sunflower", "laurel-shoot": "sunflower", "laurel-bud": "cream", "laurel-flower": "cream", "laurel-flower-spent": "shade", "laurel-fruit-green": "grass", "laurel-fruit-red": "cherry", "laurel-fruit-black": "ink", "laurel-snow": "cream" },
    aquarell: { "laurel-leaf-lit": "sap-green-pale", "laurel-leaf-winter-lit": "sap-green-pale", "laurel-leaf-winter": "sap-green", "laurel-leaf-frost": "neutral-tint", "laurel-leaf-dry": "yellow-ochre", "laurel-leaf-yellow": "yellow-ochre-pale", "laurel-shoot": "sap-green-pale", "laurel-bud": "sap-green-pale", "laurel-flower": "paper", "laurel-flower-spent": "burnt-sienna", "laurel-fruit-green": "sap-green-pale", "laurel-fruit-red": "alizarin", "laurel-fruit-black": "sepia", "laurel-snow": "paper" },
    manga: { "laurel-leaf-lit": "white", "laurel-leaf-winter-lit": "tone-light", "laurel-leaf-winter": "tone-dark", "laurel-leaf-frost": "tone-dark", "laurel-leaf-dry": "tone-light", "laurel-leaf-yellow": "white", "laurel-shoot": "white", "laurel-bud": "tone-light", "laurel-flower": "white", "laurel-flower-spent": "tone-dark", "laurel-fruit-green": "tone-light", "laurel-fruit-red": "tone-dark", "laurel-fruit-black": "black", "laurel-snow": "white" },
    futuristic: { "laurel-leaf-lit": "cyan", "laurel-leaf-winter-lit": "holo", "laurel-leaf-winter": "visor", "laurel-leaf-frost": "hull-lift", "laurel-leaf-dry": "hull-lift", "laurel-leaf-yellow": "glow", "laurel-shoot": "cyan", "laurel-bud": "holo", "laurel-flower": "glow", "laurel-flower-spent": "hull", "laurel-fruit-green": "cyan", "laurel-fruit-red": "magenta", "laurel-fruit-black": "hull-deep", "laurel-snow": "glow" },
    retro: { "laurel-leaf-lit": "mustard-flat", "laurel-leaf-winter-lit": "mustard-flat", "laurel-leaf-winter": "teal", "laurel-leaf-frost": "teal", "laurel-leaf-dry": "mustard", "laurel-leaf-yellow": "mustard-flat", "laurel-shoot": "mustard-flat", "laurel-bud": "mustard", "laurel-flower": "cream", "laurel-flower-spent": "brown-black", "laurel-fruit-green": "mustard", "laurel-fruit-red": "burnt-orange-flat", "laurel-fruit-black": "brown-black", "laurel-snow": "cream" },
  },
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
