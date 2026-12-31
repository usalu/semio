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
import { between, carpet, snowOn, stageTitles, swatchesFor } from "./conifer.ts";
import { add, cross, egg, mul, sub, unit, type Vec } from "../q1/base.ts";
import { feather, flat, on as faceOf, rnd } from "../r1/dress.ts";
import { YEW_MASS, yewSprays, type Spray } from "../r1/yew.ts";

const whole = readPlant("english-yew");
const plant = { ...whole, levels: Object.fromEntries(Object.entries(whole.levels).map(([s, level]) => [s, { ...level, masses: level.masses.filter((mass) => YEW_MASS(mass.id)) }])) as unknown as typeof whole.levels };
const titles = stageTitles(plant);
const [SUN, SHADE] = ["yew-needles-sun", "yew-needles-shade"];
const C = { sun: "#3a5832", shade: "#2a4230", flush: "#a8be5d", bud: "#7e8347", cream: "#d8ce8e", spent: "#897547", seed: "#6e8e49", aril: "#cc3226", straw: "#bfa95d", litter: "#89724f", dry: "#6e6f43", frost: "#54542e", snow: "#f1f4f7" };

const made = Object.fromEntries(SCALES.map((scale) => {
  const k = scale / 50;
  const sprays = yewSprays(scale);
  const chosen = (seed: string, share: number, keep: (spray: Spray) => boolean = () => true): Spray[] => sprays.filter((spray) => keep(spray) && rnd(`${seed}/${spray.key}`) < share);
  const on = (spray: Spray, t: number, across: number, off: number): Vec => faceOf(spray.piece, spray.n, t, across, off);
  const thin = scale / 5000;
  const pollen = scale > 100 ? [] : chosen("pollen", 0.4, (s) => s.light < 0.75).flatMap((s, i) => [0.3, 0.52].map((t, j) => egg(plant.frames, `pollen-${i + 1}-${j + 1}`, s.bone, "yew-pollen", 0.88, on(s, t, j === 0 ? -0.2 : 0.18, thin), [0.13 * Math.sqrt(k), 0.022 * k, 0.018 * k], unit(add(s.along, mul(cross(s.n, s.along), j === 0 ? -0.7 : 0.7))), s.n)));
  const flush = scale > 200 ? [] : chosen("flush", 0.62, (s) => s.light > -0.35).map((s, i) => flat(plant.frames, `flush-${i + 1}`, s.bone, "yew-flush", 0.85, on(s, 0.7, 0, 0), unit(sub(on(s, 0.92, 0, 0), on(s, 0.7, 0, 0))), s.n, s.length * 0.42, s.width * 0.5, feather(3), { thick: thin }).solid);
  const arils = scale > 200 ? [] : chosen("aril", scale === 200 ? 0.55 : 0.4, (s) => s.n[1] < 0.8).flatMap((s, i) => [[0.22, -0.2], [0.36, 0.22], [0.5, -0.16], [0.64, 0.12]].slice(0, 3).map(([t, u], j) => { const radius = 0.034 * k ** 0.85 * (0.9 + 0.2 * rnd(`aril/${s.key}/${j}`)); return egg(plant.frames, `aril-${i + 1}-${j + 1}`, s.bone, "yew-seed", 0.45, on(s, t!, u!, thin + radius * 0.5), [radius, radius, radius]); }));
  const old = scale > 100 ? [] : chosen("old", 0.14, (s) => s.light < 0.1).map((s, i) => flat(plant.frames, `old-needles-${i + 1}`, s.bone, "yew-needles-old", 0.8, on(s, 0.12, 0.1, thin * 0.6), s.along, s.n, s.length * 0.3, s.width * 0.42, feather(3), { thick: thin }).solid);
  const litter = carpet(plant, { material: "yew-litter", tone: 0.7, prefix: "litter", radiusM: 4.4, patches: scale === 50 ? 7 : scale === 100 ? 5 : scale === 200 ? 3 : 1, thicknessM: 0.012 });
  const snow = snowOn(plant, scale, { material: "season-snow", tone: 0.98, prefix: "snow", depthM: scale <= 100 ? 0.2 : scale === 200 ? 0.26 : 0.14, patchM: scale === 50 ? 0.85 : scale === 100 ? 0.95 : scale === 200 ? 1.3 : 2.4, perM2: scale === 500 ? 0.45 : 1.5, maxSlopeDeg: 50, least: 3, most: scale === 500 ? 40 : 260 });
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
    part("pollen-cones", { en: "Rows of pollen cones", de: "Reihen von Pollenzapfen" }, "centre", 3, at("pollen"), { en: "A row of globular pollen cones of 4 to 6 mm under a side shoot, drawn as one string of 26 by 4 cm, two on two sprays in five that does not face the sky; twice as thick at 1:100, none beyond.", de: "Eine Reihe kugeliger Pollenzapfen von 4 bis 6 mm unter einem Seitentrieb, als eine Schnur von 26 mal 4 cm gezeichnet, zwei an zwei von fünf Zweigen, die nicht zum Himmel weisen; bei 1:100 doppelt so dick, darüber keine." }),
    part("flush", { en: "Young shoots", de: "Neutriebe" }, "base", 12, at("flush"), { en: "The soft young end of six sprays in ten, a small feather in yellow-green that carries the tip on, at 1:50 to 1:200; at 1:500 the lighter colour of the sunlit masses.", de: "Das weiche junge Ende von sechs von zehn Zweigen, eine kleine Feder in Gelbgrün, die die Spitze fortsetzt, bei 1:50 bis 1:200; bei 1:500 die hellere Farbe der besonnten Massen." }, "needles-sun"),
    part("arils", { en: "Seeds and arils", de: "Samen und Samenmäntel" }, "centre", 1.2, at("arils"), { en: "An aril is a scarlet cup of 1.1 cm, 0.2 mm on paper at 1:50, under the printable feature. Drawn is a side shoot with its three to five arils as one red ball of 7 cm, three on two sprays in five of the faces and lower rims; at 1:100 three balls of 12 cm, at 1:200 three of 22 cm on every second spray; at 1:500 none. The unripe seeds are the same balls, smaller and green.", de: "Ein Samenmantel ist ein scharlachroter Becher von 1,1 cm, bei 1:50 auf dem Papier 0,2 mm, unter der druckbaren Grösse. Gezeichnet ist ein Seitentrieb mit seinen drei bis fünf Samenmänteln als eine rote Kugel von 7 cm, drei an zwei von fünf Zweigen der Flanken und unteren Ränder; bei 1:100 drei Kugeln von 12 cm, bei 1:200 drei von 22 cm an jedem zweiten Zweig; bei 1:500 keine. Die unreifen Samen sind dieselben Kugeln, kleiner und grün." }),
    part("old-needles", { en: "Yellowing old needles", de: "Vergilbende alte Nadeln" }, "centre", 4, at("old"), { en: "Small yellow feathers on one in seven of the shaded sprays at 1:50 and 1:100.", de: "Kleine gelbe Federn an jedem siebten der beschatteten Zweige bei 1:50 und 1:100." }, "needles-shade"),
    part("needle-litter", { en: "Needle litter", de: "Nadelstreu" }, "centre", 25, at("litter"), { en: "Thin patches of fallen needles in the hollow under the dome: seven at 1:50, five at 1:100, three at 1:200, one disc at 1:500.", de: "Dünne Flecken gefallener Nadeln in der Höhlung unter der Kuppel: sieben bei 1:50, fünf bei 1:100, drei bei 1:200, eine Scheibe bei 1:500." }),
    part("snow", { en: "Snow", de: "Schnee" }, "centre", 700, at("snow"), { en: "Drifts on the skyward skin of the dome, 8 to 14 cm deep, wider and fewer with every coarser scale.", de: "Wehen auf der himmelwärts gerichteten Oberfläche der Kuppel, 8 bis 14 cm hoch, mit jedem gröberen Maßstab breiter und weniger." }),
  ],
  stages: [
    { stage: "winter-rest", title: titles["winter-rest"]!, tissues: { bark: look(1), "needles-sun": look(1), "needles-shade": look(1) }, parts: { "pollen-cones": look(1, 0.7, "yew-pollen-bud"), arils: look([1, 0.5, 0.15, 0], 1, "yew-aril"), "needle-litter": look(1, [0.95, 0.88]) }, notes: { en: "Dark dome; closed flower buds in rows under the shoots; the last arils are eaten by birds.", de: "Dunkle Kuppel; geschlossene Blütenknospen in Reihen unter den Trieben; die letzten Samenmäntel werden von Vögeln gefressen." } },
    { stage: "flowering", title: titles.flowering!, tissues: { bark: look(1), "needles-sun": look(1, 1, [SUN, "yew-needles-flower"]), "needles-shade": look(1, 1, [SHADE, "yew-needles-flower-shade"]) }, parts: { "pollen-cones": look(1, [0.7, 1], ["yew-pollen-bud", "yew-pollen"]), "needle-litter": look(1, [0.88, 0.84]) }, notes: { en: "The buds open into creamy yellow pollen cones that dust the dark dome.", de: "Die Knospen öffnen sich zu cremegelben Pollenzapfen, die die dunkle Kuppel bestäuben." } },
    { stage: "new-shoots", title: titles["new-shoots"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, ["yew-needles-flower", "yew-needles-lit"]), "needles-shade": look(1, 1, ["yew-needles-flower-shade", SHADE]) }, parts: { "pollen-cones": look([1, 0], 1, ["yew-pollen", "yew-pollen-spent"]), flush: look([0.4, 1, 1], [0.6, 1]), "needle-litter": look(1, [0.84, 0.8]) }, notes: { en: "Spent pollen cones drop; soft yellow-green shoots push out of the dark foliage.", de: "Verblühte Pollenzapfen fallen; weiche gelbgrüne Triebe schieben aus dem dunklen Laub." } },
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
