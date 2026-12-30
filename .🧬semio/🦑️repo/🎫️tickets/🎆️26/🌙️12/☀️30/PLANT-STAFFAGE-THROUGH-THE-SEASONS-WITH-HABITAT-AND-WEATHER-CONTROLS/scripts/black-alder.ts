/** 🌳️ The seasons of the black alder (Alnus glutinosa): `node black-alder.ts [out.json]` writes `🗂️catalog/🌳️vegetation/black-alder/🍂️season/🔣️.json`.
 *
 * Winter habit: one stem through to the top with a branch every few decimetres, the lower ones nearly level and turned up at the ends, the upper ones ascending; alternate twigs in three rows; at the shoot ends hanging groups of closed purple-brown male catkins, behind them the black woody cones of the last years; leaves late, dark, and shed green.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m04/scaffold.ts — branches on a through-going stem
 * @see https://en.wikipedia.org/wiki/Alnus_glutinosa — Wikipedia, Alnus glutinosa
 * @see https://plants.ces.ncsu.edu/plants/alnus-glutinosa/ — NC State Extension, Alnus glutinosa
 */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { buds, catkins, census, ends, fruit, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./kit/🟦️.ts";
import { scaffold, withWood } from "./m04/scaffold.ts";
import { held, marksOf, scatter, tissueOf, tufts } from "./f04/lib.ts";
import { swatches } from "./m04/swatch.ts";
import { reattached } from "./m04/tube.ts";

const plant = readPlant("black-alder");
const each = <T>(make: (s: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as unknown as Record<Scale, T>;

const boughs = each((s) => scaffold(plant, s, {
  seed: "alder-bough", stem: plant.levels[s].wood.filter((w) => /^(stem-|leader)/u.test(w.id)), taken: plant.levels[s].wood.filter((w) => /^limb-\d+$/u.test(w.id)),
  fromM: 4.2, toM: 18.2, everyM: { 50: 0.36, 100: 0.5, 200: 0.8, 500: 1.5 }[s], divergenceDeg: 137.5, clearM: { 50: 0.7, 100: 0.8, 200: 1, 500: 1.6 }[s], clearDeg: 38,
  limb: (t) => ({ riseDeg: 14 + 36 * t ** 1.2, sagDeg: 12 * (1 - t), upturnDeg: 20 * (1 - 0.5 * t), reach: 0.93 - 0.25 * t ** 4, slender: 70, jitterDeg: 7 }),
  tipRadiusM: { 50: 0.007, 100: 0.01, 200: 0.02, 500: 0.05 }[s], wander: 0.2, minLengthM: { 50: 0.5, 100: 0.6, 200: 0.9, 500: 1.4 }[s],
}));
const habit: Habit = { seed: "alder", spacingM: 0.5, stepM: 0.18, killM: 0.4, inertia: 0.9, light: 0.02, hostRadiusM: 0.085, tipRadiusM: 0.0055, maxLengthM: 1.25, reachM: 0.9, coneDeg: 75, turnDeg: 6, forkDeg: 50, slender: 34, lateralShare: 0.55, tip: "upturned", tipLift: 0.04, tipShare: 0.4, lofts: 235, minLengthM: 0.3, sections: 6 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.66, stepM: 0.24, killM: 0.5, tipRadiusM: 0.01, maxLengthM: 1.1, lofts: 110, minLengthM: 0.45 },
  200: { ...habit, spacingM: 0.9, stepM: 0.3, killM: 0.62, tipRadiusM: 0.02, maxLengthM: 1.3, reachM: 1.1, lofts: 50, minLengthM: 0.6, sections: 5 },
  500: { ...habit, spacingM: 1.5, stepM: 0.45, killM: 1.1, tipRadiusM: 0.05, maxLengthM: 1.6, reachM: 1.6, hostRadiusM: 0.2, lofts: 14, minLengthM: 0.9, sections: 4 },
};
const grown = each((s) => reattached([...plant.levels[s].wood, ...boughs[s]], grow(withWood(plant, s, boughs[s]), s, habits[s])));
const forked: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "alder", phyllotaxis: "alternate", divergenceDeg: 120, nodes: 3, everyM: 0.2, angleDeg: 48, lengthM: 0.28, radiusM: 0.005, lift: 0.12, keep: 0.4 }),
  100: ends(plant, 100, grown[100], { seed: "alder", phyllotaxis: "alternate", divergenceDeg: 120, nodes: 2, everyM: 0.3, angleDeg: 48, lengthM: 0.36, radiusM: 0.01, lift: 0.12, keep: 0.4 }),
  200: [], 500: [],
};
const shoots = each((s) => [...grown[s], ...forked[s]]);
const all = each((s) => [...boughs[s], ...shoots[s]]);

