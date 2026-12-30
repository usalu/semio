/** 🪻️ The seasons of the English lavender (Lavandula angustifolia): `node lavender-bush.ts [out.json]` writes `🗂️catalog/🌳️vegetation/lavender-bush/🍂️season/🔣️.json`.
 *
 * A clipped grey cushion through the winter, pale silver shoot tips in spring, stalks that rise out of the cushion with green-grey bud spikes and colour violet, the authored July flower, calyces fading to grey-brown on straw stalks, and the cut back hemisphere.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../../report-m12.md — sources and decisions
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blob, census, GOLDEN, look, mix, mul, part, readPlant, rnd, SCALES, snow, stage, sway, tint, unit, UP, writeSeason, type Mass, type Scale, type Vec } from "../kit/🟦️.ts";
import { baseOf, surface, swatchTable } from "./common.ts";

const plant = readPlant("lavender-bush", { wood: ["lavender-bark", "lavender-flower"], foliage: ["lavender-leaf"] });
const HEART: Vec = [0, 0.1, 0];

/** 🤏️ A lobe of the cushion as the season transform resizes it about its base. */
const shrunk = (m: Mass, size: number): Mass => {
  const volume = plant.asset.volumes["50"];
  const solid = SCALES.flatMap((s) => { const v = plant.asset.volumes[`${s}`]; return v.status === "authored" ? v.body : []; }).find((s) => s.id === m.id && s.bone === m.bone && Math.abs((s.kind === "ellipsoid" ? s.radii[0] : 0) - m.radii[0]) < 1e-6) ?? (volume.status === "authored" ? volume.body.find((s) => s.id === m.id) : undefined);
  if (solid === undefined) return m;
  const pivot = baseOf(plant, solid);
  return { ...m, centre: add(pivot, mul(add(m.centre, mul(pivot, -1)), size)), radii: mul(m.radii, size) };
};

/** 🌱️ Shoot tips: `count` upright spindles of `lengthM` on a golden spiral over the cushion as it stands half-way through its spring growth, rooted `rootM` below that surface so that they hang on the clipped cushion and are closed in by the full one. */
function shootTips(scale: Scale, count: number, lengthM: number, widthM: number, rootM: number): VolumeSolid[] {
  const masses = plant.levels[scale].masses.map((m) => shrunk(m, 0.93));
  const solids: VolumeSolid[] = [];
  for (let i = 0; i < count; i++) {
    const polar = Math.acos(1 - ((i + 0.5) / count) * 1.12);
    const turnAt = i * GOLDEN + sway(`tip/${i}/turn`) * 0.25;
    const d: Vec = [Math.sin(polar) * Math.cos(turnAt), Math.cos(polar), Math.sin(polar) * Math.sin(turnAt)];
    const hit = surface(masses, HEART, d);
    if (hit === undefined || hit.p[1] < 0.05 || d[1] < -0.05) continue;
    const length = lengthM * (0.7 + 0.6 * rnd(`tip/${i}/length`));
    const up = unit(add(mix(d, UP, 0.45), [sway(`tip/${i}/x`) * 0.25, 0, sway(`tip/${i}/z`) * 0.25]));
    solids.push(blob(plant, hit.mass.bone, add(hit.p, mul(up, length / 2 - rootM)), up, d, [length / 2, widthM / 2, widthM / 2], { material: "lavender-leaf-young", tone: 0.78, prefix: "tip" }, solids.length + 1));
  }
  return solids;
}

/** 🌾️ The stalks and spikes of the plant once more as a part, a stalk and its spike one organ: a part organ is resized about the point where it stands in the cushion, so it rises from its foot, which the authored organs (resized about their point nearest the bone axis) do not. */
const rising = (scale: Scale): VolumeSolid[] => {
  const volume = plant.asset.volumes[`${scale}`];
  return (volume.status === "authored" ? volume.body : []).filter((s) => s.material === "lavender-flower").map((s) => ({ ...s, id: `rising-${s.id}`, tags: [`organ-${s.id.replace(/^(stalk|spike)-/, "s")}`], material: "lavender-bud", slender: true }));
};

