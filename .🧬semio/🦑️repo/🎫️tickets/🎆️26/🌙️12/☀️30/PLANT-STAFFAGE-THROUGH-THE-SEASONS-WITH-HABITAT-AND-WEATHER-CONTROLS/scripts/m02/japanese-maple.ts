/** 🍁️ The seasons of the Japanese maple (Acer palmatum): `node japanese-maple.ts [out.json]` writes `🗂️catalog/🌳️vegetation/japanese-maple/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m02.md`: three slender stems, near-horizontal limbs in flat tiers that end in a fine lace of thin red-green twigs forking in pairs, each shoot ending in two tiny red buds instead of one, small drooping purple-red flower clusters under the unfolding leaves, small red-tinged double samaras, scarlet autumn colour from the outside in.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../m01/lib.ts — the centre lines of wood authored as polyhedra
 * @see ./maple.ts — tassels, samara bunches, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig, type Wood } from "../kit/🟦️.ts";
import { tubed } from "../m01/lib.ts";
import { faceSites, rooted } from "../f03/lib.ts";
import { strewn } from "../r4/crown.ts";
import { keepSwatches, woodOf } from "../r8/asset.ts";
import { dress, summer, tissuesOf, unfold, walked } from "../r9a/year.ts";
import { samaras, swatchesOf, tassels } from "./maple.ts";

const plant = tubed(readPlant("japanese-maple"));

const limbs = (w: Wood): boolean => !w.id.startsWith("twig-") && !w.id.startsWith("root");
const habit: Habit = { seed: "palmatum", spacingM: 0.27, stepM: 0.08, killM: 0.2, inertia: 0.7, light: 0.0, hostRadiusM: 0.06, tipRadiusM: 0.005, maxLengthM: 1.1, reachM: 0.6, coneDeg: 70, turnDeg: 30, slender: 30, lateralShare: 0.7, forkDeg: 55, tip: "straight", lofts: 150, minLengthM: 0.12 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.36, stepM: 0.11, killM: 0.28, reachM: 0.75, tipRadiusM: 0.01, lofts: 130, minLengthM: 0.22 },
  200: { ...habit, spacingM: 0.5, stepM: 0.15, killM: 0.4, reachM: 1, tipRadiusM: 0.02, lateralShare: 1, slender: 14, lofts: 60, minLengthM: 0.3, hostRadiusM: 0.06 },
  500: { ...habit, spacingM: 0.55, stepM: 0.2, killM: 0.45, reachM: 2, maxLengthM: 1.8, coneDeg: 85, tipRadiusM: 0.05, lateralShare: 1, slender: 6, lofts: 26, minLengthM: 0.25, hostRadiusM: 0.3 },
};
const own = woodOf("japanese-maple");
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? rooted(plant, s, grow(plant, s, habits[s], { from: (w) => limbs(w) && !/^wood-stem-[we]$/u.test(w.id) }), (id) => /^(limb|wood)-/u.test(id))])) as unknown as Record<Scale, Twig[]>;
const twigs = grown;

const wood = { material: "palmatum-twig", tone: 0.42, prefix: "spray" };
const red = { material: "palmatum-bud", tone: 0.32 };
const purple = { material: "palmatum-flower", tone: 0.4 };
const young = { material: "palmatum-leaf-young", tone: 0.7 };
const key = { material: "palmatum-key", tone: 0.56 };
const stalk = { material: "palmatum-stalk", tone: 0.5 };
const leafFall = { material: "palmatum-litter", tone: 0.5 };
const white = { material: "palmatum-snow", tone: 0.96 };

const ends50 = tips(plant, twigs[50]);
const ends100 = tips(plant, twigs[100]);
const sides = (s: Scale, everyM: number, lastM: number) => nodes(plant, grown[s], { everyM, phyllotaxis: "opposite", angleDeg: 50, lastM, from: 0.15, to: 0.97 });
const clusters = (m: { readonly id: string; readonly material: string }): boolean => m.material === "maple-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "palmatum-keys", sinkM: 0.01, of: clusters, spreadDeg: 55 });
const woodOn = (s: Scale) => [...plant.levels[s].wood.filter(limbs), ...grown[s]];

const keyed = (s: 50 | 100, count: number, prefix: string) => samaras(plant, s, take(sides(s, 0.07, 0.22), count, "chance", { least: 0.1, seed: "keys" }), { ...key, prefix, wingM: s === 50 ? 0.11 : 0.15, widthM: s === 50 ? 0.044 : 0.06, pairs: 2, stalkM: 0.09, hang: 0.8, openDeg: 138, stalk: { ...stalk, prefix } });

const parts = [
  part("twigs", { en: "Fine sprays of twigs forking in pairs, in flat tiers", de: "Feine, paarig gegabelte Zweigfächer in flachen Etagen" }, "base", 6, {
    50: twigSolids(plant, grown[50], wood), 100: twigSolids(plant, grown[100], wood), 200: twigSolids(plant, grown[200], wood), 500: twigSolids(plant, grown[500], wood),
  }, { en: "1:50: thin shoots that leave the arching boughs in pairs and fork again in pairs in one lying plane, so that every bough carries its own layer, ends at the printable 12 mm (true 2 mm); 1:100: the same wider apart at 21 mm; 1:200: the leading twig of every cluster at 40 mm; 1:500: some twenty stout twigs at 10 cm, which keep the layered outline of the bare crown.", de: "1:50: dünne Triebe, die paarig aus den überhängenden Ästen treten und sich in einer liegenden Ebene wieder paarig gabeln, sodass jeder Ast seine eigene Lage trägt, Enden mit den druckbaren 12 mm (wahr 2 mm); 1:100: dieselben weiter gestellt mit 21 mm; 1:200: der Leitzweig jedes Büschels mit 40 mm; 1:500: rund zwanzig kräftige Zweige mit 10 cm, die den geschichteten Umriss der kahlen Krone halten." }, "limb-bark"),
  part("buds", { en: "Tiny red buds in pairs at the shoot ends", de: "Winzige rote Knospenpaare an den Triebenden" }, "base", 0.02, {
    50: buds(plant, 50, take(ends50, 230, "exposure"), { ...red, prefix: "bud", lengthM: 0.026, widthM: 0.034, across: true }),
  }, { en: "1:50: the two buds that end every shoot instead of one end bud, as one bar across the shoot end, drawn 34 by 26 mm (true 5 mm); 1:100 to 1:500: below the printable feature.", de: "1:50: die zwei Knospen, die jeden Trieb statt einer Endknospe abschliessen, als ein Querbalken am Triebende, 34 auf 26 mm gezeichnet (wahr 5 mm); 1:100 bis 1:500: unter der druckbaren Grösse." }),
  part("flowers", { en: "Small drooping purple-red flower clusters", de: "Kleine, hängende purpurrote Blütenbüschel" }, "base", 0.5, {
    50: tassels(plant, 50, take(ends50, 140, "chance", { least: 0.1, seed: "bloom" }), { ...purple, prefix: "flower", flowerM: 0.04, widthM: 0.07, lengthM: 0.17, count: 6, hang: 0.85 }),
    100: blossom(plant, 100, take(ends100, 90, "chance", { least: 0.2, seed: "bloom" }), { ...purple, prefix: "flower", form: "mass", flowerM: 0.02, lengthM: 0.15, widthM: 0.075, hang: 0.85 }),
  }, { en: "1:50: a drooping cluster of six flower knots, drawn 17 cm long, under every second shoot end, the 7 mm flowers drawn 40 mm, one solid; 1:100: one hanging mass of 15 by 7.5 cm each; 1:200 and 1:500: below the printable feature.", de: "1:50: ein hängendes Büschel aus sechs Blütenknäueln, 17 cm lang gezeichnet, unter jedem zweiten Triebende, die 7 mm grossen Blüten 40 mm gezeichnet, ein Körper; 1:100: je eine hängende Masse von 15 auf 7,5 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("tufts", { en: "Unfolding leaves like little hands at the shoot ends", de: "Austreibende Blätter wie kleine Hände an den Triebenden" }, "base", 1.5, {
    200: blossom(plant, 200, take(tips(plant, grown[200]), 60, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.08, lengthM: 0.16, widthM: 0.13, hang: 0.3 }),
    500: blossom(plant, 500, take(tips(plant, grown[500]), 20, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.2, lengthM: 0.34, widthM: 0.26, hang: 0.3 }),
  }, { en: "1:50 and 1:100: none, the leaf sprays of the plant itself unfold small and grow; 1:200: one mass of 16 cm per twig end; 1:500: one mass of 34 cm per leaf cluster.", de: "1:50 und 1:100: keine, die Blattfächer der Pflanze selbst entfalten sich klein und wachsen; 1:200: eine Masse von 16 cm je Zweigende; 1:500: eine Masse von 34 cm je Laubbüschel." }, "leaf-sun"),
  part("keys", { en: "Small red-winged double samaras under the leaf layers", de: "Kleine, rot geflügelte Flügelnüsse unter den Laublagen" }, "base", 0.4, {
    50: keyed(50, 120, "keys"),
    100: keyed(100, 70, "keys"),
  }, { en: "Shown from full leaf until the leaves colour. 1:50: 120 bunches of two double samaras at the nodes near the shoot ends, every wing drawn 11 by 4.4 cm (true 20 mm), the pair at a wide angle; 1:100: 70 bunches of wings of 15 cm; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zur Laubfärbung. 1:50: 120 Büschel aus zwei Doppelnüsschen an den Knoten nahe den Triebenden, jeder Flügel 11 auf 4,4 cm gezeichnet (wahr 20 mm), das Paar stumpfwinklig gespreizt; 1:100: 70 Büschel mit Flügeln von 15 cm; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys-held", { en: "Brown samaras that hang on a while", de: "Braune Flügelnüsse, die noch eine Weile hängen" }, "base", 0.4, {
    50: keyed(50, 60, "held"),
    100: keyed(100, 30, "held"),
  }, { en: "Shown from leaf fall into winter, at places of the red ones. 1:50: 60 bunches of the same size; 1:100: 30; 1:200 and 1:500: below the printable feature.", de: "Gezeigt vom Laubfall bis in den Winter, an Stellen der roten. 1:50: 60 Büschel derselben Größe; 1:100: 30; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "A ring of fallen red leaves", de: "Ein Ring aus rotem Falllaub" }, "centre", 3, {
    50: strewn(plant, 50, { ...leafFall, prefix: "litter", radiusM: 2.3, patches: 70, leaves: 14, leafM: 0.06, widthM: 0.055, spreadM: 0.6 }),
    100: strewn(plant, 100, { ...leafFall, prefix: "litter", radiusM: 2.3, patches: 44, leaves: 9, leafM: 0.08, widthM: 0.07, spreadM: 0.6 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 2.7, rings: 7, leafM: 0, carpet: true, thicknessM: 0.008 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 2.8, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 70 strewn handfuls of 14 leaves of 6 cm; 1:100: 44 handfuls of nine, the leaves drawn 8 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 70 verstreute Handvoll von je 14 6 cm grossen Blättern; 1:100: 44 Handvoll von je neun, die Blätter 8 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the level limbs and twig tiers", de: "Schnee auf den waagrechten Ästen und Zweigetagen" }, "centre", 25, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: woodOn(50), depthM: 0.035, minRadiusM: 0.0075 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: woodOn(100), depthM: 0.04, minRadiusM: 0.012 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: woodOn(200), depthM: 0.05, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: woodOn(500), depthM: 0.1, minRadiusM: 0.03 }),
  }, { en: "1:50: a ridge of 3.5 cm on every level stretch of limb and twig from 15 mm, which draws the tiers white; 1:100: from 24 mm; 1:200: on wood from 6 cm; 1:500: on the limbs.", de: "1:50: ein 3,5 cm hoher Grat auf jedem waagrechten Abschnitt von Ast und Zweig ab 15 mm, der die Etagen weiss nachzeichnet; 1:100: ab 24 mm; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen." }),
];

type Looked = ReturnType<typeof look>;
type Kept = { readonly share: number; readonly size: number; readonly material?: string };
const all = (l: Looked) => dress(() => l, l);
const bare = all(look(0));
const weathered = (outer: Kept, inner: Kept, shade: Kept) => dress((k) => (k < 2 ? outer : inner) as Looked, shade as Looked) as never;
const [YOUNG, FRESH, ORANGE, SCARLET, CRIMSON] = ["palmatum-leaf-young", "palmatum-leaf-fresh", "palmatum-leaf-orange", "palmatum-leaf-scarlet", "palmatum-leaf-crimson"] as const;
const [SUN, SHADE, TURN, LIME, GOLD] = ["maple-leaf-sun", "maple-leaf-shade", "palmatum-leaf-turning", "palmatum-leaf-lime", "palmatum-leaf-gold"] as const;

/** 🍁️ The colours of the year, stop by stop; every group of leaf sheets walks them, one behind the other. */
const GREENS = ["palmatum-leaf-light", SUN, "palmatum-leaf-mid", SUN, "palmatum-leaf-light"] as const;
const PATH = [SUN, TURN, GOLD, ORANGE, SCARLET, CRIMSON];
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
    tint("palmatum-leaf-light", { en: "Summer leaves turned to the light", de: "Dem Licht zugewandtes Sommerlaub" }, "#78a64a"),
    tint("palmatum-leaf-mid", { en: "Summer leaves half in the shade", de: "Sommerlaub im Halbschatten" }, "#699844"),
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
  tissues: tissuesOf(plant, "maple-leaf-sun", "maple-leaf-shade"),
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1, 0.8), "keys-held": look([0.5, 0.2], 1, "palmatum-key-ripe"), litter: look([1, 0.05], [1, 0.8], ["palmatum-litter", "palmatum-litter-old"]) }, { en: "Bare: level tiers of fine red-green twigs that fork in pairs, each ending in two tiny red buds.", de: "Kahl: waagrechte Etagen feiner, rotgrüner, paarig gegabelter Zweige, jeder mit zwei winzigen roten Knospen am Ende." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look(1, [0.8, 1]), "keys-held": look([0.2, 0], 1, "palmatum-key-ripe"), litter: look([0.05, 0], 0.8, "palmatum-litter-old") }, { en: "Still bare; the red bud pairs swell.", de: "Noch kahl; die roten Knospenpaare schwellen." }),
    stage(plant, "leaf-out", unfold([YOUNG, YOUNG, FRESH], 0.22, 0.55), { twigs: look(1), buds: look([1, 0]), tufts: look([0, 1, 1], [0.45, 0.8], YOUNG), flowers: look([0, 0.4], 0.7) }, { en: "Little folded hands of light green leaves with reddish margins open at every shoot end.", de: "Kleine, gefaltete Hände hellgrüner, rötlich gerandeter Blätter öffnen sich an jedem Triebende." }),
    stage(plant, "flowering", all(look(1, [0.55, 0.75, 1], [YOUNG, FRESH])), { twigs: look(1), tufts: look([1, 0.6, 0.2, 0, 0], [0.8, 1], [YOUNG, FRESH]), flowers: look([0.4, 0.8, 1, 1, 1, 1, 0.5, 0, 0], [0.7, 1, 1], ["palmatum-flower", "palmatum-flower-late"]) }, { en: "Small purple-red flower clusters droop under the fresh leaves; the tiers close at the end and hide the twigs.", de: "Kleine purpurrote Blütenbüschel hängen unter dem frischen Laub; die Etagen schliessen sich zum Schluss und verdecken die Zweige." }),
    stage(plant, "full-leaf", summer(FRESH, GREENS, SHADE), { twigs: look(1), keys: look([0, 1, 1], 1, "palmatum-key") }, { en: "The authored layered tiers of fresh green leaves; small red-winged samaras hang between them and ripen to brown.", de: "Die gezeichneten, geschichteten Etagen frischgrünen Laubs; kleine, rot geflügelte Flügelnüsse hängen dazwischen und reifen zu Braun." }),
    stage(plant, "autumn-colour", walked(PATH, 1.6, 5.6, { shade: SHADE, lag: 0.7, greens: GREENS }), { twigs: look(1), keys: look([1, 0.8, 0.5], 1, ["palmatum-key", "palmatum-key-ripe"]), litter: look([0, 0.2]) }, { en: "Fiery: the outer leaves turn first, through orange to scarlet and crimson, the inner ones follow in orange.", de: "Feurig: die äusseren Blätter färben zuerst, über Orange zu Scharlach und Karmin, die inneren folgen in Orange." }),
    stage(plant, "leaf-fall", walked(PATH, 5.5, 7, { shade: SHADE, lag: 0.7, fall: true }), { twigs: look(1), buds: look([0, 0, 1], 0.8), keys: look([0.5, 0, 0, 0, 0], 1, "palmatum-key-ripe"), "keys-held": look([0, 1, 0.9, 0.6], 1, "palmatum-key-ripe"), litter: look([0.2, 1]) }, { en: "The red leaves shrivel and fall into a red ring below, the last ones hang at the shoot ends; brown samaras hang a while.", de: "Die roten Blätter schrumpfen und fallen zu einem roten Ring am Boden, die letzten hängen an den Triebenden; braune Flügelnüsse hängen noch eine Weile." }),
  ],
  weather: {
    snow: { tissues: weathered({ share: 1, size: 1, material: "palmatum-snow" }, { share: 1, size: 1, material: "palmatum-snow" }, { share: 1, size: 1 }), parts: ["snow"], notes: { en: "Snow lies on the level tiers and draws them white; leaf clusters, where there are any, carry a white cap.", de: "Schnee liegt auf den waagrechten Etagen und zeichnet sie weiss nach; Laubbüschel, wo vorhanden, tragen eine weisse Haube." } },
    drought: { tissues: weathered({ share: 0.9, size: 0.92, material: "palmatum-leaf-dry" }, { share: 0.95, size: 0.96 }, { share: 1, size: 1 }), parts: [], notes: { en: "Leaf scorch: the tips of the outer, sunlit leaves turn brown and crisp and curl.", de: "Blattbrand: die Spitzen der äusseren, besonnten Blätter werden braun, spröde und rollen sich ein." } },
    frost: { tissues: weathered({ share: 0.8, size: 0.85, material: "palmatum-leaf-frost" }, { share: 0.95, size: 0.95 }, { share: 1, size: 1 }), parts: [], notes: { en: "A late frost shrivels and blackens the soft young leaves of the outer tiers.", de: "Spätfrost lässt das weiche junge Laub der äusseren Etagen schrumpfen und schwarz werden." } },
  },
  swatches: keepSwatches("japanese-maple", swatchesOf(plant, { "palmatum-twig": "twig", "palmatum-shoot": "bud", "palmatum-bud": "red", "palmatum-flower": "red", "palmatum-flower-late": "bronze", "palmatum-leaf-young": "young", "palmatum-leaf-fresh": "young", "palmatum-leaf-light": "young", "palmatum-leaf-mid": "green", "palmatum-leaf-turning": "young", "palmatum-leaf-lime": "young", "palmatum-leaf-gold": "yellow", "palmatum-leaf-orange": "orange", "palmatum-leaf-scarlet": "red", "palmatum-leaf-crimson": "red", "palmatum-leaf-dry": "straw", "palmatum-leaf-frost": "dark", "palmatum-key": "red", "palmatum-key-ripe": "brown", "palmatum-stalk": "bronze", "palmatum-litter": "red", "palmatum-litter-old": "brown", "palmatum-snow": "snow" }) as never),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
