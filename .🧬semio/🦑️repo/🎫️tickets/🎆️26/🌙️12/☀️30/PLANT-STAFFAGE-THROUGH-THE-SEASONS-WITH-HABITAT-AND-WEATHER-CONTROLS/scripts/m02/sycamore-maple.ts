/** 🍁️ The seasons of the sycamore maple (Acer pseudoplatanus): `node sycamore-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/sycamore-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: a broad dome on heavy ascending limbs, few and thick grey-brown shoots in opposite pairs with plump green buds, hanging yellow-green flower tassels after the leaves, bunches of double samaras with the wings at a right angle that stay dry into winter, dull yellow-brown autumn colour.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./maple.ts — tassels, samara bunches, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, fruit, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { samaras, swatchesOf, tassels } from "./maple.ts";
import { faceSites, knobs, rooted } from "../f03/lib.ts";
import { strewn } from "../r4/crown.ts";
import { patches } from "../r4/leaf.ts";
import { keepSwatches, woodOf } from "../r8/asset.ts";
import { dress, summer, tissuesOf, unfold, walked } from "../r9a/year.ts";

const plant = readPlant("sycamore-maple");

const habit: Habit = { seed: "sycamore", spacingM: 0.82, stepM: 0.22, killM: 0.55, inertia: 0.62, light: 0.1, hostRadiusM: 0.2, tipRadiusM: 0.0065, maxLengthM: 3.6, reach: 0.9, reachM: 2, coneDeg: 72, turnDeg: 26, slender: 20, lateralShare: 0.66, forkDeg: 58, tip: "upturned", tipLift: 0.1, tipShare: 0.3, lofts: 150, minLengthM: 0.6 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 1.4, stepM: 0.38, killM: 1.15, tipRadiusM: 0.01, lofts: 130, minLengthM: 0.9 },
  200: { ...habit, spacingM: 1.8, stepM: 0.5, killM: 1.5, reachM: 3.2, tipRadiusM: 0.02, lateralShare: 0.8, slender: 18, lofts: 70, minLengthM: 1.2 },
  500: { ...habit, spacingM: 2.8, stepM: 0.75, killM: 2.4, reachM: 4.6, maxLengthM: 7, tipRadiusM: 0.05, lateralShare: 1, slender: 12, lofts: 28, minLengthM: 1.6, hostRadiusM: 0.3 },
};
const own = woodOf("sycamore-maple");
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? rooted(plant, s, grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const twigs = grown;

const wood = { material: "sycamore-twig", tone: 0.4, prefix: "twig" };
const green = { material: "sycamore-bud", tone: 0.5 };
const lime = { material: "sycamore-flower", tone: 0.8 };
const young = { material: "sycamore-leaf-young", tone: 0.56 };
const key = { material: "sycamore-key-green", tone: 0.64 };
const stalk = { material: "sycamore-stalk", tone: 0.6 };
const leafFall = { material: "sycamore-litter", tone: 0.66 };
const white = { material: "sycamore-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 55, lastM, from: 0.2, to: 0.97 });
const sun = (m: { readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "sycamore-keys", sinkM: 0.01, of: sun, spreadDeg: 60, down: 0.5 });

const flaked = { material: "sycamore-flaked", tone: 0.6 };
const trunk = (s: Scale) => plant.levels[s].wood.find((w) => w.id === "stem")!;
const keyed = (s: 50 | 100, count: number, prefix: string) => samaras(plant, s, take(sides(s, 0.26, 0.7), count, "chance", { least: 0.15, seed: "keys" }), { ...key, prefix, wingM: s === 50 ? 0.34 : 0.44, widthM: s === 50 ? 0.12 : 0.155, pairs: 3, stalkM: s === 50 ? 0.62 : 0.75, hang: 0.95, openDeg: 84, stalk: { ...stalk, prefix } });

const parts = [
  part("twigs", { en: "Heavy branches forking in opposite pairs", de: "Schwere, gegenständig gegabelte Zweige" }, "base", 420, {
    50: twigSolids(plant, grown[50], wood), 100: twigSolids(plant, grown[100], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: heavy opposite shoots of two orders at stated nodes, 48 to 50 degrees off their branch, sagging and turned up at the end, that close the dome evenly, ends drawn 36 to 42 mm; 1:100: the same wider apart; 1:200: the leading branches at 40 mm; 1:500: the main forks at 10 cm, which close the dome of the bare crown.", de: "1:50: schwere, gegenständige Triebe zweier Ordnungen an festgelegten Knoten, 48 bis 50 Grad von ihrem Zweig abstehend, durchhängend und am Ende aufgebogen, die die Kuppel gleichmäßig schließen, Enden mit 36 bis 42 mm gezeichnet; 1:100: dieselben weiter gestellt; 1:200: die Leitzweige mit 40 mm; 1:500: die Hauptgabeln mit 10 cm, die die Kuppel der kahlen Krone schliessen." }, "limb-bark"),
  part("buds", { en: "Plump green buds with dark-edged scales", de: "Pralle grüne Knospen mit dunkel gerandeten Schuppen" }, "base", 0.6, {
    50: buds(plant, 50, take(ends50, 230, "exposure"), { ...green, prefix: "bud", lengthM: 0.15, widthM: 0.095 }),
    100: buds(plant, 100, take(ends100, 150, "exposure"), { ...green, prefix: "bud", lengthM: 0.19, widthM: 0.12 }),
  }, { en: "1:50: the plump green end bud of the outer shoots, drawn 15 by 9.5 cm (true 10 to 15 mm), the green dots that tell the bare sycamore from the red-budded Norway maple; 1:100: 19 by 12 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: die pralle grüne Endknospe der äusseren Triebe, 15 auf 9,5 cm gezeichnet (wahr 10 bis 15 mm), die grünen Punkte, die den kahlen Bergahorn vom rotknospigen Spitzahorn unterscheiden; 1:100: 19 auf 12 cm; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Hanging yellow-green flower tassels", de: "Hängende gelbgrüne Blütentrauben" }, "base", 30, {
    50: tassels(plant, 50, take(ends50, 150, "chance", { least: 0.15, seed: "bloom" }), { ...lime, prefix: "flower", flowerM: 0.16, widthM: 0.24, lengthM: 0.85, count: 6, hang: 0.9 }),
    100: blossom(plant, 100, take(ends100, 120, "chance", { least: 0.25, seed: "bloom" }), { ...lime, prefix: "flower", form: "mass", flowerM: 0.12, lengthM: 0.95, widthM: 0.24, hang: 0.9 }),
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 60, "exposure"), { ...lime, prefix: "flower", form: "mass", flowerM: 0.06, lengthM: 0.2, widthM: 0.06, hang: 0.9 }),
  }, { en: "1:50: 150 tassels drawn 60 to 110 cm (true 6 to 15 cm) under the shoot ends, six flower knots on a spiral that hangs plumb under the leaves, one solid 24 cm wide; 1:100: each tassel one hanging mass of 95 by 24 cm; 1:200: masses of 20 by 6 cm; 1:500: below the printable feature.", de: "1:50: 150 Trauben, 60 bis 110 cm gezeichnet (wahr 6 bis 15 cm), unter den Triebenden, sechs Blütenknäuel auf einer Spirale, die lotrecht unter dem Laub hängt, ein Körper von 24 cm Breite; 1:100: jede Traube eine hängende Masse von 95 auf 24 cm; 1:200: Massen von 20 auf 6 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("tufts", { en: "Large five-lobed leaves at the shoot ends", de: "Grosse fünflappige Blätter an den Triebenden" }, "base", 60, {
    200: blossom(plant, 200, take(tips(plant, grown[200]), 70, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.24, lengthM: 0.46, widthM: 0.4, hang: 0.15 }),
  }, { en: "1:50 and 1:100: none, the leaves of the plant itself unfold small and grow; 1:200: one mass of 46 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50 und 1:100: keine, die Blätter der Pflanze selbst entfalten sich klein und wachsen; 1:200: eine Masse von 46 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("keys", { en: "Bunches of double samaras on the face of the crown", de: "Büschel von Flügelnüssen an der Kronenoberfläche" }, "base", 45, {
    50: keyed(50, 105, "keys"),
    100: keyed(100, 70, "keys"),
    200: knobs(plant, 200, face(200, 100), { ...key, prefix: "keys", radiusM: 0.11, outM: 0, dropM: 0 }),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: 105 long bunches of three double samaras that hang plumb from the nodes near the shoot ends, every wing drawn 34 by 12 cm (true 3 to 4 cm), the pair a right angle open downwards; 1:100: 70 bunches of wings of 44 cm; 1:200: masses of 22 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: 105 lange Büschel aus drei Doppelnüsschen, die lotrecht von den Knoten nahe den Triebenden hängen, jeder Flügel 34 auf 12 cm gezeichnet (wahr 3 bis 4 cm), das Paar ein nach unten offener rechter Winkel; 1:100: 70 Büschel mit Flügeln von 44 cm; 1:200: Massen von 22 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Dry bunches of samaras that stay on the bare shoots", de: "Trockene Fruchtbüschel, die an den kahlen Trieben bleiben" }, "base", 45, {
    50: keyed(50, 80, "held"),
    100: keyed(100, 40, "held"),
    200: fruit(plant, 200, take(tips(plant, twigs[200]), 60, "chance", { least: 0.3, seed: "keys" }), { ...key, prefix: "held", form: "mass", sizeM: 0.22, widthM: 0.1, stalkM: 0, hang: 0.95 }),
  }, { en: "Shown from leaf fall into winter, at places of the green ones. 1:50: 80 bunches of the same size; 1:100: 40; 1:200: hanging masses of 22 by 10 cm; 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter, an Stellen der grünen. 1:50: 80 Büschel derselben Größe; 1:100: 40; 1:200: hängende Massen von 22 auf 10 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("bark-flakes", { en: "Grey-pink plates where the grey bark has flaked off", de: "Graurosa Platten, von denen die graue Borke abgeplatzt ist" }, "base", 4, {
    50: patches(plant, trunk(50), { ...flaked, prefix: "flake", count: 34, from: 0.14, to: 0.96, lengthM: 0.52, widthM: 0.24 }),
    100: patches(plant, trunk(100), { ...flaked, prefix: "flake", count: 18, from: 0.14, to: 0.96, lengthM: 0.75, widthM: 0.32 }),
  }, { en: "The mark of an old sycamore, shown all year. 1:50: 34 flat, angular plates of six to eight uneven corners, up to 70 by 32 cm, a little lighter and pinker than the bark, scattered round the stem below the first limbs; 1:100: 18 larger ones; 1:200 and 1:500: below the printable feature.", de: "Das Kennzeichen eines alten Bergahorns, das ganze Jahr gezeigt. 1:50: 34 flache, kantige Platten mit sechs bis acht ungleichen Ecken, bis 70 auf 32 cm, etwas heller und rosiger als die Borke, rund um den Stamm unter den ersten Ästen verstreut; 1:100: 18 größere; 1:200 und 1:500: unter der druckbaren Größe." }, "trunk-bark"),
  part("litter", { en: "Large fallen leaves under the crown", de: "Grosses Falllaub unter der Krone" }, "centre", 110, {
    50: strewn(plant, 50, { ...leafFall, prefix: "litter", radiusM: 8.8, patches: 70, leaves: 14, leafM: 0.17, widthM: 0.15, spreadM: 1.7 }),
    100: strewn(plant, 100, { ...leafFall, prefix: "litter", radiusM: 8.8, patches: 44, leaves: 9, leafM: 0.21, widthM: 0.18, spreadM: 1.7 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 9.6, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 9.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 70 strewn handfuls of 14 leaves of 17 cm; 1:100: 44 handfuls of nine, the leaves drawn 21 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 70 verstreute Handvoll von je 14 17 cm grossen Blättern; 1:100: 44 Handvoll von je neun, die Blätter 21 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 520, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.06, minRadiusM: 0.018 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.07, minRadiusM: 0.02 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.08, minRadiusM: 0.035 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.12, minRadiusM: 0.07 }),
  }, { en: "1:50: a ridge of 6 cm on every stretch of limb and branch from 36 mm that rises less than 50 degrees; 1:100: from 40 mm; 1:200: on wood from 7 cm; 1:500: on the limbs from 14 cm.", de: "1:50: ein 6 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 36 mm, der flacher als 50 Grad steigt; 1:100: ab 40 mm; 1:200: auf Holz ab 7 cm; 1:500: auf den Ästen ab 14 cm." }),
];

type Looked = ReturnType<typeof look>;
type Kept = { readonly share: number; readonly size: number; readonly material?: string };
const all = (l: Looked) => dress(() => l, l);
const bare = all(look(0));
const weathered = (first: Kept, main: Kept, last: Kept, shade: Kept) => dress((k) => (k === 0 ? first : k < 3 ? main : last) as Looked, shade as Looked) as never;
const [YOUNG, FRESH, LATE, YELLOW, BROWN, TURN, OCHRE, LIME] = ["sycamore-leaf-young", "sycamore-leaf-fresh", "sycamore-leaf-late", "sycamore-leaf-yellow", "sycamore-leaf-brown", "sycamore-leaf-turning", "sycamore-leaf-ochre", "sycamore-leaf-lime"] as const;

/** 🍁️ The colours of the year, stop by stop; every group of clouds walks them, one behind the other. */
const GREENS = ["sycamore-leaf-light", "maple-leaf-sun", "sycamore-leaf-mid", "maple-leaf-sun", "sycamore-leaf-light"] as const;
const PATH = ["maple-leaf-sun", LATE, TURN, LIME, YELLOW, OCHRE, BROWN];
const season: Season = {
  asset: "sycamore-maple",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs of the asset into its leaf masses and tuned by eye against descriptions of Acer pseudoplatanus in winter, flower, leaf and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubmassen gewachsen und nach Augenmass an Beschreibungen von Acer pseudoplatanus im Winter, in Blüte, Laub und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  materials: [
    tint("sycamore-twig", { en: "Grey-brown bark of thick shoots", de: "Graubraune Rinde dicker Triebe" }, "#7c7462", { emissivity: 0.95 }),
    tint("sycamore-flaked", { en: "Young grey-pink bark under a flaked plate", de: "Junge, graurosa Rinde unter einer abgeplatzten Schuppe" }, "#a39489", { emissivity: 0.95 }),
    tint("sycamore-bud", { en: "Green bud scales with dark edges", de: "Grüne, dunkel gerandete Knospenschuppen" }, "#869552"),
    tint("sycamore-bud-open", { en: "Opening buds with reddish inner scales", de: "Aufbrechende Knospen mit rötlichen Innenschuppen" }, "#a2805a"),
    tint("sycamore-flower", { en: "Yellow-green flowers", de: "Gelbgrüne Blüten" }, "#b7c35a"),
    tint("sycamore-flower-late", { en: "Spent flowers", de: "Verblühte Blüten" }, "#9a9a58"),
    tint("sycamore-leaf-young", { en: "Crumpled unfolding leaves, bronze-green", de: "Zerknittert austreibende Blätter, bronzegrün" }, "#8d7f4b"),
    tint("sycamore-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrünes junges Laub" }, "#7fa44c"),
    tint("sycamore-leaf-late", { en: "Dulled late-summer leaves with tar spots", de: "Stumpfes Spätsommerlaub mit Teerflecken" }, "#4c6235"),
    tint("sycamore-leaf-light", { en: "Summer leaves turned to the light", de: "Dem Licht zugewandtes Sommerlaub" }, "#5f8340"),
    tint("sycamore-leaf-mid", { en: "Summer leaves half in the shade", de: "Sommerlaub im Halbschatten" }, "#52783a"),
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
  tissues: tissuesOf(plant, "maple-leaf-sun", "maple-leaf-shade"),
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), "keys-held": look([0.8, 0.45], 1, "sycamore-key"), litter: look([1, 0.1], 1, ["sycamore-litter", "sycamore-litter-old"]), "bark-flakes": look(1) }, { en: "Bare broad dome: thick upturned shoots with green buds, dry bunches of samaras thinning through the winter.", de: "Kahle breite Kuppel: dicke, aufgebogene Triebe mit grünen Knospen, trockene Fruchtbüschel, die über den Winter weniger werden." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look(1, [1, 1.4], ["sycamore-bud", "sycamore-bud-open"]), "keys-held": look([0.45, 0.2], 1, "sycamore-key"), litter: look([0.1, 0], 1, "sycamore-litter-old"), "bark-flakes": look(1) }, { en: "The green buds swell and open with reddish scales.", de: "Die grünen Knospen schwellen und öffnen sich mit rötlichen Schuppen." }),
    stage(plant, "leaf-out", unfold([YOUNG, YOUNG, "sycamore-leaf-pale"], 0.16, 0.5), { twigs: look(1), buds: look([1, 0], 1.4, "sycamore-bud-open"), "keys-held": look([0.2, 0], 1, "sycamore-key"), tufts: look([0, 1, 1], [0.4, 0.6, 0.75], YOUNG), flowers: look([0, 0.3], [0.5, 0.6]), "bark-flakes": look(1) }, { en: "Crumpled bronze-green leaves unfold at the shoot ends.", de: "Zerknitterte, bronzegrüne Blätter entfalten sich an den Triebenden." }),
    stage(plant, "flowering", all(look(1, [0.5, 0.7, 1], ["sycamore-leaf-pale", FRESH])), { twigs: look(1), tufts: look([1, 0.5, 0, 0, 0], [0.75, 0.95, 1], [YOUNG, "sycamore-leaf-pale", FRESH]), flowers: look([0.3, 1, 1, 0.8], [0.6, 1, 1, 1], ["sycamore-flower", "sycamore-flower-late"]), "bark-flakes": look(1) }, { en: "After the leaves: yellow-green tassels hang under the fresh foliage; the dome closes at the end.", de: "Nach dem Laub: gelbgrüne Trauben hängen unter den frischen Blättern; die Kuppel schliesst sich zum Schluss." }),
    stage(plant, "full-leaf", summer(FRESH, GREENS, "maple-leaf-shade"), { twigs: look(1), flowers: look([0.8, 0, 0, 0, 0, 0, 0, 0, 0], 1, "sycamore-flower-late"), keys: look([0, 1, 1], 1, ["sycamore-key-green", "sycamore-key-green", "sycamore-key-red"]), "bark-flakes": look(1) }, { en: "The authored billowing dark green dome; green bunches of samaras hang out of it.", de: "Die gezeichnete wogende, dunkelgrüne Kuppel; grüne Fruchtbüschel hängen heraus." }),
    stage(plant, "fruit-ripe", walked(PATH, 0, 2, { shade: "maple-leaf-shade", greens: GREENS }), { twigs: look(1), keys: look(1, 1, ["sycamore-key-red", "sycamore-key"]), "bark-flakes": look(1) }, { en: "Samaras turn from red-tinged to brown; the leaves dull and spot.", de: "Die Flügelnüsse werden von rötlich zu braun; das Laub wird stumpf und fleckig." }),
    stage(plant, "autumn-colour", walked(PATH, 2.6, 6.4, { shade: "maple-leaf-shade", greens: GREENS }), { twigs: look(1), keys: look([1, 0.55], 1, "sycamore-key"), litter: look([0, 0.25]), "bark-flakes": look(1) }, { en: "Modest colour: dull yellow, single leaf clusters browning first.", de: "Verhaltene Färbung: stumpfes Gelb, einzelne Laubbüschel werden zuerst braun." }),
    stage(plant, "leaf-fall", walked(PATH, 6.4, 8, { shade: "maple-leaf-shade", fall: true }), { twigs: look(1), buds: look([0, 1]), keys: look([0.55, 0, 0, 0, 0], 1, "sycamore-key"), "keys-held": look([0, 1, 0.95, 0.9, 0.8], 1, "sycamore-key"), litter: look([0.25, 1]), "bark-flakes": look(1) }, { en: "The large brown-yellow leaves fall; the dry fruit bunches stay on the bare shoots.", de: "Das grosse braungelbe Laub fällt; die trockenen Fruchtbüschel bleiben an den kahlen Trieben." }),
  ],
  weather: {
    snow: { tissues: weathered({ share: 1, size: 1, material: "sycamore-snow" }, { share: 1, size: 1, material: "sycamore-snow" }, { share: 1, size: 1 }, { share: 1, size: 1 }), parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten from the top.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird von oben her weiss." } },
    drought: { tissues: weathered({ share: 0.8, size: 0.93, material: "sycamore-leaf-dry" }, { share: 0.75, size: 0.93, material: "sycamore-leaf-dry" }, { share: 0.7, size: 0.93, material: "sycamore-leaf-dry" }, { share: 0.5, size: 0.93, material: "sycamore-leaf-dry" }), parts: [], notes: { en: "A tree of moist sites: leaf margins scorch, leaves curl and drop early, the inner crown first.", de: "Ein Baum frischer Standorte: Blattränder verbrennen, das Laub rollt sich ein und fällt früh, zuerst in der inneren Krone." } },
    frost: { tissues: weathered({ share: 0.8, size: 0.9, material: "sycamore-leaf-frost" }, { share: 0.85, size: 0.92, material: "sycamore-leaf-frost" }, { share: 0.9, size: 0.95, material: "sycamore-leaf-frost" }, { share: 1, size: 1 }), parts: [], notes: { en: "A late frost blackens the unfolding leaves of the outer crown.", de: "Spätfrost schwärzt das austreibende Laub der äusseren Krone." } },
  },
  swatches: keepSwatches("sycamore-maple", swatchesOf(plant, { "sycamore-twig": "twig", "sycamore-flaked": "straw", "sycamore-bud": "young", "sycamore-bud-open": "bronze", "sycamore-flower": "blossom", "sycamore-flower-late": "straw", "sycamore-leaf-young": "bronze", "sycamore-leaf-fresh": "young", "sycamore-leaf-late": "green", "sycamore-leaf-light": "young", "sycamore-leaf-mid": "green", "sycamore-leaf-turning": "green", "sycamore-leaf-pale": "young", "sycamore-leaf-lime": "young", "sycamore-leaf-ochre": "yellow", "sycamore-leaf-yellow": "yellow", "sycamore-leaf-brown": "brown", "sycamore-leaf-dry": "straw", "sycamore-leaf-frost": "dark", "sycamore-key-green": "young", "sycamore-key-red": "red", "sycamore-key": "brown", "sycamore-stalk": "straw", "sycamore-litter": "straw", "sycamore-litter-old": "brown", "sycamore-snow": "snow" }) as never),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
