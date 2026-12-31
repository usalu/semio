/** 🗼️ The seasons of the Italian cypress (Cupressus sempervirens 'Stricta'): the golden shimmer of the pollen cones in late winter, the lighter shoot tips of spring, the round cones that ripen in their second year and stay grey for years, brown inner sprays, snow and frost bronze.
 *
 * `node italian-cypress.ts [out.json]` writes `🍂️season/🔣️.json` of the plant.
 *
 * @see ./conifer.ts — places on the skin of the crown
 * @see https://www.baumkunde.de/Cupressus_sempervirens/ — Zapfen 2,5–4 cm, Blüte im Spätwinter
 * @see https://en.wikipedia.org/wiki/Cupressus_sempervirens — cones persisting closed for years
 */
import { SCALES, census, look, part, readPlant, tint, writeSeason, type Scale } from "../kit/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { between, snowOn, stageTitles, swatchesFor } from "./conifer.ts";
import { egg, type Vec } from "../q1/base.ts";
import { tongues, type Tongue } from "../r1/cypress.ts";
import { FLAME, flat, on as faceOf, rnd } from "../r1/dress.ts";

const whole = readPlant("italian-cypress");
const plant = { ...whole, levels: Object.fromEntries(Object.entries(whole.levels).map(([s, level]) => [s, { ...level, masses: level.masses.filter((mass) => !mass.id.startsWith("tongue")) }])) as unknown as typeof whole.levels };
const titles = stageTitles(plant);
const [SUN, SHADE] = ["cypress-foliage-sun", "cypress-foliage-shade"];
const C = { sun: "#3c5837", shade: "#2c4431", pollenBud: "#8e9950", pollen: "#c1ac53", spent: "#7c6943", tip: "#7f9b51", coneGreen: "#6e8949", coneBrown: "#7a593b", coneGrey: "#847c71", brown: "#795b3d", dry: "#6b6a44", bronze: "#5c5939", snow: "#f1f4f7" };

const made = Object.fromEntries(SCALES.map((scale) => {
  const k = Math.sqrt(scale / 50);
  const all = tongues(scale);
  const chosen = (seed: string, share: number, keep: (tongue: Tongue) => boolean = () => true): Tongue[] => all.filter((tongue) => keep(tongue) && rnd(`${seed}/${tongue.key}`) < share);
  const thin = Math.max(0.02, scale / 3000);
  const on = (tongue: Tongue, t: number, across: number, off: number): Vec => faceOf(tongue.piece, tongue.n, t, across, off);
  const pollen = scale > 100 ? [] : chosen("pollen", 0.4).flatMap((s, i) => [[0.34, -0.3], [0.5, 0.26], [0.68, -0.1]].map(([t, u], j) => egg(plant.frames, `pollen-${i + 1}-${j + 1}`, s.bone, "cypress-pollen", 0.85, on(s, t!, u!, thin), [0.075 * k, 0.026 * k * k, 0.02 * k * k], s.along, s.n)));
  const tips = scale > 200 ? [] : chosen("tip", 0.7).map((s, i) => flat(plant.frames, `tip-${i + 1}`, s.bone, "cypress-tip", 0.8, on(s, 0.7, 0, thin * 0.4), s.along, s.n, s.length * 0.33, s.width * 0.42, FLAME, { thick: thin }).solid);
  const cone = (prefix: string, material: string, grow: number) => scale > 100 ? [] : chosen("cone", 0.26, (s) => s.foot[1] > 3.5).flatMap((s, i) => [[0.3, 0.22], [0.46, -0.24]].map(([t, u], j) => { const radius = 0.026 * k * grow; return egg(plant.frames, `${prefix}-${i + 1}-${j + 1}`, s.bone, material, 0.45, on(s, t!, u!, thin + radius * 0.4), [radius, radius, radius]); }));
  const [cones, conesOld] = [cone("cone", "cypress-cone-green", 1), cone("coneold", "cypress-cone-grey", 1.04)];
  const brown = scale > 100 ? [] : chosen("brown", 0.08, (s) => s.foot[1] < 11).map((s, i) => flat(plant.frames, `brown-spray-${i + 1}`, s.bone, "cypress-spray-brown", 0.5, on(s, 0.06, 0.1, thin * 0.4), s.along, s.n, s.length * 0.3, s.width * 0.5, FLAME, { thick: thin }).solid);
  const snow = snowOn(plant, scale, { material: "season-snow", tone: 0.98, prefix: "snow", depthM: scale <= 100 ? 0.16 : scale === 200 ? 0.2 : 0.12, patchM: scale === 50 ? 0.3 : scale === 100 ? 0.36 : scale === 200 ? 0.5 : 0.8, perM2: scale <= 100 ? 5 : 3, maxSlopeDeg: scale <= 200 ? 81 : 72, least: 4, most: 200 });
  return [scale, { pollen, tips, cones, conesOld, brown, snow }];
})) as unknown as Record<Scale, Record<string, VolumeSolid[]>>;
const at = (name: string) => Object.fromEntries(SCALES.map((s) => [s, made[s][name]!]));

