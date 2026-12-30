/** 🍁️ The seasons of the Japanese maple (Acer palmatum): `node japanese-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/japanese-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: three slender stems, near-horizontal limbs in flat tiers that end in a fine lace of thin red-green twigs forking in pairs, each shoot ending in two tiny red buds instead of one, small drooping purple-red flower clusters under the unfolding leaves, small red-tinged double samaras, scarlet autumn colour from the outside in.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../m01/lib.ts — the centre lines of wood authored as polyhedra
 * @see ./maple.ts — tassels, samara bunches, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig, type Wood } from "../kit/🟦️.ts";
import { tubed } from "../m01/lib.ts";
import { bunches, carriers, faceSites, fallen, knobs, rooted, tufts } from "../f03/lib.ts";
import { samaras, swatchesOf, tassels } from "./maple.ts";

const plant = tubed(readPlant("japanese-maple"));

const limbs = (w: Wood): boolean => !w.id.startsWith("twig-") && !w.id.startsWith("root");
const habit: Habit = { seed: "palmatum", spacingM: 0.27, stepM: 0.08, killM: 0.2, inertia: 0.7, light: 0.0, hostRadiusM: 0.06, tipRadiusM: 0.005, maxLengthM: 1.1, reachM: 0.6, coneDeg: 70, turnDeg: 30, slender: 30, lateralShare: 0.7, forkDeg: 55, tip: "straight", lofts: 280, minLengthM: 0.12 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.36, stepM: 0.11, killM: 0.28, reachM: 0.75, tipRadiusM: 0.01, lofts: 130, minLengthM: 0.22 },
  200: { ...habit, spacingM: 0.5, stepM: 0.15, killM: 0.4, reachM: 1, tipRadiusM: 0.02, lateralShare: 1, slender: 14, lofts: 60, minLengthM: 0.3, hostRadiusM: 0.06 },
  500: { ...habit, spacingM: 0.55, stepM: 0.2, killM: 0.45, reachM: 2, maxLengthM: 1.8, coneDeg: 85, tipRadiusM: 0.05, lateralShare: 1, slender: 6, lofts: 26, minLengthM: 0.25, hostRadiusM: 0.3 },
};
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, grow(plant, s, habits[s], { from: limbs }), (id) => /^(limb|wood)-/u.test(id))])) as unknown as Record<Scale, Twig[]>;
const forked = {
  50: ends(plant, 50, grown[50], { seed: "palmatum", phyllotaxis: "opposite", nodes: 2, everyM: 0.08, angleDeg: 40, lengthM: 0.11, radiusM: 0.005, lift: 0.04, keep: 0.5 }),
  100: ends(plant, 100, grown[100], { seed: "palmatum", phyllotaxis: "opposite", nodes: 1, everyM: 0.12, angleDeg: 40, lengthM: 0.16, radiusM: 0.01, lift: 0.04, keep: 0.5 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const carried = Object.fromEntries(SCALES.map((s) => [s, s > 100 ? [] : carriers(plant, s, grown[s], { seed: "palmatum", share: 0.7, tipRadiusM: habits[s].tipRadiusM, slender: 30, of: (m) => !m.id.startsWith("leaf-"), from: () => false })])) as unknown as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "palmatum-twig", tone: 0.42, prefix: "spray" };
const shoot = { material: "palmatum-shoot", tone: 0.4, prefix: "shoot" };
const red = { material: "palmatum-bud", tone: 0.32 };
const purple = { material: "palmatum-flower", tone: 0.4 };
const young = { material: "palmatum-leaf-young", tone: 0.7 };
const key = { material: "palmatum-key", tone: 0.56 };
const stalk = { material: "palmatum-stalk", tone: 0.5 };
const leafFall = { material: "palmatum-litter", tone: 0.5 };
const white = { material: "palmatum-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 50, lastM, from: 0.3, to: 0.95 });
const leaf = outline({ kind: "palmate", lengthM: 0.1, widthM: 0.105, lobes: 5, depth: 0.36, stalk: 0.25 });
const clusters = (m: { readonly id: string; readonly material: string }): boolean => m.material === "maple-leaf-sun" && !m.id.startsWith("leaf-");
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "palmatum-keys", sinkM: 0.01, of: clusters, spreadDeg: 55 });
const leafCoarse = outline({ kind: "palmate", lengthM: 0.11, widthM: 0.12, lobes: 5, depth: 0.7, stalk: 0.3 });
const woodOn = (s: Scale) => [...plant.levels[s].wood.filter(limbs), ...grown[s]];

const parts = [
  part("twigs", { en: "Fine sprays of twigs forking in pairs, in flat tiers", de: "Feine, paarig gegabelte Zweigfächer in flachen Etagen" }, "base", 6, {
    50: twigSolids(plant, [...grown[50], ...carried[50]], wood), 100: twigSolids(plant, [...grown[100], ...carried[100]], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: the thin, zigzag twigs of three orders that spread level from the limbs through every leaf cluster of a tier, ends at the printable 10 mm (true 2 mm); 1:100: fewer twigs at 20 mm; 1:200: the leading twig of every cluster at 40 mm; 1:500: some twenty stout twigs at 10 cm from the limbs into the leaf clusters, which keep the layered outline of the bare crown.", de: "1:50: die dünnen, im Zickzack wachsenden Zweige dreier Ordnungen, die sich von den Ästen waagrecht durch jedes Laubbüschel einer Etage breiten, Enden mit den druckbaren 10 mm (wahr 2 mm); 1:100: weniger Zweige mit 20 mm; 1:200: der Leitzweig jedes Büschels mit 40 mm; 1:500: rund zwanzig kräftige Zweige mit 10 cm von den Ästen in die Laubbüschel, die den geschichteten Umriss der kahlen Krone halten." }, "limb-bark"),
  part("shoots", { en: "Paired red-green shoot ends", de: "Paarige rotgrüne Triebenden" }, "base", 0.6, {
    50: twigSolids(plant, forked[50], shoot), 100: twigSolids(plant, forked[100], shoot),
  }, { en: "Shown while the crown is bare or leafing out; the full crown hides them and the sprays. 1:50: pairs of 11 cm shoots at the two last nodes of the twigs, forking at 40 degrees, each pair one solid; 1:100: one pair of 16 cm at 20 mm; 1:200 and 1:500: below the printable feature.", de: "Gezeigt, solange die Krone kahl ist oder austreibt; die volle Krone verdeckt sie. 1:50: Paare 11 cm langer Triebe an den zwei letzten Knoten der Zweige, im Winkel von 40 Grad gegabelt, jedes Paar ein Körper; 1:100: ein Paar von 16 cm mit 20 mm; 1:200 und 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("buds", { en: "Tiny red buds in pairs at the shoot ends", de: "Winzige rote Knospenpaare an den Triebenden" }, "base", 0.02, {
    50: buds(plant, 50, take(ends50, 200, "exposure"), { ...red, prefix: "bud", lengthM: 0.006, widthM: 0.0066, across: true }),
  }, { en: "1:50: the two buds that end every shoot instead of one end bud, as one small bar across the shoot end, raised from the swollen 5 mm to the printable 10 mm; 1:100 to 1:500: below the printable feature.", de: "1:50: die zwei Knospen, die jeden Trieb statt einer Endknospe abschliessen, als ein kleiner Querbalken am Triebende, von geschwollenen 5 mm auf die druckbaren 10 mm angehoben; 1:100 bis 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Small drooping purple-red flower clusters", de: "Kleine, hängende purpurrote Blütenbüschel" }, "base", 0.5, {
    50: tassels(plant, 50, take(ends50, 280, "chance", { least: 0.15, seed: "bloom" }), { ...purple, prefix: "flower", flowerM: 0.015, widthM: 0.036, lengthM: 0.055, count: 6, hang: 0.85 }),
    100: blossom(plant, 100, take(ends100, 90, "chance", { least: 0.2, seed: "bloom" }), { ...purple, prefix: "flower", form: "mass", flowerM: 0.02, lengthM: 0.05, widthM: 0.03, hang: 0.85 }),
  }, { en: "1:50: a drooping cluster of six flower knots, 5.5 cm long, under most shoot ends, the 7 mm flowers drawn 15 mm, one solid; 1:100: one hanging mass of 5 by 3 cm each; 1:200 and 1:500: below the printable feature.", de: "1:50: ein hängendes Büschel aus sechs Blütenknäueln, 5,5 cm lang, unter den meisten Triebenden, die 7 mm grossen Blüten 15 mm gezeichnet, ein Körper; 1:100: je eine hängende Masse von 5 auf 3 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("tufts", { en: "Unfolding leaves like little hands at the shoot ends", de: "Austreibende Blätter wie kleine Hände an den Triebenden" }, "base", 1.5, {
    50: tufts(plant, 50, take(ends50, 420, "chance", { least: 0.05, seed: "tuft" }), { ...young, prefix: "tuft", blade: leaf, count: 4, pitchM: 0.02, stepDeg: 90, spreadDeg: 50, droop: 0.45 }),
    100: leaves(plant, 100, take(ends100, 170, "exposure"), { ...young, prefix: "tuft", blade: leafCoarse, count: 2, spreadDeg: 50, droop: 0.45 }),
    200: blossom(plant, 200, take(tips(plant, grown[200]), 60, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.08, lengthM: 0.16, widthM: 0.13, hang: 0.3 }),
    500: blossom(plant, 500, take(tips(plant, grown[500]), 20, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.2, lengthM: 0.34, widthM: 0.26, hang: 0.3 }),
  }, { en: "1:50: two pairs of five-lobed, cut leaves drawn 10 cm that hang half folded from most shoot ends, as sheets, one solid a shoot (the single leaves of the plant itself take over when the tiers close); 1:100: one pair of five-lobed leaves drawn 11 cm; 1:200: one mass of 16 cm per twig end; 1:500: one mass of 34 cm per leaf cluster.", de: "1:50: zwei Paare fünflappiger, eingeschnittener Blätter, 10 cm gezeichnet, die halb gefaltet von den meisten Triebenden hängen, als Blätter, ein Körper je Trieb (die Einzelblätter der Pflanze selbst übernehmen, wenn sich die Etagen schliessen); 1:100: ein Paar fünflappiger Blätter, 11 cm gezeichnet; 1:200: eine Masse von 16 cm je Zweigende; 1:500: eine Masse von 34 cm je Laubbüschel." }, "leaf-sun"),
  part("keys", { en: "Small red-tinged double samaras on the leaf tiers", de: "Kleine, rot überlaufene Flügelnüsse auf den Laubetagen" }, "base", 0.4, {
    50: bunches(plant, 50, face(50, 130), { ...key, prefix: "keys", wingM: 0.036, widthM: 0.016, count: 4, tiltDeg: 30, bodyM: 0.045 }),
    100: knobs(plant, 100, face(100, 90), { ...key, prefix: "keys", radiusM: 0.025, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: two double samaras spread on the leaf clusters, a knot of 4.5 cm with four wing sheets drawn 36 by 16 mm (true 20 mm), the pair at a wide angle; 1:100: every bunch one mass of 5 cm; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: zwei Doppelnüsschen, auf den Laubbüscheln ausgebreitet, ein Knoten von 4,5 cm mit vier Flügelblättern, 36 auf 16 mm gezeichnet (wahr 20 mm), das Paar stumpfwinklig gespreizt; 1:100: jedes Büschel eine Masse von 5 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Brown samaras that hang on a while", de: "Braune Flügelnüsse, die noch eine Weile hängen" }, "base", 0.4, {
    50: samaras(plant, 50, take(sides(50, 0.07, 0.25), 80, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "held", wingM: 0.02, widthM: 0.0105, pairs: 2, stalkM: 0.035, hang: 0.6, openDeg: 140, stalk: { ...stalk, prefix: "held" } }),
    100: fruit(plant, 100, take(sides(100, 0.1, 0.25), 70, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "held", form: "mass", sizeM: 0.045, widthM: 0.04, stalkM: 0, hang: 0.6 }),
  }, { en: "Shown from leaf fall into winter. 1:50: two double samaras on a nodding 3.5 cm stalk at the nodes of the outer twigs, each wing a sheet of 20 by 10.5 mm, the pair spread at a wide angle; 1:100: every bunch one mass of 4.5 cm; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter. 1:50: zwei Doppelnüsschen an nickendem, 3,5 cm langem Stiel an den Knoten der äusseren Zweige, jeder Flügel ein Blatt von 20 auf 10,5 mm, das Paar stumpfwinklig gespreizt; 1:100: jedes Büschel eine Masse von 4,5 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "A ring of fallen red leaves", de: "Ein Ring aus rotem Falllaub" }, "centre", 3, {
    50: fallen(plant, 50, { ...leafFall, prefix: "litter", radiusM: 3.1, rings: 40, leafM: 0.06, widthM: 0.055, density: 0.6 }),
    100: fallen(plant, 100, { ...leafFall, prefix: "litter", radiusM: 3.1, rings: 24, leafM: 0.08, widthM: 0.07, density: 0.6 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 2.7, rings: 7, leafM: 0, carpet: true, thicknessM: 0.008 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 2.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 40 rings of leaves of 6 cm; 1:100: 24 rings, the leaves drawn 8 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 40 Ringe aus 6 cm grossen Blättern; 1:100: 24 Ringe, die Blätter 8 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the level limbs and twig tiers", de: "Schnee auf den waagrechten Ästen und Zweigetagen" }, "centre", 25, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: woodOn(50), depthM: 0.035, minRadiusM: 0.0075 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: woodOn(100), depthM: 0.04, minRadiusM: 0.012 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: woodOn(200), depthM: 0.05, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: woodOn(500), depthM: 0.1, minRadiusM: 0.03 }),
  }, { en: "1:50: a ridge of 3.5 cm on every level stretch of limb and twig from 15 mm, which draws the tiers white; 1:100: from 24 mm; 1:200: on wood from 6 cm; 1:500: on the limbs.", de: "1:50: ein 3,5 cm hoher Grat auf jedem waagrechten Abschnitt von Ast und Zweig ab 15 mm, der die Etagen weiss nachzeichnet; 1:100: ab 24 mm; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen." }),
];

const OUTER = ["t1-o", "t2-o", "t3-o", "top-r"];
const INNER = ["t1-m", "t2-m", "t3-i", "top-m", "top-f"];
const single = (ids: readonly string[]): string[] => ids.map((id) => `leaf-${id}`);
type Looked = ReturnType<typeof look>;
const crown = (outerLeaves: Looked, outerMasses: Looked, innerLeaves: Looked, innerMasses: Looked, shade: Looked, shadeLeaves: Looked) => ({ "shade-single": shadeLeaves, "outer-leaves": outerLeaves, "outer-clusters": outerMasses, "inner-leaves": innerLeaves, "inner-clusters": innerMasses, "shade-leaves": shade, sticks: look(0) });
const bare = crown(look(0), look(0), look(0), look(0), look(0), look(0));
const [YOUNG, FRESH, ORANGE, SCARLET, CRIMSON] = ["palmatum-leaf-young", "palmatum-leaf-fresh", "palmatum-leaf-orange", "palmatum-leaf-scarlet", "palmatum-leaf-crimson"] as const;
const [SUN, SHADE, TURN, LIME, GOLD] = ["maple-leaf-sun", "maple-leaf-shade", "palmatum-leaf-turning", "palmatum-leaf-lime", "palmatum-leaf-gold"] as const;
const CLOSE = look([0, 0, 0, 0, 0, 0, 0.3, 0.7, 1], [0.88, 0.88, 0.88, 0.88, 0.88, 0.88, 0.88, 0.94, 1], [YOUNG, FRESH]);
const POP = look([0, 0, 0, 0, 0, 0, 0, 0, 1], [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 1], FRESH);
const DROP = look([1, 0.7, 0.4, 0, 0, 0, 0, 0, 0], [1, 0.9, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8], [SCARLET, CRIMSON]);
const LAST = [1, 1, 1, 1, 1, 1, 1, 1, 0];
const FIRST = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const THIN = [1, 0.995, 0.995, 0.995, 0.96, 0.93, 0.9, 0.88, 0.88];

const season: Season = {
  asset: "japanese-maple",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset through its leaf clusters and tuned by eye against descriptions of Acer palmatum in winter, flower, leaf and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets durch seine Laubbüschel gewachsen und nach Augenmass an Beschreibungen von Acer palmatum im Winter, in Blüte, Laub und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Storm with rain", de: "Sturm mit Regen" } },
  materials: [
    tint("palmatum-twig", { en: "Smooth olive-green bark of thin twigs", de: "Glatte, olivgrüne Rinde dünner Zweige" }, "#7a7a52", { emissivity: 0.95 }),
    tint("palmatum-shoot", { en: "Red-flushed bark of the youngest shoots", de: "Rot überlaufene Rinde der jüngsten Triebe" }, "#8f5a4a", { emissivity: 0.95 }),
    tint("palmatum-bud", { en: "Red bud scales", de: "Rote Knospenschuppen" }, "#a23f3a"),
    tint("palmatum-flower", { en: "Purple-red sepals", de: "Purpurrote Kelchblätter" }, "#8f3550"),
    tint("palmatum-flower-late", { en: "Fading flowers", de: "Verblühende Blüten" }, "#9a6a5c"),
    tint("palmatum-leaf-young", { en: "Unfolding leaves, light green with reddish margins", de: "Austreibende Blätter, hellgrün mit rötlichem Rand" }, "#a9be62"),
    tint("palmatum-leaf-fresh", { en: "Bright fresh green leaves", de: "Leuchtend frischgrünes Laub" }, "#86ad4c"),
    tint("palmatum-leaf-turning", { en: "Outer leaves beginning to turn", de: "Äusseres Laub, das zu färben beginnt" }, "#9da23f"),
    tint("palmatum-leaf-lime", { en: "Inner leaves paling to yellow-green", de: "Inneres Laub, das zu Gelbgrün verblasst" }, "#aab947"),
    tint("palmatum-leaf-gold", { en: "Golden yellow leaves on the way to orange", de: "Goldgelbes Laub auf dem Weg zu Orange" }, "#dcab38"),
    tint("palmatum-leaf-orange", { en: "Orange autumn leaves", de: "Orangefarbenes Herbstlaub" }, "#d8792f"),
    tint("palmatum-leaf-scarlet", { en: "Scarlet autumn leaves", de: "Scharlachrotes Herbstlaub" }, "#cf3f2b"),
    tint("palmatum-leaf-crimson", { en: "Crimson autumn leaves", de: "Karminrotes Herbstlaub" }, "#a12a30"),
    tint("palmatum-leaf-dry", { en: "Leaves with scorched, crisp tips in drought", de: "Bei Trockenheit an den Spitzen verbranntes, sprödes Laub" }, "#9a8a55"),
    tint("palmatum-leaf-frost", { en: "Young leaves shrivelled and blackened by late frost", de: "Vom Spätfrost verschrumpeltes, geschwärztes junges Laub" }, "#4d4133"),
    tint("palmatum-key", { en: "Red-tinged green samaras", de: "Rot überlaufene grüne Flügelnüsse" }, "#b3705a"),
    tint("palmatum-key-ripe", { en: "Brown ripe samaras", de: "Braune reife Flügelnüsse" }, "#8f6a4c"),
    tint("palmatum-stalk", { en: "Reddish stalks", de: "Rötliche Stiele" }, "#96604e"),
    tint("palmatum-litter", { en: "Fallen red leaves", de: "Rotes Falllaub" }, "#b0402f"),
    tint("palmatum-litter-old", { en: "Shrivelled brown fallen leaves", de: "Verschrumpeltes braunes Falllaub" }, "#7d5540"),
    tint("palmatum-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "maple-bark": "#84877a", "maple-bark-young": "#7f8463", "maple-wood": "#dccba6", "maple-leaf-sun": "#5d8a3d", "maple-leaf-shade": "#467033" },
  tissues: [
    { id: "outer-leaves", title: { en: "Single leaves of the outer clusters", de: "Einzelblätter der äusseren Büschel" }, materials: [SUN], ids: single(OUTER), strokes: OUTER.map((id) => `ink-leaf-${id}`), pivot: "base" },
    { id: "outer-clusters", title: { en: "Outer leaf clusters of the tiers", de: "Äussere Laubbüschel der Etagen" }, materials: [SUN], ids: OUTER, pivot: "centre" },
    { id: "inner-leaves", title: { en: "Single leaves of the inner clusters", de: "Einzelblätter der inneren Büschel" }, materials: [SUN], ids: single(INNER), strokes: INNER.map((id) => `ink-leaf-${id}`), pivot: "base" },
    { id: "inner-clusters", title: { en: "Inner leaf clusters of the tiers", de: "Innere Laubbüschel der Etagen" }, materials: [SUN], ids: INNER, pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaf clusters near the stems", de: "Schattenlaubbüschel nahe den Stämmen" }, materials: [SHADE], ids: ["t1-i", "t2-i"], pivot: "centre" },
    { id: "shade-single", title: { en: "Single shade leaves near the stems", de: "Einzelne Schattenblätter nahe den Stämmen" }, materials: [SHADE], ids: ["leaf-t1-i", "leaf-t2-i"], strokes: ["ink-leaf-t1-i", "ink-leaf-t2-i"], pivot: "base" },
    { id: "sticks", title: { en: "Straight stalks into the leaf clusters, replaced by the grown twigs", de: "Gerade Stiele in die Laubbüschel, durch die gewachsenen Zweige ersetzt" }, materials: ["maple-bark-young"], ids: ["twig-"], strokes: ["ink-twig-", "fol-"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), shoots: look(1), buds: look(1, 0.8), "keys-held": look([0.2, 0.05], 1, "palmatum-key-ripe"), litter: look([1, 0.05], [1, 0.8], ["palmatum-litter", "palmatum-litter-old"]) }, { en: "Bare: level tiers of fine red-green twigs that fork in pairs, each ending in two tiny red buds.", de: "Kahl: waagrechte Etagen feiner, rotgrüner, paarig gegabelter Zweige, jeder mit zwei winzigen roten Knospen am Ende." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), shoots: look(1), buds: look(1, [0.8, 1]), "keys-held": look([0.05, 0], 1, "palmatum-key-ripe"), litter: look([0.05, 0], 0.8, "palmatum-litter-old") }, { en: "Still bare; the red bud pairs swell.", de: "Noch kahl; die roten Knospenpaare schwellen." }),
    stage(plant, "leaf-out", bare, { twigs: look(1), shoots: look(1), buds: look([1, 0]), tufts: look([0, 1, 1], [0.45, 0.8], YOUNG), flowers: look([0, 0.4], 0.7) }, { en: "Little folded hands of light green leaves with reddish margins open at every shoot end.", de: "Kleine, gefaltete Hände hellgrüner, rötlich gerandeter Blätter öffnen sich an jedem Triebende." }),
    stage(plant, "flowering", crown(POP, CLOSE, POP, CLOSE, CLOSE, POP), { twigs: look(LAST), shoots: look(LAST), tufts: look([1, 1, 1, 1, 1, 1, 0.5, 0, 0], [0.8, 1], [YOUNG, FRESH]), flowers: look([0.4, 0.8, 1, 1, 1, 1, 0.5, 0, 0], [0.7, 1, 1], ["palmatum-flower", "palmatum-flower-late"]) }, { en: "Small purple-red flower clusters droop under the fresh leaves; the tiers close at the end and hide the twigs.", de: "Kleine purpurrote Blütenbüschel hängen unter dem frischen Laub; die Etagen schliessen sich zum Schluss und verdecken die Zweige." }),
    stage(plant, "full-leaf", crown(look(1, 1, [FRESH, SUN, SUN, TURN]), look(1, 1, [FRESH, SUN, SUN, TURN]), look(1, 1, [FRESH, SUN]), look(1, 1, [FRESH, SUN]), look(1, 1, [FRESH, SHADE]), look(1, 1, [FRESH, SHADE])), { keys: look([0, 1, 1], 1, "palmatum-key") }, { en: "The authored layered tiers of fresh green leaves; small red-tinged samaras sit on them and ripen to brown.", de: "Die gezeichneten, geschichteten Etagen frischgrünen Laubs; kleine, rot überlaufene Flügelnüsse sitzen darauf und reifen zu Braun." }),
    stage(plant, "autumn-colour", crown(look(1, 1, [TURN, GOLD, ORANGE, SCARLET, SCARLET]), look(1, 1, [TURN, GOLD, ORANGE, SCARLET, CRIMSON]), look(1, 1, [SUN, LIME, GOLD, ORANGE]), look(1, 1, [SUN, LIME, GOLD, ORANGE]), look(1, 1, [SHADE, SHADE, LIME, GOLD, ORANGE]), look(1, 1, [SHADE, SHADE, LIME, GOLD, ORANGE])), { keys: look([1, 0.5, 0], 1, ["palmatum-key", "palmatum-key-ripe"]), litter: look([0, 0.2]) }, { en: "Fiery: the outer leaves turn first, through orange to scarlet and crimson, the inner ones follow in orange.", de: "Feurig: die äusseren Blätter färben zuerst, über Orange zu Scharlach und Karmin, die inneren folgen in Orange." }),
    stage(plant, "leaf-fall", crown(DROP, look([1, 1, 1, 1, 0.7, 0.45, 0.25, 0.1, 0], THIN, CRIMSON), { ...DROP, material: [ORANGE, SCARLET] }, look([1, 1, 1, 1, 0.85, 0.65, 0.4, 0.2, 0], THIN, [ORANGE, SCARLET]), look([1, 1, 1, 1, 0.8, 0.55, 0.3, 0.1, 0], THIN, [ORANGE, SCARLET]), look([1, 0.7, 0.4, 0, 0, 0, 0, 0, 0], [1, 0.9, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8], [ORANGE, SCARLET])), { twigs: look(FIRST), shoots: look(FIRST), buds: look([0, 0, 1], 0.8), tufts: look([0, 0, 0.6, 0.6, 0.5, 0.4, 0.3, 0.1, 0], 1, [SCARLET, CRIMSON]), "keys-held": look([0, 0, 0.7, 0.2], 1, "palmatum-key-ripe"), litter: look([0.2, 1]) }, { en: "The red leaves shrivel and fall into a red ring below, the last ones hang at the shoot ends; brown samaras hang a while.", de: "Die roten Blätter schrumpfen und fallen zu einem roten Ring am Boden, die letzten hängen an den Triebenden; braune Flügelnüsse hängen noch eine Weile." }),
  ],
  weather: {
    snow: { tissues: { "outer-clusters": { share: 1, size: 1, material: "palmatum-snow" }, "inner-clusters": { share: 1, size: 1, material: "palmatum-snow" }, "outer-leaves": { share: 0.6, size: 1 }, "inner-leaves": { share: 0.6, size: 1 } }, parts: ["snow"], notes: { en: "Snow lies on the level tiers and draws them white; leaf clusters, where there are any, carry a white cap.", de: "Schnee liegt auf den waagrechten Etagen und zeichnet sie weiss nach; Laubbüschel, wo vorhanden, tragen eine weisse Haube." } },
    drought: { tissues: { "outer-leaves": { share: 0.7, size: 0.85, material: "palmatum-leaf-dry" }, "outer-clusters": { share: 0.9, size: 0.92, material: "palmatum-leaf-dry" }, "inner-leaves": { share: 0.85, size: 0.92 }, "inner-clusters": { share: 0.95, size: 0.96 }, "shade-leaves": { share: 1, size: 1 } }, parts: [], notes: { en: "Leaf scorch: the tips of the outer, sunlit leaves turn brown and crisp and curl.", de: "Blattbrand: die Spitzen der äusseren, besonnten Blätter werden braun, spröde und rollen sich ein." } },
    frost: { tissues: { "outer-leaves": { share: 0.6, size: 0.7, material: "palmatum-leaf-frost" }, "outer-clusters": { share: 0.8, size: 0.85, material: "palmatum-leaf-frost" }, "inner-leaves": { share: 0.85, size: 0.9, material: "palmatum-leaf-frost" }, "inner-clusters": { share: 0.95, size: 0.95 }, "shade-leaves": { share: 1, size: 1 } }, parts: [], notes: { en: "A late frost shrivels and blackens the soft young leaves of the outer tiers.", de: "Spätfrost lässt das weiche junge Laub der äusseren Etagen schrumpfen und schwarz werden." } },
  },
  swatches: swatchesOf(plant, { "palmatum-twig": "twig", "palmatum-shoot": "bud", "palmatum-bud": "red", "palmatum-flower": "red", "palmatum-flower-late": "bronze", "palmatum-leaf-young": "young", "palmatum-leaf-fresh": "young", "palmatum-leaf-turning": "young", "palmatum-leaf-lime": "young", "palmatum-leaf-gold": "yellow", "palmatum-leaf-orange": "orange", "palmatum-leaf-scarlet": "red", "palmatum-leaf-crimson": "red", "palmatum-leaf-dry": "straw", "palmatum-leaf-frost": "dark", "palmatum-key": "red", "palmatum-key-ripe": "brown", "palmatum-stalk": "bronze", "palmatum-litter": "red", "palmatum-litter-old": "brown", "palmatum-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
