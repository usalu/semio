/** 🌳️ The seasons of the sweetgum (Liquidambar styraciflua): `node sweetgum.ts [out.json]` writes `🗂️catalog/🌳️vegetation/sweetgum/🍂️season/🔣️.json`.
 *
 * Winter habit: a straight leader, regular alternate branching that fills the tiers evenly, rather stout twigs whose two- to four-year stretches carry corky wings, glossy pointed buds, and the spiny brown fruit balls that dangle on long stalks all winter. Flowers come with the leaves (upright yellow-green male spikes, small hanging female heads); the star leaves turn yellow, orange, scarlet and purple limb by limb and fall late.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m05/lib.ts — stalked organs, corky wings, swatches
 * @see ../report-m05.md — sources */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { buds, catkins, census, grow, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./kit/🟦️.ts";
import { held, stalked, swatches, trueWood, winged } from "./m05/lib.ts";
import { framed } from "./r2/lib.ts";
import { faceSites, knobs, rooted } from "./f03/lib.ts";
import { withStyles } from "./f01/lib.ts";
import { strewn } from "./r4/crown.ts";
import { keepSwatches, woodOf } from "./r8/asset.ts";
import { dealtTo } from "./r8/crown.ts";

const frame = framed(trueWood(readPlant("sweetgum")), { material: "sweetgum-bark", tone: 0.4, prefix: "frame" }, { seed: "sweetgum-frame", bowM: 0.3, kinkM: 0.07, everyM: 0.7, stout: 1.15, title: { en: "Straight upper leader and limbs of the asset, replaced by the bowed ones", de: "Gerade obere Stammverlängerung und Äste des Assets, durch die gebogenen ersetzt" } });
const plant = frame.plant;

const habit: Habit = { seed: "sweetgum", spacingM: 0.33, stepM: 0.15, killM: 0.28, inertia: 0.7, light: 0.06, hostRadiusM: 0.4, tipRadiusM: 0.006, maxLengthM: 3, reachM: 1.6, coneDeg: 82, slender: 26, lateralShare: 0.62, tip: "upturned", tipLift: 0.09, tipShare: 0.35, lofts: 340, minLengthM: 0.24 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.56, stepM: 0.22, killM: 0.4, tipRadiusM: 0.01, lofts: 170, minLengthM: 0.3 },
  200: { ...habit, spacingM: 0.8, stepM: 0.3, killM: 0.5, tipRadiusM: 0.02, lofts: 90, minLengthM: 0.4, reachM: 1.8 },
  500: { ...habit, spacingM: 1.1, stepM: 0.4, killM: 0.6, tipRadiusM: 0.05, lofts: 45, minLengthM: 0.55, reachM: 2.2 },
};
const own = woodOf("sweetgum");
const grown = Object.fromEntries(SCALES.map((s) => [s, own[s] ?? rooted(plant, s, grow(plant, s, habits[s], { from: (w) => w.id !== "trunk" && !w.id.startsWith("root") }))])) as unknown as Record<Scale, Twig[]>;
const twigs = grown;

const wood = { material: "sweetgum-bark-young", tone: 0.4 };
const glossy = { material: "sweetgum-bud", tone: 0.35 };
const young = { material: "sweetgum-leaf-young", tone: 0.68 };
const ball = { material: "sweetgum-ball", tone: 0.4 };
const spike = { material: "sweetgum-flower", tone: 0.7 };
const leafFall = { material: "sweetgum-litter", tone: 0.5 };
const white = { material: "sweetgum-snow", tone: 0.96 };

const sides = (s: Scale, everyM: number, lastM: number) => { const sites = nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 60, lastM, from: 0.15, to: 0.95 }); return own[s] === undefined ? held(plant, s, sites, 0.9) : sites; };
const ends50 = (s: Scale) => tips(plant, twigs[s]);
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "sweetgum-balls", sinkM: 0.01, spreadDeg: 65, down: 0.8 });
const ballAt = (s: Scale, count: number) => take(sides(s, 0.16, 0.6), count, "chance", { least: 0.15, seed: "balls" });
const limbs = (s: Scale) => plant.levels[s].wood.filter((w) => !w.id.startsWith("root") && w.id !== "trunk");

