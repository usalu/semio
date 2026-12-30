/** 🍁️ The seasons of the Norway maple (Acer platanoides): `node norway-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/norway-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: ascending limbs that fork in opposite pairs into a dense, broadly ovoid crown, moderately stout olive-brown shoots with plump wine-red buds, upright yellow-green corymbs at the shoot ends before the leaves, flat-winged double samaras in hanging bunches, clear yellow autumn colour.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./maple.ts — corymbs, samara bunches, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { buds, blossom, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { corymbs, samaras, swatchesOf } from "./maple.ts";
import { bunches, carriers, domes, faceSites, fallen, knobs, patchSets, rooted, tufts } from "../f03/lib.ts";

const plant = readPlant("norway-maple");

const habit: Habit = { seed: "norway", spacingM: 0.9, stepM: 0.25, killM: 0.72, inertia: 0.8, light: 0.2, hostRadiusM: 0.13, tipRadiusM: 0.005, maxLengthM: 3.8, reachM: 2.1, coneDeg: 64, turnDeg: 18, slender: 22, lateralShare: 0.74, forkDeg: 46, tip: "upturned", tipLift: 0.07, tipShare: 0.3, lofts: 140, minLengthM: 0.5 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.95, stepM: 0.32, killM: 0.8, tipRadiusM: 0.0075, lofts: 150, minLengthM: 0.7 },
  200: { ...habit, spacingM: 1.35, stepM: 0.42, killM: 1.15, reachM: 2.5, maxLengthM: 4, tipRadiusM: 0.015, lateralShare: 0.75, slender: 20, lofts: 75, minLengthM: 0.9 },
  500: { ...habit, spacingM: 2.1, stepM: 0.6, killM: 1.8, reachM: 3.6, maxLengthM: 5, tipRadiusM: 0.0375, lateralShare: 0.95, slender: 14, lofts: 30, minLengthM: 1.2, hostRadiusM: 0.2 },
};
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const carried = Object.fromEntries(SCALES.map((s) => [s, s > 100 ? [] : carriers(plant, s, grown[s], { seed: "norway", share: 0.78, tipRadiusM: habits[s].tipRadiusM })])) as unknown as Record<Scale, Twig[]>;
const forked = {
  50: ends(plant, 50, grown[50], { seed: "norway", phyllotaxis: "opposite", nodes: 3, everyM: 0.3, angleDeg: 48, lengthM: 0.32, radiusM: 0.004, lift: 0.22, keep: 0.6 }),
  100: ends(plant, 100, grown[100], { seed: "norway", phyllotaxis: "opposite", nodes: 1, everyM: 0.36, angleDeg: 48, lengthM: 0.42, radiusM: 0.0075, lift: 0.22, keep: 0.55 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "norway-twig", tone: 0.36, prefix: "twig" };
const shoot = { material: "norway-twig", tone: 0.36, prefix: "shoot" };
const red = { material: "norway-bud", tone: 0.3 };
const lime = { material: "norway-flower", tone: 0.82 };
const young = { material: "norway-leaf-young", tone: 0.62 };
const key = { material: "norway-key-green", tone: 0.66 };
const stalk = { material: "norway-stalk", tone: 0.6, prefix: "keys" };
const leafFall = { material: "norway-litter", tone: 0.74 };
const white = { material: "norway-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 58, lastM, from: 0.3, to: 0.92 });
const sun = (m: { readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "norway-keys", sinkM: 0.01, of: sun, spreadDeg: 60, down: 0.35 });
const leaf = outline({ kind: "palmate", lengthM: 0.15, widthM: 0.17, lobes: 5, depth: 0.36, stalk: 0.3 });
const leafCoarse = outline({ kind: "palmate", lengthM: 0.24, widthM: 0.27, lobes: 5, depth: 0.4, stalk: 0.3 });

const parts = [
  part("twigs", { en: "Branches forking in opposite pairs", de: "Gegenständig gegabelte Zweige" }, "base", 140, {
    50: twigSolids(plant, [...grown[50], ...carried[50]], wood), 100: twigSolids(plant, [...grown[100], ...carried[100]], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: every branch that leads into a leaf mass, two orders beyond the limbs, down to 9 mm ends; 1:100: fewer branches, 15 mm ends; 1:200: the leading branches at 30 mm; 1:500: the main forks at 75 mm, which close the outline of the bare crown.", de: "1:50: jeder Zweig, der in eine Laubmasse führt, zwei Ordnungen über den Ästen, bis zu 9 mm starken Enden; 1:100: weniger Zweige, Enden 15 mm; 1:200: die Leitzweige mit 30 mm; 1:500: die Hauptgabeln mit 75 mm, die den Umriss der kahlen Krone schliessen." }, "limb-bark"),
  part("shoots", { en: "Last year's shoots in opposite pairs", de: "Gegenständige Vorjahrestriebe" }, "base", 14, {
    50: twigSolids(plant, forked[50], shoot), 100: twigSolids(plant, forked[100], shoot),
  }, { en: "Shown while the crown is bare or leafing out; the full crown hides them. 1:50: pairs of 32 cm shoots at the three last nodes of every branch, 8 mm thick, each pair one solid; 1:100: one pair of 42 cm at 15 mm; 1:200 and 1:500: below the printable feature, the branches alone end the crown.", de: "Gezeigt, solange die Krone kahl ist oder austreibt; die volle Krone verdeckt sie. 1:50: Paare von 32 cm langen Trieben an den drei letzten Knoten jedes Zweigs, 8 mm stark, jedes Paar ein Körper; 1:100: ein Paar von 42 cm mit 15 mm; 1:200 und 1:500: unter der druckbaren Grösse, die Zweige allein beenden die Krone." }, "limb-bark"),
  part("buds", { en: "Plump wine-red buds", de: "Pralle weinrote Knospen" }, "base", 0.5, {
    50: buds(plant, 50, take(ends50, 240, "exposure"), { ...red, prefix: "bud", lengthM: 0.013, widthM: 0.0105 }),
    100: buds(plant, 100, take(ends100, 150, "exposure"), { ...red, prefix: "bud", lengthM: 0.018, widthM: 0.0095 }),
  }, { en: "1:50: the ovoid end bud of every shoot (8 to 10 mm, drawn 13 by 10.5 mm); 1:100: end buds of the outer shoots raised to the 15 mm feature; 1:200 and 1:500: below the printable feature.", de: "1:50: die eiförmige Endknospe jedes Triebs (8 bis 10 mm, gezeichnet 13 auf 10,5 mm); 1:100: Endknospen der äusseren Triebe, auf die druckbaren 15 mm angehoben; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Upright yellow-green corymbs at the shoot ends", de: "Aufrechte gelbgrüne Doldenrispen an den Triebenden" }, "base", 24, {
    50: domes(plant, 50, take(ends50, 350, "chance", { least: 0.12, seed: "bloom" }), { ...lime, prefix: "flower", widthM: 0.11, heightM: 0.07, count: 4, pitchM: 0.08, rise: 0.6 }),
    100: blossom(plant, 100, take(ends100, 300, "chance", { least: 0.1, seed: "bloom" }), { ...lime, prefix: "flower", form: "mass", flowerM: 0.13, lengthM: 0.13, widthM: 0.19, hang: 0 }),
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 75, "exposure"), { ...lime, prefix: "flower", form: "mass", flowerM: 0.2, lengthM: 0.22, widthM: 0.3, hang: 0 }),
    500: blossom(plant, 500, take(tips(plant, twigs[500]), 28, "exposure"), { ...lime, prefix: "flower", form: "mass", flowerM: 0.5, lengthM: 0.5, widthM: 0.7, hang: 0 }),
  }, { en: "1:50: domed corymbs of 8 to 11 cm at the end bud and the side buds below it on most shoots, the four of a shoot one solid; 1:100: the corymbs of a shoot end one 19 cm mass; 1:200: the corymbs of a branch end gathered to one 30 cm mass; 1:500: one 70 cm mass per main fork, so the bare crown still reads yellow-green.", de: "1:50: gewölbte Doldenrispen von 8 bis 11 cm an der Endknospe und den Seitenknospen darunter an den meisten Trieben, die vier eines Triebs ein Körper; 1:100: die Doldenrispen eines Triebendes eine 19 cm grosse Masse; 1:200: die Blütenstände eines Zweigendes zu einer 30 cm grossen Masse gefasst; 1:500: eine 70 cm grosse Masse je Hauptgabel, damit die kahle Krone gelbgrün bleibt." }, "leaf-sun"),
  part("tufts", { en: "Five-lobed leaves at the shoot ends", de: "Fünflappige Blätter an den Triebenden" }, "base", 40, {
    50: tufts(plant, 50, take(ends50, 360, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leaf, count: 6, pitchM: 0.035, stepDeg: 90, spreadDeg: 62, droop: 0.2 }),
    100: leaves(plant, 100, take(ends100, 220, "chance", { least: 0.1, seed: "tuft" }), { ...young, prefix: "tuft", blade: leafCoarse, count: 2, spreadDeg: 62, droop: 0.12 }),
    200: blossom(plant, 200, take(tips(plant, grown[200]), 75, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.2, lengthM: 0.4, widthM: 0.34, hang: 0.1 }),
  }, { en: "1:50: three pairs of five-lobed leaves of 15 cm with their stalks down the end of most shoots, as sheets with the true outline, one solid a shoot; 1:100: one pair drawn 24 cm; 1:200: one mass of 40 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50: drei Paare fünflappiger Blätter von 15 cm mit Stiel am Ende der meisten Triebe, als Blätter mit wahrem Umriss, ein Körper je Trieb; 1:100: ein Paar, 24 cm gezeichnet; 1:200: eine Masse von 40 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("keys", { en: "Bunches of flat-winged double samaras on the face of the crown", de: "Büschel flach gespreizter Flügelnüsse an der Kronenoberfläche" }, "base", 22, {
    50: bunches(plant, 50, face(50, 200), { ...key, prefix: "keys", wingM: 0.07, widthM: 0.024, count: 6, tiltDeg: 25, bodyM: 0.13 }),
    100: knobs(plant, 100, face(100, 170), { ...key, prefix: "keys", radiusM: 0.06, outM: 0, dropM: 0 }),
    200: knobs(plant, 200, face(200, 110), { ...key, prefix: "keys", radiusM: 0.1, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: bunches of three double samaras spread on the outer leaves all over the crown, each bunch a low dome of 13 cm with six wing sheets drawn 70 by 24 mm on it, opposite wings in one line; 1:100: every bunch one mass of 12 cm; 1:200: fewer masses of 20 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: Büschel aus drei Doppelnüsschen, über die ganze Krone auf dem äusseren Laub ausgebreitet, jedes Büschel eine flache Kuppe von 13 cm mit sechs Flügelblättern darauf, 70 auf 24 mm gezeichnet, gegenüberliegende Flügel in einer Linie; 1:100: jedes Büschel eine Masse von 12 cm; 1:200: weniger Massen von 20 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Samaras that stay on the bare branches", de: "Flügelnüsse, die an den kahlen Zweigen bleiben" }, "base", 6, {
    50: samaras(plant, 50, take(sides(50, 0.14, 0.5), 80, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "held", wingM: 0.05, widthM: 0.016, pairs: 3, stalkM: 0.09, hang: 0.85, openDeg: 168, stalk: { ...stalk, prefix: "held" } }),
    100: fruit(plant, 100, take(sides(100, 0.2, 0.5), 80, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "held", form: "mass", sizeM: 0.11, widthM: 0.1, stalkM: 0, hang: 0.85 }),
  }, { en: "Shown from leaf fall into winter. 1:50: bunches of three brown double samaras at the nodes of the outer branches; 1:100: every bunch one mass of 11 cm; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter. 1:50: Büschel aus drei braunen Doppelnüsschen an den Knoten der äusseren Zweige; 1:100: jedes Büschel eine Masse von 11 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 60, {
    50: fallen(plant, 50, { ...leafFall, prefix: "litter", radiusM: 8.6, rings: 46, leafM: 0.15, widthM: 0.13, density: 0.5 }),
    100: fallen(plant, 100, { ...leafFall, prefix: "litter", radiusM: 8.6, rings: 34, leafM: 0.19, widthM: 0.16, density: 0.6 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 7.4, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 7.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 46 rings of leaves of 15 cm; 1:100: 34 rings, the leaves drawn 19 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 46 Ringe aus 15 cm grossen Blättern; 1:100: 34 Ringe, die Blätter 19 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 260, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.05, minRadiusM: 0.014 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.06, minRadiusM: 0.016 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and branch from 28 mm that rises less than 50 degrees; 1:100: from 32 mm; 1:200: on wood from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 28 mm, der flacher als 50 Grad steigt; 1:100: ab 32 mm; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

const [TOP, MID, LOW] = patchSets(plant, sun, [0.24, 0.44, 0.32], { seed: "norway", height: 0.45 }) as [string[], string[], string[]];
type Leafage = readonly [top: ReturnType<typeof look>, mid: ReturnType<typeof look>, low: ReturnType<typeof look>, shade: ReturnType<typeof look>];
const crown = ([top, mid, low, shade]: Leafage) => ({ "crown-top": top, "crown-mid": mid, "crown-low": low, "shade-leaves": shade });
const all = (l: ReturnType<typeof look>): Leafage => [l, l, l, l];
const bare = crown(all(look(0)));
const [YOUNG, FRESH, LATE, TURN] = ["norway-leaf-young", "norway-leaf-fresh", "norway-leaf-late", "norway-leaf-turning"] as const;

const GONE = [1, 1, 0, 0, 0, 0, 0, 0, 0];
const BACK = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const season: Season = {
  asset: "norway-maple",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf masses and tuned by eye against descriptions of Acer platanoides in winter, flower, leaf and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubmassen gewachsen und nach Augenmass an Beschreibungen von Acer platanoides im Winter, in Blüte, Laub und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  materials: [
    tint("norway-twig", { en: "Olive-brown bark of young branches", de: "Olivbraune Rinde junger Zweige" }, "#766a52", { emissivity: 0.95 }),
    tint("norway-bud", { en: "Wine-red bud scales", de: "Weinrote Knospenschuppen" }, "#7c3436"),
    tint("norway-bud-open", { en: "Splitting buds, red over yellow-green", de: "Aufbrechende Knospen, rot über gelbgrün" }, "#9b7a45"),
    tint("norway-flower", { en: "Yellow-green flowers", de: "Gelbgrüne Blüten" }, "#c2cc58"),
    tint("norway-flower-late", { en: "Fading flowers", de: "Verblühende Blüten" }, "#a7a55a"),
    tint("norway-leaf-young", { en: "Unfolding leaves, reddish bronze", de: "Austreibende Blätter, rötlich bronze" }, "#9c8050"),
    tint("norway-leaf-fresh", { en: "Fresh light green leaves", de: "Frisch hellgrüne Blätter" }, "#93b653"),
    tint("norway-leaf-late", { en: "Dull late-summer leaves", de: "Stumpfes Spätsommerlaub" }, "#56733a"),
    tint("norway-leaf-turning", { en: "Leaves beginning to yellow", de: "Vergilbendes Laub" }, "#8d9a3c"),
    tint("norway-leaf-pale", { en: "Unfolding leaves, pale yellow-green after the first red", de: "Austreibende Blätter, blass gelbgrün nach dem ersten Rot" }, "#b5c267"),
    tint("norway-leaf-lime", { en: "Leaves turning, clear yellow-green", de: "Umfärbendes Laub, klares Gelbgrün" }, "#b4c043"),
    tint("norway-leaf-amber", { en: "Amber autumn leaves between gold and orange", de: "Bernsteinfarbenes Herbstlaub zwischen Gold und Orange" }, "#d48a30"),
    tint("norway-leaf-yellow", { en: "Clear yellow autumn leaves", de: "Klar gelbes Herbstlaub" }, "#d8b53c"),
    tint("norway-leaf-gold", { en: "Golden autumn leaves", de: "Goldgelbes Herbstlaub" }, "#d29f34"),
    tint("norway-leaf-orange", { en: "Orange-red autumn leaves of the outer crown", de: "Orangerotes Herbstlaub der äusseren Krone" }, "#c9772f"),
    tint("norway-leaf-dry", { en: "Leaves scorched at the margin in drought", de: "Bei Trockenheit am Rand verbrannte Blätter" }, "#8e8c4c"),
    tint("norway-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärzte junge Blätter" }, "#4b4331"),
    tint("norway-key-green", { en: "Green unripe samaras", de: "Grüne unreife Flügelnüsse" }, "#98b257"),
    tint("norway-key", { en: "Straw-brown ripe samaras", de: "Strohbraune reife Flügelnüsse" }, "#b39a63"),
    tint("norway-stalk", { en: "Green stalks", de: "Grüne Stiele" }, "#8fa758"),
    tint("norway-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#c7a648"),
    tint("norway-litter-old", { en: "Browned fallen leaves", de: "Gebräuntes Falllaub" }, "#8c7049"),
    tint("norway-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "maple-bark": "#77726a", "maple-bark-young": "#827b6c", "maple-wood": "#d9c7a0", "maple-leaf-sun": "#4f7a36", "maple-leaf-shade": "#3d6331" },
  tissues: [
    { id: "shade-leaves", title: { en: "Shade leaves of the inner crown", de: "Schattenlaub der inneren Krone" }, materials: ["maple-leaf-shade"], strokes: ["fol-core", "mvb-fol-core", "crown-fol-core"], pivot: "centre" },
    { id: "crown-top", title: { en: "Sun leaves of the limbs and flanks that turn first", de: "Sonnenlaub der Äste und Flanken, die zuerst färben" }, materials: ["maple-leaf-sun"], ids: TOP, pivot: "centre" },
    { id: "crown-mid", title: { en: "Sun leaves of the main crown", de: "Sonnenlaub der Hauptkrone" }, materials: ["maple-leaf-sun"], ids: MID, strokes: ["fol-", "mvb-fol-", "crown-fol-"], pivot: "centre" },
    { id: "crown-low", title: { en: "Sun leaves of the limbs that turn last", de: "Sonnenlaub der Äste, die zuletzt färben" }, materials: ["maple-leaf-sun"], ids: LOW, pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), shoots: look(1), buds: look(1), "keys-held": look([0.25, 0.08], 1, "norway-key"), litter: look([1, 0.1], 1, ["norway-litter", "norway-litter-old"]) }, { en: "Bare: opposite forks, wine-red buds, the last brown samaras.", de: "Kahl: gegenständige Gabeln, weinrote Knospen, die letzten braunen Flügelnüsse." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), shoots: look(1), buds: look([1, 0.5], [1, 1.3], ["norway-bud", "norway-bud-open"]), "keys-held": look([0.08, 0], 1, "norway-key"), flowers: look([0, 0.5], [0.5, 0.6]), litter: look([0.1, 0], 1, "norway-litter-old") }, { en: "The red buds swell and split, yellow-green shows.", de: "Die roten Knospen schwellen und brechen auf, Gelbgrün zeigt sich." }),
    stage(plant, "flowering", bare, { twigs: look(1), shoots: look(1), buds: look([0.5, 0.15], 1.3, "norway-bud-open"), flowers: look([0.5, 1, 1], [0.6, 1, 1]) }, { en: "The whole bare crown is covered with upright yellow-green corymbs.", de: "Die ganze kahle Krone ist mit aufrechten gelbgrünen Doldenrispen bedeckt." }),
    stage(plant, "leaf-out", crown(all(look([0, 0, 0, 0, 0, 0, 0.3, 0.7, 1], [0.86, 0.86, 0.86, 0.86, 0.86, 0.86, 0.86, 0.93, 1], [YOUNG, "norway-leaf-pale", FRESH]))), { twigs: look(1), shoots: look(1), buds: look([0.15, 0], 1.3, "norway-bud-open"), flowers: look([1, 0.3, 0, 0], [1, 0.8], ["norway-flower", "norway-flower-late"]), tufts: look([0, 1, 1, 1], [0.35, 0.7, 0.9, 1], [YOUNG, "norway-leaf-pale", FRESH]) }, { en: "Fading corymbs among small unfolding, at first reddish leaves at the shoot ends; the crown closes only at the end.", de: "Verblühende Doldenrispen zwischen kleinen, austreibenden, anfangs rötlichen Blättern an den Triebenden; die Krone schliesst sich erst zum Schluss." }),
    stage(plant, "full-leaf", crown([look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-shade"])]), { twigs: look(GONE), shoots: look(GONE), tufts: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, [FRESH, "maple-leaf-sun"]), keys: look([0, 1, 1], 1, "norway-key-green") }, { en: "The authored dense summer crown hides branches and shoots; green samaras grow in bunches out of the outer leaves.", de: "Die gezeichnete dichte Sommerkrone verdeckt Zweige und Triebe; grüne Flügelnüsse wachsen in Büscheln aus dem äusseren Laub." }),
    stage(plant, "fruit-ripe", crown([look(1, 1, ["maple-leaf-sun", TURN]), look(1, 1, ["maple-leaf-sun", LATE]), look(1, 1, ["maple-leaf-sun", LATE]), look(1, 1, "maple-leaf-shade")]), { keys: look([1, 0.85], 1, ["norway-key-green", "norway-key"]) }, { en: "Samaras turn straw brown against the duller green; the first limbs begin to yellow.", de: "Die Flügelnüsse werden strohbraun vor dem stumpferen Grün; die ersten Äste beginnen zu vergilben." }),
    stage(plant, "autumn-colour", crown([look(1, 0.995, [TURN, "norway-leaf-yellow", "norway-leaf-gold", "norway-leaf-amber", "norway-leaf-orange"]), look(1, 0.995, [LATE, "norway-leaf-lime", "norway-leaf-yellow", "norway-leaf-gold"]), look(1, 0.995, [LATE, LATE, "norway-leaf-lime", "norway-leaf-yellow"]), look(1, 0.995, ["maple-leaf-shade", "maple-leaf-shade", "norway-leaf-lime", "norway-leaf-yellow", "norway-leaf-yellow"])]), { keys: look([0.85, 0], 1, "norway-key"), litter: look([0, 0.3]) }, { en: "Clear yellow to gold, single limbs and flanks orange and red, which turn first; the samaras spin away.", de: "Klares Gelb bis Gold, einzelne Äste und Flanken orange und rot, die zuerst färben; die Flügelnüsse wirbeln davon." }),
    stage(plant, "leaf-fall", crown([look([1, 0.3, 0], [0.995, 0.88], ["norway-leaf-orange", "norway-leaf-gold"]), look([1, 0.55, 0], [0.995, 0.88], "norway-leaf-gold"), look([1, 0.75, 0], [0.995, 0.88], ["norway-leaf-yellow", "norway-leaf-gold"]), look([1, 0.5, 0], [0.995, 0.88], "norway-leaf-yellow")]), { twigs: look(BACK), shoots: look(BACK), buds: look([0, 1]), tufts: look([0, 0.5, 0.5, 0.5, 0.3, 0], 1, "norway-leaf-gold"), "keys-held": look([0, 0.25, 0.25, 0.25, 0.25], 1, "norway-key"), litter: look([0.3, 1]) }, { en: "The yellow leaves come down within days and carpet the ground; some brown samaras stay.", de: "Das gelbe Laub fällt in wenigen Tagen und bedeckt den Boden; einige braune Flügelnüsse bleiben." }),
  ],
  weather: {
    snow: { tissues: { "crown-top": { share: 1, size: 1, material: "norway-snow" }, "crown-mid": { share: 1, size: 1, material: "norway-snow" }, "crown-low": { share: 1, size: 1 }, "shade-leaves": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten from the top.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird von oben her weiss." } },
    drought: { tissues: { "crown-top": { share: 0.85, size: 0.94, material: "norway-leaf-dry" }, "crown-mid": { share: 0.8, size: 0.94, material: "norway-leaf-dry" }, "crown-low": { share: 0.75, size: 0.94, material: "norway-leaf-dry" }, "shade-leaves": { share: 0.6, size: 0.94, material: "norway-leaf-dry" } }, parts: [], notes: { en: "Leaf margins scorch brown, leaves hang and the inner crown sheds early.", de: "Die Blattränder verbrennen braun, die Blätter hängen, die innere Krone wirft früh ab." } },
    frost: { tissues: { "crown-top": { share: 0.8, size: 0.9, material: "norway-leaf-frost" }, "crown-mid": { share: 0.85, size: 0.92, material: "norway-leaf-frost" }, "crown-low": { share: 0.9, size: 0.95, material: "norway-leaf-frost" }, "shade-leaves": { share: 1, size: 1 } }, parts: [], notes: { en: "A late frost blackens flowers and young leaves of the outer crown.", de: "Spätfrost schwärzt Blüten und junges Laub der äusseren Krone." } },
  },
  swatches: swatchesOf(plant, { "norway-twig": "twig", "norway-bud": "bud", "norway-bud-open": "bronze", "norway-flower": "blossom", "norway-flower-late": "straw", "norway-leaf-young": "bronze", "norway-leaf-fresh": "young", "norway-leaf-late": "green", "norway-leaf-turning": "young", "norway-leaf-pale": "young", "norway-leaf-lime": "young", "norway-leaf-amber": "orange", "norway-leaf-yellow": "yellow", "norway-leaf-gold": "yellow", "norway-leaf-orange": "orange", "norway-leaf-dry": "straw", "norway-leaf-frost": "dark", "norway-key-green": "young", "norway-key": "straw", "norway-stalk": "young", "norway-litter": "yellow", "norway-litter-old": "brown", "norway-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
