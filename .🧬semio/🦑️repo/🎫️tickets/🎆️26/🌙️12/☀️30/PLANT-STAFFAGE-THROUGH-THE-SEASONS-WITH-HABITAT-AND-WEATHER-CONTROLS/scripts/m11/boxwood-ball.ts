/** 🟢️ The seasons of the clipped boxwood ball (Buxus sempervirens): `node boxwood-ball.ts [out.json]` writes `🗂️catalog/🌳️vegetation/boxwood-ball/🍂️season/🔣️.json`.
 *
 * An evergreen clipped ball has no bare state: its year is told on the clipped skin. Winter bronzing of the exposed side, yellow-green flower knots in the leaf axils, soft light shoots of 2 to 8 cm that blur the outline until the summer cut, and three-horned capsules near the surface.
 *
 * @see ./skin.ts — places on the surface of the ball
 * @see ../kit/🟦️.ts — the season kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, census, cross, look, mul, part, readPlant, rnd, SCALES, square, stage, sway, tint, unit, UP, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { mottle, scatter, skinOf, type Spot } from "./skin.ts";

import { snowOn } from "../m10/conifer.ts";
const plant = readPlant("boxwood-ball");
const skins = Object.fromEntries(SCALES.map((s) => [s, [skinOf(plant, s, "ball")]])) as Record<Scale, ReturnType<typeof skinOf>[]>;

const upper = (least: number) => (_: Vec, n: Vec): number => (n[1] < least ? 0 : Math.min(1, 0.35 + 0.65 * (n[1] - least)));

/** 🌱️ Soft shoots standing out of the clipped skin: one tapering body each, 2 to 8 cm, leaning to the light, a few long whips among many short ones. */
function shoots(scale: Scale, spots: readonly Spot[], dress: Dress, lengthM: readonly [number, number], widthM: number): VolumeSolid[] {
  return spots.map((spot, i) => {
    const whip = rnd(`${spot.key}/whip`) ** 2.2;
    const length = lengthM[0] + (lengthM[1] - lengthM[0]) * whip;
    const side = square(spot.out, UP);
    const d = unit(add(spot.out, add(mul(side, sway(`${spot.key}/a`) * 0.3), mul(cross(spot.out, side), sway(`${spot.key}/b`) * 0.3))));
    const width = widthM * (1 + 0.3 * rnd(`${spot.key}/w`));
    return blob(plant, spot.bone, add(spot.p, mul(d, length * 0.36)), d, UP, [length / 2, width / 2, width / 2], dress, i + 1);
  });
}

/** 🔘️ Knots sitting in the skin: one small body each, half sunk, flattened against the surface by `flat`. */
function knots(spots: readonly Spot[], dress: Dress, sizeM: number, flat = 1, sunk = 0.15): VolumeSolid[] {
  return spots.map((spot, i) => {
    const size = sizeM * (1 + 0.25 * rnd(`${spot.key}/s`));
    const side = square(spot.n, [sway(`${spot.key}/x`), 0.2, sway(`${spot.key}/z`)]);
    return blob(plant, spot.bone, add(spot.p, mul(spot.n, (size * flat) / 2 - size * flat * sunk)), side, spot.n, [size / 2, (size * flat) / 2, size / 2], dress, i + 1);
  });
}

const soft = { material: "box-shoot", tone: 0.74, role: "detail" as const };
const knot = { material: "box-flower", tone: 0.8, role: "texture" as const };
const seed = { material: "box-capsule", tone: 0.62, role: "texture" as const };
const white = { material: "box-snow", tone: 0.96 };

const flush = (s: Scale, count: number, apartM: number) => scatter(plant, skins[s], { seed: "shoot", count, apartM, lift: 0.3, weight: upper(-0.75) });

