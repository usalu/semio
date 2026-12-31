/** 🏔️ The seasons of the Atlas cedar (Cedrus atlantica): the silvery spring flush at the plate edges, the summer needle fall, the upright pollen cones of autumn, the barrel cones that stand two years on the plates and break up there, their spindles, and snow on the plates.
 *
 * `node atlas-cedar.ts [out.json]` writes `🍂️season/🔣️.json` of the plant.
 *
 * @see ./conifer.ts — places on the skin of the crown
 * @see https://www.conifers.org/pi/Cedrus_atlantica.php — needles 1–2.5 cm, cones 5–8 cm, pollen cones 3–5 cm in autumn
 * @see https://de.wikipedia.org/wiki/Atlas-Zeder — Zapfenzerfall am Baum, Spindel bleibt stehen
 */
import { strewn } from "../r4/crown.ts";
import { SCALES, add, census, cross, look, mul, part, readPlant, tint, unit, writeSeason, type Scale } from "../kit/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { aimed, apart, between, blobsOn, conesOn, shootsOn, snowOn, some, spots, stageTitles, swatchesFor } from "./conifer.ts";

const plant = readPlant("atlas-cedar");
const titles = stageTitles(plant);
const [SUN, SHADE] = ["cedar-needles-sun", "cedar-needles-shade"];
const C = { sun: "#6b897f", shade: "#46605a", flush: "#a6beb3", lit: "#84a196", pollenGreen: "#a8b57d", pollen: "#c8a85e", spent: "#876845", coneGreen: "#93a47a", conePurple: "#897987", coneBrown: "#8a694a", spindle: "#6d5947", straw: "#a9a068", litter: "#9b8257", snow: "#f1f4f7", dry: "#86927b" };

