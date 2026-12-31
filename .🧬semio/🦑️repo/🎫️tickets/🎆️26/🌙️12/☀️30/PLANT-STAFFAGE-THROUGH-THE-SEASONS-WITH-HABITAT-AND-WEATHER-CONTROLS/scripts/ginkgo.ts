/** 🌳️ The seasons of the ginkgo (Ginkgo biloba, a male tree): `node ginkgo.ts [out.json]` writes `🗂️catalog/🌳️vegetation/ginkgo/🍂️season/🔣️.json`.
 *
 * Winter habit: few stout, straight, angular long shoots that rise at about 45 degrees and hardly fork, set all along with knobby short shoots; nothing fine, the crown stays gappy. Each short shoot carries a rosette of fan leaves and, on a male tree, a few soft catkins with the unfolding leaves. In autumn the whole crown turns one clear yellow and drops its leaves within days into a yellow carpet.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m05/lib.ts — places the validator accepts, swatches
 * @see ../report-m05.md — sources */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { buds, catkins, census, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "./kit/🟦️.ts";
import { scatter, tissueOf, tufts } from "./f04/lib.ts";
import { carriers as intoMasses } from "./f01/lib.ts";
import { framed } from "./r2/lib.ts";
import { asTwig, held, swatches } from "./m05/lib.ts";

const frame = framed(readPlant("ginkgo"), { material: "ginkgo-bark", tone: 0.42, prefix: "frame" }, { seed: "ginkgo-frame", bowM: 0.24, kinkM: 0.08, everyM: 0.75, stout: 1.3, title: { en: "Straight upper leader and limbs of the asset, replaced by the bowed ones", de: "Gerade obere Stammverlängerung und Äste des Assets, durch die gebogenen ersetzt" } });
const plant = frame.plant;

const habit: Habit = { seed: "ginkgo", spacingM: 0.42, stepM: 0.18, killM: 0.3, inertia: 0.86, light: 0.16, hostRadiusM: 0.4, tipRadiusM: 0.009, maxLengthM: 2.2, reachM: 1.5, coneDeg: 75, turnDeg: 14, forkDeg: 46, slender: 18, lateralShare: 0.75, tip: "straight", lofts: 110, minLengthM: 0.3 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.5, stepM: 0.2, killM: 0.34, tipRadiusM: 0.011, lofts: 75, minLengthM: 0.36 },
  200: { ...habit, spacingM: 0.6, stepM: 0.24, killM: 0.4, tipRadiusM: 0.02, lofts: 48, minLengthM: 0.45, reachM: 1.8 },
  500: { ...habit, spacingM: 0.8, stepM: 0.3, killM: 0.5, tipRadiusM: 0.05, lofts: 26, minLengthM: 0.55, reachM: 2.2 },
};
const sprung = Object.fromEntries(SCALES.map((s) => [s, grow(plant, s, habits[s], { from: (w) => w.id !== "trunk" && !w.id.startsWith("root") })])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, s > 50 ? sprung[s] : [...sprung[s], ...intoMasses(plant, s, [...plant.levels[s].wood, ...sprung[s]], { seed: "ginkgo-carrier", deeper: 0.14, tipRadiusM: habits[s].tipRadiusM })]])) as unknown as Record<Scale, Twig[]>;
const limbs = (s: Scale) => plant.levels[s].wood.filter((w) => w.id !== "trunk" && !w.id.startsWith("root"));
const carriers = (s: Scale): Twig[] => [...limbs(s).filter((w) => !w.id.startsWith("leader-1")).map((w) => asTwig(w)), ...grown[s]];
if (process.env.COUNT) console.log(SCALES.map((s) => `${s}: ${grown[s].length}`).join(" "));

