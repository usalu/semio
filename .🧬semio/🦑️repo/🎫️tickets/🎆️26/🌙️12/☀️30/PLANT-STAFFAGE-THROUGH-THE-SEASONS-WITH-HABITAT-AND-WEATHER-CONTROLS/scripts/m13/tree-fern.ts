/** 🌿️ The seasons of the soft tree fern (Dicksonia antarctica): a brown hairy knot of buds in winter, thick crosiers that rise from the centre, upright half-uncoiled light green fronds, the full dark umbrella, and the lowest fronds that yellow, brown and break down to the skirt.
 *
 * `node tree-fern.ts [out.json]`
 *
 * @see ./craft.ts — blades, lumps, organs in the order of growth
 * @see https://www.rhs.org.uk/plants/types/ferns/tree-ferns/growing-guide — the year of a tree fern (reference `rhs-tree-fern` of the habitat file)
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { snowRib } from "../r6/lib.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { GOLDEN, UP, add, axisSolid, census, cross, dot, look, mul, part, rad, readPlant, rnd, sub, sway, tint, turn, unit, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { blade, carried, lump, ordered, orderedOrgans, printable, fitted, snowOnBlades } from "./craft.ts";
import { calendarTitles, swatchesOf } from "./common.ts";

const plant = readPlant("tree-fern", { wood: ["tree-fern-mantle"], foliage: [] });
const AXIS: Vec = [-0.03, 0, 0];
const LOWEST = ["r1", "r2", "l2", "l3"];
const OTHERS = ["l1", "r3", "r4", "l4", "r5", "r6", "l5", "r7", "l6", "l7", "r8", "l8", "r9", "l9"];
const LIT = ["l1", "l4", "r4", "l7", "r7"];
const both = (names: readonly string[]): string[] => names.flatMap((n) => [`fr-${n}a`, `fr-${n}b`]);

/** 🐌️ The new fronds of the year: where each leaves the crown, how far it leans out, how tall its crosier stands and how long the frond is when it has half uncoiled. */
const FLUSH = Array.from({ length: 8 }, (_x, i) => {
  const azimuth = 0.9 + i * GOLDEN;
  const out: Vec = [Math.cos(azimuth), 0, Math.sin(azimuth)];
  const ring = 0.035 + 0.011 * i;
  return { key: `f${i}`, out, side: cross(out, UP), base: add(add(AXIS, mul(out, ring)), [0, 4.27 - 0.25 * ring, 0]) as Vec, leanDeg: 5 + 2.2 * i + 4 * rnd(`flush/${i}/lean`), crosier: 0.6 - 0.05 * i + 0.06 * sway(`flush/${i}/h`), frond: 2.1 - 0.09 * i + 0.12 * sway(`flush/${i}/l`) };
});

/** 🌀️ A stalk of `height` that ends in a coil rolled towards the centre of the crown: the centre line and its radii. */
function coiled(f: (typeof FLUSH)[number], height: number, thick: number, coil: number, turns: number): { path: Vec[]; radii: number[] } {
  const up = unit(add(UP, mul(f.out, Math.tan(rad(f.leanDeg)))));
  const inward = unit(sub(mul(up, dot(f.out, up)), f.out));
  const path: Vec[] = [0, 0.3, 0.6, 0.85].map((t) => add(f.base, add(mul(up, height * t), mul(f.out, 0.05 * height * Math.sin(Math.PI * t)))));
  const top = add(f.base, mul(up, height));
  const centre = add(top, mul(inward, coil));
  const steps = Math.round(turns * 9);
  for (let k = 0; k <= steps; k++) {
    const a = (k / steps) * turns * 2 * Math.PI;
    const r = coil * (1 - 0.72 * (k / steps));
    path.push(add(centre, add(mul(inward, -r * Math.cos(a)), mul(up, r * Math.sin(a)))));
  }
  return { path, radii: path.map((_p, k) => thick * (1 - 0.5 * (k / (path.length - 1)))) };
}

const HAIR: Dress = { material: "crosier-hair", tone: 0.3, prefix: "tf-crosier" };

/** 🐚️ The rising crosiers, thick and brown-haired. */
function crosiers(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [lump(plant, "crown", add(AXIS, [0, 4.52, 0]), UP, [0.26, 0.15, 0.15], HAIR, 1, "knot/500", 0.16)];
  const thick = Math.max(0.021, printable(scale) / 2);
  return ordered(FLUSH.slice(0, scale === 200 ? 5 : 8).map((f, i) => {
    const { path, radii } = coiled(f, f.crosier, thick, scale === 200 ? 0.07 : 0.055, 1.35);
    const { slender: _s, ...solid } = axisSolid(plant, "crown", path, radii.map((r) => Math.max(r, printable(scale) / 2)), HAIR, i + 1) as VolumeSolid & { slender?: boolean };
    return solid as VolumeSolid;
  }), "tf-crosier");
}

