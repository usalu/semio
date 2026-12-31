/** 🌳️ The seasons of the tulip tree (Liriodendron tulipifera): `node tulip-tree.ts [out.json]` writes `🗂️catalog/🌳️vegetation/tulip-tree/🍂️season/🔣️.json`.
 *
 * Winter habit: a mast-straight stem to the top, limbs that sweep out and turn up, moderately stout alternate twigs with upturned ends, flat duck-bill buds, and the upright, straw-coloured remains of the fruit cones standing on the shoot ends all winter. The four-lobed leaves with the cut-off tip come first; the tulip flowers stand upright among the full young leaves, greenish yellow with an orange band; autumn is one golden yellow.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m05/lib.ts — places the validator accepts, swatches
 * @see ../report-m05.md — sources */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blossom, buds, census, fruit, grow, litter, look, mix, mul, nodes, part, readPlant, SCALES, snow, stage, sway, take, tint, tips, twigSolids, unit, UP, writeSeason, type Habit, type Scale, type Site, type Twig } from "./kit/🟦️.ts";
import { held, swatches } from "./m05/lib.ts";
import { faceSites, rooted, spindles } from "./f03/lib.ts";
import { withStyles } from "./f01/lib.ts";
import { strewn } from "./r4/crown.ts";
import { keepSwatches, meshes, woodOf } from "./r8/asset.ts";
import { dealtTo } from "./r8/crown.ts";
import { BAND, CUP, turned } from "./r8/leaf.ts";

const plant = readPlant("tulip-tree");

const habit: Habit = { seed: "tulip", spacingM: 0.78, stepM: 0.28, killM: 0.56, inertia: 0.76, light: 0.2, hostRadiusM: 0.2, tipRadiusM: 0.0075, maxLengthM: 5, reachM: 2.6, coneDeg: 74, slender: 24, lateralShare: 0.66, tip: "upturned", tipLift: 0.15, tipShare: 0.4, lofts: 360, minLengthM: 0.5 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.95, stepM: 0.34, killM: 0.7, tipRadiusM: 0.011, lofts: 230, minLengthM: 0.7 },
  200: { ...habit, spacingM: 1.25, stepM: 0.45, killM: 0.9, tipRadiusM: 0.021, lofts: 120, minLengthM: 1 },
  500: { ...habit, spacingM: 1.8, stepM: 0.6, killM: 1.2, tipRadiusM: 0.051, lofts: 50, minLengthM: 1.4, reachM: 3.2 },
};
const own = woodOf("tulip-tree");
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? rooted(plant, s, grow(plant, s, habits[s], { from: (w) => w.id !== "trunk" && !w.id.startsWith("root") }))])) as unknown as Record<Scale, Twig[]>;
if (process.env.COUNT) console.log(SCALES.map((s) => `${s}: ${grown[s].length}`).join(" "));
const limbs = (s: Scale) => plant.levels[s].wood.filter((w) => w.id !== "trunk" && !w.id.startsWith("root"));

const ends = (s: Scale): Site[] => (own[s] === undefined ? held(plant, s, tips(plant, grown[s]), 0.92) : tips(plant, grown[s]));
const high = (s: Scale, count: number, seed: string): Site[] => take(ends(s), count, "chance", { least: 0.3, seed });

const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "tulip-bloom", sinkM: 0.01, spreadDeg: 60, down: -0.35, of: (m) => m.material === "tulip-leaf-sun" });
const wood = { material: "tulip-bark-young", tone: 0.4 };
const bill = { material: "tulip-bud", tone: 0.35 };
const young = { material: "tulip-leaf-young", tone: 0.7 };
const petal = { material: "tulip-petal", tone: 0.78 };
const band = { material: "tulip-petal-band", tone: 0.6 };
const cone = { material: "tulip-cone", tone: 0.62 };
const leafFall = { material: "tulip-litter", tone: 0.62 };
const white = { material: "tulip-snow", tone: 0.96 };

/** 🌷️ Flowers of six petals, open at the rim, upright on the shoot ends, as a cup or as its orange band. */
const flowers = (s: Scale, count: number, heightM: number, widthM: number, rings: typeof CUP, dress: { readonly material: string; readonly tone: number; readonly prefix: string }) => meshes(plant, dress, high(s, count, "bloom").map((site) => { const lean = unit(mix(UP, site.out, 0.2)); const size = 0.88 + 0.24 * (0.5 + 0.5 * sway(`${site.key}/cup`)); return { bone: site.bone, mesh: turned(add(site.p, mul(lean, -0.02)), lean, heightM * size, widthM * size, 6, rings, rings === CUP ? 0.2 : 0) }; }));

