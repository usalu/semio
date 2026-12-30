/** 🌴️ The seasons of the date palm (Phoenix dactylifera): woody spathes that split among the upper leaf bases, cream flower strands, bunches that swell from hard green over yellow and red khalal to brown tamar, cut stubs after the harvest.
 *
 * `node date-palm.ts [out.json]`
 *
 * @see ./craft.ts — lumps, blades, ordered ids
 * @see https://www.fao.org/4/Y4360E/y4360e08.htm — Zaid (ed.) 2002, Date Palm Cultivation, FAO paper 156 (reference `zaid-2002` of the habitat file)
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { UP, add, axisSolid, census, cross, look, mix, mul, part, rad, readPlant, rnd, sub, sway, tint, turn, unit, world, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { blade, collar, lump, orderedOrgans } from "./craft.ts";
import { calendarTitles, swatchesOf } from "./common.ts";

const plant = readPlant("date-palm", { wood: ["palm-frond"], foliage: [] });
const AXIS: Vec = [-0.05, 0, 0];
const SPATHE: Dress = { material: "date-spathe", tone: 0.4, prefix: "dp-spathe" };
const STRAND: Dress = { material: "date-flower", tone: 0.88, prefix: "dp-strand" };

/** 🌼️ The three inflorescences: azimuth from ahead towards the left, height of the base, how steeply the spathe stands, its length. */
const SPATHES = [
  { key: "l", azimuth: 197, y: 8.7, liftDeg: 34, length: 0.6 },
  { key: "r", azimuth: 343, y: 8.71, liftDeg: 30, length: 0.56 },
  { key: "f", azimuth: 262, y: 8.52, liftDeg: 48, length: 0.5 },
] as const;

const frameOf = (s: (typeof SPATHES)[number]) => {
  const out: Vec = [Math.cos(rad(s.azimuth)), 0, Math.sin(rad(s.azimuth))];
  const base = add(add(AXIS, mul(out, 0.28)), [0, s.y, 0]);
  const dir = (lift: number): Vec => unit(add(mul(out, Math.cos(rad(lift))), mul(UP, Math.sin(rad(lift)))));
  return { out, base, dir, side: cross(out, UP) };
};

/** 🛶️ The split spathes: a woody boat open to the outside, widest above the middle, pointed. */
function spathes(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  return SPATHES.map((s, k) => {
    const { base, dir, side } = frameOf(s);
    const d = dir(s.liftDeg);
    const n = 6;
    const spine = Array.from({ length: n + 1 }, (_, i) => add(base, add(mul(d, (s.length * i) / n), mul(cross(d, side), 0.05 * Math.sin((Math.PI * i) / n)))));
    const wide = scale === 200 ? 0.075 : 0.06;
    const widths = spine.map((_, i) => wide * Math.max(0.16, Math.sin(Math.PI * Math.min(1, (i + 0.6) / (n + 0.9))) ** 0.7));
    return blade(plant, "crown", spine, widths, () => side, scale === 50 ? 0.012 : 0.02, SPATHE, k + 1, { cup: -0.55 });
  });
}

/** 🧹️ The flower strands: a flattened stalk and a broom of strands that leans out of the open spathe. */
function strands(scale: Scale): VolumeSolid[] {
  return orderedOrgans(SPATHES.map((s, k) => {
    const { base, dir, side } = frameOf(s);
    const d = dir(s.liftDeg - 12);
    const from = add(base, mul(d, s.length * 0.3));
    if (scale === 500) return [lump(plant, "crown", add(base, mul(d, s.length * 0.55)), d, [s.length * 0.8, 0.13, 0.13], STRAND, k + 1, `${s.key}/500`, 0.14)];
    if (scale === 200) return [lump(plant, "crown", add(base, mul(d, s.length * 0.5)), d, [s.length * 0.75, 0.1, 0.1], STRAND, k + 1, `${s.key}/200`, 0.16)];
    const count = scale === 50 ? 21 : 9;
    const thick = scale === 50 ? 0.011 : 0.014;
    const stalk = { ...axisSolid(plant, "crown", [base, from], [0.022, 0.018], { material: "flower-stalk", tone: 0.74, prefix: `dp-flower-stalk-${s.key}` }, 1) };
    return [stalk, ...Array.from({ length: count }, (_x, i) => {
      const fan = turn(turn(d, side, rad(21 * sway(`${s.key}/fan/${i}`))), cross(d, side), rad(24 * sway(`${s.key}/yaw/${i}`)));
      const reach = s.length * (0.85 + 0.4 * rnd(`${s.key}/len/${i}`));
      const mid = add(from, mul(fan, reach * 0.55));
      const end = add(mid, mul(unit(add(fan, [0, -0.25 * rnd(`${s.key}/nod/${i}`), 0])), reach * 0.45));
      const { slender: _thin, ...solid } = axisSolid(plant, "crown", [from, mid, end], [thick, thick, thick * 0.8], { ...STRAND, prefix: `dp-strand-${s.key}` }, i + 1) as VolumeSolid & { slender?: boolean };
      return solid as VolumeSolid;
    })];
  }), "dp-broom");
}

