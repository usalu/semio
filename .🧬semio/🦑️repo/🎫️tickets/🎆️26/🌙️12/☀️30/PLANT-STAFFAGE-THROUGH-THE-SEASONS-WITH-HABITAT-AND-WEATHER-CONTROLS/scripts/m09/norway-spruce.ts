/** 🎄️ The seasons of the Norway spruce (Picea abies): `node norway-spruce.ts [out.json]` writes `🗂️catalog/🌳️vegetation/norway-spruce/🍂️season/🔣️.json`.
 *
 * Evergreen: the needle tiers stay; the year shows in the May shoots at every twig end, the pollen cones, the upright crimson conelets of the top that turn over into hanging cones, and the old cones of last year.
 *
 * @see ./lib.ts — surfaces, snow, swatches
 * @see ../kit/🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, census, cross, DOWN, look, mul, outward, part, readPlant, rnd, SCALES, stage, stepped, sway, take, tint, unit, UP, writeSeason, type Dress, type Scale, type Site } from "../kit/🟦️.ts";
import { aimed, hulls, spots, swatches, type Spot } from "./lib.ts";

const plant = readPlant("norway-spruce");
const H = plant.asset.dimensions.heightM;
const needles = (scale: Scale) => hulls(plant, scale, (s) => s.material.startsWith("spruce-needles"));
const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: readonly number[]): [number, number, number] => [q4(p[0]!), q4(p[1]!), q4(p[2]!)];

/** 🌱️ The twig ends of a stretch of crown surface as `copies` flat fans of May shoots side by side: each fan lies on the surface and points out and down the tier, half sunk, so that it grows out of the needles when it is sized about its centre. */
function tufts(sites: readonly Spot[], dress: Dress, lengthM: number, widthM: number, copies: number): VolumeSolid[] {
  return sites.map((site, i) => {
    const across = unit(cross(site.normal, UP));
    const d = unit(add(cross(across, site.normal), mul(DOWN, 0.15 * rnd(`${site.key}/sag`))));
    const length = lengthM * (0.75 + 0.5 * rnd(`${site.key}/len`));
    const first = add(add(site.p, mul(site.normal, -0.015)), mul(across, (-widthM * 2.2 * (copies - 1)) / 2));
    return { ...blob(plant, site.bone, first, d, site.normal, [length / 2, widthM * 0.4, widthM / 2], dress, i + 1), ...(copies > 1 ? { repeat: stepped(plant.frames[site.bone]!, copies, first, across, 0, widthM * 2.2) } : {}) };
  });
}

const outer = (s: Spot): boolean => s.normal[1] > -0.5 && Math.hypot(s.p[0], s.p[2]) > 0.35;
const shootSites = (scale: Scale, count: number): Spot[] => take(spots(plant, needles(scale), { seed: "may", perM2: 1.2, least: 1 }).filter(outer), count, "chance", { seed: "may" }) as Spot[];
const pollenSites = (scale: Scale, perM2: number) => spots(plant, needles(scale), { seed: "pollen", perM2 }).filter((s) => outer(s) && s.p[1] > 0.2 * H && s.p[1] < 0.85 * H && s.rim > 0.45);
const coneSites = (scale: Scale, count: number): Spot[] => take(spots(plant, needles(scale), { seed: "cone", perM2: 6 }).filter((s) => s.p[1] > 0.6 * H && s.rim > 0.8 && s.normal[1] < 0.25 && s.height < 0.45), count, "chance", { seed: "cones" }) as Spot[];
const standing = (sites: readonly Spot[]): Site[] => sites.map((s) => aimed({ ...s, p: add(s.p, mul(UP, 0.03)) }, unit(add(mul(UP, 0.85), mul(outward(plant, s.p), 0.5)))));

const fresh = { material: "spruce-shoot", tone: 0.72 };
const pollen = { material: "spruce-pollen-cone", tone: 0.5 };
const crimson = { material: "spruce-conelet", tone: 0.4 };
const cone = { material: "spruce-cone", tone: 0.45 };
const old = { material: "spruce-cone-old", tone: 0.4 };
const white = { material: "spruce-snow", tone: 0.96 };

