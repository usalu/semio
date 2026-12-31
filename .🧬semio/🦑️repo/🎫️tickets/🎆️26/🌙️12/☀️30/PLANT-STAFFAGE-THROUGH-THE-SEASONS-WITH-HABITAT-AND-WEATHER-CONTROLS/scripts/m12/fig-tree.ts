/** 🌳️ The seasons of the common fig (Ficus carica): `node fig-tree.ts [out.json]` writes `🗂️catalog/🌳️vegetation/fig-tree/🍂️season/🔣️.json`.
 *
 * Bare in winter: few, stout, smooth silver-grey shoots that turn up at the ends, each with a large pointed green end bud and pea-sized fig buds below it; brebas swell with the buds, yellow-green lobed leaves unfold in tufts at the shoot ends, the dense summer dome carries green figs in the leaf axils that ripen brown-violet, the leaves turn butter yellow and fall large and brown.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../../report-m12.md — sources and decisions
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, buds, census, ends, fruit, grow, leaves, litter, look, nodes, part, readPlant, SCALES, snow, stage, take, tint, tips, twigSolids, writeSeason, type Habit, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";
import { hanging, siteAt, sphere, surface, swatchTable } from "./common.ts";
import { branchPlaces, split } from "../r3/lib.ts";
import { bigLeaves, lighted, peaks, skin, spread } from "../r5/lib.ts";

const plant = readPlant("fig-tree");

const habit: Habit = { seed: "fig", spacingM: 0.5, stepM: 0.2, killM: 0.33, inertia: 0.72, light: 0.22, hostRadiusM: 0.09, tipRadiusM: 0.008, maxLengthM: 3, reachM: 1.8, coneDeg: 70, slender: 22, lateralShare: 0.66, reach: 0.88, tip: "upturned", tipLift: 0.16, tipShare: 0.5, lofts: 240, minLengthM: 0.4 };
const habits: Record<Scale, Habit> = {
  50: habit,
  100: { ...habit, spacingM: 0.7, stepM: 0.26, killM: 0.42, tipRadiusM: 0.0105, lofts: 120, minLengthM: 0.5, reachM: 2 },
  200: { ...habit, spacingM: 0.9, stepM: 0.3, killM: 0.5, tipRadiusM: 0.021, lofts: 60, minLengthM: 0.6, reachM: 2.4 },
  500: { ...habit, spacingM: 1, stepM: 0.35, killM: 0.45, tipRadiusM: 0.052, lofts: 24, minLengthM: 0.7, hostRadiusM: 0.2, reachM: 3 },
};
const grown = Object.fromEntries(SCALES.map((s) => [s, grow(plant, s, habits[s])])) as unknown as Record<Scale, Twig[]>;
const forked: Record<Scale, Twig[]> = {
  50: ends(plant, 50, grown[50], { seed: "fig", phyllotaxis: "alternate", nodes: 1, everyM: 0.22, angleDeg: 52, lengthM: 0.24, radiusM: 0.0075, lift: 0.35, keep: 0.5 }),
  100: ends(plant, 100, grown[100], { seed: "fig", phyllotaxis: "alternate", nodes: 1, everyM: 0.3, angleDeg: 52, lengthM: 0.36, radiusM: 0.0105, lift: 0.35, keep: 0.45 }),
  200: [],
  500: [],
};
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...grown[s], ...forked[s]]])) as unknown as Record<Scale, Twig[]>;

const grey = { material: "fig-tree-bark-young", tone: 0.5, prefix: "twig" };
const bud = { material: "fig-tree-bud", tone: 0.6, prefix: "bud" };
const breba = { material: "fig-tree-fig", tone: 0.5, prefix: "breba" };
const fig = { material: "fig-tree-fig", tone: 0.5 };
const young = { material: "fig-tree-leaf-young", tone: 0.7, prefix: "tuft" };
const fallen = { material: "fig-tree-litter", tone: 0.6, prefix: "litter" };
const white = { material: "fig-tree-snow", tone: 0.96, prefix: "snow" };

const sunk = (sites: readonly Site[], byM: number): Site[] => sites.map((site) => ({ ...site, p: add(site.p, [site.axis[0] * -byM, site.axis[1] * -byM, site.axis[2] * -byM]) }));
const below = (s: Scale, everyM: number, lastM: number) => nodes(plant, twigs[s], { everyM, phyllotaxis: "alternate", angleDeg: 70, lastM, from: 0.25, to: 0.94 });
/** 🍐️ Places for figs on the outside of the leaf clusters: from the heart of every cluster `each` directions that look out of the crown and level or downwards are followed to where they leave the cluster, so that a fig hangs at its face or lower rim, where it is seen, and not inside the leaves. */
function rim(scale: Scale, key: string, each: number): Site[] {
  const masses = plant.levels[scale].masses;
  const hearts = masses.filter((m) => m.id.endsWith("-core") || scale >= 200);
  return hearts.flatMap((heart) => {
    const name = heart.id.replace(/-core$/u, "");
    const own = masses.filter((m) => m.id === heart.id || m.id.startsWith(`${name}-l`));
    const away: Vec = [heart.centre[0] - plant.crown.centre[0], 0, heart.centre[2] - plant.crown.centre[2]];
    const kept = sphere(`${key}/${name}`, 40).filter((d) => d[1] < 0.2 && d[1] > -0.8 && d[0] * away[0] + d[2] * away[2] > -0.3 * Math.hypot(away[0], away[2])).slice(0, each);
    return kept.flatMap((d, i) => { const hit = surface(own, heart.centre, d); return hit === undefined ? [] : [siteAt(plant, `${key}/${name}/${i}`, add(hit.p, [d[0] * -0.045, d[1] * -0.045, d[2] * -0.045]), d, hit.mass.bone)]; });
  });
}