/** 🌱️ The half-uncoiled fronds: an upright stalk whose tip is still rolled, and soft young pinnae held up in a V that widen towards the middle. */
function unfurling(scale: Scale): VolumeSolid[] {
  const count = scale === 500 ? 5 : 8;
  return orderedOrgans(FLUSH.slice(0, count).map((f) => {
    const young = { ...f, leanDeg: f.leanDeg + 7 };
    const thick = Math.max(0.017, printable(scale) / 2);
    const { path, radii } = coiled(young, f.frond, thick, 0.075, 0.7);
    const stalk = (() => {
      const { slender: _s, ...solid } = axisSolid(plant, "crown", path, radii.map((r) => Math.max(r, printable(scale) / 2)), { material: "frond-stalk-young", tone: 0.5, prefix: "tf-stalk" }, 1) as VolumeSolid & { slender?: boolean };
      return solid as VolumeSolid;
    })();
    const stations = scale === 50 ? 15 : scale === 100 ? 11 : 7;
    const spine = Array.from({ length: stations }, (_x, k) => {
      const t = 0.2 + (0.74 * k) / (stations - 1);
      const at = t * 3.4;
      const [i, u] = [Math.min(2, Math.floor(at)), at - Math.min(2, Math.floor(at))];
      return add(path[i]!, mul(sub(path[i + 1]!, path[i]!), u));
    });
    const wide = scale === 500 ? 0.24 : 0.2;
    const widths = spine.map((_p, k) => wide * Math.sin(Math.PI * Math.min(1, (k + 0.9) / (stations + 0.6))) ** 0.8 * (scale === 500 || k % 2 === 0 ? 1 : 0.62 + 0.1 * rnd(`${f.key}/pinna/${k}`)));
    const pinnae = blade(plant, "crown", spine, widths, () => f.side, scale === 50 ? 0.008 : 0.02, { material: "frond-young", tone: 0.62, prefix: "tf-pinnae" }, 1, { cup: 0.4, sheet: true });
    return scale === 500 ? [pinnae] : [stalk, pinnae];
  }), "tf-young");
}

/** 🍂️ The lowest fronds as whole organs, so that a dying frond drops to the skirt in one piece. */
function dying(scale: Scale): VolumeSolid[] {
  const volume = plant.asset.volumes[`${scale}`];
  if (volume.status !== "authored") return [];
  return orderedOrgans(["r1", "l3", "r2", "l2"].map((n) => volume.body.filter((s) => s.id.startsWith(`fr-${n}a-`) || s.id.startsWith(`fr-${n}b-`)).map((s) => carried(plant, s, `fr-${n}a`, s.id, "frond-browned")).flatMap((s) => fitted(s, scale))), "tf-old");
}

const snowOn = (scale: Scale): VolumeSolid[] => {
  const [wide, depth] = scale === 50 ? [0.16, 0.035] : scale === 100 ? [0.18, 0.045] : scale === 200 ? [0.22, 0.065] : [0.3, 0.12];
  const volume = plant.asset.volumes[`${scale}`];
  return (volume.status === "authored" ? volume.body : []).filter((s) => /^fr-/u.test(s.id)).flatMap((s, i) => { const ridge = snowRib(plant.frames as never, { id: `tf-snow-${String(i + 1).padStart(3, "0")}`, bone: s.bone, material: "season-snow", tone: 0.97 }, s, wide, depth, 48); return ridge === undefined ? [] : [ridge.solid as VolumeSolid]; });
};

const each = (make: (scale: Scale) => VolumeSolid[]) => ({ 50: make(50), 100: make(100), 200: make(200), 500: make(500) });

