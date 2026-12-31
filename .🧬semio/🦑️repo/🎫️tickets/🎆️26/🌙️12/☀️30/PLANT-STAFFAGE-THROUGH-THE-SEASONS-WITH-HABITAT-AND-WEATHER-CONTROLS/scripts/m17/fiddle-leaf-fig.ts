/** 🎻️ The seasons of the fiddle-leaf fig (Ficus lyrata) indoors: `node fiddle-leaf-fig.ts [out.json]` writes `🗂️catalog/🌳️vegetation/fiddle-leaf-fig/🍂️season/🔣️.json`.
 *
 * One flush a year at the tip of the single trunk: the terminal bud in its brown stipule sheath lengthens, splits, and three small bright leaves unfold upright beside the papery scales, grow and harden; in autumn the two lowest leaves turn yellow-brown and are shed, so the crown climbs.
 *
 * @see ./lib.ts — organs as single meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, cross, look, mul, part, readPlant, SCALES, stage, tint, unit, world, writeSeason, type Vec } from "../kit/🟦️.ts";
import { blade, cone, heading, plate, provenance, seated, swatches, type Rib, disjoint, idsOf } from "./lib.ts";

const plant = readPlant("fiddle-leaf-fig", { wood: ["ficus-wood"], foliage: ["ficus-leaf"] });
const TRUNK = plant.frames["trunk-3"]!;
const APEX: Vec = world(TRUNK, [0.43, 0, 0]);
const UP: Vec = [0, 1, 0];

/** 🎻️ The half widths of the violin-shaped blade along its length, as shares of the length: cordate base, waist, broad rounded apex. */
const fiddle = [[0, 0.09], [0.07, 0.19], [0.22, 0.225], [0.42, 0.17], [0.58, 0.24], [0.76, 0.33], [0.9, 0.29], [0.97, 0.17], [1, 0.05]] as const;

/** 🌿️ The leaves of the flush as [length, heading, rise of the petiole, pitch of the blade], the first the oldest and largest. */
const flush = [[0.23, 20, 50, 38], [0.19, 157, 60, 52], [0.15, 295, 70, 66]] as const;

function newLeaves() {
  const pairs = flush.map(([length, turn, rise, pitch], i) => {
    const out = heading(turn);
    const angle = (deg: number): Vec => unit(add(mul(out, Math.cos((deg * Math.PI) / 180)), mul(UP, Math.sin((deg * Math.PI) / 180))));
    const stalk = angle(rise);
    const side = unit(cross(stalk, UP));
    const along = angle(pitch);
    const normal = unit(cross(side, along));
    const end = add(APEX, mul(stalk, 0.03));
    const ribs: Rib[] = [
      { c: APEX, side, normal: unit(cross(side, stalk)), half: 0.0045, thick: 0.009 },
      { c: add(APEX, mul(stalk, 0.028)), side, normal: unit(cross(side, stalk)), half: 0.004, thick: 0.008 },
      ...fiddle.map(([t, half]): Rib => ({ c: add(end, mul(along, t * length)), side, normal, half: half * length, cup: 0.22, thick: 0.004 })),
    ];
    return [blade(plant, "trunk-3", ribs, { material: "ficus-fresh", tone: 0.56, prefix: "new-leaf" }, i + 1, { sheet: true }), APEX] as const;
  });
  seated(plant, pairs, 0.012);
  return pairs.map(([solid]) => solid);
}

function terminalBud() {
  const solid = cone(plant, "trunk-3", world(TRUNK, [0.425, 0, 0]), world(TRUNK, [0.453, 0, 0]), 0.0052, 0.0016, { material: "ficus-bud", tone: 0.36, prefix: "terminal-bud" }, 1);
  seated(plant, [[solid, APEX]], 0.012);
  return [solid];
}

