/** 🌲️ The seasons of the Scots pine (Pinus sylvestris): `node scots-pine.ts [out.json]` writes `🗂️catalog/🌳️vegetation/scots-pine/🍂️season/🔣️.json`.
 *
 * Evergreen: the needle plates stay; the year shows in the candles that stand on every plate, the sulphur-yellow pollen clusters at their feet, the cones that take two years, and the tan third-year needles shed from inside the plates.
 *
 * @see ./lib.ts — surfaces, swatches
 * @see ../kit/🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, blob, census, cross, DOWN, fruit, local, look, mul, outward, part, rad, readPlant, rnd, SCALES, square, stage, stepped, sway, take, tint, turn, unit, UP, writeSeason, type Dress, type Scale, type Site } from "../kit/🟦️.ts";
import { aimed, hulls, spots, swatches, type Spot } from "./lib.ts";

const plant = readPlant("scots-pine");
const needles = (scale: Scale) => hulls(plant, scale, (s) => s.material.startsWith("pine-needles"));
const q4 = (x: number): number => Math.round(x * 1e4) / 1e4;
const v4 = (p: readonly number[]): [number, number, number] => [q4(p[0]!), q4(p[1]!), q4(p[2]!)];

const tops = (scale: Scale, perM2: number, seed = "candle"): Spot[] => spots(plant, needles(scale), { seed, perM2, least: 1 }).filter((s) => s.normal[1] > -0.2);
const unders = (scale: Scale, perM2: number, seed: string): Spot[] => spots(plant, needles(scale), { seed, perM2 }).filter((s) => s.normal[1] < -0.35);
const flanks = (scale: Scale, perM2: number, seed: string): Spot[] => spots(plant, needles(scale), { seed, perM2 }).filter((s) => Math.abs(s.normal[1]) < 0.45 && s.height < 0.6);

/** 🕯️ Candles: one upright shoot, or with `ring` above 0 a tight cluster of that many as one stepped solid. Every candle runs as far into the needle mass as out of it, so that it rises out of the plate when it is sized about its centre. */
function candles(sites: readonly Spot[], dress: Dress, lengthM: number, radiusM: number, ring: number): VolumeSolid[] {
  return sites.flatMap((site, i) => {
    const frame = plant.frames[site.bone]!;
    const d = unit(add(mul(UP, 0.85), add(mul(site.normal, 0.3), mul(outward(plant, site.p), 0.12))));
    const foot = add(site.p, mul(site.normal, radiusM));
    const length = lengthM * (0.6 + 0.8 * rnd(`${site.key}/len`));
    const id = String(i + 1).padStart(4, "0");
    const shoot = (name: string, to: readonly number[], r: number) => ({ id: `${name}-${id}`, bone: site.bone, material: dress.material, role: "body" as const, tone: dress.tone, kind: "capsule" as const, p0: v4(local(frame, add(foot, mul(add(to as [number, number, number], mul(foot, -1)), -1)))), p1: v4(local(frame, to as [number, number, number])), r0: q4(r), r1: q4(r) });
    if (ring === 0) return [shoot(dress.prefix, add(foot, mul(d, length + radiusM)), radiusM)];
    const lay = turn(d, square(d, outward(plant, site.p)), rad(15 + 7 * sway(`${site.key}/tilt`)));
    return [{ ...shoot(dress.prefix, add(foot, mul(lay, length + radiusM)), radiusM), repeat: stepped(frame, ring, foot, d, (2 * Math.PI) / ring) }];
  });
}

const pale = { material: "pine-candle", tone: 0.7 };
const sulphur = { material: "pine-pollen-cone", tone: 0.8 };
const cone = { material: "pine-cone", tone: 0.42 };
const old = { material: "pine-cone-old", tone: 0.42 };
const tan = { material: "pine-needles-tan", tone: 0.62 };
const white = { material: "pine-snow", tone: 0.96 };

