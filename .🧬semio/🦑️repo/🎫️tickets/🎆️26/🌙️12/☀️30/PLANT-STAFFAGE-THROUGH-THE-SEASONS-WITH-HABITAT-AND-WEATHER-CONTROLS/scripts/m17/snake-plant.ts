/** 🐍️ The seasons of the snake plant (Dracaena trifasciata) indoors: `node snake-plant.ts [out.json]` writes `🗂️catalog/🌳️vegetation/snake-plant/🍂️season/🔣️.json`.
 *
 * The ten authored sword leaves stand all year and only change their green; the year shows in the offsets of the rhizome: a pale bud breaks the compost beside a rosette, young leaves rise rolled and narrow, reach half the length of the old blades and darken.
 *
 * @see ./lib.ts — organs as single meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { Vector2 } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, census, cross, look, mul, part, readPlant, SCALES, stage, tint, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { cone, heading, lean, plate, provenance, seated, swatches, idsOf } from "./lib.ts";

const plant = readPlant("snake-plant", { wood: [], foliage: ["sansevieria-leaf"] });
const SOIL = 0.232;

/** 🌱️ An offset of the rhizome: where it breaks the compost (ahead, left), the direction it lies from the pot axis, and its young leaves as [length, lean off plumb, turn of the blade face, shift along the rhizome]. */
const pups = [
  { at: [-0.05, -0.054] as const, leaves: [[0.3, 7, 20, 0], [0.22, 13, 75, 0.014]] as const },
  { at: [0.06, 0.027] as const, leaves: [[0.27, 13, 35, 0]] as const },
];

const lanceolate = (length: number, half: number): Vector2[] => [[0, 0], [0, -0.3 * half], [0.3 * length, -0.9 * half], [0.55 * length, -half], [0.8 * length, -0.62 * half], [length, 0], [0.8 * length, 0.62 * half], [0.55 * length, half], [0.3 * length, 0.9 * half], [0, 0.3 * half]];

const young = { material: "sansevieria-young", tone: 0.62, prefix: "pup-leaf" };
const pale = { material: "sansevieria-bud", tone: 0.74, prefix: "pup-bud" };

function youngLeaves(scale: Scale) {
  const half = scale === 200 ? 0.022 : 0.016;
  const pairs = pups.flatMap((pup, p) => pup.leaves.map(([length, off, face, shift], i) => {
    const out: Vec = [pup.at[0], 0, pup.at[1]];
    const foot: Vec = add([pup.at[0], SOIL - 0.006, pup.at[1]], mul(out, shift / Math.hypot(...pup.at)));
    const up = lean(out, off);
    const across = cross(up, lean(heading(face + (Math.atan2(pup.at[1], pup.at[0]) * 180) / Math.PI), 90));
    return [plate(plant, "pot", foot, up, across, lanceolate(length, half * (0.8 + 0.2 * (length / 0.3))), 0.006, young, p * 2 + i + 1), foot] as const;
  }));
  seated(plant, pairs, 0.012);
  return pairs.map(([solid]) => solid);
}

function buds() {
  const [length, radius] = [0.045, 0.007];
  const pairs = pups.map((pup, p) => {
    const out: Vec = [pup.at[0], 0, pup.at[1]];
    const foot: Vec = [pup.at[0], SOIL - 0.004, pup.at[1]];
    return [cone(plant, "pot", foot, add(foot, mul(lean(out, 6 + 5 * p), length * (1 - 0.25 * p))), radius, 0.0015, pale, p + 1), foot] as const;
  });
  seated(plant, pairs, 0.012);
  return pairs.map(([solid]) => solid);
}

const parts = [
  part("pup-buds", { en: "Buds of the rhizome offsets", de: "Knospen der Rhizomausläufer" }, "base", 0.01, { 50: buds() }, {
    en: "1:50: two pointed buds of 3 to 4.5 cm by 14 mm where the rhizome breaks the compost; 1:100, 1:200 and 1:500: below the printable feature.",
    de: "1:50: zwei spitze Knospen von 3 bis 4,5 cm auf 14 mm, wo das Rhizom die Erde durchbricht; 1:100, 1:200 und 1:500: unter der druckbaren Größe.",
  }),
  part("pup-leaves", { en: "Young leaves of the offsets", de: "Jungblätter der Ausläufer" }, "base", 0.12, { 50: youngLeaves(50), 100: youngLeaves(100), 200: youngLeaves(200) }, {
    en: "1:50 and 1:100: three narrow young blades of 22 to 30 cm by 3 cm in two offsets, each one plate that grows about its foot in the compost; their cross bands lie below the line width on a blade 0.6 mm wide on paper and are left out; 1:200: the same blades 4.4 cm wide; 1:500: below the printable feature.",
    de: "1:50 und 1:100: drei schmale Jungblätter von 22 bis 30 cm auf 3 cm in zwei Ausläufern, jedes eine Platte, die um ihren Fuß in der Erde wächst; ihre Querbänder liegen auf einem Blatt von 0,6 mm Papierbreite unter der Strichstärke und entfallen; 1:200: dieselben Blätter 4,4 cm breit; 1:500: unter der druckbaren Größe.",
  }, "leaf-blades"),
];

