/** 🌿️ The seasons of the rosemary (Salvia rosmarinus): `node rosemary-bush.ts [out.json]` writes `🗂️catalog/🌳️vegetation/rosemary-bush/🍂️season/🔣️.json`.
 *
 * Dark and flowerless in winter with a few grey buds, pale blue whorls along the upper shoots in spring, soft light green shoots after the flower, brown calyces where the flowers were, grey-green and a little thinner in the summer drought, and a sparse second flower in autumn.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../../report-m12.md — sources and decisions
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blob, census, look, mix, mul, part, readPlant, rnd, SCALES, snow, stage, sway, tint, unit, UP, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { hanging, inOrder, skin, swatchTable, type Spot } from "./common.ts";

const plant = readPlant("rosemary-bush", { wood: ["rosemary-bark"], foliage: ["rosemary-leaf"] });
const SHOOTS = ["c", "1", "2", "3", "4", "5", "6", "7", "8"];

/** 📍️ Places on the leafy columns of the nine shoots, `each` tried per shoot between the shares `from` and `to` of its height. */
function spots(scale: Scale, key: string, each: number, from: number, to: number, lift = 0): Spot[] {
  const level = plant.levels[scale];
  const lobes = level.masses.filter((m) => m.id.startsWith("lobe-"));
  return SHOOTS.flatMap((n) => {
    const own = lobes.filter((m) => m.id.startsWith(`lobe-${n}-`));
    const axis = level.wood.find((w) => w.id === `shoot-axis-${n}`);
    if (own.length === 0 || axis === undefined) return [];
    return skin(`${key}/${n}`, own, lobes.filter((m) => !own.includes(m)), axis.path[0]!, axis.path[axis.path.length - 1]!, each, { from, to, lift });
  });
}

/** 🔵️ Knots on the skin of the columns: flower whorls, calyces, old leaves. `proud` is how far the centre stands out of the skin in shares of the knot radius: calyces and old leaves sit a quarter in, flower whorls a third out, because the drawing leaves out a solid that is more than half hidden. */
const knots = (scale: Scale, at: readonly Spot[], radii: Vec, dress: Dress, proud = -0.25): VolumeSolid[] => at.map((s, i) => blob(plant, s.mass.bone, add(s.p, mul(s.out, radii[1] * proud)), unit(add(UP, [sway(`${s.key}/x`) * 0.5, 0, sway(`${s.key}/z`) * 0.5])), s.out, radii, dress, i + 1));

const hangingKnots = (scale: Scale, at: readonly Spot[], radii: Vec, dress: Dress): VolumeSolid[] => hanging(plant, scale, knots(scale, at, radii, dress, 0.35));

/** 🌱️ New shoots: spindles of `lengthM` that leave the columns upwards and outwards, a quarter of each in the foliage. */
const flush = (scale: Scale, at: readonly Spot[], lengthM: number, widthM: number): VolumeSolid[] => at.map((s, i) => {
  const d = unit(add(mix(s.out, UP, 0.5 + 0.2 * s.t), [sway(`${s.key}/x`) * 0.15, 0, sway(`${s.key}/z`) * 0.15]));
  const length = lengthM * (0.55 + 0.75 * rnd(`${s.key}/length`)) * (0.7 + 0.5 * s.t);
  return blob(plant, s.mass.bone, add(add(s.p, mul(d, length * 0.22)), mul(s.out, -0.018)), d, s.out, [length / 2, widthM / 2, widthM / 2], { material: "rosemary-leaf-young", tone: 0.72, prefix: "flush" }, i + 1);
});

