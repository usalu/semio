/** 🍁️ The seasons of the field maple (Acer campestre): `node field-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/field-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: several stems, a dense rounded crown of many short, thin, wide-angled opposite twigs, the two- to five-year-old ones with pale corky ridges, small grey-brown buds, loose upright yellow-green corymbs with the young leaves, small double samaras with the wings in one line, butter-yellow autumn colour.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./maple.ts — corymbs, samara bunches, cork, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { cork, samaras, swatchesOf } from "./maple.ts";
import { bunches, carriers, domes, faceSites, fallen, knobs, patchSets, rooted, tufts } from "../f03/lib.ts";

const plant = readPlant("field-maple");

const habit: Habit = { seed: "field", spacingM: 0.6, stepM: 0.16, killM: 0.46, inertia: 0.82, light: 0.08, hostRadiusM: 0.13, tipRadiusM: 0.005, maxLengthM: 3.2, reachM: 1.6, coneDeg: 68, turnDeg: 13, slender: 22, lateralShare: 0.7, leaderShare: 0.68, forkDeg: 58, tip: "straight", lofts: 150, minLengthM: 0.3 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.66, stepM: 0.2, killM: 0.55, reachM: 1.5, tipRadiusM: 0.01, lofts: 120, minLengthM: 0.45 },
  200: { ...habit, spacingM: 0.9, stepM: 0.28, killM: 0.8, reachM: 2, maxLengthM: 3, tipRadiusM: 0.02, lateralShare: 0.85, slender: 16, lofts: 60, minLengthM: 0.6 },
  500: { ...habit, spacingM: 1.4, stepM: 0.4, killM: 1.25, reachM: 2.8, maxLengthM: 3.6, tipRadiusM: 0.046, lateralShare: 1, slender: 10, lofts: 24, minLengthM: 0.8, hostRadiusM: 0.14 },
};
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const carried = Object.fromEntries(SCALES.map((s) => [s, s > 100 ? [] : carriers(plant, s, grown[s], { seed: "field", share: 0.78, tipRadiusM: habits[s].tipRadiusM })])) as unknown as Record<Scale, Twig[]>;
const forked = {
  50: ends(plant, 50, grown[50], { seed: "field", phyllotaxis: "opposite", nodes: 3, everyM: 0.13, angleDeg: 62, lengthM: 0.17, radiusM: 0.005, lift: 0.1, keep: 0.42 }),
  100: ends(plant, 100, grown[100], { seed: "field", phyllotaxis: "opposite", nodes: 2, everyM: 0.2, angleDeg: 62, lengthM: 0.24, radiusM: 0.01, lift: 0.1, keep: 0.4 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "field-twig", tone: 0.34, prefix: "twig" };
const shoot = { material: "field-twig", tone: 0.34, prefix: "shoot" };
const ridge = { material: "field-cork", tone: 0.6, prefix: "cork" };
const brown = { material: "field-bud", tone: 0.32 };
const lime = { material: "field-flower", tone: 0.8 };
const young = { material: "field-leaf-young", tone: 0.64 };
const key = { material: "field-key-green", tone: 0.66 };
const stalk = { material: "field-stalk", tone: 0.6 };
const leafFall = { material: "field-litter", tone: 0.76 };
const white = { material: "field-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 64, lastM, from: 0.3, to: 0.94 });
const sun = (m: { readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "field-keys", sinkM: 0.01, of: sun, spreadDeg: 60, down: 0.35 });
const leaf = outline({ kind: "palmate", lengthM: 0.085, widthM: 0.09, lobes: 5, depth: 0.5, stalk: 0.4 });
const leafCoarse = outline({ kind: "palmate", lengthM: 0.15, widthM: 0.16, lobes: 3, depth: 0.45, stalk: 0.34 });

const parts = [
  part("twigs", { en: "Dense, wide-angled opposite branching", de: "Dichte, sparrig gegenständige Verzweigung" }, "base", 38, {
    50: twigSolids(plant, [...grown[50], ...carried[50]], wood), 100: twigSolids(plant, [...grown[100], ...carried[100]], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: the short, crooked branches of two orders that lead into every leaf mass, ends at the printable 10 mm; 1:100: fewer branches, 20 mm ends; 1:200: the leading branches at 40 mm; 1:500: the main forks of the stems, which close the round outline.", de: "1:50: die kurzen, krummen Zweige zweier Ordnungen, die in jede Laubmasse führen, Enden mit den druckbaren 10 mm; 1:100: weniger Zweige, Enden 20 mm; 1:200: die Leitzweige mit 40 mm; 1:500: die Hauptgabeln der Stämme, die den runden Umriss schliessen." }, "limb-bark"),
  part("shoots", { en: "Short thin shoots in opposite pairs", de: "Kurze, dünne, gegenständige Triebe" }, "base", 4, {
    50: twigSolids(plant, forked[50], shoot), 100: twigSolids(plant, forked[100], shoot),
  }, { en: "Shown while the crown is bare or leafing out; the full crown hides them. 1:50: pairs of 17 cm shoots at three nodes 13 cm apart near every branch end, standing off at 62 degrees, drawn at the printable 10 mm (true 2 to 3 mm); 1:100: pairs of 24 cm at two nodes; 1:200 and 1:500: below the printable feature.", de: "Gezeigt, solange die Krone kahl ist oder austreibt; die volle Krone verdeckt sie. 1:50: Paare 17 cm langer Triebe an drei Knoten im Abstand von 13 cm nahe jedem Zweigende, im Winkel von 62 Grad abstehend, mit den druckbaren 10 mm gezeichnet (wahr 2 bis 3 mm); 1:100: Paare von 24 cm an zwei Knoten; 1:200 und 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("cork", { en: "Corky ridges on older twigs", de: "Korkleisten an älteren Zweigen" }, "base", 3, {
    50: cork(plant, 50, grown[50], { ...ridge, heightM: 0.008, from: 0.12, to: 0.82, stepM: 0.11, minRadiusM: 0.0055, maxRadiusM: 0.018 }),
    100: cork(plant, 100, grown[100], { ...ridge, heightM: 0.012, from: 0.12, to: 0.8, stepM: 0.18, minRadiusM: 0.011, maxRadiusM: 0.024 }),
  }, { en: "Shown while the crown is bare or leafing out. 1:50: a pale winged sleeve, one solid a branch, over the stretch between 11 and 36 mm thick, 8 mm proud on two sides (true 3 to 6 mm), which makes these twigs flat-edged and light; 1:100: 12 mm proud on branches of 22 to 48 mm; 1:200 and 1:500: below the printable feature, the bark colour stays.", de: "Gezeigt, solange die Krone kahl ist oder austreibt. 1:50: eine helle, geflügelte Hülle, ein Körper je Zweig, über dem 11 bis 36 mm starken Abschnitt, auf zwei Seiten 8 mm vorstehend (wahr 3 bis 6 mm), die diese Zweige kantig und hell macht; 1:100: 12 mm vorstehend an Zweigen von 22 bis 48 mm; 1:200 und 1:500: unter der druckbaren Grösse, die Rindenfarbe bleibt." }, "limb-bark"),
  part("buds", { en: "Small grey-brown buds", de: "Kleine graubraune Knospen" }, "base", 0.1, {
    50: buds(plant, 50, take(ends50, 260, "exposure"), { ...brown, prefix: "bud", lengthM: 0.013, widthM: 0.0105 }),
  }, { en: "1:50: the end bud of the outer shoots at its swollen size of 7 mm, drawn 13 by 10.5 mm and shown at three quarters of it while dormant (true 3 to 5 mm); 1:100 to 1:500: below the printable feature.", de: "1:50: die Endknospe der äusseren Triebe in ihrer geschwollenen Grösse von 7 mm, 13 auf 10,5 mm gezeichnet und in der Winterruhe zu drei Vierteln gezeigt (wahr 3 bis 5 mm); 1:100 bis 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Loose upright yellow-green corymbs", de: "Lockere, aufrechte gelbgrüne Doldenrispen" }, "base", 5, {
    50: domes(plant, 50, take(ends50, 220, "chance", { least: 0.2, seed: "bloom" }), { ...lime, prefix: "flower", widthM: 0.075, heightM: 0.055, count: 3, pitchM: 0.06, rise: 0.8 }),
    100: blossom(plant, 100, take(ends100, 110, "chance", { least: 0.3, seed: "bloom" }), { ...lime, prefix: "flower", form: "mass", flowerM: 0.05, lengthM: 0.06, widthM: 0.06, hang: 0 }),
  }, { en: "1:50: loose upright clusters of 5 to 7 cm at the end and the two nodes below it of about half the shoots, the three of a shoot one solid; 1:100: one 6 cm mass each; 1:200 and 1:500: the pale young foliage carries the yellow-green.", de: "1:50: lockere, aufrechte Blütenstände von 5 bis 7 cm am Ende und an den zwei Knoten darunter bei etwa der Hälfte der Triebe, die drei eines Triebs ein Körper; 1:100: je eine 6 cm grosse Masse; 1:200 und 1:500: das helle junge Laub trägt das Gelbgrün." }, "leaf-sun"),
  part("tufts", { en: "Small blunt-lobed leaves at the shoot ends", de: "Kleine stumpflappige Blätter an den Triebenden" }, "base", 9, {
    50: tufts(plant, 50, take(ends50, 340, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leaf, count: 6, pitchM: 0.03, stepDeg: 90, spreadDeg: 66, droop: 0.1 }),
    100: leaves(plant, 100, take(ends100, 200, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leafCoarse, count: 2, spreadDeg: 66 }),
    200: blossom(plant, 200, take(tips(plant, grown[200]), 60, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.12, lengthM: 0.24, widthM: 0.2, hang: 0 }),
  }, { en: "1:50: three pairs of five-lobed leaves of 8.5 cm down the end of most shoots, as sheets with the true outline, one solid a shoot; 1:100: one pair of three-lobed leaves drawn 15 cm; 1:200: one mass of 24 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50: drei Paare fünflappiger Blätter von 8,5 cm am Ende der meisten Triebe, als Blätter mit wahrem Umriss, ein Körper je Trieb; 1:100: ein Paar dreilappiger Blätter, 15 cm gezeichnet; 1:200: eine Masse von 24 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("keys", { en: "Bunches of small double samaras with wings in one line, on the face of the crown", de: "Büschel kleiner Flügelnüsse mit waagrecht gespreizten Flügeln an der Kronenoberfläche" }, "base", 5, {
    50: bunches(plant, 50, face(50, 190), { ...key, prefix: "keys", wingM: 0.045, widthM: 0.018, count: 6, tiltDeg: 20, bodyM: 0.09 }),
    100: knobs(plant, 100, face(100, 150), { ...key, prefix: "keys", radiusM: 0.04, outM: 0, dropM: 0 }),
    200: knobs(plant, 200, face(200, 80), { ...key, prefix: "keys", radiusM: 0.065, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: bunches of three double samaras spread on the outer leaves all over the crown, each bunch a low dome of 9 cm with six wing sheets drawn 45 by 18 mm on it (true 25 to 30 mm), opposite wings in one line; 1:100: every bunch one mass of 8 cm; 1:200: fewer masses of 13 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: Büschel aus drei Doppelnüsschen, über die ganze Krone auf dem äusseren Laub ausgebreitet, jedes Büschel eine flache Kuppe von 9 cm mit sechs Flügelblättern darauf, 45 auf 18 mm gezeichnet (wahr 25 bis 30 mm), gegenüberliegende Flügel in einer Linie; 1:100: jedes Büschel eine Masse von 8 cm; 1:200: weniger Massen von 13 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Samaras that stay on the bare twigs", de: "Flügelnüsse, die an den kahlen Zweigen bleiben" }, "base", 2, {
    50: samaras(plant, 50, take(sides(50, 0.1, 0.4), 70, "chance", { least: 0.3, seed: "keys" }), { ...key, prefix: "held", wingM: 0.032, widthM: 0.012, pairs: 3, stalkM: 0.06, hang: 0.55, openDeg: 180, stalk: { ...stalk, prefix: "held" } }),
    100: fruit(plant, 100, take(sides(100, 0.16, 0.4), 70, "chance", { least: 0.3, seed: "keys" }), { ...key, prefix: "held", form: "mass", sizeM: 0.07, widthM: 0.065, stalkM: 0, hang: 0.55 }),
  }, { en: "Shown from leaf fall into winter. 1:50: bunches of three brown double samaras on a 6 cm stalk that nods from the nodes of the outer branches, the pair spread flat; 1:100: every bunch one mass of 7 cm; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter. 1:50: Büschel aus drei braunen Doppelnüsschen an 6 cm langem, nickendem Stiel an den Knoten der äusseren Zweige, das Paar waagrecht gespreizt; 1:100: jedes Büschel eine Masse von 7 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 14, {
    50: fallen(plant, 50, { ...leafFall, prefix: "litter", radiusM: 4.7, rings: 40, leafM: 0.08, widthM: 0.075, density: 0.55 }),
    100: fallen(plant, 100, { ...leafFall, prefix: "litter", radiusM: 4.7, rings: 26, leafM: 0.1, widthM: 0.09, density: 0.6 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 4, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 4.1, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 40 rings of leaves of 8 cm; 1:100: 26 rings, the leaves drawn 10 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 40 Ringe aus 8 cm grossen Blättern; 1:100: 26 Ringe, die Blätter 10 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of stems and branches", de: "Schnee auf der Oberseite von Stämmen und Zweigen" }, "centre", 60, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.04, minRadiusM: 0.01 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.05, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.06, minRadiusM: 0.024 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.1, minRadiusM: 0.046 }),
  }, { en: "1:50: a ridge of 4 cm on every stretch of stem and branch from 20 mm that rises less than 50 degrees; 1:100: from 28 mm; 1:200: on wood from 48 mm; 1:500: on the stems and limbs.", de: "1:50: ein 4 cm hoher Grat auf jedem Abschnitt von Stamm und Zweig ab 20 mm, der flacher als 50 Grad steigt; 1:100: ab 28 mm; 1:200: auf Holz ab 48 mm; 1:500: auf Stämmen und Ästen." }),
];

const [TOP, MID, LOW] = patchSets(plant, sun, [0.26, 0.42, 0.32], { seed: "field", height: 0.4, lobes: 2 }) as [string[], string[], string[]];
type Looked = ReturnType<typeof look>;
const crown = (top: Looked, mid: Looked, low: Looked, shade: Looked) => ({ "crown-top": top, "crown-mid": mid, "crown-low": low, "shade-leaves": shade });
const bare = crown(look(0), look(0), look(0), look(0));
const [YOUNG, FRESH, LATE, BUTTER, GOLD, TURN, LIME, AMBER] = ["field-leaf-young", "field-leaf-fresh", "field-leaf-late", "field-leaf-butter", "field-leaf-gold", "field-leaf-turning", "field-leaf-lime", "field-leaf-amber"] as const;
const GROW = look([0, 0, 0, 0, 0, 0, 0.3, 0.7, 1], [0.86, 0.86, 0.86, 0.86, 0.86, 0.86, 0.86, 0.93, 1], [YOUNG, FRESH]);
const wooded = { twigs: look(1), cork: look(1) };

const GONE = [1, 1, 0, 0, 0, 0, 0, 0, 0];
const BACK = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const season: Season = {
  asset: "field-maple",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the stems and limbs of the asset into its leaf masses and tuned by eye against descriptions of Acer campestre in winter, flower, leaf and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Stämmen und Ästen des Assets in seine Laubmassen gewachsen und nach Augenmass an Beschreibungen von Acer campestre im Winter, in Blüte, Laub und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" }, "summer-downpour": { en: "Downpour", de: "Platzregen" } },
  materials: [
    tint("field-twig", { en: "Brown bark of thin twigs", de: "Braune Rinde dünner Zweige" }, "#6d5b47", { emissivity: 0.95 }),
    tint("field-cork", { en: "Pale buff cork ridges", de: "Helle, lederbraune Korkleisten" }, "#a8967a", { emissivity: 0.95 }),
    tint("field-bud", { en: "Grey-brown bud scales with downy tips", de: "Graubraune Knospenschuppen mit flaumiger Spitze" }, "#74604c"),
    tint("field-bud-open", { en: "Swollen buds showing green tips", de: "Geschwollene Knospen mit grünen Spitzen" }, "#8a9455"),
    tint("field-flower", { en: "Yellow-green flowers", de: "Gelbgrüne Blüten" }, "#b9c75c"),
    tint("field-flower-late", { en: "Fading flowers", de: "Verblühende Blüten" }, "#9da25a"),
    tint("field-leaf-young", { en: "Downy unfolding leaves, yellow-green tinged red", de: "Flaumige austreibende Blätter, gelbgrün mit rötlichem Hauch" }, "#a4a455"),
    tint("field-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrünes junges Laub" }, "#86a84f"),
    tint("field-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpf dunkles Spätsommerlaub" }, "#4f6936"),
    tint("field-leaf-turning", { en: "Leaves beginning to yellow", de: "Vergilbendes Laub" }, "#8b9640"),
    tint("field-leaf-lime", { en: "Leaves turning, clear yellow-green", de: "Umfärbendes Laub, klares Gelbgrün" }, "#b4bf48"),
    tint("field-leaf-amber", { en: "Single limbs gone orange-gold", de: "Einzelne Äste in Orangegold" }, "#d9983a"),
    tint("field-leaf-butter", { en: "Butter-yellow autumn leaves", de: "Buttergelbes Herbstlaub" }, "#dcc353"),
    tint("field-leaf-gold", { en: "Golden-yellow autumn leaves", de: "Goldgelbes Herbstlaub" }, "#d6ab3b"),
    tint("field-leaf-dry", { en: "Leaves curled and dulled in drought", de: "Bei Trockenheit eingerolltes, stumpfes Laub" }, "#878a4e"),
    tint("field-leaf-frost", { en: "Young leaves browned by late frost", de: "Vom Spätfrost gebräuntes junges Laub" }, "#5d5237"),
    tint("field-key-green", { en: "Green downy samaras", de: "Grüne, flaumige Flügelnüsse" }, "#8fab57"),
    tint("field-key-red", { en: "Samara wings flushed red", de: "Rötlich überlaufene Fruchtflügel" }, "#b0695a"),
    tint("field-key", { en: "Brown ripe samaras", de: "Braune reife Flügelnüsse" }, "#9b7c56"),
    tint("field-stalk", { en: "Green stalks", de: "Grüne Stiele" }, "#8aa257"),
    tint("field-litter", { en: "Fallen leaves, yellow", de: "Falllaub, gelb" }, "#cfb24e"),
    tint("field-litter-old", { en: "Browned fallen leaves", de: "Gebräuntes Falllaub" }, "#8a7049"),
    tint("field-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "maple-bark": "#7b7468", "maple-bark-young": "#84796a", "maple-wood": "#d8c59d", "maple-leaf-sun": "#4a6e35", "maple-leaf-shade": "#3a5a2f" },
  tissues: [
    { id: "shade-leaves", title: { en: "Shade leaves of the inner crown", de: "Schattenlaub der inneren Krone" }, materials: ["maple-leaf-shade"], strokes: ["fol-core", "mvb-fol-core", "crown-fol-core"], pivot: "centre" },
    { id: "crown-top", title: { en: "Sun leaves of the limbs and flanks that turn first", de: "Sonnenlaub der Äste und Flanken, die zuerst färben" }, materials: ["maple-leaf-sun"], ids: TOP, pivot: "centre" },
    { id: "crown-mid", title: { en: "Sun leaves of the main crown", de: "Sonnenlaub der Hauptkrone" }, materials: ["maple-leaf-sun"], ids: MID, strokes: ["fol-", "mvb-fol-", "crown-fol-"], pivot: "centre" },
    { id: "crown-low", title: { en: "Sun leaves of the limbs that turn last", de: "Sonnenlaub der Äste, die zuletzt färben" }, materials: ["maple-leaf-sun"], ids: LOW, pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { ...wooded, shoots: look(1), buds: look(1, 0.75), "keys-held": look([0.3, 0.1], 1, "field-key"), litter: look([1, 0.1], 1, ["field-litter", "field-litter-old"]) }, { en: "Bare: a dense round broom of thin twigs, the older ones pale and angular with cork; a few brown samaras.", de: "Kahl: ein dichter, runder Besen dünner Zweige, die älteren hell und kantig vom Kork; einige braune Flügelnüsse." }),
    stage(plant, "bud-swell", bare, { ...wooded, shoots: look(1), buds: look(1, [0.75, 1], ["field-bud", "field-bud-open"]), "keys-held": look([0.1, 0], 1, "field-key"), litter: look([0.1, 0], 1, "field-litter-old") }, { en: "Still bare; the small buds swell and show green tips.", de: "Noch kahl; die kleinen Knospen schwellen und zeigen grüne Spitzen." }),
    stage(plant, "leaf-out", bare, { ...wooded, shoots: look(1), buds: look([1, 0], 1, "field-bud-open"), tufts: look([0, 1, 1], [0.3, 0.65], YOUNG), flowers: look([0, 0.4], [0.5, 0.6]) }, { en: "Small downy leaves unfold at the shoot ends all over the twig broom, yellow-green with a reddish tinge.", de: "Kleine flaumige Blätter entfalten sich an den Triebenden über den ganzen Zweigbesen, gelbgrün mit rötlichem Hauch." }),
    stage(plant, "flowering", crown(GROW, GROW, GROW, GROW), { twigs: look(1), cork: look([1, 1, 0.5, 0]), shoots: look(1), tufts: look(1, [0.65, 0.9, 1], [YOUNG, FRESH]), flowers: look([0.4, 1, 1, 0.7], [0.6, 1, 1, 1], ["field-flower", "field-flower-late"]) }, { en: "Loose upright corymbs stand among the young leaves and hardly differ from them in colour; the crown closes at the end.", de: "Lockere, aufrechte Doldenrispen stehen zwischen dem jungen Laub und heben sich farblich kaum ab; die Krone schliesst sich zum Schluss." }),
    stage(plant, "full-leaf", crown(look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-shade"])), { twigs: look(GONE), shoots: look(GONE), tufts: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, [FRESH, "maple-leaf-sun"]), flowers: look([0.7, 0, 0, 0, 0, 0, 0, 0, 0], 1, "field-flower-late"), keys: look([0, 1, 1], 1, ["field-key-green", "field-key-green", "field-key-red"]) }, { en: "The authored dense, dull green crown; green samaras with flat-spread wings on the outer leaves.", de: "Die gezeichnete dichte, stumpfgrüne Krone; grüne Flügelnüsse mit waagrecht gespreizten Flügeln auf dem äusseren Laub." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, ["maple-leaf-sun", TURN]), look(1, 1, ["maple-leaf-sun", LATE]), look(1, 1, ["maple-leaf-sun", LATE]), look(1, 1, "maple-leaf-shade")), { keys: look([1, 0.85], 1, ["field-key-red", "field-key"]) }, { en: "The fruit wings flush red, then brown, among the green leaves; the first limbs begin to yellow.", de: "Die Fruchtflügel laufen rötlich an und werden dann braun, zwischen grünem Laub; die ersten Äste beginnen zu vergilben." }),
    stage(plant, "autumn-colour", crown(look(1, 0.995, [TURN, BUTTER, GOLD, AMBER]), look(1, 0.995, [LATE, LIME, BUTTER, BUTTER]), look(1, 0.995, [LATE, LATE, LIME, BUTTER]), look(1, 0.995, ["maple-leaf-shade", "maple-leaf-shade", LIME, BUTTER, BUTTER])), { keys: look([0.85, 0], 1, "field-key"), litter: look([0, 0.25]) }, { en: "Clear butter yellow, single limbs and flanks golden, which turn first.", de: "Klares Buttergelb, einzelne Äste und Flanken goldgelb, die zuerst färben." }),
    stage(plant, "leaf-fall", crown(look([1, 0.3, 0], [0.995, 0.88], AMBER), look([1, 0.55, 0], [0.995, 0.88], [BUTTER, GOLD]), look([1, 0.75, 0], [0.995, 0.88], BUTTER), look([1, 0.5, 0], [0.995, 0.88], BUTTER)), { twigs: look(BACK), cork: look(BACK), shoots: look(BACK), buds: look([0, 1], 0.75), tufts: look([0, 0.5, 0.5, 0.5, 0.3, 0], 1, GOLD), "keys-held": look([0, 0.3, 0.3, 0.3, 0.3], 1, "field-key"), litter: look([0.25, 1]) }, { en: "The yellow leaves fall limb by limb; corky twigs and a few brown samaras show.", de: "Das gelbe Laub fällt Ast um Ast; Korkzweige und einige braune Flügelnüsse werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { "crown-top": { share: 1, size: 1, material: "field-snow" }, "crown-mid": { share: 1, size: 1, material: "field-snow" }, "crown-low": { share: 1, size: 1 }, "shade-leaves": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on stems and branches; leaves, where there are any, whiten from the top.", de: "Schneegrate auf Stämmen und Zweigen; Laub, wo vorhanden, wird von oben her weiss." } },
    drought: { tissues: { "crown-top": { share: 0.92, size: 0.96, material: "field-leaf-dry" }, "crown-mid": { share: 0.9, size: 0.96, material: "field-leaf-dry" }, "crown-low": { share: 0.88, size: 0.96, material: "field-leaf-dry" }, "shade-leaves": { share: 0.75, size: 0.96, material: "field-leaf-dry" } }, parts: [], notes: { en: "Drought-hardy: the leaves curl and dull, only the inner crown thins.", de: "Trockenheitsverträglich: das Laub rollt sich ein und wird stumpf, nur die innere Krone lichtet sich." } },
    frost: { tissues: { "crown-top": { share: 0.85, size: 0.92, material: "field-leaf-frost" }, "crown-mid": { share: 0.9, size: 0.95, material: "field-leaf-frost" }, "crown-low": { share: 0.95, size: 0.97, material: "field-leaf-frost" }, "shade-leaves": { share: 1, size: 1 } }, parts: [], notes: { en: "A late frost browns the young leaves of the outer crown.", de: "Spätfrost bräunt das junge Laub der äusseren Krone." } },
  },
  swatches: swatchesOf(plant, { "field-twig": "twig", "field-cork": "straw", "field-bud": "brown", "field-bud-open": "young", "field-flower": "blossom", "field-flower-late": "straw", "field-leaf-young": "young", "field-leaf-fresh": "young", "field-leaf-late": "green", "field-leaf-turning": "young", "field-leaf-lime": "young", "field-leaf-amber": "orange", "field-leaf-butter": "yellow", "field-leaf-gold": "yellow", "field-leaf-dry": "straw", "field-leaf-frost": "brown", "field-key-green": "young", "field-key-red": "red", "field-key": "brown", "field-stalk": "young", "field-litter": "yellow", "field-litter-old": "brown", "field-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
