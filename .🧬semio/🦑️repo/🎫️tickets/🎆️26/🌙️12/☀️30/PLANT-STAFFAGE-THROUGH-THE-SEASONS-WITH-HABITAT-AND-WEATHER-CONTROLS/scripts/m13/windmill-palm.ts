/** 🌴️ The seasons of the windmill palm (Trachycarpus fortunei): the spear cycle, sheathed yellow panicles among the lower leaf bases, kidney drupes turning from green to bloomed blue-black, dry stalks in winter, snow on the flat fans.
 *
 * `node windmill-palm.ts [out.json]`
 *
 * @see ./craft.ts — lumps, prisms, ordered ids
 * @see https://dendro.cnre.vt.edu/dendrology/syllabus/factsheet.cfm?ID=1105 — the species
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { DOWN, UP, add, axisSolid, blob, census, cross, look, mix, mul, part, rad, readPlant, rnd, stepped, sub, sway, tint, turn, unit, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { lump, ordered, snowOnBlades } from "./craft.ts";
import { calendarTitles, swatchesOf } from "./common.ts";

const plant = readPlant("windmill-palm", { wood: ["hemp-palm-fibre"], foliage: ["hemp-palm-leaf"] });
const AXIS: Vec = [-0.02, 0, 0];
const BRACT: Dress = { material: "palm-bract", tone: 0.62, prefix: "wp-bract" };
const RACHIS: Dress = { material: "palm-rachis", tone: 0.68, prefix: "wp-rachis" };
const FLOWER: Dress = { material: "palm-flower", tone: 0.8, prefix: "wp-flower" };
const DRUPE: Dress = { material: "drupe-ripe", tone: 0.3, prefix: "wp-drupe" };

/** 🌼️ The four panicles: azimuth in degrees from ahead towards the left, height of the base, length. */
const PANICLES = [
  { key: "a", azimuth: 300, y: 6.4, length: 1.02 },
  { key: "b", azimuth: 215, y: 6.43, length: 0.9 },
  { key: "c", azimuth: 20, y: 6.37, length: 0.96 },
  { key: "d", azimuth: 118, y: 6.45, length: 0.82 },
] as const;

type Panicle = { readonly key: string; readonly out: Vec; readonly side: Vec; readonly path: Vec[]; readonly split: number; readonly branches: { readonly path: Vec[]; readonly length: number; readonly dir: Vec }[] };

function panicle(spec: (typeof PANICLES)[number], count: number): Panicle {
  const out: Vec = [Math.cos(rad(spec.azimuth)), 0, Math.sin(rad(spec.azimuth))];
  const side = cross(out, UP);
  const steps = 14;
  const path: Vec[] = [add(add(AXIS, mul(out, 0.13)), [0, spec.y, 0])];
  for (let i = 0; i < steps; i++) {
    const s = (i + 0.5) / steps;
    const lift = rad(30 - 118 * s ** 0.9);
    path.push(add(path[i]!, mul(add(mul(out, Math.cos(lift)), mul(UP, Math.sin(lift))), spec.length / steps)));
  }
  const split = 6;
  const branches = Array.from({ length: count }, (_, j) => {
    const at = split + ((j + 0.4) / count) * (steps - split - 0.4);
    const [i, t] = [Math.floor(at), at - Math.floor(at)];
    const from = mix(path[i]!, path[i + 1]!, t);
    const axis = unit(sub(path[i + 1]!, path[i]!));
    const hand = (j % 2 === 0 ? 1 : -1) * (0.8 + 0.3 * rnd(`${spec.key}/hand/${j}`));
    const dir = unit(add(add(mul(axis, 0.5), mul(side, hand)), add(mul(cross(side, axis), 0.35 * sway(`${spec.key}/roll/${j}`)), mul(DOWN, 0.3))));
    const length = spec.length * 0.36 * (1 - 0.5 * (j / count)) * (0.88 + 0.24 * rnd(`${spec.key}/len/${j}`));
    const mid = add(from, mul(dir, length * 0.5));
    const end = add(mid, mul(unit(add(dir, mul(DOWN, 0.55))), length * 0.5));
    return { path: [from, mid, end], length, dir };
  });
  return { key: spec.key, out, side, path, split, branches };
}