const parts = [
  part("flower-knots", { en: "Yellow-green flower knots in the leaf axils", de: "Gelbgrüne Blütenknäuel in den Blattachseln" }, "centre", 0.05, {
    50: knots(scatter(plant, skins[50], { seed: "flower", count: 180, apartM: 0.028, weight: (p, n) => (n[1] < -0.6 ? 0 : 0.35 + 0.65 * mottle(p, 0.2, "flower")) }), { ...knot, prefix: "flower" }, 0.0105, 1, 0.3),
  }, { en: "1:50: 180 groups of the 5 mm knots of neighbouring leaf axils with their protruding anthers, each drawn as one body of 10.5 to 13 mm (the printable feature is 10 mm), in loose drifts over the skin; the 2 mm winter buds and everything at 1:100 and coarser lie below the printable feature (20 mm and more): there the stage shows in the colour of the ball.", de: "1:50: 180 Gruppen der 5 mm grossen Knäuel benachbarter Blattachseln samt herausragenden Staubbeuteln, jede als ein Körper von 10,5 bis 13 mm gezeichnet (druckbar sind 10 mm), in lockeren Zügen über die Haut verteilt; die 2 mm grossen Winterknospen und alles ab 1:100 liegt unter der druckbaren Grösse (20 mm und mehr): dort zeigt die Farbe der Kugel die Phase." }, "leaf-face"),
  part("shoots", { en: "Soft light-green new shoots", de: "Weiche hellgrüne Neutriebe" }, "base", 0.7, {
    50: shoots(50, flush(50, 280, 0.04), { ...soft, prefix: "shoot" }, [0.025, 0.085], 0.017),
    100: shoots(100, flush(100, 190, 0.055), { ...soft, prefix: "shoot" }, [0.045, 0.095], 0.026),
    200: shoots(200, flush(200, 64, 0.1), { ...soft, prefix: "shoot" }, [0.07, 0.11], 0.042),
  }, { en: "1:50: 280 shoots of 2.5 to 8.5 cm by 1.7 cm, most short and a few long whips, leaning to the light, none on the underside; 1:100: 190 shoot tufts of 4.5 to 9.5 cm by 2.6 cm; 1:200: 64 tufts of 7 to 11 cm by 4.2 cm that still roughen the outline; 1:500: below the 100 mm feature, the ball lightens instead.", de: "1:50: 280 Triebe von 2,5 bis 8,5 cm auf 1,7 cm, die meisten kurz, wenige lange Ruten, zum Licht geneigt, keine an der Unterseite; 1:100: 190 Triebbüschel von 4,5 bis 9,5 cm auf 2,6 cm; 1:200: 64 Büschel von 7 bis 11 cm auf 4,2 cm, die den Umriss noch aufrauen; 1:500: unter den druckbaren 100 mm, stattdessen hellt die Kugel auf." }, "leaf-face"),
  part("capsules", { en: "Three-horned seed capsules", de: "Dreihörnige Fruchtkapseln" }, "centre", 0.04, {
    50: knots(scatter(plant, skins[50], { seed: "capsule", count: 70, apartM: 0.04, weight: (p, n) => (n[1] < -0.5 ? 0 : 0.3 + 0.7 * mottle(p, 0.2, "flower")) }), { ...seed, prefix: "capsule" }, 0.0105, 1, 0.35),
  }, { en: "1:50: 70 capsules of 8 mm (drawn 10.5 to 13 mm) half hidden in the skin where the flower drifts were; the horns of 2 mm and the capsules at 1:100 and coarser are below the printable feature.", de: "1:50: 70 Kapseln von 8 mm (gezeichnet 10,5 bis 13 mm), halb in der Haut verborgen, wo die Blütenzüge standen; die 2 mm langen Hörner und die Kapseln ab 1:100 liegen unter der druckbaren Grösse." }, "leaf-face"),
  part("snow-cap", { en: "Snow cap on the ball", de: "Schneehaube auf der Kugel" }, "centre", 6, {
    50: snowOn(plant, 50, { ...white, prefix: "snow", depthM: 0.05, patchM: 0.17, perM2: 34, maxSlopeDeg: 58, least: 12, most: 400 }),
    100: snowOn(plant, 100, { ...white, prefix: "snow", depthM: 0.05, patchM: 0.2, perM2: 26, maxSlopeDeg: 58, least: 10, most: 400 }),
    200: snowOn(plant, 200, { ...white, prefix: "snow", depthM: 0.06, patchM: 0.26, perM2: 16, maxSlopeDeg: 56, least: 8, most: 400 }),
    500: snowOn(plant, 500, { ...white, prefix: "snow", depthM: 0.1, patchM: 0.4, perM2: 8, maxSlopeDeg: 50, least: 4, most: 400 }),
  }, { en: "Overlapping drifts of 17 cm (20, 26, 40 cm at the coarser scales), 5 to 10 cm deep, lying in the skin wherever it faces the sky within 58 degrees: together a lumpy cap with a ragged edge at the shoulder, as the dense skin carries snow.", de: "Überlappende Wehen von 17 cm (20, 26, 40 cm in den gröberen Massstäben), 5 bis 10 cm hoch, die in der Haut liegen, wo sie bis 58 Grad zum Himmel weist: zusammen eine bucklige Haube mit ausgefranstem Rand an der Schulter, wie die dichte Haut den Schnee trägt." }),
];