const lobes = (scale: Scale) => plant.levels[scale].masses.filter((m) => !m.id.startsWith("tuft-") || m.centre[1] > 0.25);
const white = { material: "lavender-snow", tone: 0.96, prefix: "snow" };

const parts = [
  part("shoot-tips", { en: "Pale new shoot tips", de: "Helle neue Triebspitzen" }, "base", 0.12, {
    50: shootTips(50, 220, 0.09, 0.02, 0.05),
    100: shootTips(100, 70, 0.105, 0.03, 0.055),
  }, { en: "1:50: about 200 shoot tips of 3 to 6 cm, 2 cm across with their leaves, upright over the whole cushion and rooted 3.5 cm in it; 1:100: 70 tips drawn 4 to 8 cm by 3 cm; 1:200 and 1:500: a tip of 2 cm lies below the printable 30 and 75 mm, the new growth shows as the paler colour of the cushion.", de: "1:50: etwa 200 Triebspitzen von 3 bis 6 cm, mit ihren Blättern 2 cm breit, aufrecht über das ganze Polster; 1:100: 70 Spitzen, 4 bis 8 cm auf 3 cm gezeichnet; 1:200 und 1:500: eine Spitze von 2 cm liegt unter den druckbaren 30 und 75 mm, der Neuaustrieb zeigt sich als hellere Farbe des Polsters." }, "leaf-cushion"),
  part("rising-stalks", { en: "Rising flower stalks with bud spikes", de: "Schiebende Blütenstiele mit Knospenähren" }, "base", 0.25, Object.fromEntries(SCALES.map((s) => [s, rising(s)])), { en: "The stalks and spikes of the plant at every scale (55, 25, 15 organs and the five tufts of 1:500), each stalk with its spike one organ that rises from its foot in the cushion.", de: "Die Stiele und Ähren der Pflanze in jedem Massstab (55, 25, 15 Organe und die fünf Büschel von 1:500), jeder Stiel mit seiner Ähre ein Organ, das von seinem Fuss im Polster aus aufsteigt." }, "flower-spikes"),
  part("snow-cap", { en: "Snow on the cushion", de: "Schnee auf dem Polster" }, "base", 6, {
    50: snow(plant, 50, { ...white, on: [], masses: lobes(50), depthM: 0.035 }),
    100: snow(plant, 100, { ...white, on: [], masses: lobes(100), depthM: 0.04 }),
    200: snow(plant, 200, { ...white, on: [], masses: lobes(200), depthM: 0.045 }),
    500: snow(plant, 500, { ...white, on: [], masses: plant.levels[500].masses, depthM: 0.075 }),
  }, { en: "A cap on every lobe of the cushion and on its upper tufts, 3.5 cm proud at 1:50, 4 cm at 1:100, 4.5 cm at 1:200; 1:500: one cap raised to the printable 75 mm.", de: "Eine Haube auf jedem Lappen des Polsters und auf seinen oberen Büscheln, 3,5 cm überstehend bei 1:50, 4 cm bei 1:100, 4,5 cm bei 1:200; 1:500: eine Haube, auf die druckbaren 75 mm angehoben." }),
];

const gone = { spikes: look(0), "spike-tufts": look(0) };
const cushion = (size: number | readonly [number, number], tufts: number | readonly [number, number], material?: string | readonly [string, string]) => ({ cushion: look(1, size, material), tufts: look(1, tufts, material) });