const wood = { material: "alder-twig", tone: 0.36 };
const purple = { material: "alder-catkin", tone: 0.42 };
const violet = { material: "alder-bud", tone: 0.38 };
const black = { material: "alder-cone", tone: 0.16 };
const dark = { material: "alder-cone-old", tone: 0.14 };
const young = { material: "alder-leaf-young", tone: 0.62 };
const fallen = { material: "alder-litter", tone: 0.4 };
const white = { material: "alder-snow", tone: 0.96 };

const shootEnds = (s: Scale) => tips(plant, all[s]);
const behind = (s: Scale, everyM: number, from: number, to: number) => nodes(plant, all[s], { everyM, phyllotaxis: "alternate", divergenceDeg: 120, angleDeg: 55, from, to });

const parts = [
  part("twigs", { en: "Branches on the stem and alternate twigs", de: "Äste am Stamm und wechselständige Zweige" }, "base", 140, {
    50: [...twigSolids(plant, boughs[50], { ...wood, prefix: "bough" }), ...twigSolids(plant, shoots[50], { ...wood, prefix: "twig" })],
    100: [...twigSolids(plant, boughs[100], { ...wood, prefix: "bough" }), ...twigSolids(plant, shoots[100], { ...wood, prefix: "twig" })],
    200: [...twigSolids(plant, boughs[200], { ...wood, prefix: "bough" }), ...twigSolids(plant, shoots[200], { ...wood, prefix: "twig" })],
    500: [...twigSolids(plant, boughs[500], { ...wood, prefix: "bough" }), ...twigSolids(plant, shoots[500], { ...wood, prefix: "twig" })],
  }, { en: "1:50: between the thirteen limbs of the plant a branch on the stem about every 36 cm, nearly level below and ascending above, with side twigs of two orders down to 11 mm; 1:100: a branch every 50 cm, twigs of 15 mm; 1:200: a branch every 80 cm with one row of twigs of 30 mm; 1:500: a branch every 1.5 m and a few twigs of 75 mm, which close the cone of the bare crown.", de: "1:50: zwischen den dreizehn Ästen der Pflanze etwa alle 36 cm ein Ast am Stamm, unten fast waagrecht, oben aufsteigend, mit Seitenzweigen zweier Ordnungen bis 11 mm; 1:100: alle 50 cm ein Ast, Zweige von 15 mm; 1:200: alle 80 cm ein Ast mit einer Reihe Zweige von 30 mm; 1:500: alle 1,5 m ein Ast und wenige Zweige von 75 mm, die den Kegel der kahlen Krone schließen." }, "branch-bark"),
  part("buds", { en: "Stalked violet buds", de: "Gestielte violette Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(shootEnds(50), 50, "exposure"), { ...violet, prefix: "bud", lengthM: 0.011, widthM: 0.005, enlarge: 2 }),
  }, { en: "1:50: the club-shaped, stalked end bud of the fifty most exposed shoots (11 by 5 mm, drawn 22 by 10 mm); 1:100 and coarser: below the printable feature.", de: "1:50: die keulenförmige, gestielte Endknospe der fünfzig freiesten Triebe (11 auf 5 mm, gezeichnet 22 auf 10 mm); 1:100 und gröber: unter der druckbaren Größe." }),
  part("catkins", { en: "Male catkins in hanging groups at the shoot ends", de: "Männliche Kätzchen in hängenden Gruppen an den Triebenden" }, "base", 4, {
    50: catkins(plant, 50, take(shootEnds(50), 170, "chance", { least: 0.15, seed: "catkin" }), { ...purple, prefix: "catkin", lengthM: 0.1, widthM: 0.018, count: 4, hang: 0.9, fanDeg: 15 }),
    100: catkins(plant, 100, take(shootEnds(100), 80, "chance", { least: 0.3, seed: "catkin" }), { ...purple, prefix: "catkin", lengthM: 0.09, widthM: 0.034, count: 1, hang: 0.95 }),
    200: catkins(plant, 200, take(shootEnds(200), 50, "chance", { least: 0.3, seed: "catkin" }), { ...purple, prefix: "catkin", lengthM: 0.13, widthM: 0.067, count: 1, hang: 1 }),
  }, { en: "Drawn at flowering size, the stages shrink them to the closed winter catkin. 1:50: groups of four catkins of 10 cm by 18 mm (in flower; closed 6 cm by 11 mm) at 170 shoot ends; 1:100: every group one hanging body of 90 by 34 mm; 1:200: fifty bodies of 13 by 6.7 cm; 1:500: below the printable feature.", de: "In Blühgröße gezeichnet, die Stadien verkleinern sie zum geschlossenen Winterkätzchen. 1:50: Gruppen aus vier Kätzchen von 10 cm auf 18 mm (blühend; geschlossen 6 cm auf 11 mm) an 170 Triebenden; 1:100: jede Gruppe ein hängender Körper von 90 auf 34 mm; 1:200: fünfzig Körper von 13 auf 6,7 cm; 1:500: unter der druckbaren Größe." }),
  part("cones", { en: "This year's cones", de: "Zapfen dieses Jahres" }, "base", 3, {
    50: fruit(plant, 50, take(behind(50, 0.16, 0.45, 0.9), 70, "chance", { least: 0.25, seed: "cone" }), { ...black, prefix: "cone", form: "capsule", sizeM: 0.017, widthM: 0.012, count: 3, stalkM: 0.004, hang: 0.25, spreadDeg: 34 }),
    100: fruit(plant, 100, take(behind(100, 0.22, 0.45, 0.9), 60, "chance", { least: 0.25, seed: "cone" }), { ...black, prefix: "cone", form: "mass", sizeM: 0.034, widthM: 0.03, stalkM: 0, hang: 0.25 }),
    200: fruit(plant, 200, take(behind(200, 0.3, 0.45, 0.9), 40, "chance", { least: 0.3, seed: "cone" }), { ...black, prefix: "cone", form: "mass", sizeM: 0.06, widthM: 0.05, stalkM: 0, hang: 0.25 }),
  }, { en: "1:50: clusters of three egg-shaped cones of 17 by 12 mm standing off the twig behind the shoot end, at seventy places; 1:100: every cluster one body of 34 mm; 1:200: forty bodies of 6 cm; 1:500: below the printable feature.", de: "1:50: Gruppen aus drei eiförmigen Zapfen von 17 auf 12 mm, die hinter dem Triebende vom Zweig abstehen, an siebzig Stellen; 1:100: jede Gruppe ein Körper von 34 mm; 1:200: vierzig Körper von 6 cm; 1:500: unter der druckbaren Größe." }),
  part("old-cones", { en: "Black cones of earlier years", de: "Schwarze Zapfen früherer Jahre" }, "base", 1.5, {
    50: fruit(plant, 50, take(behind(50, 0.2, 0.15, 0.45), 40, "chance", { least: 0.2, seed: "old" }), { ...dark, prefix: "old-cone", form: "capsule", sizeM: 0.016, widthM: 0.012, count: 2, stalkM: 0.004, hang: 0.4, spreadDeg: 40 }),
    100: fruit(plant, 100, take(behind(100, 0.3, 0.15, 0.45), 34, "chance", { least: 0.2, seed: "old" }), { ...dark, prefix: "old-cone", form: "mass", sizeM: 0.03, widthM: 0.026, stalkM: 0, hang: 0.4 }),
    200: fruit(plant, 200, take(behind(200, 0.4, 0.15, 0.45), 22, "chance", { least: 0.25, seed: "old" }), { ...dark, prefix: "old-cone", form: "mass", sizeM: 0.055, widthM: 0.045, stalkM: 0, hang: 0.4 }),
  }, { en: "1:50: pairs of empty cones of 16 mm further back on the twigs, at forty places; 1:100: one body of 30 mm each; 1:200: 22 bodies of 55 mm; 1:500: below the printable feature.", de: "1:50: Paare leerer Zapfen von 16 mm weiter hinten an den Zweigen, an vierzig Stellen; 1:100: je ein Körper von 30 mm; 1:200: 22 Körper von 55 mm; 1:500: unter der druckbaren Größe." }),
  part("leaf-tufts", { en: "Tufts of rounded leaves at the shoot ends", de: "Büschel rundlicher Blätter an den Triebenden" }, "base", 26, {
    50: tufts(plant, 50, take([...shootEnds(50), ...behind(50, 0.3, 0.5, 0.9)], 340, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", lengthM: 0.3, widthM: 0.26 }),
    100: tufts(plant, 100, take(shootEnds(100), 220, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", lengthM: 0.36, widthM: 0.3 }),
    200: tufts(plant, 200, take(shootEnds(200), 90, "exposure"), { ...young, prefix: "tuft", lengthM: 0.42, widthM: 0.34 }),
    500: tufts(plant, 500, shootEnds(500), { ...young, prefix: "tuft", lengthM: 0.8, widthM: 0.66 }),
  }, { en: "1:50: the four to six leaves of a shoot end as one rounded body of 30 by 26 cm at 340 shoot ends and nodes (a leaf of 4 to 10 cm is 1 to 2 mm on paper; the tuft is what reads on a tree of 20 m); the stages grow it from the opening bud; 1:100: 220 tufts of 36 cm; 1:200: 90 of 42 cm; 1:500: one body of 80 cm at every shoot end, so that leafing out shows at this scale too.", de: "1:50: die vier bis sechs Blätter eines Triebendes als ein rundlicher Körper von 30 auf 26 cm an 340 Triebenden und Knoten (ein Blatt von 4 bis 10 cm misst auf dem Papier 1 bis 2 mm; lesbar ist an einem Baum von 20 m das Büschel); die Stadien lassen es aus der aufbrechenden Knospe wachsen; 1:100: 220 Büschel von 36 cm; 1:200: 90 von 42 cm; 1:500: ein Körper von 80 cm an jedem Triebende, damit der Austrieb auch in diesem Maßstab sichtbar ist." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 24, {
    50: scatter(plant, 50, { ...fallen, prefix: "litter", radiusM: 4.6, handfuls: 110, leafM: 0.075, widthM: 0.062 }),
    100: scatter(plant, 100, { ...fallen, prefix: "litter", radiusM: 4.6, handfuls: 90, leafM: 0.1, widthM: 0.085 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 4.2, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 4.4, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 110 loose handfuls of two to five round leaves of 7.5 cm; 1:100: 90 handfuls, the leaves drawn 10 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 110 lose Handvoll zu je zwei bis fünf Stück runder Blätter von 7,5 cm; 1:100: 90 Handvoll, die Blätter 10 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 120, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood.filter((w) => w.id.startsWith("limb")), ...boughs[50], ...grown[50].slice(0, 70)], depthM: 0.045, minRadiusM: 0.009 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood.filter((w) => w.id.startsWith("limb")), ...boughs[100], ...grown[100].slice(0, 30)], depthM: 0.05, minRadiusM: 0.012 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood.filter((w) => w.id.startsWith("limb")), ...boughs[200]], depthM: 0.07, minRadiusM: 0.02 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood.filter((w) => w.id.startsWith("limb")), ...boughs[500]], depthM: 0.1, minRadiusM: 0.04 }),
  }, { en: "1:50: a ridge of 4.5 cm on every stretch of limb, branch and stronger twig that rises less than 50 degrees; 1:100: on limbs, branches and the strongest twigs; 1:200 and 1:500: on limbs and branches.", de: "1:50: ein 4,5 cm hoher Grat auf jedem Abschnitt von Ast und kräftigerem Zweig, der flacher als 50 Grad steigt; 1:100: auf Ästen und den kräftigsten Zweigen; 1:200 und 1:500: auf den Ästen." }),
];

/** 🔗️ The leaf mass a drawn leaf mark (`leaf-<mass>-<n>`) or lobe arc (`arc-<mass>`) of the plant belongs to. */
const massOf = (mark: string): string | undefined => /^(leaf|arc)-/u.test(mark) ? mark.replace(/-mvs$/u, "").replace(/^leaf-(.*)-\d+$/u, "$1").replace(/^arc-/u, "") : undefined;
const carried = held(plant, [...plant.levels[50].wood, ...all[50]]);
const both = <T>(first: T, last: T = first) => ({ "leaves-first": first, "leaves-last": last });
const bare = both(look(0));
const season: Season = {
  asset: "black-alder",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Branches set on the stem by hand-tuned rules, twigs grown with the season kit into the leaf masses, organs placed and sized after descriptions of Alnus glutinosa (sources in the ticket report).", de: "Äste nach von Hand abgestimmten Regeln an den Stamm gesetzt, Zweige mit dem Jahreszeiten-Baukasten in die Laubmassen gewachsen, Organe nach Beschreibungen von Alnus glutinosa gesetzt und bemessen (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstill" }, "fresh-breeze": { en: "Fresh breeze", de: "Frische Brise" }, gale: { en: "Gale with rain", de: "Sturm mit Regen" } },
  summary: { en: "A riverbank black alder of about 45 years, 20 m high: one straight, dark, fissured stem runs through to the top from a flared base with surface roots at the waterline, short limbs in a spiral carry a conical-ovoid, open crown.", de: "Eine Schwarz-Erle am Flussufer von etwa 45 Jahren, 20 m hoch: Ein gerader, dunkler, rissiger Stamm läuft von einem ausgestellten Fuß mit Oberflächenwurzeln an der Wasserlinie bis zum Gipfel durch, kurze Äste in einer Spirale tragen eine kegelig-eiförmige, offene Krone." },
  materials: [
    tint("alder-twig", { en: "Olive-brown twig bark with pale lenticels", de: "Olivbraune Zweigrinde mit hellen Lentizellen" }, "#5f5448", { emissivity: 0.95 }),
    tint("alder-bud", { en: "Violet-brown, waxy bud scales", de: "Violettbraune, bereifte Knospenschuppen" }, "#6d566b"),
    tint("alder-catkin", { en: "Closed purple-brown male catkins", de: "Geschlossene, purpurbraune männliche Kätzchen" }, "#6f4a52"),
    tint("alder-catkin-green", { en: "Young green catkins", de: "Junge, grüne Kätzchen" }, "#7d8a58"),
    tint("alder-catkin-flower", { en: "Flowering catkins, yellow-brown with red scales", de: "Blühende Kätzchen, gelbbraun mit roten Schuppen" }, "#b5975a"),
    tint("alder-catkin-spent", { en: "Spent brown catkins", de: "Verblühte, braune Kätzchen" }, "#7c6248"),
    tint("alder-cone", { en: "Woody black-brown cones", de: "Verholzte, schwarzbraune Zapfen" }, "#2f2823"),
    tint("alder-cone-old", { en: "Weathered black cones", de: "Verwitterte, schwarze Zapfen" }, "#28241f"),
    tint("alder-cone-green", { en: "Hard green cones", de: "Harte, grüne Zapfen" }, "#6c8a4b"),
    tint("alder-cone-ripe", { en: "Ripening dark-brown cones", de: "Reifende, dunkelbraune Zapfen" }, "#4d3a2a"),
    tint("alder-leaf-young", { en: "Sticky, glossy young leaves", de: "Klebrige, glänzende junge Blätter" }, "#86a84e"),
    tint("alder-leaf-fresh", { en: "Fresh green leaves", de: "Frischgrüne Blätter" }, "#62903f"),
    tint("alder-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpfe, dunkle Spätsommerblätter" }, "#3b5a31"),
    tint("alder-leaf-dull", { en: "Late leaves, dull olive green", de: "Späte Blätter, stumpf olivgrün" }, "#4a6234"),
    tint("alder-leaf-black", { en: "Leaves shed blackish", de: "Schwärzlich fallende Blätter" }, "#434a30"),
    tint("alder-leaf-fall", { en: "Leaves shed green to blackish olive", de: "Grün bis schwärzlich-oliv fallende Blätter" }, "#565e38"),
    tint("alder-leaf-dry", { en: "Leaves browning in drought", de: "Bei Trockenheit bräunende Blätter" }, "#7d7a45"),
    tint("alder-litter", { en: "Fallen leaves, olive turning black", de: "Falllaub, oliv, schwarz werdend" }, "#4b4a33"),
    tint("alder-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "alder-bark": "#4d4841", "alder-bark-young": "#665e52", "alder-wood": "#c99f78", "alder-leaf-sun": "#42693a", "alder-leaf-shade": "#345430" },
  tissues: [
    { ...tissueOf(plant, "leaves-first", { en: "Leaf masses that hold wood: they open first and fall last", de: "Laubmassen, die Holz umschließen: Sie treiben zuerst aus und fallen zuletzt" }, ["alder-leaf-sun", "alder-leaf-shade"], (id) => carried.has(id)), strokes: marksOf(plant, (id) => massOf(id) !== undefined && carried.has(massOf(id)!)) },
    { ...tissueOf(plant, "leaves-last", { en: "Outer leaf masses that lean on their neighbours: they open last and fall first", de: "Äußere Laubmassen, die sich an ihre Nachbarn lehnen: Sie treiben zuletzt aus und fallen zuerst" }, ["alder-leaf-sun", "alder-leaf-shade"], (id) => !carried.has(id)), strokes: marksOf(plant, (id) => massOf(id) !== undefined && !carried.has(massOf(id)!)) },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), catkins: look(1, [0.6, 0.62], "alder-catkin"), cones: look(1), "old-cones": look(1), litter: look([1, 0.2]) }, { en: "Bare cone of branches, dotted with black cones and closed purple catkins.", de: "Kahler Kegel aus Ästen, gesprenkelt mit schwarzen Zapfen und geschlossenen, purpurnen Kätzchen." }),
    stage(plant, "flowering", bare, { twigs: look(1), buds: look(1, [1, 1.2]), catkins: look(1, [0.62, 1], ["alder-catkin", "alder-catkin-flower"]), cones: look([1, 0.7]), "old-cones": look(1), litter: look([0.2, 0]) }, { en: "The catkins lengthen and hang yellow-brown from the bare shoots.", de: "Die Kätzchen strecken sich und hängen gelbbraun an den kahlen Trieben." }),
    stage(plant, "leaf-out", both(look([0, 0, 0, 0, 0.2, 0.5, 0.85, 1, 1], 1, ["alder-leaf-young", "alder-leaf-fresh"]), look([0, 0, 0, 0, 0, 0, 0, 0.5, 1], 1, ["alder-leaf-young", "alder-leaf-fresh"])), { twigs: look(1), buds: look([1, 0], 1.2), catkins: look([1, 0.3, 0], 1, ["alder-catkin-flower", "alder-catkin-spent"]), cones: look([0.7, 0]), "old-cones": look(1), "leaf-tufts": look([0, 1, 1, 1, 1, 1, 1, 0.9, 0.8], [0.2, 0.55, 0.8, 0.95, 1], ["alder-leaf-young", "alder-leaf-fresh"]) }, { en: "The violet buds open into small tufts of glossy young leaves at every shoot end, which close into the crown at the end; the spent catkins drop.", de: "Die violetten Knospen öffnen sich zu kleinen Büscheln glänzender junger Blätter an jedem Triebende, die sich am Ende zur Krone schließen; die verblühten Kätzchen fallen." }),
    stage(plant, "full-leaf", both(look(1, 1, ["alder-leaf-fresh", "alder-leaf-sun"])), { twigs: look(1), "old-cones": look(1), "leaf-tufts": look([0.8, 0.5], 1, ["alder-leaf-fresh", "alder-leaf-sun"]), cones: look([0, 1], [0.3, 1], "alder-cone-green") }, { en: "Dense dark crown; hard green cones swell behind the shoot ends.", de: "Dichte, dunkle Krone; hinter den Triebenden schwellen harte grüne Zapfen." }),
    stage(plant, "cones-ripe", both(look(1, 1, ["alder-leaf-sun", "alder-leaf-late"]), look(1, 1, ["alder-leaf-sun", "alder-leaf-dull"])), { twigs: look(1), "old-cones": look(1), "leaf-tufts": look(0.5, 1, ["alder-leaf-sun", "alder-leaf-late"]), cones: look(1, 1, ["alder-cone-green", "alder-cone-ripe"]), catkins: look([0, 0.7], [0.3, 0.5], "alder-catkin-green"), buds: look([0, 0.6]) }, { en: "Cones turn brown and woody; next year's catkins appear, still green.", de: "Die Zapfen werden braun und holzig; die Kätzchen fürs nächste Jahr erscheinen, noch grün." }),
    stage(plant, "leaf-fall", both(look([1, 0.92, 0.78, 0.6, 0.42, 0.26, 0.12, 0.04, 0], 1, ["alder-leaf-late", "alder-leaf-late", "alder-leaf-black"]), look([1, 0.7, 0.4, 0.15, 0, 0, 0, 0, 0], 1, ["alder-leaf-dull", "alder-leaf-fall"])), { twigs: look(1), "old-cones": look(1), "leaf-tufts": look([0.5, 0.5, 0.3, 0], [1, 0.8], ["alder-leaf-late", "alder-leaf-fall"]), cones: look(1, 1, ["alder-cone-ripe", "alder-cone"]), catkins: look([0.7, 1], [0.5, 0.6], ["alder-catkin-green", "alder-catkin"]), buds: look([0.6, 1]), litter: look([0, 1]) }, { en: "No autumn colour: the leaves drop green to blackish olive, mass by mass, down to single tufts; cones and catkins show.", de: "Keine Herbstfärbung: Die Blätter fallen grün bis schwärzlich-oliv, Masse um Masse, bis auf einzelne Büschel; Zapfen und Kätzchen werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: both({ share: 1, size: 1, material: "alder-snow" }), parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; early wet snow whitens the leaves that are still green.", de: "Schneegrate auf Ästen und Zweigen; früher Nassschnee macht das noch grüne Laub weiß." } },
    drought: { tissues: both({ share: 1, size: 1, material: "alder-leaf-dull" }, { share: 0.4, size: 1, material: "alder-leaf-dry" }), parts: [], notes: { en: "Away from water the alder suffers quickly: leaves brown from the edge and are shed early.", de: "Ohne Wasser leidet die Erle rasch: Die Blätter bräunen vom Rand her und fallen früh." } },
  },
  swatches: swatches({
    "alder-bark": "bark", "alder-bark-young": "twig", "alder-wood": "pale-wood", "alder-leaf-sun": "leaf", "alder-leaf-shade": "leaf-shade",
    "alder-twig": "twig", "alder-bud": "bud", "alder-catkin": "catkin-purple", "alder-catkin-green": "fruit-green", "alder-catkin-flower": "catkin-yellow", "alder-catkin-spent": "fruit-brown",
    "alder-cone": "fruit-black", "alder-cone-old": "fruit-black", "alder-cone-green": "fruit-green", "alder-cone-ripe": "fruit-brown",
    "alder-leaf-young": "leaf-young", "alder-leaf-fresh": "leaf", "alder-leaf-late": "leaf-shade", "alder-leaf-fall": "leaf-dark", "alder-leaf-dull": "leaf-shade", "alder-leaf-black": "leaf-dark", "alder-leaf-dry": "leaf-brown", "alder-litter": "leaf-dark", "alder-snow": "snow",
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
