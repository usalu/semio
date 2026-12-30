/** 🟫️ The seasons of the clipped hornbeam hedge (Carpinus betulus): `node hornbeam-hedge.ts [out.json]` writes `🗂️catalog/🌳️vegetation/hornbeam-hedge/🍂️season/🔣️.json`.
 *
 * A clipped hornbeam keeps its dead leaves: copper to pale brown through the winter over dense twigwork of which only the cut ends in the clipped faces show, pushed off by the pleated light-green leaves in spring; a dark green wall in summer, a low yellow-green and reddish flush on the top after the first cut, yellow, then brown in autumn.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — swatch table
 * @see https://en.wikipedia.org/wiki/Carpinus_betulus — leaves, bark, twigs
 * @see https://en.wikipedia.org/wiki/Marcescence — retained dead leaves of clipped hornbeam and beech
 * @see https://www.rhs.org.uk/plants/3028/carpinus-betulus/details — hedge use, clipping
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blob, census, ends, leaves, len, litter, look, mul, outline, part, readPlant, rnd, SCALES, smooth, stage, sub, sway, take, tint, tips, twigSolids, UP, writeSeason, type Scale, type Site, type Twig, type Vec, type Wood } from "../kit/🟦️.ts";
import { swatchTable } from "./lib.ts";

const plant = readPlant("hornbeam-hedge");

const [BASE_M, TOP_M, END_M, PLANTS] = [0.33, 1.865, 1.585, 6];
const TIP_M: Record<Scale, number> = { 50: 0.005, 100: 0.01, 200: 0.02, 500: 0.05 };
const halfThick = (y: number): number => 0.345 - 0.065 * Math.max(0, Math.min(1, (y - BASE_M) / (TOP_M - BASE_M)));
const length = (path: readonly Vec[]): number => path.slice(1).reduce((sum, p, i) => sum + len(sub(p, path[i]!)), 0);
const twig = (key: string, bone: string, order: number, points: readonly Vec[], r0: number, r1: number, count: number): Twig => {
  const line = smooth(points, points.map((_, i) => r0 + (r1 - r0) * (i / (points.length - 1)) ** 0.8), count);
  return { key, bone, order, path: line.path, radii: line.values, lengthM: length(line.path) };
};
const atHeight = (path: readonly Vec[], y: number): Vec => {
  for (let i = 1; i < path.length; i++) if (path[i]![1] >= y) { const t = (y - path[i - 1]![1]) / Math.max(path[i]![1] - path[i - 1]![1], 1e-9); return add(path[i - 1]!, mul(sub(path[i]!, path[i - 1]!), Math.max(0, Math.min(1, t)))); }
  return path[path.length - 1]!;
};

/** 🧹️ The twigwork of a clipped hedge at one scale, as far as it can ever be seen: the cut ends. The leaf mass is closed in every season, so the limbs inside it are not modelled; every twig is the last `STUB_M` of a shoot that comes square out of the mass and is cut `proud` of it by the shears: `rows` by `columns` on each face, `top` on the top and `side` on each end of the row, each foot inside the block of its plant. */
const STUB_M: Record<Scale, number> = { 50: 0.11, 100: 0.14, 200: 0.2, 500: 0.3 };
function clipped(scale: Scale, rows: number, columns: number, top: number, side: number): Twig[] {
  const tip = TIP_M[scale];
  const out: Twig[] = [];
  for (let i = 1; i <= PLANTS; i++) {
    const bone = `block-${i}`;
    const stems = plant.levels[scale].wood.filter((w) => w.bone === `stem-${i}` && /^stem-\d+(-[ab])?$/u.test(w.id));
    const x0 = stems.reduce((sum, w) => sum + w.path[0]![0], 0) / stems.length;
    const stub = (key: string, target: Vec, normal: Vec): void => {
      const lean: Vec = [normal[0] + 0.22 * sway(`${key}/lx`), normal[1] + 0.22 * sway(`${key}/ly`) + 0.12, normal[2] + 0.22 * sway(`${key}/lz`)];
      const d = mul(lean, 1 / len(lean));
      out.push(twig(key, bone, 2, [sub(target, mul(d, STUB_M[scale])), sub(target, mul(d, STUB_M[scale] * 0.5)), target], Math.max(tip * 1.3, 0.007), tip, 2));
    };
    for (const face of [-1, 1]) for (let r = 0; r < rows; r++) for (let c = 0; c < columns; c++) {
      const key = `face/${i}/${face}/${r}/${c}`;
      const y = BASE_M + 0.1 + ((r + 0.2 + 0.6 * rnd(`${key}/y`)) / rows) * (TOP_M - BASE_M - 0.14);
      stub(key, [x0 + ((c + 0.2 + 0.6 * rnd(`${key}/x`)) / columns - 0.5) * 0.58, y, face * (halfThick(y) + 0.025)], [0, 0, face]);
    }
    for (let t = 0; t < top; t++) {
      const key = `top/${i}/${t}`;
      const z = ((t % 2 === 0 ? -1 : 1) * (0.06 + 0.17 * rnd(`${key}/z`)));
      stub(key, [x0 + ((t + 0.2 + 0.6 * rnd(`${key}/x`)) / top - 0.5) * 0.58, TOP_M - 0.045 + 0.02 * rnd(`${key}/y`), z], UP);
    }
    if (i === 1 || i === PLANTS) for (let e = 0; e < side; e++) {
      const key = `end/${i}/${e}`;
      const y = BASE_M + 0.12 + ((e + 0.2 + 0.6 * rnd(`${key}/y`)) / side) * (TOP_M - BASE_M - 0.2);
      stub(key, [(i === 1 ? -1 : 1) * (END_M + 0.025), y, (e % 2 === 0 ? -1 : 1) * halfThick(y) * (0.2 + 0.6 * rnd(`${key}/z`))], [i === 1 ? -1 : 1, 0, 0]);
    }
  }
  return out;
}
const framework: Record<Scale, Twig[]> = { 50: clipped(50, 7, 3, 13, 5), 100: clipped(100, 4, 1, 3, 4), 200: clipped(200, 2, 1, 1, 2), 500: [] };
const twigs = framework;