const parts = [
  part("rising-crosiers", { en: "Rising crosiers", de: "Aufsteigende Wedelschnecken" }, "base", 1.6, each(crosiers), { en: "Eight brown-haired crosiers of 25 to 60 cm, each a stalk of 4 cm rolled in at the top, at 1:50 and 1:100; five at 1:200 with a wider coil; at 1:500 a crosier is far below the 100 mm feature and the flush is one brown knot above the cup.", de: "Acht braun behaarte Wedelschnecken von 25 bis 60 cm, jede ein 4 cm dicker, oben eingerollter Stiel, bei 1:50 und 1:100; fünf bei 1:200 mit weiterer Schnecke; bei 1:500 liegt eine Schnecke weit unter dem 100-mm-Merkmal, und der Austrieb ist ein brauner Knoten über dem Schopf." }, "fronds"),
  part("unfurling-fronds", { en: "Unfurling fronds", de: "Sich entrollende Wedel" }, "base", 3.2, each(unfurling), { en: "Eight upright fronds of 1.4 to 2.1 m whose tips are still rolled: a stalk and one channelled blade whose edge steps from pinna to pinna (15 stations at 1:50, 11 at 1:100, 7 at 1:200); five plain blades without a stalk at 1:500. A frond is one organ and grows as a whole.", de: "Acht aufrechte Wedel von 1,4 bis 2,1 m mit noch eingerollten Spitzen: ein Stiel und eine rinnige Spreite, deren Rand von Fieder zu Fieder springt (15 Stationen bei 1:50, 11 bei 1:100, 7 bei 1:200); fünf glatte Spreiten ohne Stiel bei 1:500. Ein Wedel ist ein Organ und wächst als Ganzes." }, "fronds"),
  part("dying-fronds", { en: "Dying lowest fronds", de: "Absterbende unterste Wedel" }, "base", 5, each(dying), { en: "The four lowest fronds of the plant with the solids of each scale, every frond one organ on its lower bone: a dying frond leaves the crown in one piece instead of losing loose segments.", de: "Die vier untersten Wedel der Pflanze mit den Körpern des jeweiligen Maßstabs, jeder Wedel ein Organ an seinem unteren Knochen: ein absterbender Wedel verlässt die Krone als Ganzes, statt lose Abschnitte zu verlieren." }, "dead-fronds"),
  part("snow", { en: "Snow on the fronds", de: "Schnee auf den Wedeln" }, "centre", 16, each(snowOn), { en: "A slab on every blade segment flatter than 52 degrees, 3 cm deep at 1:50 and thickened to 11 cm at 1:500 to stay printable; the steep young fronds and the hanging skirt stay bare.", de: "Eine Platte auf jedem Spreitenabschnitt, der flacher als 52 Grad liegt, 3 cm stark bei 1:50 und bis 11 cm bei 1:500 verdickt, damit sie druckbar bleibt; die steilen jungen Wedel und die hängende Schürze bleiben frei." }),
];

const T = calendarTitles("tree-fern");
const stage = (id: string, tissues: StageBody["tissues"], shown: StageBody["parts"], notes: StageBody["notes"]): StageBody => ({ stage: id, title: T[id]!, tissues, parts: shown, notes });