const radius = (i: number, n: number): number => 0.023 - 0.012 * (i / n);

function stalks(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  const all = PANICLES.map((spec) => panicle(spec, scale === 50 ? 9 : 6));
  if (scale === 200) return all.map((p, k) => axisSolid(plant, "crown", p.path.filter((_, i) => i % 2 === 0), p.path.filter((_, i) => i % 2 === 0).map((_, i) => 0.024 - 0.001 * i), { ...RACHIS, prefix: "wp-stalk" }, k + 1));
  const levels: VolumeSolid[][] = [];
  const put = (level: number, solid: VolumeSolid): void => void (levels[level] ??= []).push(solid);
  all.forEach((p, k) => {
    const n = p.path.length - 1;
    put(0, axisSolid(plant, "crown", p.path.slice(0, 4), [0, 1, 2, 3].map((i) => radius(i, n)), BRACT, 10 * k + 1));
    put(1, axisSolid(plant, "crown", p.path.slice(3, p.split + 1), [3, 4, 5, 6].map((i) => radius(i, n)), BRACT, 10 * k + 2));
    [[0, 4, 0.04], [3, 7, 0.033]].forEach(([from, to, fat], b) => {
      const piece = p.path.slice(from, to! + 1);
      const lifted = piece.map((q, i) => add(q, mul(UP, 0.012 * Math.sin((Math.PI * i) / (piece.length - 1)))));
      put(b, axisSolid(plant, "crown", lifted, lifted.map((_, i) => (i === 0 ? fat! * 0.75 : i === lifted.length - 1 ? 0.008 : fat!)), { ...BRACT, tone: 0.56 }, 10 * k + 5 + b));
    });
    const thin = scale === 50 ? 0.006 : 0.008;
    p.branches.forEach((branch, j) => {
      const at = p.split + Math.floor(((j + 0.4) / p.branches.length) * (n - p.split - 0.4));
      const next = j + 1 < p.branches.length ? p.split + Math.floor(((j + 1.4) / p.branches.length) * (n - p.split - 0.4)) : n;
      if (next > at || j === p.branches.length - 1) put(2 + j, axisSolid(plant, "crown", p.path.slice(at, Math.max(next, at + 1) + 1), p.path.slice(at, Math.max(next, at + 1) + 1).map((_, i) => radius(at + i, n)), RACHIS, 100 * k + 10 * j + 1));
      put(2 + j, axisSolid(plant, "crown", branch.path, [thin, thin, thin * 0.8], RACHIS, 100 * k + 10 * j + 2));
    });
  });
  return ordered(levels.flat(), "wp-stalk");
}