const scales = () => [[100, 62], [235, 48]].map(([turn, off], i) => {
  const out = heading(turn!);
  const along = unit(add(mul(out, Math.sin((off! * Math.PI) / 180)), mul(UP, Math.cos((off! * Math.PI) / 180))));
  return plate(plant, "trunk-3", add(APEX, [0, -0.004, 0]), along, cross(along, out), [[0, -0.004], [0.02, -0.007], [0.045, 0], [0.02, 0.007], [0, 0.004]], 0.0012, { material: "ficus-scale", tone: 0.5, prefix: "stipule-scale" }, i + 1, { sheet: true });
});

const leaves = newLeaves();
const parts = [
  part("terminal-bud", { en: "Terminal bud in its stipule sheath", de: "Endknospe in der Nebenblatthülle" }, "base", 0.002, { 50: terminalBud() }, {
    en: "1:50: one pointed bud of 28 by 10 mm at the trunk tip, which a stage lengthens to 5 cm; coarser scales: below the printable feature.",
    de: "1:50: eine spitze Knospe von 28 auf 10 mm an der Stammspitze, die eine Phase auf 5 cm streckt; gröbere Maßstäbe: unter der druckbaren Größe.",
  }),
  part("new-leaves", { en: "Leaves of this year's flush", de: "Blätter des diesjährigen Austriebs" }, "base", 0.06, { 50: leaves, 100: leaves, 200: leaves, 500: leaves }, {
    en: "All scales: three violin-shaped leaves of 15 to 23 cm standing upright in a spiral at the trunk tip, each one mesh of petiole and folded blade that grows about the tip.",
    de: "Alle Maßstäbe: drei geigenförmige Blätter von 15 bis 23 cm, die in einer Spirale aufrecht an der Stammspitze stehen, jedes ein Netz aus Stiel und gefalteter Spreite, das um die Spitze wächst.",
  }, "leaves-upper"),
  part("stipule-scales", { en: "Papery stipule scales", de: "Papierene Nebenblattschuppen" }, "centre", 0.0005, { 50: scales() }, {
    en: "1:50: the two halves of the split sheath, 45 by 14 mm, hanging beside the young leaves; coarser scales: below the printable feature.",
    de: "1:50: die beiden Hälften der geplatzten Hülle, 45 auf 14 mm, neben den jungen Blättern hängend; gröbere Maßstäbe: unter der druckbaren Größe.",
  }),
];