/** 🌰️ Hanging cones in clusters of three side by side at the rim of a tier. */
const cones = (scale: Scale, count: number, dress: Dress, sizeM = 0.16, widthM = 0.045): VolumeSolid[] => coneSites(scale, count).map((s, i) => {
  const across = unit(cross(s.normal, UP));
  return { ...blob(plant, s.bone, add(add(s.p, mul(DOWN, sizeM * 0.42)), mul(s.normal, widthM * 0.3)), DOWN, s.normal, [sizeM / 2, widthM / 2, widthM / 2], dress, i + 1), repeat: stepped(plant.frames[s.bone]!, 3, s.p, across, 0, widthM * 1.7) };
});
/** ❄️ Snow lying on the upper side of the tiers: flat drifts on the surface, which close to a blanket with dark gaps. */
const drifts = (scale: Scale, count: number, sizeM: number, depthM: number): VolumeSolid[] => (take(spots(plant, needles(scale), { seed: "snow", perM2: 1.2, least: 1 }).filter((s) => s.normal[1] > 0.3), count, "chance", { seed: "snow" }) as Spot[]).map((s, i) => {
  const across = unit(cross(s.normal, UP));
  const size = sizeM * (0.7 + 0.6 * rnd(`${s.key}/size`));
  return blob(plant, s.bone, add(s.p, mul(s.normal, depthM * 0.35)), cross(across, s.normal), s.normal, [size * 0.5, depthM, size * 0.6], { ...white, prefix: "snow" }, i + 1);
});
const conelets = (scale: Scale, count: number, lengthM: number, widthM: number): VolumeSolid[] => standing(coneSites(scale, count)).map((s, i) => blob(plant, s.bone, add(s.p, mul(s.out, lengthM * 0.4)), s.out, outward(plant, s.p), [lengthM / 2, widthM / 2, widthM / 2], { ...crimson, prefix: "conelet" }, i + 1));
const pollenCones = (scale: Scale, perM2: number, lengthM: number, widthM: number): VolumeSolid[] => pollenSites(scale, perM2).map((s, i) => {
  const d = unit(add(mul(outward(plant, s.p), 0.6), add(mul(s.normal, 0.5), mul(UP, 0.4 * sway(`${s.key}/up`)))));
  return blob(plant, s.bone, add(s.p, mul(d, lengthM * 0.3)), d, UP, [lengthM / 2, widthM / 2, widthM / 2], { ...pollen, prefix: "pollen" }, i + 1);
});
const parts = [
  part("may-shoots", { en: "May shoots at the twig ends", de: "Maitriebe an den Zweigenden" }, "centre", 40, {
    50: tufts(shootSites(50, 420), { ...fresh, prefix: "shoot" }, 0.5, 0.2, 1),
    100: tufts(shootSites(100, 260), { ...fresh, prefix: "shoot" }, 0.56, 0.24, 1),
    200: tufts(shootSites(200, 0.14), { ...fresh, prefix: "shoot" }, 0.34, 0.16, 2),
  }, { en: "1:50: the three to five soft shoots of 2 to 8 cm at a twig end gathered over a stretch of bough are one flat light green fan of 50 by 20 cm on the needle surface, 420 on the tree; 1:100: 260 fans of 56 by 24 cm; 1:200: pairs of 34 by 16 cm; 1:500: below the printable feature, the lighter needle colour of the stage alone carries the flush.", de: "1:50: die drei bis fünf weichen Triebe von 2 bis 8 cm an den Zweigenden eines Astabschnitts sind zusammen ein flacher hellgrüner Fächer von 50 auf 20 cm auf der Nadeloberfläche, 420 am Baum; 1:100: 260 Fächer von 56 auf 24 cm; 1:200: Paare von 34 auf 16 cm; 1:500: unter der druckbaren Grösse, allein die hellere Nadelfarbe der Phase trägt den Austrieb." }, "needles-sun"),
  part("pollen-cones", { en: "Pollen cones among the needles", de: "Pollenzapfen zwischen den Nadeln" }, "centre", 3, {
    50: pollenCones(50, 0.33, 0.05, 0.03),
  }, { en: "1:50: the pollen cones of 15 to 30 mm of a twig end as one ovoid of 50 by 30 mm on last year's shoots of the middle crown; 1:100 and coarser: below the printable feature.", de: "1:50: die Pollenzapfen von 15 bis 30 mm eines Zweigendes als ein Eikörper von 50 auf 30 mm an den Vorjahrestrieben der mittleren Krone; 1:100 und gröber: unter der druckbaren Grösse." }, "needles-sun"),
  part("conelets", { en: "Upright female conelets of the top", de: "Aufrechte weibliche Zäpfchen im Wipfel" }, "centre", 1.5, {
    50: conelets(50, 70, 0.05, 0.02),
    100: conelets(100, 36, 0.05, 0.021),
  }, { en: "1:50: 70 upright conelets of 50 by 20 mm at the branch ends of the upper two fifths of the crown; 1:100: 36 of 50 by 21 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: 70 aufrechte Zäpfchen von 50 auf 20 mm an den Astenden der oberen zwei Fünftel der Krone; 1:100: 36 von 50 auf 21 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "needles-sun"),
  part("cones", { en: "Hanging cones of the year", de: "Hängende Zapfen des Jahres" }, "base", 9, {
    50: cones(50, 70, { ...cone, prefix: "cone" }),
    100: cones(100, 36, { ...cone, prefix: "cone" }),
    200: cones(200, 24, { ...cone, prefix: "cone" }, 0.18, 0.055),
  }, { en: "1:50: 70 clusters of three cones of 16 by 4.5 cm side by side (one stepped solid), hanging from the branch ends where the conelets stood; 1:100: 36 clusters; 1:200: 24 clusters of cones of 18 by 5.5 cm; 1:500: narrower than the printable 75 mm.", de: "1:50: 70 Gruppen aus drei Zapfen von 16 auf 4,5 cm nebeneinander (ein gestufter Körper), die an den Astenden hängen, wo die Zäpfchen standen; 1:100: 36 Gruppen; 1:200: 24 Gruppen mit Zapfen von 18 auf 5,5 cm; 1:500: schmaler als die druckbaren 75 mm." }, "needles-sun"),
  part("old-cones", { en: "Empty cones of last year", de: "Leere Zapfen des Vorjahres" }, "base", 5, {
    50: cones(50, 70, { ...old, prefix: "old-cone" }, 0.168, 0.048),
    100: cones(100, 36, { ...old, prefix: "old-cone" }, 0.168, 0.048),
    200: cones(200, 24, { ...old, prefix: "old-cone" }, 0.188, 0.058),
  }, { en: "The cones of the year once the next crop starts: the same places, a few millimetres larger, so that the change of a stage shows nothing; they drop through early summer and uncover the young cones that grow in their place.", de: "Die Zapfen des Jahres, sobald der nächste Behang beginnt: gleiche Orte, wenige Millimeter grösser, damit der Phasenwechsel nichts zeigt; sie fallen im Frühsommer und geben die jungen Zapfen frei, die an ihrer Stelle wachsen." }, "needles-sun"),
  part("snow", { en: "Snow on the tiers", de: "Schnee auf den Etagen" }, "centre", 420, {
    50: drifts(50, 420, 1, 0.07),
    100: drifts(100, 260, 1.2, 0.08),
    200: drifts(200, 160, 1.5, 0.1),
    500: drifts(500, 90, 1.9, 0.16),
  }, { en: "Flat drifts on the upward faces of the tiers, which close to a blanket and leave the hanging rims and the gaps between the tiers dark: 420 at 1:50 about 1 m across and 14 cm deep; 260 of 1.2 m at 1:100; 160 of 1.5 m at 1:200; 90 of 1.9 m at 1:500.", de: "Flache Wehen auf den nach oben gewandten Flächen der Etagen, die sich zu einer Decke schliessen und die hängenden Säume und die Lücken zwischen den Etagen dunkel lassen: 420 bei 1:50, etwa 1 m breit und 14 cm tief; 260 von 1,2 m bei 1:100; 160 von 1,5 m bei 1:200; 90 von 1,9 m bei 1:500." }),
];

const season: Season = {
  asset: "norway-spruce",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Organs placed on the true surfaces of the needle tiers and tuned by eye against the descriptions of Picea abies in the habitat calendar (German Wikipedia: Gemeine Fichte; baumkunde.de).", de: "Organe auf den wahren Oberflächen der Nadeletagen platziert und nach Augenmass an den Beschreibungen von Picea abies im Standortkalender abgestimmt (deutsche Wikipedia: Gemeine Fichte; baumkunde.de)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("spruce-needles-winter", { en: "Dull dark winter needles", de: "Stumpfe, dunkle Winternadeln" }, "#35503a"),
    tint("spruce-needles-may", { en: "Needles lightened by the May flush", de: "Vom Maitrieb aufgehellte Benadelung" }, "#4e6d3d"),
    tint("spruce-needles-old", { en: "Inner needles with yellow-brown old ones", de: "Innere Nadeln mit gelbbraunen alten" }, "#39492f"),
    tint("spruce-needles-may-shade", { en: "Shade needles lightened by the May flush", de: "Vom Maitrieb aufgehellte Schattennadeln" }, "#3d5a38"),
    tint("spruce-needles-dry", { en: "Needles reddening in drought", de: "Bei Trockenheit rötende Nadeln" }, "#766a46"),
    tint("spruce-shoot", { en: "Soft light green May shoot", de: "Weicher hellgrüner Maitrieb" }, "#96b858"),
    tint("spruce-pollen-cone", { en: "Red pollen cone", de: "Roter Pollenzapfen" }, "#b0553f"),
    tint("spruce-pollen-ripe", { en: "Yellow shedding pollen cone", de: "Gelber stäubender Pollenzapfen" }, "#cba84e"),
    tint("spruce-conelet", { en: "Crimson female conelet", de: "Purpurrotes weibliches Zäpfchen" }, "#a3344b"),
    tint("spruce-cone-young", { en: "Green to purplish young cone", de: "Grüner bis violetter junger Zapfen" }, "#75724f"),
    tint("spruce-cone", { en: "Cinnamon brown ripe cone", de: "Zimtbrauner reifer Zapfen" }, "#98663f"),
    tint("spruce-cone-old", { en: "Grey-brown empty cone", de: "Graubrauner leerer Zapfen" }, "#84705a"),
    tint("spruce-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "spruce-bark": "#74604f", "spruce-bark-young": "#7f6853", "spruce-wood": "#d8c59b", "spruce-needles-sun": "#3c5a36", "spruce-needles-shade": "#2b4330" },
  tissues: [
    { id: "sun-needles", title: { en: "Sun needles", de: "Sonnennadeln" }, materials: ["spruce-needles-sun"], pivot: "centre" },
    { id: "shade-needles", title: { en: "Shade needles", de: "Schattennadeln" }, materials: ["spruce-needles-shade"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { "sun-needles": look(1, 1, ["spruce-needles-sun", "spruce-needles-winter"]), "shade-needles": look(1, 1, ["spruce-needles-old", "spruce-needles-shade"]) }, { cones: look(1, 1, ["spruce-cone", "spruce-cone-old"]) }, { en: "Dark, dull needles; the brown cones hang in the top, open and fade to grey-brown.", de: "Dunkle, stumpfe Nadeln; die braunen Zapfen hängen im Wipfel, öffnen sich und verblassen zu Graubraun." }),
    stage(plant, "flowering", { "sun-needles": look(1, 1, ["spruce-needles-winter", "spruce-needles-sun"]), "shade-needles": look(1) }, { cones: look(1, 1, "spruce-cone-old"), "pollen-cones": look([0.3, 1], 1, ["spruce-pollen-cone", "spruce-pollen-ripe"]), conelets: look([0.3, 1], 1) }, { en: "Red pollen cones turn yellow and shed; crimson conelets stand upright at the branch ends of the top above last year's cones.", de: "Rote Pollenzapfen werden gelb und stäuben; purpurrote Zäpfchen stehen aufrecht an den Astenden des Wipfels über den Zapfen des Vorjahres." }),
    stage(plant, "new-shoots", { "sun-needles": look(1, 1, ["spruce-needles-sun", "spruce-needles-may"]), "shade-needles": look(1, 1, ["spruce-needles-shade", "spruce-needles-may-shade"]) }, { "old-cones": look([1, 0.6]), cones: look([0.1, 1], 1, "spruce-cone-young"), "pollen-cones": look([1, 0], 1, "spruce-pollen-ripe"), conelets: look([1, 0], 1, ["spruce-conelet", "spruce-cone-young"]), "may-shoots": look([0.3, 1, 1], [0.45, 0.8, 1]) }, { en: "Light green shoots break at every twig end and lengthen; the conelets turn over and grow as young cones behind the last old ones.", de: "An jedem Zweigende brechen hellgrüne Triebe auf und strecken sich; die Zäpfchen kippen und wachsen als junge Zapfen hinter den letzten alten." }),
    stage(plant, "full-foliage", { "sun-needles": look(1, 1, ["spruce-needles-may", "spruce-needles-sun"]), "shade-needles": look(1, 1, ["spruce-needles-may-shade", "spruce-needles-shade"]) }, { "old-cones": look([0.6, 0]), cones: look(1, 1, "spruce-cone-young"), "may-shoots": look([1, 1, 0.5, 0], 1, ["spruce-shoot", "spruce-needles-may"]) }, { en: "The shoots harden to the dark green of the tiers; the young cones hang green to purplish and reach their length as the old ones drop.", de: "Die Triebe härten zum Dunkelgrün der Etagen aus; die jungen Zapfen hängen grün bis violett und erreichen ihre Länge, während die alten fallen." }),
    stage(plant, "cones-ripe", { "sun-needles": look(1), "shade-needles": look(1, 1, ["spruce-needles-shade", "spruce-needles-old"]) }, { cones: look(1, 1, ["spruce-cone-young", "spruce-cone"]) }, { en: "The cones turn cinnamon brown; the oldest inner needles yellow.", de: "Die Zapfen werden zimtbraun; die ältesten inneren Nadeln vergilben." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow blankets the upper side of every tier; the hanging rims stay dark.", de: "Schnee deckt die Oberseite jeder Etage; die hängenden Säume bleiben dunkel." } },
    drought: { tissues: { "sun-needles": { share: 1, size: 0.97, material: "spruce-needles-dry" }, "shade-needles": { share: 1, size: 0.94, material: "spruce-needles-dry" } }, parts: [], notes: { en: "Needles redden and are shed from the inside; outer sprays die back.", de: "Die Nadeln röten sich und fallen von innen her; äussere Zweige sterben ab." } },
  },
  swatches: swatches({ "spruce-bark": "dark", "spruce-bark-young": "brown", "spruce-wood": "yellow", "spruce-needles-sun": "green", "spruce-needles-shade": "green", "spruce-needles-winter": "green", "spruce-needles-may": "green", "spruce-needles-may-shade": "green", "spruce-needles-old": "green", "spruce-needles-dry": "brown", "spruce-shoot": "fresh", "spruce-pollen-cone": "red", "spruce-pollen-ripe": "yellow", "spruce-conelet": "red", "spruce-cone-young": "green", "spruce-cone": "brown", "spruce-cone-old": "dark", "spruce-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