/** 🌼️ The flower masses, or with `fruit` the drupes, that sit on the branches of {@link stalks}. */
function masses(scale: Scale, fruit: boolean, early = false): VolumeSolid[] {
  const dress = fruit ? DRUPE : FLOWER;
  const all = PANICLES.map((spec) => panicle(spec, scale === 50 ? 9 : 6));
  const levels: VolumeSolid[][] = [];
  const put = (level: number, solid: VolumeSolid): void => void (levels[level] ??= []).push(solid);
  all.forEach((p, k) => {
    const tip = p.path[p.path.length - 1]!;
    const fall = unit(sub(tip, p.path[p.path.length - 2]!));
    if (scale === 500) {
      const centre = p.path[8]!;
      const reach = Math.hypot(...sub(centre, p.path[0]!));
      put(k, lump(plant, "crown", centre, sub(tip, p.path[0]!), fruit ? [reach * 1.25, 0.08, 0.08] : [reach * 1.25, 0.13, 0.13], dress, k + 1, `${p.key}/500`, 0.12));
    } else if (scale === 200) {
      [7, 10, 13].forEach((i, m) => put(m, lump(plant, "crown", p.path[i]!, sub(p.path[i + 1] ?? tip, p.path[i - 1]!), fruit ? [0.1, 0.05, 0.05] : [0.14, 0.09, 0.09], dress, 10 * k + m, `${p.key}/200/${m}`, 0.2)));
    } else p.branches.forEach((branch, j) => {
      const [a, , c] = branch.path;
      const b = branch.path[1]!;
      if (fruit && scale === 50) {
        const count = Math.max(3, Math.round(branch.length / 0.055));
        for (let i = 0; i < count; i++) {
          const t = (i + 0.7) / (count + 0.2);
          const [from, to, u] = t < 0.5 ? [a!, b, 2 * t] : [b, c!, 2 * t - 1];
          const along = unit(sub(to, from));
          const off = turn(unit(cross(along, [0.2, 1, 0.3])), along, 2.4 * i + 6 * rnd(`${p.key}/${j}/turn`));
          const fat = 0.028 + 0.012 * rnd(`${p.key}/${j}/${i}/fat`);
          put(j, lump(plant, "crown", add(mix(from, to, u), mul(off, 0.016)), along, [0.044, fat, fat], dress, `${k}${j}${i}`, `${p.key}/${j}/${i}/drupes`, 0.3));
        }
      } else if (scale === 50) {
        put(j, lump(plant, "crown", mix(a!, b, 0.9), sub(b, a!), [branch.length * 0.32, 0.05, 0.05], dress, `${k}${j}a`, `${p.key}/${j}/a`, 0.22));
        put(j, lump(plant, "crown", mix(b, c!, 0.75), sub(c!, b), [branch.length * 0.28, 0.04, 0.04], dress, `${k}${j}b`, `${p.key}/${j}/b`, 0.22));
      } else put(j, lump(plant, "crown", mix(b, c!, 0.15), sub(c!, a!), fruit ? [branch.length * 0.45, 0.026, 0.026] : [branch.length * 0.5, 0.055, 0.055], dress, `${k}${j}`, `${p.key}/${j}/100`, fruit ? 0.3 : 0.2));
      if (j === p.branches.length - 1 && !(fruit && scale === 50)) put(j, lump(plant, "crown", add(tip, mul(fall, -0.02)), fall, fruit ? [0.05, 0.024, 0.024] : [0.07, 0.034, 0.034], dress, `${k}t`, `${p.key}/tip`, 0.2));
    });
  });
  return ordered(early ? levels.flat().reverse() : levels.flat(), early ? `${dress.prefix}-early` : dress.prefix);
}

/** 🗡️ Two younger spears beside the central one. */
function spears(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  return [
    { at: [0.034, 6.7, 0.028] as Vec, height: 0.42, lean: [0.1, 1, 0.07] as Vec },
    { at: [-0.062, 6.69, -0.03] as Vec, height: 0.3, lean: [-0.12, 1, -0.08] as Vec },
    { at: [-0.03, 6.72, -0.06] as Vec, height: 1.32, lean: [0.05, 1, -0.1] as Vec },
  ].map((s, i) => {
    const d = unit(s.lean);
    const path = [0, 0.35, 0.7, 1].map((t) => add(s.at, mul(d, t * s.height)));
    if (i === 2) return axisSolid(plant, "crown", [0, 0.3, 0.52, 0.72, 0.9, 1].map((t) => add(s.at, mul(d, t * s.height))), [0.02, 0.017, 0.03, 0.05, 0.036, scale === 200 ? 0.02 : 0.008], { material: "hemp-palm-leaf", tone: 0.6, prefix: "wp-spear" }, i + 1);
    return axisSolid(plant, "crown", path, [0.024, 0.02, 0.013, scale === 200 ? 0.015 : 0.005], { material: "hemp-palm-leaf", tone: 0.6, prefix: "wp-spear" }, i + 1);
  });
}