const no = (bone: string, stem: string): number => (bone.startsWith(`${stem}-`) ? Number(bone.slice(stem.length + 1)) : 0);
const blades = (from: number, to: number): string[] => idsOf(plant, ["ficus-leaf"], (id, bone) => !id.startsWith("vein-") && no(bone, "blade") >= from && no(bone, "blade") <= to);
const ids22 = ["vein-0", "vein-1", "vein-2"];
const TISSUES: Season["tissues"] = [
  { id: "leaves", title: { en: "Leaf blades", de: "Blattspreiten" }, materials: ["ficus-leaf"], ids: blades(3, 16), pivot: "centre" },
  { id: "upper-leaves", title: { en: "Younger upper blades", de: "Jüngere obere Spreiten" }, materials: ["ficus-leaf"], ids: blades(17, 22), pivot: "centre" },
  { id: "lowest-leaves", title: { en: "The two lowest blades", de: "Die zwei untersten Spreiten" }, materials: ["ficus-leaf"], ids: blades(1, 2), pivot: "centre" },
  { id: "lowest-petioles", title: { en: "Petioles of the two lowest leaves", de: "Stiele der zwei untersten Blätter" }, materials: ["ficus-wood"], ids: idsOf(plant, ["ficus-wood"], (_, bone) => no(bone, "petiole") >= 1 && no(bone, "petiole") <= 2), pivot: "centre" },
  { id: "veins", title: { en: "Midribs and side veins", de: "Mittelrippen und Seitenadern" }, materials: ["ficus-leaf"], ids: ids22, pivot: "centre" },
  { id: "lowest-veins", title: { en: "Veins of the two lowest blades", de: "Adern der zwei untersten Spreiten" }, materials: ["ficus-leaf"], ids: ["vein-low-"], pivot: "centre" },
  { id: "compost", title: { en: "Compost", de: "Topferde" }, materials: ["potting-compost"], pivot: "centre" },
];
disjoint(TISSUES);
const season: Season = {
  asset: plant.id,
  provenance: provenance("Handcrafted from the habitat calendar; flush and leaf fall after the species descriptions in the references of the habitat file.", "Von Hand nach dem Standortkalender gebaut; Austrieb und Blattfall nach den Artbeschreibungen in den Quellen der Standortdatei."),
  poses: {
    "still-air": { en: "Still air", de: "Ruhende Luft" },
    "ventilation-draught": { en: "Draught from an open window", de: "Luftzug aus einem offenen Fenster" },
    "freshly-watered": { en: "Freshly watered", de: "Frisch gegossen" },
  },
  materials: [
    tint("ficus-vein", { en: "Pale vein of a fig leaf", de: "Helle Ader eines Feigenblatts" }, "#769a5c"),
    tint("ficus-winter", { en: "Fig leaf in winter rest (dark, leathery)", de: "Feigenblatt in Winterruhe (dunkel, ledrig)" }, "#2d4a30"),
    tint("ficus-upper", { en: "Younger fig leaf (fresher green)", de: "Jüngeres Feigenblatt (frischeres Grün)" }, "#42703a"),
    tint("ficus-fresh", { en: "Fig leaf of the flush (light green)", de: "Feigenblatt des Austriebs (hellgrün)" }, "#6a9a45"),
    tint("ficus-young", { en: "Unfolding fig leaf (bright light green)", de: "Sich entfaltendes Feigenblatt (leuchtend hellgrün)" }, "#9dbb58"),
    tint("ficus-yellow", { en: "Old fig leaf before it drops (yellow-brown)", de: "Altes Feigenblatt vor dem Abfallen (gelbbraun)" }, "#b8963f"),
    tint("ficus-dry", { en: "Fig leaf after drought (dull olive)", de: "Feigenblatt nach Trockenheit (matt oliv)" }, "#5f6b3d"),
    tint("ficus-bud", { en: "Stipule sheath of the terminal bud (brown)", de: "Nebenblatthülle der Endknospe (braun)" }, "#6b4b31"),
    tint("ficus-bud-swollen", { en: "Swelling terminal bud (green-brown)", de: "Schwellende Endknospe (grünbraun)" }, "#7f7c46"),
    tint("ficus-scale", { en: "Papery stipule scale (light brown)", de: "Papierene Nebenblattschuppe (hellbraun)" }, "#a17d55"),
    tint("compost-dry", { en: "Dry potting compost", de: "Trockene Topferde" }, "#77634e", { emissivity: 0.95 }),
  ],
  colours: { "ficus-leaf": "#2f5a32", "ficus-wood": "#73614f", terracotta: "#b4683f", "potting-compost": "#3d2f25" },
  tissues: TISSUES,
  parts,
  stages: [
    stage(plant, "winter-rest", { leaves: look(1, 1, "ficus-winter"), "upper-leaves": look(1, 1, "ficus-winter"), "lowest-leaves": look(0), veins: look(1, 1, "ficus-vein"), "lowest-veins": look(0), "lowest-petioles": look(0), compost: look(1) }, { "new-leaves": look(1, 1, "ficus-winter"), "terminal-bud": look(1) }, { en: "All leaves dark and leathery, last summer's flush hardened at the tip, the lowest two shed; the terminal bud closed in its brown sheath.", de: "Alle Blätter dunkel und ledrig, der Austrieb des letzten Sommers an der Spitze ausgehärtet, die zwei untersten abgeworfen; die Endknospe in brauner Hülle geschlossen." }),
    stage(plant, "growth-resumes", { leaves: look(1, 1, "ficus-winter"), "upper-leaves": look(1, 1, "ficus-winter"), "lowest-leaves": look(0), veins: look(1, 1, "ficus-vein"), "lowest-veins": look(0), "lowest-petioles": look(0), compost: look(1) }, { "new-leaves": look(1, 1, "ficus-winter"), "terminal-bud": look(1, [1, 1.75], ["ficus-bud", "ficus-bud-swollen"]) }, { en: "The terminal bud lengthens to a green-brown cone of 3 to 5 cm.", de: "Die Endknospe streckt sich zu einem grünbraunen Kegel von 3 bis 5 cm." }),
    stage(plant, "bud-break", { leaves: look(1, 1, ["ficus-winter", "ficus-leaf"]), "upper-leaves": look(1, 1, ["ficus-winter", "ficus-upper"]), "lowest-leaves": look(1, 1, ["ficus-winter", "ficus-leaf"]), veins: look(1, 1, "ficus-vein"), "lowest-veins": look(1, 1, "ficus-vein"), "lowest-petioles": look(1), compost: look(1) }, { "new-leaves": look(1, [0.38, 0.68], "ficus-young"), "stipule-scales": look(1) }, { en: "The year begins one flush up: three small bright leaves of 8 to 15 cm unfold upright from the split sheath, its papery halves beside them.", de: "Das Jahr beginnt einen Austrieb höher: drei kleine, leuchtend hellgrüne Blätter von 8 bis 15 cm entfalten sich aufrecht aus der geplatzten Hülle, daneben ihre papierenen Hälften." }),
    stage(plant, "active-growth", { leaves: look(1), "upper-leaves": look(1, 1, "ficus-upper"), "lowest-leaves": look(1), veins: look(1, 1, "ficus-vein"), "lowest-veins": look(1, 1, "ficus-vein"), "lowest-petioles": look(1), compost: look(1) }, { "new-leaves": look(1, [0.68, 1], ["ficus-young", "ficus-fresh"]), "stipule-scales": look([1, 0]) }, { en: "The authored tree with the flush growing out above it: young leaves upright and fresher green, the lower ones hanging.", de: "Der gezeichnete Baum mit dem auswachsenden Austrieb darüber: junge Blätter aufrecht und frischer grün, die unteren hängend." }),
    stage(plant, "autumn-slowdown", { leaves: look(1, 1, ["ficus-leaf", "ficus-winter"]), "upper-leaves": look(1, 1, ["ficus-upper", "ficus-winter"]), "lowest-leaves": look(1, 1, ["ficus-leaf", "ficus-yellow"]), veins: look(1, 1, "ficus-vein"), "lowest-veins": look(1, 1, "ficus-vein"), "lowest-petioles": look(1), compost: look(1) }, { "new-leaves": look(1, 1, ["ficus-fresh", "ficus-winter"]), "terminal-bud": look(1, [0.5, 1]) }, { en: "All leaves harden and darken; the two lowest turn yellow-brown and are about to drop; the terminal bud closes.", de: "Alle Blätter härten aus und dunkeln nach; die zwei untersten werden gelbbraun und fallen bald; die Endknospe schließt sich." }),
  ],
  weather: {
    drought: { tissues: { leaves: { share: 1, size: 1, material: "ficus-dry" }, "upper-leaves": { share: 1, size: 1, material: "ficus-dry" }, "lowest-leaves": { share: 1, size: 1, material: "ficus-yellow" }, compost: { share: 1, size: 1, material: "compost-dry" } }, parts: [], pose: "drought-drooping", notes: { en: "The leaves hang lower on their petioles and turn dull olive; lower leaves yellow and drop, as the species does after any stress.", de: "Die Blätter hängen tiefer an ihren Stielen und werden matt oliv; untere Blätter vergilben und fallen, wie es die Art nach jedem Stress tut." } },
  },
  swatches: swatches({ "ficus-leaf": "leaf", "ficus-wood": "wood", terracotta: "terracotta", "potting-compost": "compost", "ficus-winter": "leaf", "ficus-vein": "young", "ficus-upper": "leaf", "ficus-fresh": "leaf", "ficus-young": "young", "ficus-yellow": "ochre", "ficus-dry": "dry", "ficus-bud": "brown", "ficus-bud-swollen": "ochre", "ficus-scale": "brown", "compost-dry": "soil" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