const wood = look(1);
const season: Season = {
  asset: "boxwood-ball",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts set on the true clipped surface of the ball and tuned by eye against descriptions of Buxus sempervirens through the year (winter bronzing, axillary flower knots, spring flush, capsules); sources in the habitat file.", de: "Teile auf der wahren Schnittfläche der Kugel gesetzt und nach Augenmass an Beschreibungen von Buxus sempervirens im Jahreslauf abgestimmt (Winterbronze, achselständige Blütenknäuel, Frühjahrsaustrieb, Kapseln); Quellen in der Habitatdatei." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("box-leaf-winter", { en: "Olive winter leaves", de: "Olivfarbenes Winterlaub" }, "#5b6131"),
    tint("box-leaf-bronze", { en: "Olive leaves bronzed by frost and winter sun", de: "Von Frost und Wintersonne bronziertes olivfarbenes Laub" }, "#77703a"),
    tint("box-leaf-flush", { en: "Ball under the spring flush", de: "Kugel im Frühjahrsaustrieb" }, "#5f8537"),
    tint("box-shoot", { en: "Soft, very light green shoots", de: "Weiche, sehr hellgrüne Triebe" }, "#9dbb58"),
    tint("box-leaf-clipped", { en: "Freshly clipped skin with cut leaves", de: "Frisch geschnittene Haut mit angeschnittenen Blättern" }, "#55733a"),
    tint("box-flower", { en: "Yellow-green flower knots with yellow anthers", de: "Gelbgrüne Blütenknäuel mit gelben Staubbeuteln" }, "#d6d873"),
    tint("box-flower-spent", { en: "Spent flower knots", de: "Verblühte Blütenknäuel" }, "#8f9a4e"),
    tint("box-capsule", { en: "Green capsules", de: "Grüne Kapseln" }, "#8a9c55"),
    tint("box-capsule-ripe", { en: "Brown ripe capsules", de: "Braune reife Kapseln" }, "#7c5c3a"),
    tint("box-leaf-dry", { en: "Dull, yellowing leaves in drought", de: "Stumpfes, vergilbendes Laub bei Trockenheit" }, "#7e8346"),
    tint("box-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "box-bark": "#a39878", "box-leaf": "#3d5c2b", "box-wood": "#dcc88f", "bark-mulch": "#5c4433" },
  tissues: [
    { id: "foliage", title: { en: "Clipped leaf skin", de: "Geschnittene Laubhaut" }, materials: ["box-leaf"], regions: ["leaf-face", "leaf-core"], strokes: ["leaf-marks", "shade-line", "ball"], pivot: "centre" },
    { id: "wood", title: { en: "Stems and root flare", de: "Stämmchen und Wurzelanlauf" }, materials: ["box-bark"], regions: ["stem-bark"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { foliage: look(1, 1, ["box-leaf", "box-leaf-winter", "box-leaf-bronze"]), wood }, { capsules: look(0) }, { en: "The ball turns olive, and bronze to orange where frost and winter sun reach it: on top and on the sunny side.", de: "Die Kugel wird oliv und dort, wo Frost und Wintersonne hinkommen, bronze bis orange: oben und auf der Sonnenseite." }),
    stage(plant, "flowering", { foliage: look(1, 1, ["box-leaf-bronze", "box-leaf-winter", "box-leaf"]), wood }, { "flower-knots": look([0.25, 1]) }, { en: "The leaves green again; drifts of small yellow-green flower knots dust the skin.", de: "Das Laub ergrünt wieder; Züge kleiner gelbgrüner Blütenknäuel überstäuben die Haut." }),
    stage(plant, "new-shoots", { foliage: look(1, 1, ["box-leaf", "box-leaf-flush"]), wood }, { "flower-knots": look([1, 0], 1, ["box-flower", "box-flower-spent"]), shoots: look([0.2, 1], [0.3, 1]), capsules: look([0, 0.7], [0.5, 1]) }, { en: "Soft light shoots push out all over and blur the clipped outline; the flowers are over.", de: "Weiche helle Triebe schieben überall heraus und verwischen den Schnittumriss; die Blüte ist vorbei." }),
    stage(plant, "capsules", { foliage: look(1, 1, ["box-leaf-clipped", "box-leaf"]), wood }, { capsules: look(0.7, 1, ["box-capsule", "box-capsule-ripe"]) }, { en: "Clipped back to the crisp ball; the capsules that escaped the shears turn brown.", de: "Auf die scharfe Kugel zurückgeschnitten; die Kapseln, die der Schere entgingen, werden braun." }),
    stage(plant, "full-foliage", { foliage: look(1), wood }, { capsules: look([0.7, 0], 1, "box-capsule-ripe") }, { en: "The authored ball: a closed skin of glossy dark green; the last capsules split and drop.", de: "Die gezeichnete Kugel: eine geschlossene Haut in glänzendem Dunkelgrün; die letzten Kapseln springen auf und fallen." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow-cap"], notes: { en: "Snow sits as a cap on the dense skin.", de: "Schnee liegt als Haube auf der dichten Haut." } },
    drought: { tissues: { foliage: { share: 1, size: 1, material: "box-leaf-dry" } }, parts: [], notes: { en: "The leaves dull and yellow.", de: "Das Laub wird stumpf und gelblich." } },
    frost: { tissues: { foliage: { share: 1, size: 1, material: "box-leaf-winter" } }, parts: [], notes: { en: "Hard frost turns the leaves olive.", de: "Starker Frost färbt das Laub oliv." } },
  },
  swatches: {
    goofy: { "box-leaf-winter": "grass", "box-leaf-bronze": "sunflower", "box-leaf-flush": "grass", "box-shoot": "sunflower", "box-leaf-clipped": "grass", "box-flower": "sunflower", "box-flower-spent": "cream", "box-capsule": "cream", "box-capsule-ripe": "shade", "box-leaf-dry": "sunflower", "box-snow": "cream" },
    aquarell: { "box-leaf-winter": "sap-green", "box-leaf-bronze": "burnt-sienna-pale", "box-leaf-flush": "sap-green-pale", "box-shoot": "yellow-ochre-pale", "box-leaf-clipped": "sap-green", "box-flower": "yellow-ochre-pale", "box-flower-spent": "yellow-ochre", "box-capsule": "sap-green-pale", "box-capsule-ripe": "burnt-sienna", "box-leaf-dry": "yellow-ochre", "box-snow": "paper" },
    manga: { "box-leaf-winter": "tone-dark", "box-leaf-bronze": "tone-light", "box-leaf-flush": "tone-light", "box-shoot": "white", "box-leaf-clipped": "tone-light", "box-flower": "white", "box-flower-spent": "tone-light", "box-capsule": "white", "box-capsule-ripe": "black", "box-leaf-dry": "tone-light", "box-snow": "white" },
    futuristic: { "box-leaf-winter": "visor", "box-leaf-bronze": "magenta", "box-leaf-flush": "holo", "box-shoot": "cyan", "box-leaf-clipped": "holo", "box-flower": "glow", "box-flower-spent": "hull-lift", "box-capsule": "cyan", "box-capsule-ripe": "magenta", "box-leaf-dry": "hull-lift", "box-snow": "glow" },
    retro: { "box-leaf-winter": "teal", "box-leaf-bronze": "burnt-orange-flat", "box-leaf-flush": "teal-flat", "box-shoot": "mustard-flat", "box-leaf-clipped": "teal-flat", "box-flower": "mustard", "box-flower-spent": "mustard", "box-capsule": "mustard-flat", "box-capsule-ripe": "brown-black", "box-leaf-dry": "mustard", "box-snow": "cream" },
  },
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