const snow = (scale: Scale): VolumeSolid[] => [
  ...snowOnBlades(plant, scale, (s) => s.material === "hemp-palm-leaf" && s.id.includes("-blade-"), { material: "season-snow", tone: 0.97, prefix: "wp-snow", depthM: scale === 50 ? 0.035 : scale === 100 ? 0.045 : scale === 200 ? 0.06 : 0.09, maxSlopeDeg: 64, inset: 0.3 }),
  lump(plant, "crown", [-0.02, 6.88, 0], [1, 0, 0], [0.15, 0.06, 0.13], { material: "season-snow", tone: 0.97, prefix: "wp-snow-cap" }, 1, "cap", 0.12),
];

const each = (make: (scale: Scale) => VolumeSolid[]) => ({ 50: make(50), 100: make(100), 200: make(200), 500: make(500) });

const parts = [
  part("young-spears", { en: "Younger spear leaves", de: "Jüngere Speerblätter" }, "base", 0.5, each(spears), { en: "Two folded spears of 42 and 30 cm beside the central one and the pleated club of the next fan, 1.3 m on its stalk when it stands highest above the crown, kept to 1:200; at 1:500 a spear of 5 cm is far below the 75 mm feature and left out.", de: "Zwei gefaltete Speere von 42 und 30 cm neben dem mittleren und die gefältelte Keule des nächsten Fächers, auf ihrem Stiel 1,3 m lang, wenn sie am höchsten über dem Schopf steht, bis 1:200 geführt; bei 1:500 liegt ein 5 cm dicker Speer weit unter dem 75-mm-Merkmal und entfällt." }, "leaves"),
  part("panicle-stalks", { en: "Sheathed panicle stalks", de: "Umscheidete Rispenstiele" }, "base", 2.2, each(stalks), { en: "Four panicles among the lower leaf bases: a thick stalk with two boat-shaped bracts, a drooping rachis and nine side branches at 1:50, six at 1:100, one stalk each at 1:200; at 1:500 a 4.6 cm stalk cannot be printed, the masses alone stand for the panicle. The ids are ordered so that a rising share grows a panicle from its base outwards.", de: "Vier Rispen zwischen den unteren Blattbasen: ein dicker Stiel mit zwei kahnförmigen Hochblättern, eine überhängende Spindel und neun Seitenäste bei 1:50, sechs bei 1:100, je ein Stiel bei 1:200; bei 1:500 ist ein 4,6 cm dicker Stiel nicht druckbar, die Massen allein stehen für die Rispe. Die Kennungen sind so geordnet, dass ein wachsender Anteil die Rispe von der Basis nach außen aufbaut." }),
  part("flowers", { en: "Flower masses", de: "Blütenmassen" }, "base", 1.6, each((s) => masses(s, false)), { en: "The tiny flowers are far below every feature; they are drawn as the dense yellow masses they form: two per branch at 1:50, one at 1:100, three per panicle at 1:200, one drooping mass at 1:500.", de: "Die winzigen Blüten liegen weit unter jedem Merkmal; gezeichnet sind die dichten gelben Massen, die sie bilden: zwei je Ast bei 1:50, eine bei 1:100, drei je Rispe bei 1:200, eine überhängende Masse bei 1:500." }),
  part("drupes", { en: "Drupes", de: "Steinfrüchte" }, "base", 4.5, each((s) => masses(s, true)), { en: "Kidney-shaped drupes of 10 to 12 mm sit by the hundred on a panicle; at 1:50 they are drawn as the knobbly bunches of half a dozen they form, 9 cm long, strung closely along every branch; from 1:100 they merge into knobbly strands, at 1:500 into one hanging bunch per panicle.", de: "Nierenförmige Steinfrüchte von 10 bis 12 mm sitzen zu Hunderten an einer Rispe; bei 1:50 sind sie als die knotigen Büschel von einem halben Dutzend gezeichnet, die sie bilden, 9 cm lang, dicht an jedem Ast aufgereiht; ab 1:100 verschmelzen sie zu knotigen Strängen, bei 1:500 zu einem hängenden Fruchtstand je Rispe." }),
  part("drupes-unripe", { en: "Unripe drupes", de: "Unreife Steinfrüchte" }, "base", 4.5, each((s) => masses(s, true, true)), { en: "The same bunches as the ripe drupes, ordered the other way round: as one share falls and the other rises, bunch after bunch turns from yellowish to blue-black, never two in one place.", de: "Dieselben Fruchtstände wie die reifen Steinfrüchte, umgekehrt geordnet: während der eine Anteil fällt und der andere steigt, färbt sich Büschel um Büschel von gelblich zu blauschwarz, nie zwei am selben Ort." }),
  part("snow", { en: "Snow on the fans", de: "Schnee auf den Fächern" }, "centre", 14, each(snow), { en: "A slab on every blade band that lies flatter than 64 degrees, 3.5 cm deep at 1:50 and thickened to 9 cm at 1:500 so that it stays visible, and a cap on the crown; hanging blades and dead fans shed their snow.", de: "Eine Platte auf jedem Blattband, das flacher als 64 Grad liegt, 3,5 cm stark bei 1:50 und bis 9 cm bei 1:500 verdickt, damit sie sichtbar bleibt, dazu eine Haube auf dem Schopf; hängende Spreiten und tote Fächer werfen den Schnee ab." }),
];

