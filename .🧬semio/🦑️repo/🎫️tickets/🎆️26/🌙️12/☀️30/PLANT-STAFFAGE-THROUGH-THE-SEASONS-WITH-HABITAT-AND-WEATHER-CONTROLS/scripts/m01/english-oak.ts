/** 🌳️ The seasons of the English oak (Quercus robur): `node english-oak.ts [out.json]` writes `🗂️catalog/🌳️vegetation/english-oak/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m01.md`: gnarled limbs that change direction at every fork, short stout twigs that end in a cluster of blunt brown buds with a crowd of short shoots behind it, late leafing in bronze and yellow-green together with hanging catkins, acorns on long stalks, late and patchy colour in ochre and russet, dry leaves that stay into winter.
 *
 * The limbs of the asset are polyhedra; they are read as centre lines and the twigs grown from them into the leaf clusters.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — centre lines of the polyhedron limbs, swatches
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, catkins, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig } from "../kit/🟦️.ts";
import { carriers, drifts, withStyles } from "../f01/lib.ts";
import { kept, swatchesFor, tubed } from "./lib.ts";
import { styleIds } from "../r2/lib.ts";
import { gnarled, shapeIds } from "../q2/lib.ts";

const authored = tubed(readPlant("english-oak"));
const STEM: Readonly<Record<string, number>> = { "root-plate": 0, trunk: 1, "trunk-upper": 2, leader: 3, "leader-top": 4, "fol-top": 5 };
const parentOf = new Map(authored.asset.rig.bones.map((bone) => [bone.id, bone.parent as string | null]));
const boneRank = (bone: string): number => STEM[bone] ?? (bone.endsWith("-collar") || (parentOf.get(bone) ?? "").endsWith("-collar") ? boneRank(parentOf.get(bone)!.replace(/^(.*)-collar$/u, (all) => parentOf.get(all)!)) + 1 : boneRank(parentOf.get(bone)!) + 1);
const rank = (w: { id: string; bone: string }): number => boneRank(w.bone) + (w.id === w.bone ? 0 : /-t\d+$/u.test(w.id) ? 2 : 1);
const gnarl = gnarled(authored, { material: "oak-bark", tone: 0.4, prefix: "limb" }, {
  seed: "quercus-robur",
  pick: (w) => !w.id.startsWith("root"),
  drop: (w) => w.id.endsWith("-collar"),
  orderOf: rank,
  stout: (w, y) => (w.bone in STEM && w.id === w.bone ? 1 + 0.55 * Math.min(1, Math.max(0, (11 - y) / 8)) : w.id === w.bone ? 1.15 : 1),
  kinkOf: (w) => (w.id === "trunk" ? 0.15 : w.id === "trunk-upper" ? 0.5 : 1),
  bowOf: (w) => (w.id === "trunk" ? 0.25 : w.bone in STEM && w.id === w.bone ? 0.6 : 1),
  bend: { 50: { everyM: 1.1, kinkM: 0.24, bowM: 0.45 }, 100: { everyM: 1.1, kinkM: 0.24, bowM: 0.45 }, 200: { everyM: 1.3, kinkM: 0.24, bowM: 0.45 }, 500: { everyM: 1.6, kinkM: 0.24, bowM: 0.45 } },
  stoutM: 0.2,
});
const plant = gnarl.plant;

const habit: Habit = { seed: "oak", spacingM: 0.5, stepM: 0.14, killM: 0.3, inertia: 0.5, light: 0.06, hostRadiusM: 0.2, tipRadiusM: 0.006, maxLengthM: 3.2, reachM: 1.7, coneDeg: 85, turnDeg: 45, forkDeg: 70, slender: 20, lateralShare: 0.6, tip: "straight", lofts: 240, minLengthM: 0.45 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.7, stepM: 0.2, killM: 0.45, tipRadiusM: 0.01, lofts: 170, minLengthM: 0.55 },
  200: { ...habit, spacingM: 1, stepM: 0.3, killM: 0.7, tipRadiusM: 0.02, maxLengthM: 3.4, reachM: 1.9, inertia: 0.78, turnDeg: 20, coneDeg: 65, forkDeg: 55, lofts: 120, minLengthM: 0.8 },
  500: { ...habit, spacingM: 1.6, stepM: 0.5, killM: 1.2, tipRadiusM: 0.05, maxLengthM: 4.2, reachM: 2.6, inertia: 0.8, turnDeg: 16, coneDeg: 65, forkDeg: 55, hostRadiusM: 0.3, lofts: 50, minLengthM: 1.3 },
};
const sprung = Object.fromEntries(SCALES.map((s) => [s, kept(`oak-gnarled-twigs-${s}`, [habits[s], gnarl.solids[s]], () => grow(plant, s, habits[s]))])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood, ...sprung[s]], { seed: "oak-carrier", deeper: 0.12, tipRadiusM: habits[s].tipRadiusM!, pick: (m) => /-t\d+$/u.test(m.id) })]])) as unknown as Record<Scale, Twig[]>;
const crowd = { 50: ends(plant, 50, grown[50], { seed: "oak", phyllotaxis: "alternate", nodes: 2, everyM: 0.06, angleDeg: 55, lengthM: 0.26, radiusM: 0.005, lift: 0.2, keep: 0.2, minLengthM: 0.5 }), 100: [], 200: [], 500: [] } as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...crowd[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "oak-bark", tone: 0.4 };
const brown = { material: "oak-bud", tone: 0.36 };
const dry = { material: "oak-leaf-kept", tone: 0.5 };
const young = { material: "oak-leaf-bronze", tone: 0.72 };
const yellow = { material: "oak-catkin", tone: 0.78 };
const acorn = { material: "oak-acorn-green", tone: 0.6 };
const cup = { material: "oak-acorn-cup", tone: 0.5 };
const stalk = { material: "oak-acorn-stalk", tone: 0.45 };
const fallen = { material: "oak-litter", tone: 0.45 };
const white = { material: "oak-snow", tone: 0.96 };

const outer = (s: Scale, everyM: number, lastM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 55, lastM, from: 0.3, to: 0.97 });
const leaf = outline({ kind: "lobed", lengthM: 0.075, widthM: 0.045, lobes: 4, depth: 0.35 });
const leafCoarse = outline({ kind: "lobed", lengthM: 0.13, widthM: 0.08, lobes: 3, depth: 0.35 });
const keptLeaf = outline({ kind: "lobed", lengthM: 0.1, widthM: 0.06, lobes: 4, depth: 0.35 });
const mass = (s: Scale, sites: readonly Site[], dress: { material: string; tone: number }, prefix: string, sizeM: number, hang = 0.2) => blossom(plant, s, sites, { ...dress, prefix, form: "mass", flowerM: sizeM * 0.7, lengthM: sizeM, widthM: sizeM * 0.7, hang });

const leafYoung = outline({ kind: "lobed", lengthM: 0.13, widthM: 0.08, lobes: 3, depth: 0.38 });
const tuftSites = [...take(tips(plant, twigs[50]), 130, "chance", { seed: "tuft" }), ...take(outer(50, 0.2, 0.7), 110, "chance", { seed: "tuft-node" })];

const parts = [
  part("limbs", { en: "Massive bole and gnarled, elbowed limbs in place of the straight wood of the asset", de: "Mächtiger Schaft und knorrige, geknickte Äste anstelle des geraden Holzes des Assets" }, "base", 0, gnarl.solids, { en: "Every stem piece, limb, branch and shoot of the asset on its own bone and between its own ends: the bole half as thick again (1.5 m at breast height), the limbs 15 % stouter, each bowed by up to 45 cm and elbowed every 1.1 m (1:50, 1:100), 1.3 m (1:200) and 1.6 m (1:500), so that no two limbs mirror each other.", de: "Jedes Stammstück, jeder Ast, Zweig und Trieb des Assets auf seinem eigenen Knochen und zwischen seinen eigenen Enden: der Schaft um die Hälfte dicker (1,5 m in Brusthöhe), die Äste 15 % kräftiger, jeder um bis zu 45 cm gebogen und alle 1,1 m (1:50, 1:100), 1,3 m (1:200) und 1,6 m (1:500) geknickt, sodass keine zwei Äste einander spiegeln." }, "limb-bark"),
  part("twigs", { en: "Short, stout, crooked twigs", de: "Kurze, kräftige, knickige Zweige" }, "base", 140, {
    50: twigSolids(plant, grown[50], { ...wood, prefix: "twig" }),
    100: twigSolids(plant, grown[100], { ...wood, prefix: "twig" }),
    200: twigSolids(plant, grown[200], { ...wood, prefix: "twig" }),
    500: twigSolids(plant, grown[500], { ...wood, prefix: "twig" }),
  }, { en: "1:50: 240 twigs of 0.45 to 1.3 m with ends of 12 mm, grown from the gnarled limbs into the leaf clusters of the asset and free to turn 45 degrees a metre, and one bowed twig into each of 134 small outer leaf tufts that no other wood reaches, so that a tuft keeps hold while it is small; 1:100: 170 with ends of 20 mm; 1:200: 120 with 40 mm that close the outline where the asset keeps only the limbs; 1:500: 38 with 100 mm.", de: "1:50: 240 Zweige von 0,45 bis 1,3 m mit Enden von 12 mm, aus den knorrigen Ästen in die Laubbüschel des Assets gewachsen und frei, sich um 45 Grad je Meter zu wenden, dazu je ein gebogener Zweig in jeden von 134 kleinen äußeren Laubtuffs, die kein anderes Holz erreicht, damit ein Tuff Halt behält, solange er klein ist; 1:100: 170 mit Enden von 20 mm; 1:200: 120 mit 40 mm, die den Umriss schließen, wo das Asset nur die Starkäste behält; 1:500: 38 mit 100 mm." }, "limb-bark"),
  part("end-shoots", { en: "Crowded short shoots behind the twig ends", de: "Gedrängte Kurztriebe hinter den Zweigenden" }, "base", 12, {
    50: twigSolids(plant, crowd[50], { ...wood, prefix: "end" }, false),
  }, { en: "1:50: two short shoots of 26 cm, 6 cm apart, behind the end of every fifth twig, the crowding that makes the oak's knobbly outline; coarser scales: below the printable feature.", de: "1:50: zwei Kurztriebe von 26 cm im Abstand von 6 cm hinter dem Ende jedes fünften Zweigs, die Häufung, die den knorrigen Umriss der Eiche ergibt; gröbere Maßstäbe: unter der druckbaren Größe." }, "limb-bark"),
  part("buds", { en: "Clusters of blunt brown end buds", de: "Gehäufte, stumpfe, braune Endknospen" }, "base", 0.5, {
    50: buds(plant, 50, take(tips(plant, twigs[50]), 100, "exposure"), { ...brown, prefix: "bud", lengthM: 0.014, widthM: 0.011 }),
  }, { en: "1:50: the cluster of end buds (each 5 mm) of the 100 most exposed twigs as one knob of 14 by 11 mm; coarser scales: below the printable feature.", de: "1:50: die gehäuften Endknospen (je 5 mm) der 100 freiesten Zweige als ein Knoten von 14 auf 11 mm; gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("kept-leaves", { en: "Dry brown leaves that stay on the twigs", de: "Dürres braunes Laub, das an den Zweigen bleibt" }, "base", 3, {
    50: leaves(plant, 50, take(outer(50, 0.25, 0.6), 70, "chance", { most: 0.6, seed: "kept" }), { ...dry, prefix: "kept", blade: keptLeaf, count: 3, spreadDeg: 60, droop: 0.5 }),
    100: leaves(plant, 100, take(outer(100, 0.35, 0.6), 50, "chance", { most: 0.6, seed: "kept" }), { ...dry, prefix: "kept", blade: leafCoarse, count: 2, spreadDeg: 60, droop: 0.5 }),
    200: mass(200, take(tips(plant, grown[200]), 24, "chance", { most: 0.6, seed: "kept" }), dry, "kept", 0.3),
  }, { en: "1:50: three curled leaves of 10 cm at 70 nodes of the inner and lower twigs; 1:100: two leaves drawn 13 cm at 50 nodes; 1:200: 24 loose masses of 30 cm; 1:500: too few to print.", de: "1:50: drei eingerollte Blätter von 10 cm an 70 Knoten der inneren und unteren Zweige; 1:100: zwei Blätter, 13 cm gezeichnet, an 50 Knoten; 1:200: 24 lockere Massen von 30 cm; 1:500: zu wenige für den Druck." }, "leaf-sun"),
  part("leaf-tufts", { en: "Young lobed leaves crowded at the twig ends", de: "Junge gelappte Blätter, an den Zweigenden gedrängt" }, "base", 10, {
    50: [...tuftSites.map((site, i) => ({ ...blossom(plant, 50, [site], { ...young, prefix: "core", form: "mass", flowerM: 0.14, lengthM: i % 2 === 0 ? 0.3 : 0.38, widthM: i % 2 === 0 ? 0.17 : 0.14, hang: i % 2 === 0 ? 0.25 : 0.55 })[0]!, id: `core-${String(i + 1).padStart(3, "0")}` })), ...leaves(plant, 50, tuftSites.filter((_, i) => i % 3 === 0), { ...young, prefix: "tuft", blade: leafYoung, count: 5, spreadDeg: 58, droop: 0.25 }).map((solid, i) => ({ ...solid, id: `tuft-${String(3 * i + 1).padStart(3, "0")}` }))],
    100: leaves(plant, 100, take(tips(plant, twigs[100]), 110, "chance", { seed: "tuft" }), { ...young, prefix: "tuft", blade: leafCoarse, count: 3, spreadDeg: 62, droop: 0.2 }),
    200: mass(200, take(tips(plant, grown[200]), 100, "chance", { seed: "tuft" }), young, "tuft", 0.3),
    500: mass(500, take(tips(plant, grown[500]), 45, "chance", { seed: "tuft" }), young, "tuft", 0.6),
  }, { en: "1:50: at 130 twig ends and at 110 nodes of the outer 70 cm of the twigs a soft body for the crowded leaves of the new shoot, by turns 30 by 17 cm standing off and 38 by 14 cm drooping, at every third of them with a spray of five lobed leaves drawn 13 cm (true 5 to 10 cm while unfolding) so that the lobes print (one organ); 1:100: three leaves drawn 13 cm at 110 ends; 1:200: 100 masses of 30 cm; 1:500: 38 masses of 60 cm.", de: "1:50: an 130 Zweigenden und an 110 Knoten der äußeren 70 cm der Zweige ein weicher Körper für das gedrängte Laub des Neutriebs, abwechselnd 30 auf 17 cm abstehend und 38 auf 14 cm überhängend, an jedem dritten davon mit einem Büschel aus fünf gelappten Blättern, 13 cm gezeichnet (wahr 5 bis 10 cm im Austrieb), damit die Lappen drucken (ein Organ); 1:100: drei Blätter, 13 cm gezeichnet, an 110 Enden; 1:200: 100 Massen von 30 cm; 1:500: 38 Massen von 60 cm." }, "leaf-sun"),
  part("catkins", { en: "Hanging yellow-green male catkins", de: "Hängende, gelbgrüne männliche Kätzchen" }, "base", 2, {
    50: catkins(plant, 50, take(outer(50, 0.2, 0.35), 130, "chance", { least: 0.25, seed: "catkin" }), { ...yellow, prefix: "catkin", lengthM: 0.06, widthM: 0.014, count: 5, hang: 1, fanDeg: 24 }),
    100: mass(100, take(outer(100, 0.3, 0.35), 70, "chance", { least: 0.3, seed: "catkin" }), yellow, "catkin", 0.07, 1),
  }, { en: "1:50: five hanging catkins of 6 cm, drawn 14 mm thick, at 130 nodes at the base of the new shoots; 1:100: 70 hanging masses of 7 cm; 1:200 and 1:500: below the printable feature, the colour of the young leaves carries them.", de: "1:50: fünf hängende Kätzchen von 6 cm, 14 mm dick gezeichnet, an 130 Knoten am Grund der Neutriebe; 1:100: 70 hängende Massen von 7 cm; 1:200 und 1:500: unter der druckbaren Größe, die Farbe des jungen Laubs trägt sie." }, "leaf-sun"),
  part("acorns", { en: "Acorns in scaly cups on long stalks", de: "Eicheln in schuppigen Bechern an langen Stielen" }, "base", 14, {
    50: fruit(plant, 50, take(outer(50, 0.22, 0.4), 64, "chance", { least: 0.3, seed: "acorn" }), { ...acorn, prefix: "acorn", form: "nut", sizeM: 0.036, widthM: 0.024, stalkM: 0.06, hang: 0.8, husk: { ...cup, prefix: "cup" }, stalk: { ...stalk, prefix: "stalk" } }),
    100: fruit(plant, 100, take(outer(100, 0.3, 0.4), 40, "chance", { least: 0.35, seed: "acorn" }), { ...acorn, prefix: "acorn", form: "nut", sizeM: 0.034, widthM: 0.022, stalkM: 0.07, hang: 0.8, stalk: { ...stalk, prefix: "stalk" } }),
  }, { en: "1:50: 64 acorns, drawn 36 by 24 mm (true 20 to 30 mm) so that they read under the leaves, each in its cup at the end of a stalk of 5.5 cm (the mark of this oak against the sessile oak); 1:100: 40 acorns drawn 34 mm on their stalk, the cup merged; 1:200 and 1:500: below the printable feature.", de: "1:50: 64 Eicheln, 36 auf 24 mm gezeichnet (wahr 20 bis 30 mm), damit sie unter dem Laub lesbar sind, jede in ihrem Becher am Ende eines 5,5 cm langen Stiels (das Kennzeichen der Stieleiche gegenüber der Traubeneiche); 1:100: 40 Eicheln, 34 mm gezeichnet, am Stiel, der Becher verschmolzen; 1:200 und 1:500: unter der druckbaren Größe." }, "leaf-sun"),
  part("litter", { en: "Fallen brown oak leaves", de: "Braunes Eichen-Falllaub" }, "centre", 40, {
    50: [...litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 9.6, rings: 30, leafM: 0.1, widthM: 0.06, density: 0.5 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 9, count: 34, sizeM: 1.2, heightM: 0.07 })],
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 9.6, rings: 20, leafM: 0.14, widthM: 0.085, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 8.6, rings: 8, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 9, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 90 groups of leaves of 10 by 6 cm out to the drip line and 34 drifts up to 1.2 m across and 7 cm high, which carry the litter in the elevations; 1:100: 60 groups, the leaves drawn 14 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: 90 Gruppen aus Blättern von 10 auf 6 cm bis zur Kronentraufe und 34 bis 1,2 m breite, 7 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 60 Gruppen, die Blätter 14 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and twigs", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 380, {
    50: snow(plant, 50, { ...white, prefix: "snow", on: [...plant.levels[50].wood, ...grown[50]], depthM: 0.05, minRadiusM: 0.018 }),
    100: snow(plant, 100, { ...white, prefix: "snow", on: [...plant.levels[100].wood, ...grown[100]], depthM: 0.06, minRadiusM: 0.022 }),
    200: snow(plant, 200, { ...white, prefix: "snow", on: plant.levels[200].wood, depthM: 0.08, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, prefix: "snow", on: plant.levels[500].wood, depthM: 0.12, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 5 cm on every stretch of limb and twig from 36 mm thick that rises less than 50 degrees; 1:100: the same at 6 cm; 1:200: on wood from 6 cm; 1:500: on limbs from 12 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 36 mm Dicke, der flacher als 50 Grad steigt; 1:100: dasselbe mit 6 cm; 1:200: auf Holz ab 6 cm; 1:500: auf Ästen ab 12 cm." }),
];

type L = ReturnType<typeof look>;
const crown = (a: L, b: L, c: L, shade: L, tufts: { a?: L; b?: L; c?: L } = {}) => ({ "leaves-a": a, "leaves-b": b, "leaves-c": c, "tufts-a": tufts.a ?? a, "tufts-b": tufts.b ?? b, "tufts-c": tufts.c ?? c, "leaves-shade": shade, "straight-wood": look(0) });
const bare = crown(look(0), look(0), look(0), look(0));
const filling = [0.4, 0.7, 0.9, 1, 1, 1, 1];
const opening = [0, 0.7, 1, 1, 1, 1, 1];
const going = [1, 0.7, 0.3, 0, 0];
const thinning = [1, 0.9, 0.75, 0.6, 0.5];
const lingering = [1, 1, 0.8, 0.45, 0];
const shrinking = [1, 0.85, 0.7, 0.55, 0.45];
/** 🍂️ The stations of the oak's autumn: dull green, yellow-green, ochre yellow, amber, russet, brown; each group of clusters is at another station. */
const G = "oak-leaf-late", V = "oak-leaf-olive", Y = "oak-leaf-ochre", A = "oak-leaf-amber", R = "oak-leaf-russet", B = "oak-leaf-brown";
const coming = (share: readonly number[]): L => look(share, [0.3, 0.3, 0.3, 0.3, 0.4], ["oak-leaf-bronze", "oak-leaf-young", "oak-leaf-young"]);
const SMALL = /-t\d+$/u;
const group = (names: readonly string[], small: boolean): string[] => [...new Set(SCALES.flatMap((s) => authored.levels[s].masses.filter((m) => m.material === "oak-leaf-sun" && names.some((n) => m.id.startsWith(`fol-${n}`) || m.id.startsWith(`crown-${n}`)) && SMALL.test(m.id) === small).map((m) => `${m.id}$`)))].sort();

