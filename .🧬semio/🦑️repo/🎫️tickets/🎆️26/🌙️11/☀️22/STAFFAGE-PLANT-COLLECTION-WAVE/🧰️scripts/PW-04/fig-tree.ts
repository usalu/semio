/** 🍈️ Ficus carica, the common fig of courtyards and gardens, a mature multi-limbed tree of 5 m: a short low collar that divides at 0.8 m into six spreading, low main limbs around a short central stem, all carrying large lobed leaves in dense clusters that close into one broad, rounded dome without sky between the tiers.
 *
 * Authored on the street-tree kit of PW-04 (`tree-asset.ts` only expands the numbers below) in place of the morph of the Japanese maple, whose flat tiers left sky between them that a fig does not have: the dense dome is the species' own silhouette at every scale.
 * Run: `repo tools exec bun -- fig-tree.ts` from this folder.
 * @see ./tree-asset.ts
 * @see https://doi.org/10.1002/9780470380147.ch3 — Flaishman, Rodov and Stover 2008, The fig: botany, horticulture, and breeding */
import { T, type Species, type V3 } from "./tree-lib.ts";
import { along, branches, clusters, limb, stem, type AlongRow, type BranchRow, type ClusterRow, type LimbRow } from "./tree-design.ts";
import { writeAll } from "./tree-asset.ts";

const ROOT_L = 0.3;
const stemBones = stem(
  [
    [0.8, 0.03, 0.02, 0.19],
    [2.2, -0.07, 0.05, 0.12],
    [3.7, 0.05, -0.04, 0.07],
    [4.8, 0, 0.02, 0.03],
  ],
  ROOT_L,
  T("Low collar", "Niedriger Wurzelhals"),
  (i) => T(`Central stem, part ${i}`, `Mittelstamm, Teil ${i}`),
);

const L = (id: string, on: string, t: number, az: number, r0: number, segs: LimbRow["segs"], en: string, dt: string): LimbRow => ({ id, on, t, az, r0, segs, title: T(en, dt) });
const mainRows: LimbRow[] = [
  L("main-1", "leader-1", 0.02, 15, 0.11, [[40, 1.3, 0.075], [22, 1.2, 0.045, 8], [8, 0.8, 0.024]], "Main limb, ahead left", "Hauptast, vorn links"),
  L("main-2", "leader-1", 0.05, 75, 0.105, [[38, 1.25, 0.072], [20, 1.2, 0.044, -9], [8, 0.8, 0.024]], "Main limb, left", "Hauptast, links"),
  L("main-3", "leader-1", 0.08, 135, 0.11, [[42, 1.3, 0.075], [22, 1.15, 0.045, 7], [9, 0.8, 0.024]], "Main limb, behind left", "Hauptast, hinten links"),
  L("main-4", "leader-1", 0.03, 195, 0.105, [[39, 1.3, 0.073], [21, 1.2, 0.044, -8], [8, 0.8, 0.024]], "Main limb, behind right", "Hauptast, hinten rechts"),
  L("main-5", "leader-1", 0.06, 255, 0.11, [[41, 1.25, 0.074], [20, 1.2, 0.045, 9], [8, 0.8, 0.024]], "Main limb, right", "Hauptast, rechts"),
  L("main-6", "leader-1", 0.09, 315, 0.105, [[40, 1.3, 0.073], [22, 1.15, 0.044, -7], [9, 0.8, 0.024]], "Main limb, ahead right", "Hauptast, vorn rechts"),
];
const STUB_M = 0.25;
const mains = mainRows.map((row) => limb(row, stemBones, STUB_M));
const woodSoFar = [...stemBones, ...mains.flatMap((l) => l.wood)];
const riserRows: LimbRow[] = [
  L("riser-1", "main-1", 0.9, 40, 0.06, [[66, 1.6, 0.04], [56, 1.0, 0.02, 9]], "Riser on the main limb ahead left", "Steigast auf dem Hauptast vorn links"),
  L("riser-2", "main-2", 0.9, 100, 0.058, [[64, 1.5, 0.038], [55, 1.0, 0.02, -9]], "Riser on the main limb left", "Steigast auf dem Hauptast links"),
  L("riser-3", "main-3", 0.9, 160, 0.06, [[67, 1.6, 0.04], [57, 1.0, 0.02, 8]], "Riser on the main limb behind left", "Steigast auf dem Hauptast hinten links"),
  L("riser-4", "main-4", 0.9, 220, 0.058, [[65, 1.5, 0.039], [56, 1.0, 0.02, -8]], "Riser on the main limb behind right", "Steigast auf dem Hauptast hinten rechts"),
  L("riser-5", "main-5", 0.9, 280, 0.06, [[66, 1.6, 0.04], [55, 1.0, 0.02, 9]], "Riser on the main limb right", "Steigast auf dem Hauptast rechts"),
  L("riser-6", "main-6", 0.9, 340, 0.058, [[64, 1.5, 0.038], [56, 1.0, 0.02, -9]], "Riser on the main limb ahead right", "Steigast auf dem Hauptast vorn rechts"),
  L("upper-1", "leader-2", 0.25, 330, 0.05, [[52, 1.5, 0.03], [40, 0.9, 0.016, 8]], "Upper limb on the central stem, ahead", "Oberer Ast am Mittelstamm, vorn"),
  L("upper-2", "leader-2", 0.6, 150, 0.045, [[54, 1.4, 0.028], [42, 0.9, 0.015, -8]], "Upper limb on the central stem, behind", "Oberer Ast am Mittelstamm, hinten"),
];
const risers = riserRows.map((row) => limb(row, woodSoFar, STUB_M));
const all = [...mains, ...risers];
const wood = [...woodSoFar, ...risers.flatMap((l) => l.wood)];
const foliage = all.map((l) => l.foliage);
const azOf = (id: string): number => {
  if (id.startsWith("leader")) return 0;
  const w = wood.find((b) => b.id === id)!;
  return (Math.atan2(w.b[2] - w.a[2], w.b[0] - w.a[0]) * 180) / Math.PI;
};

