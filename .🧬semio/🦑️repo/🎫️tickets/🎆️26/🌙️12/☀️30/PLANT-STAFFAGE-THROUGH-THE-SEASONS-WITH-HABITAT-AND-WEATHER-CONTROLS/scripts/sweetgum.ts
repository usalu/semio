/** 🌳️ The seasons of the sweetgum (Liquidambar styraciflua): `node sweetgum.ts [out.json]` writes `🗂️catalog/🌳️vegetation/sweetgum/🍂️season/🔣️.json`.
 *
 * Winter habit: a straight leader, regular alternate branching that fills the tiers evenly, rather stout twigs whose two- to four-year stretches carry corky wings, glossy pointed buds, and the spiny brown fruit balls that dangle on long stalks all winter. Flowers come with the leaves (upright yellow-green male spikes, small hanging female heads); the star leaves turn yellow, orange, scarlet and purple limb by limb and fall late.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m05/lib.ts — stalked organs, corky wings, swatches
 * @see ../report-m05.md — sources */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, catkins, census, ends, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./kit/🟦️.ts";
import { held, stalked, swatches, trueWood, winged } from "./m05/lib.ts";
import { carriers, faceSites, fallen, knobs, rooted, tufts } from "./f03/lib.ts";

const plant = trueWood(readPlant("sweetgum"));

const habit: Habit = { seed: "sweetgum", spacingM: 0.33, stepM: 0.15, killM: 0.28, inertia: 0.7, light: 0.06, hostRadiusM: 0.4, tipRadiusM: 0.006, maxLengthM: 3, reachM: 1.6, coneDeg: 82, slender: 26, lateralShare: 0.62, tip: "upturned", tipLift: 0.09, tipShare: 0.35, lofts: 340, minLengthM: 0.24 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.56, stepM: 0.22, killM: 0.4, tipRadiusM: 0.01, lofts: 170, minLengthM: 0.3 },
  200: { ...habit, spacingM: 0.8, stepM: 0.3, killM: 0.5, tipRadiusM: 0.02, lofts: 90, minLengthM: 0.4, reachM: 1.8 },
  500: { ...habit, spacingM: 1.1, stepM: 0.4, killM: 0.6, tipRadiusM: 0.05, lofts: 45, minLengthM: 0.55, reachM: 2.2 },
};
const grown = Object.fromEntries(SCALES.map((s) => [s, rooted(plant, s, grow(plant, s, habits[s], { from: (w) => w.id !== "trunk" && !w.id.startsWith("root") }))])) as unknown as Record<Scale, Twig[]>;
const spurs = { 50: ends(plant, 50, grown[50], { seed: "sweetgum", phyllotaxis: "alternate", nodes: 3, everyM: 0.14, angleDeg: 48, lengthM: 0.2, radiusM: 0.0055, lift: 0.25, keep: 0.35, minLengthM: 0.5 }), 100: [], 200: [], 500: [] } as Record<Scale, Twig[]>;
const carried = Object.fromEntries(SCALES.map((s) => [s, s > 100 ? [] : carriers(plant, s, grown[s], { seed: "sweetgum", share: 0.3, tipRadiusM: habits[s].tipRadiusM, of: (m) => m.id.endsWith("-core") })])) as unknown as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...spurs[s]]])) as unknown as Record<Scale, Twig[]>;
if (process.env.COUNT) console.log(SCALES.map((s) => `${s}: ${grown[s].length}+${spurs[s].length}`).join(" "));

const wood = { material: "sweetgum-bark-young", tone: 0.4 };
const glossy = { material: "sweetgum-bud", tone: 0.35 };
const young = { material: "sweetgum-leaf-young", tone: 0.68 };
const ball = { material: "sweetgum-ball", tone: 0.4 };
const spike = { material: "sweetgum-flower", tone: 0.7 };
const leafFall = { material: "sweetgum-litter", tone: 0.5 };
const white = { material: "sweetgum-snow", tone: 0.96 };