/** ✂️ The cut stubs of last year's two fruit stalks. */
const stubs = (scale: Scale): VolumeSolid[] => scale === 500 ? [] : ([[[-0.24, 8.7, -0.02], [-0.4, 8.66, -0.03], [-0.52, 8.55, -0.04]], [[0.14, 8.7, -0.02], [0.3, 8.66, -0.03], [0.42, 8.55, -0.04]]] as Vec[][]).map((path, i) => axisSolid(plant, "crown", path, scale === 200 ? [0.02, 0.02, 0.019] : [0.017, 0.016, 0.015], { material: "stalk-dry", tone: 0.55, prefix: "dp-stub" }, i + 1));

/** 🌱️ The two bunches of the asset as whole organs (stalk, strands and dates of a side under one tag), so that a bunch lengthens out of the boot as one.
 *
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧱️body/🟦️.ts — an organ scales about one pivot
 */
function youngBunches(scale: Scale): VolumeSolid[] {
  const volume = plant.asset.volumes[`${scale}`];
  if (volume.status !== "authored") return [];
  const dress = (bone: string): Dress => ({ material: "date-green", tone: 0.34, prefix: `dp-young-${bone}-date` });
  let n = 0;
  const feet = ["bunch-l", "bunch-r"].map((bone) => ({ ...collar(bone, 0.16, Math.max(0.03, 0.0002 * scale * 0.6), dress(bone), 0), tags: [`organ-${bone}`] }));
  return [...feet, ...volume.body.filter((solid) => /^bunch-[lr]$/u.test(solid.bone) && solid.repeat === undefined).flatMap((solid) => {
    const tags = [...(solid.tags ?? []), `organ-${solid.bone}`];
    const whole = { ...solid, id: `dp-young-${solid.id}`, material: "date-green", tags };
    if (scale > 100 || solid.kind !== "polyhedron" || !solid.id.includes("-strand-")) return [whole];
    const frame = plant.frames[solid.bone]!;
    const points = solid.vertices.map((p) => world(frame, p)).sort((p, q) => q[1] - p[1]);
    const mean = (list: readonly Vec[]): Vec => mul(list.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / list.length);
    const [top, foot] = [mean(points.slice(0, 6)), mean(points.slice(-6))];
    const d = unit(sub(foot, top));
    const across = unit(cross(d, [0.3, 0.1, 1]));
    const [count, size] = scale === 50 ? [6, 0.031] : [3, 0.042];
    return [whole, ...Array.from({ length: count }, (_x, i) => {
      const out = turn(across, d, rad(137.5 * i + 360 * rnd(`${solid.id}/turn`)));
      const centre = add(mix(top, foot, 0.2 + (0.76 * (i + rnd(`${solid.id}/at/${i}`) * 0.6)) / count), mul(out, size * 1.15));
      return { ...lump(plant, solid.bone, centre, d, [size, size * 0.62, size * 0.62], dress(solid.bone), ++n, `${solid.id}/${i}`, 0.1), tags };
    })];
  })];
}

