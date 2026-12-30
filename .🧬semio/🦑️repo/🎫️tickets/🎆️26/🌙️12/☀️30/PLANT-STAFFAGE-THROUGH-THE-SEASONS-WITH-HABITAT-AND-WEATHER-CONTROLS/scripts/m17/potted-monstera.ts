/** 🕳️ The seasons of the potted monstera (Monstera deliciosa) indoors: `node potted-monstera.ts [out.json]` writes `🗂️catalog/🌳️vegetation/potted-monstera/🍂️season/🔣️.json`.
 *
 * One leaf a year: a pale spear leaves the sheath of the youngest petiole, unrolls crumpled and yellow-green, opens to an entire blade and hardens; in autumn the lowest leaf yellows and is gone by winter, so the plant keeps nine leaves and climbs one node.
 *
 * @see ./lib.ts — organs as single meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, cross, look, mul, part, readPlant, SCALES, stage, tint, unit, world, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { blade, cone, disjoint, head, idsOf, provenance, seated, swatches, type Rib } from "./lib.ts";
import { solid as mesh, tube } from "../m15/lib.ts";

const plant = readPlant("potted-monstera", { wood: ["monstera-stem"], foliage: ["monstera-leaf"] });

/** 🌱️ The node the new leaf leaves the stem at, above the sheath of petiole 9, and the side its rank turns to. */
const NODE: Vec = [0.017, 1.36, 0];
const OUT: Vec = unit([0.8, 0, 0.6]);
const UP: Vec = [0, 1, 0];

/** 🍃️ A leaf as one mesh from the node: a petiole of `stalk` metres rising at `rise` degrees, then a blade of `length` whose half widths are `widths` (shares of the length along it), pitched `pitch` degrees above the horizon and folded by `cup`. */
function leaf(prefix: string, material: string, tone: number, spec: { stalk: number; rise: number; length: number; widths: readonly (readonly [number, number])[]; pitch: number; cup: number }) {
  const angle = (deg: number): Vec => unit(add(mul(OUT, Math.cos((deg * Math.PI) / 180)), mul(UP, Math.sin((deg * Math.PI) / 180))));
  const stem = angle(spec.rise);
  const side = unit(cross(stem, UP));
  const end = add(NODE, mul(stem, spec.stalk));
  const along = angle(spec.pitch);
  const normal = unit(cross(side, along));
  const ribs: Rib[] = [
    { c: NODE, side, normal: unit(cross(side, stem)), half: 0.007, thick: 0.014 },
    { c: add(NODE, mul(stem, spec.stalk * 0.96)), side, normal: unit(cross(side, stem)), half: 0.0055, thick: 0.011 },
    ...spec.widths.map(([t, half]): Rib => ({ c: add(end, mul(along, t * spec.length)), side, normal, half: half * spec.length, cup: spec.cup, thick: 0.004 })),
  ];
  const solid = blade(plant, "stem-2", ribs, { material, tone, prefix }, 1, { sheet: true });
  seated(plant, [[solid, NODE]], 0.012);
  return solid;
}

const entire = [[0, 0.16], [0.07, 0.34], [0.2, 0.41], [0.4, 0.4], [0.62, 0.31], [0.82, 0.18], [0.95, 0.07], [1, 0.012]] as const;
const rolled = [[0, 0.06], [0.1, 0.14], [0.35, 0.17], [0.65, 0.13], [0.88, 0.06], [1, 0.012]] as const;
const newLeaf = () => leaf("new-leaf", "monstera-fresh", 0.5, { stalk: 0.33, rise: 68, length: 0.3, widths: entire, pitch: -28, cup: 0.14 });
const unfurling = () => leaf("unfurling-leaf", "monstera-young", 0.62, { stalk: 0.2, rise: 74, length: 0.25, widths: rolled, pitch: 58, cup: 1.25 });