const blue = { material: "rosemary-flower", tone: 0.82, prefix: "whorl" };
const brown = { material: "rosemary-calyx", tone: 0.4, prefix: "calyx" };
const yellow = { material: "rosemary-leaf-old", tone: 0.62, prefix: "old" };
const white = { material: "rosemary-snow", tone: 0.96, prefix: "snow" };
const kept = (scale: Scale, at: readonly Spot[], radii: Vec): Spot[] => { const made = knots(scale, at, radii, { material: "rosemary-flower", tone: 0.82, prefix: "try" }); const ok = new Set(hanging(plant, scale, made).map((s) => s.id)); return at.filter((_, i) => ok.has(made[i]!.id)); };
const whorlAt = { 50: kept(50, spots(50, "whorl", 44, 0.25, 1.02, 0.15), [0.0065, 0.0055, 0.0055]), 100: spots(100, "whorl", 22, 0.3, 1.02, 0.15), 200: spots(200, "whorl", 9, 0.35, 1, 0.15) };
const lobesOf = (scale: Scale) => plant.levels[scale].masses.filter((m) => !m.id.startsWith("tip-") && m.centre[1] + m.radii[1] * 0.5 > plant.crown.top * 0.62);

const parts = [
  part("whorls", { en: "Whorls of pale blue flowers along the upper shoots", de: "Quirle hellblauer Blüten entlang der oberen Triebe" }, "base", 0.15, {
    50: inOrder("whorl", hangingKnots(50, whorlAt[50], [0.017, 0.011, 0.011], blue)),
    100: inOrder("whorl", hangingKnots(100, whorlAt[100], [0.014, 0.011, 0.011], blue)),
    200: inOrder("whorl", hangingKnots(200, whorlAt[200], [0.024, 0.021, 0.021], blue)),
  }, { en: "1:50: a knot of two or three flowers, 34 by 22 mm, at every free place on the upper three quarters of the nine columns, beside the 35 clusters of the plant; 1:100: fewer knots of 28 by 22 mm; 1:200: a few knots raised to the printable 42 mm; 1:500: flowers of 1 cm lie below the printable 100 mm, the plant itself draws none.", de: "1:50: ein Knäuel aus zwei, drei Blüten, 34 auf 22 mm, an jeder freien Stelle der oberen drei Viertel der neun Säulen, neben den 35 Büscheln der Pflanze; 1:100: weniger Knäuel von 28 auf 22 mm; 1:200: einige Knäuel, auf die druckbaren 42 mm angehoben; 1:500: Blüten von 1 cm liegen unter den druckbaren 100 mm, auch die Pflanze zeichnet keine." }, "flower-clusters"),
  part("calyces", { en: "Dry brown calyces with nutlets", de: "Trockene braune Kelche mit Nüsschen" }, "base", 0.05, {
    50: inOrder("calyx", knots(50, [...whorlAt[50]].reverse(), [0.0065, 0.0055, 0.0055], brown)),
  }, { en: "1:50: a knot of calyces of 13 by 11 mm at every place a flower knot sat, appearing as that knot goes; 1:100 and coarser: calyces of 6 mm lie below the printable feature.", de: "1:50: ein Knäuel Kelche von 13 auf 11 mm an jeder Stelle eines Blütenknäuels, das erscheint, wenn jenes vergeht; 1:100 und gröber: Kelche von 6 mm liegen unter der druckbaren Grösse." }, "flower-clusters"),
  part("new-shoots", { en: "Soft light green new shoots", de: "Weiche hellgrüne Neutriebe" }, "base", 0.5, {
    50: hanging(plant, 50, flush(50, spots(50, "flush", 24, 0.3, 1.04, 0.35), 0.1, 0.03)),
    100: hanging(plant, 100, flush(100, spots(100, "flush", 10, 0.3, 1.04, 0.35), 0.13, 0.04)),
    200: hanging(plant, 200, flush(200, spots(200, "flush", 4, 0.4, 1.04, 0.35), 0.18, 0.06)),
  }, { en: "1:50: shoots of 4 to 12 cm, 3 cm across with their leaves, leaving the columns upwards, longer towards the top; 1:100: fewer, 4 cm across; 1:200: a few of 10 to 20 cm, 6 cm across; 1:500: the flush shows as the lighter green of the crown.", de: "1:50: Triebe von 4 bis 12 cm, mit ihren Blättern 3 cm breit, die die Säulen nach oben verlassen, zur Spitze hin länger; 1:100: weniger, 4 cm breit; 1:200: einige von 10 bis 20 cm, 6 cm breit; 1:500: der Austrieb zeigt sich als helleres Grün der Krone." }, "leaf-shoots"),
  part("old-leaves", { en: "Yellow-brown old leaves low in the bush", de: "Gelbbraune Altblätter unten im Strauch" }, "base", 0.03, {
    50: hanging(plant, 50, knots(50, spots(50, "old", 9, 0.0, 0.42), [0.013, 0.006, 0.006], yellow)),
    100: hanging(plant, 100, knots(100, spots(100, "old", 4, 0.0, 0.42), [0.018, 0.011, 0.011], yellow)),
  }, { en: "1:50: tufts of yellowed needles, 26 by 12 mm, on the lower two fifths of the columns; 1:100: fewer, 36 by 22 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: Büschel vergilbter Nadeln, 26 auf 12 mm, an den unteren zwei Fünfteln der Säulen; 1:100: weniger, 36 auf 22 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-shoots"),
  part("snow", { en: "Snow on the leafy columns", de: "Schnee auf den Laubsäulen" }, "base", 9, {
    50: snow(plant, 50, { ...white, on: [], masses: lobesOf(50), depthM: 0.03 }),
    100: snow(plant, 100, { ...white, on: [], masses: lobesOf(100), depthM: 0.035 }),
    200: snow(plant, 200, { ...white, on: [], masses: lobesOf(200), depthM: 0.045 }),
    500: snow(plant, 500, { ...white, on: [], masses: plant.levels[500].masses, depthM: 0.1 }),
  }, { en: "A cap on every lobe of the upper third of the columns, 3 cm proud at 1:50, 3.5 cm at 1:100, 4.5 cm at 1:200; 1:500: one cap on the crown, raised to the printable 100 mm.", de: "Eine Haube auf jedem Lappen des oberen Drittels der Säulen, 3 cm überstehend bei 1:50, 3,5 cm bei 1:100, 4,5 cm bei 1:200; 1:500: eine Haube auf der Krone, auf die druckbaren 100 mm angehoben." }),
];

type M = string | readonly [string, string];
const leafy = (material?: M, size: number | readonly [number, number] = 1) => ({ foliage: look(1, size, material), leaders: look(1, 1, material) });
const bloom = (share: number | readonly number[], size: number | readonly number[] = 1, material?: M) => ({ tissue: { flowers: look(share, size, material) }, part: { whorls: look(share, size, material) } });

const season: Season = {
  asset: "rosemary-bush",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Flower knots, calyces, new shoots and old leaves set on the skin of the authored leafy columns; sizes and colours after descriptions of Salvia rosmarinus (sources in the ticket report of modeller m12).", de: "Blütenknäuel, Kelche, Neutriebe und Altblätter auf die Oberfläche der gezeichneten Laubsäulen gesetzt; Masse und Farben nach Beschreibungen von Salvia rosmarinus (Quellen im Ticketbericht von Modellierer m12)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "An upright rosemary (Salvia rosmarinus): nine grey, shredding woody stems rise from a short root crown and carry dense columns of dark, needle-like leaves to 1.22 m; the crown is 0.85 m across, with the bare woody legs of an older plant visible below 0.2 m, and flowers pale blue in spring and again, sparsely, in autumn. The evergreen kitchen herb and hedge plant of Mediterranean gardens.", de: "Ein aufrechter Rosmarin (Salvia rosmarinus): neun graue, faserig abblätternde verholzte Triebe steigen aus einem kurzen Wurzelhals auf und tragen dichte Säulen dunkler, nadelartiger Blätter bis 1,22 m; die Krone ist 0,85 m breit, unter 0,2 m sind die kahlen verholzten Beine einer älteren Pflanze zu sehen, und sie blüht hellblau im Frühling und spärlich noch einmal im Herbst. Das immergrüne Küchenkraut und die Heckenpflanze mediterraner Gärten." },
  materials: [
    tint("rosemary-leaf-young", { en: "Soft light green new rosemary shoots", de: "Weiche hellgrüne Rosmarin-Neutriebe" }, "#93a86e", { solarAbsorptivity: 0.55 }),
    tint("rosemary-leaf-bloom", { en: "Rosemary foliage with the pale blue cast of full flower", de: "Rosmarinlaub mit dem blassblauen Schimmer der Vollblüte" }, "#566a55", { solarAbsorptivity: 0.62 }),
    tint("rosemary-leaf-flush", { en: "Rosemary foliage lightened by new growth", de: "Vom Austrieb aufgehelltes Rosmarinlaub" }, "#5d7350", { solarAbsorptivity: 0.64 }),
    tint("rosemary-leaf-summer", { en: "Grey-green rolled rosemary leaves of the dry summer", de: "Graugrüne, eingerollte Rosmarinblätter des trockenen Sommers" }, "#717b66", { solarAbsorptivity: 0.6 }),
    tint("rosemary-leaf-old", { en: "Yellow-brown old rosemary leaves", de: "Gelbbraune alte Rosmarinblätter" }, "#a48d52", { solarAbsorptivity: 0.55 }),
    tint("rosemary-leaf-frost", { en: "Shoot tips browned by frost", de: "Vom Frost gebräunte Triebspitzen" }, "#6e5d47", { solarAbsorptivity: 0.7 }),
    tint("rosemary-bud", { en: "Grey-blue flower buds", de: "Graublaue Blütenknospen" }, "#9aa3b6", { solarAbsorptivity: 0.55 }),
    tint("rosemary-calyx", { en: "Dry brown calyces", de: "Trockene braune Kelche" }, "#7d6750", { solarAbsorptivity: 0.65 }),
    tint("rosemary-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "rosemary-leaf": "#4d6247", "rosemary-flower": "#a7b3da", "rosemary-bark": "#8b847a", "rosemary-wood": "#a3a57f" },
  tissues: [
    { id: "foliage", title: { en: "Leafy columns", de: "Laubsäulen" }, materials: ["rosemary-leaf"], ids: ["lobe-", "crown"], strokes: ["needle-mark"], pivot: "base" },
    { id: "leaders", title: { en: "Leading shoot tips", de: "Leittriebspitzen" }, materials: ["rosemary-leaf"], ids: ["tip-"], pivot: "base" },
    { id: "flowers", title: { en: "Flower clusters", de: "Blütenbüschel" }, materials: ["rosemary-flower"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { ...leafy(), ...bloom([0.3, 0.2], [1, 0.7], ["rosemary-flower", "rosemary-bud"]).tissue }, { ...bloom([0.3, 0.2], [1, 0.7], ["rosemary-flower", "rosemary-bud"]).part, "new-shoots": look([0.05, 0]) }, { en: "Dark green; the last autumn flowers go and leave small grey buds in the axils.", de: "Dunkelgrün; die letzten Herbstblüten vergehen und hinterlassen kleine graue Knospen in den Achseln." }),
    stage(plant, "flowering", { ...leafy(["rosemary-leaf", "rosemary-leaf-bloom"]), ...bloom([0.2, 0.8, 1], [0.7, 1], ["rosemary-bud", "rosemary-flower"]).tissue }, bloom([0.2, 0.8, 1], [0.7, 1], ["rosemary-bud", "rosemary-flower"]).part, { en: "Whorl after whorl opens pale blue along the upper shoots until the columns are studded with flowers.", de: "Quirl um Quirl öffnet sich hellblau entlang der oberen Triebe, bis die Säulen von Blüten übersät sind." }),
    stage(plant, "new-shoots", { foliage: look(1, 1, ["rosemary-leaf-bloom", "rosemary-leaf-flush"]), leaders: look(1, 1, ["rosemary-leaf-bloom", "rosemary-leaf-young"]), ...bloom([1, 0.1]).tissue }, { ...bloom([1, 0.1]).part, calyces: look([0, 0.35]), "new-shoots": look([0, 1], [0.3, 1]) }, { en: "Soft light green shoots push out of the dark columns while the flowers drop and leave their calyces.", de: "Weiche hellgrüne Triebe schieben aus den dunklen Säulen, während die Blüten fallen und ihre Kelche zurücklassen." }),
    stage(plant, "nutlets", { foliage: look(1, 1, ["rosemary-leaf-flush", "rosemary-leaf"]), leaders: look(1, 1, ["rosemary-leaf-young", "rosemary-leaf"]), ...bloom([0.1, 0]).tissue }, { ...bloom([0.1, 0]).part, calyces: look([0.35, 0.4]), "new-shoots": look([1, 0.4], 1, ["rosemary-leaf-young", "rosemary-leaf"]) }, { en: "The new growth matures to dark green; brown calyces with nutlets sit on the older shoot sections.", de: "Der Neutrieb reift dunkelgrün aus; braune Kelche mit Nüsschen sitzen an den älteren Triebteilen." }),
    stage(plant, "summer-rest", { ...leafy(["rosemary-leaf", "rosemary-leaf-summer"]), flowers: look(0) }, { calyces: look([0.4, 0.15]), "new-shoots": look([0.4, 0.15], 1, ["rosemary-leaf", "rosemary-leaf-summer"]), "old-leaves": look([0, 1]) }, { en: "The leaves roll and turn grey-green, the columns look duller; old leaves yellow low in the bush.", de: "Die Blätter rollen sich ein und werden graugrün, die Säulen wirken stumpfer; unten im Strauch vergilben Altblätter." }),
    stage(plant, "autumn-flowering", { ...leafy(["rosemary-leaf-summer", "rosemary-leaf"]), ...bloom([0, 0.3]).tissue }, { ...bloom([0, 0.3]).part, calyces: look([0.15, 0]), "new-shoots": look([0.15, 0.05], 1, ["rosemary-leaf-summer", "rosemary-leaf"]), "old-leaves": look([1, 0]) }, { en: "Dark green again after the first rain; a sparse second flower, the old leaves are shed.", de: "Nach dem ersten Regen wieder dunkelgrün; eine spärliche zweite Blüte, die Altblätter fallen." }),
  ],
  weather: {
    snow: { tissues: { flowers: { share: 0.5, size: 1 } }, parts: ["snow"], notes: { en: "Wet snow caps every lobe of the columns and hides half of the flowers.", de: "Nassschnee liegt als Haube auf jedem Lappen der Säulen und verdeckt die Hälfte der Blüten." } },
    drought: { tissues: { foliage: { share: 1, size: 0.95, material: "rosemary-leaf-summer" }, leaders: { share: 1, size: 0.9, material: "rosemary-leaf-summer" }, flowers: { share: 0.4, size: 0.8, material: "rosemary-calyx" } }, parts: [], notes: { en: "The leaves roll tight and grey, flowers dry on the shoot.", de: "Die Blätter rollen sich eng und grau ein, Blüten vertrocknen am Trieb." } },
    frost: { tissues: { leaders: { share: 1, size: 0.9, material: "rosemary-leaf-frost" }, flowers: { share: 0.5, size: 0.8, material: "rosemary-leaf-frost" } }, parts: [], notes: { en: "Hard frost browns the leading shoot tips and the open flowers.", de: "Strenger Frost bräunt die Leittriebspitzen und die offenen Blüten." } },
  },
  swatches: swatchTable({
    "rosemary-leaf": ["sap-green", "visor", "grass", "black", "teal-flat"],
    "rosemary-flower": ["shadow-blue", "magenta", "sky", "white", "cream"],
    "rosemary-bark": ["neutral-tint", "hull", "shade", "black", "brown-black"],
    "rosemary-wood": ["yellow-ochre", "hull-lift", "shade", "black", "mustard-flat"],
    "rosemary-leaf-young": ["sap-green-pale", "holo", "grass", "white", "mustard-flat"],
    "rosemary-leaf-bloom": ["sap-green", "visor", "grass", "black", "teal-flat"],
    "rosemary-leaf-flush": ["sap-green", "visor", "grass", "black", "teal-flat"],
    "rosemary-leaf-summer": ["neutral-tint-pale", "visor", "grass", "tone-dark", "teal-flat"],
    "rosemary-leaf-old": ["yellow-ochre", "hull-lift", "sunflower", "tone-light", "mustard-flat"],
    "rosemary-leaf-frost": ["burnt-sienna", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "rosemary-bud": ["neutral-tint-pale", "hull-lift", "cream", "tone-light", "cream"],
    "rosemary-calyx": ["burnt-sienna", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "rosemary-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