const pollen = (scale: Scale, perM2: number, lengthM: number, widthM: number): VolumeSolid[] => take(tops(scale, perM2), 0.37, "chance", { seed: "pollen" }).map((s, i) => blob(plant, s.bone, add(s.p, mul(UP, lengthM * 0.2)), unit(add(UP, mul(s.normal, 0.3))), outward(plant, s.p), [lengthM / 2, widthM / 2, widthM / 2], { ...sulphur, prefix: "pollen" }, i + 1));
const coneSites = (scale: Scale, perM2: number): Site[] => flanks(scale, perM2, "cone").map((s) => aimed(s, unit(add(add(mul(outward(plant, s.p), 0.5), mul(s.normal, 0.4)), mul(DOWN, 0.75)))));
const cones = (scale: Scale, perM2: number, dress: Dress, sizeM: number, widthM: number): VolumeSolid[] => fruit(plant, scale, coneSites(scale, perM2), { ...dress, form: "cone", sizeM, widthM, ridges: scale === 50 ? 3 : 0, hang: 0.15, stalkM: 0 });
const shed = (scale: Scale, perM2: number, lengthM: number, widthM: number): VolumeSolid[] => unders(scale, perM2, "tan").map((s, i) => {
  const d = unit(add(mul(DOWN, 0.8), mul(outward(plant, s.p), 0.5 * sway(`${s.key}/out`))));
  return blob(plant, s.bone, add(s.p, mul(d, lengthM * 0.25)), d, outward(plant, s.p), [lengthM / 2, widthM / 2, widthM / 2], { ...tan, prefix: "tan" }, i + 1);
});
/** ❄️ Snow lying on the plates: flat drifts on their upward faces, which close to a blanket. */
const caps = (scale: Scale, perM2: number, sizeM: number, depthM: number): VolumeSolid[] => spots(plant, needles(scale), { seed: "snow", perM2, least: 2 }).filter((s) => s.normal[1] > 0.4).map((s, i) => {
  const across = unit(cross(s.normal, UP));
  const size = sizeM * (0.7 + 0.6 * rnd(`${s.key}/size`));
  return blob(plant, s.bone, add(s.p, mul(s.normal, depthM * 0.35)), cross(across, s.normal), s.normal, [size * 0.5, depthM, size * 0.6], { ...white, prefix: "snow" }, i + 1);
});

