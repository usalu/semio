/** 🎋️ The seasons of yellow-groove bamboo (Phyllostachys aureosulcata): olive winter foliage, the spring leaf change, shoots in their sheaths, young branchless canes, their first bright foliage, the full summer clump.
 *
 * The clump keeps six culms: the two youngest (5 and 6) are this year's. They are missing from the leaf change until their shoots have grown into them, as if the two oldest canes had been thinned out in late winter.
 *
 * `node bamboo-clump.ts [out.json]` writes the season file (default: the catalog).
 *
 * @see ./grass.ts — the swept solids
 * @see ../kit/🟦️.ts — the season kit
 */
import { readFileSync } from "node:fs";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody, Tissue } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { UP, add, blob, census, len, look, mix, mul, part, readPlant, sub, tint, unit, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { between, blade, bodyOf, compass, pointsOf, stalk, swatchesOf, t } from "./grass.ts";

const plant = readPlant("bamboo-clump", { wood: ["bamboo-culm"], foliage: ["bamboo-leaf"] });
const YOUNG = [5, 6];
const calendar = JSON.parse(readFileSync(`${plant.folder}/🌱️habitat/🔣️.json`, "utf8")).habitat.calendar as { id: string; title: { en: string; de: string } }[];
const SCALES: readonly Scale[] = [50, 100, 200, 500];

//#region 🧫️ Tissues
/** 🔢️ The culm a bone belongs to. */
const culmOf = (bone: string): number | undefined => {
  const found = /^(?:culm|fol)-(\d)/.exec(bone);
  return found ? Number(found[1]) : undefined;
};

/** 🧮️ The id prefixes that tell the solids of the young culms from those of the old ones, per material, over the asset and every rendition at every scale: the id up to its first number where that decides, else the whole id (ending in `$`). */
function prefixes(material: string): { readonly old: string[]; readonly young: string[] } {
  const bodies: { id: string; bone: string; material: string }[] = [];
  for (const scale of SCALES) bodies.push(...bodyOf(plant, scale));
  for (const style of ["goofy", "aquarell", "manga", "futuristic", "retro"]) {
    const volumes = JSON.parse(readFileSync(`${plant.folder}/🎭️styles/${style}/🔣️.json`, "utf8")).rendition.volumes as Record<string, { body: { id: string; bone: string; material: string }[] }>;
    for (const volume of Object.values(volumes)) bodies.push(...volume.body);
  }
  const groups = new Map<string, Set<"old" | "young">>();
  const stem = (id: string): string => /^[a-z-]*\d+/.exec(id)?.[0] ?? `${id}$`;
  const mine = bodies.filter((solid) => solid.material === material && culmOf(solid.bone) !== undefined);
  for (const solid of mine) {
    const group = YOUNG.includes(culmOf(solid.bone)!) ? "young" : "old";
    groups.set(stem(solid.id), (groups.get(stem(solid.id)) ?? new Set()).add(group));
  }
  const out = { old: new Set<string>(), young: new Set<string>() };
  for (const solid of mine) {
    const group = YOUNG.includes(culmOf(solid.bone)!) ? "young" : "old";
    out[group].add(groups.get(stem(solid.id))!.size === 1 ? stem(solid.id) : `${solid.id}$`);
  }
  for (const x of out.old) for (const y of out.young) if (!x.endsWith("$") && !y.endsWith("$") && (x.startsWith(y) || y.startsWith(x))) throw new Error(`prefixes "${x}" and "${y}" of ${material} collide`);
  return { old: [...out.old].sort(), young: [...out.young].sort() };
}
const wood = prefixes("bamboo-culm");
const leaf = prefixes("bamboo-leaf");
const branchOnly = (ids: readonly string[]): string[] => ids.filter((id) => /^b\d$/.test(id));
/** 〰️ The ids of the drawn node rings of culms: marks without a material, bound to the wood of their culm. */
const nodeMarks = (culms: readonly number[]): string[] => culms.flatMap((k) => [`culm-${k}-a-nodes`, `culm-${k}-b-nodes`, `culm-${k}-c-nodes`, `fol-${k}-nodes`]);
/** 🍂️ The whole ids of the leaf solids of the old culms, over the asset and every rendition at every scale, split by a hash of the id: `shed` is the third that yellows, falls and is replaced in spring, `kept` the rest. */
function oldLeaves(): { readonly kept: string[]; readonly shed: string[] } {
  const bodies: { id: string; bone: string; material: string }[] = [];
  for (const scale of SCALES) bodies.push(...bodyOf(plant, scale));
  for (const style of ["goofy", "aquarell", "manga", "futuristic", "retro"]) {
    const volumes = JSON.parse(readFileSync(`${plant.folder}/🎭️styles/${style}/🔣️.json`, "utf8")).rendition.volumes as Record<string, { body: { id: string; bone: string; material: string }[] }>;
    for (const volume of Object.values(volumes)) bodies.push(...volume.body);
  }
  const hash = (id: string): number => [...id].reduce((h, c) => Math.imul(h ^ c.charCodeAt(0), 0x01000193) >>> 0, 0x811c9dc5);
  const old = new Set<string>();
  const young = new Set<string>();
  for (const solid of bodies) if (solid.material === "bamboo-leaf" && culmOf(solid.bone) !== undefined) (YOUNG.includes(culmOf(solid.bone)!) ? young : old).add(solid.id);
  const young_ = (id: string): boolean => young.has(id) || leaf.young.some((prefix) => (prefix.endsWith("$") ? id === prefix.slice(0, -1) : id.startsWith(prefix)));
  const mine = [...old].filter((id) => !young_(id)).sort();
  return { kept: mine.filter((id) => (hash(id) >>> 7) % 3 !== 0).map((id) => `${id}$`), shed: mine.filter((id) => (hash(id) >>> 7) % 3 === 0).map((id) => `${id}$`) };
}
const foliage = oldLeaves();
const tissues: Tissue[] = [
  { id: "old-wood", title: t("Old culms and their branches", "Alte Halme und ihre Äste"), materials: ["bamboo-culm"], ids: wood.old, strokes: nodeMarks([1, 2, 3, 4]), pivot: "base" },
  { id: "old-leaves", title: t("Lasting foliage of the old culms", "Bleibendes Laub der alten Halme"), materials: ["bamboo-leaf"], ids: foliage.kept, pivot: "base" },
  { id: "shed-leaves", title: t("Oldest leaves of the old culms, shed and replaced in spring", "Älteste Blätter der alten Halme, im Frühjahr abgeworfen und ersetzt"), materials: ["bamboo-leaf"], ids: foliage.shed, pivot: "base" },
  { id: "young-culms", title: t("This year's culms", "Diesjährige Halme"), materials: ["bamboo-culm"], ids: wood.young.filter((id) => !branchOnly(wood.young).includes(id)), strokes: nodeMarks(YOUNG), pivot: "base" },
  { id: "young-branches", title: t("Branches of this year's culms", "Äste der diesjährigen Halme"), materials: ["bamboo-culm"], ids: branchOnly(wood.young), pivot: "base" },
  { id: "young-leaves", title: t("Foliage of this year's culms", "Laub der diesjährigen Halme"), materials: ["bamboo-leaf"], ids: leaf.young, pivot: "base" },
];
//#endregion

/** 📍️ The axis of a culm from the ground to its tip, through the origins of its bones. */
function axisOf(k: number): Vec[] {
  const tip = plant.frames[`fol-${k}`]!;
  const length = plant.asset.rig.bones.find((bone) => bone.id === `fol-${k}`)!.lengthM;
  return [...["a", "b", "c"].map((s) => plant.frames[`culm-${k}-${s}`]!.o as Vec), tip.o as Vec, add(tip.o as Vec, mul(tip.u as Vec, length))];
}

/** 🧶️ A path cut into pieces of about `step` metres. */
function stepped(path: readonly Vec[], step: number): Vec[] {
  const out: Vec[] = [path[0]!];
  for (let i = 1; i < path.length; i++) {
    const pieces = Math.max(1, Math.round(len(sub(path[i]!, path[i - 1]!)) / step));
    for (let j = 1; j <= pieces; j++) out.push(mix(path[i - 1]!, path[i]!, j / pieces));
  }
  return out;
}

//#region 🌱️ Shoots and canes
/** 🌱️ A new shoot at the foot of each of this year's culms: a stout pointed cone wrapped in overlapping sheaths, 1.0 and 0.75 m at full size. */
function shoots(scale: Scale): VolumeSolid[] {
  return YOUNG.map((k, i) => {
    const frame = plant.frames[`culm-${k}-a`]!;
    const height = [1.0, 0.75][i]!;
    const girth = [0.021, 0.018][i]! * (scale === 200 ? 1.15 : scale === 500 ? 1.6 : 1);
    const path = Array.from({ length: 9 }, (_, j) => add(frame.o as Vec, mul(frame.u as Vec, (height * j) / 8)));
    const radius = (s: number): number => (s === 0 ? 0.0004 : girth * (s < 0.2 ? 0.92 + 0.4 * s : Math.max(0.03, 1 - ((s - 0.2) / 0.8) ** 1.5)) * (1 + 0.07 * Math.cos(s * 8 * Math.PI)));
    return stalk(plant, `culm-${k}-a`, `shoot-${k}`, path, radius, 8, { material: "bamboo-shoot", tone: 0.44, slender: scale === 500 });
  });
}

/** 🎍️ This year's canes while they extend: one branchless, tapering stalk with swollen nodes along the axis of the culm it becomes, carried by its lowest bone so that it grows from the ground. */
function canes(scale: Scale): VolumeSolid[] {
  return YOUNG.map((k, i) => {
    const path = stepped(axisOf(k), 0.115);
    const girth = [0.0125, 0.0105][i]! * (scale === 50 ? 1 : scale === 100 ? 1.1 : scale === 200 ? 1.5 : 2.6);
    const radius = (s: number): number => {
      const j = Math.round(s * (path.length - 1));
      return j === 0 ? 0.0004 : girth * (1 - 0.72 * s ** 1.3) * (j % 2 === 0 ? 1.14 : 1);
    };
    return stalk(plant, `culm-${k}-a`, `cane-young-${k}`, path, radius, 8, { material: "bamboo-culm-young", tone: 0.5, slender: true });
  });
}
//#endregion

//#region 🍂️ Leaf change
/** 🍂️ The shed leaves of spring on the litter bed: small yellow lance blades lying flat, every one turned its own way. */
function fallen(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  const [count, length, width] = scale === 50 ? [64, 0.11, 0.017] : scale === 100 ? [34, 0.13, 0.024] : [14, 0.2, 0.045];
  return Array.from({ length: count }, (_, i) => {
    const key = `fallen/${scale}/${i}`;
    const centre: Vec = [-0.1 + 0.72 * Math.sqrt((i + 0.5) / count) * Math.cos(i * 2.39996), 0.036, 0.43 * Math.sqrt((i + 0.5) / count) * Math.sin(i * 2.39996)];
    const heading = between(`${key}/turn`, 0, Math.PI);
    const own = length * between(`${key}/len`, 0.75, 1.2);
    const path = Array.from({ length: 5 }, (_, j) => add(centre, add(mul(compass(heading + 0.3 * (j / 4 - 0.5) * between(`${key}/curl`, -1, 1)), (j / 4 - 0.5) * own), [0, 0.008 * between(`${key}/lift/${j}`, 0, 1), 0])));
    return blade(plant, "root-plate", `fallen-${String(i + 1).padStart(2, "0")}`, path, (s) => width * Math.sin(Math.PI * (0.08 + 0.86 * s)) ** 0.8, 0.0015, { material: "bamboo-leaf-fallen", tone: 0.7 });
  });
}
//#endregion

//#region ❄️ Snow
/** ❄️ Snow on the litter bed inside the barrier. */
function snowBed(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-bed" };
  if (scale === 500) return [];
  const lumps: [number, number, number, number, number][] = [[-0.55, 0.1, 0.24, 0.2, 0.04], [-0.1, -0.2, 0.26, 0.2, 0.045], [0.35, 0.15, 0.24, 0.22, 0.04], [-0.3, 0.3, 0.2, 0.14, 0.035], [0.1, 0.3, 0.18, 0.13, 0.03], [0.45, -0.28, 0.17, 0.14, 0.03]];
  return lumps.slice(0, scale === 200 ? 3 : 6).map(([x, z, a, b, depth], i) => blob(plant, "root-plate", [x, 0.032 + depth * 0.4, z], [1, 0, 0.3 * (i % 2 ? 1 : -1)], UP, [a, depth, b], dress, i + 1));
}

/** ❄️ Snow on the old culms: at the fine scales a ridge on the outer half of the highest primary branches, at the coarse scales one on each nodding top. */
function snowBranches(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-branch" };
  if (scale === 200 || scale === 500) {
    const [depth, across] = scale === 200 ? [0.045, 0.09] : [0.09, 0.2];
    return [1, 2, 3, 4].map((k, i) => {
      const frame = plant.frames[`fol-${k}`]!;
      const length = plant.asset.rig.bones.find((bone) => bone.id === `fol-${k}`)!.lengthM;
      return blob(plant, `fol-${k}`, add(add(frame.o as Vec, mul(frame.u as Vec, length * 0.55)), [0, depth * 0.6, 0]), frame.u as Vec, UP, [length * 0.33, depth, across], dress, i + 1);
    });
  }
  const [count, depth, across] = scale === 50 ? [26, 0.014, 0.03] : [16, 0.022, 0.045];
  const ridges = bodyOf(plant, scale)
    .filter((solid) => /^b[1-4]-\d+p$/.test(solid.id))
    .map((solid) => {
      const points = pointsOf(plant, solid);
      const axis = axisOf(Number(solid.id[1]));
      const off = (p: Vec): number => Math.min(...axis.map((a) => Math.hypot(p[0] - a[0], p[2] - a[2]) + Math.abs(p[1] - a[1]) * 0.2));
      const foot = points.reduce((best, p) => (off(p) < off(best) ? p : best));
      const tip = points.reduce((best, p) => (len(sub(p, foot)) > len(sub(best, foot)) ? p : best));
      return { solid, foot, tip };
    })
    .filter((ridge) => len(sub(ridge.tip, ridge.foot)) > 0.25)
    .sort((a, b) => b.tip[1] - a.tip[1]);
  const chosen: typeof ridges = [];
  for (const ridge of ridges) {
    if (chosen.length >= count) break;
    if (chosen.every((other) => len(sub(other.tip, ridge.tip)) > 0.22)) chosen.push(ridge);
  }
  return chosen.map((ridge, i) => {
    const reach = len(sub(ridge.tip, ridge.foot));
    return blob(plant, ridge.solid.bone, add(mix(ridge.foot, ridge.tip, 0.62), [0, depth * 0.5, 0]), unit(sub(ridge.tip, ridge.foot)), UP, [Math.min(0.16, reach * 0.3), depth, across], dress, i + 1);
  });
}
//#endregion

const each = (make: (scale: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((scale) => [scale, make(scale)]));
const stage = (id: string, looks: StageBody["tissues"], parts: StageBody["parts"], en: string, de: string): StageBody => ({ stage: id, title: calendar.find((c) => c.id === id)!.title, tissues: looks, parts, notes: t(en, de) });
const noYoung = { "young-culms": look(0), "young-branches": look(0), "young-leaves": look(0) };

const season: Season = {
  asset: "bamboo-clump",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: t("Seasons of Phyllostachys aureosulcata after the habitat calendar and its references. The clump keeps six culms: culms 5 and 6 are this year's and replace two canes thinned out in late winter.", "Jahreslauf von Phyllostachys aureosulcata nach dem Habitatkalender und seinen Quellen. Der Horst behält sechs Halme: die Halme 5 und 6 sind die diesjährigen und ersetzen zwei im Spätwinter ausgelichtete.") },
  poses: { "summer-calm": t("Calm", "Windstill"), "fresh-breeze": t("Fresh breeze", "Frische Brise"), "storm-bent": t("Storm, culms bent", "Sturm, Halme gebogen") },
  materials: [
    tint("bamboo-leaf-winter", t("Olive winter leaves", "Olivgrüne Winterblätter"), "#7b8451"),
    tint("bamboo-leaf-yellowing", t("Yellowing old leaves", "Vergilbende alte Blätter"), "#b5a652"),
    tint("bamboo-leaf-young", t("Bright young leaves", "Hellgrüne junge Blätter"), "#86a85b"),
    tint("bamboo-leaf-fallen", t("Fallen yellow leaves", "Abgefallene gelbe Blätter"), "#c1a766"),
    tint("bamboo-leaf-dry", t("Rolled dry leaves", "Eingerollte trockene Blätter"), "#8d9569"),
    tint("bamboo-leaf-frosted", t("Frost-curled leaves", "Frostgerollte Blätter"), "#7f8759"),
    tint("bamboo-leaf-snowed", t("Snow-laden leaves", "Schneebeladene Blätter"), "#cfd6c9"),
    tint("bamboo-culm-winter", t("Yellow-green winter culm", "Gelbgrüner Winterhalm"), "#a2a356", { emissivity: 0.9 }),
    tint("bamboo-culm-young", t("Young culm with white bloom", "Junger, weiß bereifter Halm"), "#8eac85", { emissivity: 0.9 }),
    tint("bamboo-shoot", t("Shoot sheaths, olive-buff with purple streaks", "Sprossscheiden, olivbeige mit violetten Streifen"), "#8b785f", { emissivity: 0.92 }),
    tint("bamboo-sheath", t("Papery dry sheaths", "Papierartige trockene Scheiden"), "#c8b68f", { emissivity: 0.92 }),
    tint("snow", t("Snow", "Schnee"), "#f2f5f7", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
  ],
  colours: { "bamboo-culm": "#8a9a4f", "bamboo-leaf": "#648a4e", "leaf-litter": "#b29a6b", "hdpe-root-barrier": "#2f3133" },
  tissues,
  parts: [
    part("new-shoots", t("New shoots in their sheaths", "Neue Sprosse in ihren Scheiden"), "base", 0.9, each(shoots), t("Two shoots at every scale, thickened at 1:200 and 1:500 so that they stay printable; a shoot leaves the soil at its full girth and only lengthens.", "Zwei Sprosse in jedem Maßstab, bei 1:200 und 1:500 verdickt, damit sie druckbar bleiben; ein Spross tritt in voller Dicke aus dem Boden und streckt sich nur."), "culms"),
    part("young-canes", t("Extending young canes", "Sich streckende junge Halme"), "base", 1.6, each(canes), t("Two canes at every scale along the axes of the culms they become, thickened towards the coarse scales; a cane keeps its girth while it extends.", "Zwei Halme in jedem Maßstab entlang der Achsen der Halme, zu denen sie werden, zu den groben Maßstäben hin verdickt; ein Halm behält seine Dicke, während er sich streckt."), "culms"),
    part("fallen-leaves", t("Shed leaves on the bed", "Abgeworfene Blätter auf dem Beet"), "centre", 0.15, each(fallen), t("64 leaves at 1:50, 34 at 1:100, 14 enlarged at 1:200; none at 1:500, where they are below the printable feature.", "64 Blätter bei 1:50, 34 bei 1:100, 14 vergrößerte bei 1:200; keine bei 1:500, dort unter der druckbaren Größe.")),
    part("snow-bed", t("Snow on the bed", "Schnee auf dem Beet"), "centre", 0, each(snowBed), t("Six lumps, three at 1:200; none at 1:500, where the plant has no bed.", "Sechs Polster, drei bei 1:200; keine bei 1:500, wo die Pflanze kein Beet hat.")),
    part("snow-branches", t("Snow on the branches", "Schnee auf den Ästen"), "centre", 0, each(snowBranches), t("Ridges on the highest primary branches of the old culms (26 at 1:50, 16 at 1:100); at 1:200 and 1:500, which have no branches, one ridge on each nodding top.", "Wülste auf den höchsten Hauptästen der alten Halme (26 bei 1:50, 16 bei 1:100); bei 1:200 und 1:500 ohne Äste je ein Wulst auf jeder nickenden Spitze.")),
  ],
  stages: [
    stage("winter-hue", { "old-wood": look(1, 1, ["bamboo-culm", "bamboo-culm-winter"]), "old-leaves": look([1, 0.95], [1, 0.97], ["bamboo-leaf", "bamboo-leaf-winter"]), "shed-leaves": look([1, 0.95], [1, 0.97], ["bamboo-leaf", "bamboo-leaf-winter"]), "young-culms": look(1, 1, ["bamboo-culm", "bamboo-culm-winter"]), "young-branches": look(1, 1, ["bamboo-culm", "bamboo-culm-winter"]), "young-leaves": look([1, 0.95], [1, 0.97], ["bamboo-leaf", "bamboo-leaf-winter"]) }, {}, "Evergreen but duller: the leaves turn olive and curl a little, the culms yellow-green.", "Immergrün, aber stumpfer: die Blätter werden oliv und rollen sich leicht ein, die Halme gelbgrün."),
    stage("old-leaf-shed", { "old-wood": look(1, 1, ["bamboo-culm-winter", "bamboo-culm"]), "old-leaves": look(0.95, [0.97, 1], ["bamboo-leaf-winter", "bamboo-leaf"]), "shed-leaves": look([0.95, 0.6, 0.05], [0.97, 1], ["bamboo-leaf-winter", "bamboo-leaf-yellowing"]), ...noYoung }, { "fallen-leaves": look([0, 1]) }, "The two oldest canes are thinned out; the oldest third of the leaves yellows among the green and falls onto the bed, the new leaves are still tight spears at the twig ends, too fine to draw.", "Die zwei ältesten Halme sind ausgelichtet; das älteste Drittel der Blätter vergilbt zwischen den grünen und fällt auf das Beet, die neuen Blätter sind noch enge Spieße an den Zweigenden, zu fein zum Zeichnen."),
    stage("shooting", { "old-wood": look(1), "old-leaves": look([0.95, 1]), "shed-leaves": look([0.05, 0, 0.5], [1, 0.85, 0.95], ["bamboo-leaf-yellowing", "bamboo-leaf-young"]), ...noYoung }, { "new-shoots": { ...look(1, [0.25, 0.4, 0.6, 0.8, 1]), girth: [4, 2.5, 1.67, 1.25, 1] }, "fallen-leaves": look([1, 0.6]) }, "Two pointed shoots in olive-buff sheaths rise from the soil beside the old culms; the old canopy fills with new leaves.", "Zwei spitze Sprosse in olivbeigen Scheiden steigen neben den alten Halmen aus dem Boden; die alte Krone füllt sich mit neuen Blättern."),
    stage("culm-extension", { "old-wood": look(1), "old-leaves": look(1), "shed-leaves": look([0.5, 1], [0.95, 1], ["bamboo-leaf-young", "bamboo-leaf"]), ...noYoung }, { "new-shoots": look(1, 1, ["bamboo-shoot", "bamboo-sheath"]), "young-canes": { ...look(1, [0.3, 0.475, 0.65, 0.825, 1]), girth: [3.33, 2.1, 1.54, 1.21, 1] }, "fallen-leaves": look([0.6, 0.2]) }, "The young canes shoot up branchless, fresh green under a white bloom, out of their drying basal sheaths.", "Die jungen Halme schießen astlos, frischgrün unter weißem Reif, aus ihren trocknenden Basisscheiden empor."),
    stage("new-foliage", { "old-wood": look(1), "old-leaves": look(1), "shed-leaves": look(1), "young-culms": look(1, 1, ["bamboo-culm-young", "bamboo-culm"]), "young-branches": look(1, 1, ["bamboo-culm-young", "bamboo-culm"]), "young-leaves": look([0, 1], [0.6, 1, 1], ["bamboo-leaf-young", "bamboo-leaf"]) }, { "new-shoots": look([1, 0], 1, "bamboo-sheath"), "fallen-leaves": look([0.2, 0]) }, "The branches of the young culms are out and their small bright leaves unfold one fan after the other.", "Die Äste der jungen Halme sind ausgetrieben, ihre kleinen hellgrünen Blätter entfalten sich Fächer um Fächer."),
    stage("summer-full", { "old-wood": look(1), "old-leaves": look(1), "shed-leaves": look(1), "young-culms": look(1), "young-branches": look(1), "young-leaves": look(1) }, {}, "The plant as drawn: six culms with dense fans of drooping mid-green leaves.", "Die Pflanze wie gezeichnet: sechs Halme mit dichten Fächern hängender, mittelgrüner Blätter."),
  ],
  weather: {
    snow: { tissues: { "old-leaves": { share: 0.95, size: 0.95, material: "bamboo-leaf-snowed" }, "shed-leaves": { share: 0.95, size: 0.95, material: "bamboo-leaf-snowed" }, "young-leaves": { share: 0.95, size: 0.95, material: "bamboo-leaf-snowed" } }, parts: ["snow-bed", "snow-branches"], pose: "wet-snow", notes: t("Snow loads the leaf fans and lies as ridges on the branches and on the bed.", "Schnee belastet die Blattfächer und liegt als Wulst auf den Ästen und auf dem Beet.") },
    drought: { tissues: { "old-leaves": { share: 0.9, size: 0.9, material: "bamboo-leaf-dry" }, "shed-leaves": { share: 0.6, size: 0.9, material: "bamboo-leaf-dry" }, "young-leaves": { share: 0.9, size: 0.9, material: "bamboo-leaf-dry" } }, parts: [], notes: t("The leaves roll lengthwise to save water and look thin and grey-green; the oldest drop.", "Die Blätter rollen sich längs ein, um Wasser zu sparen, und wirken schmal und graugrün; die ältesten fallen.") },
    frost: { tissues: { "old-leaves": { share: 1, size: 0.92, material: "bamboo-leaf-frosted" }, "shed-leaves": { share: 1, size: 0.92, material: "bamboo-leaf-frosted" }, "young-leaves": { share: 1, size: 0.92, material: "bamboo-leaf-frosted" } }, parts: [], notes: t("In hard frost the leaves curl lengthwise and dull.", "Bei starkem Frost rollen sich die Blätter längs ein und werden stumpf.") },
  },
  swatches: swatchesOf(plant, {
    goofy: { "bamboo-leaf-winter": "grass", "bamboo-leaf-yellowing": "sunflower", "bamboo-leaf-young": "grass", "bamboo-leaf-fallen": "sunflower", "bamboo-leaf-dry": "shade", "bamboo-leaf-frosted": "shade", "bamboo-leaf-snowed": "cream", "bamboo-culm-winter": "sunflower", "bamboo-culm-young": "sky", "bamboo-shoot": "shade", "bamboo-sheath": "cream", snow: "cream" },
    aquarell: { "bamboo-leaf-winter": "sap-green", "bamboo-leaf-yellowing": "yellow-ochre", "bamboo-leaf-young": "sap-green-pale", "bamboo-leaf-fallen": "yellow-ochre-pale", "bamboo-leaf-dry": "neutral-tint-pale", "bamboo-leaf-frosted": "neutral-tint-pale", "bamboo-leaf-snowed": "shadow-blue", "bamboo-culm-winter": "yellow-ochre", "bamboo-culm-young": "sap-green-pale", "bamboo-shoot": "sepia", "bamboo-sheath": "yellow-ochre-pale", snow: "paper" },
    manga: { "bamboo-leaf-winter": "tone-light", "bamboo-leaf-yellowing": "tone-light", "bamboo-leaf-young": "white", "bamboo-leaf-fallen": "white", "bamboo-leaf-dry": "tone-light", "bamboo-leaf-frosted": "tone-dark", "bamboo-leaf-snowed": "white", "bamboo-culm-winter": "white", "bamboo-culm-young": "white", "bamboo-shoot": "tone-dark", "bamboo-sheath": "tone-light", snow: "white" },
    futuristic: { "bamboo-leaf-winter": "visor", "bamboo-leaf-yellowing": "hull-lift", "bamboo-leaf-young": "cyan", "bamboo-leaf-fallen": "hull-lift", "bamboo-leaf-dry": "hull-lift", "bamboo-leaf-frosted": "hull", "bamboo-leaf-snowed": "holo", "bamboo-culm-winter": "hull-lift", "bamboo-culm-young": "holo", "bamboo-shoot": "hull-deep", "bamboo-sheath": "hull-lift", snow: "glow" },
    retro: { "bamboo-leaf-winter": "teal-flat", "bamboo-leaf-yellowing": "mustard-flat", "bamboo-leaf-young": "teal-flat", "bamboo-leaf-fallen": "mustard-flat", "bamboo-leaf-dry": "mustard-flat", "bamboo-leaf-frosted": "brown-black", "bamboo-leaf-snowed": "cream", "bamboo-culm-winter": "mustard-flat", "bamboo-culm-young": "teal-flat", "bamboo-shoot": "brown-black", "bamboo-sheath": "cream", snow: "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const tissue of tissues) console.log(tissue.id, tissue.ids!.length, tissue.ids!.slice(0, 14).join(" "));
for (const scale of SCALES) console.log(`1:${scale}`, census(plant, season, scale).map((row) => `${row.stage} ${row.asset}+${row.parts}`).join(", "));
