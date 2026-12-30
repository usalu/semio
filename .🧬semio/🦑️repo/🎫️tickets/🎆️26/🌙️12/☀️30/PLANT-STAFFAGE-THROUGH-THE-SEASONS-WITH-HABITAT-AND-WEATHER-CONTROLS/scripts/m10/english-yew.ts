/** 🏹️ The seasons of the English yew (Taxus baccata): the rows of pollen cones under the shoots in late winter, the yellow-green flush, green seeds that swell into scarlet arils, yellowing old needles, snow on the dome and the olive-brown of hard frost.
 *
 * `node english-yew.ts [out.json]` writes `🍂️season/🔣️.json` of the plant.
 *
 * @see ./conifer.ts — places on the skin of the crown
 * @see https://de.wikipedia.org/wiki/Europ%C3%A4ische_Eibe — Blüte, Samenmantel, Nadeln 1,5–3,5 cm
 * @see https://en.wikipedia.org/wiki/Taxus_baccata — arils 8–15 mm, ripening 6–9 months after pollination
 */
import { SCALES, census, look, part, readPlant, tint, writeSeason, type Scale } from "../kit/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { between, blobsOn, carpet, snowOn, some, spots, stageTitles, swatchesFor } from "./conifer.ts";

const plant = readPlant("english-yew");
const titles = stageTitles(plant);
const [SUN, SHADE] = ["yew-needles-sun", "yew-needles-shade"];
const C = { sun: "#3d5a34", shade: "#25382a", flush: "#a8be5d", bud: "#7e8347", cream: "#d8ce8e", spent: "#897547", seed: "#6e8e49", aril: "#cc3226", straw: "#bfa95d", litter: "#89724f", dry: "#6e6f43", frost: "#54542e", snow: "#f1f4f7" };

const count: Record<Scale, { pollen: number; flush: number; arils: number; old: number }> = { 50: { pollen: 180, flush: 190, arils: 200, old: 60 }, 100: { pollen: 95, flush: 100, arils: 110, old: 32 }, 200: { pollen: 0, flush: 0, arils: 50, old: 0 }, 500: { pollen: 0, flush: 0, arils: 0, old: 0 } };
/** 🍒️ How much larger than at 1:50 the red body of a spray of arils is drawn at each scale. */
const ARIL: Record<Scale, number> = { 50: 1, 100: 1.5, 200: 2.7, 500: 0 };
const made = Object.fromEntries(SCALES.map((scale) => {
  const k = scale / 50;
  const skin = spots(plant, scale, { seed: "shoot", perM2: 9, most: 900, openM: 0.8 });
  const pollen = blobsOn(plant, scale, some(spots(plant, scale, { seed: "pollen", perM2: 8, most: 800, openM: 0.6, keep: (s) => s.normal[1] < 0.55 }), count[scale].pollen, "pollen"), { material: "yew-pollen", tone: 0.88, prefix: "pollen", lengthM: 0.06 * Math.sqrt(k) * 1.1, widthM: 0.018 * k, aim: [0, -1, 0], lean: 0.3, outM: 0.25, vary: 0.2, group: { count: 8, radiusM: 0.12 * Math.sqrt(k), scatter: true } });
  const flush = blobsOn(plant, scale, some(skin.filter((s) => s.normal[1] > -0.45), count[scale].flush, "flush"), { material: "yew-flush", tone: 0.85, prefix: "flush", lengthM: 0.085 * k, widthM: 0.036 * k, flatM: 0.016 * k, aim: [0, -1, 0], lean: 0.15, outM: 0, vary: 0.45, group: { count: 8, radiusM: 0.15 * Math.sqrt(k), scatter: true } });
  const arils = blobsOn(plant, scale, some(spots(plant, scale, { seed: "aril", perM2: 9, most: 900, openM: 0.6, keep: (s) => s.normal[1] < 0.7 }), count[scale].arils, "aril"), { material: "yew-seed", tone: 0.45, prefix: "aril", lengthM: 0.075 * ARIL[scale], widthM: 0.065 * ARIL[scale], outM: 0.5, vary: 0.15, group: { count: scale === 200 ? 5 : 6, radiusM: 0.2 * Math.sqrt(k), scatter: true } });
  const old = blobsOn(plant, scale, some(spots(plant, scale, { seed: "old", perM2: 2, keep: (s) => s.normal[1] < 0.1 && s.exposure < 0.75 }), count[scale].old, "old"), { material: "yew-needles-old", tone: 0.8, prefix: "old-needles", lengthM: 0.16 * Math.sqrt(k), widthM: 0.09 * Math.sqrt(k), flatM: 0.04 * Math.sqrt(k), aim: [0, -1, 0], lean: 0.5, outM: 0, vary: 0.3 });
  const litter = carpet(plant, { material: "yew-litter", tone: 0.7, prefix: "litter", radiusM: 4.4, patches: scale === 50 ? 7 : scale === 100 ? 5 : scale === 200 ? 3 : 1, thicknessM: 0.012 });
  const snow = snowOn(plant, scale, { material: "season-snow", tone: 0.98, prefix: "snow", depthM: scale <= 100 ? 0.08 : scale === 200 ? 0.1 : 0.14, patchM: scale === 50 ? 0.85 : scale === 100 ? 0.95 : scale === 200 ? 1.3 : 2.4, perM2: scale === 500 ? 0.45 : 1.5, maxSlopeDeg: 50, least: 3, most: scale === 500 ? 40 : 260 });
  return [scale, { pollen, flush, arils, old, litter, snow }];
})) as unknown as Record<Scale, Record<string, VolumeSolid[]>>;
const at = (name: string) => Object.fromEntries(SCALES.map((s) => [s, made[s][name]!]));