const wood = { material: "hornbeam-twig", tone: 0.36, prefix: "twig" };
const fresh = { material: "hornbeam-leaf-young", tone: 0.74 };
const fallen = { material: "hornbeam-litter", tone: 0.6 };
const snowy = { material: "hornbeam-snow", tone: 0.96 };

const high = (t: Twig): boolean => t.path[t.path.length - 1]![1] > TOP_M - 0.05;
const cut = (s: Scale): Site[] => tips(plant, twigs[s]);
const inFace = (s: Scale): Site[] => cut(s).filter((site) => site.p[1] <= TOP_M - 0.05);
const onTop = (s: Scale): Site[] => cut(s).filter((site) => site.p[1] > TOP_M - 0.05).map((site) => ({ ...site, axis: UP, out: UP }));
const pleated = outline({ kind: "simple", lengthM: 0.06, widthM: 0.036, pointed: 0.8, stalk: 0.1 });
const grownLeaf = outline({ kind: "simple", lengthM: 0.06, widthM: 0.032, pointed: 0.8, stalk: 0.1 });
const strewn = (s: Scale, rings: number, leafM: number, density: number) => [-1.05, 0, 1.05].flatMap((x, k) => litter(plant, s, { ...fallen, prefix: `litter-${"abc"[k]}`, centre: [x, 0, 0.05 * (k - 1)], radiusM: 0.85, rings, leafM, widthM: leafM * 0.55, density }));
const cap = (s: Scale, depthM: number) => plant.levels[s].masses.filter((m) => m.id.startsWith("block")).map((m, i) => blob(plant, m.bone, [m.centre[0], TOP_M + depthM * 0.28, 0], [1, 0, 0], UP, [Math.max(m.radii[1], 0.3) * 1.02, depthM / 2, halfThick(TOP_M) * 0.97], { ...snowy, prefix: "snow" }, i + 1));

