/** 🍁️ The seasons of the Norway maple (Acer platanoides): `node norway-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/norway-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: ascending limbs that fork in opposite pairs into a dense, broadly ovoid crown, moderately stout olive-brown shoots with plump wine-red buds, upright yellow-green corymbs at the shoot ends before the leaves, flat-winged double samaras in hanging bunches, clear yellow autumn colour.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./maple.ts — corymbs, samara bunches, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { buds, blossom, census, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { bouquets, samaras, swatchesOf } from "./maple.ts";
import { faceSites, knobs, rooted } from "../f03/lib.ts";
import { strewn } from "../r4/crown.ts";
import { keepSwatches, woodOf } from "../r8/asset.ts";
import { dress, summer, tissuesOf, unfold, walked } from "../r9a/year.ts";

const plant = readPlant("norway-maple");

const habit: Habit = { seed: "norway", spacingM: 0.66, stepM: 0.18, killM: 0.45, inertia: 0.66, light: 0.16, hostRadiusM: 0.13, tipRadiusM: 0.005, maxLengthM: 2.8, reachM: 1.7, coneDeg: 70, turnDeg: 24, slender: 22, lateralShare: 0.66, forkDeg: 52, tip: "upturned", tipLift: 0.08, tipShare: 0.3, lofts: 110, minLengthM: 0.45 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.95, stepM: 0.32, killM: 0.8, tipRadiusM: 0.0075, lofts: 150, minLengthM: 0.7 },
  200: { ...habit, spacingM: 1.35, stepM: 0.42, killM: 1.15, reachM: 2.5, maxLengthM: 4, tipRadiusM: 0.015, lateralShare: 0.75, slender: 20, lofts: 75, minLengthM: 0.9 },
  500: { ...habit, spacingM: 2.1, stepM: 0.6, killM: 1.8, reachM: 3.6, maxLengthM: 5, tipRadiusM: 0.0375, lateralShare: 0.95, slender: 14, lofts: 30, minLengthM: 1.2, hostRadiusM: 0.2 },
};
const own = woodOf("norway-maple");
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? rooted(plant, s, grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const twigs = grown;

const wood = { material: "norway-twig", tone: 0.36, prefix: "twig" };
const red = { material: "norway-bud", tone: 0.3 };
const lime = { material: "norway-flower", tone: 0.82 };
const young = { material: "norway-leaf-young", tone: 0.62 };
const key = { material: "norway-key-green", tone: 0.66 };
const stalk = { material: "norway-stalk", tone: 0.6, prefix: "keys" };
const leafFall = { material: "norway-litter", tone: 0.74 };
const white = { material: "norway-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 58, lastM, from: 0.2, to: 0.97 });
const sun = (m: { readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "norway-keys", sinkM: 0.01, of: sun, spreadDeg: 60, down: 0.35 });

const keyed = (s: 50 | 100, count: number, prefix: string) => samaras(plant, s, take(sides(s, 0.2, 0.5), count, "chance", { least: 0.15, seed: "keys" }), { ...key, prefix, wingM: s === 50 ? 0.34 : 0.42, widthM: s === 50 ? 0.11 : 0.14, pairs: 2, stalkM: 0.24, hang: 0.85, openDeg: 156, stalk: { ...stalk, prefix } });

const parts = [
  part("twigs", { en: "Branches forking in opposite pairs", de: "Gegenständig gegabelte Zweige" }, "base", 140, {
    50: twigSolids(plant, grown[50], wood), 100: twigSolids(plant, grown[100], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: opposite shoots of two orders at stated nodes, 46 to 48 degrees off their branch and turned up, that close the egg of the crown evenly, ends drawn 24 to 28 mm; 1:100: the same wider apart; 1:200: the leading branches at 30 mm; 1:500: the main forks at 75 mm, which close the outline of the bare crown.", de: "1:50: gegenständige Triebe zweier Ordnungen an festgelegten Knoten, 46 bis 48 Grad von ihrem Zweig abstehend und aufgebogen, die das Ei der Krone gleichmäßig schließen, Enden mit 24 bis 28 mm gezeichnet; 1:100: dieselben weiter gestellt; 1:200: die Leitzweige mit 30 mm; 1:500: die Hauptgabeln mit 75 mm, die den Umriss der kahlen Krone schliessen." }, "limb-bark"),
  part("buds", { en: "Plump wine-red buds", de: "Pralle weinrote Knospen" }, "base", 0.5, {
    50: buds(plant, 50, take(ends50, 230, "exposure"), { ...red, prefix: "bud", lengthM: 0.09, widthM: 0.056 }),
    100: buds(plant, 100, take(ends100, 150, "exposure"), { ...red, prefix: "bud", lengthM: 0.12, widthM: 0.075 }),
  }, { en: "1:50: the plump end bud of the outer shoots, drawn 90 by 56 mm (true 8 to 10 mm), the red dots on the bare crown; 1:100: 120 by 75 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: die pralle Endknospe der äusseren Triebe, 90 auf 56 mm gezeichnet (wahr 8 bis 10 mm), die roten Punkte der kahlen Krone; 1:100: 120 auf 75 mm; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Upright yellow-green corymbs at the shoot ends", de: "Aufrechte gelbgrüne Doldenrispen an den Triebenden" }, "base", 24, {
    50: bouquets(plant, take(ends50, 420, "chance", { least: 0.05, seed: "bloom" }), { ...lime, prefix: "flower", widthM: 0.38, heightM: 0.36, knots: 5, rise: 0.75 }),
    100: blossom(plant, 100, take(ends100, 300, "chance", { least: 0.1, seed: "bloom" }), { ...lime, prefix: "flower", form: "mass", flowerM: 0.13, lengthM: 0.3, widthM: 0.38, hang: 0 }),
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 75, "exposure"), { ...lime, prefix: "flower", form: "mass", flowerM: 0.2, lengthM: 0.22, widthM: 0.3, hang: 0 }),
    500: blossom(plant, 500, take(tips(plant, twigs[500]), 28, "exposure"), { ...lime, prefix: "flower", form: "mass", flowerM: 0.5, lengthM: 0.5, widthM: 0.7, hang: 0 }),
  }, { en: "1:50: an upright corymb drawn 38 cm (true 5 to 8 cm) on the end of most shoots, one solid: short stalks that fan out of the bud into a round, knobbly head of flower knots; 1:100: the corymbs of a shoot end one 38 cm mass; 1:200: the corymbs of a branch end gathered to one 30 cm mass; 1:500: one 70 cm mass per main fork, so the bare crown still reads yellow-green.", de: "1:50: eine aufrechte Doldenrispe, 38 cm gezeichnet (wahr 5 bis 8 cm), am Ende der meisten Triebe, ein Körper: kurze Stiele, die aus der Knospe zu einem runden, knotigen Kopf aus Blütenknäueln auffächern; 1:100: die Doldenrispen eines Triebendes eine 38 cm grosse Masse; 1:200: die Blütenstände eines Zweigendes zu einer 30 cm grossen Masse gefasst; 1:500: eine 70 cm grosse Masse je Hauptgabel, damit die kahle Krone gelbgrün bleibt." }, "leaf-sun"),
  part("tufts", { en: "Five-lobed leaves at the shoot ends", de: "Fünflappige Blätter an den Triebenden" }, "base", 40, {
    200: blossom(plant, 200, take(tips(plant, grown[200]), 75, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.2, lengthM: 0.4, widthM: 0.34, hang: 0.1 }),
  }, { en: "1:50 and 1:100: none, the leaf pairs of the plant itself unfold small and grow; 1:200: one mass of 40 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50 und 1:100: keine, die Blattpaare der Pflanze selbst entfalten sich klein und wachsen; 1:200: eine Masse von 40 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("keys", { en: "Bunches of flat-winged double samaras on the face of the crown", de: "Büschel flach gespreizter Flügelnüsse an der Kronenoberfläche" }, "base", 22, {
    50: keyed(50, 105, "keys"),
    100: keyed(100, 70, "keys"),
    200: knobs(plant, 200, face(200, 110), { ...key, prefix: "keys", radiusM: 0.1, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: 105 hanging bunches of two double samaras at the nodes near the shoot ends, every wing drawn 34 by 11 cm (true 4 to 5 cm), the pair spread almost flat; 1:100: 70 bunches of wings of 42 cm; 1:200: masses of 20 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: 105 hängende Büschel aus zwei Doppelnüsschen an den Knoten nahe den Triebenden, jeder Flügel 34 auf 11 cm gezeichnet (wahr 4 bis 5 cm), das Paar fast flach gespreizt; 1:100: 70 Büschel mit Flügeln von 42 cm; 1:200: Massen von 20 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Samaras that stay on the bare branches", de: "Flügelnüsse, die an den kahlen Zweigen bleiben" }, "base", 6, {
    50: keyed(50, 60, "held"),
    100: keyed(100, 30, "held"),
  }, { en: "Shown from leaf fall into winter, at places of the green ones. 1:50: 60 bunches of the same size; 1:100: 30; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter, an Stellen der grünen. 1:50: 60 Büschel derselben Größe; 1:100: 30; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 60, {
    50: strewn(plant, 50, { ...leafFall, prefix: "litter", radiusM: 6.4, patches: 70, leaves: 14, leafM: 0.15, widthM: 0.13, spreadM: 1.7 }),
    100: strewn(plant, 100, { ...leafFall, prefix: "litter", radiusM: 6.4, patches: 44, leaves: 9, leafM: 0.19, widthM: 0.16, spreadM: 1.7 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 7.4, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 7.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 70 strewn handfuls of 14 leaves of 15 cm; 1:100: 44 handfuls of nine, the leaves drawn 19 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 70 verstreute Handvoll von je 14 15 cm grossen Blättern; 1:100: 44 Handvoll von je neun, die Blätter 19 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 260, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.05, minRadiusM: 0.014 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.06, minRadiusM: 0.016 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and branch from 28 mm that rises less than 50 degrees; 1:100: from 32 mm; 1:200: on wood from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 28 mm, der flacher als 50 Grad steigt; 1:100: ab 32 mm; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

type Looked = ReturnType<typeof look>;
type Kept = { readonly share: number; readonly size: number; readonly material?: string };
const all = (l: Looked) => dress(() => l, l);
const bare = all(look(0));
const weathered = (first: Kept, main: Kept, last: Kept, shade: Kept) => dress((k) => (k === 0 ? first : k < 3 ? main : last) as Looked, shade as Looked) as never;
const [YOUNG, FRESH, LATE, TURN] = ["norway-leaf-young", "norway-leaf-fresh", "norway-leaf-late", "norway-leaf-turning"] as const;

/** 🍁️ The colours of the year, stop by stop; every group of clouds walks them, one behind the other. */
const GREENS = ["norway-leaf-light", "maple-leaf-sun", "norway-leaf-mid", "maple-leaf-sun", "norway-leaf-light"] as const;
const PATH = ["maple-leaf-sun", TURN, "norway-leaf-lime", "norway-leaf-yellow", "norway-leaf-gold"];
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
    tint("norway-leaf-light", { en: "Summer leaves turned to the light", de: "Dem Licht zugewandtes Sommerlaub" }, "#6b9645"),
    tint("norway-leaf-mid", { en: "Summer leaves half in the shade", de: "Sommerlaub im Halbschatten" }, "#5c883d"),
    tint("norway-leaf-turning", { en: "Leaves beginning to yellow", de: "Vergilbendes Laub" }, "#8d9a3c"),
    tint("norway-leaf-pale", { en: "Unfolding leaves, pale yellow-green after the first red", de: "Austreibende Blätter, blass gelbgrün nach dem ersten Rot" }, "#b5c267"),
    tint("norway-leaf-lime", { en: "Leaves turning, clear yellow-green", de: "Umfärbendes Laub, klares Gelbgrün" }, "#b4c043"),
    tint("norway-leaf-amber", { en: "Amber autumn leaves between gold and orange", de: "Bernsteinfarbenes Herbstlaub zwischen Gold und Orange" }, "#d48a30"),
    tint("norway-leaf-yellow", { en: "Clear yellow autumn leaves", de: "Klar gelbes Herbstlaub" }, "#e2c440"),
    tint("norway-leaf-gold", { en: "Golden autumn leaves", de: "Goldgelbes Herbstlaub" }, "#ddb036"),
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
  tissues: tissuesOf(plant, "maple-leaf-sun", "maple-leaf-shade"),
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), "keys-held": look([0.25, 0.08], 1, "norway-key"), litter: look([1, 0.1], 1, ["norway-litter", "norway-litter-old"]) }, { en: "Bare: opposite forks, wine-red buds, the last brown samaras.", de: "Kahl: gegenständige Gabeln, weinrote Knospen, die letzten braunen Flügelnüsse." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look([1, 0.5], [1, 1.3], ["norway-bud", "norway-bud-open"]), "keys-held": look([0.08, 0], 1, "norway-key"), flowers: look([0, 0.5], [0.5, 0.6]), litter: look([0.1, 0], 1, "norway-litter-old") }, { en: "The red buds swell and split, yellow-green shows.", de: "Die roten Knospen schwellen und brechen auf, Gelbgrün zeigt sich." }),
    stage(plant, "flowering", bare, { twigs: look(1), buds: look([0.5, 0.15], 1.3, "norway-bud-open"), flowers: look([0.5, 1, 1], [0.6, 1, 1]) }, { en: "The whole bare crown is covered with upright yellow-green corymbs.", de: "Die ganze kahle Krone ist mit aufrechten gelbgrünen Doldenrispen bedeckt." }),
    stage(plant, "leaf-out", unfold([YOUNG, "norway-leaf-pale", FRESH], 0.16, 0.6), { twigs: look(1), buds: look([0.15, 0, 0, 0, 0], 1.3, "norway-bud-open"), flowers: look([1, 0.3, 0, 0], [1, 0.8], ["norway-flower", "norway-flower-late"]), tufts: look([0, 0.8, 0.4, 0, 0], [0.35, 0.7, 0.9, 1], [YOUNG, "norway-leaf-pale", FRESH]) }, { en: "Fading corymbs among small unfolding, at first reddish leaves at the shoot ends; the crown closes only at the end.", de: "Verblühende Doldenrispen zwischen kleinen, austreibenden, anfangs rötlichen Blättern an den Triebenden; die Krone schliesst sich erst zum Schluss." }),
    stage(plant, "full-leaf", summer(FRESH, GREENS, "maple-leaf-shade"), { twigs: look(1), keys: look([0, 1, 1], 1, "norway-key-green") }, { en: "The drawn dense summer crown of flat, fine-pointed leaves; green, flat-spread samaras hang in bunches between them.", de: "Die gezeichnete dichte Sommerkrone aus flachen, fein zugespitzten Blättern; dazwischen hängen in Büscheln grüne, flach gespreizte Flügelnüsse." }),
    stage(plant, "fruit-ripe", walked(PATH, 0, 0.8, { shade: "maple-leaf-shade", lag: 0.5, greens: GREENS }), { twigs: look(1), keys: look([1, 0.85], 1, ["norway-key-green", "norway-key"]) }, { en: "Samaras turn straw brown against the duller green; the first leaf clusters begin to yellow.", de: "Die Flügelnüsse werden strohbraun vor dem stumpferen Grün; die ersten Laubbüschel beginnen zu vergilben." }),
    stage(plant, "autumn-colour", walked(PATH, 0.8, 4.4, { shade: "maple-leaf-shade", lag: 0.5, greens: GREENS }), { twigs: look(1), keys: look([0.85, 0.4], 1, "norway-key"), litter: look([0, 0.3]) }, { en: "Clear yellow to gold, single leaf clusters still yellow-green; the samaras spin away.", de: "Klares Gelb bis Gold, einzelne Laubbüschel noch gelbgrün; die Flügelnüsse wirbeln davon." }),
    stage(plant, "leaf-fall", walked(PATH, 4.4, 5.6, { shade: "maple-leaf-shade", lag: 0.5, fall: true }), { twigs: look(1), buds: look([0, 1]), keys: look([0.4, 0, 0, 0, 0], 1, "norway-key"), "keys-held": look([0, 1, 0.8, 0.6, 0.4], 1, "norway-key"), litter: look([0.3, 1]) }, { en: "The yellow leaves come down within days and carpet the ground; some brown samaras stay.", de: "Das gelbe Laub fällt in wenigen Tagen und bedeckt den Boden; einige braune Flügelnüsse bleiben." }),
  ],
  weather: {
    snow: { tissues: weathered({ share: 1, size: 1, material: "norway-snow" }, { share: 1, size: 1, material: "norway-snow" }, { share: 1, size: 1 }, { share: 1, size: 1 }), parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten from the top.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird von oben her weiss." } },
    drought: { tissues: weathered({ share: 0.85, size: 0.94, material: "norway-leaf-dry" }, { share: 0.8, size: 0.94, material: "norway-leaf-dry" }, { share: 0.75, size: 0.94, material: "norway-leaf-dry" }, { share: 0.6, size: 0.94, material: "norway-leaf-dry" }), parts: [], notes: { en: "Leaf margins scorch brown, leaves hang and the inner crown sheds early.", de: "Die Blattränder verbrennen braun, die Blätter hängen, die innere Krone wirft früh ab." } },
    frost: { tissues: weathered({ share: 0.8, size: 0.9, material: "norway-leaf-frost" }, { share: 0.85, size: 0.92, material: "norway-leaf-frost" }, { share: 0.9, size: 0.95, material: "norway-leaf-frost" }, { share: 1, size: 1 }), parts: [], notes: { en: "A late frost blackens flowers and young leaves of the outer crown.", de: "Spätfrost schwärzt Blüten und junges Laub der äusseren Krone." } },
  },
  swatches: keepSwatches("norway-maple", swatchesOf(plant, { "norway-twig": "twig", "norway-bud": "bud", "norway-bud-open": "bronze", "norway-flower": "blossom", "norway-flower-late": "straw", "norway-leaf-young": "bronze", "norway-leaf-fresh": "young", "norway-leaf-late": "green", "norway-leaf-light": "young", "norway-leaf-mid": "green", "norway-leaf-turning": "young", "norway-leaf-pale": "young", "norway-leaf-lime": "young", "norway-leaf-amber": "orange", "norway-leaf-yellow": "yellow", "norway-leaf-gold": "yellow", "norway-leaf-orange": "orange", "norway-leaf-dry": "straw", "norway-leaf-frost": "dark", "norway-key-green": "young", "norway-key": "straw", "norway-stalk": "young", "norway-litter": "yellow", "norway-litter-old": "brown", "norway-snow": "snow" }) as never),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