/** 🍃️ The blade of a fig leaf, stalk at the origin, tip at [`lengthM`, 0]: five broad lobes with round ends about a heart-shaped middle, narrow rounded bays between them (no maple points). */
const figBlade = (lengthM: number): [number, number][] => {
  const middle = lengthM * 0.42;
  const lobes = [[-118, 0.34], [-60, 0.5], [0, 0.58], [60, 0.5], [118, 0.34]] as const;
  const at = (deg: number, r: number): [number, number] => [Math.round((middle + lengthM * r * Math.cos((deg * Math.PI) / 180)) * 1e4) / 1e4, Math.round(lengthM * r * Math.sin((deg * Math.PI) / 180) * 1e4) / 1e4];
  const rim = lobes.flatMap(([deg, r], i) => [...[[-19, 0.66], [-15, 0.9], [-7, 0.99], [0, 1], [7, 0.99], [15, 0.9], [19, 0.66]].map(([turn, k]) => at(deg + turn! * (r < 0.4 ? 1.25 : 1), r * k!)), ...(i < 4 ? [at((deg + lobes[i + 1]![0]) / 2, 0.24)] : [])]);
  return [[0, lengthM * 0.012], ...[...rim].reverse(), [0, -lengthM * 0.012]] as [number, number][];
};
const LEAF = { 50: 0.48, 100: 0.64, 200: 0.95, 500: 0 } as const;
const small = (blade: readonly [number, number][]): [number, number][] => blade.map(([x, y]) => [Math.round(x * 1e3) / 1e3, Math.round(y * 1e3) / 1e3]);
const broad = small(figBlade(0.42));
const broadCoarse = small(figBlade(0.58));
const COUNTS = { 50: [300, 150, 130], 100: [130, 60, 50], 200: [50, 22, 18], 500: [0, 0, 0] } as const;
/** ☀️ The places of the large leaves: in the light, on the flanks, in the shade. */
const light = Object.fromEntries(SCALES.map((s) => { const all = skin(plant, plant.levels[s].masses, "broad", { 50: 26, 100: 12, 200: 9, 500: 0 }[s], 9999); const { lit, dim } = lighted(all, 0.42, -0.02); const rest = all.filter((x) => !lit.includes(x) && !dim.includes(x)); return [s, { lit: spread(lit, COUNTS[s][0]), mid: spread(rest, COUNTS[s][1]), dim: spread(dim, COUNTS[s][2]) }]; })) as Record<Scale, Record<"lit" | "mid" | "dim", Site[]>>;
const blades = (which: "lit" | "mid" | "dim", material: string, prefix: string, tone: number) => Object.fromEntries(SCALES.map((s) => [s, s === 500 ? [] : bigLeaves(plant, light[s][which], { material, tone, prefix, seed: prefix, blade: small(figBlade(LEAF[s])), middleM: LEAF[s] * 0.42, thickM: { 50: 0.02, 100: 0.03, 200: 0.05 }[s], hang: 0.5 })])) as unknown as Record<Scale, ReturnType<typeof bigLeaves>>;
const said = { en: "1:50: 580 leaves with five broad round lobes, up to 30 cm long in nature, drawn 48 cm so that the lobes print, on the whole face of the crown and over its outline, light above, dark below; 1:100: 240 drawn 64 cm; 1:200: 90 drawn 95 cm; 1:500: the clusters alone.", de: "1:50: 580 Blätter mit fünf breiten runden Lappen, in der Natur bis 30 cm lang, 48 cm gezeichnet, damit die Lappen drucken, auf der ganzen Kronenoberfläche und über ihrem Umriss, oben hell, unten dunkel; 1:100: 240, 64 cm gezeichnet; 1:200: 90, 95 cm gezeichnet; 1:500: allein die Ballen." };