function spear(scale: Scale) {
  const dir = unit(add(mul(OUT, 0.24), UP));
  const solid = cone(plant, "stem-2", NODE, add(NODE, mul(dir, 0.2)), scale === 100 ? 0.0105 : 0.009, 0.003, { material: "monstera-spear", tone: 0.72, prefix: "spear" }, 1);
  seated(plant, [[solid, NODE]], 0.012);
  return [solid];
}

const rootTips = () => ["aerial-root-1", "aerial-root-2"].map((bone, i) => cone(plant, bone, world(plant.frames[bone]!, [0.3 - 0.04 * i, 0, 0]), world(plant.frames[bone]!, [0.343 - 0.04 * i, 0, 0]), 0.0054, 0.0035, { material: "monstera-root-tip", tone: 0.78, prefix: "root-tip" }, i + 1));

const brownTip = () => [{ ...head({ material: "monstera-brown", tone: 0.4, prefix: "brown-tip" }, "blade-01", 1), sheet: true, kind: "extrude" as const, plane: "zx" as const, profile: [[-0.036, 0.489], [-0.012, 0.47], [0.018, 0.474], [0.036, 0.489], [0.016, 0.509], [0, 0.5195], [-0.016, 0.509]] as [number, number][], from: -0.0013, to: 0.0013 }];

/** 🪢️ The jute ties that bind the climbing stem to the coir pole: four bands, each one loop around both, so that the two parallel bars read as a plant tied to its support. */
function ties(scale: Scale) {
  const [pole, stem] = [plant.frames["moss-pole"]!, plant.frames["stem-1"]!];
  const r = scale === 50 ? 0.006 : 0.011;
  return [0.5, 0.8, 1.08, 1.31].map((y, i) => {
    const at = (frame: typeof pole): Vec => add(frame.o, mul(frame.u, (y - frame.o[1]) / frame.u[1]));
    const [a, b] = [at(pole), at(stem)];
    const along = unit([b[0] - a[0], 0, b[2] - a[2]]);
    const side = unit(cross(along, UP));
    const loop = Array.from({ length: 17 }, (_, k) => {
      const t = (k / 16) * 2 * Math.PI + 0.3 * i;
      const [c, reach] = Math.cos(t) < 0 ? [a, 0.024 + r] : [b, 0.0145 + r];
      return add(add(c, mul(along, Math.cos(t) * reach)), add(mul(side, Math.sin(t) * (0.024 + r)), mul(UP, 0.006 * Math.sin(t + i))));
    });
    return mesh(plant, "moss-pole", `tie-${i + 1}`, tube(loop, loop.map(() => r), 6), { material: "jute-tie", tone: 0.7 });
  });
}

