/** 🌳️ The seasons of the thornless honey locust (Gleditsia triacanthos f. inermis): `node honey-locust.ts [out.json]` writes `🗂️catalog/🌳️vegetation/honey-locust/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m06.md`: an open vase of arching limbs whose slender, shining red-brown shoots zigzag in flat, horizontal sprays and end without a bud; the nodes are swollen knobs from which the leaves come in tufts; thornless and with few pods. Leaves very late and fine, a clear golden yellow early in autumn, leaflets fall within days into a fine carpet and the stalks linger.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./common.ts — crooked wood, stalks
 * @see ../f05/lib.ts — drifts of fallen leaves
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, catkins, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { carriers } from "../f01/lib.ts";
import { drifts } from "../f05/lib.ts";
import { crooked, loose, stalks, swatches } from "./common.ts";
import { gnarled, shapeIds } from "../q2/lib.ts";
import { massIds, styleIds, twistedPods } from "../r2/lib.ts";

const authored = readPlant("honey-locust");
const STEM: Readonly<Record<string, number>> = { "root-plate": 0, trunk: 1, "leader-1": 2, "leader-2": 3, "leader-3": 4 };
const parentOf = new Map(authored.asset.rig.bones.map((bone) => [bone.id, bone.parent as string | null]));
/** 🪜️ The axis an axis grows out of: the leader for the limbs and their branches for the rest, read from its name (at 1:500 every axis sits on one bone). */
const hostOf = (w: { readonly id: string }): string | undefined => { if (w.id === "br-upper-1-26") return "upper-1-2"; if (w.id === "br-upper-2-27") return "upper-2-2"; const branch = /^br-(.+)-\d+$/u.exec(w.id); return branch !== null ? branch[1] : parentOf.get(w.id) === "root-plate" ? undefined : (parentOf.get(w.id) ?? undefined); };
const orderOf = (w: { readonly id: string }): number => { const host = hostOf(w); return host === undefined ? 1 : STEM[w.id] ?? orderOf({ id: host }) + 1; };
const onStem = (w: { readonly id: string }): boolean => w.id in STEM;
const limbs = gnarled(authored, { material: "honey-locust-bark", tone: 0.4, prefix: "limb" }, {
  seed: "gleditsia-limb",
  pick: (w) => w.id !== "root-flare",
  orderOf,
  hostOf,
  plain: (w) => w.id === "trunk",
  stout: (w, y) => (onStem(w) ? 1.15 + 0.35 * Math.min(1, Math.max(0, (y - 3) / 4)) : /^main-\d$/u.test(w.id) ? 1.25 : 1.35),
  kinkOf: (w) => (w.id === "trunk" ? 0 : 1),
  bowOf: (w) => (w.id === "trunk" ? 0.2 : onStem(w) ? 0.9 : 1),
  pointed: (w) => w.id.startsWith("br-") || w.id === "leader-3" || /-(1|2|3|4)-2$/u.test(w.id) || /^main-\d-3$/u.test(w.id),
  bend: { 50: { everyM: 0.7, kinkM: 0.09, bowM: 0.28 }, 100: { everyM: 0.7, kinkM: 0.09, bowM: 0.28 }, 200: { everyM: 0.9, kinkM: 0.09, bowM: 0.28 }, 500: { everyM: 1.3, kinkM: 0.09, bowM: 0.28 } },
  stoutM: 0.08,
});
const plant = limbs.plant;

