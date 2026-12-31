/** 🌳️ The seasons of the northern red oak (Quercus rubra): `node red-oak.ts [out.json]` writes `🗂️catalog/🌳️vegetation/red-oak/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m01.md`: stout limbs that run out straighter and more steeply than those of the English oak, smooth olive-brown twigs with clusters of pointed red-brown buds, last year's acornlets on the bare twigs (the acorns ripen in the second autumn), pink-red young leaves with long yellow-green catkins, large bristle-lobed leaves, a deep red to orange-brown autumn from the top down and russet leaves that fall late.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, catkins, census, fruit, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "../kit/🟦️.ts";
import { carriers, drifts } from "../f01/lib.ts";
import { strewn } from "../r4/crown.ts";
import { keepSwatches, woodOf } from "../r8/asset.ts";
import { sweepOf } from "../r9a/red-oak-limbs.ts";
import { dress, summer, tissuesOf, unfold, walked } from "../r9a/year.ts";
import { kept, swatchesFor } from "./lib.ts";
import { styleIds } from "../r2/lib.ts";


const authored = readPlant("red-oak");
const sweep = sweepOf(authored);
const plant = sweep.plant;

const habit: Habit = { seed: "red-oak", spacingM: 0.7, stepM: 0.2, killM: 0.6, inertia: 0.88, light: 0.1, hostRadiusM: 0.2, tipRadiusM: 0.007, maxLengthM: 3, reachM: 1.3, coneDeg: 52, turnDeg: 12, forkDeg: 48, slender: 17, lateralShare: 0.7, tip: "upturned", tipLift: 0.06, tipShare: 0.4, lofts: 300, minLengthM: 0.5 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.8, stepM: 0.25, killM: 0.66, tipRadiusM: 0.01, lofts: 190, minLengthM: 0.6 },
  200: { ...habit, spacingM: 1.15, stepM: 0.36, killM: 1, tipRadiusM: 0.02, maxLengthM: 3.6, reachM: 1.9, lofts: 130, minLengthM: 1 },
  500: { ...habit, spacingM: 1.8, stepM: 0.5, killM: 1.5, tipRadiusM: 0.05, maxLengthM: 4, reachM: 2.6, hostRadiusM: 0.3, lofts: 55, minLengthM: 1.5 },
};
const own = woodOf("red-oak");
const sprung = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? kept(`red-oak-swept-twigs-${s}`, [habits[s], sweep.solids[s]], () => grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood, ...sprung[s]], { seed: "red-oak-carrier", deeper: 0.22, tipRadiusM: habits[s].tipRadiusM })]])) as unknown as Record<Scale, Twig[]>;
const twigs = grown;

const wood = { material: "red-oak-bark-young", tone: 0.42 };
const redBrown = { material: "red-oak-bud", tone: 0.34 };
const russet = { material: "red-oak-leaf-kept", tone: 0.5 };
const pink = { material: "red-oak-leaf-unfolding", tone: 0.7 };
const yellow = { material: "red-oak-catkin", tone: 0.78 };
const nut = { material: "red-oak-acorn", tone: 0.4 };
const saucer = { material: "red-oak-acorn-cup", tone: 0.5 };
const fallen = { material: "red-oak-litter", tone: 0.45 };
const white = { material: "red-oak-snow", tone: 0.96 };

const outer = (s: Scale, everyM: number, lastM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 50, lastM, from: 0.3, to: 0.97 });
const older = (s: Scale, everyM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 60, from: 0.45, to: 0.8 });
const mass = (s: Scale, sites: readonly Site[], dress: { material: string; tone: number }, prefix: string, sizeM: number, hang = 0.2) => blossom(plant, s, sites, { ...dress, prefix, form: "mass", flowerM: sizeM * 0.7, lengthM: sizeM, widthM: sizeM * 0.7, hang });

const parts = [
  part("limbs", { en: "Stout limbs that sweep up and out in place of the straight ones of the asset", de: "Kräftige, geschwungen aufstrebende Äste anstelle der geraden des Assets" }, "base", 0, sweep.solids, { en: "Every limb, its continuation and its side branches on their own bones and between their own ends, bowed by up to 30 cm and bent a little every 1.5 m (1:50, 1:100), 1.8 m (1:200) and 2.2 m (1:500): straighter than the English oak, but no two limbs alike.", de: "Jeder Ast, seine Fortsetzung und seine Seitenäste auf den eigenen Knochen und zwischen den eigenen Enden, um bis zu 30 cm gebogen und alle 1,5 m (1:50, 1:100), 1,8 m (1:200) und 2,2 m (1:500) leicht abgewinkelt: gerader als die Stieleiche, aber kein Ast wie der andere." }, "limb-bark"),
  part("twigs", { en: "Stout, straight, ascending branches and twigs", de: "Kräftige, gerade, aufstrebende Äste und Zweige" }, "base", 260, {
    50: twigSolids(plant, grown[50], { ...wood, prefix: "twig" }),
    100: twigSolids(plant, grown[100], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50: stout, straight, alternate shoots of two orders at stated nodes, 44 to 48 degrees off their limb and rising, that close the broad crown evenly, ends drawn 36 to 40 mm; 1:100: the same wider apart; 1:200: branches with ends of 40 mm; 1:500: leaders of 100 mm that close the bare outline.", de: "1:50: kräftige, gerade, wechselständige Triebe zweier Ordnungen an festgelegten Knoten, 44 bis 48 Grad von ihrem Ast abstehend und aufstrebend, die die breite Krone gleichmäßig schließen, Enden mit 36 bis 40 mm gezeichnet; 1:100: dieselben weiter gestellt; 1:200: Äste mit Enden von 40 mm; 1:500: Leittriebe von 100 mm, die den kahlen Umriss schließen." }, "limb-bark"),
  part("buds", { en: "Clusters of pointed red-brown end buds", de: "Gehäufte, spitze, rotbraune Endknospen" }, "base", 0.5, {
    50: buds(plant, 50, take(tips(plant, twigs[50]), 220, "exposure"), { ...redBrown, prefix: "bud", lengthM: 0.15, widthM: 0.085 }),
    100: buds(plant, 100, take(tips(plant, twigs[100]), 140, "exposure"), { ...redBrown, prefix: "bud", lengthM: 0.2, widthM: 0.115 }),
  }, { en: "1:50: the cluster of pointed end buds (each 7 mm) of 220 shoots as one pointed knob drawn 15 by 8.5 cm; 1:100: 140 of 20 by 11.5 cm; coarser scales: below the printable feature.", de: "1:50: die gehäuften, spitzen Endknospen (je 7 mm) von 220 Trieben als ein spitzer Knoten, 15 auf 8,5 cm gezeichnet; 1:100: 140 von 20 auf 11,5 cm; gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("acornlets", { en: "Half-grown acorns of last year on the bare twigs", de: "Halbwüchsige Eicheln des Vorjahres an den kahlen Zweigen" }, "base", 0.4, {
    50: buds(plant, 50, take(older(50, 0.4), 110, "chance", { least: 0.25, seed: "acornlet" }), { ...saucer, prefix: "acornlet", lengthM: 0.09, widthM: 0.09, pressed: 0.2 }),
  }, { en: "1:50: 110 acornlets of 8 mm, drawn 9 cm, sitting close on last year's wood (red oak acorns take two years); coarser scales: below the printable feature.", de: "1:50: 110 Eichelansätze von 8 mm, 9 cm gezeichnet, dicht am vorjährigen Holz (Roteichen-Eicheln brauchen zwei Jahre); gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("kept-leaves", { en: "Russet leathery leaves that stay late", de: "Rostbraunes, ledriges Laub, das lange bleibt" }, "base", 3, {
    200: mass(200, take(tips(plant, grown[200]), 22, "chance", { most: 0.55, seed: "kept" }), russet, "kept", 0.32),
  }, { en: "1:50 and 1:100: none, single leaf bunches of the plant itself stay on; 1:200: 22 loose masses of 32 cm; 1:500: too few to print.", de: "1:50 und 1:100: keine, einzelne Blattbüschel der Pflanze selbst bleiben hängen; 1:200: 22 lockere Massen von 32 cm; 1:500: zu wenige für den Druck." }, "leaf-sun"),
  part("leaf-tufts", { en: "Downy, drooping young leaves at the twig ends", de: "Flaumige, hängende junge Blätter an den Zweigenden" }, "base", 12, {
    200: mass(200, take(tips(plant, grown[200]), 100, "chance", { seed: "tuft" }), pink, "tuft", 0.34),
    500: mass(500, take(tips(plant, grown[500]), 50, "chance", { seed: "tuft" }), pink, "tuft", 0.65),
  }, { en: "1:50 and 1:100: none, the leaf bunches of the plant itself unfold small and red; 1:200: 100 masses of 34 cm; 1:500: 27 masses of 65 cm.", de: "1:50 und 1:100: keine, die Blattbüschel der Pflanze selbst entfalten sich klein und rot; 1:200: 100 Massen von 34 cm; 1:500: 27 Massen von 65 cm." }, "leaf-sun"),
  part("catkins", { en: "Long hanging yellow-green catkins", de: "Lange, hängende, gelbgrüne Kätzchen" }, "base", 3, {
    50: catkins(plant, 50, take(outer(50, 0.3, 0.9), 125, "chance", { least: 0.15, seed: "catkin" }), { ...yellow, prefix: "catkin", lengthM: 0.55, widthM: 0.065, count: 5, hang: 1, fanDeg: 30 }),
    100: catkins(plant, 100, take(outer(100, 0.4, 0.9), 80, "chance", { least: 0.2, seed: "catkin" }), { ...yellow, prefix: "catkin", lengthM: 0.7, widthM: 0.1, count: 3, hang: 1, fanDeg: 34 }),
  }, { en: "1:50: bunches of five hanging catkins drawn 55 by 6.5 cm (true 6 to 10 cm) at 125 nodes at the base of the new shoots; 1:100: 80 bunches of three catkins drawn 70 by 10 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: Büschel aus fünf hängenden Kätzchen, 55 auf 6,5 cm gezeichnet (wahr 6 bis 10 cm), an 125 Knoten am Grund der Neutriebe; 1:100: 80 Büschel aus drei Kätzchen, 70 auf 10 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("late-tufts", { en: "Last russet leaves in loose tufts along the branches", de: "Letztes rostbraunes Laub in lockeren Tuffs entlang der Zweige" }, "base", 6, {
    200: mass(200, take(outer(200, 0.5, 1.4), 70, "chance", { seed: "late" }), russet, "late", 0.7, 0.45),
  }, { en: "What a thinning cluster leaves behind. 1:50 and 1:100: none, the leaf bunches thin one by one; 1:200: 70 of 70 cm; 1:500: the shrinking clusters alone.", de: "Was ein sich lichtendes Büschel zurücklässt. 1:50 und 1:100: keine, die Blattbüschel lichten sich eines nach dem anderen; 1:200: 70 von 70 cm; 1:500: allein die schrumpfenden Büschel." }, "leaf-sun"),
  part("acorns", { en: "Stout acorns in flat saucer cups", de: "Gedrungene Eicheln in flachen, tellerförmigen Bechern" }, "base", 16, {
    50: fruit(plant, 50, take(older(50, 0.4), 105, "chance", { least: 0.2, seed: "acornlet" }), { ...nut, prefix: "acorn", form: "nut", sizeM: 0.34, widthM: 0.27, stalkM: 0, hang: 0.7, husk: { ...saucer, prefix: "cup" } }),
    100: fruit(plant, 100, take(older(100, 0.5), 70, "chance", { least: 0.2, seed: "acornlet" }), { ...nut, prefix: "acorn", form: "nut", sizeM: 0.32, widthM: 0.26, stalkM: 0, hang: 0.7 }),
  }, { en: "1:50: 105 stout acorns, drawn 34 by 27 cm (true 20 to 25 mm) so that they read between the leaves, in their flat saucer cups, almost stalkless on the two-year-old wood where the acornlets sat; 1:100: 70 acorns drawn 32 cm, the cup merged; 1:200 and 1:500: below the printable feature.", de: "1:50: 105 gedrungene Eicheln, 34 auf 27 cm gezeichnet (wahr 20 bis 25 mm), damit sie zwischen dem Laub lesbar sind, in ihren flachen, tellerförmigen Bechern, fast ungestielt am zweijährigen Holz, wo die Ansätze saßen; 1:100: 70 Eicheln, 32 cm gezeichnet, der Becher verschmolzen; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("litter", { en: "Fallen russet leaves", de: "Rostbraunes Falllaub" }, "centre", 45, {
    50: [...strewn(plant, 50, { ...fallen, prefix: "litter", radiusM: 8.4, patches: 75, leaves: 13, leafM: 0.24, widthM: 0.15, spreadM: 1.5 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 8.6, count: 34, sizeM: 1.2, heightM: 0.08 })],
    100: strewn(plant, 100, { ...fallen, prefix: "litter", radiusM: 8.4, patches: 46, leaves: 9, leafM: 0.32, widthM: 0.2, spreadM: 1.5 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 8.4, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 8.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 75 strewn handfuls of 13 leaves, drawn 24 by 15 cm, out to the drip line and 34 drifts up to 1.2 m across and 8 cm high, which carry the litter in the elevations; 1:100: 46 handfuls of nine, the leaves drawn 32 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 75 verstreute Handvoll von je 13 Blättern, 24 auf 15 cm gezeichnet, bis zur Kronentraufe und 34 bis 1,2 m breite, 8 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 46 Handvoll von je neun, die Blätter 32 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 360, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.05, minRadiusM: 0.018 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.06, minRadiusM: 0.022 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.08, minRadiusM: 0.035 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood, depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and branch from 36 mm thick that rises less than 50 degrees; 1:100: the same at 6 cm; 1:200: on wood from 7 cm; 1:500: on limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 36 mm Dicke, der flacher als 50 Grad steigt; 1:100: dasselbe mit 6 cm; 1:200: auf Holz ab 7 cm; 1:500: auf Ästen ab 12 cm." }),
];

type L = ReturnType<typeof look>;
const all = (l: L) => ({ ...dress(() => l, l), "straight-limbs": look(0) });
const bare = all(look(0));
/** 🍂️ A few bunches of the last group keep their dry leaves into spring, as red oaks do. */
const holding = (from: number, to: number, colour: string) => ({ ...bare, "leaves-5": look([from, to], 0.82, colour) });
const limbed = (looks: Record<string, L>) => ({ ...looks, "straight-limbs": look(0) });
const GREENS = ["red-oak-leaf-light", "red-oak-leaf-sun", "red-oak-leaf-mid", "red-oak-leaf-sun", "red-oak-leaf-light"] as const;
/** 🍁️ The stations of the red oak's autumn: green, bronze, amber, orange, scarlet, deep red, russet; every group of bunches walks them, one behind the other. */
const G = "red-oak-leaf-late", F = "red-oak-leaf-flush", T = "red-oak-leaf-turning", A = "red-oak-leaf-amber", O = "red-oak-leaf-orange", S = "red-oak-leaf-scarlet", R = "red-oak-leaf-red", OB = "red-oak-leaf-orange-brown", U = "red-oak-leaf-russet";
const PATH = ["red-oak-leaf-sun", T, A, O, S, R, U];