const whole = <T,>(solids: readonly T[]) => ({ 50: solids, 100: solids, 200: solids, 500: solids });
const parts = [
  part("spear", { en: "Rolled leaf spear", de: "Gerollter Blattspieß" }, "base", 0.02, { 50: spear(50), 100: spear(100) }, {
    en: "1:50: one tightly rolled spear of 10 to 20 cm by 18 mm from the sheath of the youngest petiole; 1:100: the same, 21 mm thick to stay printable; 1:200 and 1:500: below the printable feature.",
    de: "1:50: ein eng gerollter Spieß von 10 bis 20 cm auf 18 mm aus der Scheide des jüngsten Blattstiels; 1:100: derselbe, 21 mm dick, damit er druckbar bleibt; 1:200 und 1:500: unter der druckbaren Größe.",
  }, "leaves-upper"),
  part("unfurling-leaf", { en: "Half-unrolled young leaf", de: "Halb entrolltes Jungblatt" }, "base", 0.05, whole([unfurling()]), {
    en: "All scales: one mesh of a 20 cm petiole and a 25 cm blade folded along the midrib, standing steeply; it grows about the node on the stem.",
    de: "Alle Maßstäbe: ein Netz aus 20 cm Stiel und 25 cm langer, an der Mittelrippe gefalteter Spreite, steil stehend; es wächst um den Knoten am Stamm.",
  }, "leaves-upper"),
  part("new-leaf", { en: "This year's leaf, entire", de: "Diesjähriges, ganzrandiges Blatt" }, "base", 0.09, whole([newLeaf()]), {
    en: "All scales: one mesh of a 33 cm petiole and an entire heart-shaped blade of 30 by 25 cm, nodding at the petiole end like the leaves below; no splits or holes, as on a first-year blade.",
    de: "Alle Maßstäbe: ein Netz aus 33 cm Stiel und ganzrandiger, herzförmiger Spreite von 30 auf 25 cm, am Stielende nickend wie die Blätter darunter; ohne Schlitze und Löcher wie bei einem erstjährigen Blatt.",
  }, "leaves-upper"),
  part("root-tips", { en: "Fresh aerial root tips", de: "Frische Luftwurzelspitzen" }, "centre", 0.004, { 50: rootTips() }, {
    en: "1:50: the last 4 cm of both aerial roots, 11 mm thick and pale; coarser scales: below the printable feature.",
    de: "1:50: die letzten 4 cm beider Luftwurzeln, 11 mm dick und hell; gröbere Maßstäbe: unter der druckbaren Größe.",
  }),
  part("ties", { en: "Jute ties around stem and pole", de: "Jutebänder um Stamm und Stab" }, "centre", 0.01, { 50: ties(50), 100: ties(100) }, {
    en: "1:50: four bands of 12 mm, each one loop around the coir pole and the stem at 0.5, 0.8, 1.08 and 1.31 m; 1:100: the same four, 22 mm; 1:200 and 1:500: left out, a band would be a blob on the stem.",
    de: "1:50: vier Bänder von 12 mm, jedes eine Schlaufe um Kokosstab und Stamm auf 0,5, 0,8, 1,08 und 1,31 m; 1:100: dieselben vier, 22 mm; 1:200 und 1:500: weggelassen, ein Band wäre ein Klumpen am Stamm.",
  }),
  part("brown-tip", { en: "Brown tip of the oldest leaf", de: "Braune Spitze des ältesten Blatts" }, "centre", 0.002, { 50: brownTip(), 100: brownTip(), 200: brownTip() }, {
    en: "1:50 to 1:200: a dry patch of 7 by 5 cm on the tip of the lowest blade, a sheet lying on it; 1:500: below the printable feature.",
    de: "1:50 bis 1:200: ein trockener Fleck von 7 auf 5 cm auf der Spitze der untersten Spreite, als aufliegendes Blatt; 1:500: unter der druckbaren Größe.",
  }, "leaves-lower"),
];