const season: Season = {
  asset: "lavender-bush",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoot tips placed on the surface of the authored cushion, the stalks rise with their spikes as whole organs from their feet; sizes and colours after descriptions of Lavandula angustifolia (sources in the ticket report of modeller m12).", de: "Triebspitzen auf die Oberfläche des gezeichneten Polsters gesetzt, die gezeichneten Stiele schieben mit ihren Ähren als ganze Organe; Masse und Farben nach Beschreibungen von Lavandula angustifolia (Quellen im Ticketbericht von Modellierer m12)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature English lavender (Lavandula angustifolia): a dense, grey-green cushion of linear leaves 0.80 m across and 0.38 m high on a woody root crown, which in summer carries about fifty-five slender flower stalks with violet spikes up to 0.60 m; the evergreen subshrub of herb gardens, gravel beds and Mediterranean plantings.", de: "Ein ausgewachsener Echter Lavendel (Lavandula angustifolia): ein dichtes, graugrünes Polster aus linealen Blättern, 0,80 m breit und 0,38 m hoch, auf einem verholzten Wurzelhals, das im Sommer etwa fünfundfünfzig schlanke Blütenstiele mit violetten Ähren bis 0,60 m trägt; der immergrüne Halbstrauch der Kräutergärten, Kiesbeete und mediterranen Pflanzungen." },
  materials: [
    tint("lavender-leaf-young", { en: "Silver-green young lavender shoots", de: "Silbergrüne junge Lavendeltriebe" }, "#a9b5a0", { solarAbsorptivity: 0.42 }),
    tint("lavender-leaf-winter", { en: "Dull grey winter lavender leaves", de: "Stumpfgraue winterliche Lavendelblätter" }, "#878c80", { solarAbsorptivity: 0.52 }),
    tint("lavender-leaf-dry", { en: "Rolled grey lavender leaves in drought", de: "Eingerollte graue Lavendelblätter bei Trockenheit" }, "#9a9a86", { solarAbsorptivity: 0.48 }),
    tint("lavender-bud", { en: "Green-grey bud spikes", de: "Grüngraue Knospenähren" }, "#8b9588", { solarAbsorptivity: 0.55 }),
    tint("lavender-flower-late", { en: "Fading grey-violet spikes", de: "Verblassende grauviolette Ähren" }, "#7a6e96", { solarAbsorptivity: 0.6 }),
    tint("lavender-seed", { en: "Grey-brown dry calyces", de: "Graubraune trockene Kelche" }, "#8b7c6c", { solarAbsorptivity: 0.6 }),
    tint("lavender-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "lavender-leaf": "#8c9a84", "lavender-flower": "#6d5da3", "lavender-bark": "#7d6e5f", "lavender-wood": "#a9a57e" },
  tissues: [
    { id: "cushion", title: { en: "Lobes of the leaf cushion", de: "Lappen des Blattpolsters" }, materials: ["lavender-leaf"], ids: ["lobe-", "cushion"], strokes: ["leaf-mark"], pivot: "base" },
    { id: "tufts", title: { en: "Leaf tufts on the cushion", de: "Blattbüschel auf dem Polster" }, materials: ["lavender-leaf"], ids: ["tuft-"], pivot: "base" },
    { id: "spikes", title: { en: "Flower stalks with their spikes", de: "Blütenstiele mit ihren Ähren" }, materials: ["lavender-flower"], ids: ["stalk-", "spike-"], strokes: ["stalk-"], pivot: "base" },
    { id: "spike-tufts", title: { en: "Tufts of flower spikes", de: "Büschel von Blütenähren" }, materials: ["lavender-flower"], ids: ["flower-tuft-"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { ...cushion(0.86, 0.72, ["lavender-leaf", "lavender-leaf-winter"]), ...gone }, { "snow-cap": look(0, 0.86) }, { en: "The clipped cushion dulls to grey through the winter; no stalks.", de: "Das geschnittene Polster wird über den Winter stumpfgrau; keine Stiele." }),
    stage(plant, "new-growth", { ...cushion([0.86, 1], [0.72, 1], ["lavender-leaf-winter", "lavender-leaf"]), ...gone }, { "shoot-tips": look([0, 0, 0.5, 1], [0.7, 1]), "snow-cap": look(0, 0.93) }, { en: "Pale silver-green tips sprout all over the cushion, which lightens and swells to its full size.", de: "Helle, silbergrüne Spitzen sprießen über das ganze Polster, das heller wird und zu seiner vollen Grösse anschwillt." }),
    stage(plant, "flower-stalks", { ...cushion(1, 1), ...gone }, { "rising-stalks": look([0, 0.7, 1, 1], [0.62, 1], ["lavender-bud", "lavender-flower"]), "shoot-tips": look(1, [1, 0.7], ["lavender-leaf-young", "lavender-leaf"]), "snow-cap": look(0, 1) }, { en: "Stalk after stalk rises out of the cushion and lengthens; the tight green-grey bud spikes colour violet while the shoot tips merge into the cushion.", de: "Stiel um Stiel schiebt aus dem Polster und streckt sich; die dichten, grüngrauen Knospenähren färben sich violett, während die Triebspitzen im Polster aufgehen." }),
    stage(plant, "flowering", { cushion: look(1), tufts: look(1), spikes: look(1, 1, ["lavender-flower", "lavender-flower-late"]), "spike-tufts": look(1, 1, ["lavender-flower", "lavender-flower-late"]) }, { "shoot-tips": look([1, 0, 0], 0.7, "lavender-leaf") }, { en: "The authored plant: violet-blue spikes fan out over the grey-green cushion.", de: "Die gezeichnete Pflanze: violettblaue Ähren fächern über dem graugrünen Polster auf." }),
    stage(plant, "seed-heads", { cushion: look(1), tufts: look(1), spikes: look([1, 0.85], 1, ["lavender-flower-late", "lavender-seed"]), "spike-tufts": look(1, 1, ["lavender-flower-late", "lavender-seed"]) }, {}, { en: "The corollas drop, the calyces fade to grey-brown on drying stalks; a few stalks break.", de: "Die Kronen fallen, die Kelche verblassen graubraun auf trocknenden Stielen; einzelne Stiele brechen." }),
    stage(plant, "pruned", { ...cushion(0.86, 0.72), ...gone }, { "snow-cap": look(0, 0.86) }, { en: "Stalks and a third of the shoots are cut: a neat, smaller hemisphere.", de: "Stiele und ein Drittel der Triebe sind geschnitten: eine ordentliche, kleinere Halbkugel." }),
  ],
  weather: {
    snow: { tissues: { spikes: { share: 0.7, size: 1 }, "spike-tufts": { share: 1, size: 0.85 } }, parts: ["snow-cap"], notes: { en: "Snow caps the lobes of the cushion; of the stalks that still stand a third is pressed down.", de: "Schnee liegt als Haube auf den Lappen des Polsters; von den noch stehenden Stielen wird ein Drittel niedergedrückt." } },
    drought: { tissues: { cushion: { share: 1, size: 0.97, material: "lavender-leaf-dry" }, tufts: { share: 1, size: 0.9, material: "lavender-leaf-dry" }, spikes: { share: 1, size: 1, material: "lavender-seed" }, "spike-tufts": { share: 1, size: 1, material: "lavender-seed" } }, parts: [], notes: { en: "The leaves roll and grey, the spikes brown early; the plant itself endures.", de: "Die Blätter rollen sich ein und werden grau, die Ähren bräunen früh; die Pflanze selbst hält durch." } },
  },
  swatches: swatchTable({
    "lavender-leaf": ["sap-green", "visor", "grass", "black", "teal-flat"],
    "lavender-flower": ["ultramarine", "magenta", "sky", "black", "burnt-orange-flat"],
    "lavender-bark": ["sepia", "hull", "shade", "black", "brown-black"],
    "lavender-wood": ["yellow-ochre", "hull-lift", "shade", "black", "mustard-flat"],
    "lavender-leaf-young": ["sap-green-pale", "holo", "grass", "white", "mustard-flat"],
    "lavender-leaf-winter": ["neutral-tint-pale", "visor", "grass", "tone-light", "teal-flat"],
    "lavender-leaf-dry": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard-flat"],
    "lavender-bud": ["ultramarine-pale", "hull-lift", "sky", "tone-light", "teal-flat"],
    "lavender-flower-late": ["ultramarine-pale", "magenta", "sky", "tone-dark", "burnt-orange-flat"],
    "lavender-seed": ["burnt-sienna-pale", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "lavender-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