/** 🫥️ The twigs stay in every stage by a sliver of their share: the closed crown hides them, and what hangs on a part finds its own twig only when that part is there all year. */
const parts = [
  part("dim-leaves", { en: "Large five-lobed leaves in the shade", de: "Grosse fünflappige Blätter im Schatten" }, "base", 8, blades("dim", "fig-tree-leaf-shade", "low-blade", 0.35), said, "leaf-shade"),
  part("flank-leaves", { en: "Large five-lobed leaves on the flanks", de: "Grosse fünflappige Blätter an den Flanken" }, "base", 8, blades("mid", "fig-tree-leaf-sun", "flank", 0.5), said, "leaf-sun"),
  part("broad-leaves", { en: "Large five-lobed leaves in the light", de: "Grosse fünflappige Blätter im Licht" }, "base", 16, blades("lit", "fig-tree-leaf-light", "broad", 0.6), said, "leaf-sun"),
  part("last-leaves", { en: "Yellow lobed leaves holding on at the shoots", de: "Gelbe gelappte Blätter, die sich an den Trieben halten" }, "base", 10, {
    50: leaves(plant, 50, branchPlaces(plant, twigs[50], { seed: "hold", everyM: 0.22, most: 190, from: 0.35 }), { material: "fig-tree-leaf-autumn", tone: 0.6, prefix: "hold", blade: broad, count: 2, stepDeg: 150, spreadDeg: 62, droop: 0.4 }),
    100: leaves(plant, 100, branchPlaces(plant, twigs[100], { seed: "hold", everyM: 0.36, most: 100, from: 0.35 }), { material: "fig-tree-leaf-autumn", tone: 0.6, prefix: "hold", blade: broadCoarse, count: 1, spreadDeg: 62, droop: 0.4 }),
  }, { en: "1:50: a pair of lobed leaves at 190 nodes of the outer shoots, shown when the crown opens; they drop one by one; 1:100: one at 100 nodes; coarser: the clusters alone.", de: "1:50: je ein Paar gelappter Blätter an 190 Knoten der äusseren Triebe, sichtbar, wenn sich die Krone öffnet; sie fallen einzeln; 1:100: eines an 100 Knoten; gröber: allein die Ballen." }, "leaf-sun"),
  part("twigs", { en: "Stout smooth shoots, turned up at the ends", de: "Dicke, glatte Triebe mit aufgebogenen Enden" }, "base", 60, {
    50: twigSolids(plant, twigs[50], grey),
    100: twigSolids(plant, twigs[100], grey),
    200: twigSolids(plant, twigs[200], grey),
    500: twigSolids(plant, twigs[500], grey),
  }, { en: "1:50: the few stout branches that fill the leaf clusters, ending 16 mm thick, with one short side shoot near half of the ends; 1:100: fewer, ending 21 mm thick; 1:200: the leaders of the clusters at 42 mm; 1:500: about twenty branches at 104 mm that close the outline of the bare crown.", de: "1:50: die wenigen dicken Äste, die die Laubballen füllen, mit 16 mm dicken Enden und einem kurzen Seitentrieb an der Hälfte der Enden; 1:100: weniger, mit 21 mm dicken Enden; 1:200: die Leittriebe der Ballen mit 42 mm; 1:500: etwa zwanzig Äste mit 104 mm, die den Umriss der kahlen Krone schliessen." }, "limb-bark"),
  part("buds", { en: "Pointed green end buds", de: "Spitze grüne Endknospen" }, "base", 0.5, {
    50: hanging(plant, 50, buds(plant, 50, tips(plant, twigs[50]), { ...bud, lengthM: 0.024, widthM: 0.0105 })),
    100: hanging(plant, 100, buds(plant, 100, tips(plant, twigs[100]), { ...bud, lengthM: 0.036, widthM: 0.021, enlarge: 2.2 })),
  }, { en: "1:50: the conical end bud of every shoot, 24 by 10.5 mm; 1:100: raised to 36 by 21 mm; 1:200 and 1:500: a bud of 2 cm lies below the printable 40 and 100 mm.", de: "1:50: die kegelförmige Endknospe jedes Triebs, 24 auf 10,5 mm; 1:100: auf 36 auf 21 mm angehoben; 1:200 und 1:500: eine Knospe von 2 cm liegt unter den druckbaren 40 und 100 mm." }),
  part("brebas", { en: "Brebas on last year's wood", de: "Blühfeigen (Brebas) am vorjährigen Holz" }, "base", 3, {
    50: hanging(plant, 50, fruit(plant, 50, take(below(50, 0.09, 0.2), 110, "chance", { least: 0.3, seed: "breba" }), { ...breba, form: "pome", sizeM: 0.04, widthM: 0.03, stalkM: 0.004, hang: 0.25 })),
    100: hanging(plant, 100, fruit(plant, 100, take(below(100, 0.14, 0.25), 60, "chance", { least: 0.3, seed: "breba" }), { ...breba, form: "mass", sizeM: 0.05, widthM: 0.04, stalkM: 0.004, hang: 0.25 })),
  }, { en: "1:50: a fig bud below about a hundred shoot ends, modelled as the full breba of 40 by 30 mm and shown at a third of that through the winter; 1:100: sixty, at 50 by 40 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: eine Fruchtanlage unter etwa hundert Triebenden, als ausgewachsene Breba von 40 auf 30 mm modelliert und über den Winter in einem Drittel davon gezeigt; 1:100: sechzig, mit 50 auf 40 mm; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("leaf-tufts", { en: "Lobed leaves at the shoot ends", de: "Gelappte Blätter an den Triebenden" }, "base", 25, {
    50: hanging(plant, 50, leaves(plant, 50, sunk(take(tips(plant, twigs[50]), 170, "exposure"), 0.03), { ...young, blade: figBlade(0.26), count: 4, spreadDeg: 58 })),
    100: hanging(plant, 100, leaves(plant, 100, sunk(take(tips(plant, twigs[100]), 90, "exposure"), 0.04), { ...young, blade: figBlade(0.34), count: 2, spreadDeg: 60 })),
    200: hanging(plant, 200, fruit(plant, 200, take(tips(plant, twigs[200]), 50, "exposure"), { ...young, form: "mass", sizeM: 0.36, widthM: 0.3, stalkM: 0, hang: 0 })),
    500: fruit(plant, 500, tips(plant, twigs[500]), { ...young, form: "mass", sizeM: 0.55, widthM: 0.45, stalkM: 0, hang: 0 }),
  }, { en: "1:50: four five-lobed leaves drawn 26 cm at the 170 most exposed shoot ends, as sheets with the true outline; 1:100: two three-lobed leaves drawn 34 cm; 1:200: one mass of 36 cm at fifty ends; 1:500: one mass of 55 cm on each of the twenty branch ends, so that the leafing crown is not bare.", de: "1:50: vier fünflappige Blätter, 26 cm gezeichnet, an den 170 freiesten Triebenden, als Blätter mit wahrem Umriss; 1:100: zwei dreilappige Blätter, 34 cm gezeichnet; 1:200: eine Masse von 36 cm an fünfzig Enden; 1:500: je eine Masse von 55 cm an den zwanzig Astenden, damit die austreibende Krone nicht kahl ist." }, "leaf-sun"),
  part("figs", { en: "Figs in the leaf axils of the new shoots", de: "Feigen in den Blattachseln der neuen Triebe" }, "base", 14, {
    50: hanging(plant, 50, fruit(plant, 50, rim(50, "fig", 2), { ...fig, prefix: "fig", form: "pome", sizeM: 0.06, widthM: 0.045, stalkM: 0.005, hang: 0.6 })),
    100: hanging(plant, 100, fruit(plant, 100, rim(100, "fig", 1), { ...fig, prefix: "fig", form: "mass", sizeM: 0.065, widthM: 0.048, stalkM: 0.005, hang: 0.6 })),
    200: hanging(plant, 200, fruit(plant, 200, take(rim(200, "fig", 1), 30, "chance", { seed: "fig" }), { ...fig, prefix: "fig", form: "mass", sizeM: 0.085, widthM: 0.065, stalkM: 0.005, hang: 0.6 })),
  }, { en: "1:50: two pear-shaped figs of 60 by 45 mm hanging at the face or lower rim of each of the 51 leaf clusters, where they are seen; 1:100: one a cluster, at 65 by 48 mm; 1:200: thirty, raised to 85 by 65 mm; 1:500: below the printable feature.", de: "1:50: je zwei birnenförmige Feigen von 60 auf 45 mm an der Aussenseite oder am unteren Rand jedes der 51 Laubballen, wo man sie sieht; 1:100: eine je Ballen, mit 65 auf 48 mm; 1:200: dreissig, auf 85 auf 65 mm angehoben; 1:500: unter der druckbaren Grösse." }),
  part("late-figs", { en: "Late figs that stay green", de: "Späte Feigen, die grün bleiben" }, "base", 6, {
    50: hanging(plant, 50, fruit(plant, 50, rim(50, "late", 1), { ...fig, prefix: "late", form: "pome", sizeM: 0.04, widthM: 0.031, stalkM: 0.004, hang: 0.4 })),
    100: hanging(plant, 100, fruit(plant, 100, take(rim(100, "late", 1), 30, "chance", { seed: "late" }), { ...fig, prefix: "late", form: "mass", sizeM: 0.05, widthM: 0.04, stalkM: 0.004, hang: 0.4 })),
  }, { en: "1:50: one smaller fig of 40 by 31 mm at the rim of every cluster; 1:100: thirty, at 50 by 40 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: je eine kleinere Feige von 40 auf 31 mm am Rand jedes Ballens; 1:100: dreissig, mit 50 auf 40 mm; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("litter", { en: "Large fallen leaves under the crown", de: "Grosses Falllaub unter der Krone" }, "centre", 18, {
    50: litter(plant, 50, { ...fallen, radiusM: 4.2, rings: 18, leafM: 0.2, widthM: 0.17, density: 0.22 }),
    100: litter(plant, 100, { ...fallen, radiusM: 4.2, rings: 10, leafM: 0.24, widthM: 0.2, density: 0.22 }),
    200: litter(plant, 200, { ...fallen, radiusM: 3.8, rings: 6, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, radiusM: 3.9, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 54 scattered arcs of leaves of 20 by 17 cm; 1:100: 30 arcs, 24 by 20 cm; 1:200: six patches; 1:500: one disc under the crown.", de: "1:50: 54 verstreute Bögen aus Blättern von 20 auf 17 cm; 1:100: 30 Bögen, 24 auf 20 cm; 1:200: sechs Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and shoots", de: "Schnee auf der Oberseite von Ästen und Trieben" }, "centre", 90, {
    50: snow(plant, 50, { ...white, on: [...plant.levels[50].wood.filter((w) => w.id !== "root-flare"), ...grown[50].filter((t) => t.order === 1)], depthM: 0.045, minRadiusM: 0.011 }),
    100: snow(plant, 100, { ...white, on: plant.levels[100].wood.filter((w) => w.id !== "root-flare"), depthM: 0.055, minRadiusM: 0.014 }),
    200: snow(plant, 200, { ...white, on: plant.levels[200].wood.filter((w) => w.id !== "root-flare"), depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...white, on: plant.levels[500].wood.filter((w) => w.id !== "root-flare"), depthM: 0.1, minRadiusM: 0.06 }),
  }, { en: "1:50: a ridge of 4.5 cm on every stretch of limb and leading shoot that rises less than 50 degrees; 1:100: on the wood of the plant; 1:200: on wood from 6 cm; 1:500: on the limbs from 12 cm.", de: "1:50: ein Grat von 4,5 cm auf jedem Abschnitt von Ast und Leittrieb, der flacher als 50 Grad steigt; 1:100: auf dem Holz der Pflanze; 1:200: auf Holz ab 6 cm; 1:500: auf den Ästen ab 12 cm." }),
];

const authored = (scale: Scale) => { const volume = plant.asset.volumes[`${scale}`]; return volume.status === "authored" ? volume.body : []; };
const clusters = (material: string): string[] => [...new Set(authored(50).filter((s) => s.material === material && s.id.endsWith("-core")).map((s) => s.id.slice(0, -"-core".length)))];
const marks = (material: string): string[] => clusters(material).map((c) => `${c}-mark`);
const leafIds = (material: string): string[] => [...clusters(material).flatMap((c) => [`${c}-l`, `${c}$`]), "m-"];
const coreIds = (material: string): string[] => clusters(material).map((c) => `${c}-core$`);
type M = string | readonly [string, string];
type C = number | readonly number[];
/** 👑️ The four leaf tissues of a stage: `leaves` and `hearts` are share and size of the leaf masses and of the closed heart of every cluster; the hearts take the colour of their leaves, because the drawn cluster shapes follow them. */
const crown = (leaves: readonly [C, C], hearts: readonly [C, C], sun?: M, shade?: M, late?: readonly [C, C]) => ({ "sun-leaves": look(...leaves, sun), "shade-leaves": look(...(late ?? leaves), shade ?? sun), "sun-cores": look(...hearts, sun), "shade-cores": look(...hearts, shade ?? sun) });
const bare = crown([0, 1], [0, 1]);

const season: Season = {
  asset: "fig-tree",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots grown with the season kit from the limbs of the asset into its leaf clusters, with buds, brebas, leaf tufts and figs on them; habit, sizes and colours after descriptions of Ficus carica (sources in the ticket report of modeller m12).", de: "Triebe mit dem Jahreszeiten-Baukasten aus den Ästen des Assets in seine Laubballen gewachsen, mit Knospen, Brebas, Blattbüscheln und Feigen daran; Wuchs, Masse und Farben nach Beschreibungen von Ficus carica (Quellen im Ticketbericht von Modellierer m12)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  summary: { en: "A mature common fig (Ficus carica) of 5.7 m on a low collar: six spreading, low main limbs around a short central stem carry large, lobed leaves in dense clusters that close in summer into one broad, rounded dome about 7.6 m across; bare in winter, with stout silver-grey shoots.", de: "Ein ausgewachsener Echter Feigenbaum (Ficus carica) von 5,7 m auf einem niedrigen Wurzelhals: sechs ausladende, tiefe Hauptäste um einen kurzen Mittelstamm tragen grosse, gelappte Blätter in dichten Ballen, die sich im Sommer zu einer breiten, runden Kuppel von etwa 7,6 m Durchmesser schliessen; im Winter kahl, mit dicken silbergrauen Trieben." },
  materials: [
    tint("fig-tree-leaf-light", { en: "Outer leaves in the light", de: "Äussere Blätter im Licht" }, "#6c8f4c"),
    tint("fig-tree-bud", { en: "Green pointed end buds", de: "Grüne spitze Endknospen" }, "#8fa35a", { solarAbsorptivity: 0.5 }),
    tint("fig-tree-leaf-young", { en: "Yellow-green unfolding fig leaves", de: "Gelbgrüne, sich entfaltende Feigenblätter" }, "#a8bb58", { solarAbsorptivity: 0.45 }),
    tint("fig-tree-leaf-fresh", { en: "Fresh green young fig leaves", de: "Frischgrüne junge Feigenblätter" }, "#7d9d47", { solarAbsorptivity: 0.5 }),
    tint("fig-tree-leaf-lime", { en: "Fig leaves paling to lime", de: "Zu Lindgrün verblassende Feigenblätter" }, "#8ea048", { solarAbsorptivity: 0.48 }),
    tint("fig-tree-leaf-pale", { en: "Pale yellow fig leaves, green along the veins", de: "Blassgelbe Feigenblätter, entlang der Adern noch grün" }, "#bdb85a", { solarAbsorptivity: 0.44 }),
    tint("fig-tree-leaf-autumn", { en: "Butter-yellow autumn fig leaves", de: "Buttergelbe herbstliche Feigenblätter" }, "#cdb659", { solarAbsorptivity: 0.42 }),
    tint("fig-tree-leaf-dull", { en: "Dull yellow-green inner fig leaves in autumn", de: "Matt gelbgrüne innere Feigenblätter im Herbst" }, "#98a355", { solarAbsorptivity: 0.48 }),
    tint("fig-tree-leaf-brown", { en: "Brown-yellow fig leaves about to fall", de: "Braungelbe Feigenblätter kurz vor dem Fall" }, "#ac8f4c", { solarAbsorptivity: 0.55 }),
    tint("fig-tree-leaf-dry", { en: "Drooping yellowed fig leaves in drought", de: "Schlaffe, vergilbte Feigenblätter bei Trockenheit" }, "#96a055", { solarAbsorptivity: 0.5 }),
    tint("fig-tree-leaf-frost", { en: "Fig leaves blackened by frost", de: "Vom Frost geschwärzte Feigenblätter" }, "#3f3b2c", { solarAbsorptivity: 0.8 }),
    tint("fig-tree-fig", { en: "Hard green figs", de: "Harte grüne Feigen" }, "#7b9a4b", { solarAbsorptivity: 0.6 }),
    tint("fig-tree-fig-ripe", { en: "Soft brown-violet ripe figs", de: "Weiche braunviolette reife Feigen" }, "#5e3c4c", { solarAbsorptivity: 0.8 }),
    tint("fig-tree-fig-late", { en: "Yellow-green late figs", de: "Gelbgrüne späte Feigen" }, "#9ba653", { solarAbsorptivity: 0.55 }),
    tint("fig-tree-fig-dry", { en: "Shrivelled dark figs", de: "Verschrumpelte dunkle Feigen" }, "#55423a", { solarAbsorptivity: 0.8 }),
    tint("fig-tree-litter", { en: "Fallen fig leaves, yellow to brown", de: "Feigen-Falllaub, gelb bis braun" }, "#a88c4b", { solarAbsorptivity: 0.6 }),
    tint("fig-tree-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "fig-tree-bark": "#9b9a93", "fig-tree-bark-young": "#989c92", "fig-tree-leaf-sun": "#4e6f38", "fig-tree-leaf-shade": "#3b5931", "fig-tree-wood": "#d2c493" },
  tissues: [
    { id: "sun-leaves", title: { en: "Sun leaves of the clusters", de: "Sonnenblätter der Ballen" }, materials: ["fig-tree-leaf-sun"], ids: leafIds("fig-tree-leaf-sun"), strokes: marks("fig-tree-leaf-sun"), pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaves of the clusters", de: "Schattenblätter der Ballen" }, materials: ["fig-tree-leaf-shade"], ids: leafIds("fig-tree-leaf-shade"), strokes: marks("fig-tree-leaf-shade"), pivot: "centre" },
    { id: "sun-cores", title: { en: "Closed heart of the sun clusters", de: "Geschlossenes Innere der Sonnenballen" }, materials: ["fig-tree-leaf-sun"], ids: coreIds("fig-tree-leaf-sun"), pivot: "centre" },
    { id: "shade-cores", title: { en: "Closed heart of the shade clusters", de: "Geschlossenes Innere der Schattenballen" }, materials: ["fig-tree-leaf-shade"], ids: coreIds("fig-tree-leaf-shade"), pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", bare, { twigs: look(1), buds: look(1), brebas: look(1, 0.3, "fig-tree-bud"), litter: look([1, 0.35]) }, { en: "Bare: stout silver-grey shoots with pointed green end buds and pea-sized fig buds below them.", de: "Kahl: dicke silbergraue Triebe mit spitzen grünen Endknospen und erbsengrossen Fruchtanlagen darunter." }),
    stage(plant, "bud-swell", bare, { twigs: look(1), buds: look(1, [1, 1.5]), brebas: look(1, [0.3, 0.5], ["fig-tree-bud", "fig-tree-fig"]), litter: look([0.35, 0]) }, { en: "The end buds swell to green cones, the brebas to 1-2 cm.", de: "Die Endknospen schwellen zu grünen Kegeln, die Brebas auf 1-2 cm." }),
    stage(plant, "leaf-out", bare, { twigs: look(1), buds: look([1, 0.3, 0], [1.5, 1.8]), brebas: look(1, [0.5, 1]), "leaf-tufts": look([0, 0.8, 1], [0.25, 0.35, 0.5], ["fig-tree-leaf-young", "fig-tree-leaf-fresh"]) }, { en: "Yellow-green lobed leaves unfold in tufts at the shoot ends, 3 to 10 cm long; the crown is open and all limbs show; the brebas reach 2-4 cm.", de: "Gelbgrüne gelappte Blätter entfalten sich büschelig an den Triebenden, 3 bis 10 cm lang; die Krone ist licht und alle Äste sind zu sehen; die Brebas erreichen 2-4 cm." }),
    stage(plant, "full-leaf", crown([[0, 0, 1, 1, 1], [0.6, 0.6, 1, 1, 1]], [[0, 1, 1, 1, 1], [0.45, 0.8, 1, 1, 1]], ["fig-tree-leaf-fresh", "fig-tree-leaf-sun"], ["fig-tree-leaf-fresh", "fig-tree-leaf-shade"]), { "broad-leaves": look([0, 0, 0, 0, 0.9, 1, 1, 1, 1], [0.9, 0.9, 0.9, 0.9, 0.9, 1, 1, 1, 1], ["fig-tree-leaf-fresh", "fig-tree-leaf-light"]), "flank-leaves": look([0, 0, 0, 0, 0.9, 1, 1, 1, 1], [0.9, 0.9, 0.9, 0.9, 0.9, 1, 1, 1, 1], ["fig-tree-leaf-fresh", "fig-tree-leaf-sun"]), "dim-leaves": look([0, 0, 0, 0, 0.9, 1, 1, 1, 1], [0.9, 0.9, 0.9, 0.9, 0.9, 1, 1, 1, 1], ["fig-tree-leaf-fresh", "fig-tree-leaf-shade"]), twigs: look([1, 1, 1, 1, 0.004, 0.004, 0.004, 0.004, 0.004]), brebas: look([1, 0], 1, ["fig-tree-fig", "fig-tree-fig-ripe"]), "leaf-tufts": look([1, 1, 1, 0, 0, 0, 0, 0, 0], [0.5, 1, 1], ["fig-tree-leaf-fresh", "fig-tree-leaf-sun"]), figs: look([0, 0, 0, 0, 1], 0.85), "late-figs": look([0, 0, 0, 0, 0.6], 0.85) }, { en: "The leaves reach full size: first the heart of every cluster closes about its shoots, then the leaf masses around it, and the dome stands dark green; the brebas ripen and drop while hard green figs swell in the leaf axils.", de: "Die Blätter erreichen ihre volle Grösse: zuerst schliesst sich das Innere jedes Ballens um seine Triebe, dann die Laubmassen darum, und die Kuppel steht dunkelgrün; die Brebas reifen und fallen, während harte grüne Feigen in den Blattachseln schwellen." }),
    stage(plant, "fruit-ripe", crown([1, 1], [1, 1]), { twigs: look(0.004), "broad-leaves": look(1), "flank-leaves": look(1), "dim-leaves": look(1), figs: look(1, [0.85, 1], ["fig-tree-fig", "fig-tree-fig-ripe"]), "late-figs": look([0.6, 1], [0.85, 1], ["fig-tree-fig", "fig-tree-fig-late"]) }, { en: "The authored summer crown; the figs soften, droop and colour brown-violet among green unripe ones.", de: "Die gezeichnete Sommerkrone; die Feigen werden weich, hängen und färben sich braunviolett zwischen grünen unreifen." }),
    stage(plant, "autumn-colour", crown([1, 1], [1, 1], ["fig-tree-leaf-sun", "fig-tree-leaf-lime", "fig-tree-leaf-pale", "fig-tree-leaf-autumn", "fig-tree-leaf-autumn"], ["fig-tree-leaf-shade", "fig-tree-leaf-shade", "fig-tree-leaf-sun", "fig-tree-leaf-lime", "fig-tree-leaf-dull"]), { twigs: look(0.004), "broad-leaves": look(1, 1, ["fig-tree-leaf-light", "fig-tree-leaf-pale", "fig-tree-leaf-autumn", "fig-tree-leaf-autumn"]), "flank-leaves": look(1, 1, ["fig-tree-leaf-sun", "fig-tree-leaf-lime", "fig-tree-leaf-lime", "fig-tree-leaf-pale", "fig-tree-leaf-autumn"]), "dim-leaves": look(1, 1, ["fig-tree-leaf-shade", "fig-tree-leaf-sun", "fig-tree-leaf-lime", "fig-tree-leaf-dull"]), figs: look([1, 0.3, 0.05, 0], 1, ["fig-tree-fig-ripe", "fig-tree-fig-dry"]), "late-figs": look([1, 0.5, 0.1, 0], 1, ["fig-tree-fig-late", "fig-tree-fig-dry"]), litter: look([0, 0.2]) }, { en: "The outer clusters turn butter yellow with brown edges, the inner ones dull yellow-green; the last figs shrivel and drop.", de: "Die äusseren Ballen färben sich buttergelb mit braunen Rändern, die inneren matt gelbgrün; die letzten Feigen schrumpeln und fallen." }),
    stage(plant, "leaf-fall", crown([[1, 0.4, 0, 0, 0, 0, 0, 0, 0], [1, 0.95, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9]], [[1, 1, 0.3, 0, 0, 0, 0, 0, 0], [1, 0.95, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9, 0.9]], ["fig-tree-leaf-autumn", "fig-tree-leaf-brown"], ["fig-tree-leaf-dull", "fig-tree-leaf-autumn"]), { "broad-leaves": look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "fig-tree-leaf-autumn"), "flank-leaves": look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "fig-tree-leaf-autumn"), "dim-leaves": look([1, 0, 0, 0, 0, 0, 0, 0, 0], 1, "fig-tree-leaf-dull"), "last-leaves": look([0, 0.5, 1, 1, 0.8, 0.6, 0.4, 0.2, 0], 1, ["fig-tree-leaf-autumn", "fig-tree-leaf-brown"]), twigs: look([0.004, 1, 1, 1, 1, 1, 1, 1, 1]), "leaf-tufts": look([0, 1, 1, 0.9, 0.8, 0.6, 0.4, 0.2, 0], 1, ["fig-tree-leaf-autumn", "fig-tree-leaf-brown"]), litter: look([0.2, 0.6, 0.9, 1]), buds: look([0, 0.5, 0.6, 0.7, 0.8, 0.9, 1, 1, 1]), brebas: look([0, 0.1, 0.2, 0.3, 0.5, 0.6, 0.8, 0.9, 1], 0.3, "fig-tree-bud") }, { en: "The crown thins fast: the leaf masses go, then the hearts of the clusters, last the leaves at the shoot ends; large brown-yellow leaves cover the ground, the grey limbs and next year's buds show.", de: "Die Krone lichtet sich rasch: erst gehen die Laubmassen, dann das Innere der Ballen, zuletzt die Blätter an den Triebenden; grosse braungelbe Blätter bedecken den Boden, die grauen Äste und die Knospen fürs nächste Jahr werden sichtbar." }),
  ],
  weather: {
    snow: { tissues: { "sun-leaves": { share: 1, size: 1, material: "fig-tree-snow" }, "sun-cores": { share: 1, size: 1, material: "fig-tree-snow" } }, parts: ["snow"], notes: { en: "Snow ridges on the limbs and stout shoots; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und dicken Trieben; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: { "sun-leaves": { share: 1, size: 0.9, material: "fig-tree-leaf-dry" }, "sun-cores": { share: 1, size: 1, material: "fig-tree-leaf-dry" }, "shade-leaves": { share: 0.8, size: 0.9 } }, parts: [], notes: { en: "The large leaves droop and yellow, and inner leaves are shed.", de: "Die grossen Blätter hängen schlaff und vergilben, innere Blätter fallen." } },
    frost: { tissues: { "sun-leaves": { share: 1, size: 0.85, material: "fig-tree-leaf-frost" }, "sun-cores": { share: 1, size: 1, material: "fig-tree-leaf-frost" }, "shade-leaves": { share: 1, size: 0.9, material: "fig-tree-leaf-frost" }, "shade-cores": { share: 1, size: 1, material: "fig-tree-leaf-frost" } }, parts: [], notes: { en: "Frost blackens the soft leaves at once and they hang limp; the tree sprouts again from the wood.", de: "Frost schwärzt die weichen Blätter sofort, sie hängen schlaff; der Baum treibt aus dem Holz neu aus." } },
  },
  swatches: swatchTable({
    "fig-tree-leaf-light": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "fig-tree-bark": ["sepia", "hull", "shade", "black", "brown-black"],
    "fig-tree-bark-young": ["burnt-sienna", "hull", "shade", "black", "burnt-orange-flat"],
    "fig-tree-leaf-sun": ["sap-green-pale", "holo", "grass", "white", "mustard-flat"],
    "fig-tree-leaf-shade": ["sap-green", "visor", "sky", "black", "teal-flat"],
    "fig-tree-wood": ["yellow-ochre", "hull-lift", "shade", "black", "brown-black"],
    "fig-tree-bud": ["sap-green-pale", "cyan", "grass", "white", "mustard-flat"],
    "fig-tree-leaf-young": ["sap-green-pale", "holo", "grass", "white", "mustard-flat"],
    "fig-tree-leaf-fresh": ["sap-green", "holo", "grass", "tone-light", "teal-flat"],
    "fig-tree-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard-flat"],
    "fig-tree-leaf-pale": ["yellow-ochre-pale", "glow", "sunflower", "white", "mustard-flat"],
    "fig-tree-leaf-autumn": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "fig-tree-leaf-dull": ["yellow-ochre-pale", "holo", "sunflower", "tone-light", "mustard-flat"],
    "fig-tree-leaf-brown": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "burnt-orange-flat"],
    "fig-tree-leaf-dry": ["yellow-ochre-pale", "hull-lift", "sunflower", "tone-light", "mustard-flat"],
    "fig-tree-leaf-frost": ["sepia", "hull-deep", "ink", "black", "brown-black"],
    "fig-tree-fig": ["sap-green", "visor", "grass", "tone-light", "teal-flat"],
    "fig-tree-fig-ripe": ["alizarin", "magenta", "cherry", "black", "burnt-orange-flat"],
    "fig-tree-fig-late": ["yellow-ochre-pale", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "fig-tree-fig-dry": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "fig-tree-litter": ["burnt-sienna-pale", "hull", "shade", "tone-light", "burnt-orange-flat"],
    "fig-tree-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
console.log("peak", peaks(plant, season));