const season: Season = {
  asset: "red-oak",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Branches grown with the season kit from the limbs of the asset into its leaf clusters; organs and colours tuned by eye against descriptions of Quercus rubra through the year (sources in the ticket report of modeller m01).", de: "Äste mit dem Jahreszeiten-Baukasten aus den Starkästen des Assets in seine Laubbüschel gewachsen; Organe und Farben nach Augenmaß an Beschreibungen von Quercus rubra im Jahreslauf abgestimmt (Quellen im Ticketbericht von Modellierer m01)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "An open-grown northern red oak (Quercus rubra) of about 70 years, 22 m high: a short, stout bole with the flat-ridged, fissured bark of the species divides from 3 m on into fourteen big, spreading limbs that carry a broad, round crown about 19 m wide.", de: "Eine frei gewachsene Roteiche (Quercus rubra) von etwa 70 Jahren, 22 m hoch: Ein kurzer, kräftiger Stamm mit der flachrippigen, gefurchten Borke der Art teilt sich ab 3 m in vierzehn große, ausladende Äste, die eine breite, runde Krone von etwa 19 m Breite tragen." },
  materials: [
    tint("red-oak-bud", { en: "Red-brown bud scales", de: "Rotbraune Knospenschuppen" }, "#7d4a36"),
    tint("red-oak-bud-swell", { en: "Lengthening buds with paler scale edges", de: "Sich streckende Knospen mit helleren Schuppenrändern" }, "#946a48"),
    tint("red-oak-leaf-unfolding", { en: "Unfolding pink-red downy leaves", de: "Austreibendes, rosarotes, flaumiges Laub" }, "#c98f78"),
    tint("red-oak-leaf-gold", { en: "Young leaves passing from red to gold", de: "Junges Laub im Übergang von Rot zu Gold" }, "#cdb468"),
    tint("red-oak-leaf-young", { en: "Yellowish green young leaves", de: "Gelblich grünes junges Laub" }, "#a9b962"),
    tint("red-oak-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpfes, dunkles Spätsommerlaub" }, "#4d6634"),
    tint("red-oak-leaf-flush", { en: "Leaves with a first yellow-green flush", de: "Laub mit erstem gelbgrünem Schimmer" }, "#82933b"),
    tint("red-oak-leaf-light", { en: "Summer leaves turned to the light", de: "Dem Licht zugewandtes Sommerlaub" }, "#5f8640"),
    tint("red-oak-leaf-mid", { en: "Summer leaves half in the shade", de: "Sommerlaub im Halbschatten" }, "#527839"),
    tint("red-oak-leaf-turning", { en: "Leaves turning golden bronze", de: "Goldbronzen umfärbendes Laub" }, "#a8923a"),
    tint("red-oak-leaf-amber", { en: "Amber-yellow leaves", de: "Bernsteingelbes Laub" }, "#c2923a"),
    tint("red-oak-leaf-orange", { en: "Orange leaves before they redden", de: "Oranges Laub vor dem Röten" }, "#c97a32"),
    tint("red-oak-leaf-red", { en: "Deep red autumn leaves", de: "Tiefrotes Herbstlaub" }, "#9c3b2d"),
    tint("red-oak-leaf-scarlet", { en: "Scarlet to orange autumn leaves", de: "Scharlachrotes bis oranges Herbstlaub" }, "#bb5a2f"),
    tint("red-oak-leaf-orange-brown", { en: "Orange-brown autumn leaves", de: "Orangebraunes Herbstlaub" }, "#aa7136"),
    tint("red-oak-leaf-russet", { en: "Russet leaves about to fall", de: "Rostbraunes Laub vor dem Fall" }, "#8b5a36"),
    tint("red-oak-leaf-kept", { en: "Dry russet leaves kept into winter", de: "Dürres, rostbraunes Winterlaub" }, "#96704b"),
    tint("red-oak-leaf-dry", { en: "Leaves browned at the margins by drought", de: "Von Trockenheit an den Rändern gebräuntes Laub" }, "#8f854a"),
    tint("red-oak-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärztes junges Laub" }, "#4f3b2c"),
    tint("red-oak-catkin", { en: "Yellow-green catkins", de: "Gelbgrüne Kätzchen" }, "#bcc46c"),
    tint("red-oak-catkin-spent", { en: "Spent brown catkins", de: "Verblühte braune Kätzchen" }, "#9b8855"),
    tint("red-oak-acorn-green", { en: "Green acorns of the second summer", de: "Grüne Eicheln des zweiten Sommers" }, "#8b9c58"),
    tint("red-oak-acorn", { en: "Red-brown ripe acorns", de: "Rotbraune reife Eicheln" }, "#7a4d30"),
    tint("red-oak-acorn-cup", { en: "Flat grey-brown cups", de: "Flache, graubraune Becher" }, "#8a7558"),
    tint("red-oak-litter", { en: "Fallen russet leaves", de: "Rostbraunes Falllaub" }, "#8c5d38"),
    tint("red-oak-litter-old", { en: "Leathery brown litter of last year", de: "Ledrige braune Laubstreu des Vorjahres" }, "#8b765c"),
    tint("red-oak-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "red-oak-bark": "#7b7872", "red-oak-bark-young": "#7a766c", "red-oak-wood": "#c9a184", "red-oak-leaf-sun": "#476b33", "red-oak-leaf-shade": "#3a592e" },
  tissues: [
    ...tissuesOf(plant, "red-oak-leaf-sun", "red-oak-leaf-shade"),
    { id: "straight-limbs", title: { en: "Straight limbs of the asset, replaced by the sweeping ones", de: "Gerade Äste des Assets, durch die geschwungenen ersetzt" }, materials: ["red-oak-bark-young", "red-oak-wood"], ids: [...new Set([...sweep.hidden, ...styleIds(plant, (solid) => (solid.material === "red-oak-bark-young" || solid.material === "red-oak-wood") && !/^(foot|root|basal|base|stem|bole|trunk|shaft|leader)/u.test(solid.id))])], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", holding(0.5, 0.25, "red-oak-leaf-kept"), { limbs: look(1), twigs: look(1), buds: look(1), acornlets: look(1), "kept-leaves": look([0.7, 0.3]), "late-tufts": look([0.25, 0, 0, 0], 0.7, [U, "red-oak-leaf-kept"]), litter: look([1, 0.75], 1, ["red-oak-litter", "red-oak-litter-old"]) }, { en: "Bare, broad and round: stout straight branches, knobs of pointed red-brown buds, acornlets on last year's twigs; some russet leaves hang on.", de: "Kahl, breit und rund: kräftige gerade Äste, Knoten spitzer rotbrauner Knospen, Eichelansätze an den vorjährigen Zweigen; etwas rostbraunes Laub bleibt hängen." }),
    stage(plant, "bud-swell", holding(0.25, 0, "red-oak-leaf-kept"), { limbs: look(1), twigs: look(1), buds: look(1, [1, 1.45], ["red-oak-bud", "red-oak-bud-swell"]), acornlets: look(1), "kept-leaves": look([0.3, 0.05]), litter: look([0.75, 0.6], 1, "red-oak-litter-old") }, { en: "The buds fatten and lengthen to a centimetre.", de: "Die Knospen werden dick und strecken sich auf einen Zentimeter." }),
    stage(plant, "flowering", limbed(unfold(["red-oak-leaf-unfolding", "red-oak-leaf-unfolding", "red-oak-leaf-gold", "red-oak-leaf-young"], 0.2, 0.55)), { limbs: look(1), twigs: look(1), buds: look([1, 0.3, 0], 1.45, "red-oak-bud-swell"), acornlets: look(1), "kept-leaves": look([0.05, 0]), "leaf-tufts": look([0, 1, 1, 1], [0.4, 0.9, 1, 1], ["red-oak-leaf-unfolding", "red-oak-leaf-unfolding", "red-oak-leaf-gold", "red-oak-leaf-young"]), catkins: look([0, 0.9, 1, 0.6], [0.4, 1, 1, 1], ["red-oak-catkin", "red-oak-catkin", "red-oak-catkin-spent"]), litter: look([0.6, 0.45], 1, "red-oak-litter-old") }, { en: "Pink-red, downy, drooping young leaves turn yellowish green; long catkins hang from the base of the new shoots.", de: "Rosarote, flaumige, hängende junge Blätter werden gelblich grün; lange Kätzchen hängen am Grund der Neutriebe." }),
    stage(plant, "full-leaf", limbed({ ...summer("red-oak-leaf-young", GREENS, "red-oak-leaf-shade") }), { limbs: look(1), twigs: look(1), "leaf-tufts": look([1, 0, 0, 0], 1, ["red-oak-leaf-young", "red-oak-leaf-sun"]), catkins: look([0.6, 0, 0, 0], 1, "red-oak-catkin-spent"), acornlets: look([1, 0]), acorns: look([0, 1], [0.45, 0.8], "red-oak-acorn-green"), litter: look([0.45, 0.2], 1, "red-oak-litter-old") }, { en: "The leaf clusters fill out to the authored summer crown: broad and round, of large matt dark green leaves; last year's acornlets swell.", de: "Die Laubbüschel wachsen zur gezeichneten Sommerkrone aus: breit und rund, aus großen, matt dunkelgrünen Blättern; die Eichelansätze des Vorjahres schwellen." }),
    stage(plant, "fruit-ripe", limbed(walked(PATH, 0, 0.55, { shade: "red-oak-leaf-shade", lag: 0.5, greens: GREENS })), { limbs: look(1), twigs: look(1), acorns: look([1, 0.6], [0.8, 1], ["red-oak-acorn-green", "red-oak-acorn"]), litter: look([0.2, 0.12], 1, "red-oak-litter-old") }, { en: "The stout acorns of the second year turn red-brown in their flat cups and drop; the top begins to bronze.", de: "Die gedrungenen Eicheln des zweiten Jahres werden in ihren flachen Bechern rotbraun und fallen; der Wipfel beginnt bronzen zu werden." }),
    stage(plant, "autumn-colour", limbed(walked(PATH, 2.2, 6, { shade: "red-oak-leaf-shade", lag: 0.55, greens: GREENS })), { limbs: look(1), twigs: look(1), acorns: look([0.6, 0.1], 1, "red-oak-acorn"), litter: look([0.12, 0.3], 1, ["red-oak-litter-old", "red-oak-litter"]) }, { en: "Deep red in the top, scarlet and orange below, orange-brown in the low and inner crown.", de: "Tiefrot im Wipfel, scharlachrot und orange darunter, orangebraun in der unteren und inneren Krone." }),
    stage(plant, "leaf-fall", limbed({ ...walked(PATH, 5.2, 7.4, { shade: "red-oak-leaf-shade", lag: 0.5, fall: true }), "leaves-5": look([1, 1, 0.9, 0.7, 0.5], [1, 0.82], [S, OB, U]) }), { limbs: look(1), twigs: look(1), buds: look([0, 1]), acornlets: look([0, 1]), "kept-leaves": look([0, 0.7], 1, ["red-oak-leaf-russet", "red-oak-leaf-kept"]), "late-tufts": look([0, 0.7, 1, 0.8, 0.25], [0.7, 1, 1, 0.9, 0.7], [OB, U, U]), litter: look([0.3, 1], 1, "red-oak-litter") }, { en: "The leathery leaves turn russet and fall late; this year's acornlets and next year's buds show on the bare twigs.", de: "Das ledrige Laub wird rostbraun und fällt spät; an den kahlen Zweigen zeigen sich die Eichelansätze dieses Jahres und die Knospen fürs nächste." }),
  ],
  weather: {
    snow: { tissues: dress(() => ({ share: 1, size: 1, material: "red-oak-snow" }) as never, { share: 1, size: 1 } as never) as never, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; foliage, where there is any, whitens.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiß." } },
    drought: { tissues: dress((k) => ({ share: [0.7, 0.78, 0.84, 0.88, 0.92][k]!, size: 0.94, material: "red-oak-leaf-dry" }) as never, { share: 0.8, size: 0.95 } as never) as never, parts: [], notes: { en: "Leaf margins brown and leaves are shed early, the top first.", de: "Die Blattränder bräunen, das Laub fällt früh, zuerst im Wipfel." } },
    frost: { tissues: dress((k) => ({ share: [0.65, 0.7, 0.75, 0.8, 0.85][k]!, size: 0.85, material: "red-oak-leaf-frost" }) as never, { share: 0.8, size: 0.9, material: "red-oak-leaf-frost" } as never) as never, parts: [], notes: { en: "A late frost blackens the soft young leaves, most on the low limbs.", de: "Spätfrost schwärzt das weiche junge Laub, am stärksten an den unteren Ästen." } },
  },
  swatches: keepSwatches("red-oak", swatchesFor({ "red-oak-bark": "bark", "red-oak-bark-young": "bark", "red-oak-wood": "wood", "red-oak-leaf-sun": "green", "red-oak-leaf-shade": "green", "red-oak-bud": "copper", "red-oak-bud-swell": "brown", "red-oak-leaf-unfolding": "pink", "red-oak-leaf-gold": "straw", "red-oak-leaf-young": "green-pale", "red-oak-leaf-late": "green", "red-oak-leaf-light": "green-pale", "red-oak-leaf-mid": "green", "red-oak-leaf-flush": "yellow", "red-oak-leaf-turning": "yellow", "red-oak-leaf-amber": "yellow", "red-oak-leaf-orange": "orange", "red-oak-leaf-red": "red", "red-oak-leaf-scarlet": "red", "red-oak-leaf-orange-brown": "orange", "red-oak-leaf-russet": "copper", "red-oak-leaf-kept": "brown", "red-oak-leaf-dry": "straw", "red-oak-leaf-frost": "dark", "red-oak-catkin": "straw", "red-oak-catkin-spent": "brown", "red-oak-acorn-green": "green-pale", "red-oak-acorn": "brown", "red-oak-acorn-cup": "bark-pale", "red-oak-litter": "copper", "red-oak-litter-old": "brown", "red-oak-snow": "snow" }) as never),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