const season: Season = {
  asset: "english-yew",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Authored with the season kit; every organ sits on the skin of a needle mass. Dimensions after the German and English Wikipedia (see the habitat references). The yew is dioecious: a real tree carries either the pollen cones or the arils. This tree shows both, as the calendar describes the species, so that it can be told in every season.", de: "Mit dem Jahreszeiten-Baukasten erstellt; jedes Organ sitzt auf der Oberfläche einer Nadelmasse. Maße nach der deutschen und englischen Wikipedia (siehe Quellen der Standortdatei). Die Eibe ist zweihäusig: Ein wirklicher Baum trägt entweder die Pollenzapfen oder die Samenmäntel. Dieser Baum zeigt beides, wie der Kalender die Art beschreibt, damit sie in jeder Jahreszeit erkennbar ist." } },
  summary: plant.asset.summary,
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("yew-needles-lit", { en: "Dome with the young shoots", de: "Kuppel mit den Neutrieben" }, between(C.sun, C.flush, 0.22)),
    tint("yew-needles-flower", { en: "Sunlit needles dusted with pollen", de: "Besonnte Nadeln, von Pollen bestäubt" }, between(C.sun, C.cream, 0.15)),
    tint("yew-needles-flower-shade", { en: "Shaded needles dusted with pollen", de: "Beschattete Nadeln, von Pollen bestäubt" }, between(C.shade, C.cream, 0.09)),
    tint("yew-needles-dry", { en: "Drought-stressed needles", de: "Nadeln unter Trockenstress" }, between(C.sun, C.dry, 0.75)),
    tint("yew-needles-dry-shade", { en: "Shaded drought-stressed needles", de: "Beschattete Nadeln unter Trockenstress" }, between(C.shade, C.dry, 0.45)),
    tint("yew-needles-frost", { en: "Needles after hard frost", de: "Nadeln nach strengem Frost" }, between(C.sun, C.frost, 0.75)),
    tint("yew-needles-frost-shade", { en: "Shaded needles after hard frost", de: "Beschattete Nadeln nach strengem Frost" }, between(C.shade, C.frost, 0.45)),
    tint("yew-pollen-bud", { en: "Closed pollen cones", de: "Geschlossene Pollenzapfen" }, C.bud),
    tint("yew-pollen", { en: "Pollen cones", de: "Pollenzapfen" }, C.cream),
    tint("yew-pollen-spent", { en: "Spent pollen cones", de: "Verblühte Pollenzapfen" }, C.spent),
    tint("yew-flush", { en: "Young shoots", de: "Neutriebe" }, C.flush),
    tint("yew-seed", { en: "Green seed", de: "Grüner Samen" }, C.seed),
    tint("yew-aril-turning", { en: "Seed in its yellowing cup", de: "Samen im gelb werdenden Becher" }, "#b9a63e"),
    tint("yew-aril-orange", { en: "Aril turning orange-red", de: "Orangerot werdender Samenmantel" }, "#d2672c"),
    tint("yew-aril", { en: "Aril", de: "Samenmantel" }, C.aril),
    tint("yew-needles-old", { en: "Old yellow needles", de: "Alte gelbe Nadeln" }, C.straw),
    tint("yew-litter", { en: "Needle litter", de: "Nadelstreu" }, C.litter, { emissivity: 0.95 }),
    tint("season-snow", { en: "Snow", de: "Schnee" }, C.snow, { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "yew-bark": "#7c4e3e", "yew-needles-sun": C.sun, "yew-needles-shade": C.shade, "yew-wood": "#af754e" },
  tissues: [
    { id: "bark", title: { en: "Bark", de: "Rinde" }, materials: ["yew-bark"], pivot: "centre" },
    { id: "needles-sun", title: { en: "Sunlit needle masses", de: "Besonnte Nadelmassen" }, materials: [SUN], pivot: "centre" },
    { id: "needles-shade", title: { en: "Shaded needle masses", de: "Beschattete Nadelmassen" }, materials: [SHADE], pivot: "centre" },
  ],
  parts: [
    part("pollen-cones", { en: "Rows of pollen cones", de: "Reihen von Pollenzapfen" }, "centre", 3, at("pollen"), { en: "A row of globular pollen cones of 4 to 6 mm under a shoot, drawn as a string of 6.6 by 1.8 cm, eight strings scattered a group, on the open flanks and undersides: 180 groups at 1:50, 95 thicker ones at 1:100, none beyond.", de: "Eine Reihe kugeliger Pollenzapfen von 4 bis 6 mm unter einem Trieb, als Schnur von 6,6 mal 1,8 cm gezeichnet, acht gestreute Schnüre je Gruppe, an offenen Flanken und Unterseiten: 180 Gruppen bei 1:50, 95 dickere bei 1:100, darüber keine." }),
    part("flush", { en: "Young shoots", de: "Neutriebe" }, "centre", 12, at("flush"), { en: "Soft flat shoots of 8.5 by 3.6 cm, half sunk in the mass, eight scattered a group: 190 groups at 1:50, 100 twice as large at 1:100; beyond, the lighter colour of the sunlit masses.", de: "Weiche flache Triebe von 8,5 mal 3,6 cm, zur Hälfte in der Masse, acht gestreut je Gruppe: 190 Gruppen bei 1:50, 100 doppelt so große bei 1:100; darüber die hellere Farbe der besonnten Massen." }, "needles-sun"),
    part("arils", { en: "Seeds and arils", de: "Samen und Samenmäntel" }, "centre", 1.2, at("arils"), { en: "An aril is a scarlet cup of 1.1 cm; at 1:50 that is 0.2 mm on paper, under the printable feature, and its outline swallows the red, so it is not drawn singly. Drawn is the end of a fruiting spray with its three to five arils as one red body of 7.5 by 6.5 cm (a mark of 1.5 mm on paper), half sunk in the needle mass, six scattered a group on the faces and lower rims of the dome: 200 groups at 1:50; at 1:100 110 groups of bodies of 11 by 10 cm; at 1:200 50 groups of five bodies of 20 by 17.5 cm, each for a whole fruiting branch; at 1:500 none. The unripe seeds are the same bodies at half to three quarters size in green.", de: "Ein Samenmantel ist ein scharlachroter Becher von 1,1 cm; bei 1:50 sind das 0,2 mm auf dem Papier, und sein Umriss verschluckt das Rot, deshalb wird er nicht einzeln gezeichnet. Gezeichnet ist das Ende eines fruchtenden Zweigleins mit seinen drei bis fünf Samenmänteln als ein roter Körper von 7,5 mal 6,5 cm (eine Marke von 1,5 mm auf dem Papier), zur Hälfte in der Nadelmasse, sechs gestreut je Gruppe an den Flanken und unteren Rändern der Kuppel: 200 Gruppen bei 1:50; bei 1:100 110 Gruppen mit Körpern von 11 mal 10 cm; bei 1:200 50 Gruppen zu fünf Körpern von 20 mal 17,5 cm, jeder für einen ganzen fruchtenden Ast; bei 1:500 keine. Die unreifen Samen sind dieselben Körper in halber bis dreiviertel Größe in Grün." }),
    part("old-needles", { en: "Yellowing old needles", de: "Vergilbende alte Nadeln" }, "centre", 4, at("old"), { en: "Yellow sprays of 16 cm in the lower, inner skin: 60 at 1:50, 32 at 1:100.", de: "Gelbe Zweiglein von 16 cm in der unteren, inneren Oberfläche: 60 bei 1:50, 32 bei 1:100." }, "needles-shade"),
    part("needle-litter", { en: "Needle litter", de: "Nadelstreu" }, "centre", 25, at("litter"), { en: "Thin patches of fallen needles in the hollow under the dome: seven at 1:50, five at 1:100, three at 1:200, one disc at 1:500.", de: "Dünne Flecken gefallener Nadeln in der Höhlung unter der Kuppel: sieben bei 1:50, fünf bei 1:100, drei bei 1:200, eine Scheibe bei 1:500." }),
    part("snow", { en: "Snow", de: "Schnee" }, "centre", 700, at("snow"), { en: "Drifts on the skyward skin of the dome, 8 to 14 cm deep, wider and fewer with every coarser scale.", de: "Wehen auf der himmelwärts gerichteten Oberfläche der Kuppel, 8 bis 14 cm hoch, mit jedem gröberen Maßstab breiter und weniger." }),
  ],
  stages: [
    { stage: "winter-rest", title: titles["winter-rest"]!, tissues: { bark: look(1), "needles-sun": look(1), "needles-shade": look(1) }, parts: { "pollen-cones": look(1, 0.7, "yew-pollen-bud"), arils: look([1, 0.5, 0.15, 0], 1, "yew-aril"), "needle-litter": look(1, [0.95, 0.88]) }, notes: { en: "Dark dome; closed flower buds in rows under the shoots; the last arils are eaten by birds.", de: "Dunkle Kuppel; geschlossene Blütenknospen in Reihen unter den Trieben; die letzten Samenmäntel werden von Vögeln gefressen." } },
    { stage: "flowering", title: titles.flowering!, tissues: { bark: look(1), "needles-sun": look(1, 1, [SUN, "yew-needles-flower"]), "needles-shade": look(1, 1, [SHADE, "yew-needles-flower-shade"]) }, parts: { "pollen-cones": look(1, [0.7, 1], ["yew-pollen-bud", "yew-pollen"]), "needle-litter": look(1, [0.88, 0.84]) }, notes: { en: "The buds open into creamy yellow pollen cones that dust the dark dome.", de: "Die Knospen öffnen sich zu cremegelben Pollenzapfen, die die dunkle Kuppel bestäuben." } },
    { stage: "new-shoots", title: titles["new-shoots"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, ["yew-needles-flower", "yew-needles-lit"]), "needles-shade": look(1, 1, ["yew-needles-flower-shade", SHADE]) }, parts: { "pollen-cones": look([1, 0], 1, ["yew-pollen", "yew-pollen-spent"]), flush: look(1, [0.25, 1]), "needle-litter": look(1, [0.84, 0.8]) }, notes: { en: "Spent pollen cones drop; soft yellow-green shoots push out of the dark foliage.", de: "Verblühte Pollenzapfen fallen; weiche gelbgrüne Triebe schieben aus dem dunklen Laub." } },
    { stage: "full-foliage", title: titles["full-foliage"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, ["yew-needles-lit", SUN]), "needles-shade": look(1) }, parts: { flush: look([1, 1, 0.5, 0], [1, 0.6], ["yew-flush", SUN]), arils: look([0, 0, 0.6, 1], [0.5, 0.75]), "old-needles": look([0, 0.8]), "needle-litter": look(1, [0.8, 1]) }, notes: { en: "The shoots darken into the dome; hard green seeds swell; older needles yellow inside and fall.", de: "Die Triebe dunkeln in die Kuppel ein; harte grüne Samen schwellen; ältere Nadeln vergilben innen und fallen." } },
    { stage: "arils-ripe", title: titles["arils-ripe"]!, tissues: { bark: look(1), "needles-sun": look(1), "needles-shade": look(1) }, parts: { "pollen-cones": look([0, 1], 0.7, "yew-pollen-bud"), arils: look(1, [0.75, 0.9, 1, 1, 1], ["yew-seed", "yew-aril-turning", "yew-aril-orange", "yew-aril", "yew-aril", "yew-aril", "yew-aril"]), "old-needles": look([0.8, 0]), "needle-litter": look(1, [1, 0.95]) }, notes: { en: "The seeds swell into scarlet arils all over the dome; next year's flower buds are set.", de: "Die Samen schwellen zu scharlachroten Samenmänteln überall an der Kuppel; die Blütenknospen des nächsten Jahres werden angelegt." } },
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow lies on the lumpy dome.", de: "Schnee liegt auf der knolligen Kuppel." } },
    drought: { tissues: { "needles-sun": { share: 1, size: 1, material: "yew-needles-dry" }, "needles-shade": { share: 1, size: 1, material: "yew-needles-dry-shade" } }, parts: ["old-needles"], notes: { en: "The dome dulls to a yellowish olive and more old needles yellow.", de: "Die Kuppel wird stumpf gelblich oliv, mehr alte Nadeln vergilben." } },
    frost: { tissues: { "needles-sun": { share: 1, size: 1, material: "yew-needles-frost" }, "needles-shade": { share: 1, size: 1, material: "yew-needles-frost-shade" } }, parts: [], notes: { en: "Hard frost turns the needles olive-brown.", de: "Strenger Frost färbt die Nadeln olivbraun." } },
  },
  swatches: swatchesFor({ "yew-needles-flower": "green-light", "yew-needles-flower-shade": "green", "yew-needles-lit": "green-light", "yew-needles-dry": "straw", "yew-needles-dry-shade": "green", "yew-needles-frost": "brown", "yew-needles-frost-shade": "green", "yew-pollen-bud": "green", "yew-pollen": "cream", "yew-pollen-spent": "brown", "yew-flush": "green-light", "yew-seed": "green-light", "yew-aril": "red", "yew-aril-turning": "yellow", "yew-aril-orange": "red", "yew-needles-old": "straw", "yew-litter": "brown", "season-snow": "snow" }),
};
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, Object.entries(made[scale]).map(([k, v]) => `${k} ${v.length}`).join(", "), "|", census(plant, season, scale).map((c) => `${c.stage} ${c.total}`).join(", "));