/** 🍂️ Dates fallen under the palm: single fruits lying about the foot of the stem. */
function fallen(scale: Scale): VolumeSolid[] {
  if (scale >= 200) return [];
  const count = scale === 50 ? 16 : 9;
  const size = scale === 50 ? 0.05 : 0.07;
  return Array.from({ length: count }, (_x, i) => {
    const angle = rad(360 * rnd(`fallen/a/${i}`));
    const reach = 0.42 + 1.25 * rnd(`fallen/r/${i}`) ** 0.8;
    const centre: Vec = [AXIS[0] + reach * Math.cos(angle), size * 0.26, reach * Math.sin(angle)];
    return lump(plant, "root-plate", centre, [Math.cos(angle * 3.1), 0, Math.sin(angle * 3.1)], [size * 0.5, size * 0.3, size * 0.3], { material: "date-tamar", tone: 0.3, prefix: "dp-fallen" }, i + 1, `fallen/${i}`, 0.12);
  });
}

/** ❄️ Snow in the V of the leaflets: a strip along every half of a frond that rises less than 38 degrees. */
function snowOn(scale: Scale): VolumeSolid[] {
  const depth = scale === 50 ? 0.03 : scale === 100 ? 0.04 : scale === 200 ? 0.06 : 0.11;
  return plant.levels[scale].wood.filter((w) => /-(rachis|blade)$/.test(w.id)).flatMap((w, i) => {
    const [from, to] = [w.path[0]!, w.path[w.path.length - 1]!];
    const d = unit(sub(to, from));
    if (Math.abs(d[1]) > Math.sin(rad(38))) return [];
    const side = unit(cross(d, UP));
    const spine = [0.12, 0.32, 0.52, 0.72, 0.92].map((t) => add(mix(from, to, t), mul(UP, 0.02 + depth / 2)));
    const wide = scale >= 200 ? 0.17 : 0.11;
    return [blade(plant, w.bone, spine, [0.55, 0.9, 1, 0.85, 0.45].map((k) => k * wide), () => side, depth, { material: "season-snow", tone: 0.97, prefix: "dp-snow" }, i + 1)];
  });
}

const each = (make: (scale: Scale) => VolumeSolid[]) => ({ 50: make(50), 100: make(100), 200: make(200), 500: make(500) });

const parts = [
  part("spathes", { en: "Split spathes", de: "Aufgeplatzte Spathen" }, "base", 1.8, each(spathes), { en: "Three woody boat-shaped spathes of 56 to 68 cm under the lowest fronds, where the fruit stalks will arch out, drawn to 1:200 (12 cm wide); at 1:500 a spathe is narrower than the 75 mm feature in two directions and left to the flower mass.", de: "Drei holzige, kahnförmige Spathen von 56 bis 68 cm unter den untersten Wedeln, wo später die Fruchtstiele herausbiegen, bis 1:200 gezeichnet (12 cm breit); bei 1:500 ist eine Spatha in zwei Richtungen schmaler als das 75-mm-Merkmal und geht in der Blütenmasse auf." }),
  part("flower-strands", { en: "Flower strands", de: "Blütenstränge" }, "base", 2.4, each(strands), { en: "Thirteen cream strands of 1.6 cm a spathe on a flattened stalk at 1:50, seven thicker ones at 1:100; at 1:200 and 1:500 a strand is below the feature and each broom is one cream mass. A broom with its stalk is one organ and grows as a whole out of its spathe.", de: "Dreizehn cremefarbene, 1,6 cm dicke Stränge je Spatha an einem abgeflachten Stiel bei 1:50, sieben dickere bei 1:100; bei 1:200 und 1:500 liegt ein Strang unter dem Merkmal, und jeder Besen ist eine cremefarbene Masse. Ein Besen samt Stiel ist ein Organ und wächst als Ganzes aus seiner Spatha." }),
  part("stalk-stubs", { en: "Cut stalk stubs", de: "Abgeschnittene Stielstümpfe" }, "base", 0.6, each(stubs), { en: "The two stalks cut at the harvest, stubs of 35 cm and 3.4 cm thick: printable to 1:200, left out at 1:500.", de: "Die zwei bei der Ernte gekappten Stiele, Stümpfe von 35 cm Länge und 3,4 cm Dicke: bis 1:200 druckbar, bei 1:500 weggelassen." }),
  part("young-bunches", { en: "Lengthening bunches", de: "Sich streckende Fruchtstände" }, "base", 14, each(youngBunches), { en: "The two bunches of the asset at every scale (stalk and strands with six single dates a strand at 1:50, three larger ones at 1:100; stalk and one cluster at 1:200 and 1:500), each side one organ with a pointed foot on the stem axis, so that it grows out of the boot as a whole.", de: "Die zwei Fruchtstände des Assets in jedem Maßstab (Stiel und Stränge mit sechs einzelnen Datteln je Strang bei 1:50, drei größeren bei 1:100; Stiel und eine Traube bei 1:200 und 1:500), jede Seite ein Organ mit einem spitzen Fuß auf der Stammachse, sodass es als Ganzes aus dem Schaft wächst." }),
  part("fallen-dates", { en: "Fallen dates", de: "Abgefallene Datteln" }, "centre", 0.2, each(fallen), { en: "Sixteen single dates of 5 cm on the ground at 1:50, nine raised to 7 cm at 1:100; at 1:200 and 1:500 a date is below the feature and left out.", de: "Sechzehn einzelne, 5 cm lange Datteln am Boden bei 1:50, neun auf 7 cm vergrößerte bei 1:100; bei 1:200 und 1:500 liegt eine Dattel unter dem Merkmal und entfällt." }),
  part("snow", { en: "Snow on the fronds", de: "Schnee auf den Wedeln" }, "centre", 9, each(snowOn), { en: "A strip in the V of the leaflets along every half of a frond that rises less than 38 degrees; the upright young fronds and the spears shed their snow. Deepened from 3 cm at 1:50 to 11 cm at 1:500 to stay printable.", de: "Ein Streifen im V der Fiedern entlang jeder Wedelhälfte, die weniger als 38 Grad ansteigt; die aufrechten jungen Wedel und die Speere werfen den Schnee ab. Von 3 cm bei 1:50 auf 11 cm bei 1:500 verstärkt, damit er druckbar bleibt." }),
];