const parts = [
  part("frame", { en: "Upper leader and limbs, gently bowed and drawn out to points, in place of the straight ones of the asset", de: "Obere Stammverlängerung und Äste, leicht gebogen und in Spitzen ausgezogen, anstelle der geraden des Assets" }, "base", 0, frame.solids, { en: "Every upper leader piece, limb and side branch of the asset on its own bone and between its own ends, bowed by up to 30 cm and tapered to its end, each seated on the axis it grows out of.", de: "Jedes obere Stück der Stammverlängerung, jeder Ast und Seitenzweig des Assets auf seinem eigenen Knochen und zwischen seinen eigenen Enden, um bis zu 30 cm gebogen und zum Ende verjüngt, jeder auf der Achse sitzend, aus der er wächst." }, "limb-bark"),
  part("twigs", { en: "Alternate branching with corky-winged older twigs", de: "Wechselständige Verzweigung mit korkgeflügelten älteren Zweigen" }, "base", 70, {
    50: winged(twigSolids(plant, [...grown[50]], { ...wood, prefix: "twig" }), 0.0075, 0.016, 0.007),
    100: twigSolids(plant, [...grown[100]], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50: alternate shoots at stated nodes, turned up at the ends, closing the pyramid evenly, the stretches of 15 to 32 mm widened by 7 mm in one plane for the corky wings; 1:100: the same wider apart; 1:200: leaders and one order of side branches at 40 mm; 1:500: the leaders alone at 100 mm.", de: "1:50: wechselständige Triebe an festgelegten Knoten, an den Enden aufgebogen, die die Pyramide gleichmäßig schließen, die Abschnitte von 15 bis 32 mm für die Korkleisten in einer Ebene um 7 mm verbreitert; 1:100: dieselben weiter gestellt; 1:200: Leittriebe und eine Ordnung Seitenäste mit 40 mm; 1:500: nur die Leittriebe mit 100 mm." }, "limb-bark"),
  part("buds", { en: "Glossy pointed buds", de: "Glänzende, spitze Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(ends50(50), 240, "exposure"), { ...glossy, prefix: "bud", lengthM: 0.07, widthM: 0.034 }),
  }, { en: "1:50: the ovoid, pointed end bud of 8 to 12 mm on 240 exposed shoot ends, drawn 70 by 34 mm; 1:100 and coarser: below the printable feature.", de: "1:50: die eiförmig-spitze Endknospe von 8 bis 12 mm an 240 freien Triebenden, gezeichnet 70 auf 34 mm; 1:100 und gröber: unter der druckbaren Grösse." }, "limb-bark"),
  part("flowers", { en: "Upright male flower spikes at the shoot ends", de: "Aufrechte männliche Blütenstände an den Triebenden" }, "base", 1.5, {
    50: catkins(plant, 50, take(ends50(50), 130, "chance", { least: 0.25, seed: "spike" }), { ...spike, prefix: "spike", lengthM: 0.2, widthM: 0.06, count: 1, hang: 0 }),
    100: catkins(plant, 100, take(ends50(100), 50, "chance", { least: 0.35, seed: "spike" }), { ...spike, prefix: "spike", lengthM: 0.24, widthM: 0.08, count: 1, hang: 0 }),
  }, { en: "1:50: an upright spike of yellow-green stamen clusters at 130 outer shoot ends, drawn 20 by 6 cm (true 6 to 7 cm); 1:100: 50 spikes drawn 24 by 8 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: ein aufrechter Stand gelbgrüner Staubblattknäuel an 130 äusseren Triebenden, 20 auf 6 cm gezeichnet (wahr 6 bis 7 cm); 1:100: 50 Stände, 24 auf 8 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("fruit-balls", { en: "Spiny fruit balls dangling on long stalks", de: "Stachelige Fruchtkugeln an langen Stielen" }, "base", 3, {
    50: stalked(plant, 50, ballAt(50, 150), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.075, 0.075, 0.075] }], stalkM: 0.2, hang: 0.95, stalkRadiusM: 0.006 }),
    100: stalked(plant, 100, ballAt(100, 90), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.095, 0.095, 0.095] }], stalkM: 0.22, hang: 0.95 }),
    200: stalked(plant, 200, ballAt(200, 45), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.05, 0.05, 0.05] }], stalkM: 0, hang: 0.95 }),
  }, { en: "The mark of the bare tree, therefore drawn at four times its size. 1:50: 150 balls drawn 15 cm (true 2.5 to 4) on stalks of 20 cm along the outer 60 cm of the twigs, stalk and ball one organ; 1:100: 90 balls drawn 19 cm; 1:200: 45 balls drawn 10 cm, sitting on the twig; 1:500: below the printable feature.", de: "Das Kennzeichen des kahlen Baums, darum viermal so groß gezeichnet. 1:50: 150 Kugeln, 15 cm gezeichnet (wahr 2,5 bis 4), an 20 cm langen Stielen entlang der äusseren 60 cm der Zweige, Stiel und Kugel ein Organ; 1:100: 90 Kugeln, 19 cm gezeichnet; 1:200: 45 Kugeln, 10 cm gezeichnet, am Zweig sitzend; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("balls-face", { en: "Fruit balls hanging out of the leaf clusters", de: "Fruchtkugeln, die aus den Laubbüscheln hängen" }, "base", 3, {
    200: knobs(plant, 200, face(200, 60), { ...ball, prefix: "faceball", radiusM: 0.045, outM: 0.03, dropM: 0.03 }),
  }, { en: "Shown from full leaf until the leaves begin to fall, while the leaf clusters hide the balls on the twigs. 1:50 and 1:100: none, the balls on the twigs show between the leaves; 1:200: 60 balls drawn 9 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zum Beginn des Laubfalls, solange die Laubbüschel die Kugeln an den Zweigen verdecken. 1:50 und 1:100: keine, die Kugeln an den Zweigen sind zwischen den Blättern zu sehen; 1:200: 60 Kugeln, 9 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("litter", { en: "Fallen star leaves under the crown", de: "Abgefallene Sternblätter unter der Krone" }, "centre", 18, {
    50: strewn(plant, 50, { ...leafFall, prefix: "litter", radiusM: 5.2, patches: 85, leaves: 9, leafM: 0.16, widthM: 0.14, spreadM: 0.6 }),
    100: strewn(plant, 100, { ...leafFall, prefix: "litter", radiusM: 5.2, patches: 50, leaves: 8, leafM: 0.24, widthM: 0.2, spreadM: 0.8 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 3.8, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 3.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 85 handfuls of nine leaves strewn without rows; 1:100: 50 handfuls; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 85 Handvoll aus neun Blättern, ohne Reihen gestreut; 1:100: 50 Handvoll; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and twigs", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 120, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbs(50), ...grown[50].slice(0, 110)], depthM: 0.05, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbs(100), ...grown[100].slice(0, 60)], depthM: 0.06, minRadiusM: 0.015 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...limbs(200), ...grown[200].slice(0, 30)], depthM: 0.08, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbs(500), depthM: 0.1, minRadiusM: 0.05 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and of the 110 longest twigs that rises less than 50 degrees; 1:100: on limbs and the 60 longest twigs; 1:200: on limbs and 30 twigs; 1:500: on the limbs.", de: "1:50: ein Grat von 5 cm auf jedem Abschnitt der Äste und der 110 längsten Zweige, der flacher als 50 Grad steigt; 1:100: auf Ästen und den 60 längsten Zweigen; 1:200: auf Ästen und 30 Zweigen; 1:500: auf den Ästen." }),
];