const parts = [
  part("twigs", { en: "Alternate twigs with upturned ends", de: "Wechselständige Zweige mit aufgebogenen Enden" }, "base", 260, {
    50: twigSolids(plant, [...grown[50]], { ...wood, prefix: "twig" }),
    100: twigSolids(plant, [...grown[100]], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50 and 1:100: alternate shoots at stated nodes, turned up at the end, closing the column of the crown evenly; 1:200: 120 leaders and side branches at 42 mm; 1:500: 50 leaders at 10 cm that close the columnar outline.", de: "1:50 und 1:100: wechselständige Triebe an festgelegten Knoten, am Ende aufgebogen, die die Säule der Krone gleichmäßig schließen; 1:200: 120 Leit- und Seitenzweige mit 42 mm; 1:500: 50 Leittriebe mit 10 cm, die den säulenförmigen Umriss schliessen." }, "limb-bark"),
  part("buds", { en: "Flat duck-bill buds", de: "Flache Entenschnabel-Knospen" }, "base", 0.4, {
    50: buds(plant, 50, take(ends(50), 260, "exposure"), { ...bill, prefix: "bud", lengthM: 0.09, widthM: 0.045 }),
  }, { en: "1:50: the flattened, two-scaled end bud of 12 to 15 mm on 260 exposed shoot ends, drawn 90 by 45 mm; 1:100 and coarser: below the printable feature.", de: "1:50: die abgeflachte, zweischuppige Endknospe von 12 bis 15 mm an 260 freien Triebenden, gezeichnet 90 auf 45 mm; 1:100 und gröber: unter der druckbaren Grösse." }, "limb-bark"),
  part("leaf-tufts", { en: "Four-lobed leaves at the shoot ends", de: "Vierlappige Blätter an den Triebenden" }, "base", 60, {
    200: blossom(plant, 200, take(ends(200), 100, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.3, lengthM: 0.5, widthM: 0.4, hang: 0 }),
  }, { en: "1:50 and 1:100: none, the leaf bunches of the plant itself unfold small and grow; 1:200: one mass of 50 cm a shoot end; 1:500: the leaf masses of the plant alone.", de: "1:50 und 1:100: keine, die Blattbüschel der Pflanze selbst entfalten sich klein und wachsen; 1:200: eine Masse von 50 cm je Triebende; 1:500: allein die Laubmassen der Pflanze." }, "leaf-sun"),
  part("flowers", { en: "Upright tulip flowers on the face of the crown", de: "Aufrechte Tulpenblüten an der Kronenoberfläche" }, "base", 3, {
    50: [...flowers(50, 190, 0.46, 0.4, CUP, { ...petal, prefix: "flower" }), ...flowers(50, 190, 0.46, 0.42, BAND, { ...band, prefix: "band" })],
    100: [...flowers(100, 80, 0.62, 0.54, CUP, { ...petal, prefix: "flower" }), ...flowers(100, 80, 0.62, 0.57, BAND, { ...band, prefix: "band" })],
    200: spindles(plant, 200, face(200, 70), { ...petal, prefix: "flower", heightM: 0.18, widthM: 0.16 }),
  }, { en: "1:50: 190 upright cups of six petals on the shoot ends all over the crown, drawn 46 by 40 cm (true 5 by 4 to 5 cm) so that the tulip shape reads on a 30 m tree, each with the orange band around its base as a second solid of the same organ; 1:100: 80 cups of 62 by 54 cm; 1:200: 70 masses drawn 18 cm; 1:500: below the printable feature.", de: "1:50: 190 aufrechte Kelche aus sechs Blütenblättern an den Triebenden der ganzen Krone, 46 auf 40 cm gezeichnet (wahr 5 auf 4 bis 5 cm), damit die Tulpenform an einem 30 m hohen Baum lesbar ist, jeder mit dem orangen Band um den Grund als zweitem Körper desselben Organs; 1:100: 80 Kelche von 62 auf 54 cm; 1:200: 70 Massen, 18 cm gezeichnet; 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("cones-face", { en: "Green fruit cones standing where the flowers stood", de: "Grüne Fruchtzapfen an der Stelle der Blüten" }, "base", 5, {
    200: spindles(plant, 200, face(200, 70), { ...cone, prefix: "facecone", heightM: 0.18, widthM: 0.08 }),
  }, { en: "Shown from full leaf until the leaves begin to fall, while the leaves hide the cones at the shoot ends. 1:50 and 1:100: none, the cones on the shoot ends show between the leaves; 1:200: 70 drawn 18 by 8 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zum Beginn des Laubfalls, solange das Laub die Zapfen an den Triebenden verdeckt. 1:50 und 1:100: keine, die Zapfen an den Triebenden sind zwischen den Blättern zu sehen; 1:200: 70, 18 auf 8 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("cones", { en: "Upright fruit cones and their remains", de: "Aufrechte Fruchtzapfen und ihre Reste" }, "base", 5, {
    50: fruit(plant, 50, high(50, 190, "bloom"), { ...cone, prefix: "cone", form: "cone", sizeM: 0.36, widthM: 0.13, ridges: 4, hang: 0 }),
    100: fruit(plant, 100, high(100, 100, "bloom"), { ...cone, prefix: "cone", form: "cone", sizeM: 0.44, widthM: 0.17, ridges: 0, hang: 0 }),
    200: fruit(plant, 200, high(200, 55, "bloom"), { ...cone, prefix: "cone", form: "cone", sizeM: 0.22, widthM: 0.1, ridges: 0, hang: 0 }),
  }, { en: "The mark of the bare tree, therefore drawn at about six times its size. 1:50: a standing spindle with four rows of winged nutlets on up to 190 shoot ends, drawn 36 by 13 cm (true 5 to 7 by 2 to 3 cm); 1:100: up to 100 spindles of 44 by 17 cm; 1:200: 55 drawn 22 by 10 cm; 1:500: below the printable feature.", de: "Das Kennzeichen des kahlen Baums, darum etwa sechsmal so groß gezeichnet. 1:50: eine stehende Spindel mit vier Reihen geflügelter Nüsschen an bis zu 190 Triebenden, 36 auf 13 cm gezeichnet (wahr 5 bis 7 auf 2 bis 3 cm); 1:100: bis zu 100 Spindeln von 44 auf 17 cm; 1:200: 55, 22 auf 10 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 50, {
    50: strewn(plant, 50, { ...leafFall, prefix: "litter", radiusM: 7.6, patches: 95, leaves: 8, leafM: 0.24, widthM: 0.2, spreadM: 0.8 }),
    100: strewn(plant, 100, { ...leafFall, prefix: "litter", radiusM: 7.6, patches: 60, leaves: 7, leafM: 0.34, widthM: 0.28, spreadM: 1 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 5.6, rings: 9, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 5.4, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 95 handfuls of eight leaves strewn without rows; 1:100: 60 handfuls; 1:200: nine patches; 1:500: one disc under the crown.", de: "1:50: 95 Handvoll aus acht Blättern, ohne Reihen gestreut; 1:100: 60 Handvoll; 1:200: neun Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and twigs", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 400, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbs(50), ...grown[50].slice(0, 90)], depthM: 0.06, minRadiusM: 0.014 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbs(100), ...grown[100].slice(0, 50)], depthM: 0.07, minRadiusM: 0.02 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: limbs(200), depthM: 0.09, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbs(500), depthM: 0.12, minRadiusM: 0.05 }),
  }, { en: "1:50: a ridge of 6 cm on every stretch of limb and of the 90 longest twigs that rises less than 50 degrees; 1:100: limbs and 50 twigs; 1:200 and 1:500: the limbs.", de: "1:50: ein Grat von 6 cm auf jedem Abschnitt der Äste und der 90 längsten Zweige, der flacher als 50 Grad steigt; 1:100: Äste und 50 Zweige; 1:200 und 1:500: die Äste." }),
];

type L = Parameters<typeof look>;
const leafy = (coreUp: L, lobeUp: L, coreLow: L, lobeLow: L, shade: L) => ({ "cores-upper": look(...coreUp), "lobes-upper": look(...lobeUp), "cores-lower": look(...coreLow), "lobes-lower": look(...lobeLow), "leaves-shade": look(...shade) });
const zoned = (up: L, low: L, shade: L) => leafy(up, up, low, low, shade);
const all3 = (l: L) => zoned(l, l, l);
const season: Season = {
  asset: "tulip-tree",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Twigs grown with the season kit from the limbs of the asset into its leaf masses; buds, leaves, tulip flowers, fruit cones, litter and snow handcrafted on them after descriptions of Liriodendron tulipifera through the year (sources in the ticket report).", de: "Zweige mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubmassen gewachsen; Knospen, Blätter, Tulpenblüten, Fruchtzapfen, Falllaub und Schnee daran von Hand gebaut, nach Beschreibungen von Liriodendron tulipifera durchs Jahr (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("tulip-bud", { en: "Purplish-brown bloomed bud scales", de: "Purpurbraun bereifte Knospenschuppen" }, "#6f5a55"),
    tint("tulip-bud-green", { en: "Swelling green buds", de: "Schwellende, grüne Knospen" }, "#869651"),
    tint("tulip-leaf-young", { en: "Fresh light green folded leaves", de: "Frisch hellgrüne, gefaltete Blätter" }, "#a8c460"),
    tint("tulip-leaf-fresh", { en: "Light green young leaves", de: "Hellgrüne junge Blätter" }, "#86ad4e"),
    tint("tulip-leaf-turning", { en: "Leaves turning, yellow-green", de: "Umfärbendes, gelbgrünes Laub" }, "#b0bc48"),
    tint("tulip-leaf-yellow", { en: "Clear yellow autumn leaves", de: "Klar gelbes Herbstlaub" }, "#cdb440"),
    tint("tulip-leaf-gold", { en: "Golden yellow autumn leaves", de: "Goldgelbes Herbstlaub" }, "#d2a93a"),
    tint("tulip-leaf-brown", { en: "Yellow-brown last leaves", de: "Gelbbraunes letztes Laub" }, "#a47d3e"),
    tint("tulip-leaf-dry", { en: "Yellowed leaves shed in drought", de: "Bei Trockenheit vergilbtes Laub" }, "#b3aa50"),
    tint("tulip-leaf-frost", { en: "Young leaves browned by late frost", de: "Vom Spätfrost gebräunte junge Blätter" }, "#5e5138"),
    tint("tulip-petal", { en: "Greenish-yellow petals", de: "Grünlich gelbe Blütenblätter" }, "#d6d688"),
    tint("tulip-petal-band", { en: "Orange band at the petal base", de: "Oranges Band am Grund der Blütenblätter" }, "#d68a3c"),
    tint("tulip-petal-spent", { en: "Browning spent petals", de: "Bräunende, verblühte Blütenblätter" }, "#b39a5c"),
    tint("tulip-cone-green", { en: "Green fruit cones", de: "Grüne Fruchtzapfen" }, "#8aa655"),
    tint("tulip-cone", { en: "Straw-coloured dry fruit cones", de: "Strohfarbene, trockene Fruchtzapfen" }, "#d0b274"),
    tint("tulip-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#b08a42"),
    tint("tulip-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "tulip-bark": "#7d766b", "tulip-bark-young": "#8c8474", "tulip-leaf-sun": "#5b8a3c", "tulip-leaf-shade": "#4f7a37", "tulip-wood": "#d6caa0" },
  tissues: withStyles(plant, [
    ...dealtTo(plant, "tulip-leaf-sun", { en: "Leaf bunches", de: "Blattbüschel" }, ["cores-upper", "lobes-upper", "cores-lower", "lobes-lower"], { regions: ["leaf-sun"] }),
    { id: "leaves-shade", title: { en: "Shade leaves of the inner crown", de: "Schattenlaub der inneren Krone" }, materials: ["tulip-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
  ], ["cores-upper", "lobes-upper", "cores-lower", "lobes-lower"]),
  parts,
  stages: [
    stage(plant, "dormant", all3([0]), { twigs: look(1), buds: look(1), cones: look([1, 0.8], 1, "tulip-cone"), litter: look([1, 0.1], 1, "tulip-litter") }, { en: "Bare column: upturned twig ends with duck-bill buds, the straw-coloured cone remains standing upright on them.", de: "Kahle Säule: aufgebogene Zweigenden mit Entenschnabel-Knospen, darauf aufrecht die strohfarbenen Zapfenreste." }),
    stage(plant, "bud-swell", all3([0]), { twigs: look(1), buds: look(1, [1, 1.35], ["tulip-bud", "tulip-bud-green"]), cones: look([0.8, 0.6], 1, "tulip-cone"), litter: look([0.1, 0], 1, "tulip-litter") }, { en: "The duck-bill buds swell and turn green.", de: "Die Entenschnabel-Knospen schwellen und werden grün." }),
    stage(plant, "leaf-out", leafy([[0, 0.6, 1, 1], [0.2, 0.28, 0.4, 0.6], ["tulip-leaf-young", "tulip-leaf-fresh"]], [[0, 0.5, 1, 1], [0.2, 0.28, 0.4, 0.6], ["tulip-leaf-young", "tulip-leaf-fresh"]], [[0, 0.4, 0.9, 1], [0.2, 0.28, 0.4, 0.6], ["tulip-leaf-young", "tulip-leaf-fresh"]], [[0, 0.3, 0.8, 1], [0.2, 0.26, 0.38, 0.6], ["tulip-leaf-young", "tulip-leaf-fresh"]], [[0, 0.3, 0.8, 1], [0.2, 0.26, 0.38, 0.6], ["tulip-leaf-young", "tulip-leaf-fresh"]]), { twigs: look(1), buds: look([1, 0], 1.35, "tulip-bud-green"), "leaf-tufts": look([0, 1, 1], [0.3, 0.7, 1], ["tulip-leaf-young", "tulip-leaf-fresh"]), cones: look([0.6, 0.3], 1, "tulip-cone") }, { en: "Folded young leaves push out of their stipules at the shoot ends, fresh light green; the crown closes only at the end.", de: "Gefaltete junge Blätter schieben sich an den Triebenden aus ihren Nebenblättern, frisch hellgrün; die Krone schliesst sich erst zum Schluss." }),
    stage(plant, "flowering", all3([1, [0.6, 0.85, 1], "tulip-leaf-fresh"]), { twigs: look(1), "leaf-tufts": look([1, 0.3, 0.3], 1, "tulip-leaf-fresh"), flowers: look([0, 1, 1], 1, "tulip-petal"), cones: look([0.3, 0], 1, "tulip-cone") }, { en: "On the full young foliage the tulip cups open upright all over the crown, greenish yellow with an orange band.", de: "Auf dem vollen jungen Laub öffnen sich über die ganze Krone aufrecht die Tulpenkelche, grünlich gelb mit orangem Band." }),
    stage(plant, "full-leaf", zoned([1, 1, ["tulip-leaf-fresh", "tulip-leaf-sun"]], [1, 1, ["tulip-leaf-fresh", "tulip-leaf-sun"]], [1, 1, ["tulip-leaf-fresh", "tulip-leaf-shade"]]), { twigs: look(1), "leaf-tufts": look(0.3, 1, ["tulip-leaf-fresh", "tulip-leaf-sun"]), flowers: look([1, 0, 0], 1, ["tulip-petal", "tulip-petal-spent"]), "cones-face": look([0, 1, 1], 1, "tulip-cone-green"), cones: look([0, 1, 1], 1, "tulip-cone-green") }, { en: "The drawn summer crown of mid-green saddle leaves; the petals drop and narrow green cones stand in their place.", de: "Die gezeichnete Sommerkrone aus mittelgrünen, sattelförmigen Blättern; die Blütenblätter fallen, an ihrer Stelle stehen schmale grüne Zapfen." }),
    stage(plant, "autumn-colour", leafy([1, 1, ["tulip-leaf-sun", "tulip-leaf-yellow", "tulip-leaf-gold", "tulip-leaf-gold"]], [1, 1, ["tulip-leaf-sun", "tulip-leaf-turning", "tulip-leaf-yellow", "tulip-leaf-gold"]], [1, 1, ["tulip-leaf-sun", "tulip-leaf-turning", "tulip-leaf-yellow", "tulip-leaf-yellow"]], [1, 1, ["tulip-leaf-sun", "tulip-leaf-turning", "tulip-leaf-yellow", "tulip-leaf-yellow"]], [1, 1, ["tulip-leaf-shade", "tulip-leaf-turning", "tulip-leaf-yellow", "tulip-leaf-gold"]]), { twigs: look(1), "leaf-tufts": look(0.3, 1, ["tulip-leaf-sun", "tulip-leaf-turning", "tulip-leaf-yellow", "tulip-leaf-gold"]), "cones-face": look([1, 1, 1, 0.5, 0], 1, ["tulip-cone-green", "tulip-cone"]), cones: look(1, 1, ["tulip-cone-green", "tulip-cone"]), litter: look([0, 0.2], 1, "tulip-litter") }, { en: "One golden yellow, the upper crown a little ahead; the cones dry to straw.", de: "Ein einziges Goldgelb, die obere Krone etwas voraus; die Zapfen trocknen strohfarben." }),
    stage(plant, "leaf-fall", leafy([[1, 0.7, 0.35, 0.1, 0], [1, 0.95, 0.9, 0.85], ["tulip-leaf-gold", "tulip-leaf-gold", "tulip-leaf-brown"]], [[1, 0.8, 0.5, 0.2, 0], [1, 0.95, 0.9, 0.85], ["tulip-leaf-gold", "tulip-leaf-gold", "tulip-leaf-brown"]], [[1, 0.85, 0.6, 0.25, 0], [1, 0.95, 0.9, 0.85], ["tulip-leaf-yellow", "tulip-leaf-gold", "tulip-leaf-gold"]], [[1, 0.95, 0.7, 0.35, 0], [1, 0.95, 0.9, 0.85], ["tulip-leaf-yellow", "tulip-leaf-yellow", "tulip-leaf-gold"]], [[1, 0.7, 0.35, 0.1, 0], [1, 0.95, 0.9, 0.85], ["tulip-leaf-gold", "tulip-leaf-yellow"]]), { twigs: look(1), buds: look([0, 1]), "leaf-tufts": look([0.3, 0.8, 1, 0.8, 0.4, 0], [1, 1.15, 1.15, 1.15], ["tulip-leaf-gold", "tulip-leaf-gold", "tulip-leaf-brown"]), cones: look(1, 1, "tulip-cone"), litter: look([0.2, 1], 1, "tulip-litter") }, { en: "Yellow to brown leaves fall, the upper crown first; the dry cones show on the bare shoot ends.", de: "Gelbe bis braune Blätter fallen, zuerst in der oberen Krone; an den kahlen Triebenden zeigen sich die trockenen Zapfen." }),
  ],
  weather: {
    snow: { tissues: { "cores-upper": { share: 1, size: 1, material: "tulip-snow" }, "lobes-upper": { share: 1, size: 1, material: "tulip-snow" }, "cores-lower": { share: 1, size: 1, material: "tulip-snow" }, "lobes-lower": { share: 1, size: 1, material: "tulip-snow" }, "leaves-shade": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and twigs; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: { "cores-upper": { share: 1, size: 0.95, material: "tulip-leaf-dry" }, "lobes-upper": { share: 0.82, size: 0.9, material: "tulip-leaf-dry" }, "cores-lower": { share: 1, size: 0.95, material: "tulip-leaf-dry" }, "lobes-lower": { share: 0.7, size: 0.9, material: "tulip-leaf-dry" }, "leaves-shade": { share: 0.5, size: 0.95, material: "tulip-leaf-dry" } }, parts: [], notes: { en: "In a dry summer the inner leaves yellow and are shed weeks early.", de: "In einem trockenen Sommer vergilben die inneren Blätter und fallen Wochen zu früh." } },
    frost: { tissues: { "cores-upper": { share: 1, size: 0.97, material: "tulip-leaf-frost" }, "lobes-upper": { share: 0.82, size: 0.95, material: "tulip-leaf-frost" }, "cores-lower": { share: 1, size: 0.98 }, "lobes-lower": { share: 0.9, size: 0.98 }, "leaves-shade": { share: 1, size: 1 } }, parts: [], notes: { en: "A late frost browns the soft young leaves of the exposed upper crown; the sheltered lower and inner leaves stay, and the tree flushes again.", de: "Spätfrost bräunt die weichen jungen Blätter der ungeschützten oberen Krone; das geschützte untere und innere Laub bleibt, und der Baum treibt erneut aus." } },
  },
  swatches: keepSwatches("tulip-tree", swatches({ "tulip-bark": "grey", "tulip-bark-young": "grey", "tulip-leaf-sun": "green", "tulip-leaf-shade": "deep", "tulip-wood": "cream", "tulip-bud": "dark", "tulip-bud-green": "fresh", "tulip-leaf-young": "fresh", "tulip-leaf-fresh": "fresh", "tulip-leaf-turning": "straw", "tulip-leaf-gold": "yellow", "tulip-leaf-yellow": "yellow", "tulip-leaf-brown": "brown", "tulip-leaf-dry": "straw", "tulip-leaf-frost": "dark", "tulip-petal": "cream", "tulip-petal-band": "orange", "tulip-petal-spent": "straw", "tulip-cone-green": "fresh", "tulip-cone": "straw", "tulip-litter": "brown", "tulip-snow": "snow" })),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