const count: Record<Scale, { cones: number; pollen: number; flush: number; spindles: number; old: number }> = { 50: { cones: 80, pollen: 220, flush: 170, spindles: 50, old: 70 }, 100: { cones: 64, pollen: 150, flush: 170, spindles: 30, old: 36 }, 200: { cones: 40, pollen: 0, flush: 0, spindles: 0, old: 0 }, 500: { cones: 0, pollen: 0, flush: 0, spindles: 0, old: 0 } };
const made = Object.fromEntries(SCALES.map((scale) => {
  const k = Math.sqrt(scale / 50);
  const big = scale === 200 ? 1.25 : 1;
  const top = spots(plant, scale, { seed: "top", perM2: 40, most: 4000, keep: (s) => s.normal[1] > 0.72 });
  const coneSites = apart(some(top.filter((s) => s.normal[1] > 0.95 && (s.material === SUN || s.exposure > 0.55)), 9999, "cone"), 0.5).slice(0, count[scale].cones);
  const coneSpec = { tone: 0.5, lengthM: 0.125 * big, widthM: 0.047 * big, barrel: 1, ridges: scale === 50 ? 5 : 0, vary: 0.14, sinkM: 0 };
  const stand = (s: (typeof top)[number], shift: number) => { const side = unit(cross(s.normal, [Math.cos(s.n), 0, Math.sin(s.n)])); return aimed({ ...s, p: add(add(s.p, mul(side, shift)), [0, -0.052 * big - shift * 0.25, 0]) }, [0.04 * Math.cos(s.n * 3), 1, 0.04 * Math.sin(s.n * 3)]); };
  const cones = conesOn(plant, scale, coneSites.map((s) => stand(s, 0)), { ...coneSpec, material: "cedar-cone-green", prefix: "cone" });
  const conesYoung = conesOn(plant, scale, coneSites.map((s) => stand(s, 0.075 * big)), { ...coneSpec, material: "cedar-cone-green", prefix: "cone-young" });
  const spindleSites = apart(some(top.filter((s) => s.material === SUN || s.exposure > 0.55), 9999, "spindle"), 0.6).slice(0, count[scale].spindles);
  const spindles = shootsOn(plant, scale, spindleSites, { material: "cedar-spindle", tone: 0.35, prefix: "spindle", lengthM: 0.065 * k, vary: 0.2, r0M: 0.004, r1M: 0.002, lean: 0.05, sinkM: 0.01, slender: true });
  const pollenSites = apart(some(top.filter((s) => s.exposure < 0.62), 9999, "pollen"), scale === 50 ? 0.16 : 0.3).slice(0, count[scale].pollen);
  const pollen = shootsOn(plant, scale, pollenSites, { material: "cedar-pollen", tone: 0.85, prefix: "pollen", lengthM: scale === 50 ? 0.045 : 0.06, vary: 0.25, r0M: 0.0058, r1M: 0.0052, lean: 0.08, root: 1, sinkM: 0, slender: scale !== 50 });
  const rim = spots(plant, scale, { seed: "flush", perM2: 14, most: 1400, flushM: 0.09, keep: (s) => s.normal[1] > -0.35 && (s.normal[1] < 0.6 || s.n % 4 === 0) });
  const flush = blobsOn(plant, scale, some(rim, count[scale].flush, "flush"), { material: "cedar-flush", tone: 0.88, prefix: "flush", lengthM: 0.15 * k, widthM: 0.11 * k, flatM: 0.07 * k, outM: 0, lean: 0.12, aim: [0, 1, 0], vary: 0.35, group: { count: 4, radiusM: 0.1 * k } });
  const under = some(spots(plant, scale, { seed: "old", perM2: 4, most: 400, flushM: 0.06, keep: (s) => s.normal[1] < -0.5 }), count[scale].old, "old");
  const oldNeedles = blobsOn(plant, scale, under, { material: "cedar-needles-old", tone: 0.8, prefix: "old-needles", lengthM: 0.1 * k, widthM: 0.16 * k, flatM: 0.12 * k, outM: 0, vary: 0.3 });
  const [handfuls, needles, leafM, widthM, spreadM] = ({ 50: [90, 16, 0.14, 0.022, 0.75], 100: [56, 11, 0.2, 0.03, 0.8], 200: [26, 8, 0.36, 0.06, 1], 500: [10, 5, 0.8, 0.15, 1.3] } as const)[scale];
  const litter = strewn(plant, scale, { material: "cedar-litter", tone: 0.75, prefix: "litter", radiusM: 4.8, patches: handfuls, leaves: needles, leafM, widthM, spreadM });
  const snow = snowOn(plant, scale, { material: "season-snow", tone: 0.98, prefix: "snow", depthM: scale <= 100 ? 0.1 : scale === 200 ? 0.12 : 0.16, patchM: scale === 50 ? 1.1 : scale === 100 ? 1.4 : scale === 200 ? 2 : 3, perM2: scale === 50 ? 2 : scale === 100 ? 1.6 : 1, maxSlopeDeg: 40, least: 1, most: 400, pick: (solid) => scale > 100 || !solid.id.startsWith("tuft") });
  return [scale, { cones, conesYoung, spindles, pollen, flush, oldNeedles, litter, snow }];
})) as unknown as Record<Scale, Record<string, VolumeSolid[]>>;
const at = (name: string) => Object.fromEntries(SCALES.map((s) => [s, made[s][name]!]));