const season: Season = {
  asset: "italian-cypress",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Authored with the season kit; every organ sits on the skin of a branch spray. Dimensions after baumkunde.de and Wikipedia (see the habitat references). The cones of one year are shown from their green summer to their grey second spring; the older grey cones that stay closed for years cover them at the same places, so that no cone changes its place during the year.", de: "Mit dem Jahreszeiten-Baukasten erstellt; jedes Organ sitzt auf der Oberfläche eines Zweigbüschels. Maße nach baumkunde.de und Wikipedia (siehe Quellen der Standortdatei). Die Zapfen eines Jahrgangs sind vom grünen Sommer bis zum grauen zweiten Frühjahr gezeigt; die älteren grauen Zapfen, die jahrelang geschlossen bleiben, überdecken sie an denselben Plätzen, sodass im Jahreslauf kein Zapfen seinen Platz wechselt." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("cypress-foliage-golden", { en: "Foliage in flower", de: "Laub in Blüte" }, between(C.sun, C.pollen, 0.26)),
    tint("cypress-foliage-golden-shade", { en: "Shaded foliage in flower", de: "Beschattetes Laub in Blüte" }, between(C.shade, C.pollen, 0.2)),
    tint("cypress-foliage-lit", { en: "Foliage with young tips", de: "Laub mit jungen Spitzen" }, between(C.sun, C.tip, 0.3)),
    tint("cypress-foliage-dry", { en: "Drought-stressed foliage", de: "Laub unter Trockenstress" }, between(C.sun, C.dry, 0.75)),
    tint("cypress-foliage-dry-shade", { en: "Shaded drought-stressed foliage", de: "Beschattetes Laub unter Trockenstress" }, between(C.shade, C.dry, 0.5)),
    tint("cypress-foliage-bronze", { en: "Frost-bronzed foliage", de: "Frostbronziertes Laub" }, between(C.sun, C.bronze, 0.7)),
    tint("cypress-foliage-bronze-shade", { en: "Shaded frost-bronzed foliage", de: "Beschattetes frostbronziertes Laub" }, between(C.shade, C.bronze, 0.45)),
    tint("cypress-pollen-bud", { en: "Closed pollen cones", de: "Geschlossene Pollenzapfen" }, C.pollenBud),
    tint("cypress-pollen", { en: "Pollen cones", de: "Pollenzapfen" }, C.pollen),
    tint("cypress-pollen-spent", { en: "Spent pollen cones", de: "Verblühte Pollenzapfen" }, C.spent),
    tint("cypress-tip", { en: "Young shoot tips", de: "Junge Triebspitzen" }, C.tip),
    tint("cypress-cone-green", { en: "Green cone", de: "Grüner Zapfen" }, C.coneGreen, { emissivity: 0.95 }),
    tint("cypress-cone-brown", { en: "Ripe cone", de: "Reifer Zapfen" }, C.coneBrown, { emissivity: 0.94 }),
    tint("cypress-cone-grey", { en: "Old cone", de: "Alter Zapfen" }, C.coneGrey, { emissivity: 0.94 }),
    tint("cypress-spray-brown", { en: "Dead inner spray", de: "Abgestorbenes inneres Zweiglein" }, C.brown),
    tint("season-snow", { en: "Snow", de: "Schnee" }, C.snow, { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "cypress-bark": "#74685b", "cypress-foliage-sun": C.sun, "cypress-foliage-shade": C.shade, "cypress-wood": "#b2996f" },
  tissues: [
    { id: "bark", title: { en: "Bark", de: "Borke" }, materials: ["cypress-bark"], pivot: "centre" },
    { id: "foliage-sun", title: { en: "Sunlit sprays", de: "Besonnte Zweigbüschel" }, materials: [SUN], pivot: "centre" },
    { id: "foliage-shade", title: { en: "Shaded sprays", de: "Beschattete Zweigbüschel" }, materials: [SHADE], pivot: "centre" },
  ],
  parts: [
    part("pollen-cones", { en: "Pollen cones", de: "Pollenzapfen" }, "centre", 2, at("pollen"), { en: "Spray ends set with six to ten pollen cones of 4 to 8 mm, each drawn as one body of 15 by 5 cm, three on two tongues in five; at 1:100 twice as thick; beyond, the golden-olive colour of the column carries the stage.", de: "Mit sechs bis zehn Pollenzapfen von 4 bis 8 mm besetzte Zweigenden, jedes als ein Körper von 15 mal 5 cm gezeichnet, drei an zwei von fünf Zungen; bei 1:100 doppelt so dick; darüber trägt die goldolive Farbe der Säule das Stadium." }),
    part("shoot-tips", { en: "Young shoot tips", de: "Junge Triebspitzen" }, "base", 6, at("tips"), { en: "The young end of seven tongues in ten, a small lighter flame that carries the tip on, at 1:50 to 1:200; at 1:500 the lighter colour of the column.", de: "Das junge Ende von sieben von zehn Zungen, eine kleine hellere Flamme, die die Spitze fortsetzt, bei 1:50 bis 1:200; bei 1:500 die hellere Farbe der Säule." }, "foliage-sun"),
    part("cones", { en: "Cones of the year", de: "Zapfen des Jahrgangs" }, "centre", 3, at("cones"), { en: "Round cones of 2 to 3 cm in pairs, drawn 5 cm, two on every fourth tongue above 3.5 m; 7 cm at 1:100, none beyond.", de: "Kugelige Zapfen von 2 bis 3 cm zu zweien, 5 cm gross gezeichnet, zwei an jeder vierten Zunge über 3,5 m; bei 1:100 7 cm, darüber keine." }, "bark"),
    part("cones-old", { en: "Old grey cones", de: "Alte graue Zapfen" }, "centre", 3, at("conesOld"), { en: "The same places, 4 % larger: the closed grey cones of earlier years.", de: "Dieselben Plätze, 4 % größer: die geschlossenen grauen Zapfen früherer Jahre." }, "bark"),
    part("brown-sprays", { en: "Dead inner sprays", de: "Abgestorbene innere Zweiglein" }, "centre", 2, at("brown"), { en: "Dead sprays as small brown flames low on one tongue in twelve below 11 m, at 1:50 and 1:100.", de: "Abgestorbene Zweiglein als kleine braune Flammen unten an jeder zwölften Zunge unter 11 m, bei 1:50 und 1:100." }, "foliage-shade"),
    part("snow", { en: "Wet snow", de: "Nassschnee" }, "centre", 120, at("snow"), { en: "Small drifts of 30 cm on the shoulders of the sprays and clinging to their steep flanks, 5 to 12 cm deep; the steep column holds little.", de: "Kleine Wehen von 30 cm auf den Schultern der Zweigbüschel und an ihren steilen Flanken, 5 bis 12 cm hoch; die steile Säule hält wenig." }),
  ],
  stages: [
    { stage: "winter-rest", title: titles["winter-rest"]!, tissues: { bark: look(1), "foliage-sun": look(1), "foliage-shade": look(1) }, parts: { "pollen-cones": look(1, 0.6, "cypress-pollen-bud"), cones: look(1, 1, ["cypress-cone-brown", "cypress-cone-grey"]), "cones-old": look(0.3), "brown-sprays": look([0.7, 0.4]) }, notes: { en: "Very dark column; closed greenish pollen cones at the tips; brown cones turning grey.", de: "Sehr dunkle Säule; geschlossene grünliche Pollenzapfen an den Spitzen; braune Zapfen vergrauen." } },
    { stage: "flowering", title: titles.flowering!, tissues: { bark: look(1), "foliage-sun": look(1, 1, [SUN, "cypress-foliage-golden"]), "foliage-shade": look(1, 1, [SHADE, "cypress-foliage-golden-shade"]) }, parts: { "pollen-cones": look(1, [0.6, 1], ["cypress-pollen-bud", "cypress-pollen"]), cones: look(1, 1, "cypress-cone-grey"), "cones-old": look(0.3), "brown-sprays": look([0.4, 0.15]) }, notes: { en: "The pollen cones swell and yellow; the whole column shimmers golden olive.", de: "Die Pollenzapfen schwellen und werden gelb; die ganze Säule schimmert goldoliv." } },
    { stage: "new-shoots", title: titles["new-shoots"]!, tissues: { bark: look(1), "foliage-sun": look(1, 1, ["cypress-foliage-golden", "cypress-foliage-lit"]), "foliage-shade": look(1, 1, ["cypress-foliage-golden-shade", SHADE]) }, parts: { "pollen-cones": look([1, 0], 1, ["cypress-pollen", "cypress-pollen-spent"]), "shoot-tips": look(1, [0.3, 1]), cones: look(1, [0.4, 0.62]), "cones-old": look([1, 0.7]), "brown-sprays": look([0.15, 0]) }, notes: { en: "Spent pollen cones drop; lighter green tips push out all over the column; small glossy green cones appear where old grey ones go.", de: "Verblühte Pollenzapfen fallen; hellgrüne Spitzen schieben überall aus der Säule; kleine glänzend grüne Zapfen erscheinen, wo alte graue vergehen." } },
    { stage: "full-foliage", title: titles["full-foliage"]!, tissues: { bark: look(1), "foliage-sun": look(1, 1, ["cypress-foliage-lit", SUN]), "foliage-shade": look(1) }, parts: { "shoot-tips": look([1, 1, 0.5, 0], [1, 0.6], ["cypress-tip", SUN]), cones: look(1, [0.62, 1]), "cones-old": look([0.7, 0.3]) }, notes: { en: "The tips darken into the uniform column; the green cones reach full size.", de: "Die Spitzen dunkeln in die gleichmäßige Säule ein; die grünen Zapfen erreichen ihre volle Größe." } },
    { stage: "cones-ripe", title: titles["cones-ripe"]!, tissues: { bark: look(1), "foliage-sun": look(1), "foliage-shade": look(1) }, parts: { "pollen-cones": look([0, 1], 0.6, "cypress-pollen-bud"), cones: look(1, 1, ["cypress-cone-green", "cypress-cone-brown"]), "cones-old": look(0.3), "brown-sprays": look([0, 0.7]) }, notes: { en: "The cones turn glossy brown; brown dead sprays show in the interior; next year's pollen cones are set.", de: "Die Zapfen werden glänzend braun; im Inneren zeigen sich braune abgestorbene Zweiglein; die Pollenzapfen des nächsten Jahres werden angelegt." } },
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Wet snow catches on the shoulders of the sprays.", de: "Nassschnee bleibt auf den Schultern der Zweigbüschel liegen." } },
    drought: { tissues: { "foliage-sun": { share: 1, size: 1, material: "cypress-foliage-dry" }, "foliage-shade": { share: 1, size: 1, material: "cypress-foliage-dry-shade" } }, parts: ["brown-sprays"], notes: { en: "The column dulls to a brownish olive and inner sprays die.", de: "Die Säule wird stumpf bräunlich oliv, innere Zweiglein sterben ab." } },
    frost: { tissues: { "foliage-sun": { share: 1, size: 1, material: "cypress-foliage-bronze" }, "foliage-shade": { share: 1, size: 1, material: "cypress-foliage-bronze-shade" } }, parts: [], notes: { en: "Hard frost tinges the foliage bronze.", de: "Strenger Frost tönt das Laub bronzen." } },
  },
  swatches: swatchesFor({ "cypress-foliage-golden": "green-light", "cypress-foliage-golden-shade": "green", "cypress-foliage-lit": "green-light", "cypress-foliage-dry": "straw", "cypress-foliage-dry-shade": "green", "cypress-foliage-bronze": "brown", "cypress-foliage-bronze-shade": "green", "cypress-pollen-bud": "green-light", "cypress-pollen": "yellow", "cypress-pollen-spent": "brown", "cypress-tip": "green-light", "cypress-cone-green": "green-light", "cypress-cone-brown": "brown", "cypress-cone-grey": "grey", "cypress-spray-brown": "brown", "season-snow": "snow" }),
};
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, Object.entries(made[scale]).map(([k, v]) => `${k} ${v.length}`).join(", "), "|", census(plant, season, scale).map((c) => `${c.stage} ${c.total}`).join(", "));