const HUES = ["purple", "scarlet", "orange", "shade"] as const;
type L = Parameters<typeof look>;
const leafy = (lobes: readonly [L, L, L, L], cores: readonly [L, L, L, L]) => Object.fromEntries(HUES.flatMap((hue, i) => [[`leaves-${hue}`, look(...lobes[i]!)], [`cores-${hue}`, look(...cores[i]!)]]).concat([["straight-limbs", look(0)]]));
const same = (l: L): [L, L, L, L] => [l, l, l, l];
const none = leafy(same([0]), same([0]));
const [SUN, SHADE, FRESH] = ["sweetgum-leaf-sun", "sweetgum-leaf-shade", "sweetgum-leaf-fresh"] as const;
const SOON = [1, 0, 0, 0, 0, 0, 0, 0, 0];
const [LIME, YELLOW, ORANGE, SCARLET, PURPLE] = ["sweetgum-leaf-lime", "sweetgum-leaf-yellow", "sweetgum-leaf-orange", "sweetgum-leaf-scarlet", "sweetgum-leaf-purple"] as const;
/** 🍁️ The outer lobes of a limb run a step ahead of its cluster bodies; every limb group stops at its own colour of the sequence green, yellow-green, yellow, orange, scarlet, wine purple. */
const TURNED_LOBES: [L, L, L, L] = [[1, 1, [SUN, ORANGE, SCARLET, PURPLE, PURPLE]], [1, 1, [SUN, YELLOW, ORANGE, SCARLET, SCARLET]], [1, 1, [SUN, LIME, YELLOW, ORANGE, ORANGE]], [1, 1, [SHADE, LIME, YELLOW, YELLOW, YELLOW]]];
const TURNED_CORES: [L, L, L, L] = [[1, 1, [SUN, YELLOW, SCARLET, PURPLE, PURPLE]], [1, 1, [SUN, LIME, ORANGE, SCARLET, SCARLET]], [1, 1, [SUN, LIME, YELLOW, ORANGE, ORANGE]], [1, 1, [SHADE, LIME, LIME, YELLOW]]];
const FALLING = [[PURPLE, "sweetgum-leaf-late"], [SCARLET, "sweetgum-leaf-late"], [ORANGE, "sweetgum-leaf-late"], [YELLOW, ORANGE, "sweetgum-leaf-late"]] as const;
const season: Season = {
  asset: "sweetgum",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Twigs grown with the season kit from the limbs of the asset into its leaf clusters; buds, flower spikes, leaves, fruit balls, litter and snow handcrafted on them after descriptions of Liquidambar styraciflua through the year (sources in the ticket report).", de: "Zweige mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubbüschel gewachsen; Knospen, Blütenstände, Blätter, Fruchtkugeln, Falllaub und Schnee daran von Hand gebaut, nach Beschreibungen von Liquidambar styraciflua durchs Jahr (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale with rain", de: "Sturm mit Regen" } },
  summary: { en: "A sweetgum (Liquidambar styraciflua) as planted along avenues: a strong straight leader to the top and twelve limbs set in a spiral, long and spreading below, short and ascending above, so the crown forms a tall pyramid with a rounded tip.", de: "Ein Amberbaum (Liquidambar styraciflua), wie er an Alleen gepflanzt wird: eine kräftige gerade Stammverlängerung bis zum Wipfel und zwölf spiralig gestellte Äste, unten lang und ausladend, oben kurz und aufsteigend, sodass die Krone eine hohe Pyramide mit gerundeter Spitze bildet." },
  materials: [
    tint("sweetgum-bud", { en: "Glossy orange-brown bud scales", de: "Glänzend orangebraune Knospenschuppen" }, "#8a5a34"),
    tint("sweetgum-bud-green", { en: "Swelling green-brown buds", de: "Schwellende, grünbraune Knospen" }, "#7f8444"),
    tint("sweetgum-flower", { en: "Yellow-green stamen clusters", de: "Gelbgrüne Staubblattknäuel" }, "#b5b85c"),
    tint("sweetgum-flower-spent", { en: "Spent brown flower spikes", de: "Verblühte, braune Blütenstände" }, "#8c7446"),
    tint("sweetgum-leaf-young", { en: "Bright green unfolding leaves", de: "Hellgrün austreibende Blätter" }, "#9dbb58"),
    tint("sweetgum-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrüne junge Blätter" }, "#77a246"),
    tint("sweetgum-leaf-purple", { en: "Deep purple autumn leaves", de: "Tiefpurpurnes Herbstlaub" }, "#8c3046"),
    tint("sweetgum-leaf-scarlet", { en: "Scarlet autumn leaves", de: "Scharlachrotes Herbstlaub" }, "#b5432e"),
    tint("sweetgum-leaf-orange", { en: "Orange autumn leaves", de: "Orangefarbenes Herbstlaub" }, "#cf8431"),
    tint("sweetgum-leaf-lime", { en: "Leaves turning, yellow-green", de: "Umfärbendes Laub, gelbgrün" }, "#a7b846"),
    tint("sweetgum-leaf-yellow", { en: "Yellow autumn leaves", de: "Gelbes Herbstlaub" }, "#d0b043"),
    tint("sweetgum-leaf-late", { en: "Red-brown last leaves", de: "Rotbraunes letztes Laub" }, "#8b4e35"),
    tint("sweetgum-leaf-dry", { en: "Scorched leaves in drought", de: "Bei Trockenheit versengtes Laub" }, "#96894a"),
    tint("sweetgum-leaf-frost", { en: "Young leaves browned by late frost", de: "Vom Spätfrost gebräunte junge Blätter" }, "#5c4a32"),
    tint("sweetgum-ball-green", { en: "Green spiny fruit balls", de: "Grüne, stachelige Fruchtkugeln" }, "#7d9a4c"),
    tint("sweetgum-ball", { en: "Dark brown woody fruit balls", de: "Dunkelbraune, holzige Fruchtkugeln" }, "#6b4f38"),
    tint("sweetgum-litter", { en: "Fallen leaves, red to brown", de: "Falllaub, rot bis braun" }, "#93543a"),
    tint("sweetgum-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "sweetgum-bark": "#77716a", "sweetgum-bark-young": "#7f786f", "sweetgum-leaf-sun": "#42703a", "sweetgum-leaf-shade": "#345a31", "sweetgum-wood": "#cdb08c" },
  tissues: [
    ...withStyles(plant, [
      ...dealtTo(plant, SUN, { en: "Star leaves in the sun", de: "Sternblätter in der Sonne" }, ["leaves-purple", "cores-purple", "leaves-scarlet", "cores-scarlet", "leaves-orange", "cores-orange"], { regions: ["leaf-sun"] }),
      ...dealtTo(plant, SHADE, { en: "Star leaves in the shade", de: "Sternblätter im Schatten" }, ["leaves-shade", "cores-shade"], { regions: ["leaf-shade"] }),
    ], ["leaves-purple", "cores-purple", "leaves-scarlet", "cores-scarlet", "leaves-orange", "cores-orange", "leaves-shade", "cores-shade"]),
    frame.tissue,
  ],
  parts,
  stages: [
    stage(plant, "dormant", none, { frame: look(1), twigs: look(1), buds: look(1), "fruit-balls": look([1, 0.7], 1, "sweetgum-ball"), litter: look([1, 0.1], 1, "sweetgum-litter") }, { en: "Bare pyramid of regular twigs, the older ones corky-winged; the brown fruit balls dangle on their stalks and drop one by one.", de: "Kahle Pyramide regelmässiger Zweige, die älteren mit Korkleisten; die braunen Fruchtkugeln baumeln an ihren Stielen und fallen nach und nach." }),
    stage(plant, "bud-swell", none, { frame: look(1), twigs: look(1), buds: look(1, [1, 1.4], ["sweetgum-bud", "sweetgum-bud-green"]), "fruit-balls": look([0.7, 0.6, 0.4, 0], 1, "sweetgum-ball"), litter: look([0.1, 0], 1, "sweetgum-litter") }, { en: "The glossy buds swell and turn green; the last old fruit balls fall.", de: "Die glänzenden Knospen schwellen und werden grün; die letzten alten Fruchtkugeln fallen." }),
    stage(plant, "leaf-out", leafy(same([[0, 0.6, 1, 1], [0.22, 0.3, 0.42, 0.6], ["sweetgum-leaf-young", FRESH]]), same([[0, 0.35, 0.85, 1], [0.22, 0.3, 0.42, 0.6], ["sweetgum-leaf-young", FRESH]])), { frame: look(1), twigs: look(1), buds: look([1, 0], 1.4, "sweetgum-bud-green"), flowers: look([0, 1, 1], [0.4, 1, 1], ["sweetgum-flower", "sweetgum-flower-spent"]), "fruit-balls": look([0, 1], 0.45, "sweetgum-ball-green") }, { en: "Small bright green stars unfold at the shoot ends with the upright male spikes; the female heads hang small and green; the leaf clusters close only at the end.", de: "Kleine, hellgrüne Sterne entfalten sich an den Triebenden zusammen mit den aufrechten männlichen Ständen; die weiblichen Köpfchen hängen klein und grün; die Laubbüschel schliessen sich erst zum Schluss." }),
    stage(plant, "full-leaf", leafy([[1, [0.6, 1, 1], [FRESH, SUN]], [1, [0.6, 1, 1], [FRESH, SUN]], [1, [0.6, 1, 1], [FRESH, SUN]], [1, [0.6, 1, 1], [FRESH, SHADE]]], [[1, [0.6, 1, 1], [FRESH, SUN]], [1, [0.6, 1, 1], [FRESH, SUN]], [1, [0.6, 1, 1], [FRESH, SUN]], [1, [0.6, 1, 1], [FRESH, SHADE]]]), { frame: look(1), twigs: look(1), flowers: look(SOON, 1, "sweetgum-flower-spent"), "fruit-balls": look(1, [0.45, 0.8, 1], "sweetgum-ball-green"), "balls-face": look([0, 1, 1], 1, "sweetgum-ball-green") }, { en: "The drawn summer crown of glossy dark green stars hides side shoots and the balls on the twigs; green fruit balls hang out of the leaf clusters.", de: "Die gezeichnete Sommerkrone aus glänzend dunkelgrünen Sternen verdeckt Seitentriebe und die Kugeln an den Zweigen; grüne Fruchtkugeln hängen aus den Laubbüscheln." }),
    stage(plant, "autumn-colour", leafy(TURNED_LOBES, TURNED_CORES), { frame: look(1), twigs: look(1), "balls-face": look([1, 1, 1, 0.5, 0], 1, ["sweetgum-ball-green", "sweetgum-ball"]), "fruit-balls": look(1, 1, ["sweetgum-ball-green", "sweetgum-ball"]), litter: look([0, 0.15], 1, "sweetgum-litter") }, { en: "Limb by limb purple, scarlet and orange outside, yellow inside; the fruit balls turn brown.", de: "Ast für Ast purpurn, scharlachrot und orange aussen, gelb innen; die Fruchtkugeln werden braun." }),
    stage(plant, "leaf-fall", leafy(FALLING.map((m): L => [[1, 1, 0.9, 0.75, 0.55, 0.35, 0.15, 0, 0], [1, 0.95, 0.9, 0.86], m]) as unknown as [L, L, L, L], FALLING.map((m): L => [[1, 0.95, 0.85, 0.65, 0.45, 0.25, 0.1, 0, 0], [1, 0.95, 0.9, 0.86], m]) as unknown as [L, L, L, L]), { frame: look(1), twigs: look(1), buds: look([0, 1]), "fruit-balls": look(1, 1, "sweetgum-ball"), litter: look([0.15, 1], 1, "sweetgum-litter") }, { en: "Late and slow: red-brown leaves fall, the outer ones first; the brown fruit balls and the twigs show.", de: "Spät und langsam: Rotbraune Blätter fallen, die äusseren zuerst; die braunen Fruchtkugeln und die Zweige werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { "leaves-purple": { share: 1, size: 1, material: "sweetgum-snow" }, "cores-purple": { share: 1, size: 1, material: "sweetgum-snow" }, "leaves-scarlet": { share: 1, size: 1, material: "sweetgum-snow" }, "cores-scarlet": { share: 1, size: 1, material: "sweetgum-snow" }, "leaves-orange": { share: 1, size: 1, material: "sweetgum-snow" }, "cores-orange": { share: 1, size: 1, material: "sweetgum-snow" }, "leaves-shade": { share: 1, size: 1 }, "cores-shade": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and twigs; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: { "leaves-purple": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-purple": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "leaves-scarlet": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-scarlet": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "leaves-orange": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-orange": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "leaves-shade": { share: 0.6, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-shade": { share: 0.6, size: 0.93, material: "sweetgum-leaf-dry" } }, parts: [], notes: { en: "A tree of moist ground: in drought the leaves scorch and the inner ones drop early.", de: "Ein Baum feuchter Böden: Bei Trockenheit versengt das Laub, die inneren Blätter fallen früh." } },
    frost: { tissues: { "leaves-purple": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "cores-purple": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "leaves-scarlet": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "cores-scarlet": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "leaves-orange": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "cores-orange": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "leaves-shade": { share: 0.85, size: 0.9, material: "sweetgum-leaf-frost" }, "cores-shade": { share: 0.85, size: 0.9, material: "sweetgum-leaf-frost" } }, parts: [], notes: { en: "A late frost browns the young leaves at the shoot ends.", de: "Spätfrost bräunt die jungen Blätter an den Triebenden." } },
  },
  swatches: keepSwatches("sweetgum", swatches({ "sweetgum-bark": "grey", "sweetgum-bark-young": "grey", "sweetgum-leaf-sun": "green", "sweetgum-leaf-shade": "deep", "sweetgum-wood": "cream", "sweetgum-bud": "brown", "sweetgum-bud-green": "fresh", "sweetgum-flower": "yellow", "sweetgum-flower-spent": "brown", "sweetgum-leaf-young": "fresh", "sweetgum-leaf-fresh": "fresh", "sweetgum-leaf-purple": "purple", "sweetgum-leaf-scarlet": "red", "sweetgum-leaf-orange": "orange", "sweetgum-leaf-lime": "fresh", "sweetgum-leaf-yellow": "yellow", "sweetgum-leaf-late": "brown", "sweetgum-leaf-dry": "straw", "sweetgum-leaf-frost": "dark", "sweetgum-ball-green": "fresh", "sweetgum-ball": "dark", "sweetgum-litter": "brown", "sweetgum-snow": "snow" })),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