const parts = [
  part("twigs", { en: "Cut twig ends in the faces", de: "Gekappte Zweigenden in den Seitenflächen" }, "base", 4, {
    50: twigSolids(plant, twigs[50].filter((t) => !high(t)), wood, false),
    100: twigSolids(plant, twigs[100].filter((t) => !high(t)), wood, false),
    200: twigSolids(plant, twigs[200].filter((t) => !high(t)), wood, false),
  }, { en: "The leaf mass is closed in every season, so only the cut ends of the twigwork are modelled: the last stretch of a shoot that comes square out of the mass and is cut 2 cm proud of it, where the shears pass. 1:50: 42 ends of 11 cm a plant in the two faces and 5 at each end of the row, drawn at the printable 10 mm (4 mm in the hedge); 1:100: 8 ends a plant at 20 mm; 1:200: 4 ends a plant at 40 mm; 1:500: below the printable 100 mm, the mass alone stands.", de: "Die Laubmasse ist zu jeder Jahreszeit geschlossen, darum sind vom Zweigwerk nur die gekappten Enden modelliert: das letzte Stück eines Triebs, der rechtwinklig aus der Masse tritt und 2 cm davor gekappt ist, wo die Schere läuft. 1:50: 42 Enden von 11 cm je Pflanze in den beiden Seitenflächen und 5 an jedem Ende der Reihe, mit den druckbaren 10 mm gezeichnet (in der Hecke 4 mm); 1:100: 8 Enden je Pflanze mit 20 mm; 1:200: 4 Enden je Pflanze mit 40 mm; 1:500: unter den druckbaren 100 mm, allein die Masse steht." }, "stem-bark"),
  part("top-twigs", { en: "Cut twig ends of the clipped top", de: "Gekappte Zweigenden der Oberseite" }, "base", 1, {
    50: twigSolids(plant, twigs[50].filter(high), { ...wood, prefix: "top-twig" }, false),
    100: twigSolids(plant, twigs[100].filter(high), { ...wood, prefix: "top-twig" }, false),
    200: twigSolids(plant, twigs[200].filter(high), { ...wood, prefix: "top-twig" }, false),
  }, { en: "The ends that stand in the clipped top, a part of their own because they carry the summer flush when the closed green wall shows no other twig. 1:50: 13 ends a plant at 10 mm; 1:100: 3 at 20 mm; 1:200: one at 40 mm; 1:500: below the printable feature.", de: "Die Enden, die in der Oberseite stehen, als eigener Teil, weil sie den Johannistrieb tragen, wenn die geschlossene grüne Wand sonst keinen Zweig zeigt. 1:50: 13 Enden je Pflanze mit 10 mm; 1:100: 3 mit 20 mm; 1:200: eines mit 40 mm; 1:500: unter der druckbaren Grösse." }, "stem-bark"),
  part("dry-leaves", { en: "Dry leaves held at the twig ends", de: "Dürre Blätter, an den Zweigenden gehalten" }, "base", 2, {
    50: leaves(plant, 50, inFace(50), { ...fresh, material: "hornbeam-leaf-copper", tone: 0.5, prefix: "dry", blade: grownLeaf, count: 3, stepDeg: 137.5, spreadDeg: 62, droop: 0.35 }),
    100: leaves(plant, 100, inFace(100), { ...fresh, material: "hornbeam-leaf-copper", tone: 0.5, prefix: "dry", blade: outline({ kind: "simple", lengthM: 0.09, widthM: 0.05, pointed: 0.8, stalk: 0.1 }), count: 3, stepDeg: 137.5, spreadDeg: 62, droop: 0.35 }),
  }, { en: "1:50: three leaves of 6 cm hanging at every cut twig end of the faces (268): they are what turns yellow first in autumn and what is still held, copper then pale, when the wall thins towards spring; 1:100: three leaves drawn 9 cm at every face twig; 1:200 and 1:500: below the printable feature, the colour of the mass carries it.", de: "1:50: drei hängende Blätter von 6 cm an jedem gekappten Zweigende der Seitenflächen (268): Sie färben im Herbst zuerst gelb und werden, kupfern, dann fahl, noch gehalten, wenn sich die Wand gegen das Frühjahr lichtet; 1:100: drei Blätter, 9 cm gezeichnet, an jedem Seitenzweig; 1:200 und 1:500: unter der druckbaren Grösse, die Farbe der Masse trägt es." }, "leaf-face"),
  part("young-leaves", { en: "Pleated fresh leaves at the twig ends", de: "Gefältelte frische Blätter an den Zweigenden" }, "base", 3, {
    50: leaves(plant, 50, inFace(50), { ...fresh, prefix: "pleat", blade: pleated, count: 4, stepDeg: 137.5, spreadDeg: 58, droop: 0.15 }),
  }, { en: "1:50: four pleated leaves at every cut twig end of the faces (268), growing from 3.5 to 6 cm (the 5 cm of the young leaf drawn a little larger, so that the light green prints against the wall); 1:100 to 1:500: single leaves lie below the printable feature, the colour of the mass carries the leafing.", de: "1:50: vier gefältelte Blätter an jedem gekappten Zweigende der Seitenflächen (268), die von 3,5 auf 6 cm wachsen (die 5 cm des jungen Blatts etwas grösser gezeichnet, damit das Hellgrün vor der Wand druckt); 1:100 bis 1:500: Einzelblätter liegen unter der druckbaren Grösse, die Farbe der Masse trägt den Austrieb." }, "leaf-face"),
  part("flush", { en: "Summer flush on the clipped top", de: "Johannistrieb auf der geschnittenen Oberseite" }, "base", 2, {
    50: [...leaves(plant, 50, onTop(50).filter((_, i) => i % 3 !== 0), { ...fresh, material: "hornbeam-flush", prefix: "flush-green", blade: grownLeaf, count: 5, stepDeg: 137.5, spreadDeg: 58, size: 0.9 }), ...leaves(plant, 50, onTop(50).filter((_, i) => i % 3 === 0), { ...fresh, material: "hornbeam-flush-red", tone: 0.6, prefix: "flush-red", blade: grownLeaf, count: 4, stepDeg: 137.5, spreadDeg: 50, size: 1 })],
    100: leaves(plant, 100, onTop(100), { ...fresh, material: "hornbeam-flush", prefix: "flush-green", blade: outline({ kind: "simple", lengthM: 0.09, widthM: 0.05, pointed: 0.8, stalk: 0.1 }), count: 4, stepDeg: 137.5, spreadDeg: 30 }),
  }, { en: "1:50: tufts of four or five leaves of 6 cm standing on the cut ends of the top, two of three yellow-green, one reddish; 1:100: one tuft drawn 9 cm on each top twig; 1:200 and 1:500: below the printable feature.", de: "1:50: Büschel aus vier bis fünf Blättern von 6 cm auf den gekappten Enden der Oberseite, zwei von drei gelbgrün, eines rötlich; 1:100: je Deckzweig ein Büschel, 9 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-face"),
  part("litter", { en: "Shed brown leaves at the foot of the hedge", de: "Abgeworfenes braunes Laub am Heckenfuss" }, "centre", 2, {
    50: strewn(50, 9, 0.06, 0.45),
    100: strewn(100, 5, 0.08, 0.35),
  }, { en: "1:50: three overlapping patches of nine rings of leaves of 6 cm along the row; 1:100: five rings each of leaves drawn 8 cm; 1:200 and 1:500: below the printable feature.", de: "1:50: drei überlappende Flecken aus je neun Ringen von Blättern mit 6 cm entlang der Reihe; 1:100: je fünf Ringe, die Blätter 8 cm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("snow", { en: "Snow on the clipped top", de: "Schnee auf der geschnittenen Oberseite" }, "centre", 60, {
    50: cap(50, 0.07), 100: cap(100, 0.07), 200: cap(200, 0.08), 500: cap(500, 0.12),
  }, { en: "1:50 and 1:100: a flat rounded slab of 7 cm on each of the six blocks; 1:200: 8 cm; 1:500: 12 cm, the printable thickness.", de: "1:50 und 1:100: eine flache, gerundete Platte von 7 cm auf jedem der sechs Blöcke; 1:200: 8 cm; 1:500: 12 cm, die druckbare Dicke." }),
];

type L = ReturnType<typeof look>;
const hedge = (mass: L, sprays: L, shoots: L = look(1, 1, typeof sprays.material === "string" || sprays.material === undefined ? sprays.material : [...sprays.material] as [string, string])) => ({ mass, sprays, "spray-shoots": shoots });
const sprayShoots = SCALES.flatMap((s) => plant.levels[s].masses.filter((m) => m.id.startsWith("leaf-spray") && m.id.endsWith("-shoot")).map((m) => `${m.id}$`)).filter((id, i, all) => all.indexOf(id) === i);
const sprayLeaves = SCALES.flatMap((s) => plant.levels[s].masses.filter((m) => m.id.startsWith("leaf-spray") && !m.id.endsWith("-shoot")).map((m) => `${m.id}$`)).filter((id, i, all) => all.indexOf(id) === i);

const season: Season = {
  asset: "hornbeam-hedge",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Clipped twigwork constructed from the stems of the asset to its clipped faces; stages tuned by eye against descriptions of Carpinus betulus as a hedge that keeps its dead leaves (sources in the ticket report).", de: "Geschnittenes Zweigwerk von den Stämmchen des Assets bis zu seinen Schnittflächen konstruiert; Stadien nach Augenmass an Beschreibungen von Carpinus betulus als Hecke abgestimmt, die ihr dürres Laub behält (Quellen im Ticketbericht)." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A clipped hornbeam hedge segment (Carpinus betulus) 3.14 m long and 1.87 m high: six plants clipped into one dense, flat-topped mass, 0.70 m thick at the base and battered to 0.56 m at the shoulder so light reaches the lower foliage; the lowest 0.35 m is open, so the grey, fluted stems and the mulched planting strip show at large scale.", de: "Ein Abschnitt einer geschnittenen Hainbuchenhecke (Carpinus betulus), 3,14 m lang und 1,87 m hoch: sechs Pflanzen, zu einer dichten Masse mit ebener Oberseite geschnitten, am Fuss 0,70 m dick und zur Schulter auf 0,56 m verjüngt, damit Licht das untere Laub erreicht; die untersten 0,35 m sind offen, sodass im grossen Massstab die grauen, spannrückigen Stämmchen und der gemulchte Pflanzstreifen zu sehen sind." },
  materials: [
    tint("hornbeam-twig", { en: "Grey-brown twigs", de: "Graubraune Zweige" }, "#62574c"),
    tint("hornbeam-leaf-young", { en: "Pleated fresh light green", de: "Gefälteltes frisches Hellgrün" }, "#b4cf62"),
    tint("hornbeam-leaf-summer", { en: "Dark summer green", de: "Dunkles Sommergrün" }, "#3d6a32"),
    tint("hornbeam-flush", { en: "Light yellow-green new shoots", de: "Hell gelbgrüne Neutriebe" }, "#a9bb58"),
    tint("hornbeam-flush-red", { en: "Reddish new shoots", de: "Rötliche Neutriebe" }, "#a2694b"),
    tint("hornbeam-leaf-yellow", { en: "Yellow autumn leaves", de: "Gelbes Herbstlaub" }, "#c4a444"),
    tint("hornbeam-leaf-lime", { en: "Leaves paling to yellow-green", de: "Zu Gelbgrün verblassendes Laub" }, "#9fb046"),
    tint("hornbeam-leaf-gold", { en: "Golden yellow leaves with tan margins", de: "Goldgelbes Laub mit lohfarbenen Rändern" }, "#cfa646"),
    tint("hornbeam-leaf-tan", { en: "Tan leaves, the yellow gone", de: "Lohfarbenes Laub, das Gelb vergangen" }, "#c8964e"),
    tint("hornbeam-mass-lime", { en: "Wall paling to yellow-green", de: "Zu Gelbgrün verblassende Wand" }, "#84993c"),
    tint("hornbeam-mass-yellow", { en: "Deep yellow leaves in the depth of the wall", de: "Sattgelbes Laub in der Tiefe der Wand" }, "#ac963a"),
    tint("hornbeam-mass-tan", { en: "Tan leaves in the depth of the wall", de: "Lohfarbenes Laub in der Tiefe der Wand" }, "#a0763a"),
    tint("hornbeam-leaf-copper", { en: "Copper-brown dry leaves", de: "Kupferbraunes dürres Laub" }, "#c08a52"),
    tint("hornbeam-leaf-pale", { en: "Weathered pale-brown dry leaves", de: "Verwittertes, fahlbraunes dürres Laub" }, "#cdb48a"),
    tint("hornbeam-mass-copper", { en: "Copper-brown dry leaves in the depth of the wall", de: "Kupferbraunes dürres Laub in der Tiefe der Wand" }, "#8a5c36"),
    tint("hornbeam-mass-pale", { en: "Pale-brown dry leaves in the depth of the wall", de: "Fahlbraunes dürres Laub in der Tiefe der Wand" }, "#977c5c"),
    tint("hornbeam-mass-thin", { en: "Thinned brown wall with grey twigwork showing", de: "Gelichtete braune Wand, durch die graues Zweigwerk scheint" }, "#8e7d68"),
    tint("hornbeam-mass-flushing", { en: "Wall greening behind the young leaves", de: "Hinter dem jungen Laub ergrünende Wand" }, "#8fa45c"),
    tint("hornbeam-leaf-dry", { en: "Leaves browning at the margins in drought", de: "Bei Trockenheit an den Rändern bräunendes Laub" }, "#7d7a3e"),
    tint("hornbeam-litter", { en: "Shed dry leaves", de: "Abgeworfenes dürres Laub" }, "#9c7a4e"),
    tint("hornbeam-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "hornbeam-bark": "#77736c", "hornbeam-leaf": "#55813a", "hornbeam-wood": "#e0d3b4", "bark-mulch": "#5b4737" },
  tissues: [
    { id: "mass", title: { en: "Clipped leaf mass", de: "Geschnittene Laubmasse" }, materials: ["hornbeam-leaf"], ids: ["block", "hedge-core"], regions: ["leaf-core"], pivot: "centre" },
    { id: "sprays", title: { en: "Leaves in the clipped faces", de: "Blätter in den Schnittflächen" }, materials: ["hornbeam-leaf"], ids: sprayLeaves, regions: ["leaf-face"], pivot: "base" },
    { id: "spray-shoots", title: { en: "Shoots that carry the leaves in the clipped faces", de: "Triebe, die die Blätter in den Schnittflächen tragen" }, materials: ["hornbeam-leaf"], ids: sprayShoots, pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", hedge(look(1, 1, ["hornbeam-mass-copper", "hornbeam-mass-pale"]), look([1, 0.75], 1, ["hornbeam-leaf-copper", "hornbeam-leaf-pale"])), { twigs: look(1), "top-twigs": look(1), "dry-leaves": look([1, 0.8], 1, ["hornbeam-leaf-copper", "hornbeam-leaf-pale"]), litter: look([0.3, 0.5]) }, { en: "Copper, then pale brown dry leaves stay on the hedge, lighter in the faces than in the depth of the wall; the leaves in the faces thin through the winter and the cut twig ends stand out.", de: "Kupferbraunes, dann fahlbraunes dürres Laub bleibt an der Hecke, in den Flächen heller als in der Tiefe der Wand; das Laub in den Flächen lichtet sich über den Winter und die gekappten Zweigenden treten hervor." }),
    stage(plant, "bud-swell", hedge(look(1, 1, ["hornbeam-mass-pale", "hornbeam-mass-thin"]), look([0.75, 0.45], 1, "hornbeam-leaf-pale")), { twigs: look(1), "top-twigs": look(1), "dry-leaves": look([0.8, 0.5], 1, "hornbeam-leaf-pale"), litter: look([0.5, 0.75]) }, { en: "The brown leaves hang thinner, the wall greys and the twigwork shows; the slender buds swell.", de: "Das braune Laub hängt lichter, die Wand wird grauer und das Zweigwerk zeigt sich; die schlanken Knospen schwellen." }),
    stage(plant, "leaf-out", hedge(look(1, 1, ["hornbeam-mass-thin", "hornbeam-mass-flushing"]), look([0.45, 0.1, 0, 0], 1, "hornbeam-leaf-pale"), look([1, 1, 1, 0], 1, "hornbeam-leaf-pale")), { twigs: look(1), "top-twigs": look(1), "dry-leaves": look([0.5, 0.15, 0], 1, "hornbeam-leaf-pale"), "young-leaves": look([0.15, 0.7, 1], [0.62, 1]), litter: look([0.75, 1]) }, { en: "Pleated light-green leaves break all over the faces and push off the last brown ones; the wall behind them greens.", de: "Gefältelte hellgrüne Blätter brechen über die ganzen Flächen auf und schieben das letzte braune Laub ab; die Wand dahinter ergrünt." }),
    stage(plant, "full-leaf", hedge(look(1, 1, ["hornbeam-mass-flushing", "hornbeam-leaf-summer"]), look([0, 0, 0.6, 1, 1], 1, ["hornbeam-leaf-young", "hornbeam-leaf-summer"]), look([0, 1, 1, 1, 1], 1, ["hornbeam-leaf-young", "hornbeam-leaf-summer"])), { twigs: look([1, 1, 1, 0.3, 0]), "top-twigs": look(1), "young-leaves": look([1, 0.4, 0, 0, 0], 1, ["hornbeam-leaf-young", "hornbeam-leaf-summer"]), litter: look([1, 0]) }, { en: "The wall closes and darkens to a dense green that hides the twigwork.", de: "Die Wand schliesst sich und dunkelt zu einem dichten Grün, das das Zweigwerk verbirgt." }),
    stage(plant, "summer-flush", hedge(look(1, 1, ["hornbeam-leaf-summer", "hornbeam-leaf"]), look(1, 1, ["hornbeam-leaf-summer", "hornbeam-leaf"])), { "top-twigs": look(1), flush: look([0.15, 1, 1]) }, { en: "After the first cut a low flush of yellow-green and reddish shoots stands on the clipped top.", de: "Nach dem ersten Schnitt steht ein niedriger Johannistrieb aus gelbgrünen und rötlichen Trieben auf der Oberseite." }),
    stage(plant, "autumn-colour", hedge(look(1, 1, ["hornbeam-leaf", "hornbeam-leaf", "hornbeam-mass-lime", "hornbeam-mass-yellow", "hornbeam-mass-tan", "hornbeam-mass-copper"]), look(1, 1, ["hornbeam-leaf", "hornbeam-leaf-lime", "hornbeam-leaf-yellow", "hornbeam-leaf-yellow", "hornbeam-leaf-tan", "hornbeam-leaf-copper"])), { twigs: look([0, 1, 1, 1, 1]), "top-twigs": look(1), flush: look([1, 0.3, 0, 0, 0], 1), "dry-leaves": look([0, 0, 0.7, 1, 1], 1, ["hornbeam-leaf-yellow", "hornbeam-leaf-yellow", "hornbeam-leaf-yellow", "hornbeam-leaf-gold", "hornbeam-leaf-tan", "hornbeam-leaf-copper"]), litter: look([0, 0.3]) }, { en: "The second cut takes the flush; yellow leaves spread over the faces while the wall behind them browns, and all of it stays on the hedge.", de: "Der zweite Schnitt nimmt den Johannistrieb; gelbe Blätter breiten sich über die Flächen aus, während die Wand dahinter braun wird, und alles bleibt an der Hecke hängen." }),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow lies as a cap on the clipped top.", de: "Schnee liegt als Haube auf der geschnittenen Oberseite." } },
    drought: { tissues: { mass: { share: 1, size: 0.96, material: "hornbeam-leaf-dry" }, sprays: { share: 0.7, size: 1, material: "hornbeam-leaf-dry" }, "spray-shoots": { share: 1, size: 1, material: "hornbeam-leaf-dry" } }, parts: [], notes: { en: "Leaf margins brown and the faces thin.", de: "Die Blattränder bräunen und die Flächen lichten sich." } },
  },
  swatches: swatchTable({
    "hornbeam-bark": ["neutral-tint", "hull-deep", "shade", "black", "brown-black"],
    "hornbeam-leaf": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "hornbeam-wood": ["yellow-ochre-pale", "hull-lift", "cream", "tone-light", "cream"],
    "bark-mulch": ["sepia", "hull-deep", "shade", "tone-dark", "brown-black"],
    "hornbeam-twig": ["sepia", "hull", "ink", "black", "brown-black"],
    "hornbeam-leaf-young": ["sap-green-pale", "cyan", "grass", "tone-light", "mustard"],
    "hornbeam-leaf-summer": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "hornbeam-flush": ["sap-green-pale", "cyan", "sunflower", "white", "mustard"],
    "hornbeam-flush-red": ["alizarin-pale", "magenta", "cherry", "tone-dark", "burnt-orange"],
    "hornbeam-leaf-yellow": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard"],
    "hornbeam-leaf-lime": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "hornbeam-leaf-gold": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "hornbeam-leaf-tan": ["burnt-sienna-pale", "hull-lift", "sunflower", "tone-light", "burnt-orange-flat"],
    "hornbeam-mass-lime": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "hornbeam-mass-yellow": ["yellow-ochre", "cyan", "sunflower", "tone-dark", "mustard-flat"],
    "hornbeam-mass-tan": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "burnt-orange-flat"],
    "hornbeam-leaf-copper": ["burnt-sienna", "magenta", "shade", "tone-dark", "burnt-orange"],
    "hornbeam-leaf-pale": ["burnt-sienna-pale", "hull-lift", "cream", "tone-light", "burnt-orange-flat"],
    "hornbeam-mass-copper": ["burnt-sienna", "magenta", "shade", "tone-dark", "burnt-orange"],
    "hornbeam-mass-pale": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "burnt-orange-flat"],
    "hornbeam-mass-thin": ["sepia", "hull", "shade", "tone-dark", "brown-black"],
    "hornbeam-mass-flushing": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "hornbeam-leaf-dry": ["yellow-ochre", "visor", "shade", "tone-dark", "mustard-flat"],
    "hornbeam-litter": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "burnt-orange-flat"],
    "hornbeam-snow": ["shadow-blue", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