const branchRows: BranchRow[] = [
  ["main-1-2", 0.5, 40, 35, 0.9, 0.03, 0.016], ["main-2-2", 0.5, -42, 34, 0.9, 0.03, 0.016], ["main-3-2", 0.5, 44, 36, 0.9, 0.03, 0.016],
  ["main-4-2", 0.5, -40, 34, 0.9, 0.03, 0.016], ["main-5-2", 0.5, 42, 35, 0.9, 0.03, 0.016], ["main-6-2", 0.5, -44, 34, 0.9, 0.03, 0.016],
  ["main-1-3", 0.45, -48, 22, 0.7, 0.02, 0.012, [50]], ["main-3-3", 0.5, -46, 20, 0.7, 0.02, 0.012, [50]], ["main-5-3", 0.45, -50, 21, 0.7, 0.02, 0.012, [50]],
  ["riser-1", 0.6, -55, 45, 0.8, 0.024, 0.014], ["riser-3", 0.6, 55, 45, 0.8, 0.024, 0.014], ["riser-5", 0.6, -55, 44, 0.8, 0.024, 0.014],
];

const mainAlong: AlongRow[] = [
  [0.38, 0.95, 0.46, 0.3, "leaf-shade"],
  [0.58, 1.0, 0.44, -0.4, "leaf-shade"],
  [0.78, 1.0, 0.4, 0.35, "leaf-sun"],
  [1.0, 1.0, 0.36, 0, "leaf-sun"],
];
const riserAlong: AlongRow[] = [
  [0.5, 0.95, 0.34, 0.35, "leaf-shade"],
  [0.78, 1.0, 0.32, -0.3, "leaf-sun"],
  [1.0, 1.0, 0.34, 0, "leaf-sun"],
];
const upperAlong: AlongRow[] = [
  [0.6, 0.9, 0.3, 0.3, "leaf-sun"],
  [1.0, 0.95, 0.32, 0, "leaf-sun"],
];
const crow: ClusterRow[] = [
  ...mains.flatMap((l, i) => along(l, mainAlong, [1.0, 0.62, 0.95], `m-main-${i + 1}`, 10 * (i + 1))),
  ...risers.slice(0, 6).flatMap((l, i) => along(l, riserAlong, [0.92, 0.6, 0.9], `m-riser-${i + 1}`, 70 + 10 * i)),
  ...risers.slice(6).flatMap((l, i) => along(l, upperAlong, [0.85, 0.58, 0.82], `m-upper-${i + 1}`, 140 + 5 * i)),
  ["cl-core-low", "leader-1", [0.05, 1.7, -0.04], [1.25, 0.8, 1.2], "leaf-shade", "m-core", 201],
  ["cl-core-mid", "leader-2", [-0.06, 3.1, 0.05], [1.2, 0.75, 1.15], "leaf-shade", "m-core", 202],
  ["cl-core-up", "leader-3", [0.05, 4.2, -0.03], [1.0, 0.65, 0.95], "leaf-sun", "m-top", 203],
  ["cl-leader-top", "leader-3", [0.02, 4.55, 0.02], [0.8, 0.5, 0.78], "leaf-sun", "m-top", 204],
];