const parts = [
  part("candles", { en: "Candles on the plates", de: "Kerzen auf den Platten" }, "centre", 30, {
    50: candles(tops(50, 1.2), { ...pale, prefix: "candle" }, 0.13, 0.011, 3),
    100: candles(tops(100, 0.8), { ...pale, prefix: "candle" }, 0.12, 0.011, 3),
    200: candles(tops(200, 0.5), { ...pale, prefix: "candle" }, 0.17, 0.02, 0),
  }, { en: "1:50: on the upper side and the flanks of every plate tight clusters of three upright shoots of 8 to 18 cm, 22 mm thick, each standing for the candles of about a square metre of plate; 1:100: half as many at 22 mm; 1:200: single candles of 17 cm raised to 40 mm; 1:500: below the printable feature.", de: "1:50: auf der Oberseite und den Flanken jeder Platte enge Gruppen aus drei aufrechten Trieben von 8 bis 18 cm, 22 mm dick, jede für die Kerzen von etwa einem Quadratmeter Platte; 1:100: halb so viele mit 22 mm; 1:200: einzelne Kerzen von 17 cm, auf 40 mm angehoben; 1:500: unter der druckbaren Grösse." }, "needles-sun"),
  part("pollen-cones", { en: "Sulphur-yellow pollen clusters", de: "Schwefelgelbe Pollenzapfen-Büschel" }, "centre", 2, {
    50: pollen(50, 1.2, 0.045, 0.03),
    100: pollen(100, 0.8, 0.045, 0.03),
  }, { en: "1:50: the dense cluster of 6 to 8 mm pollen cones at the foot of every third candle cluster as one ovoid of 45 by 30 mm; 1:100: raised to 45 by 30 mm; 1:200 and 1:500: below the printable feature. The red female conelets of 5 mm at the candle tips are below the printable feature at every scale.", de: "1:50: das dichte Büschel aus 6 bis 8 mm grossen Pollenzapfen am Fuss jeder dritten Kerzengruppe als ein Eikörper von 45 auf 30 mm; 1:100: auf 45 auf 30 mm angehoben; 1:200 und 1:500: unter der druckbaren Grösse. Die roten weiblichen Zäpfchen von 5 mm an den Kerzenspitzen liegen in jedem Massstab unter der druckbaren Grösse." }, "needles-sun"),
  part("cones", { en: "Cones of the plates", de: "Zapfen der Platten" }, "base", 6, {
    50: cones(50, 0.33, { ...cone, prefix: "cone" }, 0.05, 0.03),
    100: cones(100, 0.26, { ...cone, prefix: "cone" }, 0.055, 0.032),
    200: cones(200, 0.16, { ...cone, prefix: "cone" }, 0.07, 0.042),
  }, { en: "1:50: ovoid cones of 5 by 3 cm with three rows of scales, pointing back and down from the flanks of the plates; 1:100: smooth cones; 1:200: fewer, raised to 7 by 4.2 cm; 1:500: below the printable feature.", de: "1:50: eiförmige Zapfen von 5 auf 3 cm mit drei Schuppenreihen, die von den Flanken der Platten nach hinten unten zeigen; 1:100: glatte Zapfen; 1:200: weniger, auf 7 auf 4,2 cm angehoben; 1:500: unter der druckbaren Grösse." }, "needles-sun"),
  part("old-cones", { en: "Open grey cones of last year", de: "Offene graue Zapfen des Vorjahres" }, "base", 4, {
    50: cones(50, 0.33, { ...old, prefix: "old-cone" }, 0.054, 0.033),
    100: cones(100, 0.26, { ...old, prefix: "old-cone" }, 0.059, 0.035),
    200: cones(200, 0.16, { ...old, prefix: "old-cone" }, 0.075, 0.046),
  }, { en: "The same cones once the next crop swells: same places, a few millimetres larger, so that the change of a stage shows nothing; they drop over the summer and uncover the green cones growing in their place.", de: "Dieselben Zapfen, sobald der nächste Behang schwillt: gleiche Orte, wenige Millimeter grösser, damit der Phasenwechsel nichts zeigt; sie fallen im Sommer und geben die grünen Zapfen frei, die an ihrer Stelle wachsen." }, "needles-sun"),
  part("shed-needles", { en: "Tan third-year needles inside the plates", de: "Lohfarbene dreijährige Nadeln im Inneren der Platten" }, "centre", 8, {
    50: shed(50, 0.5, 0.1, 0.045),
    100: shed(100, 0.4, 0.12, 0.055),
    200: shed(200, 0.4, 0.16, 0.08),
  }, { en: "1:50: brushes of yellowed needle pairs as hanging ovoids of 10 by 4.5 cm on the underside of the plates; 1:100: 12 by 5.5 cm; 1:200: 16 by 8 cm; 1:500: below the printable feature, the tan tint of the shade needles carries it.", de: "1:50: Pinsel vergilbter Nadelpaare als hängende Eikörper von 10 auf 4,5 cm an der Unterseite der Platten; 1:100: 12 auf 5,5 cm; 1:200: 16 auf 8 cm; 1:500: unter der druckbaren Grösse, der lohfarbene Ton der Schattennadeln trägt es." }, "needles-shade"),
  part("snow", { en: "Snow on the plates", de: "Schnee auf den Platten" }, "centre", 260, {
    50: caps(50, 1.5, 0.55, 0.045),
    100: caps(100, 1, 0.7, 0.055),
    200: caps(200, 0.6, 0.9, 0.07),
    500: caps(500, 0.45, 1.2, 0.12),
  }, { en: "Flat drifts on the upward faces of the plates, which close to a blanket; the flanks and undersides stay dark: 1:50 about 55 cm across and 9 cm deep; 1:100: 70 cm; 1:200: 90 cm; 1:500: 1.2 m.", de: "Flache Wehen auf den nach oben gewandten Flächen der Platten, die sich zu einer Decke schliessen; Flanken und Unterseiten bleiben dunkel: 1:50 etwa 55 cm breit und 9 cm tief; 1:100: 70 cm; 1:200: 90 cm; 1:500: 1,2 m." }),
];

