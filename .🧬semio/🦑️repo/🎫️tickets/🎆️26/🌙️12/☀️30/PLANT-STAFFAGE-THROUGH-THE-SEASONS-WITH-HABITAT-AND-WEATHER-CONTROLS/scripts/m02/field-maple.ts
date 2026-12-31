/** 🍁️ The seasons of the field maple (Acer campestre): `node field-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/field-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: several stems, a dense rounded crown of many short, thin, wide-angled opposite twigs, the two- to five-year-old ones with pale corky ridges, small grey-brown buds, loose upright yellow-green corymbs with the young leaves, small double samaras with the wings in one line, butter-yellow autumn colour.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./maple.ts — corymbs, samara bunches, cork, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { cork, samaras, swatchesOf } from "./maple.ts";
import { domes, faceSites, knobs, rooted } from "../f03/lib.ts";
import { strewn } from "../r4/crown.ts";
import { keepSwatches, woodOf } from "../r8/asset.ts";
import { dress, summer, tissuesOf, unfold, walked } from "../r9a/year.ts";

const plant = readPlant("field-maple");

const habit: Habit = { seed: "field", spacingM: 0.42, stepM: 0.12, killM: 0.28, inertia: 0.55, light: 0.06, hostRadiusM: 0.13, tipRadiusM: 0.005, maxLengthM: 1.9, reachM: 1.1, coneDeg: 78, turnDeg: 34, slender: 22, lateralShare: 0.64, leaderShare: 0.68, forkDeg: 64, tip: "straight", lofts: 170, minLengthM: 0.3 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.66, stepM: 0.2, killM: 0.55, reachM: 1.5, tipRadiusM: 0.01, lofts: 120, minLengthM: 0.45 },
  200: { ...habit, spacingM: 0.9, stepM: 0.28, killM: 0.8, reachM: 2, maxLengthM: 3, tipRadiusM: 0.02, lateralShare: 0.85, slender: 16, lofts: 60, minLengthM: 0.6 },
  500: { ...habit, spacingM: 1.4, stepM: 0.4, killM: 1.25, reachM: 2.8, maxLengthM: 3.6, tipRadiusM: 0.046, lateralShare: 1, slender: 10, lofts: 24, minLengthM: 0.8, hostRadiusM: 0.14 },
};
const own = woodOf("field-maple");
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? rooted(plant, s, grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const twigs = grown;

const wood = { material: "field-twig", tone: 0.34, prefix: "twig" };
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
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 64, lastM, from: 0.2, to: 0.97 });
const sun = (m: { readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "field-keys", sinkM: 0.01, of: sun, spreadDeg: 60, down: 0.35 });
const older = (s: Scale): Twig[] => grown[s].filter((t) => t.order === 1);
const keyed = (s: 50 | 100, count: number, prefix: string) => samaras(plant, s, take(sides(s, 0.12, 0.3), count, "chance", { least: 0.15, seed: "keys" }), { ...key, prefix, wingM: s === 50 ? 0.17 : 0.22, widthM: s === 50 ? 0.065 : 0.085, pairs: 2, stalkM: 0.13, hang: 0.7, openDeg: 180, stalk: { ...stalk, prefix } });

const parts = [
  part("twigs", { en: "Dense, wide-angled opposite branching", de: "Dichte, sparrig gegenständige Verzweigung" }, "base", 38, {
    50: twigSolids(plant, grown[50], wood), 100: twigSolids(plant, grown[100], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: opposite shoots at stated nodes, 58 to 60 degrees off their branch, short and a little crooked, of two orders, that close the round crown evenly, ends drawn 17 to 22 mm; 1:100: the same wider apart; 1:200: the leading branches at 40 mm; 1:500: the main forks of the stems, which close the round outline.", de: "1:50: gegenständige Triebe an festgelegten Knoten, 58 bis 60 Grad von ihrem Zweig abstehend, kurz und etwas krumm, in zwei Ordnungen, die die runde Krone gleichmäßig schließen, Enden mit 17 bis 22 mm gezeichnet; 1:100: dieselben weiter gestellt; 1:200: die Leitzweige mit 40 mm; 1:500: die Hauptgabeln der Stämme, die den runden Umriss schliessen." }, "limb-bark"),
  part("cork", { en: "Corky ridges on older twigs", de: "Korkleisten an älteren Zweigen" }, "base", 3, {
    50: cork(plant, 50, older(50), { ...ridge, heightM: 0.013, from: 0.08, to: 0.62, stepM: 0.09, minRadiusM: 0.012, maxRadiusM: 0.03 }),
    100: cork(plant, 100, older(100), { ...ridge, heightM: 0.014, from: 0.1, to: 0.6, stepM: 0.16, minRadiusM: 0.014, maxRadiusM: 0.03 }),
  }, { en: "1:50: a pale winged sleeve, one solid a branch, over the inner half of the branches of the first order, 13 mm proud on two sides (true 3 to 6 mm), which makes these twigs angular and light while their ends stay thin and brown; 1:100: 14 mm proud; 1:200 and 1:500: below the printable feature, the bark colour stays.", de: "1:50: eine helle, geflügelte Hülle, ein Körper je Zweig, über der inneren Hälfte der Zweige erster Ordnung, auf zwei Seiten 13 mm vorstehend (wahr 3 bis 6 mm), die diese Zweige kantig und hell macht, während ihre Enden dünn und braun bleiben; 1:100: 14 mm vorstehend; 1:200 und 1:500: unter der druckbaren Grösse, die Rindenfarbe bleibt." }, "limb-bark"),
  part("buds", { en: "Small grey-brown buds", de: "Kleine graubraune Knospen" }, "base", 0.1, {
    50: buds(plant, 50, take(ends50, 210, "exposure"), { ...brown, prefix: "bud", lengthM: 0.05, widthM: 0.032 }),
  }, { en: "1:50: the end bud of the outer shoots, drawn 50 by 32 mm (true 5 to 7 mm), three quarters of it while dormant; 1:100 to 1:500: below the printable feature.", de: "1:50: die Endknospe der äusseren Triebe, 50 auf 32 mm gezeichnet (wahr 5 bis 7 mm), in der Winterruhe zu drei Vierteln; 1:100 bis 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Loose upright yellow-green corymbs", de: "Lockere, aufrechte gelbgrüne Doldenrispen" }, "base", 5, {
    50: domes(plant, 50, take(ends50, 190, "chance", { least: 0.15, seed: "bloom" }), { ...lime, prefix: "flower", widthM: 0.15, heightM: 0.12, count: 2, pitchM: 0.1, rise: 0.85 }),
    100: blossom(plant, 100, take(ends100, 110, "chance", { least: 0.3, seed: "bloom" }), { ...lime, prefix: "flower", form: "mass", flowerM: 0.05, lengthM: 0.17, widthM: 0.17, hang: 0 }),
  }, { en: "1:50: loose upright clusters at the ends of about half the shoots, drawn 15 cm (true 4 to 6 cm), the two of a shoot one solid; 1:100: one 17 cm mass each; 1:200 and 1:500: the pale young foliage carries the yellow-green.", de: "1:50: lockere, aufrechte Blütenstände an den Enden von etwa der Hälfte der Triebe, 15 cm gezeichnet (wahr 4 bis 6 cm), die zwei eines Triebs ein Körper; 1:100: je eine 17 cm grosse Masse; 1:200 und 1:500: das helle junge Laub trägt das Gelbgrün." }, "leaf-sun"),
  part("tufts", { en: "Young leaves at the shoot ends", de: "Junge Blätter an den Triebenden" }, "base", 9, {
    200: blossom(plant, 200, take(tips(plant, grown[200]), 60, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.12, lengthM: 0.24, widthM: 0.2, hang: 0 }),
  }, { en: "1:50 and 1:100: none, the leaf pairs of the plant itself unfold small and grow; 1:200: one mass of 24 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50 und 1:100: keine, die Blattpaare der Pflanze selbst entfalten sich klein und wachsen; 1:200: eine Masse von 24 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("keys", { en: "Small double samaras with wings in one line", de: "Kleine Flügelnüsse mit waagrecht gespreizten Flügeln" }, "base", 5, {
    50: keyed(50, 100, "keys"),
    100: keyed(100, 70, "keys"),
    200: knobs(plant, 200, face(200, 80), { ...key, prefix: "keys", radiusM: 0.065, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: 100 nodding bunches of two double samaras at the nodes near the shoot ends, every wing drawn 17 by 6.5 cm (true 25 to 30 mm), the two of a pair in one straight line, the mark of the species; 1:100: 70 bunches of wings of 22 cm; 1:200: masses of 13 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: 100 nickende Büschel aus zwei Doppelnüsschen an den Knoten nahe den Triebenden, jeder Flügel 17 auf 6,5 cm gezeichnet (wahr 25 bis 30 mm), die zwei eines Paars in einer geraden Linie, dem Kennzeichen der Art; 1:100: 70 Büschel mit Flügeln von 22 cm; 1:200: Massen von 13 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Samaras that stay on the bare twigs", de: "Flügelnüsse, die an den kahlen Zweigen bleiben" }, "base", 2, {
    50: keyed(50, 70, "held"),
    100: keyed(100, 36, "held"),
  }, { en: "Shown from leaf fall into winter, at places of the green ones. 1:50: 70 bunches of the same size; 1:100: 36; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter, an Stellen der grünen. 1:50: 70 Büschel derselben Größe; 1:100: 36; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen leaves under the crown", de: "Falllaub unter der Krone" }, "centre", 14, {
    50: strewn(plant, 50, { ...leafFall, prefix: "litter", radiusM: 3.9, patches: 70, leaves: 14, leafM: 0.08, widthM: 0.075, spreadM: 0.9 }),
    100: strewn(plant, 100, { ...leafFall, prefix: "litter", radiusM: 3.9, patches: 44, leaves: 9, leafM: 0.1, widthM: 0.09, spreadM: 0.9 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 4, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 4.1, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 70 strewn handfuls of 14 leaves of 8 cm; 1:100: 44 handfuls of nine, the leaves drawn 10 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 70 verstreute Handvoll von je 14 8 cm grossen Blättern; 1:100: 44 Handvoll von je neun, die Blätter 10 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of stems and branches", de: "Schnee auf der Oberseite von Stämmen und Zweigen" }, "centre", 60, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.04, minRadiusM: 0.01 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.05, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.06, minRadiusM: 0.024 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.1, minRadiusM: 0.046 }),
  }, { en: "1:50: a ridge of 4 cm on every stretch of stem and branch from 20 mm that rises less than 50 degrees; 1:100: from 28 mm; 1:200: on wood from 48 mm; 1:500: on the stems and limbs.", de: "1:50: ein 4 cm hoher Grat auf jedem Abschnitt von Stamm und Zweig ab 20 mm, der flacher als 50 Grad steigt; 1:100: ab 28 mm; 1:200: auf Holz ab 48 mm; 1:500: auf Stämmen und Ästen." }),
];

type Kept = { readonly share: number; readonly size: number; readonly material?: string };
type Looked = ReturnType<typeof look>;
const all = (l: Looked) => dress(() => l, l);
const bare = all(look(0));
const [YOUNG, FRESH, LATE, BUTTER, GOLD, TURN, LIME, AMBER] = ["field-leaf-young", "field-leaf-fresh", "field-leaf-late", "field-leaf-butter", "field-leaf-gold", "field-leaf-turning", "field-leaf-lime", "field-leaf-amber"] as const;
const wooded = { twigs: look(1), cork: look(1) };

/** 🍁️ The colours of the year, stop by stop; every group of clouds walks them, one behind the other. */
const GREENS = ["field-leaf-light", "maple-leaf-sun", "field-leaf-mid", "maple-leaf-sun", "field-leaf-light"] as const;
const PATH = ["maple-leaf-sun", LIME, BUTTER, GOLD];
const weathered = (first: Kept, main: Kept, last: Kept, shade: Kept) => dress((k) => (k === 0 ? first : k < 3 ? main : last) as Looked, shade as Looked) as never;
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
    tint("field-leaf-light", { en: "Summer leaves turned to the light", de: "Dem Licht zugewandtes Sommerlaub" }, "#648a43"),
    tint("field-leaf-mid", { en: "Summer leaves half in the shade", de: "Sommerlaub im Halbschatten" }, "#567d3b"),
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
  tissues: tissuesOf(plant, "maple-leaf-sun", "maple-leaf-shade"),
  parts,
  stages: [
    stage(plant, "dormant", bare, { ...wooded, buds: look(1, 0.75), "keys-held": look([0.6, 0.3], 1, "field-key"), litter: look([1, 0.1], 1, ["field-litter", "field-litter-old"]) }, { en: "Bare: a dense round broom of thin twigs, the older ones pale and angular with cork; a few brown samaras.", de: "Kahl: ein dichter, runder Besen dünner Zweige, die älteren hell und kantig vom Kork; einige braune Flügelnüsse." }),
    stage(plant, "bud-swell", bare, { ...wooded, buds: look(1, [0.75, 1], ["field-bud", "field-bud-open"]), "keys-held": look([0.3, 0], 1, "field-key"), litter: look([0.1, 0], 1, "field-litter-old") }, { en: "Still bare; the small buds swell and show green tips.", de: "Noch kahl; die kleinen Knospen schwellen und zeigen grüne Spitzen." }),
    stage(plant, "leaf-out", unfold([YOUNG, YOUNG, FRESH], 0.24, 0.52), { ...wooded, buds: look([1, 0], 1, "field-bud-open"), tufts: look([0, 1, 1], [0.3, 0.65], YOUNG), flowers: look([0, 0.4], [0.5, 0.6]) }, { en: "Small downy lobed leaves unfold in pairs at the shoot ends all over the twig broom, yellow-green with a reddish tinge.", de: "Kleine flaumige, gelappte Blätter entfalten sich paarweise an den Triebenden über den ganzen Zweigbesen, gelbgrün mit rötlichem Hauch." }),
    stage(plant, "flowering", all(look(1, [0.52, 0.7, 1], FRESH)), { ...wooded, tufts: look([1, 0.5, 0, 0, 0], [0.65, 0.9, 1], [YOUNG, FRESH]), flowers: look([0.4, 1, 1, 0.7], [0.6, 1, 1, 1], ["field-flower", "field-flower-late"]) }, { en: "Loose upright corymbs stand among the young leaves, a little yellower than they are; the crown closes at the end.", de: "Lockere, aufrechte Doldenrispen stehen zwischen dem jungen Laub, etwas gelber als dieses; die Krone schliesst sich zum Schluss." }),
    stage(plant, "full-leaf", summer(FRESH, GREENS, "maple-leaf-shade"), { ...wooded, flowers: look([0.7, 0, 0, 0, 0, 0, 0, 0, 0], 1, "field-flower-late"), keys: look([0, 1, 1], 1, ["field-key-green", "field-key-green", "field-key-red"]) }, { en: "The drawn dense, dull green crown of small round-lobed leaves; green samaras with flat-spread wings hang between them.", de: "Die gezeichnete dichte, stumpfgrüne Krone aus kleinen, rund gelappten Blättern; dazwischen hängen grüne Flügelnüsse mit waagrecht gespreizten Flügeln." }),
    stage(plant, "fruit-ripe", walked(PATH, 0, 0.7, { shade: "maple-leaf-shade", lag: 0.3, greens: GREENS }), { ...wooded, keys: look([1, 0.85], 1, ["field-key-red", "field-key"]) }, { en: "The fruit wings flush red, then brown, among the green leaves; the first leaf pairs begin to yellow.", de: "Die Fruchtflügel laufen rötlich an und werden dann braun, zwischen grünem Laub; die ersten Blattpaare beginnen zu vergilben." }),
    stage(plant, "autumn-colour", walked(PATH, 1, 3.8, { shade: "maple-leaf-shade", lag: 0.6, greens: GREENS }), { ...wooded, keys: look([0.85, 0.5], 1, "field-key"), litter: look([0, 0.25]) }, { en: "Butter yellow to golden yellow, single leaf pairs still yellow-green.", de: "Butter- bis goldgelb, einzelne Blattpaare noch gelbgrün." }),
    stage(plant, "leaf-fall", walked(PATH, 3.8, 4.8, { shade: "maple-leaf-shade", lag: 0.6, fall: true }), { ...wooded, buds: look([0, 1], 0.75), keys: look([0.5, 0, 0, 0, 0]), "keys-held": look([0, 1, 1, 0.8, 0.6], 1, "field-key"), litter: look([0.25, 1]) }, { en: "The yellow leaves fall pair by pair; corky twigs and a few brown samaras show.", de: "Das gelbe Laub fällt Paar um Paar; Korkzweige und einige braune Flügelnüsse werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: weathered({ share: 1, size: 1, material: "field-snow" }, { share: 1, size: 1, material: "field-snow" }, { share: 1, size: 1 }, { share: 1, size: 1 }), parts: ["snow"], notes: { en: "Snow ridges on stems and branches; leaves, where there are any, whiten from the top.", de: "Schneegrate auf Stämmen und Zweigen; Laub, wo vorhanden, wird von oben her weiss." } },
    drought: { tissues: weathered({ share: 0.92, size: 0.96, material: "field-leaf-dry" }, { share: 0.9, size: 0.96, material: "field-leaf-dry" }, { share: 0.88, size: 0.96, material: "field-leaf-dry" }, { share: 0.75, size: 0.96, material: "field-leaf-dry" }), parts: [], notes: { en: "Drought-hardy: the leaves curl and dull, only the inner crown thins.", de: "Trockenheitsverträglich: das Laub rollt sich ein und wird stumpf, nur die innere Krone lichtet sich." } },
    frost: { tissues: weathered({ share: 0.85, size: 0.92, material: "field-leaf-frost" }, { share: 0.9, size: 0.95, material: "field-leaf-frost" }, { share: 0.95, size: 0.97, material: "field-leaf-frost" }, { share: 1, size: 1 }), parts: [], notes: { en: "A late frost browns the young leaves of the outer crown.", de: "Spätfrost bräunt das junge Laub der äusseren Krone." } },
  },
  swatches: keepSwatches("field-maple", swatchesOf(plant, { "field-twig": "twig", "field-cork": "straw", "field-bud": "brown", "field-bud-open": "young", "field-flower": "blossom", "field-flower-late": "straw", "field-leaf-young": "young", "field-leaf-fresh": "young", "field-leaf-late": "green", "field-leaf-light": "young", "field-leaf-mid": "green", "field-leaf-turning": "young", "field-leaf-lime": "young", "field-leaf-amber": "orange", "field-leaf-butter": "yellow", "field-leaf-gold": "yellow", "field-leaf-dry": "straw", "field-leaf-frost": "brown", "field-key-green": "young", "field-key-red": "red", "field-key": "brown", "field-stalk": "young", "field-litter": "yellow", "field-litter-old": "brown", "field-snow": "snow" }) as never),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