const season: Season = {
  asset: "english-oak",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Twigs grown with the season kit from the limbs of the asset (read as centre lines) into its leaf clusters; organs and colours tuned by eye against descriptions of Quercus robur through the year (sources in the ticket report of modeller m01).", de: "Zweige mit dem Jahreszeiten-Baukasten aus den Ästen des Assets (als Mittellinien gelesen) in seine Laubbüschel gewachsen; Organe und Farben nach Augenmaß an Beschreibungen von Quercus robur im Jahreslauf abgestimmt (Quellen im Ticketbericht von Modellierer m01)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("oak-bud", { en: "Brown bud scales", de: "Braune Knospenschuppen" }, "#7b5b3e"),
    tint("oak-bud-swell", { en: "Swelling buds with olive-brown tips", de: "Schwellende Knospen mit olivbraunen Spitzen" }, "#8c7c4c"),
    tint("oak-leaf-bronze", { en: "Unfolding golden-bronze young leaves", de: "Austreibendes, goldbronzenes junges Laub" }, "#c2b256"),
    tint("oak-leaf-young", { en: "Yellow-green young leaves", de: "Gelbgrünes junges Laub" }, "#aac85a"),
    tint("oak-leaf-late", { en: "Dull dark late-summer leaves", de: "Stumpfes, dunkles Spätsommerlaub" }, "#4c6332"),
    tint("oak-leaf-olive", { en: "Leaves fading to yellow-green", de: "Zu Gelbgrün verblassendes Laub" }, "#93a040"),
    tint("oak-leaf-ochre", { en: "Ochre-yellow autumn leaves", de: "Ockergelbes Herbstlaub" }, "#c39b38"),
    tint("oak-leaf-amber", { en: "Amber leaves between ochre and russet", de: "Bernsteinfarbenes Laub zwischen Ocker und Rost" }, "#b17d34"),
    tint("oak-leaf-russet", { en: "Russet-brown autumn leaves", de: "Rostbraunes Herbstlaub" }, "#9a6633"),
    tint("oak-leaf-brown", { en: "Brown leaves about to fall", de: "Braunes Laub vor dem Fall" }, "#80593a"),
    tint("oak-leaf-kept", { en: "Dry brown leaves kept into winter", de: "Dürres braunes Winterlaub" }, "#8f6c47"),
    tint("oak-leaf-dry", { en: "Leaves yellowed by drought", de: "Von Trockenheit vergilbtes Laub" }, "#96894b"),
    tint("oak-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärztes junges Laub" }, "#4d3f29"),
    tint("oak-catkin", { en: "Yellow-green catkins", de: "Gelbgrüne Kätzchen" }, "#b8c26b"),
    tint("oak-catkin-spent", { en: "Spent brown catkins", de: "Verblühte braune Kätzchen" }, "#9a8a56"),
    tint("oak-acorn-green", { en: "Green acorns", de: "Grüne Eicheln" }, "#8aa458"),
    tint("oak-acorn", { en: "Glossy brown ripe acorns", de: "Glänzend braune reife Eicheln" }, "#7c5a2f"),
    tint("oak-acorn-cup", { en: "Grey-green scaly cups", de: "Graugrüne, schuppige Becher" }, "#8c8a6b"),
    tint("oak-acorn-stalk", { en: "Acorn stalks", de: "Eichelstiele" }, "#77804f"),
    tint("oak-litter", { en: "Fallen brown leaves", de: "Braunes Falllaub" }, "#8a6239"),
    tint("oak-litter-old", { en: "Grey-brown leaf litter of last year", de: "Graubraune Laubstreu des Vorjahres" }, "#8d7a62"),
    tint("oak-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "oak-bark": "#6f6a60", "oak-wood": "#c9ab7c", "oak-leaf-sun": "#45682f", "oak-leaf-shade": "#38562c" },
  tissues: withStyles(plant, [
    { id: "leaves-a", title: { en: "Leaf clusters that turn first (west and south low, east mid, north leader, top)", de: "Laubbüschel, die zuerst färben (West und Süd unten, Ost Mitte, Nord-Leitast, Wipfel)" }, materials: ["oak-leaf-sun"], ids: group(["w-low", "s-low", "e-mid", "leader-n", "top"], false), strokes: ["w-low", "s-low", "e-mid", "leader-n", "top"].flatMap((n) => [`fol-${n}`, `crown-${n}`]), pivot: "centre" },
    { id: "tufts-a", title: { en: "Small outer leaf tufts along the branches of the clusters that turn first", de: "Kleine äußere Laubtuffs entlang der Zweige der Büschel, die zuerst färben" }, materials: ["oak-leaf-sun"], ids: group(["w-low", "s-low", "e-mid", "leader-n", "top"], true), pivot: "centre" },
    { id: "leaves-b", title: { en: "Leaf clusters that turn second (east low, north-west mid, west and south leaders)", de: "Laubbüschel, die als zweite färben (Ost unten, Nordwest Mitte, West- und Süd-Leitast)" }, materials: ["oak-leaf-sun"], ids: group(["e-low", "nw-mid", "leader-w", "leader-s"], false), strokes: ["e-low", "nw-mid", "leader-w", "leader-s"].flatMap((n) => [`fol-${n}`, `crown-${n}`]), pivot: "centre" },
    { id: "tufts-b", title: { en: "Small outer leaf tufts along the branches of the clusters that turn second", de: "Kleine äußere Laubtuffs entlang der Zweige der Büschel, die als zweite färben" }, materials: ["oak-leaf-sun"], ids: group(["e-low", "nw-mid", "leader-w", "leader-s"], true), pivot: "centre" },
    { id: "leaves-c", title: { en: "Leaf clusters that stay green longest (north low, west and south-east mid, east leader)", de: "Laubbüschel, die am längsten grün bleiben (Nord unten, West und Südost Mitte, Ost-Leitast)" }, materials: ["oak-leaf-sun"], ids: group(["n-low", "w-mid", "se-mid", "leader-e"], false), strokes: ["n-low", "w-mid", "se-mid", "leader-e"].flatMap((n) => [`fol-${n}`, `crown-${n}`]), pivot: "centre" },
    { id: "tufts-c", title: { en: "Small outer leaf tufts along the branches of the clusters that stay green longest", de: "Kleine äußere Laubtuffs entlang der Zweige der Büschel, die am längsten grün bleiben" }, materials: ["oak-leaf-sun"], ids: group(["n-low", "w-mid", "se-mid", "leader-e"], true), pivot: "centre" },
    { id: "leaves-shade", title: { en: "Shade leaf clusters of the interior", de: "Schattenlaub-Büschel im Kroneninnern" }, materials: ["oak-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "straight-wood", title: { en: "Straight stem and limbs of the asset, replaced by the gnarled ones", de: "Gerader Stamm und gerade Äste des Assets, durch die knorrigen ersetzt" }, materials: ["oak-bark", "oak-wood"], ids: [...new Set([...gnarl.hidden, ...styleIds(plant, (solid) => (solid.material === "oak-bark" || solid.material === "oak-wood") && !/^(foot|root|basal|base|stem|bole|trunk|shaft|leader|collar)/u.test(solid.id))])], strokes: shapeIds(authored, (shape) => shape.material === "oak-bark" && !shape.id.startsWith("root")), pivot: "base" },
  ], ["leaves-a", "leaves-b", "leaves-c", "tufts-a", "tufts-b", "tufts-c"]),
  parts,
  stages: [
    stage(plant, "dormant", bare, { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look(1), "kept-leaves": look([0.6, 0.35]), litter: look([1, 0.7], 1, ["oak-litter", "oak-litter-old"]) }, { en: "Bare: crooked limbs, stout twigs crowded at the ends, knobs of brown buds; some dry leaves hang on.", de: "Kahl: knickige Äste, kräftige, an den Enden gedrängte Zweige, Knoten brauner Knospen; etwas dürres Laub bleibt hängen." }),
    stage(plant, "bud-swell", bare, { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look(1, [1, 1.5], ["oak-bud", "oak-bud-swell"]), "kept-leaves": look([0.35, 0.1]), litter: look([0.7, 0.55], 1, "oak-litter-old") }, { en: "Late: the clustered end buds fatten and show olive-brown tips.", de: "Spät: die gehäuften Endknospen werden dick und zeigen olivbraune Spitzen." }),
    stage(plant, "flowering", crown(look(0), look(0), look(0), look(0), { a: coming([0, 0, 0, 0.5, 1]), b: coming([0, 0, 0, 0.3, 1]), c: coming([0, 0, 0, 0, 0.8]) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look([1, 0.3, 0], 1.5, "oak-bud-swell"), "kept-leaves": look([0.1, 0]), "leaf-tufts": look([0, 1, 1, 1], [0.4, 0.9, 1, 1], ["oak-leaf-bronze", "oak-leaf-bronze", "oak-leaf-young"]), catkins: look([0, 0.8, 1, 0.6], [0.4, 1, 1, 1], ["oak-catkin", "oak-catkin-spent"]), litter: look([0.55, 0.4], 1, "oak-litter-old") }, { en: "Bronze, then yellow-green rosettes at the twig ends with hanging catkins; the crown stays half transparent.", de: "Bronzene, dann gelbgrüne Rosetten an den Zweigenden mit hängenden Kätzchen; die Krone bleibt halb durchsichtig." }),
    stage(plant, "full-leaf", crown(look(opening, filling, ["oak-leaf-young", "oak-leaf-sun"]), look(opening, filling, ["oak-leaf-young", "oak-leaf-sun"]), look(opening, filling, ["oak-leaf-young", "oak-leaf-sun"]), look(opening, filling, ["oak-leaf-young", "oak-leaf-shade"]), { a: look(1, filling, ["oak-leaf-young", "oak-leaf-sun"]), b: look(1, filling, ["oak-leaf-young", "oak-leaf-sun"]), c: look([0.8, 1, 1, 1, 1], filling, ["oak-leaf-young", "oak-leaf-sun"]) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), "leaf-tufts": look([1, 0, 0, 0], 1, ["oak-leaf-young", "oak-leaf-sun"]), catkins: look([0.6, 0, 0, 0], 1, "oak-catkin-spent"), litter: look([0.4, 0.2], 1, "oak-litter-old") }, { en: "The leaf clusters fill out to the authored summer crown: clustered masses of dark, leathery leaves with gaps between them.", de: "Die Laubbüschel wachsen zur gezeichneten Sommerkrone aus: gruppierte Massen dunklen, ledrigen Laubs mit Lücken dazwischen." }),
    stage(plant, "fruit-green", crown(look(1, 1, ["oak-leaf-sun", "oak-leaf-late"]), look(1, 1, ["oak-leaf-sun", "oak-leaf-late"]), look(1, 1, ["oak-leaf-sun", "oak-leaf-late"]), look(1, 1, ["oak-leaf-shade", "oak-leaf-late"])), { limbs: look(1), twigs: look(1), "end-shoots": look(1), acorns: look([0, 1], [0.45, 1], "oak-acorn-green"), litter: look([0.2, 0.12], 1, "oak-litter-old") }, { en: "Green acorns swell in their cups on long stalks under the dulling foliage.", de: "Grüne Eicheln schwellen in ihren Bechern an langen Stielen unter dem stumpfer werdenden Laub." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, [G, G, V]), look(1, 1, G), look(1, 1, G), look(1, 1, G)), { limbs: look(1), twigs: look(1), "end-shoots": look(1), acorns: look([1, 0.3], 1, ["oak-acorn-green", "oak-acorn"]), litter: look([0.12, 0.1], 1, "oak-litter-old") }, { en: "Acorns turn glossy brown and drop from their cups; the first clusters fade to olive.", de: "Die Eicheln werden glänzend braun und fallen aus den Bechern; die ersten Büschel verblassen zu Oliv." }),
    stage(plant, "autumn-colour", crown(look(1, 1, [V, Y, A, R]), look(1, 1, [G, V, Y, Y]), look(1, 1, [G, V, V, V]), look(1, 1, [G, V, V, Y])), { limbs: look(1), twigs: look(1), "end-shoots": look(1), acorns: look([0.3, 0], 1, "oak-acorn"), litter: look([0.1, 0.35], 1, ["oak-litter-old", "oak-litter"]) }, { en: "Late and patchy: some clusters russet, others ochre, others still olive green.", de: "Spät und fleckig: manche Büschel rostbraun, andere ocker, wieder andere noch olivgrün." }),
    stage(plant, "leaf-fall", crown(look(going, thinning, [R, B]), look(going, thinning, [Y, A, R, B]), look(going, thinning, [V, Y, A, R]), look(going, thinning, [Y, A, R, B]), { a: look(lingering, shrinking, [R, B]), b: look(lingering, shrinking, [Y, A, R, B]), c: look(lingering, shrinking, [V, Y, A, R]) }), { limbs: look(1), twigs: look(1), "end-shoots": look(1), buds: look([0, 1]), "kept-leaves": look([0, 0.6], 1, ["oak-leaf-brown", "oak-leaf-kept"]), litter: look([0.35, 1], 1, "oak-litter") }, { en: "Brown leaves come down over weeks; the crooked limbs reappear, dry leaves stay on the inner twigs.", de: "Braunes Laub fällt über Wochen; die knickigen Äste treten wieder hervor, an den inneren Zweigen bleibt dürres Laub." }),
  ],
  weather: {
    snow: { tissues: { "leaves-a": { share: 1, size: 1, material: "oak-snow" }, "leaves-b": { share: 1, size: 1, material: "oak-snow" }, "leaves-c": { share: 1, size: 1, material: "oak-snow" }, "tufts-a": { share: 1, size: 1, material: "oak-snow" }, "tufts-b": { share: 1, size: 1, material: "oak-snow" }, "tufts-c": { share: 1, size: 1, material: "oak-snow" }, "leaves-shade": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on the broad limbs and on the twigs; foliage, where there is any, whitens.", de: "Schneegrate auf den breiten Ästen und auf den Zweigen; Laub, wo vorhanden, wird weiß." } },
    drought: { tissues: { "leaves-a": { share: 0.8, size: 0.95, material: "oak-leaf-dry" }, "leaves-b": { share: 0.9, size: 0.96, material: "oak-leaf-dry" }, "leaves-c": { share: 0.95, size: 0.97 }, "tufts-a": { share: 0.8, size: 0.95, material: "oak-leaf-dry" }, "tufts-b": { share: 0.9, size: 0.96, material: "oak-leaf-dry" }, "tufts-c": { share: 0.95, size: 0.97 }, "leaves-shade": { share: 0.75, size: 0.95, material: "oak-leaf-dry" } }, parts: [], notes: { en: "The oak holds out long; inner leaves yellow and thin, single clusters fade.", de: "Die Eiche hält lange durch; inneres Laub vergilbt und lichtet sich, einzelne Büschel verblassen." } },
    frost: { tissues: { "leaves-a": { share: 0.65, size: 0.8, material: "oak-leaf-frost" }, "leaves-b": { share: 0.7, size: 0.85, material: "oak-leaf-frost" }, "leaves-c": { share: 0.8, size: 0.9, material: "oak-leaf-frost" }, "tufts-a": { share: 0.65, size: 0.8, material: "oak-leaf-frost" }, "tufts-b": { share: 0.7, size: 0.85, material: "oak-leaf-frost" }, "tufts-c": { share: 0.8, size: 0.9, material: "oak-leaf-frost" }, "leaves-shade": { share: 0.8, size: 0.9, material: "oak-leaf-frost" } }, parts: [], notes: { en: "A late frost blackens the young shoots; the oak flushes again from reserve buds.", de: "Spätfrost schwärzt die jungen Triebe; die Eiche treibt aus Reserveknospen neu aus." } },
  },
  swatches: swatchesFor({ "oak-bark": "bark", "oak-wood": "wood", "oak-leaf-sun": "green", "oak-leaf-shade": "green", "oak-bud": "brown", "oak-bud-swell": "brown", "oak-leaf-bronze": "straw", "oak-leaf-young": "green-pale", "oak-leaf-late": "green", "oak-leaf-olive": "yellow", "oak-leaf-ochre": "yellow", "oak-leaf-amber": "orange", "oak-leaf-russet": "copper", "oak-leaf-brown": "brown", "oak-leaf-kept": "brown", "oak-leaf-dry": "straw", "oak-leaf-frost": "dark", "oak-catkin": "straw", "oak-catkin-spent": "brown", "oak-acorn-green": "green-pale", "oak-acorn": "brown", "oak-acorn-cup": "bark-pale", "oak-acorn-stalk": "green", "oak-litter": "brown", "oak-litter-old": "straw", "oak-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
