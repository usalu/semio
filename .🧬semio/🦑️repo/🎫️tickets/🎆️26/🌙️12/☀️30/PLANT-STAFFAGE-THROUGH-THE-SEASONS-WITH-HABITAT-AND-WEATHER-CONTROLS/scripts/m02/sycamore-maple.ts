/** 🍁️ The seasons of the sycamore maple (Acer pseudoplatanus): `node sycamore-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/sycamore-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: a broad dome on heavy ascending limbs, few and thick grey-brown shoots in opposite pairs with plump green buds, hanging yellow-green flower tassels after the leaves, bunches of double samaras with the wings at a right angle that stay dry into winter, dull yellow-brown autumn colour.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./maple.ts — tassels, samara bunches, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { samaras, swatchesOf, tassels } from "./maple.ts";
import { bunches, carriers, faceSites, fallen, knobs, patchSets, rooted, tufts } from "../f03/lib.ts";

const plant = readPlant("sycamore-maple");

const habit: Habit = { seed: "sycamore", spacingM: 1.15, stepM: 0.3, killM: 0.92, inertia: 0.8, light: 0.14, hostRadiusM: 0.2, tipRadiusM: 0.0065, maxLengthM: 5.4, reach: 0.86, reachM: 2.4, coneDeg: 64, turnDeg: 13, slender: 20, lateralShare: 0.74, forkDeg: 50, tip: "upturned", tipLift: 0.1, tipShare: 0.35, lofts: 150, minLengthM: 0.7 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 1.4, stepM: 0.38, killM: 1.15, tipRadiusM: 0.01, lofts: 130, minLengthM: 0.9 },
  200: { ...habit, spacingM: 1.8, stepM: 0.5, killM: 1.5, reachM: 3.2, tipRadiusM: 0.02, lateralShare: 0.8, slender: 18, lofts: 70, minLengthM: 1.2 },
  500: { ...habit, spacingM: 2.8, stepM: 0.75, killM: 2.4, reachM: 4.6, maxLengthM: 7, tipRadiusM: 0.05, lateralShare: 1, slender: 12, lofts: 28, minLengthM: 1.6, hostRadiusM: 0.3 },
};
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const carried = Object.fromEntries(SCALES.map((s) => [s, s > 100 ? [] : carriers(plant, s, grown[s], { seed: "sycamore", share: 0.78, tipRadiusM: habits[s].tipRadiusM })])) as unknown as Record<Scale, Twig[]>;
const forked = {
  50: ends(plant, 50, grown[50], { seed: "sycamore", phyllotaxis: "opposite", nodes: 2, everyM: 0.36, angleDeg: 46, lengthM: 0.42, radiusM: 0.006, lift: 0.3, keep: 0.7 }),
  100: ends(plant, 100, grown[100], { seed: "sycamore", phyllotaxis: "opposite", nodes: 1, everyM: 0.45, angleDeg: 46, lengthM: 0.55, radiusM: 0.01, lift: 0.3, keep: 0.5 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "sycamore-twig", tone: 0.4, prefix: "twig" };
const shoot = { material: "sycamore-twig", tone: 0.4, prefix: "shoot" };
const green = { material: "sycamore-bud", tone: 0.5 };
const lime = { material: "sycamore-flower", tone: 0.8 };
const young = { material: "sycamore-leaf-young", tone: 0.56 };
const key = { material: "sycamore-key-green", tone: 0.64 };
const stalk = { material: "sycamore-stalk", tone: 0.6 };
const leafFall = { material: "sycamore-litter", tone: 0.66 };
const white = { material: "sycamore-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 55, lastM, from: 0.3, to: 0.95 });
const sun = (m: { readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "sycamore-keys", sinkM: 0.01, of: sun, spreadDeg: 60, down: 0.5 });
const leaf = outline({ kind: "palmate", lengthM: 0.17, widthM: 0.18, lobes: 5, depth: 0.38, stalk: 0.32 });
const leafCoarse = outline({ kind: "palmate", lengthM: 0.26, widthM: 0.28, lobes: 5, depth: 0.45, stalk: 0.34 });

const parts = [
  part("twigs", { en: "Heavy branches forking in opposite pairs", de: "Schwere, gegenständig gegabelte Zweige" }, "base", 420, {
    50: twigSolids(plant, [...grown[50], ...carried[50]], wood), 100: twigSolids(plant, [...grown[100], ...carried[100]], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: the branches that lead from the limbs into every leaf mass, upturned at the ends, 13 mm thick there; 1:100: fewer branches, 20 mm ends; 1:200: the leading branches at 40 mm; 1:500: the main forks at 10 cm, which close the dome of the bare crown.", de: "1:50: die Zweige, die von den Ästen in jede Laubmasse führen, an den Enden aufgebogen und dort 13 mm stark; 1:100: weniger Zweige, Enden 20 mm; 1:200: die Leitzweige mit 40 mm; 1:500: die Hauptgabeln mit 10 cm, die die Kuppel der kahlen Krone schliessen." }, "limb-bark"),
  part("shoots", { en: "Thick shoots in opposite pairs", de: "Dicke, gegenständige Triebe" }, "base", 30, {
    50: twigSolids(plant, forked[50], shoot), 100: twigSolids(plant, forked[100], shoot),
  }, { en: "Shown while the crown is bare or leafing out; the full crown hides them. 1:50: one pair of 42 cm shoots below most branch ends, 12 mm thick, upturned, each pair one solid; 1:100: a pair of 55 cm at 20 mm at half of the ends; 1:200 and 1:500: below the printable feature.", de: "Gezeigt, solange die Krone kahl ist oder austreibt; die volle Krone verdeckt sie. 1:50: ein Paar 42 cm langer Triebe unter den meisten Zweigenden, 12 mm stark, aufgebogen, jedes Paar ein Körper; 1:100: ein Paar von 55 cm mit 20 mm an der Hälfte der Enden; 1:200 und 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("buds", { en: "Plump green buds with dark-edged scales", de: "Pralle grüne Knospen mit dunkel gerandeten Schuppen" }, "base", 0.6, {
    50: buds(plant, 50, take(ends50, 300, "exposure"), { ...green, prefix: "bud", lengthM: 0.015, widthM: 0.0115 }),
    100: buds(plant, 100, take(ends100, 110, "exposure"), { ...green, prefix: "bud", lengthM: 0.03, widthM: 0.0205 }),
  }, { en: "1:50: the ovoid green end bud of every shoot, 15 by 11.5 mm; 1:100: end buds of the outer shoots drawn 30 by 20.5 mm (true 14 mm); 1:200 and 1:500: below the printable feature.", de: "1:50: die eiförmige grüne Endknospe jedes Triebs, 15 auf 11,5 mm; 1:100: Endknospen der äusseren Triebe, 30 auf 20,5 mm gezeichnet (wahr 14 mm); 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Hanging yellow-green flower tassels", de: "Hängende gelbgrüne Blütentrauben" }, "base", 30, {
    50: tassels(plant, 50, take(ends50, 260, "chance", { least: 0.15, seed: "bloom" }), { ...lime, prefix: "flower", flowerM: 0.04, widthM: 0.07, lengthM: 0.2, count: 8, hang: 0.9 }),
    100: blossom(plant, 100, take(ends100, 120, "chance", { least: 0.25, seed: "bloom" }), { ...lime, prefix: "flower", form: "mass", flowerM: 0.04, lengthM: 0.14, widthM: 0.04, hang: 0.9 }),
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 60, "exposure"), { ...lime, prefix: "flower", form: "mass", flowerM: 0.06, lengthM: 0.2, widthM: 0.06, hang: 0.9 }),
  }, { en: "1:50: a tassel of 14 to 26 cm under a third of the shoot ends, eight flower knots drawn 4 cm on a spiral that hangs plumb under the new leaves, one solid 7 cm wide (true 6 to 15 cm long); 1:100: each tassel one hanging mass of 14 by 4 cm; 1:200: fewer masses of 20 by 6 cm; 1:500: below the printable feature.", de: "1:50: eine Traube von 14 bis 26 cm unter einem Drittel der Triebenden, acht 4 cm gross gezeichnete Blütenknäuel auf einer Spirale, die lotrecht unter dem neuen Laub hängt, ein Körper von 7 cm Breite (wahr 6 bis 15 cm lang); 1:100: jede Traube eine hängende Masse von 14 auf 4 cm; 1:200: weniger Massen von 20 auf 6 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("tufts", { en: "Large five-lobed leaves at the shoot ends", de: "Grosse fünflappige Blätter an den Triebenden" }, "base", 60, {
    50: tufts(plant, 50, take(ends50, 340, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leaf, count: 6, pitchM: 0.04, stepDeg: 90, spreadDeg: 58, droop: 0.3 }),
    100: leaves(plant, 100, take(ends100, 200, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leafCoarse, count: 2, spreadDeg: 58, droop: 0.2 }),
    200: blossom(plant, 200, take(tips(plant, grown[200]), 70, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.24, lengthM: 0.46, widthM: 0.4, hang: 0.15 }),
  }, { en: "1:50: two opposite pairs of coarse five-lobed leaves of 17 cm on long stalks at every exposed branch end, as sheets with the true outline; 1:100: one pair drawn 26 cm; 1:200: one mass of 46 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50: zwei gegenständige Paare grober fünflappiger Blätter von 17 cm an langen Stielen an jedem freien Zweigende, als Blätter mit wahrem Umriss; 1:100: ein Paar, 26 cm gezeichnet; 1:200: eine Masse von 46 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("keys", { en: "Bunches of double samaras on the face of the crown", de: "Büschel von Flügelnüssen an der Kronenoberfläche" }, "base", 45, {
    50: bunches(plant, 50, face(50, 190), { ...key, prefix: "keys", wingM: 0.065, widthM: 0.024, count: 8, tiltDeg: 40, bodyM: 0.2 }),
    100: knobs(plant, 100, face(100, 160), { ...key, prefix: "keys", radiusM: 0.08, outM: 0, dropM: 0 }),
    200: knobs(plant, 200, face(200, 100), { ...key, prefix: "keys", radiusM: 0.11, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: bunches of four double samaras hanging out of the outer leaves all over the dome, each bunch a low dome of 20 cm with eight wing sheets drawn 65 by 24 mm on it (true 30 to 40 mm); 1:100: every bunch one mass of 16 cm; 1:200: fewer masses of 22 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: Büschel aus vier Doppelnüsschen, die über die ganze Kuppel aus dem äusseren Laub hängen, jedes Büschel eine flache Kuppe von 20 cm mit acht Flügelblättern darauf, 65 auf 24 mm gezeichnet (wahr 30 bis 40 mm); 1:100: jedes Büschel eine Masse von 16 cm; 1:200: weniger Massen von 22 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Dry bunches of samaras that stay on the bare shoots", de: "Trockene Fruchtbüschel, die an den kahlen Trieben bleiben" }, "base", 45, {
    50: samaras(plant, 50, take([...ends50, ...sides(50, 0.3, 0.6)], 65, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "held", wingM: 0.042, widthM: 0.014, pairs: 4, stalkM: 0.14, hang: 0.95, openDeg: 84, stalk: { ...stalk, prefix: "held" } }),
    100: fruit(plant, 100, take([...ends100, ...sides(100, 0.4, 0.6)], 90, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "held", form: "mass", sizeM: 0.16, widthM: 0.075, stalkM: 0, hang: 0.95 }),
    200: fruit(plant, 200, take(tips(plant, twigs[200]), 60, "chance", { least: 0.3, seed: "keys" }), { ...key, prefix: "held", form: "mass", sizeM: 0.22, widthM: 0.1, stalkM: 0, hang: 0.95 }),
  }, { en: "Shown from leaf fall into winter. 1:50: bunches of four double samaras down a 14 cm stalk that hangs plumb from shoot ends and nodes, each wing a sheet of 42 by 14 mm, the pair a right-angled V open downwards; 1:100: every bunch one hanging mass of 16 by 7.5 cm; 1:200: fewer masses of 22 by 10 cm; 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter. 1:50: Büschel aus vier Doppelnüsschen an 14 cm langem Stiel, der lotrecht von Triebenden und Knoten hängt, jeder Flügel ein Blatt von 42 auf 14 mm, das Paar ein rechtwinkliges, nach unten offenes V; 1:100: jedes Büschel eine hängende Masse von 16 auf 7,5 cm; 1:200: weniger Massen von 22 auf 10 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Large fallen leaves under the crown", de: "Grosses Falllaub unter der Krone" }, "centre", 110, {
    50: fallen(plant, 50, { ...leafFall, prefix: "litter", radiusM: 11.2, rings: 48, leafM: 0.17, widthM: 0.15, density: 0.45 }),
    100: fallen(plant, 100, { ...leafFall, prefix: "litter", radiusM: 11.2, rings: 36, leafM: 0.21, widthM: 0.18, density: 0.55 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 9.6, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 9.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 48 rings of leaves of 17 cm; 1:100: 36 rings, the leaves drawn 21 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 48 Ringe aus 17 cm grossen Blättern; 1:100: 36 Ringe, die Blätter 21 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 520, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.06, minRadiusM: 0.018 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.07, minRadiusM: 0.02 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.08, minRadiusM: 0.035 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.12, minRadiusM: 0.07 }),
  }, { en: "1:50: a ridge of 6 cm on every stretch of limb and branch from 36 mm that rises less than 50 degrees; 1:100: from 40 mm; 1:200: on wood from 7 cm; 1:500: on the limbs from 14 cm.", de: "1:50: ein 6 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 36 mm, der flacher als 50 Grad steigt; 1:100: ab 40 mm; 1:200: auf Holz ab 7 cm; 1:500: auf den Ästen ab 14 cm." }),
];

const [TOP, MID, LOW] = patchSets(plant, sun, [0.3, 0.4, 0.3], { seed: "sycamore", height: 0.5, lobes: 2 }) as [string[], string[], string[]];
type Looked = ReturnType<typeof look>;
const crown = (top: Looked, mid: Looked, low: Looked, shade: Looked) => ({ "crown-top": top, "crown-mid": mid, "crown-low": low, "shade-leaves": shade });
const bare = crown(look(0), look(0), look(0), look(0));
const [YOUNG, FRESH, LATE, YELLOW, BROWN, TURN, OCHRE, LIME] = ["sycamore-leaf-young", "sycamore-leaf-fresh", "sycamore-leaf-late", "sycamore-leaf-yellow", "sycamore-leaf-brown", "sycamore-leaf-turning", "sycamore-leaf-ochre", "sycamore-leaf-lime"] as const;
const GROW = look([0, 0, 0, 0, 0, 0, 0.3, 0.7, 1], [0.86, 0.86, 0.86, 0.86, 0.86, 0.86, 0.86, 0.93, 1], [YOUNG, FRESH]);

const GONE = [1, 1, 0, 0, 0, 0, 0, 0, 0];
const BACK = [0, 1, 1, 1, 1, 1, 1, 1, 1];
const season: Season = {
  asset: "sycamore-maple",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf masses and tuned by eye against descriptions of Acer pseudoplatanus in winter, flower, leaf and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubmassen gewachsen und nach Augenmass an Beschreibungen von Acer pseudoplatanus im Winter, in Blüte, Laub und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  materials: [
    tint("sycamore-twig", { en: "Grey-brown bark of thick shoots", de: "Graubraune Rinde dicker Triebe" }, "#7c7462", { emissivity: 0.95 }),
    tint("sycamore-bud", { en: "Green bud scales with dark edges", de: "Grüne, dunkel gerandete Knospenschuppen" }, "#869552"),
    tint("sycamore-bud-open", { en: "Opening buds with reddish inner scales", de: "Aufbrechende Knospen mit rötlichen Innenschuppen" }, "#a2805a"),
    tint("sycamore-flower", { en: "Yellow-green flowers", de: "Gelbgrüne Blüten" }, "#b7c35a"),
    tint("sycamore-flower-late", { en: "Spent flowers", de: "Verblühte Blüten" }, "#9a9a58"),
    tint("sycamore-leaf-young", { en: "Crumpled unfolding leaves, bronze-green", de: "Zerknittert austreibende Blätter, bronzegrün" }, "#8d7f4b"),
    tint("sycamore-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrünes junges Laub" }, "#7fa44c"),
    tint("sycamore-leaf-late", { en: "Dulled late-summer leaves with tar spots", de: "Stumpfes Spätsommerlaub mit Teerflecken" }, "#4c6235"),
    tint("sycamore-leaf-turning", { en: "Dulled leaves beginning to yellow", de: "Stumpfes, vergilbendes Laub" }, "#7d8440"),
    tint("sycamore-leaf-pale", { en: "Young leaves smoothing out, pale green", de: "Sich glättendes junges Laub, blassgrün" }, "#a2b257"),
    tint("sycamore-leaf-lime", { en: "Dulled leaves paling to yellow-green", de: "Stumpfes Laub, das zu Gelbgrün verblasst" }, "#a4a94a"),
    tint("sycamore-leaf-ochre", { en: "Ochre autumn leaves", de: "Ockerfarbenes Herbstlaub" }, "#c2a23f"),
    tint("sycamore-leaf-yellow", { en: "Dull yellow autumn leaves", de: "Stumpf gelbes Herbstlaub" }, "#b9a04a"),
    tint("sycamore-leaf-brown", { en: "Yellow-brown spotted autumn leaves", de: "Gelbbraun geflecktes Herbstlaub" }, "#9c8145"),
    tint("sycamore-leaf-dry", { en: "Leaves scorched and curled in drought", de: "Bei Trockenheit verbranntes, eingerolltes Laub" }, "#8a824b"),
    tint("sycamore-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärztes junges Laub" }, "#463f2f"),
    tint("sycamore-key-green", { en: "Green unripe samaras", de: "Grüne unreife Flügelnüsse" }, "#8fa955"),
    tint("sycamore-key-red", { en: "Samara wings tinged red", de: "Rötlich überlaufene Fruchtflügel" }, "#a8715a"),
    tint("sycamore-key", { en: "Brown dry samaras", de: "Braune, trockene Flügelnüsse" }, "#94774f"),
    tint("sycamore-stalk", { en: "Fruit stalks", de: "Fruchtstiele" }, "#8c8a58"),
    tint("sycamore-litter", { en: "Fallen leaves, brown-yellow", de: "Falllaub, braungelb" }, "#a98f49"),
    tint("sycamore-litter-old", { en: "Browned fallen leaves", de: "Gebräuntes Falllaub" }, "#7c6644"),
    tint("sycamore-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "maple-bark": "#8a857c", "maple-bark-young": "#8d8676", "maple-wood": "#e0d1ad", "maple-leaf-sun": "#476b33", "maple-leaf-shade": "#38572d" },
  tissues: [
    { id: "shade-leaves", title: { en: "Shade leaves of the inner crown", de: "Schattenlaub der inneren Krone" }, materials: ["maple-leaf-shade"], strokes: ["fol-core", "mvb-fol-core", "crown-fol-core"], pivot: "centre" },
    { id: "crown-top", title: { en: "Sun leaves of the limbs and flanks that turn first", de: "Sonnenlaub der Äste und Flanken, die zuerst färben" }, materials: ["maple-leaf-sun"], ids: TOP, pivot: "centre" },
    { id: "crown-mid", title: { en: "Sun leaves of the main crown", de: "Sonnenlaub der Hauptkrone" }, materials: ["maple-leaf-sun"], ids: MID, strokes: ["fol-", "mvb-fol-", "crown-fol-"], pivot: "centre" },
    { id: "crown-low", title: { en: "Sun leaves of the limbs that turn last", de: "Sonnenlaub der Äste, die zuletzt färben" }, materials: ["maple-leaf-sun"], ids: LOW, pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), shoots: look(1), buds: look(1), "keys-held": look([0.45, 0.2], 1, "sycamore-key"), litter: look([1, 0.1], 1, ["sycamore-litter", "sycamore-litter-old"]) }, { en: "Bare broad dome: thick upturned shoots with green buds, dry bunches of samaras thinning through the winter.", de: "Kahle breite Kuppel: dicke, aufgebogene Triebe mit grünen Knospen, trockene Fruchtbüschel, die über den Winter weniger werden." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), shoots: look(1), buds: look(1, [1, 1.4], ["sycamore-bud", "sycamore-bud-open"]), "keys-held": look([0.2, 0.05], 1, "sycamore-key"), litter: look([0.1, 0], 1, "sycamore-litter-old") }, { en: "The green buds swell and open with reddish scales.", de: "Die grünen Knospen schwellen und öffnen sich mit rötlichen Schuppen." }),
    stage(plant, "leaf-out", bare, { twigs: look(1), shoots: look(1), buds: look([1, 0], 1.4, "sycamore-bud-open"), "keys-held": look([0.05, 0], 1, "sycamore-key"), tufts: look([0, 1, 1], [0.4, 0.6, 0.75], YOUNG), flowers: look([0, 0.3], [0.5, 0.6]) }, { en: "Crumpled bronze-green leaves unfold at the shoot ends.", de: "Zerknitterte, bronzegrüne Blätter entfalten sich an den Triebenden." }),
    stage(plant, "flowering", crown(GROW, GROW, GROW, GROW), { twigs: look(1), shoots: look(1), tufts: look(1, [0.75, 0.95, 1], [YOUNG, "sycamore-leaf-pale", FRESH]), flowers: look([0.3, 1, 1, 0.8], [0.6, 1, 1, 1], ["sycamore-flower", "sycamore-flower-late"]) }, { en: "After the leaves: yellow-green tassels hang under the fresh foliage; the dome closes at the end.", de: "Nach dem Laub: gelbgrüne Trauben hängen unter den frischen Blättern; die Kuppel schliesst sich zum Schluss." }),
    stage(plant, "full-leaf", crown(look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-sun"]), look(1, 1, [FRESH, "maple-leaf-shade"])), { twigs: look(GONE), shoots: look(GONE), tufts: look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, [FRESH, "maple-leaf-sun"]), flowers: look([0.8, 0, 0, 0, 0, 0, 0, 0, 0], 1, "sycamore-flower-late"), keys: look([0, 1, 1], 1, ["sycamore-key-green", "sycamore-key-green", "sycamore-key-red"]) }, { en: "The authored billowing dark green dome; green bunches of samaras hang out of it.", de: "Die gezeichnete wogende, dunkelgrüne Kuppel; grüne Fruchtbüschel hängen heraus." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, ["maple-leaf-sun", TURN]), look(1, 1, ["maple-leaf-sun", LATE]), look(1, 1, ["maple-leaf-sun", LATE]), look(1, 1, "maple-leaf-shade")), { keys: look(1, 1, ["sycamore-key-red", "sycamore-key"]) }, { en: "Samaras turn from red-tinged to brown; the leaves dull and spot.", de: "Die Flügelnüsse werden von rötlich zu braun; das Laub wird stumpf und fleckig." }),
    stage(plant, "autumn-colour", crown(look(1, 0.995, [TURN, YELLOW, OCHRE, BROWN]), look(1, 0.995, [LATE, LIME, YELLOW, YELLOW]), look(1, 0.995, [LATE, LATE, LIME, OCHRE]), look(1, 0.995, ["maple-leaf-shade", "maple-leaf-shade", LIME, YELLOW])), { keys: look([1, 0], 1, "sycamore-key"), litter: look([0, 0.25]) }, { en: "Modest colour: dull yellow, single limbs browning first.", de: "Verhaltene Färbung: stumpfes Gelb, einzelne Äste werden zuerst braun." }),
    stage(plant, "leaf-fall", crown(look([1, 0.3, 0], [0.995, 0.88], BROWN), look([1, 0.55, 0], [0.995, 0.88], [YELLOW, BROWN]), look([1, 0.75, 0], [0.995, 0.88], [OCHRE, BROWN]), look([1, 0.5, 0], [0.995, 0.88], YELLOW)), { twigs: look(BACK), shoots: look(BACK), buds: look([0, 1]), tufts: look([0, 0.5, 0.5, 0.5, 0.3, 0], 1, BROWN), "keys-held": look([0, 0.45, 0.45, 0.45, 0.45], 1, "sycamore-key"), litter: look([0.25, 1]) }, { en: "The large brown-yellow leaves fall; the dry fruit bunches stay on the bare shoots.", de: "Das grosse braungelbe Laub fällt; die trockenen Fruchtbüschel bleiben an den kahlen Trieben." }),
  ],
  weather: {
    snow: { tissues: { "crown-top": { share: 1, size: 1, material: "sycamore-snow" }, "crown-mid": { share: 1, size: 1, material: "sycamore-snow" }, "crown-low": { share: 1, size: 1 }, "shade-leaves": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten from the top.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird von oben her weiss." } },
    drought: { tissues: { "crown-top": { share: 0.8, size: 0.93, material: "sycamore-leaf-dry" }, "crown-mid": { share: 0.75, size: 0.93, material: "sycamore-leaf-dry" }, "crown-low": { share: 0.7, size: 0.93, material: "sycamore-leaf-dry" }, "shade-leaves": { share: 0.5, size: 0.93, material: "sycamore-leaf-dry" } }, parts: [], notes: { en: "A tree of moist sites: leaf margins scorch, leaves curl and drop early, the inner crown first.", de: "Ein Baum frischer Standorte: Blattränder verbrennen, das Laub rollt sich ein und fällt früh, zuerst in der inneren Krone." } },
    frost: { tissues: { "crown-top": { share: 0.8, size: 0.9, material: "sycamore-leaf-frost" }, "crown-mid": { share: 0.85, size: 0.92, material: "sycamore-leaf-frost" }, "crown-low": { share: 0.9, size: 0.95, material: "sycamore-leaf-frost" }, "shade-leaves": { share: 1, size: 1 } }, parts: [], notes: { en: "A late frost blackens the unfolding leaves of the outer crown.", de: "Spätfrost schwärzt das austreibende Laub der äusseren Krone." } },
  },
  swatches: swatchesOf(plant, { "sycamore-twig": "twig", "sycamore-bud": "young", "sycamore-bud-open": "bronze", "sycamore-flower": "blossom", "sycamore-flower-late": "straw", "sycamore-leaf-young": "bronze", "sycamore-leaf-fresh": "young", "sycamore-leaf-late": "green", "sycamore-leaf-turning": "green", "sycamore-leaf-pale": "young", "sycamore-leaf-lime": "young", "sycamore-leaf-ochre": "yellow", "sycamore-leaf-yellow": "yellow", "sycamore-leaf-brown": "brown", "sycamore-leaf-dry": "straw", "sycamore-leaf-frost": "dark", "sycamore-key-green": "young", "sycamore-key-red": "red", "sycamore-key": "brown", "sycamore-stalk": "straw", "sycamore-litter": "straw", "sycamore-litter-old": "brown", "sycamore-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
