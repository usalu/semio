/** 🌳️ The seasons of the black locust (Robinia pseudoacacia): `node black-locust.ts [out.json]` writes `🗂️catalog/🌳️vegetation/black-locust/🍂️season/🔣️.json`.
 *
 * Winter habit after the sources named in `../../report-m06.md`: an open, irregular crown of crooked limbs; brittle, angular, red-brown shoots that zigzag from node to node without an end bud, paired spines at the nodes, buds sunk under the leaf scars; flat brown pods that hang in bunches into the next spring. Leaves late, white racemes with the young leaves, little autumn colour, leaflets fall singly and the stalks stay for days.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./common.ts — crooked wood, stalks, spines
 * @see ../f05/lib.ts — drifts of fallen leaves
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { blossom, buds, census, ends, fruit, grow, leaves, litter, look, nodes, outline, part, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Twig } from "../kit/🟦️.ts";
import { drifts, emergent, stalked } from "../f05/lib.ts";
import { skinSites } from "../f02/lib.ts";
import { crooked, loose, spines, stalks, swatches } from "./common.ts";
import { shapeIds } from "../q2/lib.ts";
import { withStyles } from "../f01/lib.ts";
import { meshes, woodOf } from "../r8/asset.ts";
import { dealtTo } from "../r8/crown.ts";
import { hanging, racemes } from "../r9b/locust.ts";
import { authored, limbs } from "./locust-wood.ts";
import { carriers } from "../f01/lib.ts";
import { furrows, skinSites as crownSkin, styleIds } from "../r2/lib.ts";

const plant = limbs.plant;

const habit: Habit = { seed: "robinia", spacingM: 0.5, stepM: 0.19, killM: 0.4, inertia: 0.5, light: 0.06, hostRadiusM: 0.13, tipRadiusM: 0.0065, maxLengthM: 3.4, reachM: 1.5, coneDeg: 78, turnDeg: 40, forkDeg: 64, slender: 24, lateralShare: 0.6, tip: "straight", lofts: 300, minLengthM: 0.35, sections: 10 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.82, stepM: 0.28, killM: 0.68, tipRadiusM: 0.0075, lofts: 140, minLengthM: 0.6 },
  200: { ...habit, spacingM: 1.0, stepM: 0.36, killM: 0.62, tipRadiusM: 0.015, lofts: 70, minLengthM: 0.7, reachM: 2 },
  500: { ...habit, spacingM: 1.5, stepM: 0.5, killM: 0.85, tipRadiusM: 0.0375, lofts: 26, minLengthM: 1.0, reachM: 2.6, hostRadiusM: 0.2 },
};
const kinks: Record<Scale, { everyM: number; kinkM: number }> = { 50: { everyM: 0.3, kinkM: 0.045 }, 100: { everyM: 0.42, kinkM: 0.065 }, 200: { everyM: 0.6, kinkM: 0.1 }, 500: { everyM: 0.9, kinkM: 0.16 } };
const sprung = Object.fromEntries(SCALES.map((s) => [s, crooked(grow(plant, s, habits[s]), { seed: "robinia", ...kinks[s], twistDeg: 35, wander: 0.3, stoutM: 0.035, roundM: 0.016 })])) as unknown as Record<Scale, Twig[]>;
const grown = Object.fromEntries(SCALES.map((s) => [s, s > 50 ? sprung[s] : [...sprung[s], ...carriers(plant, s, [...plant.levels[s].wood, ...sprung[s]], { seed: "robinia-carrier", deeper: 0.16, tipRadiusM: habits[s].tipRadiusM })]])) as unknown as Record<Scale, Twig[]>;
const shoots = {
  50: crooked(ends(plant, 50, grown[50], { seed: "robinia", phyllotaxis: "alternate", nodes: 2, everyM: 0.24, angleDeg: 52, lengthM: 0.36, radiusM: 0.005, lift: 0.08, keep: 0.22 }), { seed: "robinia-shoot", everyM: 0.09, kinkM: 0.022, wander: 0.2, most: 5, roots: true }),
  100: crooked(ends(plant, 100, grown[100], { seed: "robinia", phyllotaxis: "alternate", nodes: 1, everyM: 0.34, angleDeg: 52, lengthM: 0.5, radiusM: 0.0075, lift: 0.08, keep: 0.6 }), { seed: "robinia-shoot", everyM: 0.13, kinkM: 0.03, wander: 0.2, most: 5, roots: true }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const outer = Object.fromEntries(SCALES.map((s) => [s, s === 500 ? [] : emergent(plant, s, [...grown[s], ...shoots[s]], { seed: "robinia-out", from: 0.55, proudM: s === 50 ? 0.22 : s === 100 ? 0.28 : 0.4, mostM: s === 50 ? 0.95 : 1.2, radiusM: s === 50 ? 0.005 : s === 100 ? 0.01 : 0.02, droop: 0.25 })])) as unknown as Record<Scale, Twig[]>;
const own = woodOf("black-locust") as Record<50 | 100, Twig[]>;
const twigs = Object.fromEntries(SCALES.map((s) => [s, s <= 100 ? own[s as 50 | 100] : [...grown[s], ...shoots[s], ...outer[s]]])) as unknown as Record<Scale, Twig[]>;
const faces = (s: Scale, count: number): Site[] => take(crownSkin(plant, s, { seed: "face-raceme", each: s === 50 ? 34 : s === 100 ? 22 : 14, size: 1, sinkM: s === 50 ? 0.05 : 0.07, lowest: -0.85, pick: (m) => m.id.startsWith("cl-l") || m.id.startsWith("cl-top") }), count, "chance", { seed: "face" });
const hangs = (s: Scale, count: number, seed: string): Site[] => s <= 100 ? take(hanging(plant, own[s as 50 | 100], s as 50 | 100), count, "chance", { seed }) : take([...tips(plant, outer[s]), ...nodes(plant, outer[s], { everyM: 0.12, phyllotaxis: "alternate", angleDeg: 58, lastM: s === 50 ? 0.2 : 0.3 })], count, "chance", { seed });

const wood = { material: "locust-bark-young", tone: 0.36, prefix: "twig" };
const thorn = { material: "locust-spine", tone: 0.25 };
const silver = { material: "locust-bud", tone: 0.7 };
const young = { material: "locust-leaf-young", tone: 0.7 };
const white = { material: "locust-flower", tone: 0.93 };
const pod = { material: "locust-pod", tone: 0.3 };
const stalk = { material: "locust-stalk", tone: 0.6 };
const fallen = { material: "locust-litter", tone: 0.66 };
const cold = { material: "locust-snow", tone: 0.96 };

const axils = (s: Scale, everyM: number, lastM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 58, lastM, from: 0.15, to: 0.95 });
const leaf = outline({ kind: "pinnate", lengthM: 0.28, widthM: 0.13, leaflets: 9, stalk: 0.12 });
const leafCoarse = outline({ kind: "pinnate", lengthM: 0.36, widthM: 0.15, leaflets: 7, stalk: 0.14 });

const old = (s: Scale) => { const at = authored.levels[s].wood.filter((w) => !w.id.startsWith("root")).map((w) => w.id); return plant.levels[s].wood.filter((w) => w.id.startsWith("limb-") && ["trunk", "ld1"].includes(at[Number(w.id.slice(5)) - 1]!)); };

const parts = [
  part("limbs", { en: "Crooked limbs in place of the straight ones of the asset", de: "Krumme Äste anstelle der geraden des Assets" }, "base", 0, limbs.solids, { en: "Every limb and side branch of the asset on its own bone and between its own ends, bowed by up to 22 cm and bent every 1.1 m (1:50, 1:100), 1.3 m (1:200) and 1.6 m (1:500): limbs are sinuous, only the shoots zigzag. The leader stays the authored one.", de: "Jeder Ast und Seitenast des Assets auf seinem eigenen Knochen und zwischen seinen eigenen Enden, um bis zu 22 cm gebogen und alle 1,1 m (1:50, 1:100), 1,3 m (1:200) und 1,6 m (1:500) abgewinkelt: Äste sind geschwungen, nur die Triebe laufen im Zickzack. Der Leittrieb bleibt der gezeichnete." }, "limb-bark"),
  part("furrows", { en: "Deep, interlacing furrows of the bark", de: "Tiefe, netzartig verflochtene Borkenfurchen" }, "base", 0, {
    50: furrows(plant, old(50), { material: "locust-furrow", tone: 0.18, prefix: "furrow", count: 10, ribM: 0.017, everyM: 0.34 }),
    100: furrows(plant, old(100), { material: "locust-furrow", tone: 0.18, prefix: "furrow", count: 8, ribM: 0.028, everyM: 0.6 }),
  }, { en: "Dark ribs that wander up the bole and the lowest leader piece and meet their neighbours, half sunk in the bark: ten of 3.4 cm at 1:50, eight of 5.6 cm at 1:100; coarser scales: below the printable feature.", de: "Dunkle Rippen, die am Schaft und am untersten Stück des Leittriebs hinaufwandern und ihre Nachbarn treffen, halb in die Borke gesenkt: zehn mit 3,4 cm bei 1:50, acht mit 5,6 cm bei 1:100; gröbere Maßstäbe: unter der druckbaren Größe." }),
  part("twigs", { en: "Crooked limbs and zigzag shoots", de: "Krumme Äste und zickzackförmige Triebe" }, "base", 120, {
    50: twigSolids(plant, twigs[50], wood, false),
    100: twigSolids(plant, twigs[100], wood, false),
    200: twigSolids(plant, twigs[200], wood, false),
    500: twigSolids(plant, twigs[500], wood, false),
  }, { en: "At 1:50 to 1:200 the shoots that end near the face of a leaf cluster run on until they stand 20 to 40 cm clear of it: they carry racemes and pods in front of the leaves. 1:50: limbs of three orders kinked every 30 cm and the alternate end shoots, 10 mm thick at the ends, kinked at every node; 1:100: the same limbs kinked every 42 cm with one end shoot each at 20 mm; 1:200: leaders and one order of side limbs at 40 mm; 1:500: the crooked leaders alone at 100 mm, which close the bare outline.", de: "Von 1:50 bis 1:200 laufen die Triebe, die nahe der Oberfläche eines Laubbüschels enden, weiter, bis sie 20 bis 40 cm frei davor stehen: Sie tragen Trauben und Hülsen vor dem Laub. 1:50: Äste dreier Ordnungen, alle 30 cm geknickt, und die wechselständigen Endtriebe, an den Enden 10 mm stark, an jedem Knoten geknickt; 1:100: dieselben Äste, alle 42 cm geknickt, mit je einem Endtrieb von 20 mm; 1:200: Leitäste und eine Ordnung Seitenäste mit 40 mm; 1:500: nur die krummen Leitäste mit 100 mm, die den kahlen Umriss schliessen." }, "limb-bark"),
  part("spines", { en: "Paired spines at the nodes of young shoots", de: "Paarige Dornen an den Knoten junger Triebe" }, "base", 0.05, {
    50: spines(plant, take(nodes(plant, own[50].filter((t) => t.order > 2), { everyM: 0.1, phyllotaxis: "alternate", angleDeg: 80, from: 0.2, to: 0.9 }), 50, "exposure"), { ...thorn, prefix: "spine", lengthM: 0.016, radiusM: 0.0022 }),
  }, { en: "1:50: the two stipular spines of a node as one spindle of 2 by 16 mm through the shoot, on the 50 most exposed nodes; coarser scales: below the printable feature.", de: "1:50: die zwei Nebenblattdornen eines Knotens als eine Spindel von 2 mal 16 mm durch den Trieb, an den 50 freiesten Knoten; gröbere Massstäbe: unter der druckbaren Grösse." }),
  part("buds", { en: "Silvery-hairy tufts of the breaking buds", de: "Silbrig behaarte Büschel der aufbrechenden Knospen" }, "base", 0.2, {
    50: buds(plant, 50, take(axils(50, 0.1, 0.45), 60, "exposure"), { ...silver, prefix: "bud", lengthM: 0.014, widthM: 0.0105 }),
  }, { en: "1:50: the buds are sunk under the leaf scars in winter and appear only when they break, as tufts drawn 14 by 10.5 mm at the nodes of the outer shoots; coarser scales: below the printable feature.", de: "1:50: Die Knospen liegen im Winter unter den Blattnarben verborgen und erscheinen erst beim Aufbrechen, als 14 mal 10,5 mm gezeichnete Büschel an den Knoten der äusseren Triebe; gröbere Massstäbe: unter der druckbaren Grösse." }),
  part("leaf-tufts", { en: "Pinnate leaves at the shoot ends", de: "Fiederblätter an den Triebenden" }, "base", 26, {
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 90, "exposure"), { ...young, prefix: "tuft", form: "mass", flowerM: 0.2, lengthM: 0.4, widthM: 0.26, hang: 0.1 }),
  }, { en: "1:50: four alternate leaves of 28 cm at the 70 most exposed shoot ends, as sheets with the outline of nine leaflets (the 7 to 19 of the species drawn as nine broader ones, so that the blade prints as a leaf and not as a tangle of lines); 1:100: three leaves with seven broad leaflets; 1:200: one mass of 40 cm; 1:500: the crown masses of the plant alone carry the leaves.", de: "1:50: vier wechselständige Blätter von 28 cm an den 70 freiesten Triebenden, als Blätter mit dem Umriss von neun Fiedern (die 7 bis 19 der Art als neun breitere gezeichnet, damit die Spreite als Blatt und nicht als Liniengewirr druckt); 1:100: drei Blätter mit sieben breiten Fiedern; 1:200: eine Masse von 40 cm; 1:500: allein die Kronenmassen der Pflanze tragen das Laub." }, "leaf-sun"),
  part("flush", { en: "Tufts of folded young leaves at the nodes", de: "Büschel gefalteter junger Blätter an den Knoten" }, "base", 14, {
    200: blossom(plant, 200, take(axils(200, 0.4, 1.2), 90, "chance", { least: 0.1, seed: "flush" }), { ...young, prefix: "flush", form: "mass", flowerM: 0.16, lengthM: 0.36, widthM: 0.22, hang: 0.2 }),
  }, { en: "1:50: the young leaf with its folded leaflets is a closed tuft, drawn as one body of 25 by 15 cm (the three or four leaves of a node together) at 160 nodes of the outer 80 cm of the shoots; it grows from a third, is lost in the crown masses when these close and is what stays last when the leaflets fall; 1:100: 170 tufts of 24 cm; 1:200: 90 of 36 cm; 1:500: below the printable feature.", de: "1:50: Das junge Blatt mit seinen gefalteten Fiedern ist ein geschlossenes Büschel, als ein Körper von 25 mal 15 cm (die drei oder vier Blätter eines Knotens zusammen) an 160 Knoten der äusseren 80 cm der Triebe gezeichnet; es wächst von einem Drittel an, geht in den Kronenmassen auf, wenn sich diese schliessen, und bleibt als Letztes, wenn die Fiedern fallen; 1:100: 170 Büschel von 24 cm; 1:200: 90 von 36 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("racemes", { en: "Hanging white flower racemes", de: "Hängende weisse Blütentrauben" }, "base", 22, {
    50: meshes(plant, { ...white, prefix: "raceme" }, racemes(hangs(50, 420, "raceme"), 50)),
    100: meshes(plant, { ...white, prefix: "raceme" }, racemes(hangs(100, 170, "raceme"), 100)),
    200: blossom(plant, 200, hangs(200, 70, "raceme"), { ...white, prefix: "raceme", form: "mass", flowerM: 0.09, lengthM: 0.34, widthM: 0.14, hang: 0.97 }),
  }, { en: "1:50: 90 racemes of 20 cm hanging plumb from the ends and nodes of the shoots that leave the leaf clusters (deep inside a cluster a raceme would never show), the 15 to 25 pea flowers of a raceme drawn as seven groups of 55 mm on a spiral about a rachis of 8 mm, which is its foot in the shoot; 1:100: up to 150 racemes, each one hanging mass of 22 by 8.5 cm; 1:200: up to 70 masses of 34 by 14 cm; 1:500: below the printable feature, the paler crown colour carries the blossom.", de: "1:50: 90 Trauben von 20 cm, lotrecht an den Enden und Knoten der Triebe hängend, die aus den Laubbüscheln treten (tief im Büschel wäre eine Traube nie zu sehen), die 15 bis 25 Schmetterlingsblüten einer Traube als sieben Gruppen von 55 mm auf einer Spirale um eine Spindel von 8 mm gezeichnet, die ihr Fuss im Trieb ist; 1:100: bis zu 150 Trauben, jede eine hängende Masse von 22 mal 8,5 cm; 1:200: bis zu 70 Massen von 34 mal 14 cm; 1:500: unter der druckbaren Grösse, die hellere Kronenfarbe trägt die Blüte." }, "racemes"),
  part("face-racemes", { en: "White racemes on the face of the leaf clusters", de: "Weisse Trauben auf der Oberfläche der Laubbüschel" }, "base", 16, {
    200: blossom(plant, 200, faces(200, 140), { ...white, prefix: "face", form: "mass", flowerM: 0.12, lengthM: 0.5, widthM: 0.18, hang: 0.9 }),
  }, { en: "The racemes that hang out between the leaves all over a cluster, not only from the shoots at its rim. 1:50: 190 racemes, drawn 26 cm so that they print on a crown of 20 m, on the skin of the sun leaf masses wherever no other sun mass covers it, their foot 3 cm inside the mass, leaning out and down, six groups of flowers of 7.5 cm each; they come once the clusters have closed. 1:100: up to 110 masses of 22 by 9 cm; 1:200: up to 50 of 34 by 14 cm; 1:500: below the printable feature, the paler crown colour carries the blossom.", de: "Die Trauben, die überall an einem Büschel zwischen den Blättern heraushängen, nicht nur an den Trieben an seinem Rand. 1:50: 190 Trauben, 26 cm gezeichnet, damit sie auf einer Krone von 20 m drucken, auf der Haut der Sonnenlaub-Massen, wo keine andere Sonnenmasse sie verdeckt, ihr Fuss 3 cm in der Masse, nach aussen und unten geneigt, je sechs Blütengruppen von 7,5 cm; sie kommen, sobald die Büschel geschlossen sind. 1:100: bis zu 110 Massen von 22 mal 9 cm; 1:200: bis zu 50 von 34 mal 14 cm; 1:500: unter der druckbaren Grösse, die hellere Kronenfarbe trägt die Blüte." }, "racemes"),
  part("pods", { en: "Bunches of flat pods", de: "Büschel flacher Hülsen" }, "base", 9, {
    50: fruit(plant, 50, hangs(50, 120, "pod"), { ...pod, prefix: "pod", form: "pod", sizeM: 0.24, widthM: 0.05, count: 5, stalkM: 0.02, hang: 0.9, spreadDeg: 24 }),
    100: fruit(plant, 100, hangs(100, 100, "pod"), { ...pod, prefix: "pod", form: "mass", sizeM: 0.3, widthM: 0.14, stalkM: 0, hang: 0.9 }),
    200: fruit(plant, 200, hangs(200, 50, "pod"), { ...pod, prefix: "pod", form: "mass", sizeM: 0.2, widthM: 0.09, stalkM: 0, hang: 0.9 }),
  }, { en: "1:50: 120 bunches of five flat pods of 10 cm by 18 mm hanging from the shoots that leave the leaf clusters, where racemes hung; 1:100: up to 100 bunches, each one hanging mass of 13 by 6 cm; 1:200: up to 50 masses of 20 by 9 cm; 1:500: below the printable feature.", de: "1:50: 120 Büschel aus fünf flachen Hülsen von 10 cm mal 18 mm, die an den Trieben hängen, die aus den Laubbüscheln treten, wo Trauben hingen; 1:100: bis zu 100 Büschel, jedes eine hängende Masse von 13 mal 6 cm; 1:200: bis zu 50 Massen von 20 mal 9 cm; 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("stalks", { en: "Bare leaf stalks after the leaflets have fallen", de: "Kahle Blattspindeln nach dem Fall der Fiedern" }, "base", 1.2, {
    50: stalks(plant, take(axils(50, 0.09, 0.5), 90, "chance", { least: 0.15, seed: "stalk" }), { ...stalk, prefix: "stalk", lengthM: 0.2, radiusM: 0.0016, droop: 0.4 }),
    100: stalks(plant, take(axils(100, 0.15, 0.5), 70, "chance", { least: 0.15, seed: "stalk" }), { ...stalk, prefix: "stalk", lengthM: 0.24, radiusM: 0.003, droop: 0.4 }),
  }, { en: "1:50: 90 bare stalks of 20 cm as hairlines at the nodes of the outer shoots; 1:100: 70 of them; 1:200 and 1:500: below the printable feature.", de: "1:50: 90 kahle Spindeln von 20 cm als Haarlinien an den Knoten der äusseren Triebe; 1:100: 70 davon; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("litter", { en: "Fallen leaflets under the crown", de: "Abgefallene Fiederblättchen unter der Krone" }, "centre", 16, {
    50: drifts(plant, 50, { ...fallen, prefix: "litter", radiusM: 7, drifts: 5, rings: 7, leafM: 0.045, widthM: 0.024, density: 0.8 }),
    100: drifts(plant, 100, { ...fallen, prefix: "litter", radiusM: 7, drifts: 4, rings: 5, leafM: 0.06, widthM: 0.032, density: 0.7 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 6, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 6.2, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: five overlapping drifts of oval leaflets of 45 by 24 mm, each strewn in small arcs of a few leaflets, so that no circle about the trunk shows; 1:100: four drifts, the leaflets drawn 6 by 3 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: fünf sich überlappende Wehen ovaler Fiederblättchen von 45 mal 24 mm, jede in kleinen Bögen aus wenigen Blättchen gestreut, damit sich kein Kreis um den Stamm abzeichnet; 1:100: vier Wehen, die Blättchen 6 mal 3 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 150, {
    50: snow(plant, 50, { ...cold, prefix: "snow", on: [...plant.levels[50].wood, ...own[50]], depthM: 0.09, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...cold, prefix: "snow", on: [...plant.levels[100].wood, ...own[100]], depthM: 0.1, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...cold, prefix: "snow", on: [...plant.levels[200].wood, ...grown[200]], depthM: 0.12, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...cold, prefix: "snow", on: [...plant.levels[500].wood, ...grown[500]], depthM: 0.16, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 9 cm on every stretch of limb and branch from 22 mm that rises less than 50 degrees; 1:100: 10 cm on wood from 28 mm; 1:200: 12 cm on wood from 6 cm; 1:500: 16 cm on the limbs from 12 cm.", de: "1:50: ein 9 cm hoher Grat auf jedem Abschnitt von Ast und Zweig ab 22 mm, der flacher als 50 Grad steigt; 1:100: 10 cm auf Holz ab 28 mm; 1:200: 12 cm auf Holz ab 6 cm; 1:500: 16 cm auf den Ästen ab 12 cm." }),
];

const hidden = { racemes: look(0), "straight-limbs": look(0) };
type L = ReturnType<typeof look>;
const GROUPS = ["a", "b", "c"] as const;
const AUTUMN = ["locust-leaf-autumn-pale", "locust-leaf-autumn", "locust-leaf-autumn-green"] as const;
const G = "locust-leaf-late", YG = "locust-leaf-autumn-green", LIME = "locust-leaf-lime", Y = "locust-leaf-autumn", PALE = "locust-leaf-autumn-pale";
const TURN_LOBES = [[G, YG, LIME, Y, PALE], [G, G, YG, LIME, Y], [G, G, G, "locust-leaf-turning", YG]] as const;
const TURN_MAINS = [[G, G, YG, LIME, Y, PALE], [G, G, G, YG, LIME, Y], [G, G, G, G, "locust-leaf-turning", YG]] as const;
const FALLING = [[PALE, PALE], [Y, PALE, PALE], [YG, LIME, Y]] as const;
const POD_RIPENING = ["locust-pod-green", "locust-pod-yellow", "locust-pod-russet", "locust-pod"] as const;
const FALL = ["locust-leaf-autumn-pale", "locust-leaf-autumn-pale", "locust-leaf-autumn"] as const;
const crown = (mains: readonly [L, L, L], lobes: readonly [L, L, L], shade: L) => ({ ...Object.fromEntries(GROUPS.flatMap((g, k) => [[`sun-mains-${g}`, mains[k]!], [`sun-lobes-${g}`, lobes[k]!]])), "shade-leaves": shade, ...hidden });
const all = (sun: L, shade: L) => crown([sun, sun, sun], [sun, sun, sun], shade);
const bare = all(look(0), look(0));
const LEAVES = ["sun-lobes-a", "sun-mains-a", "sun-lobes-b", "sun-mains-b", "sun-lobes-c", "sun-mains-c"];
const season: Season = {
  asset: "black-locust",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the wood of the asset into its leaf clusters, crooked node by node, and tuned by eye against descriptions of Robinia pseudoacacia in winter, flower and fruit (sources in the ticket report). The racemes of the asset stand upright inside the leaf clusters in every pose but its flowering one; they are hidden and replaced by racemes that hang from the grown shoots.", de: "Teile mit dem Jahreszeiten-Baukasten aus dem Holz des Assets in seine Laubbüschel gewachsen, Knoten für Knoten geknickt und nach Augenmass an Beschreibungen von Robinia pseudoacacia im Winter, in Blüte und Frucht abgestimmt (Quellen im Ticketbericht). Die Trauben des Assets stehen in jeder Pose ausser der Blütenpose aufrecht in den Laubbüscheln; sie sind ausgeblendet und durch Trauben ersetzt, die an den gewachsenen Trieben hängen." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A black locust (Robinia pseudoacacia) of about 50 years, 20 m high: a leaning bole with deeply furrowed, interlacing bark forks at 4.7 m into a sinuous leader and a steep co-dominant limb; crooked limbs and zigzag shoots carry an open, irregular crown about 13 m wide with sky between its clusters.", de: "Eine Robinie (Robinia pseudoacacia) von etwa 50 Jahren, 20 m hoch: Ein geneigter Stamm mit tief gefurchter, netzartig verflochtener Borke gabelt sich in 4,7 m in einen gewundenen Leittrieb und einen steilen gleichrangigen Ast; krumme Äste und zickzackförmige Triebe tragen eine offene, unregelmässige Krone von etwa 13 m Breite mit Himmel zwischen den Büscheln." },
  materials: [
    tint("locust-furrow", { en: "Shade in the furrows of the bark", de: "Schatten in den Borkenfurchen" }, "#4b4139", { emissivity: 0.95 }),
    tint("locust-spine", { en: "Dark red-brown spines", de: "Dunkel rotbraune Dornen" }, "#553a30", { emissivity: 0.95 }),
    tint("locust-bud", { en: "Silvery-hairy breaking buds", de: "Silbrig behaarte, aufbrechende Knospen" }, "#b5b29c"),
    tint("locust-leaf-young", { en: "Folded pale yellow-green young leaflets", de: "Gefaltete, blass gelbgrüne junge Fiedern" }, "#b7c56c"),
    tint("locust-leaf-fresh", { en: "Fresh light green leaflets", de: "Frische, hellgrüne Fiedern" }, "#8fae62"),
    tint("locust-leaf-bloom", { en: "Fresh leaves veiled by white racemes", de: "Frisches Laub, von weissen Trauben überschleiert" }, "#b4c990"),
    tint("locust-leaf-late", { en: "Dull late-summer leaflets", de: "Stumpfe Spätsommerfiedern" }, "#62794d"),
    tint("locust-leaf-autumn", { en: "Dull yellow autumn leaflets", de: "Stumpf gelbe Herbstfiedern" }, "#c6b452"),
    tint("locust-leaf-autumn-green", { en: "Dull yellow-green autumn leaflets", de: "Stumpf gelbgrüne Herbstfiedern" }, "#98a352"),
    tint("locust-leaf-turning", { en: "Dull green leaflets with a first yellow cast", de: "Stumpf grüne Fiedern mit erstem Gelbstich" }, "#7d9150"),
    tint("locust-leaf-lime", { en: "Greenish yellow leaflets", de: "Grünlich gelbe Fiedern" }, "#b3b352"),
    tint("locust-pod-yellow", { en: "Pods yellowing from green", de: "Hülsen, die aus dem Grün vergilben" }, "#b9ac5e"),
    tint("locust-pod-russet", { en: "Pods flushed russet", de: "Rostrot überlaufene Hülsen" }, "#a66c42"),
    tint("locust-leaf-autumn-pale", { en: "Pale yellow autumn leaflets about to fall", de: "Blassgelbe Herbstfiedern kurz vor dem Fall" }, "#d3c672"),
    tint("locust-leaf-dry", { en: "Folded, yellowing leaflets in drought", de: "Gefaltete, vergilbende Fiedern bei Trockenheit" }, "#a39f5c"),
    tint("locust-leaf-frost", { en: "Young leaves blackened by late frost", de: "Vom Spätfrost geschwärztes junges Laub" }, "#5a5139"),
    tint("locust-raceme-bud", { en: "Green-white raceme in bud", de: "Grünweisse Traube in Knospe" }, "#cfd6ae"),
    tint("locust-raceme-spent", { en: "Spent, browning racemes", de: "Verblühte, bräunende Trauben" }, "#c2b48c"),
    tint("locust-pod-green", { en: "Flat green pods", de: "Flache grüne Hülsen" }, "#a3b26a"),
    tint("locust-pod", { en: "Red-brown ripe pods", de: "Rotbraune reife Hülsen" }, "#7a4c37"),
    tint("locust-pod-old", { en: "Dark brown weathered pods", de: "Dunkelbraune, verwitterte Hülsen" }, "#54402f"),
    tint("locust-stalk", { en: "Straw-yellow bare leaf stalks", de: "Strohgelbe kahle Blattspindeln" }, "#b3a366"),
    tint("locust-litter", { en: "Fallen leaflets, yellow to pale brown", de: "Gefallene Fiedern, gelb bis hellbraun" }, "#bba95a"),
    tint("locust-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "locust-bark": "#6d6357", "locust-bark-young": "#6f5a4a", "locust-wood": "#b8a260", "locust-leaf-sun": "#62895a", "locust-leaf-shade": "#4b6e49", "locust-flower": "#f3f0e4" },
  tissues: [
    ...withStyles(plant, dealtTo(plant, "locust-leaf-sun", { en: "Leafy shoot ends", de: "Belaubte Triebenden" }, LEAVES, { regions: ["leaf-sun"] }), LEAVES),
    { id: "shade-leaves", title: { en: "Shade leaf masses along the leader", de: "Schattenlaub-Massen am Leittrieb" }, materials: ["locust-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "straight-limbs", title: { en: "Straight stem and limbs of the asset, replaced by crooked ones", de: "Gerader Stamm und gerade Äste des Assets, durch krumme ersetzt" }, materials: ["locust-bark", "locust-bark-young", "locust-wood"], ids: [...new Set([...limbs.hidden, ...styleIds(plant, (solid) => (solid.material.startsWith("locust-bark") || solid.material === "locust-wood") && !/^(foot|root|bark-cut-root)/u.test(solid.id))])], strokes: shapeIds(authored, (shape) => /^(trunk|ld\d|l\d|side-|fol-)/u.test(shape.id) && !shape.id.endsWith("-sun")), pivot: "base" },
    { id: "racemes", title: { en: "Upright racemes of the asset, replaced by hanging ones", de: "Aufrechte Trauben des Assets, durch hängende ersetzt" }, materials: ["locust-flower"], regions: ["racemes"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { limbs: look(1), furrows: look(1), twigs: look(1), spines: look(1), pods: look([0.6, 0.4], 1, ["locust-pod", "locust-pod-old"]), stalks: look([1, 0.3, 0, 0]), litter: look([1, 0.5, 0.1, 0]) }, { en: "Bare: crooked limbs, zigzag shoots with paired spines, dark pods thinning through the winter.", de: "Kahl: krumme Äste, Zickzacktriebe mit paarigen Dornen, dunkle Hülsen, die über den Winter weniger werden." }),
    stage(plant, "bud-swell", bare, { limbs: look(1), furrows: look(1), twigs: look(1), spines: look(1), pods: look([0.4, 0.3], 1, "locust-pod-old"), buds: look([0, 1], [0.6, 1]) }, { en: "Silvery tufts break from under the leaf scars; old pods remain.", de: "Silbrige Büschel brechen unter den Blattnarben hervor; alte Hülsen bleiben." }),
    stage(plant, "leaf-out", { ...crown([0, 1, 2].map((k) => look([0, 0.7 - 0.2 * k, 1, 1, 1], [0.2, 0.24, 0.3, 0.38, 0.46], ["locust-leaf-young", "locust-leaf-young", "locust-leaf-fresh"])) as [L, L, L], [0, 1, 2].map((k) => look([0, 0.6 - 0.2 * k, 0.9, 1, 1], [0.2, 0.24, 0.3, 0.38, 0.46], ["locust-leaf-young", "locust-leaf-young", "locust-leaf-fresh"])) as [L, L, L], look([0, 0.3, 0.8, 1, 1], [0.2, 0.24, 0.3, 0.38, 0.46], "locust-leaf-young")) }, { limbs: look(1), furrows: look(1), twigs: look(1), spines: look([1, 0.3]), pods: look([0.3, 0.12], 1, "locust-pod-old"), buds: look([1, 0.3, 0]), flush: look([0, 0.6, 1, 1], [0.7, 1], ["locust-bud", "locust-leaf-young"]), "leaf-tufts": look([0, 0.4, 1], [0.3, 0.7], ["locust-leaf-young", "locust-leaf-fresh"]), racemes: look([0, 0, 0.2, 0.5], [0.3, 0.3, 0.5, 0.7], ["locust-raceme-bud", "locust-flower"]) }, { en: "Late and sparse: tufts of folded, pale leaves along the outer shoots, no closed crown yet; green-white racemes hang out at the end, shoot after shoot.", de: "Spät und schütter: Büschel gefalteter, blasser Blätter an den äusseren Trieben, noch keine geschlossene Krone; am Ende hängen grünweisse Trauben aus, Trieb um Trieb." }),
    stage(plant, "flowering", all(look(1, [0.46, 0.54, 0.62, 0.72, 0.86], ["locust-leaf-fresh", "locust-leaf-fresh", "locust-leaf-sun"]), look(1, [0.46, 0.54, 0.62, 0.72, 0.86], "locust-leaf-fresh")), { limbs: look(1), furrows: look(1), twigs: look(1), spines: look([0.3, 0]), pods: look([0.12, 0], 1, "locust-pod-old"), flush: look([1, 0.5, 0, 0], 1, ["locust-leaf-young", "locust-leaf-fresh"]), "leaf-tufts": look(1, [0.7, 1], "locust-leaf-fresh"), racemes: look([0.5, 1, 1, 1, 0.8, 0.3], [0.7, 1, 1, 1, 1, 1], "locust-flower"), "face-racemes": look([0, 0, 0, 0.5, 1, 1, 1, 0.8, 0.3], 1, ["locust-raceme-bud", "locust-raceme-bud", "locust-flower", "locust-flower", "locust-flower"]) }, { en: "White racemes hang all over the face of the crown; behind them the leaf clusters grow from the limb ends outwards and close, pale with blossom. The racemes drop at the end.", de: "Weisse Trauben hängen über die ganze Oberfläche der Krone; dahinter wachsen die Laubbüschel von den Astenden nach aussen und schliessen sich, hell von der Blüte. Am Ende fallen die Trauben." }),
    stage(plant, "full-leaf", all(look(1, [0.86, 1, 1], ["locust-leaf-sun"]), look(1, [0.86, 1, 1], ["locust-leaf-fresh", "locust-leaf-shade"])), { limbs: look(1), furrows: look(1), twigs: look(1), "leaf-tufts": look([1, 0.7], 1, ["locust-leaf-fresh", "locust-leaf-sun"]), racemes: look([0.3, 0, 0], 1, ["locust-flower", "locust-raceme-spent"]), "face-racemes": look([0.3, 0, 0, 0, 0], 1, ["locust-flower", "locust-raceme-spent"]), pods: look([0, 1, 1], [0.3, 1], "locust-pod-green") }, { en: "The authored blue-green summer crown, feathered by leaves at the shoot ends; flat green pods grow.", de: "Die gezeichnete blaugrüne Sommerkrone, von Blättern an den Triebenden gefiedert; flache grüne Hülsen wachsen." }),
    stage(plant, "fruit-ripe", all(look(1, 1, ["locust-leaf-sun", "locust-leaf-late"]), look(1, 1, ["locust-leaf-shade", "locust-leaf-late"])), { limbs: look(1), furrows: look(1), twigs: look(1), "leaf-tufts": look(0.7, 1, ["locust-leaf-sun", "locust-leaf-late"]), pods: look(1, 1, POD_RIPENING) }, { en: "Pods turn red-brown against the duller green.", de: "Die Hülsen werden rotbraun vor dem stumpferen Grün." }),
    stage(plant, "autumn-colour", crown(TURN_MAINS.map((course) => look(1, 1, course)) as [L, L, L], TURN_LOBES.map((course) => look(1, 1, course)) as [L, L, L], look(1, 1, [G, G, "locust-leaf-turning", YG, Y])), { limbs: look(1), furrows: look(1), twigs: look(1), "leaf-tufts": look([0.7, 0.5], 1, [G, YG, LIME, Y]), flush: look([0, 0, 0.5], 1, "locust-leaf-autumn"), pods: look(1, 1, "locust-pod"), litter: look([0, 0.4]), stalks: look([0, 0.25]) }, { en: "Little colour: lobe by lobe dull yellow-green to yellow, the heart of every cluster stays greenest.", de: "Wenig Farbe: Lappen um Lappen stumpf gelbgrün bis gelb, das Herz jedes Büschels bleibt am grünsten." }),
    stage(plant, "leaf-fall", crown([0, 1, 2].map((k) => look([[0.9, 0.6, 0.3, 0.1, 0], [1, 0.8, 0.5, 0.2, 0], [1, 0.95, 0.7, 0.4, 0]][k]!, [1, 0.95, 0.9], FALLING[k]!)) as [L, L, L], [0, 1, 2].map((k) => look([[0.9, 0.5, 0.2, 0.05, 0], [1, 0.7, 0.4, 0.15, 0], [1, 0.9, 0.6, 0.3, 0]][k]!, [1, 0.95, 0.9], FALLING[k]!)) as [L, L, L], look([1, 0.7, 0.4, 0.1, 0], [1, 0.95, 0.9], "locust-leaf-autumn")), { limbs: look(1), furrows: look(1), twigs: look(1), "leaf-tufts": look([0.5, 0.3, 0], 1, "locust-leaf-autumn"), flush: look([0.5, 0.9, 0.9, 0.5, 0], [1, 0.8], ["locust-leaf-autumn", "locust-leaf-autumn-pale"]), pods: look([1, 0.6], 1, "locust-pod"), litter: look([0.4, 1]), stalks: look([0.25, 1]), spines: look([0, 1]) }, { en: "Leaflets rain down singly: the outer lobes of the clusters go first, the hearts shrink back to the limb ends, yellow tufts stay last on the shoots; bare stalks and brown pods remain.", de: "Die Fiedern rieseln einzeln: Die Aussenlappen der Büschel gehen zuerst, die Herzen ziehen sich zu den Astenden zurück, gelbe Tuffs bleiben zuletzt an den Trieben; kahle Spindeln und braune Hülsen bleiben." }),
  ],
  weather: {
    snow: { tissues: { ...Object.fromEntries(GROUPS.flatMap((g) => [[`sun-mains-${g}`, { share: 1, size: 1, material: "locust-snow" }], [`sun-lobes-${g}`, { share: 1, size: 1, material: "locust-snow" }]])), "shade-leaves": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: { ...Object.fromEntries(GROUPS.flatMap((g, k) => [[`sun-mains-${g}`, { share: 1, size: 1, material: k === 0 ? "locust-leaf-autumn-pale" : "locust-leaf-dry" }], [`sun-lobes-${g}`, { share: [0.4, 0.7, 1][k]!, size: 1, material: k === 0 ? "locust-leaf-autumn-pale" : "locust-leaf-dry" }]])), "shade-leaves": { share: 0.6, size: 0.9, material: "locust-leaf-dry" } }, parts: [], notes: { en: "Leaflets fold upright, yellow and are shed early, the inner crown and single lobes of the clusters first.", de: "Die Fiedern klappen hoch, vergilben und fallen früh, die innere Krone und einzelne Lappen der Büschel zuerst." } },
    frost: { tissues: { ...Object.fromEntries(GROUPS.flatMap((g, k) => [[`sun-mains-${g}`, { share: 1, size: 0.9, material: "locust-leaf-frost" }], [`sun-lobes-${g}`, { share: [0.5, 0.7, 0.6][k]!, size: 1, material: "locust-leaf-frost" }]])), "shade-leaves": { share: 0.8, size: 0.9, material: "locust-leaf-frost" } }, parts: [], notes: { en: "A late frost blackens the young leaves and racemes; the tree flushes again weeks later.", de: "Spätfrost schwärzt junges Laub und Trauben; der Baum treibt Wochen später neu aus." } },
  },
  swatches: swatches({
    "locust-furrow": ["sepia", "hull-deep", "ink", "black", "brown-black"],
    "locust-bark": ["sepia", "hull-deep", "shade", "tone-dark", "brown-black"],
    "locust-bark-young": ["sepia", "hull", "shade", "tone-dark", "brown-black"],
    "locust-leaf-sun": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "locust-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "locust-flower": ["paper", "glow", "cream", "white", "cream"],
    "locust-spine": ["sepia", "hull-deep", "ink", "black", "brown-black"],
    "locust-bud": ["neutral-tint-pale", "hull-lift", "cream", "white", "cream"],
    "locust-leaf-young": ["sap-green-pale", "holo", "grass", "white", "mustard"],
    "locust-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "locust-leaf-bloom": ["sap-green-pale", "glow", "cream", "white", "cream"],
    "locust-leaf-late": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "locust-leaf-autumn": ["yellow-ochre-pale", "cyan", "sunflower", "tone-light", "mustard"],
    "locust-leaf-autumn-green": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "locust-leaf-turning": ["sap-green", "visor", "grass", "tone-dark", "teal"],
    "locust-leaf-lime": ["sap-green-pale", "cyan", "sunflower", "tone-light", "mustard"],
    "locust-pod-yellow": ["yellow-ochre-pale", "holo", "sunflower", "tone-light", "mustard"],
    "locust-pod-russet": ["burnt-sienna-pale", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "locust-leaf-autumn-pale": ["yellow-ochre-pale", "glow", "sunflower", "white", "cream"],
    "locust-leaf-dry": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "locust-leaf-frost": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "locust-raceme-bud": ["sap-green-pale", "holo", "cream", "white", "cream"],
    "locust-raceme-spent": ["yellow-ochre-pale", "hull-lift", "shade", "tone-light", "mustard"],
    "locust-pod-green": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "locust-pod": ["burnt-sienna", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "locust-pod-old": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "locust-stalk": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "locust-litter": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard"],
    "locust-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
for (const s of SCALES) { const hanging = loose(plant.levels[s].wood, twigs[s]); console.log(`1:${s} loose twigs ${hanging.length}`, hanging.slice(0, 8).join(" | ")); }