const T = calendarTitles("windmill-palm");
const stage = (id: string, tissues: StageBody["tissues"], shown: StageBody["parts"], notes: StageBody["notes"]): StageBody => ({ stage: id, title: T[id]!, tissues, parts: shown, notes });

const season: Season = {
  asset: "windmill-palm",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts authored by scripts/m13/windmill-palm.ts on the rig of the asset; a female plant is shown, since the species is dioecious and only females carry fruit.", de: "Teile mit scripts/m13/windmill-palm.ts auf dem Rig des Assets erstellt; gezeigt ist eine weibliche Pflanze, denn die Art ist zweihäusig und nur weibliche tragen Früchte." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: plant.asset.summary.en, de: plant.asset.summary.de.replace("winterhärteste", "frosthärteste") },
  materials: [
    tint("fibre-light", { en: "Weathered fibre", de: "Verwitterte Faser" }, "#8a7355"),
    tint("fan-light", { en: "Fan in the light, fresh green", de: "Fächer im Licht, frischgrün" }, "#7c9a58"),
    tint("fan-deep", { en: "Fan in the shade, dark green", de: "Fächer im Schatten, dunkelgrün" }, "#3a5634"),
    tint("fan-winter", { en: "Winter fan leaf, dull olive green", de: "Winterliches Fächerblatt, stumpf olivgrün" }, "#4a5a3a"),
    tint("fan-young", { en: "Young spear leaf, light green", de: "Junges Speerblatt, hellgrün" }, "#86a052"),
    tint("fan-dry", { en: "Drought-stressed fan leaf", de: "Trockengestresstes Fächerblatt" }, "#84875a"),
    tint("fan-frosted", { en: "Frost-bronzed fan leaf", de: "Frostgebräuntes Fächerblatt" }, "#6a6442"),
    tint("spear-frosted", { en: "Frost-killed spear", de: "Erfrorener Speer" }, "#7d6a47"),
    tint("palm-bract", { en: "Orange-yellow sheathing bract", de: "Orangegelbes Hochblatt" }, "#d6a04a"),
    tint("palm-rachis", { en: "Yellow panicle branch", de: "Gelber Rispenast" }, "#cdb556"),
    tint("palm-flower", { en: "Bright yellow flowers", de: "Leuchtend gelbe Blüten" }, "#e2c23c"),
    tint("flower-bud", { en: "Greenish yellow flower buds", de: "Grünlich gelbe Blütenknospen" }, "#c9c466"),
    tint("flower-faded", { en: "Faded flowers", de: "Verblühte Blüten" }, "#b39a56"),
    tint("drupe-green", { en: "Green drupe", de: "Grüne Steinfrucht" }, "#6f8c44"),
    tint("drupe-yellowish", { en: "Yellowish drupe", de: "Gelbliche Steinfrucht" }, "#a9a653"),
    tint("drupe-ripe", { en: "Blue-black drupe with a white bloom", de: "Blauschwarze, weiß bereifte Steinfrucht" }, "#414a66"),
    tint("stalk-dry", { en: "Dry fruit stalk", de: "Trockener Fruchtstiel" }, "#a48f62"),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f3f6f9", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "hemp-palm-fibre": "#5e4c39", "hemp-palm-stem": "#77634b", "hemp-palm-leaf": "#3f5f3a", "dead-palm-leaf": "#a38c60" },
  tissues: [
    { id: "fans", title: { en: "Fan leaves", de: "Fächerblätter" }, materials: ["hemp-palm-leaf"], ids: ["lf-mid", "lf-stalk"], pivot: "base" },
    { id: "fans-lit", title: { en: "Fan leaves in the light", de: "Fächerblätter im Licht" }, materials: ["hemp-palm-leaf"], ids: ["lf-lit"], pivot: "base" },
    { id: "fans-dim", title: { en: "Fan leaves in the shade", de: "Fächerblätter im Schatten" }, materials: ["hemp-palm-leaf"], ids: ["lf-dim"], pivot: "base" },
    { id: "spear", title: { en: "Central spear leaf", de: "Mittleres Speerblatt" }, materials: ["hemp-palm-leaf"], ids: ["spear"], pivot: "base" },
    { id: "fibre", title: { en: "Loose tufts of fibre", de: "Lose Faserbüschel" }, materials: ["hemp-palm-fibre"], ids: ["fibre-"], pivot: "base" },
    { id: "dead-fans", title: { en: "Dead fans below the crown", de: "Tote Fächer unter der Krone" }, materials: ["dead-palm-leaf"], pivot: "base" },
  ],
  parts,
  stages: [
    stage("winter-rest", { fans: look(1, 1, "fan-winter"), "fans-lit": look(1), "fans-dim": look(1, 1, "fan-deep"), spear: look(1, 0.55), "dead-fans": look(1), fibre: look(1, 1, "fibre-light") }, { "young-spears": look(1, 0.5), "panicle-stalks": look([1, 0, 0, 0], 1, "stalk-dry"), drupes: look([0.6, 0, 0, 0]) }, { en: "The fans dull to olive, all spears stay short and closed. The last drupes drop or are eaten and the dry stalks are cut out early in winter: the crown carries no inflorescences.", de: "Die Fächer werden stumpf olivgrün, alle Speere bleiben kurz und geschlossen. Die letzten Früchte fallen oder werden gefressen, und die trockenen Stiele werden früh im Winter herausgeschnitten: der Schopf trägt keine Blütenstände." }),
    stage("new-leaves", { fans: look(1, 1, ["fan-winter", "hemp-palm-leaf"]), "fans-lit": look(1, 1, ["hemp-palm-leaf", "fan-light"]), "fans-dim": look(1, 1, "fan-deep"), spear: look(1, [0.55, 1.15], ["hemp-palm-leaf", "fan-young"]), "dead-fans": look(1), fibre: look(1, 1, "fibre-light") }, { "young-spears": look(1, [0.5, 1, 1], ["hemp-palm-leaf", "fan-young"]), "panicle-stalks": look([0, 0, 1]) }, { en: "The spears lengthen and turn light green, the foremost rises as a pleated club above the crown; the fans green up again. Towards the end the sheathed stalks of the panicles push out between the lower leaf bases and branch.", de: "Die Speere strecken sich und werden hellgrün, der vorderste steigt als gefältelte Keule über den Schopf; die Fächer ergrünen wieder. Gegen Ende schieben die umscheideten Rispenstiele zwischen den unteren Blattbasen heraus und verzweigen sich." }),
    stage("flowering", { fans: look(1), "fans-lit": look(1, 1, "fan-light"), "fans-dim": look(1, 1, "fan-deep"), spear: look(1, [1.15, 1], ["fan-young", "hemp-palm-leaf"]), "dead-fans": look(1), fibre: look(1, 1, "fibre-light") }, { "young-spears": look(1, 1, "fan-young"), "panicle-stalks": look(1), flowers: look(1, [0.5, 1, 1], ["flower-bud", "palm-flower"]) }, { en: "The flower masses swell from greenish buds to dense bright yellow panicles that droop below the fans.", de: "Die Blütenmassen schwellen von grünlichen Knospen zu dichten, leuchtend gelben Rispen, die unter den Fächern überhängen." }),
    stage("fruit-green", { fans: look(1), "fans-lit": look(1, 1, "fan-light"), "fans-dim": look(1, 1, "fan-deep"), spear: look(1, [1, 0.8]), "dead-fans": look(1), fibre: look(1, 1, "fibre-light") }, { "young-spears": look(1, [1, 0.75], ["fan-young", "hemp-palm-leaf"]), "panicle-stalks": look(1), flowers: look([1, 0, 0], [1, 0.7], ["palm-flower", "flower-faded"]), "drupes-unripe": look([0, 1, 1], [0.45, 0.8, 1], ["drupe-green", "drupe-yellowish"]) }, { en: "The flowers fade and fall while the green drupes set and swell along the branches, yellowing towards the end. The club has opened into a fan and is followed by a shorter spear.", de: "Die Blüten verblassen und fallen, während die grünen Früchte an den Ästen ansetzen, schwellen und gegen Ende gelblich werden. Die Keule hat sich zum Fächer geöffnet, ein kürzerer Speer folgt ihr." }),
    stage("fruit-ripe", { fans: look(1, 1, ["hemp-palm-leaf", "fan-winter"]), "fans-lit": look(1, 1, ["fan-light", "hemp-palm-leaf"]), "fans-dim": look(1, 1, "fan-deep"), spear: look(1, [0.8, 0.55]), "dead-fans": look(1), fibre: look(1, 1, "fibre-light") }, { "young-spears": look(1, [0.75, 0.5]), "panicle-stalks": look(1, 1, ["palm-rachis", "stalk-dry"]), "drupes-unripe": look([1, 0, 0], 1, "drupe-yellowish"), drupes: look([0, 1, 0.6]) }, { en: "Bunch after bunch the drupes turn blue-black under a white bloom, heavy on yellow stalks that slowly dry; later birds take the first of them.", de: "Büschel um Büschel färben sich die Früchte unter weißem Reif blauschwarz, schwer an gelben Stielen, die langsam eintrocknen; später holen Vögel die ersten." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], pose: "snow", notes: { en: "Snow lies on the flat bands of the fans and on the crown; the hanging tips and the dead fans stay bare.", de: "Schnee liegt auf den flachen Bändern der Fächer und auf dem Schopf; die hängenden Spitzen und die toten Fächer bleiben frei." } },
    drought: { tissues: { fans: { share: 1, size: 1, material: "fan-dry" }, "fans-lit": { share: 1, size: 1, material: "fan-dry" }, "fans-dim": { share: 1, size: 1, material: "fan-winter" }, spear: { share: 1, size: 0.85, material: "fan-dry" } }, parts: [], notes: { en: "In a long drought the fans turn a dull yellowish olive and the spear stops growing.", de: "Bei langer Trockenheit werden die Fächer stumpf gelblich-oliv, und der Speer wächst nicht weiter." } },
    frost: { tissues: { fans: { share: 1, size: 1, material: "fan-frosted" }, "fans-lit": { share: 1, size: 1, material: "fan-frosted" }, "fans-dim": { share: 1, size: 1, material: "fan-winter" }, spear: { share: 1, size: 0.8, material: "spear-frosted" } }, parts: [], notes: { en: "Hard frost near the limit of the species bronzes the fans and kills the tip of the spear.", de: "Strenger Frost nahe der Grenze der Art bräunt die Fächer und tötet die Speerspitze." } },
  },
  swatches: swatchesOf(plant.id, plant.asset.materials.map((m) => m.id), {
    goofy: { "fibre-light": "shade", "fan-light": "grass", "fan-deep": "grass", "fan-winter": "grass", "fan-young": "grass", "fan-dry": "sunflower", "fan-frosted": "shade", "spear-frosted": "shade", "palm-bract": "sunflower", "palm-rachis": "sunflower", "palm-flower": "sunflower", "flower-bud": "cream", "flower-faded": "cream", "drupe-green": "grass", "drupe-yellowish": "sunflower", "drupe-ripe": "sky", "stalk-dry": "shade", "season-snow": "cream" },
    aquarell: { "fibre-light": "sepia", "fan-light": "sap-green-pale", "fan-deep": "neutral-tint", "fan-winter": "sap-green", "fan-young": "sap-green-pale", "fan-dry": "yellow-ochre", "fan-frosted": "burnt-sienna-pale", "spear-frosted": "burnt-sienna-pale", "palm-bract": "yellow-ochre", "palm-rachis": "yellow-ochre-pale", "palm-flower": "yellow-ochre", "flower-bud": "yellow-ochre-pale", "flower-faded": "burnt-sienna-pale", "drupe-green": "sap-green-pale", "drupe-yellowish": "yellow-ochre-pale", "drupe-ripe": "neutral-tint", "stalk-dry": "burnt-sienna-pale", "season-snow": "paper" },
    manga: { "fibre-light": "tone-dark", "fan-light": "white", "fan-deep": "tone-dark", "fan-winter": "black", "fan-young": "white", "fan-dry": "tone-light", "fan-frosted": "tone-dark", "spear-frosted": "tone-dark", "palm-bract": "tone-light", "palm-rachis": "white", "palm-flower": "white", "flower-bud": "tone-light", "flower-faded": "tone-light", "drupe-green": "tone-light", "drupe-yellowish": "tone-light", "drupe-ripe": "black", "stalk-dry": "tone-dark", "season-snow": "white" },
    futuristic: { "fibre-light": "hull-lift", "fan-light": "cyan", "fan-deep": "hull-deep", "fan-winter": "visor", "fan-young": "holo", "fan-dry": "hull-lift", "fan-frosted": "hull", "spear-frosted": "hull", "palm-bract": "cyan", "palm-rachis": "holo", "palm-flower": "glow", "flower-bud": "holo", "flower-faded": "hull-lift", "drupe-green": "holo", "drupe-yellowish": "cyan", "drupe-ripe": "magenta", "stalk-dry": "hull", "season-snow": "glow" },
    retro: { "fibre-light": "brown-black", "fan-light": "mustard-flat", "fan-deep": "teal-flat", "fan-winter": "teal-flat", "fan-young": "mustard-flat", "fan-dry": "mustard", "fan-frosted": "burnt-orange", "spear-frosted": "burnt-orange", "palm-bract": "burnt-orange-flat", "palm-rachis": "mustard", "palm-flower": "mustard-flat", "flower-bud": "mustard", "flower-faded": "cream", "drupe-green": "teal", "drupe-yellowish": "mustard", "drupe-ripe": "brown-black", "stalk-dry": "burnt-orange", "season-snow": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`, JSON.stringify(census(plant, season, 50)));
