/** 🌳️ The seasons of the common ash (Fraxinus excelsior): `node common-ash.ts [out.json]` writes `🗂️catalog/🌳️vegetation/common-ash/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-kit.md`: few, stout, grey-green shoots in opposite pairs that sweep down and turn up at the ends, matt black buds, purple flower tufts on the bare shoots, bunches of keys that hang on brown into winter, leaves late and gone early.
 *
 * @see ./🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { carriers, drifts, hullSites, looks, pairs, withStyles, zoned } from "../f01/lib.ts";
import { blossom, buds, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "./🟦️.ts";

const plant = readPlant("common-ash");

const habit: Habit = { seed: "ash", spacingM: 0.62, stepM: 0.22, killM: 0.5, inertia: 0.8, light: 0.12, hostRadiusM: 0.12, tipRadiusM: 0.013, maxLengthM: 3.6, reachM: 1.7, coneDeg: 70, slender: 22, lateralShare: 0.6, tip: "upturned", tipLift: 0.16, tipShare: 0.45, lofts: 200, minLengthM: 0.4 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.85, stepM: 0.3, killM: 0.75, tipRadiusM: 0.01, lofts: 150, minLengthM: 0.6 },
  200: { ...habit, spacingM: 1.2, stepM: 0.4, killM: 1.1, tipRadiusM: 0.02, lofts: 70, minLengthM: 0.8, reachM: 2.6 },
  500: { ...habit, spacingM: 1.9, stepM: 0.6, killM: 1.7, tipRadiusM: 0.05, lofts: 25, minLengthM: 1.2, hostRadiusM: 0.2, reachM: 4, maxLengthM: 7 },
};
const limbs = (w: { readonly id: string }): boolean => !w.id.startsWith("tw-");
const sprung = Object.fromEntries(SCALES.map((s) => [s, grow(plant, s, habits[s], { from: limbs })])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood.filter(limbs), ...sprung[s]], { seed: "ash-carrier", deeper: 0.4, tipRadiusM: habits[s].tipRadiusM })]])) as unknown as Record<Scale, Twig[]>;
const forked = { 50: ends(plant, 50, grown[50], { seed: "ash", phyllotaxis: "opposite", nodes: 1, everyM: 0.3, angleDeg: 42, lengthM: 0.36, radiusM: 0.011, lift: 0.36, keep: 0.55 }), 100: ends(plant, 100, grown[100], { seed: "ash", phyllotaxis: "opposite", nodes: 1, everyM: 0.4, angleDeg: 42, lengthM: 0.45, radiusM: 0.01, lift: 0.3, keep: 0.4 }), 200: [], 500: [] } as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "ash-bark-young", tone: 0.42, prefix: "twig" };
const black = { material: "ash-bud", tone: 0.12 };
const purple = { material: "ash-flower", tone: 0.3 };
const young = { material: "ash-leaf-young", tone: 0.66 };
const key = { material: "ash-key", tone: 0.55 };
const feather = { material: "ash-leaf-face", tone: 0.7 };
const fallen = { material: "ash-litter", tone: 0.6 };
const white = { material: "ash-snow", tone: 0.96 };

const shootSides = (s: Scale, everyM: number, lastM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "opposite", angleDeg: 62, lastM, from: 0.2, to: 0.93 });
const leaf = outline({ kind: "pinnate", lengthM: 0.3, widthM: 0.22, leaflets: 5 });
const leafCoarse = outline({ kind: "pinnate", lengthM: 0.34, widthM: 0.2, leaflets: 5 });

const tuftSites = take(tips(plant, twigs[50]), 200, "chance", { least: 0.25, seed: "tuft" });
const keySites = take(shootSides(50, 0.12, 0.7), 150, "chance", { least: 0.2, seed: "keys" });

const parts = [
  part("twigs", { en: "Stout shoots in opposite pairs, turned up at the ends", de: "Kräftige, gegenständige Triebe mit aufgebogenen Enden" }, "base", 95, {
    50: twigSolids(plant, twigs[50], wood),
    100: twigSolids(plant, twigs[100], wood),
    200: twigSolids(plant, twigs[200], wood),
    500: twigSolids(plant, twigs[500], wood),
  }, { en: "Grown by space colonisation from the limbs through the leaf clusters; the straight shoots of the plant are hidden. 1:50: 200 branches to shoot ends drawn 26 mm (8 to 10 mm in the tree: the stoutness of the ash shoot is its mark, so it is drawn well above the feature) and an opposite, upturned pair of 22 mm shoots near more than half the ends; 1:100: 150 branches to 20 mm with fewer pairs; 1:200: 70 branches to 40 mm; 1:500: the 25 longest at 100 mm, which close the outline of the bare crown.", de: "Durch Raumbesiedlung aus den Ästen durch die Laubbüschel gewachsen; die geraden Triebe der Pflanze sind ausgeblendet. 1:50: 200 Zweige bis zu Triebenden, 26 mm gezeichnet (am Baum 8 bis 10 mm: die Dicke des Eschentriebs ist sein Kennzeichen, darum deutlich über der druckbaren Grösse gezeichnet), und ein gegenständiges, aufgebogenes Paar 22 mm starker Triebe nahe mehr als der Hälfte der Enden; 1:100: 150 Zweige bis 20 mm mit weniger Paaren; 1:200: 70 Zweige bis 40 mm; 1:500: die 25 längsten mit 100 mm, die den Umriss der kahlen Krone schliessen." }, "limb-bark"),
  part("buds", { en: "Matt black buds", de: "Mattschwarze Knospen" }, "base", 0.4, {
    50: [...buds(plant, 50, take(tips(plant, twigs[50]), 150, "exposure"), { ...black, prefix: "bud", lengthM: 0.026, widthM: 0.018 }), ...buds(plant, 50, take(shootSides(50, 0.11, 0.45), 80, "chance", { least: 0.2, seed: "pairs" }), { ...black, prefix: "pair", lengthM: 0.012, widthM: 0.014, across: true })],
  }, { en: "1:50: the pyramidal end bud of the 150 most exposed shoots (8 to 10 mm, drawn 26 by 18 mm so that the black tip of every shoot reads) and 80 opposite pairs of side buds along the outer 45 cm, each pair one ellipsoid across the shoot; from 1:100 below the printable feature.", de: "1:50: die pyramidenförmige Endknospe der 150 freiesten Triebe (8 bis 10 mm, 26 auf 18 mm gezeichnet, damit die schwarze Spitze jedes Triebs lesbar ist) und 80 gegenständige Seitenknospenpaare an den äusseren 45 cm, jedes Paar ein Ellipsoid quer durch den Trieb; ab 1:100 unter der druckbaren Grösse." }),
  part("flowers", { en: "Purple flower tufts on the bare shoots", de: "Purpurne Blütenbüschel an den kahlen Trieben" }, "base", 6, {
    50: pairs(plant, take(shootSides(50, 0.07, 0.5).filter((_, i) => i % 2 === 0), 300, "chance", { least: 0.2 }), { ...purple, prefix: "flower", lengthM: 0.09, widthM: 0.075 }),
    100: blossom(plant, 100, take(shootSides(100, 0.14, 0.3), 150, "chance", { least: 0.25 }), { ...purple, prefix: "flower", form: "mass", flowerM: 0.05, lengthM: 0.06, widthM: 0.05, hang: 0.15 }),
    200: blossom(plant, 200, take(shootSides(200, 0.2, 0.3), 110, "chance", { least: 0.3 }), { ...purple, prefix: "flower", form: "mass", flowerM: 0.07, lengthM: 0.09, widthM: 0.07, hang: 0.15 }),
  }, { en: "1:50: 300 opposite pairs of tufts drawn 9 by 7.5 cm (true 3 to 6 cm; each pair one solid) at the side buds of last year's shoots; 1:100: each tuft one 5 cm mass; 1:200: fewer tufts of 7 to 9 cm; 1:500: tufts of 3 to 6 cm lie below the 100 mm feature.", de: "1:50: 300 gegenständige Paare von Büscheln, 9 auf 7,5 cm gezeichnet (wahr 3 bis 6 cm; jedes Paar ein Körper) an den Seitenknospen der Vorjahrestriebe; 1:100: jedes Büschel eine 5 cm grosse Masse; 1:200: weniger Büschel von 7 bis 9 cm; 1:500: Büschel von 3 bis 6 cm liegen unter den druckbaren 100 mm." }, "leaf-sun"),
  part("leaf-tufts", { en: "Pinnate leaves at the shoot ends", de: "Fiederblätter an den Triebenden" }, "base", 30, {
    50: [...blossom(plant, 50, tuftSites, { ...young, prefix: "core", form: "mass", flowerM: 0.2, lengthM: 0.26, widthM: 0.2, hang: 0 }), ...leaves(plant, 50, tuftSites, { ...young, prefix: "tuft", blade: leaf, count: 4, stepDeg: 90, spreadDeg: 52 })],
    100: leaves(plant, 100, take(tips(plant, twigs[100]), 130, "exposure"), { ...young, prefix: "tuft", blade: leafCoarse, count: 2, spreadDeg: 55 }),
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 110, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.3, lengthM: 0.5, widthM: 0.36, hang: 0 }),
    500: blossom(plant, 500, take(nodes(plant, twigs[500], { everyM: 0.9, phyllotaxis: "opposite", angleDeg: 50, from: 0.35, to: 1 }), 80, "chance", { seed: "tuft" }), { ...young, prefix: "tuft", form: "mass", flowerM: 0.55, lengthM: 0.8, widthM: 0.55, hang: 0 }),
  }, { en: "1:50: two opposite pairs of leaves of 30 cm, drawn with five broad leaflets so that the blade and not its outline carries the colour, about a soft core of 26 by 20 cm that stands for the leaves between them (one organ), at 200 shoot ends, as sheets with the true outline; 1:100: one pair with five broad leaflets; 1:200: one mass of 50 cm; 1:500: 80 masses of 80 cm along the outer branches, the open crown of leafing out.", de: "1:50: zwei gegenständige Paare von Fiederblättern von 30 cm, mit fünf breiten Fiedern gezeichnet, damit die Spreite und nicht ihr Umriss die Farbe trägt, um einen weichen Kern von 26 auf 20 cm, der für die Blätter dazwischen steht (ein Organ), an 200 Triebenden, als Blätter mit wahrem Umriss; 1:100: ein Paar mit fünf breiten Fiedern; 1:200: eine Masse von 50 cm; 1:500: 80 Massen von 80 cm entlang der äusseren Zweige, die lichte Krone des Austriebs." }, "leaf-sun"),
  part("face-leaves", { en: "Pinnate leaves on the face of the crown", de: "Fiederblätter auf der Kronenoberfläche" }, "base", 20, {
    50: leaves(plant, 50, take(hullSites(plant, 50, { seed: "feather", each: 3, sinkM: 0.05, lift: 0.1 }), 230, "chance", { seed: "face-leaves" }), { ...feather, prefix: "feather", blade: leaf, count: 3, stepDeg: 120, spreadDeg: 64, droop: 0.25 }),
    100: leaves(plant, 100, take(hullSites(plant, 100, { seed: "feather", each: 2, sinkM: 0.06, lift: 0.1 }), 130, "chance", { seed: "face-leaves" }), { ...feather, prefix: "feather", blade: leafCoarse, count: 2, spreadDeg: 64, droop: 0.25 }),
  }, { en: "What makes the leafed ash feathery instead of a heap of rounded pads: at up to 230 places on the outer surface of the leaf clusters, where no other cluster covers them, three leaves of 30 cm with five broad leaflets standing off the cluster, a shade lighter than it, so that the face of the crown is feathered and its outline frayed; shown only while the clusters are complete; 1:100: 130 pairs of leaves; 1:200 and 1:500: below the printable feature.", de: "Was die belaubte Esche gefiedert macht statt zu einem Haufen runder Polster: an bis zu 230 Stellen der Aussenfläche der Laubbüschel, wo kein anderes Büschel sie verdeckt, drei Blätter von 30 cm mit fünf breiten Fiedern, die vom Büschel abstehen, einen Ton heller als dieses, sodass die Kronenfläche gefiedert und ihr Umriss ausgefranst ist; nur gezeigt, solange die Büschel vollständig sind; 1:100: 130 Blattpaare; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("keys", { en: "Bunches of winged keys", de: "Büschel geflügelter Nüsschen" }, "base", 18, {
    50: [...fruit(plant, 50, keySites, { ...key, prefix: "bunch", form: "mass", sizeM: 0.26, widthM: 0.12, stalkM: 0, hang: 0.92 }), ...fruit(plant, 50, keySites.filter((_, i) => i % 2 === 0), { ...key, prefix: "keys", form: "keys", sizeM: 0.04, widthM: 0.012, count: 6, stalkM: 0.03, hang: 0.92, spreadDeg: 30 })],
    100: fruit(plant, 100, take(shootSides(100, 0.16, 0.4), 100, "chance", { least: 0.2, seed: "keys" }), { ...key, prefix: "keys", form: "mass", sizeM: 0.12, widthM: 0.06, stalkM: 0, hang: 0.92 }),
    200: fruit(plant, 200, take(shootSides(200, 0.25, 0.4), 80, "chance", { least: 0.25, seed: "keys" }), { ...key, prefix: "keys", form: "mass", sizeM: 0.18, widthM: 0.09, stalkM: 0, hang: 0.92 }),
  }, { en: "1:50: 150 bunches, each a hanging body of 26 by 12 cm, every second with six keys of 40 by 12 mm standing out of it, sitting at the side buds of the outer shoots and hanging, each key a sheet; 1:100: every bunch one hanging mass of 12 by 6 cm; 1:200: fewer masses of 18 by 9 cm; 1:500: below the printable feature.", de: "1:50: 150 Büschel, jedes ein hängender Körper von 26 auf 12 cm, aus jedem zweiten ragen sechs Nüsschen von 40 auf 12 mm, die an den Seitenknospen der äusseren Triebe hängen, jedes Nüsschen ein Blatt; 1:100: jedes Büschel eine hängende Masse von 12 auf 6 cm; 1:200: weniger Massen von 18 auf 9 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("crown-keys", { en: "Key bunches under the outer leaf clusters", de: "Fruchtbüschel unter den äusseren Laubbüscheln" }, "base", 14, {
    50: fruit(plant, 50, take(hullSites(plant, 50, { seed: "keys", each: 3, sinkM: 0.06, lift: -0.6 }), 170, "chance", { seed: "crown-keys" }), { ...key, prefix: "crown-bunch", form: "mass", sizeM: 0.22, widthM: 0.12, stalkM: 0, hang: 0.9 }),
    100: fruit(plant, 100, take(hullSites(plant, 100, { seed: "keys", each: 2, sinkM: 0.07, lift: -0.6 }), 110, "chance", { seed: "crown-keys" }), { ...key, prefix: "crown-bunch", form: "mass", sizeM: 0.24, widthM: 0.13, stalkM: 0, hang: 0.9 }),
    200: fruit(plant, 200, take(hullSites(plant, 200, { seed: "keys", each: 2, sinkM: 0.08, lift: -0.6 }), 70, "chance", { seed: "crown-keys" }), { ...key, prefix: "crown-bunch", form: "mass", sizeM: 0.3, widthM: 0.16, stalkM: 0, hang: 0.9 }),
  }, { en: "The bunches the eye meets on a leafed ash: hanging from the lower outer surface of the leaf clusters, where no other cluster covers them; shown only while the clusters are complete (second half of full leaf until the keys are ripe), after that the bunches on the shoots show through the thinning crown. 1:50: up to 170 hanging bodies of 22 by 12 cm; 1:100: 110 of 24 cm; 1:200: 70 of 30 cm; 1:500: below the printable feature.", de: "Die Büschel, die das Auge an der belaubten Esche trifft: an der unteren Aussenfläche der Laubbüschel hängend, wo kein anderes Büschel sie verdeckt; nur gezeigt, solange die Laubbüschel vollständig sind (zweite Hälfte des Vollaubs bis zur Reife), danach scheinen die Büschel an den Trieben durch die sich lichtende Krone. 1:50: bis zu 170 hängende Körper von 22 auf 12 cm; 1:100: 110 mit 24 cm; 1:200: 70 mit 30 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen leaflets under the crown", de: "Abgefallene Fiederblättchen unter der Krone" }, "centre", 20, {
    50: [...litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 7.4, rings: 44, leafM: 0.085, widthM: 0.03, density: 0.5 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 7, count: 26, sizeM: 1, heightM: 0.05 })],
    100: [...litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 7.4, rings: 26, leafM: 0.11, widthM: 0.05, density: 0.4 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 7, count: 20, sizeM: 1.1, heightM: 0.06 })],
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 6.4, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 6.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 132 groups of leaflets of 85 by 30 mm and 26 drifts up to 1 m across and 5 cm high, which carry the litter in the elevations; 1:100: 78 groups of leaflets drawn 11 by 5 cm and 20 drifts; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 132 Gruppen aus Fiederblättchen von 85 auf 30 mm und 26 bis 1 m breite, 5 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 78 Gruppen, die Blättchen 11 auf 5 cm gezeichnet, und 20 Laubwehen; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 160, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood.filter(limbs), ...sprung[50]], depthM: 0.05, minRadiusM: 0.012 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood.filter(limbs), ...sprung[100]], depthM: 0.06, minRadiusM: 0.013 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: [...plant.levels[200].wood.filter(limbs), ...sprung[200]], depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: [...plant.levels[500].wood.filter(limbs), ...sprung[500]], depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb, branch and leader shoot that rises less than 50 degrees; 1:100: on the wood of the plant; 1:200: on wood from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast, Zweig und Leittrieb, der flacher als 50 Grad steigt; 1:100: auf dem Holz der Pflanze; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

const halves = [{ id: "outer", title: { en: "outer crown", de: "äussere Krone" }, share: 0.5 }, { id: "inner", title: { en: "inner crown", de: "innere Krone" }, share: 0.5 }];
const leafy = withStyles(plant, [
  ...zoned(plant, { id: "sun", title: { en: "Sun leaf clusters", de: "Sonnenlaub-Büschel" }, material: "ash-leaf-sun" }, halves),
  ...zoned(plant, { id: "shade", title: { en: "Shade leaf clusters", de: "Schattenlaub-Büschel" }, material: "ash-leaf-shade" }, halves),
], ["sun-outer", "sun-inner", "shade-outer", "shade-inner"]);
const sticks = { sticks: look(0) };
const bare = { ...looks(leafy, () => look(0)), ...sticks };
const summer = (id: string): string => (id.startsWith("sun") ? "ash-leaf-sun" : "ash-leaf-shade");
const turning: Record<string, readonly [number, string]> = { "sun-outer": [0.7, "ash-leaf-autumn"], "sun-inner": [0.85, "ash-leaf-pale"], "shade-outer": [0.75, "ash-leaf-pale"], "shade-inner": [0.6, "ash-leaf-late"] };
/** 🍂️ The colour course of each zone through `leaf-colour`: the outer sun leaves run ahead through clear yellow-green to dull yellow, the inner zones follow and stop at pale yellow-green, the inner shade leaves stay green. */
const course: Record<string, readonly string[]> = { "sun-outer": ["ash-leaf-late", "ash-leaf-turning", "ash-leaf-pale", "ash-leaf-autumn", "ash-leaf-autumn"], "sun-inner": ["ash-leaf-late", "ash-leaf-late", "ash-leaf-turning", "ash-leaf-pale"], "shade-outer": ["ash-leaf-late", "ash-leaf-late", "ash-leaf-turning", "ash-leaf-turning", "ash-leaf-pale"], "shade-inner": ["ash-leaf-late", "ash-leaf-late"] };
const falling: Record<string, readonly number[]> = { "sun-outer": [0.7, 0.2, 0, 0], "sun-inner": [0.85, 0.5, 0.15, 0], "shade-outer": [0.75, 0.35, 0.05, 0], "shade-inner": [0.6, 0.3, 0.1, 0] };
const season: Season = {
  asset: "common-ash",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the wood of the asset into its leaf clusters and tuned by eye against descriptions of Fraxinus excelsior in winter, flower and fruit (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus dem Holz des Assets in seine Laubbüschel gewachsen und nach Augenmass an Beschreibungen von Fraxinus excelsior im Winter, in Blüte und Frucht abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, gale: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("ash-bud", { en: "Matt black bud scales", de: "Mattschwarze Knospenschuppen" }, "#26221f"),
    tint("ash-flower", { en: "Dark purple anthers", de: "Dunkelpurpurne Staubbeutel" }, "#5a2d48"),
    tint("ash-flower-late", { en: "Spent olive-yellow flowers", de: "Verblühte, olivgelbe Blüten" }, "#8d8a4d"),
    tint("ash-leaf-young", { en: "Unfolding bronze-green leaflets", de: "Austreibende, bronzegrüne Fiederblättchen" }, "#8f8f52"),
    tint("ash-leaf-fresh", { en: "Light yellow-green young leaflets", de: "Hell gelbgrüne junge Fiederblättchen" }, "#8fae54"),
    tint("ash-leaf-face", { en: "Lit leaves on the face of the crown", de: "Belichtete Blätter auf der Kronenoberfläche" }, "#6f9a48"),
    tint("ash-leaf-face-late", { en: "Lit leaves of late summer", de: "Belichtete Blätter des Spätsommers" }, "#7a9150"),
    tint("ash-leaf-late", { en: "Dull late-summer leaflets", de: "Stumpfe Spätsommerblättchen" }, "#5a7340"),
    tint("ash-leaf-turning", { en: "Leaflets lightening to a clear yellow-green", de: "Zu klarem Gelbgrün aufhellende Blättchen" }, "#8ba44a"),
    tint("ash-leaf-pale", { en: "Pale yellow-green leaflets about to drop", de: "Blass gelbgrüne Blättchen kurz vor dem Fall" }, "#a3aa58"),
    tint("ash-leaf-autumn", { en: "Pale yellow autumn leaflets", de: "Blassgelbe Herbstblättchen" }, "#b9b257"),
    tint("ash-leaf-dry", { en: "Wilting leaflets in drought", de: "Welkende Blättchen bei Trockenheit" }, "#8f9152"),
    tint("ash-leaf-frost", { en: "Leaflets blackened by late frost", de: "Vom Spätfrost geschwärzte Blättchen" }, "#3d3a2b"),
    tint("ash-key", { en: "Straw-brown ripe keys", de: "Strohbraune reife Nüsschen" }, "#9a7d50"),
    tint("ash-key-old", { en: "Weathered dark brown keys of last year", de: "Verwitterte, dunkelbraune Nüsschen des Vorjahres" }, "#6f5438"),
    tint("ash-key-green", { en: "Green unripe keys", de: "Grüne unreife Nüsschen" }, "#86a453"),
    tint("ash-litter", { en: "Fallen leaflets, yellow-green to brown", de: "Falllaub, gelbgrün bis braun" }, "#9c9350"),
    tint("ash-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "ash-bark": "#9a968b", "ash-bark-young": "#a19d90", "ash-wood": "#cdb98f", "ash-leaf-sun": "#52793a", "ash-leaf-shade": "#3f6233" },
  tissues: [
    ...leafy,
    { id: "sticks", title: { en: "Straight shoots into the leaf clusters, replaced by the grown twigs", de: "Gerade Triebe in die Laubbüschel, durch die gewachsenen Zweige ersetzt" }, materials: ["ash-bark-young"], ids: ["tw-"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), keys: look([0.8, 0.6], 1, ["ash-key", "ash-key-old"]), litter: look([1, 0.3, 0]) }, { en: "Bare: stout shoots with black buds, brown key bunches thinning through the winter.", de: "Kahl: kräftige Triebe mit schwarzen Knospen, braune Fruchtbüschel, die über den Winter weniger werden." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look(1), keys: look([0.6, 0.35], 1, "ash-key-old"), flowers: look([0, 0.6, 1], [0.5, 0.7]) }, { en: "Buds swell and crack, dark purple knots show along the shoots.", de: "Die Knospen schwellen und platzen, dunkelpurpurne Knäuel zeigen sich an den Trieben." }),
    stage(plant, "flowering", bare, { twigs: look(1), buds: look([1, 0.7]), keys: look([0.35, 0.1], 1, "ash-key-old"), flowers: look(1, [0.7, 1, 1], ["ash-flower", "ash-flower", "ash-flower-late"]) }, { en: "Purple tufts on the bare shoots, fading to olive.", de: "Purpurne Büschel an den kahlen Trieben, zu Oliv verblassend." }),
    stage(plant, "leaf-out", bare, { twigs: look(1), buds: look([0.7, 0.2, 0]), flowers: look([1, 0.3, 0, 0], 1, "ash-flower-late"), "leaf-tufts": look([0, 0.7, 1, 1], [0.35, 0.75], ["ash-leaf-young", "ash-leaf-fresh"]), keys: look([0.1, 0, 0, 0.35, 0.7], [1, 1, 0.3, 0.5, 0.7], ["ash-key-old", "ash-key-old", "ash-key-green", "ash-key-green"]) }, { en: "Late and hesitant: tufts of small bronze leaves at the shoot ends, the crown stays open.", de: "Spät und zögerlich: Büschel kleiner bronzener Blätter an den Triebenden, die Krone bleibt licht." }),
    stage(plant, "full-leaf", { ...looks(leafy, (id) => look(id.endsWith("outer") ? [0, 1, 1, 1, 1, 1, 1] : [0, 0.5, 1, 1, 1, 1, 1], [0.5, 0.7, 0.9, 1, 1, 1, 1], ["ash-leaf-fresh", summer(id)])), ...sticks }, { twigs: look(1), "leaf-tufts": look([1, 0.6, 0.6], [0.75, 1, 1], ["ash-leaf-fresh", "ash-leaf-sun"]), "face-leaves": look([0, 0, 0, 0, 0.5, 1, 1, 1, 1], [0.6, 0.6, 0.6, 0.6, 0.7, 0.9, 1, 1, 1]), keys: look([0.7, 1], [0.7, 1], "ash-key-green"), "crown-keys": look([0, 0, 0, 0, 0, 0.5, 1, 1, 1], [0.5, 0.5, 0.5, 0.5, 0.5, 0.6, 0.8, 0.9, 1], "ash-key-green") }, { en: "The leaf clusters fill out to the authored summer crown, feathered by leaves at the shoot ends; green key bunches.", de: "Die Laubbüschel wachsen zur gezeichneten Sommerkrone aus, von Blättern an den Triebenden gefiedert; grüne Fruchtbüschel." }),
    stage(plant, "fruit-ripe", { ...looks(leafy, (id) => look(1, 1, [summer(id), "ash-leaf-late"])), ...sticks }, { twigs: look(1), "leaf-tufts": look(0.6, 1, ["ash-leaf-sun", "ash-leaf-late"]), "face-leaves": look(1, 1, ["ash-leaf-face", "ash-leaf-face-late"]), keys: look(1, 1, ["ash-key-green", "ash-key"]), "crown-keys": look([1, 1, 1, 1, 1, 1, 1, 0.5, 0], 1, ["ash-key-green", "ash-key"]) }, { en: "Keys turn straw brown against the duller green.", de: "Die Nüsschen werden strohbraun vor dem stumpferen Grün." }),
    stage(plant, "leaf-colour", { ...looks(leafy, (id) => look([1, turning[id]![0]], 1, course[id]!)), ...sticks }, { twigs: look(1), "leaf-tufts": look([0.6, 1, 1], 1, ["ash-leaf-late", "ash-leaf-turning", "ash-leaf-pale", "ash-leaf-autumn"]), "face-leaves": look([1, 0.5, 0, 0, 0], 1, ["ash-leaf-face-late", "ash-leaf-pale"]), keys: look(1), litter: look([0, 0.45]), buds: look([0, 0.6]) }, { en: "Little colour: the outer crown turns dull yellow, the rest pale yellow-green, the inner leaflets drop still green.", de: "Wenig Farbe: die äussere Krone wird stumpf gelb, der Rest blass gelbgrün, die inneren Blättchen fallen noch grün." }),
    stage(plant, "leaf-fall", { ...looks(leafy, (id) => look(falling[id]!, [1, 0.75, 0.55, 0.45], turning[id]![1])), ...sticks }, { twigs: look(1), "leaf-tufts": look([1, 0.9, 0.6, 0.25, 0], [1, 1, 0.9, 0.8, 0.7], "ash-leaf-autumn"), keys: look([1, 0.8]), litter: look([0.45, 1]), buds: look([0.6, 1]) }, { en: "Bare within days, from the outside in; brown keys and next year's black buds remain.", de: "In wenigen Tagen kahl, von aussen nach innen; braune Nüsschen und die schwarzen Knospen fürs nächste Jahr bleiben." }),
  ],
  weather: {
    snow: { tissues: looks(leafy, (id) => (id.startsWith("sun") ? { share: 1, size: 1, material: "ash-snow" } : { share: 1, size: 1 })), parts: ["snow"], notes: { en: "Snow ridges on limbs and shoots; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Trieben; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: looks(leafy, (id) => ({ share: id.endsWith("inner") ? 0.5 : 0.75, size: 0.9, material: "ash-leaf-dry" })), parts: [], notes: { en: "Leaflets fold, yellow and are shed early, the inner crown first.", de: "Die Blättchen falten sich, vergilben und fallen früh, zuerst in der inneren Krone." } },
    frost: { tissues: looks(leafy, (id) => ({ share: id.endsWith("outer") ? 0.6 : 0.8, size: 0.85, material: "ash-leaf-frost" })), parts: [], notes: { en: "A late frost blackens the young leaves; the ash flushes again weeks later.", de: "Spätfrost schwärzt die jungen Blätter; die Esche treibt Wochen später neu aus." } },
  },
  swatches: {
    goofy: { "ash-leaf-face": "grass", "ash-leaf-face-late": "grass", "ash-key-old": "shade", "ash-leaf-turning": "grass", "ash-leaf-pale": "grass", "ash-bark": "shade", "ash-bark-young": "shade", "ash-wood": "cream", "ash-leaf-sun": "grass", "ash-leaf-shade": "sky", "ash-bud": "ink", "ash-flower": "cherry", "ash-flower-late": "sunflower", "ash-leaf-young": "sunflower", "ash-leaf-fresh": "grass", "ash-leaf-late": "grass", "ash-leaf-autumn": "sunflower", "ash-leaf-dry": "sunflower", "ash-leaf-frost": "ink", "ash-key": "shade", "ash-key-green": "grass", "ash-litter": "sunflower", "ash-snow": "cream" },
    aquarell: { "ash-leaf-face": "sap-green-pale", "ash-leaf-face-late": "sap-green-pale", "ash-key-old": "burnt-sienna", "ash-leaf-turning": "sap-green-pale", "ash-leaf-pale": "sap-green-pale", "ash-bark": "sepia", "ash-bark-young": "burnt-sienna", "ash-wood": "yellow-ochre-pale", "ash-leaf-sun": "sap-green-pale", "ash-leaf-shade": "sap-green", "ash-bud": "sepia", "ash-flower": "alizarin", "ash-flower-late": "yellow-ochre", "ash-leaf-young": "yellow-ochre-pale", "ash-leaf-fresh": "sap-green-pale", "ash-leaf-late": "sap-green", "ash-leaf-autumn": "yellow-ochre-pale", "ash-leaf-dry": "yellow-ochre", "ash-leaf-frost": "neutral-tint", "ash-key": "burnt-sienna-pale", "ash-key-green": "sap-green-pale", "ash-litter": "yellow-ochre", "ash-snow": "paper" },
    manga: { "ash-leaf-face": "white", "ash-leaf-face-late": "tone-light", "ash-key-old": "tone-dark", "ash-leaf-turning": "tone-light", "ash-leaf-pale": "tone-light", "ash-bark": "black", "ash-bark-young": "black", "ash-wood": "black", "ash-leaf-sun": "white", "ash-leaf-shade": "black", "ash-bud": "black", "ash-flower": "tone-dark", "ash-flower-late": "tone-light", "ash-leaf-young": "tone-light", "ash-leaf-fresh": "white", "ash-leaf-late": "tone-light", "ash-leaf-autumn": "tone-light", "ash-leaf-dry": "tone-light", "ash-leaf-frost": "tone-dark", "ash-key": "tone-dark", "ash-key-green": "tone-light", "ash-litter": "tone-light", "ash-snow": "white" },
    futuristic: { "ash-leaf-face": "cyan", "ash-leaf-face-late": "holo", "ash-key-old": "hull", "ash-leaf-turning": "hull-lift", "ash-leaf-pale": "hull-lift", "ash-bark": "hull-deep", "ash-bark-young": "hull", "ash-wood": "hull-lift", "ash-leaf-sun": "holo", "ash-leaf-shade": "visor", "ash-bud": "hull-deep", "ash-flower": "magenta", "ash-flower-late": "hull-lift", "ash-leaf-young": "hull-lift", "ash-leaf-fresh": "cyan", "ash-leaf-late": "visor", "ash-leaf-autumn": "hull-lift", "ash-leaf-dry": "hull-lift", "ash-leaf-frost": "hull-deep", "ash-key": "hull-lift", "ash-key-green": "cyan", "ash-litter": "hull-lift", "ash-snow": "glow" },
    retro: { "ash-leaf-face": "teal-flat", "ash-leaf-face-late": "mustard-flat", "ash-key-old": "brown-black", "ash-leaf-turning": "mustard-flat", "ash-leaf-pale": "mustard-flat", "ash-bark": "brown-black", "ash-bark-young": "burnt-orange-flat", "ash-wood": "burnt-orange-flat", "ash-leaf-sun": "mustard-flat", "ash-leaf-shade": "teal-flat", "ash-bud": "brown-black", "ash-flower": "burnt-orange-flat", "ash-flower-late": "mustard-flat", "ash-leaf-young": "mustard-flat", "ash-leaf-fresh": "teal-flat", "ash-leaf-late": "teal-flat", "ash-leaf-autumn": "mustard-flat", "ash-leaf-dry": "mustard-flat", "ash-leaf-frost": "brown-black", "ash-key": "burnt-orange-flat", "ash-key-green": "teal-flat", "ash-litter": "mustard-flat", "ash-snow": "cream" },
  },
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