const first = (bone: string, stem: string): boolean => bone === `${stem}-01`;
const TISSUES: Season["tissues"] = [
  { id: "leaves", title: { en: "Leaf blades", de: "Blattspreiten" }, materials: ["monstera-leaf"], ids: idsOf(plant, ["monstera-leaf"], (_, bone) => bone.startsWith("blade-") && !first(bone, "blade")), pivot: "centre" },
  { id: "oldest-leaf", title: { en: "Oldest, lowest blade", de: "Älteste, unterste Spreite" }, materials: ["monstera-leaf"], ids: idsOf(plant, ["monstera-leaf"], (_, bone) => first(bone, "blade")), pivot: "centre" },
  { id: "oldest-petiole", title: { en: "Petiole of the oldest leaf", de: "Stiel des ältesten Blatts" }, materials: ["monstera-stem"], ids: idsOf(plant, ["monstera-stem"], (_, bone) => first(bone, "petiole")), pivot: "centre" },
  { id: "stems", title: { en: "Stem and petioles", de: "Stamm und Blattstiele" }, materials: ["monstera-stem"], ids: idsOf(plant, ["monstera-stem"], (_, bone) => bone.startsWith("stem-") || (bone.startsWith("petiole-") && !first(bone, "petiole"))), pivot: "centre" },
  { id: "aerial-roots", title: { en: "Aerial roots", de: "Luftwurzeln" }, materials: ["monstera-stem", "coir"], ids: idsOf(plant, ["monstera-stem", "coir"], (_, bone) => bone.startsWith("aerial-root-")), pivot: "centre" },
  { id: "compost", title: { en: "Compost", de: "Topferde" }, materials: ["potting-compost"], pivot: "centre" },
];
disjoint(TISSUES);
const season: Season = {
  asset: plant.id,
  provenance: provenance("Handcrafted from the habitat calendar; leaf succession after the species descriptions in the references of the habitat file.", "Von Hand nach dem Standortkalender gebaut; Blattfolge nach den Artbeschreibungen in den Quellen der Standortdatei."),
  poses: {
    "still-air": { en: "Still air", de: "Ruhende Luft" },
    "ventilation-draught": { en: "Draught from an open window", de: "Luftzug aus einem offenen Fenster" },
    "freshly-watered": { en: "Freshly watered", de: "Frisch gegossen" },
  },
  materials: [
    tint("monstera-winter", { en: "Monstera leaf in winter rest (dull dark green)", de: "Monsterablatt in Winterruhe (stumpfes Dunkelgrün)" }, "#2f4f37"),
    tint("monstera-fresh", { en: "Monstera leaf of the year (lighter green)", de: "Diesjähriges Monsterablatt (helleres Grün)" }, "#5d9049"),
    tint("monstera-young", { en: "Unfurling monstera leaf (glossy yellow-green)", de: "Sich entfaltendes Monsterablatt (glänzend gelbgrün)" }, "#a2b654"),
    tint("monstera-spear", { en: "Leaf spear (pale green)", de: "Blattspieß (blassgrün)" }, "#b7c683"),
    tint("monstera-yellow", { en: "Yellowing old leaf", de: "Vergilbendes altes Blatt" }, "#bba448"),
    tint("monstera-brown", { en: "Dry brown leaf tip", de: "Trockene braune Blattspitze" }, "#7b5a37"),
    tint("monstera-dry", { en: "Monstera leaf after drought (dull, limp)", de: "Monsterablatt nach Trockenheit (matt, schlaff)" }, "#62703f"),
    tint("monstera-root", { en: "Resting aerial root (brown)", de: "Ruhende Luftwurzel (braun)" }, "#6c543a"),
    tint("monstera-root-live", { en: "Growing aerial root (light brown)", de: "Wachsende Luftwurzel (hellbraun)" }, "#8d7652"),
    tint("monstera-root-tip", { en: "Aerial root tip (pale)", de: "Luftwurzelspitze (hell)" }, "#cbc394"),
    tint("jute-tie", { en: "Jute tie (pale tan)", de: "Juteband (helles Beige)" }, "#c9b88e"),
    tint("compost-dry", { en: "Dry potting compost", de: "Trockene Topferde" }, "#77634e", { emissivity: 0.95 }),
  ],
  colours: { "monstera-leaf": "#2e5e3a", "monstera-stem": "#5a7a45", coir: "#8b6b46", "glazed-stoneware": "#e4dac4", "potting-compost": "#3d2f25" },
  tissues: TISSUES,
  parts,
  stages: [
    stage(plant, "winter-rest", { leaves: look(1, 1, "monstera-winter"), "oldest-leaf": look(0), "oldest-petiole": look(0), stems: look(1), "aerial-roots": look(1, 1, "monstera-root"), compost: look(1) }, { ties: look(1), "new-leaf": look(1, 1, "monstera-winter") }, { en: "Nine dull dark leaves: last year's leaf has hardened at the top, the yellowed lowest one is gone; roots idle.", de: "Neun stumpf dunkelgrüne Blätter: das letztjährige ist oben ausgehärtet, das vergilbte unterste ist fort; die Wurzeln ruhen." }),
    stage(plant, "growth-resumes", { leaves: look(1, 1, ["monstera-winter", "monstera-leaf"]), "oldest-leaf": look(1, 1, ["monstera-winter", "monstera-leaf"]), "oldest-petiole": look(1), stems: look(1), "aerial-roots": look(1, 1, ["monstera-root", "monstera-root-live"]), compost: look(1) }, { ties: look(1), spear: look(1, [0.5, 1]), "root-tips": look(1, [0.4, 1]) }, { en: "The year begins one node up: a pale rolled spear leaves the youngest sheath, the root tips turn pale.", de: "Das Jahr beginnt einen Knoten höher: ein blasser, gerollter Spieß tritt aus der jüngsten Scheide, die Wurzelspitzen werden hell." }),
    stage(plant, "leaf-unfurling", { leaves: look(1), "oldest-leaf": look(1), "oldest-petiole": look(1), stems: look(1), "aerial-roots": look(1, 1, "monstera-root-live"), compost: look(1) }, { ties: look(1), "unfurling-leaf": look(1, [0.66, 1], ["monstera-spear", "monstera-young"]), "root-tips": look(1) }, { en: "The young blade stands half unrolled, soft and yellow-green, folded along the midrib.", de: "Die junge Spreite steht halb entrollt, weich und gelbgrün, an der Mittelrippe gefaltet." }),
    stage(plant, "active-growth", { leaves: look(1), "oldest-leaf": look(1), "oldest-petiole": look(1), stems: look(1), "aerial-roots": look(1, 1, ["monstera-root-live", "monstera-root"]), compost: look(1) }, { ties: look(1), "new-leaf": look(1, [0.84, 1], ["monstera-young", "monstera-fresh"]), "root-tips": look(1, [1, 0.5]) }, { en: "The authored plant with this year's leaf open above it: entire and lighter green.", de: "Die gezeichnete Pflanze mit dem offenen diesjährigen Blatt darüber: ganzrandig und heller grün." }),
    stage(plant, "autumn-slowdown", { leaves: look(1, 1, ["monstera-leaf", "monstera-winter"]), "oldest-leaf": look(1, 1, ["monstera-leaf", "monstera-yellow"]), "oldest-petiole": look(1, 1, ["monstera-stem", "monstera-yellow"]), stems: look(1), "aerial-roots": look(1, 1, "monstera-root"), compost: look(1) }, { ties: look(1), "new-leaf": look(1, 1, ["monstera-fresh", "monstera-winter"]), "brown-tip": look(1, [0.3, 1]) }, { en: "No spear; the last leaf hardens to dark green, the lowest yellows from a brown tip.", de: "Kein Spieß; das letzte Blatt härtet dunkelgrün aus, das unterste vergilbt von einer braunen Spitze her." }),
  ],
  weather: {
    drought: { tissues: { leaves: { share: 1, size: 1, material: "monstera-dry" }, "oldest-leaf": { share: 1, size: 1, material: "monstera-yellow" }, compost: { share: 1, size: 1, material: "compost-dry" } }, parts: [], pose: "drought-wilted", notes: { en: "The petioles sink and the blades hang; they lose their gloss and turn dull olive, the lowest yellows, the compost pales.", de: "Die Stiele sinken und die Spreiten hängen; sie verlieren den Glanz und werden matt oliv, die unterste vergilbt, die Erde wird hell." } },
  },
  swatches: swatches({ "monstera-leaf": "leaf", "monstera-stem": "stem", coir: "coir", "glazed-stoneware": "pot", "potting-compost": "compost", "monstera-winter": "leaf", "monstera-fresh": "leaf", "monstera-young": "young", "monstera-spear": "young", "monstera-yellow": "yellow", "monstera-brown": "brown", "monstera-dry": "dry", "monstera-root": "brown", "monstera-root-live": "brown", "monstera-root-tip": "yellow", "compost-dry": "soil", "jute-tie": "yellow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