const habit: Habit = { seed: "gleditsia", spacingM: 0.34, stepM: 0.13, killM: 0.27, inertia: 0.68, light: -0.02, hostRadiusM: 0.075, tipRadiusM: 0.005, maxLengthM: 2.2, reachM: 1.15, coneDeg: 80, turnDeg: 30, forkDeg: 58, slender: 24, lateralShare: 0.72, tip: "arching", tipLift: 0.05, tipShare: 0.5, lofts: 230, minLengthM: 0.3, sections: 10 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.46, stepM: 0.17, killM: 0.36, tipRadiusM: 0.01, lofts: 120, minLengthM: 0.42 },
  200: { ...habit, spacingM: 0.7, stepM: 0.26, killM: 0.5, tipRadiusM: 0.02, lofts: 60, minLengthM: 0.6, reachM: 1.5 },
  500: { ...habit, spacingM: 1.1, stepM: 0.4, killM: 0.75, tipRadiusM: 0.05, lofts: 24, minLengthM: 0.8, reachM: 2.2, hostRadiusM: 0.12 },
};
const kinks: Record<Scale, { everyM: number; kinkM: number }> = { 50: { everyM: 0.2, kinkM: 0.022 }, 100: { everyM: 0.28, kinkM: 0.03 }, 200: { everyM: 0.42, kinkM: 0.045 }, 500: { everyM: 0.65, kinkM: 0.07 } };
const sprung = Object.fromEntries(SCALES.map((s) => [s, crooked(grow(plant, s, habits[s]), { seed: "gleditsia", ...kinks[s], twistDeg: 12, wander: 0.2, stoutM: 0.03, roundM: 0.016 })])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood, ...sprung[s]], { seed: "gleditsia-carrier", deeper: 0.3, tipRadiusM: habits[s].tipRadiusM })]])) as unknown as Record<Scale, Twig[]>;
const sprays = {
  50: crooked(ends(plant, 50, grown[50], { seed: "gleditsia", phyllotaxis: "distichous", nodes: 2, everyM: 0.2, angleDeg: 56, lengthM: 0.3, radiusM: 0.005, lift: -0.04, keep: 0.3 }), { seed: "gleditsia-spray", everyM: 0.075, kinkM: 0.014, wander: 0.15, twistDeg: 8, most: 5, roots: true }),
  100: crooked(ends(plant, 100, grown[100], { seed: "gleditsia", phyllotaxis: "distichous", nodes: 1, everyM: 0.3, angleDeg: 56, lengthM: 0.42, radiusM: 0.01, lift: -0.04, keep: 0.5 }), { seed: "gleditsia-spray", everyM: 0.11, kinkM: 0.02, wander: 0.15, twistDeg: 8, most: 5, roots: true }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...sprays[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "honey-locust-bark-young", tone: 0.4, prefix: "twig" };
const knob = { material: "honey-locust-knob", tone: 0.3 };
const young = { material: "honey-locust-leaf-young", tone: 0.72 };
const spike = { material: "honey-locust-flower", tone: 0.7 };
const pod = { material: "honey-locust-pod", tone: 0.25 };
const stalk = { material: "honey-locust-stalk", tone: 0.62 };
const fallen = { material: "honey-locust-litter", tone: 0.72 };
const cold = { material: "honey-locust-snow", tone: 0.96 };

const flat = (s: Scale, everyM: number, lastM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "distichous", angleDeg: 62, lastM, from: 0.15, to: 0.96 });
const leaf = outline({ kind: "pinnate", lengthM: 0.27, widthM: 0.11, leaflets: 11, stalk: 0.1 });
const leafCoarse = outline({ kind: "pinnate", lengthM: 0.36, widthM: 0.14, leaflets: 9, stalk: 0.1 });
const leafFirst = outline({ kind: "pinnate", lengthM: 0.15, widthM: 0.065, leaflets: 9, stalk: 0.1 });
const leafFirstCoarse = outline({ kind: "pinnate", lengthM: 0.22, widthM: 0.095, leaflets: 7, stalk: 0.1 });

const parts = [
  part("limbs", { en: "Stem, leader and limbs of one bark, arching and gently crooked, in place of the straight ones of the asset", de: "Stamm, Stammverlängerung und Äste einer Rinde, bogig und leicht krumm, anstelle der geraden des Assets" }, "base", 0, limbs.solids, { en: "Every stem piece, limb, riser and branch of the asset on its own bone and between its own ends, a sixth to a third stouter, bowed by up to 28 cm and bent a little every 0.7 m (1:50, 1:100), 0.9 m (1:200) and 1.3 m (1:500), each seated on the axis it grows out of, all in the grey-brown bark of the stem.", de: "Jedes Stammstück, jeder Hauptast, Steigast und Zweig des Assets auf seinem eigenen Knochen und zwischen seinen eigenen Enden, um ein Sechstel bis ein Drittel kräftiger, um bis zu 28 cm gebogen und alle 0,7 m (1:50, 1:100), 0,9 m (1:200) und 1,3 m (1:500) leicht abgewinkelt, jeder auf der Achse sitzend, aus der er wächst, alle in der graubraunen Rinde des Stamms." }, "limb-bark"),
  part("twigs", { en: "Slender zigzag shoots in flat sprays", de: "Schlanke Zickzacktriebe in flachen Fächern" }, "base", 60, {
    50: twigSolids(plant, twigs[50], wood, false),
    100: twigSolids(plant, twigs[100], wood, false),
    200: twigSolids(plant, twigs[200], wood, false),
    500: twigSolids(plant, twigs[500], wood, false),
  }, { en: "1:50: the branches that fill every flat leaf cluster, kinked every 20 cm, with two-ranked end shoots at 10 mm; 1:100: the same branches kinked every 28 cm with one end shoot at 20 mm; 1:200: one branch system a cluster at 40 mm; 1:500: the leaders of the big masses at 100 mm.", de: "1:50: die Zweige, die jedes flache Laubbüschel füllen, alle 20 cm geknickt, mit zweizeiligen Endtrieben von 10 mm; 1:100: dieselben Zweige, alle 28 cm geknickt, mit einem Endtrieb von 20 mm; 1:200: ein Zweigsystem je Büschel mit 40 mm; 1:500: die Leittriebe der grossen Massen mit 100 mm." }, "limb-bark"),
  part("knobs", { en: "Swollen nodes with sunken buds", de: "Verdickte Knoten mit eingesenkten Knospen" }, "base", 0.3, {
    50: buds(plant, 50, take(flat(50, 0.085, 0.5), 110, "exposure"), { ...knob, prefix: "knob", lengthM: 0.013, widthM: 0.0105, pressed: 0.3 }),
  }, { en: "1:50: the knobby nodes of the outer shoots, 8 mm, drawn 13 by 10.5 mm, at 110 exposed nodes; coarser scales: below the printable feature.", de: "1:50: die knotigen Verdickungen der äusseren Triebe, 8 mm, 13 mal 10,5 mm gezeichnet, an 110 freien Knoten; gröbere Massstäbe: unter der druckbaren Grösse." }),
  part("leaf-tufts", { en: "Tufts of fine pinnate leaves at the knobs", de: "Büschel feiner Fiederblätter an den Knoten" }, "base", 14, {
    50: leaves(plant, 50, take(flat(50, 0.085, 1.1), 250, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leaf, count: 3, stepDeg: 120, spreadDeg: 68, droop: 0.2 }),
    100: leaves(plant, 100, take(flat(100, 0.14, 1.1), 140, "chance", { least: 0.08, seed: "tuft" }), { ...young, prefix: "tuft", blade: leafCoarse, count: 3, stepDeg: 120, spreadDeg: 68, droop: 0.2 }),
  }, { en: "1:50: three leaves drawn 27 cm (true 15 to 20 cm) from each of 250 knobs on the outer 1.1 m of the shoots all through the crown, as sheets with the outline of eleven leaflets (the 20 to 30 of the species drawn as eleven broader ones, so that the blade prints as a leaf); 1:100: three leaves of 36 cm with nine broad leaflets at 140 knobs; 1:200 and 1:500: the flat clusters of the plant alone carry the leaves.", de: "1:50: drei Blätter, 27 cm gezeichnet (wahr 15 bis 20 cm), aus jedem von 250 Knoten auf den äusseren 1,1 m der Triebe in der ganzen Krone, als Blätter mit dem Umriss von elf Fiedern (die 20 bis 30 der Art als elf breitere gezeichnet, damit die Spreite als Blatt druckt); 1:100: drei Blätter von 36 cm mit neun breiten Fiedern an 140 Knoten; 1:200 und 1:500: allein die flachen Büschel der Pflanze tragen das Laub." }, "leaf-sun"),
  part("flush", { en: "Tufts of fine young leaves at the knobs", de: "Büschel feiner junger Blätter an den Knoten" }, "base", 8, {
    50: leaves(plant, 50, take(flat(50, 0.13, 0.75), 230, "chance", { least: 0.05, seed: "flush" }), { ...young, prefix: "flush", blade: leafFirst, count: 2, stepDeg: 160, spreadDeg: 58, droop: 0.2 }),
    100: leaves(plant, 100, take(flat(100, 0.2, 0.8), 150, "chance", { least: 0.05, seed: "flush" }), { ...young, prefix: "flush", blade: leafFirstCoarse, count: 2, stepDeg: 160, spreadDeg: 58, droop: 0.2 }),
    200: blossom(plant, 200, take(nodes(plant, twigs[200], { everyM: 0.34, phyllotaxis: "distichous", angleDeg: 62, lastM: 1.1 }), 80, "chance", { least: 0.05, seed: "flush" }), { ...young, prefix: "flush", form: "mass", flowerM: 0.16, lengthM: 0.36, widthM: 0.2, hang: 0.25 }),
  }, { en: "1:50: the first two feathery leaves that leave a knob together, each a sheet with the outline of nine leaflets, 15 cm long, sitting on the knob, at 230 knobs of the outer 75 cm of the shoots; they grow from a third, are lost in the flat sprays when these close and are what stays last when the leaflets fall; 1:100: 150 pairs of 22 cm; 1:200: 80 of 36 cm; 1:500: below the printable feature.", de: "1:50: die ersten zwei gefiederten Blätter, die gemeinsam aus einem Knoten treiben, jedes ein Blatt mit dem Umriss von neun Fiedern, 15 cm lang, auf dem Knoten sitzend, an 230 Knoten der äusseren 75 cm der Triebe gezeichnet; sie wachsen von einem Drittel an, gehen in den flachen Fächern auf, wenn sich diese schliessen, und bleiben als Letztes, wenn die Fiedern fallen; 1:100: 150 Paare von 22 cm; 1:200: 80 von 36 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("spikes", { en: "Greenish flower spikes", de: "Grünliche Blütenähren" }, "base", 0.8, {
    50: catkins(plant, 50, take(flat(50, 0.1, 0.45), 50, "chance", { least: 0.3, seed: "spike" }), { ...spike, prefix: "spike", lengthM: 0.065, widthM: 0.011, count: 1, hang: 0.75 }),
  }, { en: "1:50: 50 narrow spikes of 65 by 11 mm hanging from the knobs, half hidden by the leaves; coarser scales: below the printable feature.", de: "1:50: 50 schmale Ähren von 65 mal 11 mm, die an den Knoten hängen, vom Laub halb verdeckt; gröbere Massstäbe: unter der druckbaren Grösse." }, "leaf-sun"),
  part("pods", { en: "A few long twisted pods", de: "Wenige lange, gedrehte Hülsen" }, "base", 1.5, {
    50: twistedPods(plant, take(flat(50, 0.2, 0.6), 70, "chance", { least: 0.25, seed: "pod" }), { ...pod, prefix: "pod", lengthM: 0.38, widthM: 0.05, thickM: 0.012, turns: 2.4 }),
    100: twistedPods(plant, take(flat(100, 0.3, 0.6), 34, "chance", { least: 0.25, seed: "pod" }), { ...pod, prefix: "pod", lengthM: 0.36, widthM: 0.052, thickM: 0.024, turns: 1.6 }),
    200: fruit(plant, 200, take(nodes(plant, twigs[200], { everyM: 0.4, phyllotaxis: "distichous", angleDeg: 62, lastM: 0.8 }), 10, "chance", { least: 0.3, seed: "pod" }), { ...pod, prefix: "pod", form: "mass", sizeM: 0.24, widthM: 0.05, stalkM: 0, hang: 0.94 }),
  }, { en: "The thornless street form fruits little. 1:50: 70 strap-shaped pods of about 38 by 5 cm, curved and twisted more than twice about their length; 1:100: 34 of them; 1:200: ten hanging masses of 24 by 5 cm; 1:500: below the printable feature.", de: "Die dornenlose Strassenform fruchtet wenig. 1:50: 70 riemenförmige Hülsen von etwa 38 mal 5 cm, gebogen und mehr als zweimal um ihre Länge gedreht; 1:100: 34 davon; 1:200: zehn hängende Massen von 24 mal 5 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("stalks", { en: "Bare leaf stalks after the leaflets have fallen", de: "Kahle Blattspindeln nach dem Fall der Fiedern" }, "base", 0.6, {
    50: stalks(plant, take(flat(50, 0.085, 0.5), 90, "chance", { least: 0.15, seed: "stalk" }), { ...stalk, prefix: "stalk", lengthM: 0.15, radiusM: 0.0014, droop: 0.45 }),
    100: stalks(plant, take(flat(100, 0.14, 0.5), 60, "chance", { least: 0.15, seed: "stalk" }), { ...stalk, prefix: "stalk", lengthM: 0.2, radiusM: 0.0028, droop: 0.45 }),
  }, { en: "1:50: 90 bare stalks of 15 cm as hairlines at the knobs; 1:100: 60 of them; 1:200 and 1:500: below the printable feature.", de: "1:50: 90 kahle Spindeln von 15 cm als Haarlinien an den Knoten; 1:100: 60 davon; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("litter", { en: "A fine golden carpet of leaflets", de: "Ein feiner goldener Teppich aus Fiederblättchen" }, "centre", 9, {
    50: drifts(plant, 50, { ...fallen, prefix: "litter", radiusM: 6.6, drifts: 5, rings: 7, leafM: 0.03, widthM: 0.015, density: 0.9 }),
    100: drifts(plant, 100, { ...fallen, prefix: "litter", radiusM: 6.6, drifts: 4, rings: 5, leafM: 0.04, widthM: 0.022, density: 0.7 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 5.6, rings: 8, leafM: 0, carpet: true, thicknessM: 0.008 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: five overlapping drifts of leaflets drawn 30 by 15 mm, each strewn in small arcs of a few leaflets, so that no circle about the trunk shows; 1:100: four drifts, the leaflets drawn 4 by 2 cm; 1:200: eight patches; 1:500: one disc under the crown.", de: "1:50: fünf sich überlappende Wehen von Fiederblättchen, 30 mal 15 mm gezeichnet, jede in kleinen Bögen aus wenigen Blättchen gestreut, damit sich kein Kreis um den Stamm abzeichnet; 1:100: vier Wehen, die Blättchen 4 mal 2 cm gezeichnet; 1:200: acht Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 110, {
    50: snow(plant, 50, { ...cold, prefix: "snow", on: [...plant.levels[50].wood.filter((w) => !w.id.startsWith("root")), ...grown[50]], depthM: 0.09, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...cold, prefix: "snow", on: [...plant.levels[100].wood.filter((w) => !w.id.startsWith("root")), ...grown[100]], depthM: 0.1, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...cold, prefix: "snow", on: [...plant.levels[200].wood.filter((w) => !w.id.startsWith("root")), ...grown[200]], depthM: 0.12, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...cold, prefix: "snow", on: [...plant.levels[500].wood.filter((w) => !w.id.startsWith("root")), ...grown[500]], depthM: 0.16, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 9 cm on every stretch of limb and branch from 22 mm that rises less than 50 degrees; 1:100: 10 cm on wood from 28 mm; 1:200: 12 cm on wood from 6 cm; 1:500: 16 cm on the limbs from 12 cm.", de: "1:50: ein 9 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 22 mm, der flacher als 50 Grad steigt; 1:100: 10 cm auf Holz ab 28 mm; 1:200: 12 cm auf Holz ab 6 cm; 1:500: 16 cm auf den Ästen ab 12 cm." }),
];

const hidden = { "straight-limbs": look(0) };
type L = ReturnType<typeof look>;
/** 🪶️ Main sprays of the clusters and the smaller ones laid over and under them, apart, so that a thinning crown keeps small sprays along the branches. */
const crown = (sunMain: L, sunSmall: L, shadeMain: L, shadeSmall: L) => ({ "sun-cores": sunMain, "sun-lobes": sunSmall, "shade-cores": shadeMain, "shade-lobes": shadeSmall, ...hidden });
const bare = crown(look(0), look(0), look(0), look(0));
const sprays50 = (material: string, main: boolean) => massIds(authored, (m) => m.material === material && m.id.endsWith("-a") === main);
const barkMarks = shapeIds(authored, (shape) => shape.region !== "leaf-sun" && shape.region !== "leaf-shade" && !/root|ground|leaf|^crown/u.test(shape.id));
const season: Season = {
  asset: "honey-locust",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the wood of the asset into its flat leaf clusters, kinked node by node, and tuned by eye against descriptions of Gleditsia triacanthos f. inermis through the year (sources in the ticket report). The straight limbs of the asset are replaced by gently crooked ones on the same bones.", de: "Teile mit dem Jahreszeiten-Baukasten aus dem Holz des Assets in seine flachen Laubbüschel gewachsen, Knoten für Knoten geknickt und nach Augenmass an Beschreibungen von Gleditsia triacanthos f. inermis im Jahreslauf abgestimmt (Quellen im Ticketbericht). Die geraden Äste des Assets sind durch leicht krumme auf denselben Knochen ersetzt." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale with rain", de: "Sturm mit Regen" } },
  materials: [
    tint("honey-locust-knob", { en: "Shining red-brown knobs", de: "Glänzend rotbraune Knoten" }, "#6a4636", { emissivity: 0.95 }),
    tint("honey-locust-bud", { en: "Tiny green tufts of the breaking buds", de: "Winzige grüne Büschel der aufbrechenden Knospen" }, "#9fb65c"),
    tint("honey-locust-leaf-young", { en: "Bright yellow-green young leaflets", de: "Leuchtend gelbgrüne junge Fiedern" }, "#b7c95e"),
    tint("honey-locust-leaf-fresh", { en: "Fresh green leaflets", de: "Frischgrüne Fiedern" }, "#8db257"),
    tint("honey-locust-leaf-green-gold", { en: "Shade leaflets lightening to yellow-green", de: "Schattenfiedern, die zu Gelbgrün aufhellen" }, "#8ea24a"),
    tint("honey-locust-leaf-lime", { en: "Lime-green turning leaflets", de: "Lindgrüne, sich färbende Fiedern" }, "#b6c44c"),
    tint("honey-locust-leaf-lemon", { en: "Greenish lemon-yellow leaflets", de: "Grünlich zitronengelbe Fiedern" }, "#d7cf4c"),
    tint("honey-locust-pod-tan", { en: "Pods yellowing to tan", de: "Hülsen, die zu Lohgelb vergilben" }, "#a59248"),
    tint("honey-locust-pod-russet", { en: "Pods flushed red-brown", de: "Rotbraun überlaufene Hülsen" }, "#8a5534"),
    tint("honey-locust-leaf-gold", { en: "Clear golden yellow leaflets", de: "Klar goldgelbe Fiedern" }, "#dcbb3e"),
    tint("honey-locust-leaf-gold-pale", { en: "Paler golden yellow leaflets of the outer sprays", de: "Heller goldgelbe Fiedern der äusseren Fächer" }, "#e3c95c"),
    tint("honey-locust-leaf-gold-deep", { en: "Deeper old-gold leaflets inside the crown", de: "Satter altgoldene Fiedern im Kroneninnern" }, "#cfa838"),
    tint("honey-locust-leaf-dry", { en: "Folded, yellowing leaflets in drought", de: "Gefaltete, vergilbende Fiedern bei Trockenheit" }, "#b2a856"),
    tint("honey-locust-leaf-frost", { en: "Young leaves browned by late frost", de: "Vom Spätfrost gebräuntes junges Laub" }, "#5b4f33"),
    tint("honey-locust-flower", { en: "Greenish-yellow flower spikes", de: "Grünlich gelbe Blütenähren" }, "#a9b765"),
    tint("honey-locust-flower-spent", { en: "Spent brownish spikes", de: "Verblühte, bräunliche Ähren" }, "#9a8a5a"),
    tint("honey-locust-pod-green", { en: "Green strap-shaped pods", de: "Grüne, riemenförmige Hülsen" }, "#8a9d55"),
    tint("honey-locust-pod", { en: "Dark red-brown twisted pods", de: "Dunkel rotbraune, gedrehte Hülsen" }, "#5a3428"),
    tint("honey-locust-stalk", { en: "Yellow bare leaf stalks", de: "Gelbe kahle Blattspindeln" }, "#c2a94e"),
    tint("honey-locust-litter", { en: "Fallen golden leaflets", de: "Gefallene goldene Fiedern" }, "#d2b548"),
    tint("honey-locust-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "honey-locust-bark": "#6a5f56", "honey-locust-bark-young": "#6b5a50", "honey-locust-wood": "#b98a63", "honey-locust-leaf-sun": "#7ba24c", "honey-locust-leaf-shade": "#5e8444" },
  tissues: [
    { id: "sun-cores", title: { en: "Flat heart of every sun leaf spray, about its branch", de: "Flaches Herz jedes Sonnenlaub-Fächers, um seinen Zweig" }, materials: ["honey-locust-leaf-sun"], ids: sprays50("honey-locust-leaf-sun", true), regions: ["leaf-sun"], pivot: "centre" },
    { id: "sun-lobes", title: { en: "Small lobes that feather the sun leaf sprays", de: "Kleine Lappen, die die Sonnenlaub-Fächer fiedern" }, materials: ["honey-locust-leaf-sun"], ids: sprays50("honey-locust-leaf-sun", false), pivot: "centre" },
    { id: "shade-cores", title: { en: "Flat heart of every shade leaf spray, about its limb", de: "Flaches Herz jedes Schattenlaub-Fächers, um seinen Ast" }, materials: ["honey-locust-leaf-shade"], ids: sprays50("honey-locust-leaf-shade", true), regions: ["leaf-shade"], pivot: "centre" },
    { id: "shade-lobes", title: { en: "Small lobes that feather the shade leaf sprays", de: "Kleine Lappen, die die Schattenlaub-Fächer fiedern" }, materials: ["honey-locust-leaf-shade"], ids: sprays50("honey-locust-leaf-shade", false), pivot: "centre" },
    { id: "straight-limbs", title: { en: "Straight limbs of the asset, replaced by gently crooked ones", de: "Gerade Äste des Assets, durch leicht krumme ersetzt" }, materials: ["honey-locust-bark", "honey-locust-bark-young", "honey-locust-wood"], ids: [...new Set([...limbs.hidden, ...styleIds(plant, (solid) => (solid.material.startsWith("honey-locust-bark") || solid.material === "honey-locust-wood") && !/^(foot|root|flare|base|collar)/u.test(solid.id))])], strokes: barkMarks, pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { limbs: look(1), twigs: look(1), knobs: look(1), pods: look([0.8, 0.2]), stalks: look([0.9, 0.3, 0, 0]), litter: look([1, 0.5, 0.1, 0]) }, { en: "Bare vase of arching limbs; slender red-brown zigzag shoots in flat sprays, knobby nodes, hardly a pod.", de: "Kahle Vase bogiger Äste; schlanke, rotbraune Zickzacktriebe in flachen Fächern, knotige Verdickungen, kaum eine Hülse." }),
    stage(plant, "bud-swell", bare, { limbs: look(1), twigs: look(1), knobs: look(1, [1, 1.5], ["honey-locust-knob", "honey-locust-bud"]), pods: look([0.2, 0]), flush: look([0, 0.5, 0.8], [0.35, 0.5], "honey-locust-bud") }, { en: "The knobs burst into tiny green tufts.", de: "Die Knoten brechen zu winzigen grünen Büscheln auf." }),
    stage(plant, "leaf-out", crown(look([0, 0, 0, 0, 0.5, 1], 0.6, ["honey-locust-leaf-young", "honey-locust-leaf-fresh"]), look([0, 0, 0, 0.5, 1], 0.6, ["honey-locust-leaf-young", "honey-locust-leaf-fresh"]), look([0, 0, 0, 0, 0.5, 1], 0.6, ["honey-locust-leaf-young", "honey-locust-leaf-fresh"]), look([0, 0, 0, 0.5, 1], 0.6, ["honey-locust-leaf-young", "honey-locust-leaf-fresh"])), { limbs: look(1), twigs: look(1), knobs: look([1, 0], 1.5, "honey-locust-bud"), flush: look([0.8, 1, 1], [0.5, 1], ["honey-locust-bud", "honey-locust-leaf-young"]), "leaf-tufts": look([0, 0.7, 1, 1, 1], [0.45, 0.7, 0.9, 1, 1], ["honey-locust-leaf-young", "honey-locust-leaf-fresh"]), spikes: look([0, 0.8], [0.3, 1]) }, { en: "Very late: fine bright feathered leaves from the knobs all along the shoots through the whole crown, then the first small sprays about the branches; the crown stays transparent.", de: "Sehr spät: feine, leuchtende Fiederblätter aus den Knoten entlang der Triebe in der ganzen Krone, dann die ersten kleinen Fächer um die Zweige; die Krone bleibt durchsichtig." }),
    stage(plant, "full-leaf", crown(look(1, [0.6, 0.9, 1, 1, 1], ["honey-locust-leaf-fresh", "honey-locust-leaf-sun"]), look(1, [0.6, 0.9, 1, 1, 1], ["honey-locust-leaf-fresh", "honey-locust-leaf-sun"]), look(1, [0.6, 0.9, 1, 1, 1], ["honey-locust-leaf-fresh", "honey-locust-leaf-shade"]), look(1, [0.6, 0.9, 1, 1, 1], ["honey-locust-leaf-fresh", "honey-locust-leaf-shade"])), { limbs: look(1), twigs: look(1), flush: look([1, 0.6, 0, 0, 0], 1, ["honey-locust-leaf-young", "honey-locust-leaf-fresh"]), "leaf-tufts": look([1, 0.35], 1, ["honey-locust-leaf-fresh", "honey-locust-leaf-sun"]), spikes: look([0.8, 0.4, 0], 1, ["honey-locust-flower", "honey-locust-flower-spent"]), pods: look([0, 1, 1], [0.2, 1], "honey-locust-pod-green") }, { en: "The sprays widen and feather out into the authored airy crown; greenish spikes fade unseen, a few green pods lengthen.", de: "Die Fächer weiten und fiedern sich zur gezeichneten luftigen Krone aus; grünliche Ähren vergehen unbemerkt, wenige grüne Hülsen strecken sich." }),
    stage(plant, "autumn-colour", crown(look(1, 1, ["honey-locust-leaf-sun", "honey-locust-leaf-lime", "honey-locust-leaf-lemon", "honey-locust-leaf-gold", "honey-locust-leaf-gold"]), look(1, 1, ["honey-locust-leaf-sun", "honey-locust-leaf-lemon", "honey-locust-leaf-gold-pale", "honey-locust-leaf-gold-pale"]), look(1, 1, ["honey-locust-leaf-shade", "honey-locust-leaf-green-gold", "honey-locust-leaf-lime", "honey-locust-leaf-gold-deep", "honey-locust-leaf-gold-deep"]), look(1, 1, ["honey-locust-leaf-shade", "honey-locust-leaf-green-gold", "honey-locust-leaf-lime", "honey-locust-leaf-lemon", "honey-locust-leaf-gold"])), { limbs: look(1), twigs: look(1), "leaf-tufts": look(0.35, 1, ["honey-locust-leaf-sun", "honey-locust-leaf-lime", "honey-locust-leaf-lemon", "honey-locust-leaf-gold"]), flush: look([0, 0, 0.5], 1, "honey-locust-leaf-gold"), pods: look(1, 1, ["honey-locust-pod-green", "honey-locust-pod-tan", "honey-locust-pod-russet", "honey-locust-pod"]), litter: look([0, 0.3]) }, { en: "Early and all at once: the whole crown a clear golden yellow, paler on the feathered rims, deeper inside.", de: "Früh und auf einmal: die ganze Krone klar goldgelb, heller an den gefiederten Rändern, satter im Innern." }),
    stage(plant, "leaf-fall", crown(look([1, 0.9, 0.65, 0.3, 0], [1, 0.8, 0.6, 0.5, 0.45], "honey-locust-leaf-gold"), look([1, 1, 0.85, 0.5, 0], [1, 0.9, 0.75, 0.6, 0.5], "honey-locust-leaf-gold-pale"), look([1, 0.8, 0.5, 0.2, 0], [1, 0.8, 0.6, 0.5, 0.45], "honey-locust-leaf-gold-deep"), look([1, 0.9, 0.7, 0.35, 0], [1, 0.9, 0.75, 0.6, 0.5], "honey-locust-leaf-gold")), { limbs: look(1), twigs: look(1), "leaf-tufts": look([0.35, 0.2, 0], 1, "honey-locust-leaf-gold"), flush: look([0.5, 0.9, 0.9, 0.5, 0], [1, 0.8], ["honey-locust-leaf-gold", "honey-locust-leaf-gold-pale"]), pods: look([1, 0.8]), litter: look([0.3, 1]), stalks: look([0, 0.9]), knobs: look([0, 1]) }, { en: "The tiny leaflets fall within days into a fine golden carpet: the feathered rims go first, the sprays shrink back to their branches, golden tufts stay last; the stalks linger.", de: "Die winzigen Fiedern fallen binnen Tagen zu einem feinen goldenen Teppich: Die gefiederten Ränder gehen zuerst, die Fächer ziehen sich zu ihren Zweigen zurück, goldene Tuffs bleiben zuletzt; die Spindeln bleiben noch hängen." }),
  ],
  weather: {
    snow: { tissues: { "sun-cores": { share: 1, size: 1, material: "honey-locust-snow" }, "sun-lobes": { share: 1, size: 1, material: "honey-locust-snow" }, "shade-cores": { share: 1, size: 1 }, "shade-lobes": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; the fine sprays hold little.", de: "Schneegrate auf Ästen und Zweigen; die feinen Fächer halten wenig." } },
    drought: { tissues: { "sun-cores": { share: 1, size: 1, material: "honey-locust-leaf-dry" }, "sun-lobes": { share: 0.7, size: 0.9, material: "honey-locust-leaf-gold-pale" }, "shade-cores": { share: 1, size: 1, material: "honey-locust-leaf-dry" }, "shade-lobes": { share: 0.4, size: 0.9, material: "honey-locust-leaf-gold-deep" } }, parts: [], notes: { en: "Leaflets fold, yellow early and are shed from the inner crown.", de: "Die Fiedern falten sich, vergilben früh und fallen aus der inneren Krone." } },
    frost: { tissues: { "sun-cores": { share: 1, size: 0.9, material: "honey-locust-leaf-frost" }, "sun-lobes": { share: 0.5, size: 0.8, material: "honey-locust-leaf-frost" }, "shade-cores": { share: 1, size: 0.95, material: "honey-locust-leaf-frost" }, "shade-lobes": { share: 0.7, size: 0.9, material: "honey-locust-leaf-frost" } }, parts: [], notes: { en: "The late leaves usually escape frost; when caught, the young tufts brown and are replaced.", de: "Das späte Laub entgeht dem Frost meist; trifft er doch, bräunen die jungen Büschel und werden ersetzt." } },
  },
  swatches: swatches({
    "honey-locust-bark": ["sepia", "hull-deep", "shade", "tone-dark", "brown-black"],
    "honey-locust-bark-young": ["burnt-sienna", "hull", "shade", "tone-dark", "brown-black"],
    "honey-locust-leaf-sun": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "honey-locust-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "honey-locust-knob": ["burnt-sienna", "hull-deep", "shade", "black", "brown-black"],
    "honey-locust-bud": ["sap-green-pale", "holo", "grass", "white", "teal"],
    "honey-locust-leaf-young": ["sap-green-pale", "holo", "grass", "white", "mustard"],
    "honey-locust-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "honey-locust-leaf-green-gold": ["sap-green", "visor", "grass", "tone-dark", "teal"],
    "honey-locust-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "honey-locust-leaf-lemon": ["yellow-ochre-pale", "cyan", "sunflower", "white", "mustard"],
    "honey-locust-pod-tan": ["yellow-ochre", "hull-lift", "sunflower", "tone-light", "mustard-flat"],
    "honey-locust-pod-russet": ["burnt-sienna", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "honey-locust-leaf-gold": ["yellow-ochre", "cyan", "sunflower", "white", "mustard-flat"],
    "honey-locust-leaf-gold-pale": ["yellow-ochre-pale", "glow", "sunflower", "white", "mustard"],
    "honey-locust-leaf-gold-deep": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "honey-locust-leaf-dry": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "honey-locust-leaf-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "honey-locust-flower": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "honey-locust-flower-spent": ["yellow-ochre-pale", "hull-lift", "shade", "tone-light", "mustard"],
    "honey-locust-pod-green": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "honey-locust-pod": ["sepia", "magenta", "cherry", "black", "burnt-orange"],
    "honey-locust-stalk": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "honey-locust-litter": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "honey-locust-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
for (const s of SCALES) { const hanging = loose(plant.levels[s].wood, twigs[s]); console.log(`1:${s} loose twigs ${hanging.length}`, hanging.slice(0, 8).join(" | ")); }