const assetKey = /^asset\//u;
const onPlant = (s: Scale, sites: readonly Site[], share: number): Site[] => [...sites.filter((x) => assetKey.test(x.key)), ...held(plant, s, sites.filter((x) => !assetKey.test(x.key)), share)];
const spurSites = (s: Scale, everyM: number) => onPlant(s, [...nodes(plant, carriers(s), { everyM, phyllotaxis: "alternate", angleDeg: 62, from: 0.08, to: 0.97 }), ...tips(plant, grown[s])], 0.78);
const SPUR = { 50: take(spurSites(50, 0.14), 300, "chance", { seed: "spur" }), 100: take(spurSites(100, 0.22), 190, "chance", { seed: "spur" }), 200: take(spurSites(200, 0.4), 110, "chance", { seed: "spur" }), 500: [] } as Record<Scale, Site[]>;
const some = (s: Scale, count: number, seed: string) => take(SPUR[s], count, "chance", { seed });

const wood = { material: "ginkgo-bark-young", tone: 0.42 };
const scale1 = { material: "ginkgo-bud", tone: 0.3 };
const young = { material: "ginkgo-leaf-young", tone: 0.7 };
const pollen = { material: "ginkgo-catkin", tone: 0.75 };
const fallen = { material: "ginkgo-litter", tone: 0.72 };
const white = { material: "ginkgo-snow", tone: 0.96 };