const T = calendarTitles("date-palm");
const stage = (id: string, tissues: StageBody["tissues"], shown: StageBody["parts"], notes: StageBody["notes"]): StageBody => ({ stage: id, title: T[id]!, tissues, parts: shown, notes });
const still = {};
const BOOT = look(1, 1, "date-boot");

const season: Season = {
  asset: "date-palm",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts authored by scripts/m13/date-palm.ts on the rig of the asset. A cultivated female palm: two bunches are kept, the third inflorescence is thinned out, and the bunches are cut at the harvest.", de: "Teile mit scripts/m13/date-palm.ts auf dem Rig des Assets erstellt. Eine kultivierte weibliche Palme: zwei Fruchtstände bleiben, der dritte Blütenstand wird ausgedünnt, und die Fruchtstände werden bei der Ernte abgeschnitten." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: {
    en: "A mature female date palm (Phoenix dactylifera) of about 12.5 m: a slender, unbranched stem covered in a spiral of old leaf bases, a fibrous boot with cut petiole stubs under the crown and sixteen grey-green feather fronds in four tiers (the lowest drooping, the youngest upright, two spear leaves in the centre), each with a spiny petiole and stiff leaflets in a V. What hangs below the crown changes through the year.",
    de: "Eine ausgewachsene weibliche Dattelpalme (Phoenix dactylifera) von etwa 12,5 m: ein schlanker, unverzweigter Stamm, bedeckt von einer Spirale alter Blattbasen, ein faseriger Schaft mit gekappten Blattstielen unter der Krone und sechzehn graugrüne Fiederwedel in vier Kränzen (die untersten hängend, die jüngsten aufrecht, zwei Speerblätter in der Mitte), jeder mit dornigem Stiel und steifen Fiedern in V-Stellung. Was unter der Krone hängt, wechselt im Lauf des Jahres.",
  },
  materials: [
    tint("date-boot", { en: "Fibrous boot with cut leaf bases", de: "Faseriger Schaft mit gekappten Blattbasen" }, "#93805f", { emissivity: 0.93 }),
    tint("date-spathe", { en: "Brown woody spathe", de: "Braune holzige Spatha" }, "#7d5c3f", { emissivity: 0.94 }),
    tint("date-flower", { en: "Cream flower strand", de: "Cremefarbener Blütenstrang" }, "#e8dfba"),
    tint("flower-stalk", { en: "Pale flower stalk", de: "Blasser Blütenstiel" }, "#c8c68c"),
    tint("date-green", { en: "Hard green date (kimri)", de: "Harte grüne Dattel (Kimri)" }, "#7e9549"),
    tint("date-turning", { en: "Date turning yellow", de: "Gelb werdende Dattel" }, "#c9b043"),
    tint("date-khalal-red", { en: "Red khalal date", de: "Rote Khalal-Dattel" }, "#b4542f"),
    tint("date-tamar", { en: "Dark brown wrinkled date (tamar)", de: "Dunkelbraune runzlige Dattel (Tamar)" }, "#5a3422"),
    tint("stalk-dry", { en: "Dry fruit stalk", de: "Trockener Fruchtstiel" }, "#a48c64"),
    tint("frond-dry", { en: "Drought-stressed frond", de: "Trockengestresster Wedel" }, "#9c9872"),
    tint("frond-frosted", { en: "Frost-browned frond", de: "Frostgebräunter Wedel" }, "#93835c"),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f3f6f9", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "palm-stem-bark": "#8b765b", "palm-frond": "#7b8d70", "date-fruit": "#d58f36", "palm-stem": "#a3a67c" },
  tissues: [
    { id: "fronds", title: { en: "Feather fronds", de: "Fiederwedel" }, materials: ["palm-frond"], ids: ["fr-"], strokes: ["fr-"], pivot: "base" },
    { id: "spears", title: { en: "Spear leaves", de: "Speerblätter" }, materials: ["palm-frond"], ids: ["spear-"], pivot: "base" },
    { id: "boot", title: { en: "Boot of leaf bases", de: "Schaft aus Blattbasen" }, materials: ["palm-stem-bark"], ids: ["crown-boot", "karab-"], strokes: ["crown-outline"], pivot: "base" },
    { id: "fruit-stalks", title: { en: "Fruit stalks", de: "Fruchtstiele" }, materials: ["date-fruit"], ids: ["bunch-l-stalk", "bunch-r-stalk"], pivot: "base" },
    { id: "dates", title: { en: "Strands with dates", de: "Stränge mit Datteln" }, materials: ["date-fruit"], ids: ["bunch-l-strand", "bunch-r-strand", "bunch-l-dates", "bunch-r-dates", "bunch-l-cluster", "bunch-r-cluster"], strokes: ["bunch-l-dates", "bunch-r-dates", "bunch-l-strands", "bunch-r-strands"], pivot: "base" },
  ],
  parts,
  stages: [
    stage("winter-rest", { ...still, boot: BOOT, fronds: look(1), spears: look(1, 0.85), "fruit-stalks": look(0), dates: look(0) }, { "stalk-stubs": look(1), "fallen-dates": look([1, 0, 0]) }, { en: "The bunches are cut; two dry stubs stay under the crown. The spears stand still.", de: "Die Fruchtstände sind abgeschnitten; zwei trockene Stümpfe bleiben unter der Krone. Die Speere ruhen." }),
    stage("flowering", { ...still, boot: BOOT, fronds: look(1), spears: look(1, [0.85, 1]), "fruit-stalks": look(0), dates: look(0) }, { "stalk-stubs": look([1, 1, 0]), spathes: look(1, [0.45, 1, 1]), "flower-strands": look([0, 1, 1], [0.3, 0.8, 1]) }, { en: "Brown spathes push out between the leaf bases and split; the cream strands spill out and spread. The old stubs are trimmed, the spears lengthen.", de: "Braune Spathen schieben zwischen den Blattbasen heraus und platzen auf; die cremefarbenen Stränge quellen heraus und spreizen sich. Die alten Stümpfe werden entfernt, die Speere strecken sich." }),
    stage("fruit-green", { ...still, boot: BOOT, fronds: look(1), spears: look(1), "fruit-stalks": look(0), dates: look(0) }, { spathes: look([1, 1, 0], 1, ["date-spathe", "stalk-dry"]), "flower-strands": look([1, 0, 0, 0], [1, 0.6], ["date-flower", "date-green"]), "young-bunches": look(1, [0.3, 0.62, 0.86, 1], ["date-green", "date-turning"]) }, { en: "After pollination the two stalks kept lengthen out of the boot and bend over under hard green dates that swell and begin to yellow; the third inflorescence is thinned out, the dry spathes drop.", de: "Nach der Bestäubung strecken sich die zwei belassenen Stiele aus dem Schaft und biegen sich unter harten grünen Datteln um, die schwellen und zu gilben beginnen; der dritte Blütenstand wird ausgedünnt, die trockenen Spathen fallen ab." }),
    stage("fruit-khalal", { ...still, boot: BOOT, fronds: look(1), spears: look(1), "fruit-stalks": look(1, 1, ["date-turning", "date-fruit"]), dates: look(1, [0.97, 0.99], ["date-turning", "date-khalal-red"]) }, {}, { en: "Full-sized firm dates run from yellow to red on stalks turning orange.", de: "Ausgewachsene feste Datteln laufen von Gelb nach Rot, an Stielen, die orange werden." }),
    stage("fruit-ripe", { ...still, boot: BOOT, fronds: look(1), spears: look(1, [1, 0.85]), "fruit-stalks": look(1), dates: look([1, 0.7], [0.99, 0.93], ["date-khalal-red", "date-tamar"]) }, { "fallen-dates": look([0, 1]) }, { en: "The dates soften to amber, then wrinkle dark brown and shrink; the first lie under the palm. The stage ends with the harvest, when the bunches are cut.", de: "Die Datteln werden weich und bernsteinfarben, dann runzlig dunkelbraun und schrumpfen; die ersten liegen unter der Palme. Die Phase endet mit der Ernte, bei der die Fruchtstände abgeschnitten werden." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Rare snow lies as ridges on the level stretches of the fronds.", de: "Seltener Schnee liegt als Wulst auf den flachen Strecken der Wedel." } },
    drought: { tissues: { fronds: { share: 1, size: 1, material: "frond-dry" }, dates: { share: 1, size: 0.95 } }, parts: [], notes: { en: "Without water at the root the fronds grey to straw and the dates stay small.", de: "Ohne Wasser an der Wurzel werden die Wedel strohig grau, die Datteln bleiben klein." } },
    frost: { tissues: { fronds: { share: 1, size: 1, material: "frond-frosted" }, spears: { share: 1, size: 0.9, material: "frond-frosted" } }, parts: [], notes: { en: "Frost below about -6 °C browns the leaflets from the tips.", de: "Frost unter etwa -6 °C bräunt die Fiedern von den Spitzen her." } },
  },
  swatches: swatchesOf(plant.id, plant.asset.materials.map((m) => m.id), {
    goofy: { "date-boot": "shade", "date-spathe": "shade", "date-flower": "cream", "flower-stalk": "cream", "date-green": "grass", "date-turning": "sunflower", "date-khalal-red": "cherry", "date-tamar": "shade", "stalk-dry": "shade", "frond-dry": "sunflower", "frond-frosted": "shade", "season-snow": "cream" },
    aquarell: { "date-boot": "burnt-sienna-pale", "date-spathe": "burnt-sienna", "date-flower": "yellow-ochre-pale", "flower-stalk": "yellow-ochre-pale", "date-green": "sap-green-pale", "date-turning": "yellow-ochre", "date-khalal-red": "alizarin", "date-tamar": "sepia", "stalk-dry": "burnt-sienna-pale", "frond-dry": "yellow-ochre-pale", "frond-frosted": "burnt-sienna-pale", "season-snow": "paper" },
    manga: { "date-boot": "tone-light", "date-spathe": "tone-dark", "date-flower": "white", "flower-stalk": "white", "date-green": "tone-light", "date-turning": "tone-light", "date-khalal-red": "tone-dark", "date-tamar": "black", "stalk-dry": "tone-dark", "frond-dry": "tone-light", "frond-frosted": "tone-dark", "season-snow": "white" },
    futuristic: { "date-boot": "hull", "date-spathe": "hull", "date-flower": "glow", "flower-stalk": "holo", "date-green": "holo", "date-turning": "cyan", "date-khalal-red": "magenta", "date-tamar": "hull-deep", "stalk-dry": "hull", "frond-dry": "hull-lift", "frond-frosted": "hull", "season-snow": "glow" },
    retro: { "date-boot": "burnt-orange", "date-spathe": "brown-black", "date-flower": "cream", "flower-stalk": "cream", "date-green": "teal", "date-turning": "mustard-flat", "date-khalal-red": "burnt-orange-flat", "date-tamar": "brown-black", "stalk-dry": "burnt-orange", "frond-dry": "mustard", "frond-frosted": "burnt-orange", "season-snow": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path.slice(-24), `${(written.bytes / 1024).toFixed(0)} kB`, JSON.stringify(census(plant, season, 50).map((c) => `${c.stage}:${c.total}`)));