const figTree: Species = {
  id: "fig-tree",
  title: T("Fig Tree, Multi-Stem", "Feigenbaum, mehrstämmig"),
  summary: T(
    "A mature common fig (Ficus carica) of 5.7 m on a low collar: six spreading, low main limbs around a short central stem carry large, lobed leaves in dense clusters that close into one broad, rounded dome about 7.6 m across, a hot, dry summer climate; the late-summer crop of figs is carried as a pose and load.",
    "Ein ausgewachsener Echter Feigenbaum (Ficus carica) von 5,7 m auf einem niedrigen Wurzelhals: sechs ausladende, tiefe Hauptäste um einen kurzen Mittelstamm tragen große, gelappte Blätter in dichten Ballen, die sich zu einer breiten, runden Kuppel von etwa 7,6 m Durchmesser schließen, in heißem, trockenem Sommerklima; der spätsommerliche Feigenbehang wird als Pose und Last geführt.",
  ),
  distinction: T(
    "A 5.7 m common fig (Ficus carica) that branches at 0.8 m into six low, spreading limbs: a dense, rounded dome about 7.6 m wide of large, lobed leaves without sky between the tiers, the shade tree of the courtyard garden.",
    "Ein 5,7 m hoher Echter Feigenbaum (Ficus carica), der sich in 0,8 m Höhe in sechs tiefe, ausladende Äste verzweigt: eine dichte, runde Kuppel von etwa 7,6 m Breite aus großen, gelappten Blättern ohne Himmel zwischen den Etagen, der Schattenbaum des Hofgartens.",
  ),
  tags: ["tree", "deciduous", "small-tree", "multi-stem", "mediterranean", "fruit-tree", "fruit-load", "wind", "transpiration"],
  provenance: {
    author: "Semio staffage plant collection worker PW-09 (rebuilt on the PW-04 kit, 2026-11-29)",
    method: "handcrafted",
    created: "2026-11-22",
    references: [
      { id: "wood-handbook-2021", citation: "Forest Products Laboratory (2021). Wood Handbook: Wood as an Engineering Material. General Technical Report FPL-GTR-282, USDA Forest Service. Chapter 5 (mechanical properties, green wood); used as a guide, species values are authored estimates." },
      { id: "en-1991-1-4", citation: "EN 1991-1-4:2005 Eurocode 1, Actions on structures, Part 1-4: Wind actions. Air density 1.25 kg/m3, drag force F = 0.5 rho cd A v^2, power-law profile." },
      { id: "vogel-1989", citation: "Vogel, S. (1989). Drag and reconfiguration of broad leaves in high winds. Journal of Experimental Botany 40(8), 941-948." },
      { id: "moore-maguire-2004", citation: "Moore, J. R. and Maguire, D. A. (2004). Natural sway frequencies and damping ratios of trees: concepts, review and synthesis of previous studies. Trees 18, 195-203." },
      { id: "jones-2014", citation: "Jones, H. G. (2014). Plants and Microclimate, 3rd ed., Cambridge University Press. Leaf energy balance, leaf area index, stomatal and boundary-layer conductance." },
      { id: "monteith-unsworth-2013", citation: "Monteith, J. L. and Unsworth, M. H. (2013). Principles of Environmental Physics, 4th ed., Academic Press. Penman-Monteith leaf transpiration." },
      { id: "flaishman-2008", citation: "Flaishman, M. A., Rodov, V. and Stover, E. (2008). The fig: botany, horticulture, and breeding. Horticultural Reviews 34, 113-196. Habit, leaves, crops and growth of Ficus carica; used as a guide, values here are authored estimates." },
      { id: "condit-1947", citation: "Condit, I. J. (1947). The Fig. Chronica Botanica, Waltham, Massachusetts. Tree form, multi-stemmed habit and leaf size of the common fig." },
      { id: "fig-yield", citation: "General Mediterranean practice: a mature garden fig tree of 4 to 6 m bears roughly 10 to 30 kg of figs (40 to 60 g each) in its main late-summer crop; the value used here (about 15 kg) is an authored estimate." },
    ],
    notes: T(
      "Rig, stations and crown clusters are chosen by hand for a mature fig of about 5.7 m: a low collar to 0.8 m, six spreading main limbs with risers and a short central stem to 4.8 m; the crown is built from large dense clusters so that, as in the species, the dome has no sky between its tiers. Green wood density and strength are authored estimates for the soft, light, latex-bearing wood; masses, conductances and areas are authored estimates.",
      "Rig, Stationen und Kronenballen sind von Hand für einen ausgewachsenen Feigenbaum von etwa 5,7 m gewählt: ein niedriger Wurzelhals bis 0,8 m, sechs ausladende Hauptäste mit Steigästen und ein kurzer Mittelstamm bis 4,8 m; die Krone besteht aus großen, dichten Ballen, sodass die Kuppel wie bei der Art keinen Himmel zwischen den Etagen hat. Frischdichte und Festigkeit sind Autorenschätzungen für das weiche, leichte, milchsaftführende Holz; Massen, Leitfähigkeiten und Flächen sind Autorenschätzungen.",
    ),
  },
  materials: [
    { id: "fig-tree-bark", title: T("Fig stem bark, smooth and silver-grey", "Feigenstammrinde, glatt und silbergrau"), emissivity: 0.95, solarAbsorptivity: 0.5, densityKgM3: 550, conductivityWmK: 0.12, source: "authored-estimate", reference: "wood-handbook-2021" },
    { id: "fig-tree-bark-young", title: T("Smooth grey-green bark of the limbs and shoots", "Glatte graugrüne Rinde der Äste und Triebe"), emissivity: 0.95, solarAbsorptivity: 0.55, densityKgM3: 600, conductivityWmK: 0.12, source: "authored-estimate", reference: "wood-handbook-2021" },
    { id: "fig-tree-leaf-sun", title: T("Fig sun leaves (large, lobed, rough)", "Feigen-Sonnenblätter (groß, gelappt, rau)"), emissivity: 0.97, solarAbsorptivity: 0.55, source: "authored-estimate", reference: "flaishman-2008" },
    { id: "fig-tree-leaf-shade", title: T("Fig shade leaves (effective)", "Feigen-Schattenblätter (wirksam)"), emissivity: 0.97, solarAbsorptivity: 0.28, source: "authored-estimate", reference: "jones-2014" },
    { id: "fig-tree-wood", title: T("Green fig wood (soft, light, latex-bearing)", "Frisches Feigenholz (weich, leicht, milchsaftführend)"), emissivity: 0.9, solarAbsorptivity: 0.55, densityKgM3: 800, conductivityWmK: 0.13, elasticModulusPa: 6500000000, strengthPa: 38000000, source: "authored-estimate", reference: "wood-handbook-2021" },
  ],
  regions: {
    stem: { id: "stem-bark", title: T("Smooth silver-grey bark of stem and collar", "Glatte silbergraue Rinde von Stamm und Wurzelhals"), kind: "bark", model: "passive", material: "fig-tree-bark", areaM2: 4.8, characteristicLengthM: 0.2, geometry: "cylinder", skyViewFactor: 0.4, layers: [], heatCapacityJM2K: 35000, source: "authored-estimate", reference: "wood-handbook-2021" },
    limb: { id: "limb-bark", title: T("Bark of the limbs and shoots", "Rinde der Äste und Triebe"), kind: "bark", model: "passive", material: "fig-tree-bark-young", areaM2: 14, characteristicLengthM: 0.07, geometry: "cylinder", skyViewFactor: 0.5, layers: [], heatCapacityJM2K: 18000, source: "authored-estimate", reference: "wood-handbook-2021" },
    sun: { id: "leaf-sun", title: T("Sun leaves of the outer crown", "Sonnenblätter der Außenkrone"), kind: "foliage", model: "leaf", material: "fig-tree-leaf-sun", areaM2: 72, areaBasis: "exchange", characteristicLengthM: 0.12, geometry: "horizontal-plate-up", skyViewFactor: 0.7, layers: [], heatCapacityJM2K: 1000, leaf: { stomatalConductanceMaxMS: 0.006, leafAreaIndex: 1.9, photosynthesis: "c3" }, source: "authored-estimate", reference: "flaishman-2008" },
    shade: { id: "leaf-shade", title: T("Shade leaves of the inner crown", "Schattenblätter der Innenkrone"), kind: "foliage", model: "leaf", material: "fig-tree-leaf-shade", areaM2: 48, areaBasis: "exchange", characteristicLengthM: 0.14, geometry: "vertical-plate", skyViewFactor: 0.3, layers: [], heatCapacityJM2K: 800, leaf: { stomatalConductanceMaxMS: 0.0035, leafAreaIndex: 1.3, photosynthesis: "c3" }, source: "authored-estimate", reference: "flaishman-2008" },
  },
  assumptions: [
    T("Leaf regions use one-sided leaf area (120 m2 over a crown projection of about 38 m2, a leaf area index of about 3 for the dense dome); leaves of 10 to 25 cm give a large characteristic length. The maximum stomatal conductance is an authored estimate for a drought-tolerant Mediterranean fruit tree, guided by Jones (2014) and Flaishman et al. (2008). Photosynthesis type: C3.", "Die Blattregionen verwenden die einseitige Blattfläche (120 m2 über einer Kronenprojektion von etwa 38 m2, ein Blattflächenindex von etwa 3 für die dichte Kuppel); Blätter von 10 bis 25 cm geben eine große charakteristische Länge. Die maximale stomatäre Leitfähigkeit ist eine Autorenschätzung für einen trockenheitsverträglichen mediterranen Obstbaum, angelehnt an Jones (2014) und Flaishman et al. (2008). Photosynthesetyp: C3."),
    T("Bark of stem, collar, limbs and risers is passive; its areal heat capacity is the volumetric heat capacity of green wood times an effective depth of 1 to 2 cm, an authored estimate. No surface temperature is authored.", "Die Rinde von Stamm, Wurzelhals, Ästen und Steigästen ist passiv; ihre flächenbezogene Wärmekapazität ist die volumetrische Wärmekapazität frischen Holzes mal einer wirksamen Tiefe von 1 bis 2 cm, eine Autorenschätzung. Es wird keine Oberflächentemperatur vorgegeben."),
    T("Transpiration emitters release the latent flux of their foliage region as vapour, spread over at least five anchors across the crown; sun and shade leaves are separate regions, and each pose authors their sunlit share. The crop of figs is a load of the fruit pose, not a drawn shape: a pose cannot add shapes.", "Die Transpirationsemitter geben den latenten Fluss ihrer Laubregion als Wasserdampf ab, verteilt auf mindestens fünf Anker über die Krone; Sonnen- und Schattenblätter sind getrennte Regionen, jede Pose gibt ihren besonnten Anteil an. Der Feigenbehang ist eine Last der Fruchtpose, keine gezeichnete Form: eine Pose kann keine Formen hinzufügen."),
  ],
  structureAssumptions: [
    T("The tree is one rigid body per evaluated pose, fixed at the root plate; wind drag acts at the centre of the foliage clusters of every bone and on the central stem as a line load, gravity on every bone mass and the crop of the fruit pose on the plan area of the clusters. The base moment follows from statics at the posed geometry; root-soil failure and dynamic amplification are not modelled. Pose lean angles are authored estimates scaled with the drag.", "Der Baum ist je ausgewerteter Pose ein starrer Körper, am Wurzelteller eingespannt; Winddruck wirkt im Mittelpunkt der Laubballen jedes Knochens und am Mittelstamm als Linienlast, die Schwerkraft auf jede Knochenmasse und der Behang der Fruchtpose auf die Grundfläche der Ballen. Das Fußmoment folgt aus der Statik der gezeigten Geometrie; Wurzel-Boden-Versagen und dynamische Überhöhung werden nicht modelliert. Die Neigungswinkel der Posen sind Autorenschätzungen proportional zum Widerstand."),
    T("Sections are solid circles of green fig wood; the brittle, soft wood (E 6.5 GPa, strength 38 MPa, authored estimates) is the weak point in a storm. Limbs that grow sideways are bones of the sagittal rig placed by their lateral offset: their solids follow the true limb axis, their bone the projection of it onto the plane of the wind.", "Querschnitte sind Vollkreise aus frischem Feigenholz; das spröde, weiche Holz (E 6,5 GPa, Festigkeit 38 MPa, Autorenschätzungen) ist im Sturm die Schwachstelle. Seitlich wachsende Äste sind Knochen des sagittalen Rigs, durch ihren seitlichen Versatz platziert: ihre Körper folgen der wahren Astachse, ihr Knochen deren Projektion in die Windebene."),
  ],
  environment: { airTempC: 32, meanRadiantTempC: 36, skyTempC: 21, groundTempC: 50, relativeHumidity: 0.4, windMS: 1.5, windDirectionDeg: 0, solarWM2: 850, diffuseFraction: 0.12, pressurePa: 101325 },
  densityKgM3: 800,
  leafAreaM2: { sun: 72, shade: 48 },
  leafFreshKgM2: 0.3,
  rootFlare: { profile: [[0, 0.42], [0.07, 0.34], [0.17, 0.26], [0.26, 0.215], [0.3, 0.205]], lengthM: ROOT_L },
  wood,
  foliage,
  branches: branches(branchRows, wood, azOf),
  clusters: clusters(crow),
  masses500: [
    ...[1, 2, 3, 4, 5, 6].map((k) => ({ id: `m-main-${k}`, host: `main-${k}`, members: crow.filter((c) => c[5] === `m-main-${k}`).map((c) => c[0]), shrink: [0.93, 0.9, 0.9] as V3 })),
    ...[1, 2, 3, 4, 5, 6].map((k) => ({ id: `m-riser-${k}`, host: `riser-${k}`, members: crow.filter((c) => c[5] === `m-riser-${k}`).map((c) => c[0]), shrink: [0.93, 0.9, 0.9] as V3 })),
    ...[1, 2].map((k) => ({ id: `m-upper-${k}`, host: `upper-${k}`, members: crow.filter((c) => c[5] === `m-upper-${k}`).map((c) => c[0]), shrink: [0.93, 0.9, 0.9] as V3 })),
    { id: "m-core", host: "leader-2", members: crow.filter((c) => c[5] === "m-core").map((c) => c[0]), shrink: [0.95, 0.9, 0.9] },
    { id: "m-top", host: "leader-3", members: crow.filter((c) => c[5] === "m-top").map((c) => c[0]), shrink: [0.95, 0.9, 0.9] },
  ],
  lobes: { 100: { n: 6, core: 0.8, coreSide: 0.93, k: 0.56, s: 0.44, minUp: -0.45 }, 50: { n: 11, core: 0.82, coreSide: 0.94, k: 0.64, s: 0.36, minUp: -0.5 } },
  marks: { kind: "star", size: 0.18, spacing: 0.36 },
  bark: { kind: "furrow", lines: 3, seed: 17 },
  sway: { periodS: 1.8, breezeMS: 5.5, galeMS: 22, gustPeak: 2.75, lean: { 0: 0.04, 1: 0.12, 2: 0.3, 3: 0.55, 4: 1.1 } },
  cd: { breeze: 0.35, gale: 0.22, stem: 0.8 },
  fruitReference: "fig-yield",
  poses: [
    { id: "calm", title: T("Calm hot summer day", "Windstiller heißer Sommertag"), description: T("Light air of 1.5 m/s at 10 m on a hot, dry summer day: the dense dome stands at rest, the outer leaves are lit and shade the inner ones; transpiration at 80 % of the daytime maximum.", "Leiser Zug von 1,5 m/s in 10 m Höhe an einem heißen, trockenen Sommertag: die dichte Kuppel steht still, die äußeren Blätter sind besonnt und beschatten die inneren; die Transpiration liegt bei 80 % des Tagesmaximums."), windMS: 1.5, leanFactor: 0, sun: { "stem-bark": 0.45, "limb-bark": 0.45, "leaf-sun": 0.9, "leaf-shade": 0.2 }, emitters: { sun: 0.8, shade: 0.56 } },
    { id: "windy", title: T("Summer breeze", "Sommerbrise"), description: T("Moderate breeze of 5.5 m/s at 10 m (Beaufort 4) in an open courtyard: the limbs lean downwind and the large leaves flutter; drag by the reconfigured law with cd 0.35 on the dense crown.", "Mäßige Brise von 5,5 m/s in 10 m Höhe (Beaufort 4) in einem offenen Hof: die Äste neigen sich in Windrichtung und die großen Blätter flattern; Widerstand nach dem Rekonfigurationsgesetz mit cd 0,35 an der dichten Krone."), windMS: 5.5, leanFactor: 1, sun: { "stem-bark": 0.45, "limb-bark": 0.45, "leaf-sun": 0.9, "leaf-shade": 0.2 }, emitters: { sun: 0.95, shade: 0.66 } },
    { id: "fruit-laden", title: T("Late summer, ripe figs", "Spätsommer, reife Feigen"), description: T("Calm, hot late-summer day with the main crop of about 15 kg of ripe figs (some 300 of 50 g) on the young shoots of the outer crown: the limbs sag slightly; transpiration at 70 % in the drier soil of the season.", "Windstiller, heißer Spätsommertag mit der Haupternte von etwa 15 kg reifer Feigen (rund 300 zu 50 g) an den jungen Trieben der Außenkrone: die Äste hängen leicht durch; die Transpiration liegt bei 70 % im trockeneren Boden der Jahreszeit."), windMS: 1.5, leanFactor: 0, fruitKgM2: 0.4, sun: { "stem-bark": 0.45, "limb-bark": 0.45, "leaf-sun": 0.9, "leaf-shade": 0.2 }, emitters: { sun: 0.7, shade: 0.5 } },
    { id: "storm", title: T("Storm with rain", "Sturm mit Regen"), description: T("Beaufort 9, 22 m/s at 10 m with rain in an exposed garden: strong downwind lean, drag with the reconfiguration reduction (cd 0.22 for the folded leaves, after Vogel 1989) on the large leaves, wet bark and leaves, overcast sky; the brittle fig wood is the weak point.", "Beaufort 9, 22 m/s in 10 m Höhe mit Regen in einem exponierten Garten: starke Neigung in Windrichtung, Widerstand mit der Rekonfigurationsminderung (cd 0,22 für die gefalteten Blätter, nach Vogel 1989) an den großen Blättern, nasse Rinde und Blätter, bedeckter Himmel; das spröde Feigenholz ist die Schwachstelle."), windMS: 22, leanFactor: 6, sun: { "stem-bark": 0.05, "limb-bark": 0.05, "leaf-sun": 0.12, "leaf-shade": 0.03 }, wet: 0.6, emitters: { sun: 0.45, shade: 0.3 } },
  ],
  texts: {
    crown: T("the broad, rounded dome of six low main limbs with their risers around the short central stem, dense clusters of large lobed leaves with no sky between them.", "die breite, runde Kuppel aus sechs tiefen Hauptästen mit ihren Steigästen um den kurzen Mittelstamm, dichte Ballen aus großen gelappten Blättern ohne Himmel dazwischen."),
    stem: T("the low collar dividing at 0.8 m with its root flare,", "der niedrige, in 0,8 m geteilte Wurzelhals mit Anlauf,"),
    limbs: T("six low main limbs, six risers, the short central stem with two upper limbs", "sechs tiefe Hauptäste, sechs Steigäste, der kurze Mittelstamm mit zwei oberen Ästen"),
    leaf: T("large lobed leaves of 10 to 25 cm", "große gelappte Blätter von 10 bis 25 cm"),
    bark: T("a few smooth grey furrow lines", "einige glatte graue Furchenstriche"),
    omitted500: T("Omitted: side branches, single clusters and every texture; the crown reads as one broad dome.", "Weggelassen: Seitenzweige, einzelne Ballen und jede Textur; die Krone liest sich als eine breite Kuppel."),
    omitted200: T("Omitted: side branches, lobes of the clusters, leaf and bark texture.", "Weggelassen: Seitenzweige, Lappen der Ballen, Blatt- und Rindentextur."),
  },
};

if (import.meta.main) console.log(JSON.stringify(writeAll(figTree).dimensions));

export default figTree;