const parts = [
  part("frame", { en: "Upper leader and limbs, gently bowed and drawn out to points, in place of the straight ones of the asset", de: "Obere Stammverlängerung und Äste, leicht gebogen und in Spitzen ausgezogen, anstelle der geraden des Assets" }, "base", 0, frame.solids, { en: "Every upper leader piece, limb and side branch of the asset on its own bone and between its own ends, bowed by up to 24 cm and tapered to its end, each seated on the axis it grows out of.", de: "Jedes obere Stück der Stammverlängerung, jeder Ast und Seitenzweig des Assets auf seinem eigenen Knochen und zwischen seinen eigenen Enden, um bis zu 24 cm gebogen und zum Ende verjüngt, jeder auf der Achse sitzend, aus der er wächst." }, "limb-bark"),
  part("twigs", { en: "Stout, straight long shoots", de: "Kräftige, gerade Langtriebe" }, "base", 30, {
    50: twigSolids(plant, grown[50], { ...wood, prefix: "twig" }),
    100: twigSolids(plant, grown[100], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50: about 110 straight shoots of 0.35 to 2 m that leave the limbs at about 45 degrees and hardly fork, ends 18 mm thick; 1:100: 80 shoots with 22 mm ends; 1:200: 50 at 40 mm; 1:500: 26 at 100 mm that keep the gappy cone.", de: "1:50: rund 110 gerade Triebe von 0,35 bis 2 m, die die Äste unter etwa 45 Grad verlassen und kaum gabeln, Enden 18 mm dick; 1:100: 80 Triebe mit 22 mm dicken Enden; 1:200: 50 mit 40 mm; 1:500: 26 mit 100 mm, die den lückigen Kegel halten." }, "limb-bark"),
  part("short-shoots", { en: "Knobby short shoots along limbs and long shoots", de: "Knotige Kurztriebe entlang von Ästen und Langtrieben" }, "base", 6, {
    50: buds(plant, 50, SPUR[50], { ...wood, prefix: "spur", lengthM: 0.034, widthM: 0.015 }),
    100: buds(plant, 100, SPUR[100], { ...wood, prefix: "spur", lengthM: 0.05, widthM: 0.021 }),
    200: buds(plant, 200, SPUR[200], { ...wood, prefix: "spur", lengthM: 0.09, widthM: 0.041 }),
  }, { en: "1:50: 300 ringed peg-like short shoots of 2 to 4 cm by 15 mm, alternate every 14 cm on limbs and long shoots, standing off at 60 degrees; 1:100: 190, drawn 5 by 2.1 cm; 1:200: 110, drawn 9 by 4.1 cm, they carry the knobbly outline; 1:500: below the printable feature.", de: "1:50: 300 geringelte, zapfenartige Kurztriebe von 2 bis 4 cm auf 15 mm, wechselständig alle 14 cm an Ästen und Langtrieben, unter 60 Grad abstehend; 1:100: 190, 5 auf 2,1 cm gezeichnet; 1:200: 110, 9 auf 4,1 cm gezeichnet, sie tragen den knotigen Umriss; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("buds", { en: "Broad buds on the short shoots", de: "Breite Knospen auf den Kurztrieben" }, "base", 0.2, {
    50: buds(plant, 50, some(50, 170, "bud"), { ...scale1, prefix: "bud", lengthM: 0.05, widthM: 0.0104 }),
  }, { en: "1:50: the blunt chestnut-brown bud at the end of 170 short shoots, drawn 10 mm thick and reaching 8 mm beyond the peg; 1:100 and coarser: below the printable feature.", de: "1:50: die stumpfe, kastanienbraune Knospe am Ende von 170 Kurztrieben, 10 mm dick gezeichnet und 8 mm über den Zapfen hinausragend; 1:100 und gröber: unter der druckbaren Grösse." }, "limb-bark"),
  part("catkins", { en: "Pollen catkins among the unfolding leaves", de: "Pollenkätzchen zwischen den austreibenden Blättern" }, "base", 0.6, {
    50: catkins(plant, 50, some(50, 110, "catkin"), { ...pollen, prefix: "catkin", lengthM: 0.03, widthM: 0.0104, count: 3, hang: 0.75, fanDeg: 28 }),
    100: catkins(plant, 100, some(100, 70, "catkin"), { ...pollen, prefix: "catkin", lengthM: 0.045, widthM: 0.021, count: 2, hang: 0.75, fanDeg: 28 }),
  }, { en: "1:50: three soft catkins of 2 to 3 cm, drawn 10 mm thick, hanging from 110 short shoots; 1:100: two a short shoot on 70, drawn 4.5 by 2.1 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: drei weiche Kätzchen von 2 bis 3 cm, 10 mm dick gezeichnet, an 110 Kurztrieben hängend; 1:100: zwei je Kurztrieb an 70, 4,5 auf 2,1 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("rosettes", { en: "Rosettes of fan leaves on the short shoots", de: "Rosetten aus Fächerblättern an den Kurztrieben" }, "base", 16, {
    50: tufts(plant, 50, some(50, 270, "rosette"), { ...young, prefix: "rosette", lengthM: 0.24, widthM: 0.22, flat: 0.6 }),
    100: tufts(plant, 100, some(100, 150, "rosette"), { ...young, prefix: "rosette", lengthM: 0.3, widthM: 0.28, flat: 0.6 }),
    200: tufts(plant, 200, some(200, 70, "rosette"), { ...young, prefix: "rosette", lengthM: 0.36, widthM: 0.32, flat: 0.7 }),
    500: tufts(plant, 500, tips(plant, grown[500]), { ...young, prefix: "rosette", lengthM: 0.7, widthM: 0.6, flat: 0.8 }),
  }, { en: "1:50: the three to six fan leaves of a short shoot as one rounded body of 24 by 22 cm on 270 short shoots (a fan of 1 to 8 cm is 0.2 to 1.6 mm on paper; the rosette is what reads); the stages grow it from the green bud tip; 1:100: 150 rosettes of 30 cm; 1:200: 70 of 36 cm; 1:500: one body of 70 cm at the end of every long shoot, so that leafing out shows at this scale too.", de: "1:50: die drei bis sechs Fächerblätter eines Kurztriebs als ein rundlicher Körper von 24 auf 22 cm an 270 Kurztrieben (ein Fächer von 1 bis 8 cm misst auf dem Papier 0,2 bis 1,6 mm; lesbar ist die Rosette); die Stadien lassen sie aus der grünen Knospenspitze wachsen; 1:100: 150 Rosetten von 30 cm; 1:200: 70 von 36 cm; 1:500: ein Körper von 70 cm am Ende jedes Langtriebs, damit der Austrieb auch in diesem Maßstab sichtbar ist." }, "leaf-sun"),
  part("carpet", { en: "The closed carpet of fallen fan leaves", de: "Der geschlossene Teppich abgefallener Fächerblätter" }, "centre", 20, {
    50: litter(plant, 50, { ...fallen, prefix: "carpet", radiusM: 3.3, rings: 11, leafM: 0, carpet: true, thicknessM: 0.004 }),
    100: litter(plant, 100, { ...fallen, prefix: "carpet", radiusM: 3.3, rings: 11, leafM: 0, carpet: true, thicknessM: 0.006 }),
    200: litter(plant, 200, { ...fallen, prefix: "carpet", radiusM: 3.2, rings: 9, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "carpet", radiusM: 3.1, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50 and 1:100: eleven overlapping patches under the crown that spread from their centres as the leaves come down, a closed carpet and no scatter; 1:200: nine patches; 1:500: one disc.", de: "1:50 und 1:100: elf überlappende Flecken unter der Krone, die sich mit dem Laubfall von ihrer Mitte her ausbreiten, ein geschlossener Teppich und keine Streuung; 1:200: neun Flecken; 1:500: eine Scheibe." }),
  part("litter", { en: "Single fallen fans around the carpet", de: "Einzelne abgefallene Fächer um den Teppich" }, "centre", 4, {
    50: scatter(plant, 50, { ...fallen, prefix: "litter", radiusM: 4.3, handfuls: 170, leafM: 0.08, widthM: 0.09 }),
    100: scatter(plant, 100, { ...fallen, prefix: "litter", radiusM: 4.3, handfuls: 90, leafM: 0.13, widthM: 0.14 }),
  }, { en: "1:50: 170 loose handfuls of two to five single fans of 8 cm on and around the carpet; 1:100: 90 handfuls, fans drawn 13 cm; 1:200 and 1:500: the carpet alone.", de: "1:50: 170 lose Handvoll zu je zwei bis fünf Stück einzelner Fächer von 8 cm auf dem Teppich und darum herum; 1:100: 90 Handvoll, die Fächer 13 cm gezeichnet; 1:200 und 1:500: allein der Teppich." }),
  part("snow", { en: "Snow on the upper side of limbs and long shoots", de: "Schnee auf der Oberseite von Ästen und Langtrieben" }, "centre", 60, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbs(50), ...grown[50].slice(0, 70)], depthM: 0.05, minRadiusM: 0.011, maxSlopeDeg: 55 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbs(100), ...grown[100].slice(0, 40)], depthM: 0.06, minRadiusM: 0.014, maxSlopeDeg: 55 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: limbs(200), depthM: 0.08, minRadiusM: 0.02, maxSlopeDeg: 55 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbs(500), depthM: 0.1, minRadiusM: 0.03, maxSlopeDeg: 55 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and of the 70 longest shoots that rises less than 55 degrees; 1:100: limbs and 40 shoots; 1:200 and 1:500: the limbs.", de: "1:50: ein Grat von 5 cm auf jedem Abschnitt der Äste und der 70 längsten Triebe, der flacher als 55 Grad steigt; 1:100: Äste und 40 Triebe; 1:200 und 1:500: die Äste." }),
];

const limbNumbers = Array.from({ length: 9 }, (_, i) => i + 1);
const sunMarks = [...limbNumbers.flatMap((l) => (l <= 7 ? [`cl-${l}-3`, `cl-${l}-4`] : [`cl-${l}-2`, `cl-${l}-3`])), "cl-leader"];
const shadeMarks = [...limbNumbers.flatMap((l) => (l <= 7 ? [`cl-${l}-1`, `cl-${l}-2`] : [`cl-${l}-1`])), "cl-core"];
type L = Parameters<typeof look>;
/** 🍃️ The looks of the four leaf tissues: a clump is a core on its limb with lobes on the core; the lobes come after their core and leave before it (`lobes`: their own shares for sun and shade), or they hang in the air. */
const leafy = (sun: L, shade: L, lobes: readonly [L[0]?, L[0]?] = []) => ({ "sun-cores": look(...sun), "sun-lobes": look(lobes[0] ?? sun[0], sun[1], sun[2]), "shade-cores": look(...shade), "shade-lobes": look(lobes[1] ?? shade[0], shade[1], shade[2]), "straight-limbs": look(0) });
const isLobe = (id: string): boolean => /-[bc]$/u.test(id);
const season: Season = {
  asset: "ginkgo",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Long shoots grown with the season kit from the limbs of the asset into its leaf clumps; short shoots, buds, catkins, fan leaves, leaf carpet and snow handcrafted on them after descriptions of Ginkgo biloba through the year (sources in the ticket report).", de: "Langtriebe mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubbüschel gewachsen; Kurztriebe, Knospen, Kätzchen, Fächerblätter, Laubteppich und Schnee daran von Hand gebaut, nach Beschreibungen von Ginkgo biloba durchs Jahr (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale with rain", de: "Sturm mit Regen" } },
  materials: [
    tint("ginkgo-bud", { en: "Chestnut-brown bud scales", de: "Kastanienbraune Knospenschuppen" }, "#7d5638"),
    tint("ginkgo-bud-green", { en: "Green bud tips", de: "Grüne Knospenspitzen" }, "#8fa24c"),
    tint("ginkgo-catkin", { en: "Pale yellow pollen catkins", de: "Blassgelbe Pollenkätzchen" }, "#cbc477"),
    tint("ginkgo-catkin-spent", { en: "Spent tan catkins", de: "Verblühte, lohfarbene Kätzchen" }, "#a48d55"),
    tint("ginkgo-leaf-young", { en: "Yellow-green unfolding fans", de: "Gelbgrün austreibende Fächer" }, "#aec25a"),
    tint("ginkgo-leaf-fresh", { en: "Fresh green young fans", de: "Frischgrüne junge Fächer" }, "#84ad4b"),
    tint("ginkgo-leaf-turning", { en: "Fans turning, green veined yellow", de: "Umfärbende Fächer, grün in Gelb" }, "#b4b94a"),
    tint("ginkgo-leaf-lime", { en: "Fans gone lime green on the way to yellow", de: "Auf dem Weg zum Gelb limettengrün gewordene Fächer" }, "#a9c443"),
    tint("ginkgo-leaf-yellow", { en: "Clear yellow autumn fans", de: "Klar gelbe Herbstfächer" }, "#dbbb3d"),
    tint("ginkgo-leaf-gold", { en: "Yellow fans in the shade of the crown", de: "Gelbe Fächer im Schatten der Krone" }, "#cfab35"),
    tint("ginkgo-leaf-dry", { en: "Fans scorched at the margin in drought", de: "Bei Trockenheit am Rand versengte Fächer" }, "#a3a556"),
    tint("ginkgo-litter", { en: "Fresh yellow leaf carpet", de: "Frischer gelber Laubteppich" }, "#d6b642"),
    tint("ginkgo-litter-old", { en: "Leaf carpet gone tan", de: "Lohfarben gewordener Laubteppich" }, "#a98c4c"),
    tint("ginkgo-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "ginkgo-bark": "#7f776b", "ginkgo-bark-young": "#958c7c", "ginkgo-leaf-sun": "#6f9d45", "ginkgo-leaf-shade": "#557f3c", "ginkgo-wood": "#dcc9a0" },
  tissues: [
    tissueOf(plant, "sun-cores", { en: "Sun leaf clumps: the cores on the limbs", de: "Sonnenlaub-Büschel: die Kerne an den Ästen" }, ["ginkgo-leaf-sun"], (id) => !isLobe(id)),
    { ...tissueOf(plant, "sun-lobes", { en: "Sun leaf clumps: the lobes on the cores", de: "Sonnenlaub-Büschel: die Lappen an den Kernen" }, ["ginkgo-leaf-sun"], isLobe), strokes: sunMarks },
    tissueOf(plant, "shade-cores", { en: "Shade leaf clumps: the cores on the limbs", de: "Schattenlaub-Büschel: die Kerne an den Ästen" }, ["ginkgo-leaf-shade"], (id) => !isLobe(id)),
    { ...tissueOf(plant, "shade-lobes", { en: "Shade leaf clumps: the lobes on the cores", de: "Schattenlaub-Büschel: die Lappen an den Kernen" }, ["ginkgo-leaf-shade"], isLobe), strokes: shadeMarks },
    frame.tissue,
  ],
  parts,
  stages: [
    stage(plant, "dormant", leafy([0], [0]), { frame: look(1), twigs: look(1), "short-shoots": look(1), buds: look(1), carpet: look(1, [1, 0.35], ["ginkgo-litter", "ginkgo-litter-old"]), litter: look([1, 0.15], 1, ["ginkgo-litter", "ginkgo-litter-old"]) }, { en: "Bare, gappy cone: stout straight shoots studded with knobby short shoots; the yellow carpet turns tan and thins.", de: "Kahler, lückiger Kegel: kräftige, gerade Triebe, besetzt mit knotigen Kurztrieben; der gelbe Teppich wird lohfarben und lichtet sich." }),
    stage(plant, "bud-swell", leafy([0], [0]), { frame: look(1), twigs: look(1), "short-shoots": look(1), buds: look(1, [1, 1.3], ["ginkgo-bud", "ginkgo-bud-green"]), carpet: look([1, 0], [0.35, 0.2], "ginkgo-litter-old"), litter: look([0.15, 0], 1, "ginkgo-litter-old") }, { en: "The buds on the short shoots swell into small green tips.", de: "Die Knospen auf den Kurztrieben schwellen zu kleinen grünen Spitzen." }),
    stage(plant, "flowering", leafy([[0, 0, 0, 0, 0, 0.5, 1, 1, 1], [0.6, 0.6, 0.6, 0.6, 0.6, 0.75, 0.9, 1, 1], ["ginkgo-leaf-young", "ginkgo-leaf-fresh"]], [[0, 0, 0, 0, 0, 0.45, 1, 1, 1], [0.6, 0.6, 0.6, 0.6, 0.6, 0.75, 0.9, 1, 1], ["ginkgo-leaf-young", "ginkgo-leaf-fresh"]], [[0, 0, 0, 0, 0, 0, 0, 0.6, 1], [0, 0, 0, 0, 0, 0, 0, 0.4, 1]]), { frame: look(1), twigs: look(1), "short-shoots": look([1, 0.4]), buds: look([1, 0], 1.3, "ginkgo-bud-green"), catkins: look([0, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1], [0.5, 1], ["ginkgo-catkin", "ginkgo-catkin-spent"]), rosettes: look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.2, 0.5, 0.8, 0.9, 0.9], ["ginkgo-leaf-young", "ginkgo-leaf-fresh"]) }, { en: "A rosette of tiny yellow-green fans opens on every short shoot, soft pale catkins hang among them.", de: "Auf jedem Kurztrieb öffnet sich eine Rosette winziger gelbgrüner Fächer, weiche, blasse Kätzchen hängen dazwischen." }),
    stage(plant, "full-leaf", leafy([1, 1, ["ginkgo-leaf-fresh", "ginkgo-leaf-sun"]], [1, 1, ["ginkgo-leaf-fresh", "ginkgo-leaf-shade"]]), { frame: look(1), twigs: look(1), "short-shoots": look(0.4), catkins: look([1, 0], 1, "ginkgo-catkin-spent"), rosettes: look([1, 0.6], [0.9, 1], ["ginkgo-leaf-fresh", "ginkgo-leaf-sun"]) }, { en: "The drawn summer crown: clumps of fresh to mid green fans along the limbs, gaps between them.", de: "Die gezeichnete Sommerkrone: Büschel frisch- bis mittelgrüner Fächer entlang der Äste, dazwischen Lücken." }),
    stage(plant, "autumn-colour", leafy([1, 1, ["ginkgo-leaf-sun", "ginkgo-leaf-lime", "ginkgo-leaf-yellow", "ginkgo-leaf-yellow", "ginkgo-leaf-yellow"]], [1, 1, ["ginkgo-leaf-shade", "ginkgo-leaf-lime", "ginkgo-leaf-gold", "ginkgo-leaf-gold", "ginkgo-leaf-gold"]]), { frame: look(1), twigs: look(1), "short-shoots": look(0.4), rosettes: look(0.6, 1, ["ginkgo-leaf-sun", "ginkgo-leaf-lime", "ginkgo-leaf-yellow", "ginkgo-leaf-yellow", "ginkgo-leaf-yellow"]) }, { en: "The whole crown turns at once to one clear yellow; hardly a leaf falls yet.", de: "Die ganze Krone färbt sich auf einmal zu einem klaren Gelb; noch fällt kaum ein Blatt." }),
    stage(plant, "leaf-fall", leafy([[1, 1, 0.9, 0.7, 0.4, 0.1, 0], [1, 0.9, 0.72, 0.58, 0.5, 0.45, 0.45], "ginkgo-leaf-yellow"], [[1, 1, 0.9, 0.7, 0.4, 0.15, 0], [1, 0.9, 0.72, 0.58, 0.5, 0.45, 0.45], "ginkgo-leaf-gold"], [[1, 1, 0.8, 0.5, 0.2, 0, 0], [1, 0.9, 0.7, 0.5, 0.25, 0, 0]]), { frame: look(1), twigs: look(1), "short-shoots": look([0.4, 1]), buds: look([0, 1]), rosettes: look([0.6, 0.6, 0.3, 0], 1, "ginkgo-leaf-yellow"), carpet: look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.05, 1], "ginkgo-litter"), litter: look([0, 1], 1, "ginkgo-litter") }, { en: "Within days all leaves drop, still yellow, into a closed carpet under the tree.", de: "Innert Tagen fallen alle Blätter, noch gelb, zu einem geschlossenen Teppich unter dem Baum." }),
  ],
  weather: {
    snow: { tissues: { "sun-cores": { share: 1, size: 1, material: "ginkgo-snow" }, "sun-lobes": { share: 1, size: 1, material: "ginkgo-snow" }, "shade-cores": { share: 1, size: 1 }, "shade-lobes": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and long shoots; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Langtrieben; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: { "sun-cores": { share: 1, size: 1, material: "ginkgo-leaf-dry" }, "sun-lobes": { share: 0.9, size: 1, material: "ginkgo-leaf-dry" }, "shade-cores": { share: 1, size: 1, material: "ginkgo-leaf-dry" }, "shade-lobes": { share: 0.8, size: 1, material: "ginkgo-leaf-dry" } }, parts: [], notes: { en: "Tough in drought: the fans scorch at the margin, few fall.", de: "Zäh bei Trockenheit: Die Fächer versengen am Rand, wenige fallen." } },
  },
  swatches: swatches({ "ginkgo-bark": "grey", "ginkgo-bark-young": "grey", "ginkgo-leaf-sun": "green", "ginkgo-leaf-shade": "deep", "ginkgo-wood": "cream", "ginkgo-bud": "brown", "ginkgo-bud-green": "fresh", "ginkgo-catkin": "cream", "ginkgo-catkin-spent": "straw", "ginkgo-leaf-young": "fresh", "ginkgo-leaf-fresh": "fresh", "ginkgo-leaf-turning": "straw", "ginkgo-leaf-lime": "fresh", "ginkgo-leaf-yellow": "yellow", "ginkgo-leaf-gold": "yellow", "ginkgo-leaf-dry": "straw", "ginkgo-litter": "yellow", "ginkgo-litter-old": "straw", "ginkgo-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