const season: Season = {
  asset: plant.id,
  provenance: provenance("Handcrafted from the habitat calendar; habit after the species description in the references of the habitat file.", "Von Hand nach dem Standortkalender gebaut; Wuchs nach der Artbeschreibung in den Quellen der Standortdatei."),
  poses: {
    "still-air": { en: "Still air", de: "Ruhende Luft" },
    "ventilation-draught": { en: "Draught from a tilted window", de: "Luftzug aus einem gekippten Fenster" },
    "freshly-watered": { en: "Freshly watered", de: "Frisch gegossen" },
    "night-stomata-open": { en: "Night, stomata open (CAM)", de: "Nacht, Spaltöffnungen offen (CAM)" },
  },
  materials: [
    tint("sansevieria-winter", { en: "Sword leaf in winter rest (dull dark green)", de: "Schwertblatt in Winterruhe (stumpfes Dunkelgrün)" }, "#46553f"),
    tint("sansevieria-band", { en: "Cross band (pale grey-green)", de: "Querband (helles Graugrün)" }, "#8da283"),
    tint("sansevieria-band-dull", { en: "Cross band in winter rest (dull grey-green)", de: "Querband in Winterruhe (stumpfes Graugrün)" }, "#7c8b74"),
    tint("sansevieria-young", { en: "Young sword leaf (light green)", de: "Junges Schwertblatt (hellgrün)" }, "#86a468"),
    tint("sansevieria-bud", { en: "Offset bud (pale green)", de: "Ausläuferknospe (blassgrün)" }, "#b3c492"),
    tint("sansevieria-dry", { en: "Sword leaf after drought (grey olive, wrinkled)", de: "Schwertblatt nach Trockenheit (grauoliv, runzelig)" }, "#6f7453"),
    tint("compost-dry", { en: "Dry potting compost", de: "Trockene Topferde" }, "#77634e", { emissivity: 0.95 }),
  ],
  colours: { "sansevieria-leaf": "#3f5c3d", "glazed-stoneware": "#4b4e51", "potting-compost": "#3d2f25" },
  tissues: [
    { id: "leaves", title: { en: "Sword leaves", de: "Schwertblätter" }, materials: ["sansevieria-leaf"], ids: idsOf(plant, ["sansevieria-leaf"], (id, bone) => bone.startsWith("leaf-") && !id.startsWith("band-")), pivot: "centre" },
    { id: "bands", title: { en: "Pale cross bands", de: "Helle Querbänder" }, materials: ["sansevieria-leaf"], ids: ["band-"], pivot: "centre" },
    { id: "compost", title: { en: "Compost", de: "Topferde" }, materials: ["potting-compost"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { leaves: look(1, 1, "sansevieria-winter"), bands: look(1, 1, "sansevieria-band-dull"), compost: look(1, 1, "compost-dry") }, {}, { en: "Ten dull dark blades in dry compost, no young shoots.", de: "Zehn stumpf dunkelgrüne Blätter in trockener Erde, keine Jungtriebe." }),
    stage(plant, "growth-resumes", { leaves: look(1, 1, ["sansevieria-winter", "sansevieria-leaf"]), bands: look(1, 1, ["sansevieria-band-dull", "sansevieria-band"]), compost: look(1, 1, ["compost-dry", "potting-compost"]) }, { "pup-buds": look(1, [0.4, 1]) }, { en: "The blades fill and freshen; two pale buds break the compost.", de: "Die Blätter werden prall und frischer; zwei blasse Knospen durchbrechen die Erde." }),
    stage(plant, "pup-growth", { leaves: look(1), bands: look(1, 1, "sansevieria-band"), compost: look(1) }, { "pup-leaves": look(1, [0.3, 0.67], ["sansevieria-bud", "sansevieria-young"]) }, { en: "Narrow light-green young leaves of 8 to 20 cm stand among the old blades.", de: "Schmale hellgrüne Jungblätter von 8 bis 20 cm stehen zwischen den alten Blättern." }),
    stage(plant, "active-growth", { leaves: look(1), bands: look(1, 1, "sansevieria-band"), compost: look(1) }, { "pup-leaves": look(1, [0.67, 1], "sansevieria-young") }, { en: "The authored plant, the young leaves reaching half the length of the old ones.", de: "Die gezeichnete Pflanze, die Jungblätter erreichen die halbe Länge der alten." }),
    stage(plant, "autumn-slowdown", { leaves: look(1, 1, ["sansevieria-leaf", "sansevieria-winter"]), bands: look(1, 1, ["sansevieria-band", "sansevieria-band-dull"]), compost: look(1, 1, ["potting-compost", "compost-dry"]) }, { "pup-leaves": look(1, 1, ["sansevieria-young", "sansevieria-winter"]) }, { en: "Growth stops, the young leaves darken to the tone of the old ones, the compost dries.", de: "Das Wachstum ruht, die Jungblätter dunkeln auf den Ton der alten nach, die Erde trocknet ab." }),
  ],
  weather: {
    drought: { tissues: { leaves: { share: 1, size: 1, material: "sansevieria-dry" }, compost: { share: 1, size: 1, material: "compost-dry" } }, parts: [], pose: "drought-stressed", notes: { en: "After weeks without water the blades splay outwards and turn grey olive, the compost pales; nothing is shed.", de: "Nach Wochen ohne Wasser spreizen sich die Blätter nach außen und werden grauoliv, die Erde wird hell; nichts fällt ab." } },
  },
  swatches: swatches({ "sansevieria-leaf": "leaf", "glazed-stoneware": "pot", "potting-compost": "compost", "sansevieria-winter": "leaf", "sansevieria-band": "young", "sansevieria-band-dull": "young", "sansevieria-young": "young", "sansevieria-bud": "young", "sansevieria-dry": "dry", "compost-dry": "soil" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