const season: Season = {
  asset: "atlas-cedar",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Authored with the season kit; every organ stands on the skin of a plate. Dimensions after the Gymnosperm Database and the German Wikipedia (see the habitat references). A cedar cone stands two years: the growing cone of the coming generation is drawn beside the ripening one, 7.5 cm away, and takes its place when the ripe cone has broken up. The tiny female conelets of autumn are below the printable feature at every scale.", de: "Mit dem Jahreszeiten-Baukasten erstellt; jedes Organ steht auf der Oberfläche einer Etage. Maße nach der Gymnosperm Database und der deutschen Wikipedia (siehe Quellen der Standortdatei). Ein Zedernzapfen steht zwei Jahre: Der wachsende Zapfen der kommenden Generation ist 7,5 cm neben dem reifenden gezeichnet und nimmt dessen Platz ein, wenn der reife zerfallen ist. Die winzigen weiblichen Zäpfchen des Herbstes liegen in jedem Maßstab unter dem druckbaren Merkmal." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("cedar-needles-lit", { en: "Plates with the spring flush", de: "Etagen im Frühjahrsaustrieb" }, C.lit),
    tint("cedar-needles-pollen", { en: "Lower plates dusted with pollen", de: "Untere Etagen im Pollenstaub" }, between(C.shade, C.pollen, 0.2)),
    tint("cedar-needles-dry", { en: "Drought-stressed needles", de: "Nadeln unter Trockenstress" }, C.dry),
    tint("cedar-flush", { en: "Young needle tufts", de: "Junge Nadelbüschel" }, C.flush),
    tint("cedar-pollen-green", { en: "Unripe pollen cones", de: "Unreife Pollenzapfen" }, C.pollenGreen),
    tint("cedar-pollen", { en: "Shedding pollen cones", de: "Stäubende Pollenzapfen" }, C.pollen),
    tint("cedar-pollen-spent", { en: "Spent pollen cones", de: "Verblühte Pollenzapfen" }, C.spent),
    tint("cedar-cone-green", { en: "Green cone", de: "Grüner Zapfen" }, C.coneGreen, { emissivity: 0.95 }),
    tint("cedar-cone-purple", { en: "Purplish cone", de: "Violetter Zapfen" }, C.conePurple, { emissivity: 0.95 }),
    tint("cedar-cone-brown", { en: "Ripe cone", de: "Reifer Zapfen" }, C.coneBrown, { emissivity: 0.94 }),
    tint("cedar-spindle", { en: "Cone spindle", de: "Zapfenspindel" }, C.spindle, { emissivity: 0.94 }),
    tint("cedar-needles-old", { en: "Old yellow needles", de: "Alte gelbe Nadeln" }, C.straw),
    tint("cedar-litter", { en: "Needle litter", de: "Nadelstreu" }, C.litter, { emissivity: 0.95 }),
    tint("season-snow", { en: "Snow", de: "Schnee" }, C.snow, { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "cedar-bark": "#5b514a", "cedar-bark-upper": "#6c6056", "cedar-needles-sun": C.sun, "cedar-needles-shade": C.shade, "cedar-wood": "#a98b64" },
  tissues: [
    { id: "bark", title: { en: "Bark", de: "Borke" }, materials: ["cedar-bark", "cedar-bark-upper"], pivot: "centre" },
    { id: "needles-sun", title: { en: "Upper plates", de: "Obere Etagen" }, materials: [SUN], pivot: "centre" },
    { id: "needles-shade", title: { en: "Lower plates", de: "Untere Etagen" }, materials: [SHADE], pivot: "centre" },
  ],
  parts: [
    part("flush", { en: "Spring flush", de: "Frühjahrsaustrieb" }, "centre", 18, at("flush"), { en: "Cushions of young needle tufts and soft long shoots, 15 by 11 cm, four a group, half sunk in the skin at the edges and on the top of the plates: 170 at 1:50, 170 larger ones at 1:100; beyond, the lighter plate colour carries the stage.", de: "Kissen aus jungen Nadelbüscheln und weichen Langtrieben, 15 mal 11 cm, vier je Gruppe, zur Hälfte in der Oberfläche an den Rändern und auf den Etagen: 170 bei 1:50, 170 größere bei 1:100; darüber trägt die hellere Farbe der Etagen das Stadium." }, "needles-sun"),
    part("pollen-cones", { en: "Pollen cones", de: "Pollenzapfen" }, "centre", 4, at("pollen"), { en: "Upright cylinders of 4.5 by 1.2 cm on the top of the lower and inner plates, each half buried so that it grows out of the plate: 220 solids at 1:50, 150 as lines at 1:100; beyond, the dusted colour of the lower plates.", de: "Aufrechte Walzen von 4,5 mal 1,2 cm auf den unteren und inneren Etagen, jede zur Hälfte versenkt, sodass sie aus der Etage wächst: 220 Körper bei 1:50, 150 als Linien bei 1:100; darüber die bestäubte Farbe der unteren Etagen." }),
    part("cones", { en: "Second-year cones", de: "Zweijährige Zapfen" }, "centre", 9, at("cones"), { en: "Erect barrel cones standing 7 cm above the upper plates, 4.7 cm thick: 80 with scale rows at 1:50, 64 smooth at 1:100, 40 enlarged by a quarter at 1:200; at 1:500 a cone is 0.15 mm and left out.", de: "Aufrechte Tonnenzapfen, 7 cm über den oberen Etagen, 4,7 cm dick: 80 mit Schuppenreihen bei 1:50, 64 glatte bei 1:100, 40 um ein Viertel vergrößerte bei 1:200; bei 1:500 misst ein Zapfen 0,15 mm und entfällt." }, "limb-bark"),
    part("cones-young", { en: "First-year cones", de: "Einjährige Zapfen" }, "centre", 6, at("conesYoung"), { en: "The next generation, 7.5 cm beside every second-year cone, growing from a green knob to the full barrel; same scales as the cones.", de: "Die nächste Generation, 7,5 cm neben jedem zweijährigen Zapfen, vom grünen Knopf zur vollen Tonne wachsend; dieselben Maßstäbe wie die Zapfen." }, "limb-bark"),
    part("spindles", { en: "Cone spindles", de: "Zapfenspindeln" }, "centre", 0.3, at("spindles"), { en: "Bare upright axes of broken cones, 6.5 cm, drawn as lines: 50 at 1:50, 30 at 1:100, none beyond.", de: "Kahle aufrechte Achsen zerfallener Zapfen, 6,5 cm, als Linien gezeichnet: 50 bei 1:50, 30 bei 1:100, darüber keine." }),
    part("old-needles", { en: "Yellowing old needles", de: "Vergilbende alte Nadeln" }, "centre", 6, at("oldNeedles"), { en: "Yellow patches on the underside of the plates, 70 at 1:50 and 36 at 1:100.", de: "Gelbe Flecken an der Unterseite der Etagen, 70 bei 1:50 und 36 bei 1:100." }, "needles-shade"),
    part("needle-litter", { en: "Needle and scale litter", de: "Nadel- und Schuppenstreu" }, "centre", 40, at("litter"), { en: "Bunches of needles strewn thinly under the crown, thicker near the stem, no closed carpet: 90 handfuls of 16 at 1:50, 56 of 11 at 1:100, 26 of eight at 1:200, ten of five at 1:500, each mark raised to the printable size.", de: "Nadelbüschel, dünn unter der Krone verstreut, zum Stamm hin dichter, kein geschlossener Teppich: 90 Handvoll von je 16 bei 1:50, 56 von je 11 bei 1:100, 26 von je acht bei 1:200, zehn von je fünf bei 1:500, jedes Zeichen auf die druckbare Größe gebracht." }),
    part("snow", { en: "Snow", de: "Schnee" }, "centre", 1400, at("snow"), { en: "Drifts on the flat tops of the plates, 10 to 16 cm deep, wider and fewer with every coarser scale.", de: "Wehen auf den flachen Oberseiten der Etagen, 10 bis 16 cm hoch, mit jedem gröberen Maßstab breiter und weniger." }),
  ],
  stages: [
    { stage: "winter-rest", title: titles["winter-rest"]!, tissues: { bark: look(1), "needles-sun": look(1), "needles-shade": look(1) }, parts: { cones: look(1, 1, ["cedar-cone-green", "cedar-cone-purple"]), spindles: look([1, 0.8]), "needle-litter": look(1, [0.9, 0.84]) }, notes: { en: "Blue-green plates; full-sized pale green cones turn purplish; old spindles stand between them.", de: "Blaugrüne Etagen; ausgewachsene blassgrüne Zapfen werden violett; dazwischen stehen alte Spindeln." } },
    { stage: "new-shoots", title: titles["new-shoots"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, [SUN, "cedar-needles-lit"]), "needles-shade": look(1) }, parts: { flush: look([0.5, 1, 1], [0.5, 1]), cones: look(1, 1, ["cedar-cone-purple", "cedar-cone-brown"]), spindles: look([0.8, 0.6]), "needle-litter": look(1, [0.84, 0.78]) }, notes: { en: "Pale silvery tufts and soft shoots swell at the plate edges; the cones turn from purple to brown.", de: "Blass silbrige Büschel und weiche Triebe schwellen an den Rändern der Etagen; die Zapfen wechseln von Violett zu Braun." } },
    { stage: "full-foliage", title: titles["full-foliage"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, ["cedar-needles-lit", SUN]), "needles-shade": look(1) }, parts: { flush: look([1, 1, 0.5, 0], [1, 0.55], ["cedar-flush", SUN]), cones: look(1, 1, "cedar-cone-brown"), "cones-young": look(1, [0.12, 0.36]), spindles: look([0.6, 0.45]), "old-needles": look([0, 0.85]), "needle-litter": look(1, [0.78, 1]) }, notes: { en: "The flush darkens into the plates; the oldest needles yellow underneath and fall; small green cones rise beside the brown ones.", de: "Der Austrieb dunkelt in die Etagen ein; die ältesten Nadeln vergilben darunter und fallen; neben den braunen Zapfen erheben sich kleine grüne." } },
    { stage: "flowering", title: titles.flowering!, tissues: { bark: look(1), "needles-sun": look(1), "needles-shade": look(1, 1, [SHADE, "cedar-needles-pollen"]) }, parts: { "pollen-cones": look(1, [0.45, 1], ["cedar-pollen-green", "cedar-pollen"]), cones: look(1, 1, "cedar-cone-brown"), "cones-young": look(1, [0.36, 0.64]), spindles: look([0.45, 0.4]), "old-needles": look([0.85, 0]), "needle-litter": look(1, [1, 0.96]) }, notes: { en: "Pollen cones rise pale green from the lower plates, turn yellow-buff and shed; ripe brown cones above, the green ones half grown.", de: "Pollenzapfen steigen blassgrün aus den unteren Etagen, werden gelbbraun und stäuben; darüber reife braune Zapfen, die grünen halb ausgewachsen." } },
    { stage: "cones-breaking", title: titles["cones-breaking"]!, tissues: { bark: look(1), "needles-sun": look(1), "needles-shade": look(1, 1, ["cedar-needles-pollen", SHADE]) }, parts: { "pollen-cones": look([1, 0], 1, ["cedar-pollen", "cedar-pollen-spent"]), cones: look([1, 0], 1, "cedar-cone-brown"), "cones-young": look(1, [0.64, 1]), spindles: look([0.4, 1]), "needle-litter": look(1, [0.96, 0.9]) }, notes: { en: "Spent pollen cones drop; the ripe cones break up scale by scale and leave their spindles; the green cones reach full size.", de: "Verblühte Pollenzapfen fallen; die reifen Zapfen zerfallen Schuppe für Schuppe und hinterlassen ihre Spindeln; die grünen Zapfen erreichen ihre volle Größe." } },
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow lies on the flat plates.", de: "Schnee liegt auf den flachen Etagen." } },
    drought: { tissues: { "needles-sun": { share: 1, size: 1, material: "cedar-needles-dry" }, "needles-shade": { share: 1, size: 1, material: "cedar-needles-dry" } }, parts: ["old-needles"], notes: { en: "The plates grey and more old needles yellow.", de: "Die Etagen vergrauen, mehr alte Nadeln vergilben." } },
  },
  swatches: swatchesFor({ "cedar-needles-lit": "green-light", "cedar-needles-pollen": "green", "cedar-needles-dry": "straw", "cedar-flush": "green-light", "cedar-pollen-green": "green-light", "cedar-pollen": "yellow", "cedar-pollen-spent": "brown", "cedar-cone-green": "green-light", "cedar-cone-purple": "grey", "cedar-cone-brown": "brown", "cedar-spindle": "brown", "cedar-needles-old": "straw", "cedar-litter": "straw", "season-snow": "snow" }),
};
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, Object.entries(made[scale]).map(([k, v]) => `${k} ${v.length}`).join(", "), "|", census(plant, season, scale).map((c) => `${c.stage} ${c.total}`).join(", "));