const season: Season = {
  asset: "tree-fern",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts authored by scripts/m13/tree-fern.ts on the rig of the asset. The crown is renewed from above: the flush of the year arches into the umbrella while the lowest fronds are shed to the skirt, so the lowest tier returns green when the flush has opened.", de: "Teile mit scripts/m13/tree-fern.ts auf dem Rig des Assets erstellt. Die Krone erneuert sich von oben: der Jahresaustrieb biegt sich in den Schirm, während die untersten Wedel zur Schürze abgeworfen werden; der unterste Kranz kehrt daher grün zurück, wenn der Austrieb entfaltet ist." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("mantle-light", { en: "Lighter strands of the root mantle", de: "Hellere Stränge des Wurzelmantels" }, "#785b42"),
    tint("frond-light", { en: "Frond in the light", de: "Wedel im Licht" }, "#5f8a47"),
    tint("frond-deep", { en: "Frond in the shade", de: "Wedel im Schatten" }, "#233d22"),
    tint("frond-winter", { en: "Dull dark winter frond", de: "Stumpf dunkler Winterwedel" }, "#3f4f36"),
    tint("frond-young", { en: "Soft light green young frond", de: "Weicher hellgrüner junger Wedel" }, "#8cb155"),
    tint("frond-stalk-young", { en: "Young frond stalk with brown hair", de: "Junger Wedelstiel mit braunem Haar" }, "#8c7a46"),
    tint("frond-yellowing", { en: "Yellowing old frond", de: "Vergilbender alter Wedel" }, "#9c9a4e"),
    tint("frond-browned", { en: "Browned old frond", de: "Gebräunter alter Wedel" }, "#84653f"),
    tint("crosier-hair", { en: "Brown-haired crosier", de: "Braun behaarte Wedelschnecke" }, "#6d4b2f"),
    tint("frond-dry", { en: "Drought-browned frond", de: "Trockenheitsgebräunter Wedel" }, "#7d7a48"),
    tint("frond-frosted", { en: "Frost-browned frond", de: "Frostgebräunter Wedel" }, "#7a6641"),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f3f6f9", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "tree-fern-mantle": "#5a4433", "tree-fern-frond": "#35582f", "dead-fern-frond": "#8a6b45", "tree-fern-stem": "#6b5a45" },
  tissues: [
    { id: "fronds", title: { en: "Fronds of the umbrella", de: "Wedel des Schirms" }, materials: ["tree-fern-frond"], ids: both(OTHERS.filter((n) => !LIT.includes(n))), pivot: "base" },
    { id: "fronds-lit", title: { en: "Fronds in the light", de: "Wedel im Licht" }, materials: ["tree-fern-frond"], ids: both(LIT), pivot: "base" },
    { id: "fronds-dim", title: { en: "Fronds in the shade of the umbrella", de: "Wedel im Schatten des Schirms" }, materials: ["tree-fern-frond"], ids: ["fr-x"], pivot: "base" },
    { id: "lowest-fronds", title: { en: "Lowest, oldest fronds", de: "Unterste, älteste Wedel" }, materials: ["tree-fern-frond"], ids: both(LOWEST), pivot: "base" },
    { id: "buds", title: { en: "Crosiers in the centre", de: "Wedelschnecken in der Mitte" }, materials: ["tree-fern-frond"], ids: ["crosier-"], pivot: "base" },
    { id: "mantle", title: { en: "Loose strands of the root mantle", de: "Lose Stränge des Wurzelmantels" }, materials: ["tree-fern-mantle"], ids: ["mantle-"], pivot: "base" },
    { id: "skirt", title: { en: "Skirt of dead fronds", de: "Schürze toter Wedel" }, materials: ["dead-fern-frond"], pivot: "base" },
  ],
  parts,
  stages: [
    stage("winter-rest", { fronds: look(1, 1, "frond-winter"), "fronds-lit": look(1, 1, "tree-fern-frond"), "fronds-dim": look(1, 1, "frond-deep"), "lowest-fronds": look(0), buds: look(1, 1, "crosier-hair"), skirt: look(1), mantle: look(1, 1, "mantle-light") }, { "dying-fronds": look(1, 1, ["frond-yellowing", "frond-browned"]) }, { en: "The fronds lie dull and dark; the lowest brown. The buds sit as a brown hairy knot in the cup.", de: "Die Wedel liegen stumpf und dunkel; die untersten werden braun. Die Knospen sitzen als brauner Haarknoten im Schopf." }),
    stage("crosiers", { fronds: look(1, 1, "frond-winter"), "fronds-lit": look(1, 1, "tree-fern-frond"), "fronds-dim": look(1, 1, "frond-deep"), "lowest-fronds": look(0), buds: look(1, 1, "crosier-hair"), skirt: look(1), mantle: look(1, 1, "mantle-light") }, { "rising-crosiers": look(1, [0.3, 1]), "dying-fronds": look([1, 0.5], 1, "frond-browned") }, { en: "Thick brown-haired crosiers rise from the centre above the old fronds, while the browned lowest fronds break down to the skirt.", de: "Dicke, braun behaarte Wedelschnecken steigen aus der Mitte über die alten Wedel, während die gebräunten untersten zur Schürze niederbrechen." }),
    stage("unfurling", { fronds: look(1, 1, ["frond-winter", "tree-fern-frond"]), "fronds-lit": look(1, 1, ["tree-fern-frond", "frond-light"]), "fronds-dim": look(1, 1, "frond-deep"), "lowest-fronds": look(0), buds: look(1, 1, "crosier-hair"), skirt: look(1), mantle: look(1, 1, "mantle-light") }, { "dying-fronds": look([0.5, 0], 1, "frond-browned"), "rising-crosiers": look([1, 0]), "unfurling-fronds": look([0, 1], [0.5, 1]) }, { en: "One crosier after the other uncoils into a soft, light green frond that stands upright with its tip still rolled.", de: "Eine Schnecke nach der anderen entrollt sich zu einem weichen, hellgrünen Wedel, der aufrecht steht, die Spitze noch eingerollt." }),
    stage("full-crown", { fronds: look(1), "fronds-lit": look(1, 1, "frond-light"), "fronds-dim": look(1, 1, "frond-deep"), "lowest-fronds": look(1), buds: look(1), skirt: look(1), mantle: look(1, 1, "mantle-light") }, { "unfurling-fronds": look([1, 0.5, 0.12, 0, 0], 1, ["frond-young", "tree-fern-frond"]) }, { en: "The young fronds arch over one after the other, harden and darken into the umbrella; a few crosiers wait in the centre.", de: "Die jungen Wedel biegen sich einer nach dem anderen über, härten aus und dunkeln in den Schirm nach; einige Schnecken warten in der Mitte." }),
    stage("old-fronds", { fronds: look(1, 1, ["tree-fern-frond", "frond-winter"]), "fronds-lit": look(1, 1, ["frond-light", "tree-fern-frond"]), "fronds-dim": look(1, 1, "frond-deep"), "lowest-fronds": look(1, 1, ["tree-fern-frond", "frond-yellowing"]), buds: look(1, 1, ["tree-fern-frond", "crosier-hair"]), skirt: look(1), mantle: look(1, 1, "mantle-light") }, {}, { en: "Brown spore dots line the undersides of the fertile fronds, too small to draw; the lowest fronds yellow and begin to sag.", de: "Braune Sporenhäufchen säumen die Unterseiten der fertilen Wedel, zu klein zum Zeichnen; die untersten Wedel vergilben und beginnen zu hängen." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow lies on the flat stretches of the fronds.", de: "Schnee liegt auf den flachen Strecken der Wedel." } },
    drought: { pose: "dry-spell", tissues: { fronds: { share: 1, size: 1, material: "frond-dry" }, "fronds-lit": { share: 1, size: 1, material: "frond-dry" }, "fronds-dim": { share: 1, size: 1, material: "frond-winter" }, "lowest-fronds": { share: 1, size: 1, material: "frond-browned" } }, parts: [], notes: { en: "A dry trunk browns the fronds from the tips; the oldest go first.", de: "Ein trockener Stamm bräunt die Wedel von den Spitzen her; die ältesten gehen zuerst." } },
    frost: { tissues: { fronds: { share: 1, size: 1, material: "frond-frosted" }, "fronds-lit": { share: 1, size: 1, material: "frond-frosted" }, "fronds-dim": { share: 1, size: 1, material: "frond-winter" }, "lowest-fronds": { share: 1, size: 1, material: "frond-frosted" }, buds: { share: 1, size: 1, material: "crosier-hair" } }, parts: [], notes: { en: "Frost below about -5 °C browns the fronds; the crown bud survives in its hair.", de: "Frost unter etwa -5 °C bräunt die Wedel; die Schopfknospe überlebt in ihrem Haar." } },
  },
  swatches: swatchesOf(plant.id, plant.asset.materials.map((m) => m.id), {
    goofy: { "mantle-light": "shade", "frond-light": "grass", "frond-deep": "grass", "frond-winter": "grass", "frond-young": "grass", "frond-stalk-young": "shade", "frond-yellowing": "sunflower", "frond-browned": "shade", "crosier-hair": "shade", "frond-dry": "sunflower", "frond-frosted": "shade", "season-snow": "cream" },
    aquarell: { "mantle-light": "sepia", "frond-light": "sap-green-pale", "frond-deep": "neutral-tint", "frond-winter": "sap-green", "frond-young": "sap-green-pale", "frond-stalk-young": "burnt-sienna-pale", "frond-yellowing": "yellow-ochre", "frond-browned": "burnt-sienna", "crosier-hair": "sepia", "frond-dry": "yellow-ochre", "frond-frosted": "burnt-sienna-pale", "season-snow": "paper" },
    manga: { "mantle-light": "tone-dark", "frond-light": "white", "frond-deep": "tone-dark", "frond-winter": "black", "frond-young": "white", "frond-stalk-young": "tone-light", "frond-yellowing": "tone-light", "frond-browned": "tone-dark", "crosier-hair": "black", "frond-dry": "tone-light", "frond-frosted": "tone-dark", "season-snow": "white" },
    futuristic: { "mantle-light": "hull-lift", "frond-light": "cyan", "frond-deep": "hull-deep", "frond-winter": "visor", "frond-young": "holo", "frond-stalk-young": "hull-lift", "frond-yellowing": "cyan", "frond-browned": "hull", "crosier-hair": "hull-deep", "frond-dry": "hull-lift", "frond-frosted": "hull", "season-snow": "glow" },
    retro: { "mantle-light": "brown-black", "frond-light": "mustard-flat", "frond-deep": "teal-flat", "frond-winter": "teal-flat", "frond-young": "mustard-flat", "frond-stalk-young": "burnt-orange", "frond-yellowing": "mustard", "frond-browned": "burnt-orange-flat", "crosier-hair": "brown-black", "frond-dry": "mustard", "frond-frosted": "burnt-orange", "season-snow": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path.slice(-22), `${(written.bytes / 1024).toFixed(0)} kB`, JSON.stringify(census(plant, season, 50).map((c) => `${c.stage}:${c.total}`)));