const plates = (material: string): string[] => [...new Set(SCALES.flatMap((s) => {
  const r = plant.asset.representations[`${s}`];
  return r.status !== "authored" ? [] : Object.values(r.geometry).flatMap((shapes) => (shapes as readonly { id: string; role: string; material?: string }[]).filter((x) => x.role === "body" && x.material === material).flatMap((x) => [`${x.id}-arcs`, `${x.id}-leaves`, `${x.id}-fine`]));
}))];

const season: Season = {
  asset: "scots-pine",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Organs placed on the true surfaces of the needle plates and tuned by eye against the descriptions of Pinus sylvestris in the habitat calendar (German Wikipedia: Waldkiefer; baumkunde.de; Thünen Institute phenology).", de: "Organe auf den wahren Oberflächen der Nadelplatten platziert und nach Augenmass an den Beschreibungen von Pinus sylvestris im Standortkalender abgestimmt (deutsche Wikipedia: Waldkiefer; baumkunde.de; Phänologie des Thünen-Instituts)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature Scots pine (Pinus sylvestris) of about 22 m: a straight, bare bole with grey-brown plated bark below and thin, flaking orange bark above, carrying a high, flat-topped, irregular crown of horizontal needle plates on a few widely spaced limbs; dead branch stubs remain on the lower bole.", de: "Eine ausgewachsene Waldkiefer (Pinus sylvestris) von etwa 22 m: ein gerader, astfreier Schaft mit graubrauner Plattenborke unten und dünner, abblätternder orangefarbener Spiegelrinde oben trägt eine hohe, abgeflachte, unregelmässige Krone aus waagrechten Nadelplatten an wenigen, weit gestellten Ästen; am unteren Schaft bleiben tote Aststummel." },
  materials: [
    tint("pine-needles-winter", { en: "Dull grey-green winter needles", de: "Stumpfe, graugrüne Winternadeln" }, "#5a705d"),
    tint("pine-needles-fresh", { en: "Fresh blue-green needles", de: "Frische, blaugrüne Nadeln" }, "#5f866b"),
    tint("pine-needles-inner", { en: "Shade needles with tan old ones", de: "Schattennadeln mit lohfarbenen alten" }, "#5c6c53"),
    tint("pine-needles-tan", { en: "Yellow to tan third-year needles", de: "Gelbe bis lohfarbene dreijährige Nadeln" }, "#b6985a"),
    tint("pine-needles-dry", { en: "Needles greying in drought", de: "Bei Trockenheit vergrauende Nadeln" }, "#868558"),
    tint("pine-candle", { en: "Pale brown candle", de: "Hellbraune Kerze" }, "#b39a74"),
    tint("pine-candle-green", { en: "Light green candle with needle tips", de: "Hellgrüne Kerze mit Nadelspitzen" }, "#9db36c"),
    tint("pine-pollen-cone", { en: "Sulphur-yellow pollen cones", de: "Schwefelgelbe Pollenzapfen" }, "#d4bf4e"),
    tint("pine-pollen-spent", { en: "Spent brown pollen cones", de: "Verblühte braune Pollenzapfen" }, "#a68654"),
    tint("pine-cone-green", { en: "Green cone of the second year", de: "Grüner Zapfen im zweiten Jahr" }, "#6f8a52"),
    tint("pine-cone", { en: "Grey-brown ripe cone", de: "Graubrauner reifer Zapfen" }, "#87735c", { emissivity: 0.95 }),
    tint("pine-cone-old", { en: "Grey open cone", de: "Grauer offener Zapfen" }, "#86796b", { emissivity: 0.95 }),
    tint("pine-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "pine-bark-lower": "#6f645a", "pine-bark-upper": "#bb8151", "pine-wood": "#d9bd8b", "pine-needles-sun": "#5b7d63", "pine-needles-shade": "#466251" },
  tissues: [
    { id: "sun-needles", title: { en: "Sun needles of the plates", de: "Sonnennadeln der Platten" }, materials: ["pine-needles-sun"], strokes: plates("pine-needles-sun"), pivot: "centre" },
    { id: "shade-needles", title: { en: "Shade needles of the plates", de: "Schattennadeln der Platten" }, materials: ["pine-needles-shade"], strokes: plates("pine-needles-shade"), pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { "sun-needles": look(1, 1, ["pine-needles-sun", "pine-needles-winter"]), "shade-needles": look(1, 1, ["pine-needles-inner", "pine-needles-shade"]) }, { cones: look(1), "shed-needles": look([1, 0], 1) }, { en: "Dull grey-green plates with grey-brown cones; the last tan needles drop.", de: "Stumpfe, graugrüne Platten mit graubraunen Zapfen; die letzten lohfarbenen Nadeln fallen." }),
    stage(plant, "candles", { "sun-needles": look(1, 1, ["pine-needles-winter", "pine-needles-sun"]), "shade-needles": look(1) }, { cones: look(1, 1, ["pine-cone", "pine-cone-old"]), candles: look([0.6, 1], [0.2, 0.85]) }, { en: "Pale brown candles rise on every plate above the old needle brushes.", de: "Hellbraune Kerzen steigen auf jeder Platte über die alten Nadelpinsel." }),
    stage(plant, "flowering", { "sun-needles": look(1, 1, "pine-needles-sun"), "shade-needles": look(1, 1, "pine-needles-shade") }, { cones: look(1, 1, "pine-cone-old"), candles: look(1, [0.85, 1.15], ["pine-candle", "pine-candle-green"]), "pollen-cones": look([0.4, 1], [0.8, 1], ["pine-pollen-cone", "pine-pollen-spent"]) }, { en: "Sulphur-yellow pollen clusters at the feet of the candles shed and turn brown; the candles lengthen and green.", de: "Schwefelgelbe Pollenbüschel am Fuss der Kerzen stäuben und werden braun; die Kerzen strecken sich und ergrünen." }),
    stage(plant, "full-foliage", { "sun-needles": look(1, 1, ["pine-needles-sun", "pine-needles-fresh"]), "shade-needles": look(1) }, { "old-cones": look([1, 0]), cones: look([0.2, 1], 1, "pine-cone-green"), candles: look([1, 0], [1.15, 1.25], ["pine-candle-green", "pine-needles-fresh"]), "pollen-cones": look([1, 0], 1, "pine-pollen-spent") }, { en: "The new needle pairs are full grown and fresh blue-green; green cones swell where the old ones drop.", de: "Die neuen Nadelpaare sind ausgewachsen und frisch blaugrün; grüne Zapfen schwellen, wo die alten fallen." }),
    stage(plant, "needle-shed", { "sun-needles": look(1, 1, ["pine-needles-fresh", "pine-needles-sun"]), "shade-needles": look(1, 1, ["pine-needles-shade", "pine-needles-inner"]) }, { cones: look(1, 1, ["pine-cone-green", "pine-cone"]), "shed-needles": look([0, 1], [0.7, 1]) }, { en: "Third-year needles deep inside the plates turn yellow to tan and drop; the cones turn grey-brown.", de: "Die dreijährigen Nadeln tief in den Platten werden gelb bis lohfarben und fallen; die Zapfen werden graubraun." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow caps on the plates; the undersides stay dark.", de: "Schneehauben auf den Platten; die Unterseiten bleiben dunkel." } },
    drought: { tissues: { "sun-needles": { share: 1, size: 0.97, material: "pine-needles-dry" }, "shade-needles": { share: 1, size: 0.92, material: "pine-needles-dry" } }, parts: [], notes: { en: "The older needle years are shed early from inside; the plates thin and grey.", de: "Die älteren Nadeljahrgänge fallen früh von innen; die Platten lichten sich und vergrauen." } },
  },
  swatches: swatches({ "pine-bark-lower": "dark", "pine-bark-upper": "brown", "pine-wood": "yellow", "pine-needles-sun": "green", "pine-needles-shade": "green", "pine-needles-winter": "green", "pine-needles-fresh": "green", "pine-needles-inner": "green", "pine-needles-tan": "yellow", "pine-needles-dry": "brown", "pine-candle": "brown", "pine-candle-green": "fresh", "pine-pollen-cone": "yellow", "pine-pollen-spent": "brown", "pine-cone-green": "fresh", "pine-cone": "brown", "pine-cone-old": "dark", "pine-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