const star = outline({ kind: "palmate", lengthM: 0.13, widthM: 0.15, lobes: 5, depth: 0.58 });
const starCoarse = outline({ kind: "palmate", lengthM: 0.22, widthM: 0.25, lobes: 5, depth: 0.5 });
const sides = (s: Scale, everyM: number, lastM: number) => held(plant, s, nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 60, lastM, from: 0.15, to: 0.95 }), 0.9);
const ends50 = (s: Scale) => tips(plant, twigs[s]);
const sunny = (m: { readonly material: string }): boolean => m.material === "sweetgum-leaf-sun";
const face = (s: Scale, count: number) => faceSites(plant, s, count, { seed: "sweetgum-balls", sinkM: 0.01, spreadDeg: 65, down: 0.8 });
const ballAt = (s: Scale, count: number) => take(sides(s, 0.16, 0.6), count, "chance", { least: 0.15, seed: "balls" });
const limbs = (s: Scale) => plant.levels[s].wood.filter((w) => !w.id.startsWith("root") && w.id !== "trunk");

const parts = [
  part("twigs", { en: "Alternate branching with corky-winged older twigs", de: "Wechselständige Verzweigung mit korkgeflügelten älteren Zweigen" }, "base", 70, {
    50: winged(twigSolids(plant, [...grown[50], ...carried[50]], { ...wood, prefix: "twig" }), 0.0075, 0.016, 0.007),
    100: twigSolids(plant, [...grown[100], ...carried[100]], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50: the branching of every leaf cluster down to shoots of 12 mm, the stretches of 15 to 32 mm widened by 7 mm in one plane for the corky wings; 1:100: the same limbs to 20 mm shoots, wings below the feature; 1:200: leaders and one order of side branches at 40 mm; 1:500: the leaders alone at 100 mm, which close the pyramid.", de: "1:50: die Verzweigung jedes Laubbüschels bis zu Trieben von 12 mm, die Abschnitte von 15 bis 32 mm für die Korkleisten in einer Ebene um 7 mm verbreitert; 1:100: dieselben Äste bis zu Trieben von 20 mm, Leisten unter der druckbaren Grösse; 1:200: Leittriebe und eine Ordnung Seitenäste mit 40 mm; 1:500: nur die Leittriebe mit 100 mm, die die Pyramide schliessen." }, "limb-bark"),
  part("spurs", { en: "Short side shoots near the branch ends", de: "Kurze Seitentriebe nahe den Zweigenden" }, "base", 4, {
    50: twigSolids(plant, spurs[50], { ...wood, prefix: "spur" }),
  }, { en: "1:50: up to three alternate side shoots of 17 cm and 11 mm behind every branch end; 1:100 and coarser: below the printable feature, the branching of the twigs carries the habit.", de: "1:50: bis zu drei wechselständige Seitentriebe von 17 cm und 11 mm hinter jedem Zweigende; 1:100 und gröber: unter der druckbaren Grösse, die Verzweigung der Zweige trägt den Habitus." }, "limb-bark"),
  part("buds", { en: "Glossy pointed buds", de: "Glänzende, spitze Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(ends50(50), 120, "exposure"), { ...glossy, prefix: "bud", lengthM: 0.017, widthM: 0.0103 }),
  }, { en: "1:50: the ovoid, pointed end bud of 8 to 12 mm on 120 exposed shoot ends, drawn 17 by 10 mm; 1:100 and coarser: below the printable feature.", de: "1:50: die eiförmig-spitze Endknospe von 8 bis 12 mm an 120 freien Triebenden, gezeichnet 17 auf 10 mm; 1:100 und gröber: unter der druckbaren Grösse." }, "limb-bark"),
  part("flowers", { en: "Upright male flower spikes at the shoot ends", de: "Aufrechte männliche Blütenstände an den Triebenden" }, "base", 1.5, {
    50: catkins(plant, 50, take(ends50(50), 130, "chance", { least: 0.25, seed: "spike" }), { ...spike, prefix: "spike", lengthM: 0.085, widthM: 0.026, count: 1, hang: 0 }),
    100: catkins(plant, 100, take(ends50(100), 50, "chance", { least: 0.35, seed: "spike" }), { ...spike, prefix: "spike", lengthM: 0.08, widthM: 0.022, count: 1, hang: 0 }),
  }, { en: "1:50: an upright spike of yellow-green stamen clusters at 130 outer shoot ends, drawn 8.5 by 2.6 cm (true 6 to 7 cm); 1:100: 50 spikes drawn 8 by 2.2 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: ein aufrechter Stand gelbgrüner Staubblattknäuel an 130 äusseren Triebenden, 8,5 auf 2,6 cm gezeichnet (wahr 6 bis 7 cm); 1:100: 50 Stände, 8 auf 2,2 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("leaf-tufts", { en: "Star-shaped leaves at the shoot ends", de: "Sternförmige Blätter an den Triebenden" }, "base", 22, {
    50: tufts(plant, 50, take(ends50(50), 360, "chance", { least: 0.05, seed: "tuft" }), { ...young, prefix: "tuft", blade: star, count: 5, pitchM: 0.035, spreadDeg: 60, droop: 0.15 }),
    100: leaves(plant, 100, take(ends50(100), 170, "exposure"), { ...young, prefix: "tuft", blade: starCoarse, count: 3, spreadDeg: 60, droop: 0.15 }),
  }, { en: "1:50: five five-pointed leaves of 13 cm on a spiral down the end of 360 shoots, as sheets with the true outline, one solid a shoot; 1:100: 170 tufts, the blades drawn 22 cm; 1:200 and 1:500: the leaf masses of the plant alone.", de: "1:50: fünf fünfzackige Blätter von 13 cm, spiralig am Ende von 360 Trieben, als Blätter mit wahrem Umriss, ein Körper je Trieb; 1:100: 170 Büschel, die Spreiten 22 cm gezeichnet; 1:200 und 1:500: allein die Laubmassen der Pflanze." }, "leaf-sun"),
  part("fruit-balls", { en: "Spiny fruit balls dangling on long stalks", de: "Stachelige Fruchtkugeln an langen Stielen" }, "base", 3, {
    50: stalked(plant, 50, ballAt(50, 150), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.036, 0.036, 0.036] }], stalkM: 0.11, hang: 0.95, stalkRadiusM: 0.0025 }),
    100: stalked(plant, 100, ballAt(100, 90), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.04, 0.04, 0.04] }], stalkM: 0.11, hang: 0.95 }),
    200: stalked(plant, 200, ballAt(200, 45), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.05, 0.05, 0.05] }], stalkM: 0, hang: 0.95 }),
  }, { en: "The mark of the bare tree, therefore drawn at twice its size. 1:50: 150 balls drawn 7 cm (true 2.5 to 4) on stalks of 11 cm along the outer 60 cm of the twigs, stalk and ball one organ; 1:100: 90 balls drawn 8 cm; 1:200: 45 balls drawn 10 cm, sitting on the twig; 1:500: below the printable feature.", de: "Das Kennzeichen des kahlen Baums, darum doppelt so gross gezeichnet. 1:50: 150 Kugeln, 7 cm gezeichnet (wahr 2,5 bis 4), an 11 cm langen Stielen entlang der äusseren 60 cm der Zweige, Stiel und Kugel ein Organ; 1:100: 90 Kugeln, 8 cm gezeichnet; 1:200: 45 Kugeln, 10 cm gezeichnet, am Zweig sitzend; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("balls-face", { en: "Fruit balls hanging out of the leaf clusters", de: "Fruchtkugeln, die aus den Laubbüscheln hängen" }, "base", 3, {
    50: knobs(plant, 50, face(50, 110), { ...ball, prefix: "faceball", radiusM: 0.026, outM: 0.025, dropM: 0.03 }),
    100: knobs(plant, 100, face(100, 90), { ...ball, prefix: "faceball", radiusM: 0.03, outM: 0.03, dropM: 0.03 }),
    200: knobs(plant, 200, face(200, 60), { ...ball, prefix: "faceball", radiusM: 0.045, outM: 0.03, dropM: 0.03 }),
  }, { en: "Shown from full leaf until the leaves begin to fall, while the leaf clusters hide the balls on the twigs. 1:50: 110 balls drawn 5 cm on short stalks on the underside and outer face of the clusters; 1:100: 90 balls drawn 6 cm; 1:200: 60 balls drawn 9 cm; 1:500: below the printable feature.", de: "Gezeigt vom vollen Laub bis zum Beginn des Laubfalls, solange die Laubbüschel die Kugeln an den Zweigen verdecken. 1:50: 110 Kugeln, 5 cm gezeichnet, an kurzen Stielen an der Unter- und Aussenseite der Büschel; 1:100: 90 Kugeln, 6 cm gezeichnet; 1:200: 60 Kugeln, 9 cm gezeichnet; 1:500: unter der druckbaren Grösse." }, "limb-bark"),
  part("litter", { en: "Fallen star leaves under the crown", de: "Abgefallene Sternblätter unter der Krone" }, "centre", 18, {
    50: fallen(plant, 50, { ...leafFall, prefix: "litter", radiusM: 5.2, rings: 36, leafM: 0.13, widthM: 0.12, density: 0.55 }),
    100: fallen(plant, 100, { ...leafFall, prefix: "litter", radiusM: 5.2, rings: 30, leafM: 0.2, widthM: 0.18, density: 0.5 }),
    200: litter(plant, 200, { ...leafFall, prefix: "litter", radiusM: 3.8, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...leafFall, prefix: "litter", radiusM: 3.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: some 34 rings of leaves of 13 cm; 1:100: 30 rings, leaves drawn 20 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: rund 34 Ringe aus Blättern von 13 cm; 1:100: 30 Ringe, die Blätter 20 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and twigs", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 120, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...limbs(50), ...grown[50].slice(0, 110)], depthM: 0.05, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...limbs(100), ...grown[100].slice(0, 60)], depthM: 0.06, minRadiusM: 0.015 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...limbs(200), ...grown[200].slice(0, 30)], depthM: 0.08, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: limbs(500), depthM: 0.1, minRadiusM: 0.05 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and of the 110 longest twigs that rises less than 50 degrees; 1:100: on limbs and the 60 longest twigs; 1:200: on limbs and 30 twigs; 1:500: on the limbs.", de: "1:50: ein Grat von 5 cm auf jedem Abschnitt der Äste und der 110 längsten Zweige, der flacher als 50 Grad steigt; 1:100: auf Ästen und den 60 längsten Zweigen; 1:200: auf Ästen und 30 Zweigen; 1:500: auf den Ästen." }),
];

const GROUPS: Record<string, readonly number[]> = { purple: [1, 4, 7, 10], scarlet: [2, 5, 8, 11], orange: [3, 6, 9, 12] };
const every = (ls: readonly number[], make: (l: number, k: number) => string): string[] => ls.flatMap((l) => [1, 2, 3, 4].map((k) => make(l, k)));
const LEADER = ["cl-leader-1", "cl-leader-2", "cl-leader-top"];
const lobesOf = (ls: readonly number[], extra: readonly string[] = []) => [...every(ls, (l, k) => `cl-${l}-${k}-l`), ...extra.map((id) => `${id}-l`)];
const coresOf = (ls: readonly number[], extra: readonly string[] = []) => [...every(ls, (l, k) => `cl-${l}-${k}-core`), ...every(ls, (l, k) => `cl-${l}-${k}$`), ...ls.map((l) => `m-limb-${l}-`), ...extra.flatMap((id) => [`${id}-core`, `${id}$`])];
const marksOf = (ls: readonly number[], extra: readonly string[] = []) => [...ls.flatMap((l) => (l <= 9 ? [`cl-${l}-3`, `cl-${l}-4`] : [`cl-${l}-2`, `cl-${l}-3`])), ...extra];
const ALL = Array.from({ length: 12 }, (_, i) => i + 1);
const INNER = [1, 2, 3, 4, 5].map((n) => `cl-core-${n}`);
const shadeMarks = ALL.flatMap((l) => (l <= 9 ? [`cl-${l}-1`, `cl-${l}-2`] : [`cl-${l}-1`]));
const HUES = ["purple", "scarlet", "orange", "shade"] as const;
type L = Parameters<typeof look>;
const leafy = (lobes: readonly [L, L, L, L], cores: readonly [L, L, L, L]) => Object.fromEntries(HUES.flatMap((hue, i) => [[`leaves-${hue}`, look(...lobes[i]!)], [`cores-${hue}`, look(...cores[i]!)]]));
const same = (l: L): [L, L, L, L] => [l, l, l, l];
const none = leafy(same([0]), same([0]));
const [SUN, SHADE, FRESH] = ["sweetgum-leaf-sun", "sweetgum-leaf-shade", "sweetgum-leaf-fresh"] as const;
const SOON = [1, 0, 0, 0, 0, 0, 0, 0, 0];
const [LIME, YELLOW, ORANGE, SCARLET, PURPLE] = ["sweetgum-leaf-lime", "sweetgum-leaf-yellow", "sweetgum-leaf-orange", "sweetgum-leaf-scarlet", "sweetgum-leaf-purple"] as const;
/** 🍁️ The outer lobes of a limb run a step ahead of its cluster bodies; every limb group stops at its own colour of the sequence green, yellow-green, yellow, orange, scarlet, wine purple. */
const TURNED_LOBES: [L, L, L, L] = [[1, 1, [SUN, YELLOW, ORANGE, SCARLET, PURPLE, PURPLE]], [1, 1, [SUN, LIME, YELLOW, ORANGE, SCARLET]], [1, 1, [SUN, LIME, YELLOW, ORANGE, ORANGE]], [1, 1, [SHADE, LIME, YELLOW, YELLOW]]];
const TURNED_CORES: [L, L, L, L] = [[1, 1, [SUN, LIME, YELLOW, ORANGE, SCARLET, PURPLE]], [1, 1, [SUN, SUN, LIME, YELLOW, ORANGE, SCARLET]], [1, 1, [SUN, SUN, LIME, YELLOW, ORANGE]], [1, 1, [SHADE, SHADE, LIME, YELLOW]]];
const FALLING = [[PURPLE, "sweetgum-leaf-late"], [SCARLET, "sweetgum-leaf-late"], [ORANGE, "sweetgum-leaf-late"], [YELLOW, ORANGE, "sweetgum-leaf-late"]] as const;
const sunTissues = (hue: "purple" | "scarlet" | "orange", en: string, de: string, extra: readonly string[] = []) => [
  { id: `leaves-${hue}`, title: { en: `Outer sun leaves of the limbs that turn ${en}`, de: `Äusseres Sonnenlaub der Äste, die ${de} färben` }, materials: [SUN], ids: lobesOf(GROUPS[hue]!, extra), pivot: "centre" as const },
  { id: `cores-${hue}`, title: { en: `Body of the sun leaf clusters of the limbs that turn ${en}`, de: `Kern der Sonnenlaubbüschel der Äste, die ${de} färben` }, materials: [SUN], ids: [...coresOf(GROUPS[hue]!, hue === "purple" ? [...extra, "m-top"] : extra), ...(hue === "purple" ? ["m-top-"] : [])], ...(hue === "purple" ? { regions: ["leaf-sun"] } : {}), strokes: [...marksOf(GROUPS[hue]!, extra), ...(hue === "orange" ? ["crown$"] : [])], pivot: "centre" as const },
];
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
    ...sunTissues("purple", "purple", "purpurn", LEADER),
    ...sunTissues("scarlet", "scarlet", "scharlachrot"),
    ...sunTissues("orange", "orange", "orange"),
    { id: "leaves-shade", title: { en: "Outer shade leaves of the inner crown, which turn yellow", de: "Äusseres Schattenlaub der inneren Krone, das gelb färbt" }, materials: [SHADE], ids: lobesOf(ALL, INNER), pivot: "centre" },
    { id: "cores-shade", title: { en: "Body of the shade leaf clusters, which turn yellow", de: "Kern der Schattenlaubbüschel, die gelb färben" }, materials: [SHADE], ids: [...coresOf(ALL, INNER), "m-"], regions: ["leaf-shade"], strokes: [...shadeMarks, ...INNER], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", none, { twigs: look(1), spurs: look(1), buds: look(1), "leaf-tufts": look([0.12, 0, 0, 0], 1, "sweetgum-leaf-late"), "fruit-balls": look([1, 0.7], 1, "sweetgum-ball"), litter: look([1, 0.1], 1, "sweetgum-litter") }, { en: "Bare pyramid of regular twigs, the older ones corky-winged; the brown fruit balls dangle on their stalks and drop one by one.", de: "Kahle Pyramide regelmässiger Zweige, die älteren mit Korkleisten; die braunen Fruchtkugeln baumeln an ihren Stielen und fallen nach und nach." }),
    stage(plant, "bud-swell", none, { twigs: look(1), spurs: look(1), buds: look(1, [1, 1.4], ["sweetgum-bud", "sweetgum-bud-green"]), "fruit-balls": look([0.7, 0.6, 0.4, 0], 1, "sweetgum-ball"), litter: look([0.1, 0], 1, "sweetgum-litter") }, { en: "The glossy buds swell and turn green; the last old fruit balls fall.", de: "Die glänzenden Knospen schwellen und werden grün; die letzten alten Fruchtkugeln fallen." }),
    stage(plant, "leaf-out", leafy(same([[0, 0, 0, 0, 0, 0, 0, 0.6, 1], [0.88, 0.88, 0.88, 0.88, 0.88, 0.88, 0.88, 0.92, 1], ["sweetgum-leaf-young", FRESH]]), same([[0, 0, 0, 0, 0, 0.4, 0.8, 1, 1], [0.45, 0.45, 0.45, 0.45, 0.45, 0.6, 0.8, 0.96, 1], ["sweetgum-leaf-young", FRESH]])), { twigs: look(1), spurs: look(1), buds: look([1, 0], 1.4, "sweetgum-bud-green"), flowers: look([0, 1, 1], [0.4, 1, 1], ["sweetgum-flower", "sweetgum-flower-spent"]), "leaf-tufts": look([0, 0.9, 1], [0.3, 0.7, 1], ["sweetgum-leaf-young", FRESH]), "fruit-balls": look([0, 1], 0.45, "sweetgum-ball-green") }, { en: "Small bright green stars unfold at the shoot ends with the upright male spikes; the female heads hang small and green; the leaf clusters close only at the end.", de: "Kleine, hellgrüne Sterne entfalten sich an den Triebenden zusammen mit den aufrechten männlichen Ständen; die weiblichen Köpfchen hängen klein und grün; die Laubbüschel schliessen sich erst zum Schluss." }),
    stage(plant, "full-leaf", leafy([[1, 1, [FRESH, SUN]], [1, 1, [FRESH, SUN]], [1, 1, [FRESH, SUN]], [1, 1, [FRESH, SHADE]]], [[1, 1, [FRESH, SUN]], [1, 1, [FRESH, SUN]], [1, 1, [FRESH, SUN]], [1, 1, [FRESH, SHADE]]]), { twigs: look(1), spurs: look([1, 1, 0, 0, 0, 0, 0, 0, 0]), flowers: look(SOON, 1, "sweetgum-flower-spent"), "leaf-tufts": look(SOON, 1, FRESH), "fruit-balls": look(SOON, 0.45, "sweetgum-ball-green"), "balls-face": look([0, 1, 1], 1, "sweetgum-ball-green") }, { en: "The drawn summer crown of glossy dark green stars hides side shoots and the balls on the twigs; green fruit balls hang out of the leaf clusters.", de: "Die gezeichnete Sommerkrone aus glänzend dunkelgrünen Sternen verdeckt Seitentriebe und die Kugeln an den Zweigen; grüne Fruchtkugeln hängen aus den Laubbüscheln." }),
    stage(plant, "autumn-colour", leafy(TURNED_LOBES, TURNED_CORES), { twigs: look(1), "balls-face": look([1, 1, 1, 0.5, 0], 1, ["sweetgum-ball-green", "sweetgum-ball"]), litter: look([0, 0.15], 1, "sweetgum-litter") }, { en: "Limb by limb purple, scarlet and orange outside, yellow inside; the fruit balls turn brown.", de: "Ast für Ast purpurn, scharlachrot und orange aussen, gelb innen; die Fruchtkugeln werden braun." }),
    stage(plant, "leaf-fall", leafy(FALLING.map((m): L => [[1, 0.6, 0.25, 0, 0, 0, 0, 0, 0], [1, 0.95, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9], m]) as unknown as [L, L, L, L], FALLING.map((m): L => [[1, 1, 1, 0.8, 0.55, 0.3, 0.12, 0, 0], [1, 0.98, 0.94, 0.78, 0.64, 0.54, 0.48, 0.46, 0.46], m]) as unknown as [L, L, L, L]), { twigs: look(1), spurs: look([0, 1, 1, 1, 1, 1, 1, 1, 1]), buds: look([0, 1]), "leaf-tufts": look([0, 0.5, 0.9, 1, 1, 0.8, 0.55, 0.3, 0.12], 1, ["sweetgum-leaf-orange", "sweetgum-leaf-scarlet", "sweetgum-leaf-late"]), "fruit-balls": look([0, 1, 1, 1, 1, 1, 1, 1, 1], 1, "sweetgum-ball"), litter: look([0.15, 1], 1, "sweetgum-litter") }, { en: "Late and slow: red-brown leaves fall, the outer ones first; the brown fruit balls and the twigs show.", de: "Spät und langsam: Rotbraune Blätter fallen, die äusseren zuerst; die braunen Fruchtkugeln und die Zweige werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { "leaves-purple": { share: 1, size: 1, material: "sweetgum-snow" }, "cores-purple": { share: 1, size: 1, material: "sweetgum-snow" }, "leaves-scarlet": { share: 1, size: 1, material: "sweetgum-snow" }, "cores-scarlet": { share: 1, size: 1, material: "sweetgum-snow" }, "leaves-orange": { share: 1, size: 1, material: "sweetgum-snow" }, "cores-orange": { share: 1, size: 1, material: "sweetgum-snow" }, "leaves-shade": { share: 1, size: 1 }, "cores-shade": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and twigs; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: { "leaves-purple": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-purple": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "leaves-scarlet": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-scarlet": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "leaves-orange": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-orange": { share: 0.8, size: 0.93, material: "sweetgum-leaf-dry" }, "leaves-shade": { share: 0.6, size: 0.93, material: "sweetgum-leaf-dry" }, "cores-shade": { share: 0.6, size: 0.93, material: "sweetgum-leaf-dry" } }, parts: [], notes: { en: "A tree of moist ground: in drought the leaves scorch and the inner ones drop early.", de: "Ein Baum feuchter Böden: Bei Trockenheit versengt das Laub, die inneren Blätter fallen früh." } },
    frost: { tissues: { "leaves-purple": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "cores-purple": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "leaves-scarlet": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "cores-scarlet": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "leaves-orange": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "cores-orange": { share: 0.7, size: 0.85, material: "sweetgum-leaf-frost" }, "leaves-shade": { share: 0.85, size: 0.9, material: "sweetgum-leaf-frost" }, "cores-shade": { share: 0.85, size: 0.9, material: "sweetgum-leaf-frost" } }, parts: [], notes: { en: "A late frost browns the young leaves at the shoot ends.", de: "Spätfrost bräunt die jungen Blätter an den Triebenden." } },
  },
  swatches: swatches({ "sweetgum-bark": "grey", "sweetgum-bark-young": "grey", "sweetgum-leaf-sun": "green", "sweetgum-leaf-shade": "deep", "sweetgum-wood": "cream", "sweetgum-bud": "brown", "sweetgum-bud-green": "fresh", "sweetgum-flower": "yellow", "sweetgum-flower-spent": "brown", "sweetgum-leaf-young": "fresh", "sweetgum-leaf-fresh": "fresh", "sweetgum-leaf-purple": "purple", "sweetgum-leaf-scarlet": "red", "sweetgum-leaf-orange": "orange", "sweetgum-leaf-lime": "fresh", "sweetgum-leaf-yellow": "yellow", "sweetgum-leaf-late": "brown", "sweetgum-leaf-dry": "straw", "sweetgum-leaf-frost": "dark", "sweetgum-ball-green": "fresh", "sweetgum-ball": "dark", "sweetgum-litter": "brown", "sweetgum-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
