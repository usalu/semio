/** 🫒️ The seasons of the olive tree (Olea europaea): `node olive-tree.ts [out.json]` writes `🗂️catalog/🌳️vegetation/olive-tree/🍂️season/🔣️.json`.
 *
 * Evergreen and silver all year; pale shoots with opposite leaves at the outside of the crown in spring, cream panicles in the leaf axils, olives that swell green, turn mottled violet and ripen black, some on the ground, and a few yellow old leaves shed with the new growth.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../../report-m12.md — sources and decisions
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, look, part, readPlant, rnd, SCALES, snow, stage, tint, unit, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { egg, sub } from "../q1/base.ts";
import { flat, LANCE, on } from "../r1/dress.ts";
import { olives, shoots } from "../r1/olive.ts";
import { scatter, swatchTable } from "./common.ts";

const whole = readPlant("olive-tree", { wood: ["olive-bark", "olive-bark-young"], foliage: ["olive-leaf-sun", "olive-leaf-shade"] });
const plant = { ...whole, levels: Object.fromEntries(Object.entries(whole.levels).map(([s, level]) => [s, { ...level, masses: level.masses.filter((mass) => !mass.id.includes("shoot")) }])) as unknown as typeof whole.levels };
const main = (id: string): boolean => id.endsWith("-m") || id === "tp-cap" || id.startsWith("crown-");

const young = { material: "olive-leaf-young", tone: 0.74, prefix: "sprig" };
const old = { material: "olive-leaf-old", tone: 0.7, prefix: "old" };
const fallen = { material: "olive-fruit-ripe", tone: 0.15, prefix: "fallen" };
const white = { material: "olive-snow", tone: 0.96, prefix: "snow" };
/** 🌿️ Small shoots of `material` carried on by a share of the shoots of the crown: at `t` of their length, `long` and `wide` times their size. */
const carried = (scale: 50 | 100 | 200, dress: Dress & { readonly material: string }, share: number, t: number, long: number, wide: number, keep: (light: number) => boolean = () => true): VolumeSolid[] => shoots(scale).filter((s) => keep(s.light) && rnd(`${dress.prefix}/${s.key}`) < share).map((s, i) => flat(plant.frames, `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, s.bone, dress.material, dress.tone, on(s.piece, s.n, t, 0, 0), unit(sub(on(s.piece, s.n, t + 0.2, 0, 0), on(s.piece, s.n, t, 0, 0))), s.n, s.length * long, s.width * wide, LANCE, { thick: scale / 7000 }).solid);
/** 🌼️ Panicles: three small bodies of flowers on a share of the shoots. */
const panicles = (scale: 50 | 100 | 200, share: number, radii: Vec): VolumeSolid[] => shoots(scale).filter((s) => rnd(`panicle/${s.key}`) < share).flatMap((s, i) => [[0.28, 0.1], [0.44, -0.14], [0.6, 0.08]].slice(0, 2).map(([t, u], j) => egg(plant.frames, `panicle-${String(i + 1).padStart(3, "0")}-${j + 1}`, s.bone, "olive-flower", 0.9, on(s.piece, s.n, t!, u!, scale / 7000 + radii[1] * 0.1), radii, unit(add(s.along, [0, 0.8, 0])), s.n)));
const lobes = (s: Scale) => plant.levels[s].masses.filter((m) => main(m.id) && !m.id.startsWith("core"));
const limbs = (s: Scale, r: number) => plant.levels[s].wood.filter((w) => !w.id.startsWith("root") && w.id !== "knot" && Math.max(...w.radii) >= r);

const parts = [
  part("new-shoots", { en: "New shoots with pale opposite leaves", de: "Neutriebe mit hellen, gegenständigen Blättern" }, "base", 14, {
    50: carried(50, young, 0.42, 0.6, 0.5, 0.55, (light) => light > -0.3),
    100: carried(100, young, 0.55, 0.6, 0.5, 0.5, (light) => light > -0.3),
    200: carried(200, young, 0.6, 0.6, 0.5, 0.5, (light) => light > -0.3),
  },{ en: "The pale young end of every second shoot of the crown that is not in deep shade, one narrow blade that carries its tip on: 17 to 29 cm at 1:50, longer and fewer at 1:100 and 1:200; at 1:500 the paler colour of the crown.", de: "Das helle junge Ende jedes zweiten Triebs der Krone, der nicht im tiefen Schatten steht, eine schmale Klinge, die seine Spitze fortsetzt: 17 bis 29 cm bei 1:50, länger und weniger bei 1:100 und 1:200; bei 1:500 die hellere Farbe der Krone." }, "leaf-sun"),
  part("panicles", { en: "Panicles of small cream-white flowers", de: "Rispen kleiner cremeweisser Blüten" }, "base", 6, {
    50: panicles(50, 0.32, [0.06, 0.032, 0.032]),
    100: panicles(100, 0.65, [0.07, 0.04, 0.04]),
    200: panicles(200, 0.7, [0.12, 0.07, 0.07]),
  },{ en: "Two panicles of 12 by 6 cm on every third shoot at 1:50 (true 2 to 4 cm, raised so that the bloom shows); two of 14 cm at 1:100, two of 24 cm at 1:200; at 1:500 the paler colour of the crown.", de: "Zwei Rispen von 12 auf 6 cm an jedem dritten Trieb bei 1:50 (wahr 2 bis 4 cm, angehoben, damit die Blüte sichtbar ist); zwei von 14 cm bei 1:100, zwei von 24 cm bei 1:200; bei 1:500 die hellere Farbe der Krone." }, "leaf-sun"),
  part("olives", { en: "Olives on last year's wood", de: "Oliven am vorjährigen Holz" }, "base", 22, {
    50: olives(50, "season", 0.28, 2, [0.032, 0.023, 0.023], "olive", "olive-fruit").map((piece) => piece.solid),
    100: olives(100, "season", 0.4, 2, [0.05, 0.036, 0.036], "olive", "olive-fruit").map((piece) => piece.solid),
    200: olives(200, "season", 0.45, 2, [0.085, 0.062, 0.062], "olive", "olive-fruit").map((piece) => piece.solid),
  },{ en: "1:50: two olives on two shoots in seven, each drawn 64 by 46 mm for a small bunch of the true 23 by 16 mm, which would print as dots of 0.4 mm; 1:100: 10 by 7 cm; 1:200: 17 by 12 cm; 1:500: below the printable feature, as in the plant.", de: "1:50: zwei Oliven an zwei von sieben Trieben, jede 64 auf 46 mm gezeichnet für ein kleines Büschel der wahren 23 auf 16 mm, die als Punkte von 0,4 mm drucken würden; 1:100: 10 auf 7 cm; 1:200: 17 auf 12 cm; 1:500: unter der druckbaren Grösse, wie in der Pflanze." }, "fruit"),
  part("old-leaves", { en: "Yellowed old leaves", de: "Vergilbte Altblätter" }, "base", 1, {
    50: carried(50, old, 0.08, 0.15, 0.3, 0.45),
    100: carried(100, old, 0.09, 0.15, 0.3, 0.45),
  },{ en: "A yellow blade low on one shoot in twelve at 1:50 and 1:100; 1:200 and 1:500: left out.", de: "Eine gelbe Klinge unten an jedem zwölften Trieb bei 1:50 und 1:100; 1:200 und 1:500: weggelassen." }, "leaf-sun"),
  part("fallen-olives", { en: "Olives on the ground", de: "Oliven am Boden" }, "centre", 3, {
    50: scatter(plant, { ...fallen, rings: 16, lengthM: 0.023, widthM: 0.016, thicknessM: 0.016, footM: 0.5, reachM: 3.8, everyM: 0.9 }),
    100: scatter(plant, { ...fallen, rings: 9, lengthM: 0.03, widthM: 0.024, thicknessM: 0.022, footM: 0.5, reachM: 3.8, everyM: 1.1 }),
  }, { en: "1:50: 16 loose arcs of olives of 23 by 16 mm that run out from the root flare under the crown; 1:100: nine arcs, drawn 30 by 24 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: 16 lockere Bögen aus Oliven von 23 auf 16 mm, die vom Stammanlauf unter die Krone hinauslaufen; 1:100: neun Bögen, 30 auf 24 mm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("snow", { en: "Snow on the crown and the limbs", de: "Schnee auf Krone und Ästen" }, "centre", 220, {
    50: snow(plant, 50, { ...white, on: limbs(50, 0.03), masses: lobes(50), depthM: 0.12, minRadiusM: 0.03 }),
    100: snow(plant, 100, { ...white, on: limbs(100, 0.04), masses: lobes(100), depthM: 0.14, minRadiusM: 0.04 }),
    200: snow(plant, 200, { ...white, on: limbs(200, 0.06), masses: lobes(200), depthM: 0.18, minRadiusM: 0.06 }),
    500: snow(plant, 500, { ...white, on: [], masses: lobes(500), depthM: 0.12 }),
  }, { en: "1:50: a cap 12 cm proud on every main lobe of the crown and a ridge on limbs from 6 cm; 1:100: 14 cm, limbs from 8 cm; 1:200: 18 cm, limbs from 12 cm; 1:500: caps of 12 cm on the lobes alone.", de: "1:50: eine 12 cm überstehende Haube auf jedem Hauptlappen der Krone und ein Grat auf Ästen ab 6 cm; 1:100: 14 cm, Äste ab 8 cm; 1:200: 18 cm, Äste ab 12 cm; 1:500: nur Hauben von 12 cm auf den Lappen." }),
];

type M = string | readonly [string, string];
const crown = (sun?: M, shade?: M) => ({ "top-leaves": look(1, 1, sun), "sun-leaves": look(1, 1, sun), "shade-leaves": look(1, 1, shade) });

const season: Season = {
  asset: "olive-tree",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots, panicles, olives and old leaves set where rays from the main lobes leave the authored crown; sizes and colours after descriptions of Olea europaea (sources in the ticket report of modeller m12).", de: "Triebe, Rispen, Oliven und Altblätter dort gesetzt, wo Strahlen aus den Hauptlappen die gezeichnete Krone verlassen; Masse und Farben nach Beschreibungen von Olea europaea (Quellen im Ticketbericht von Modellierer m12)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  summary: { en: "An old, gnarled olive tree (Olea europaea) of 6.9 m with a massive, fissured stem of 0.70 m that forks at 1.4 m into heavy scaffold limbs, and a broad, silvery-green evergreen crown 8.2 m across.", de: "Ein alter, knorriger Ölbaum (Olea europaea) von 6,9 m mit einem mächtigen, rissigen Stamm von 0,70 m, der sich in 1,4 m in schwere Leitäste gabelt, und einer breiten, silbergrünen immergrünen Krone von 8,2 m Durchmesser." },
  materials: [
    tint("olive-leaf-young", { en: "Pale grey-green young olive leaves", de: "Hell graugrüne junge Olivenblätter" }, "#a9b494", { solarAbsorptivity: 0.38 }),
    tint("olive-leaf-flush", { en: "Olive crown lightened by new growth", de: "Vom Austrieb aufgehellte Olivenkrone" }, "#9ba78c", { solarAbsorptivity: 0.4 }),
    tint("olive-leaf-bloom", { en: "Olive crown dusted cream by its flowers", de: "Von ihren Blüten cremefarben überhauchte Olivenkrone" }, "#a3ab8e", { solarAbsorptivity: 0.38 }),
    tint("olive-leaf-silver", { en: "Olive leaves rolled to their silver underside", de: "Zur silbrigen Unterseite eingerollte Olivenblätter" }, "#a8b0a2", { solarAbsorptivity: 0.34 }),
    tint("olive-leaf-old", { en: "Yellowed old olive leaves", de: "Vergilbte alte Olivenblätter" }, "#c1ab58", { solarAbsorptivity: 0.45 }),
    tint("olive-leaf-frost", { en: "Olive leaves bronzed by frost", de: "Vom Frost gebräunte Olivenblätter" }, "#8a8566", { solarAbsorptivity: 0.6 }),
    tint("olive-bud", { en: "Greenish-white flower buds", de: "Grünlich weisse Blütenknospen" }, "#b7c097", { solarAbsorptivity: 0.4 }),
    tint("olive-flower", { en: "Cream-white olive flowers", de: "Cremeweisse Olivenblüten" }, "#e9e3c2", { solarAbsorptivity: 0.3 }),
    tint("olive-flower-spent", { en: "Spent brown olive flowers", de: "Verblühte braune Olivenblüten" }, "#a48f62", { solarAbsorptivity: 0.55 }),
    tint("olive-fruit-turning", { en: "Olives turning red-violet", de: "Rotviolett umfärbende Oliven" }, "#74506a", { solarAbsorptivity: 0.75 }),
    tint("olive-fruit-blush", { en: "Yellow-green olives beginning to mottle", de: "Gelbgrüne Oliven mit ersten Flecken" }, "#8d8c57", { solarAbsorptivity: 0.65 }),
    tint("olive-fruit-ripe", { en: "Purple-black ripe olives", de: "Violettschwarze reife Oliven" }, "#2e2431", { solarAbsorptivity: 0.9 }),
    tint("olive-fruit-dry", { en: "Shrivelled brown olives", de: "Geschrumpfte braune Oliven" }, "#6a5743", { solarAbsorptivity: 0.75 }),
    tint("olive-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "olive-bark": "#7d756a", "olive-bark-young": "#8e8b82", "olive-twig": "#8f957f", "olive-leaf-sun": "#a3b09b", "olive-leaf-shade": "#64745f", "olive-fruit": "#7f9a4c", "olive-wood": "#b89c66" },
  tissues: [
    { id: "top-leaves", title: { en: "Lobes of the crown top", de: "Lappen der Kronenspitze" }, materials: ["olive-leaf-sun"], ids: ["tp-", "crown-tp-", "crown-top"], pivot: "centre" },
    { id: "sun-leaves", title: { en: "Sunlit lobes of the flanks", de: "Besonnte Lappen der Flanken" }, materials: ["olive-leaf-sun"], ids: ["up-", "mi-", "lo-", "sk-", "crown-up-", "crown-mi-", "crown-lo-", "crown-sk-"], regions: ["leaf-sun"], pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shaded core of the crown", de: "Beschatteter Kern der Krone" }, materials: ["olive-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "fruit", title: { en: "Olives of the plant", de: "Oliven der Pflanze" }, materials: ["olive-fruit"], regions: ["fruit"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { ...crown(), fruit: look([0.6, 0], 1.12, "olive-fruit-ripe") }, { olives: look([0.6, 0], 1.12, "olive-fruit-ripe"), "fallen-olives": look([1, 0.2]), "new-shoots": look([0.25, 0], 1, "olive-leaf-sun") }, { en: "Silver-grey and evergreen; the last black olives are picked or drop.", de: "Silbergrau und immergrün; die letzten schwarzen Oliven werden geerntet oder fallen." }),
    stage(plant, "new-shoots", { ...crown(["olive-leaf-sun", "olive-leaf-flush"]), fruit: look(0) }, { "new-shoots": look([0, 1], [0.5, 1]), panicles: look([0, 0.8], 0.8, "olive-bud"), "old-leaves": look([0, 1]), "fallen-olives": look([0.2, 0]) }, { en: "Pale shoots lengthen at the outside of the crown, closed greenish-white panicles show in the leaf axils, a few old leaves yellow.", de: "Helle Triebe strecken sich an der Aussenseite der Krone, geschlossene grünlich weisse Rispen zeigen sich in den Blattachseln, einige Altblätter vergilben." }),
    stage(plant, "flowering", { ...crown(["olive-leaf-flush", "olive-leaf-bloom"]), fruit: look(0) }, { "new-shoots": look(1, 1, ["olive-leaf-young", "olive-leaf-sun"]), panicles: look([0.8, 1], [0.8, 1], ["olive-bud", "olive-flower"]), "old-leaves": look([1, 0]) }, { en: "The panicles open cream-white all through the silver crown, which they dust pale, while the shoots mature.", de: "Die Rispen öffnen sich cremeweiss in der ganzen silbrigen Krone und überhauchen sie hell, während die Triebe ausreifen." }),
    stage(plant, "fruit-green", { ...crown(["olive-leaf-bloom", "olive-leaf-sun"]), fruit: look([0, 1], [0.6, 1]) }, { "new-shoots": look([1, 0.7], 1, "olive-leaf-sun"), panicles: look([1, 0], [1, 0.7], ["olive-flower", "olive-flower-spent"]), olives: look([0, 1], [0.4, 1]) }, { en: "The spent panicles drop and the olives swell hard and green: the authored plant with more fruit.", de: "Die verblühten Rispen fallen, die Oliven schwellen hart und grün: die gezeichnete Pflanze mit mehr Früchten." }),
    stage(plant, "fruit-turning", { ...crown(), fruit: look(1, [1, 1.12], ["olive-fruit", "olive-fruit-turning"]) }, { "new-shoots": look([0.7, 0.45], 1, "olive-leaf-sun"), olives: look(1, [1, 1.12], ["olive-fruit", "olive-fruit-blush"]) }, { en: "Some olives turn red-violet, others are still yellow-green.", de: "Ein Teil der Oliven färbt rotviolett um, andere sind noch gelbgrün." }),
    stage(plant, "fruit-ripe", { ...crown(), fruit: look([1, 0.6], 1.12, ["olive-fruit-turning", "olive-fruit-ripe"]) }, { "new-shoots": look([0.45, 0.25], 1, "olive-leaf-sun"), olives: look([1, 0.6], 1.12, ["olive-fruit-blush", "olive-fruit-ripe"]), "fallen-olives": look([0, 1]) }, { en: "The olives ripen glossy purple-black; the first lie on the ground.", de: "Die Oliven reifen glänzend violettschwarz; die ersten liegen am Boden." }),
  ],
  weather: {
    snow: { tissues: { "top-leaves": { share: 1, size: 1, material: "olive-snow" }, fruit: { share: 0.8, size: 1 } }, parts: ["snow"], notes: { en: "Rare snow whitens the top of the crown, lies in caps on the lobes below and in ridges on the limbs.", de: "Seltener Schnee macht die Kronenspitze weiss, liegt als Hauben auf den Lappen darunter und als Grate auf den Ästen." } },
    drought: { tissues: { "top-leaves": { share: 1, size: 0.98, material: "olive-leaf-silver" }, "sun-leaves": { share: 1, size: 0.98, material: "olive-leaf-silver" }, "shade-leaves": { share: 1, size: 0.98, material: "olive-leaf-silver" }, fruit: { share: 0.6, size: 0.8, material: "olive-fruit-dry" } }, parts: [], notes: { en: "The leaves roll and show their silver underside; olives shrivel and many drop.", de: "Die Blätter rollen sich ein und zeigen ihre silbrige Unterseite; Oliven schrumpfen, viele fallen." } },
    frost: { tissues: { "top-leaves": { share: 1, size: 1, material: "olive-leaf-frost" }, fruit: { share: 0.5, size: 0.85, material: "olive-fruit-dry" } }, parts: [], notes: { en: "Hard frost bronzes the exposed leaves at the top of the crown; olives shrivel.", de: "Strenger Frost bräunt das ungeschützte Laub an der Kronenspitze; Oliven schrumpfen." } },
  },
  swatches: swatchTable({
    "olive-bark": ["sepia", "hull", "shade", "black", "brown-black"],
    "olive-bark-young": ["burnt-sienna", "hull", "shade", "black", "burnt-orange-flat"],
    "olive-twig": ["burnt-sienna-pale", "hull-lift", "shade", "black", "burnt-orange-flat"],
    "olive-leaf-sun": ["sap-green-pale", "holo", "grass", "white", "cream"],
    "olive-leaf-shade": ["sap-green", "visor", "sky", "black", "teal-flat"],
    "olive-fruit": ["sap-green", "magenta", "shade", "black", "brown-black"],
    "olive-wood": ["yellow-ochre", "hull-lift", "shade", "black", "brown-black"],
    "olive-leaf-young": ["sap-green-pale", "holo", "grass", "white", "cream"],
    "olive-leaf-flush": ["sap-green-pale", "holo", "grass", "white", "mustard-flat"],
    "olive-leaf-bloom": ["yellow-ochre-pale", "holo", "cream", "white", "cream"],
    "olive-leaf-silver": ["shadow-blue", "hull-lift", "sky", "tone-light", "cream"],
    "olive-leaf-old": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "olive-leaf-frost": ["burnt-sienna-pale", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "olive-bud": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "olive-flower": ["paper", "glow", "cream", "white", "cream"],
    "olive-flower-spent": ["burnt-sienna-pale", "hull", "shade", "tone-light", "mustard-flat"],
    "olive-fruit-turning": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange-flat"],
    "olive-fruit-blush": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "olive-fruit-ripe": ["sepia", "hull-deep", "ink", "black", "brown-black"],
    "olive-fruit-dry": ["burnt-sienna", "hull", "shade", "tone-dark", "brown-black"],
    "olive-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
