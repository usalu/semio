/** 🌳️ The seasons of the pollarded London plane (Platanus × hispanica): `node london-plane-pollarded.ts [out.json]` writes `🗂️catalog/🌳️vegetation/london-plane-pollarded/🍂️season/🔣️.json`.
 *
 * A pollard has no crown of its own: six knuckles carry a broom of straight olive-brown rods, the leaders in their second summer with a few ascending side shoots. Buds are hidden in the leaf stalk base until the leaf falls; the seed balls hang in twos only from wood of the second summer; the big leathery leaves come late, turn dull yellow to tan and fall slowly one by one.
 *
 * @see ./kit/🟦️.ts — the kit
 * @see ./m05/lib.ts — whips, stalked organs, swatches
 * @see ../report-m05.md — sources */
import type { Season } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { buds, blossom, census, ends, writeSeason, GOLDEN, leaves, litter, look, mul, nodes, outline, part, rad, readPlant, rnd, SCALES, snow, stage, sub, take, tint, tips, twigSolids, unit, add, UP, type Mass, type Scale, type Twig } from "./kit/🟦️.ts";
import { scatter, tufts } from "./f04/lib.ts";
import { caps, held, farEnd, reach, shootAxis, stalked, swatches, tilted, whip } from "./m05/lib.ts";

const plant = readPlant("london-plane-pollarded", { wood: ["plane-bark", "plane-bark-scarred"] });
const KNUCKLES = ["e", "ne", "nw", "w", "s", "c"] as const;
const shootIds = (s: Scale): string[] => { const v = plant.asset.volumes[`${s}`]; return (v.status === "authored" ? v.body : []).filter((x) => x.material === "plane-twig").map((x) => x.id); };
const own = Object.fromEntries(SCALES.map((s) => [s, shootIds(s).map((id) => shootAxis(plant, s, id, 14)).map((t) => ({ ...t, radii: t.radii.map((r) => r * 0.35) }))])) as unknown as Record<Scale, Twig[]>;
const massesOf = (s: Scale, k: string): Mass[] => plant.levels[s].masses.filter((m) => m.bone === `s-${k}a` || m.bone === `s-${k}b`);

const RODS: Record<Scale, { extra: number; r0: number; r1: number; toMasses: boolean }> = { 50: { extra: 12, r0: 0.015, r1: 0.0055, toMasses: false }, 100: { extra: 9, r0: 0.016, r1: 0.0075, toMasses: false }, 200: { extra: 5, r0: 0.032, r1: 0.015, toMasses: true }, 500: { extra: 2, r0: 0.07, r1: 0.0375, toMasses: true } };
function broom(s: Scale): Twig[] {
  const spec = RODS[s];
  const rods: Twig[] = [];
  for (const k of KNUCKLES) {
    const bone = `s-${k}a`;
    const frame = plant.frames[bone]!;
    const masses = massesOf(s, k);
    if (spec.toMasses) for (const m of masses.filter((m) => m.bone === bone && !m.id.endsWith("heart"))) rods.push(reach(`rod/${k}/${m.id}`, bone, add(frame.o, mul(frame.u, -0.05)), farEnd(m, frame.o, 0.86), unit(add(frame.u, mul(unit(sub(m.centre, frame.o)), 0.6))), spec.r0, spec.r1));
    for (let i = 0; i < spec.extra; i++) {
      const key = `rod/${k}/${i}`;
      const dir = tilted(unit(add(frame.u, mul(UP, 0.35))), rad(7 + 34 * Math.sqrt((i + 0.5) / spec.extra)), i * GOLDEN + rnd(`${key}/az`) * 0.9);
      rods.push(whip(key, bone, add(frame.o, add(mul(frame.u, -0.04), mul(dir, 0.03))), dir, { lengthM: 1.9 + 1.3 * rnd(`${key}/len`), r0: spec.r0 * (0.8 + 0.4 * rnd(`${key}/r`)), r1: spec.r1, bend: 0.28, wobble: 0.08, inside: masses, minM: 1.3 }));
    }
  }
  return rods;
}
const rods = Object.fromEntries(SCALES.map((s) => [s, broom(s)])) as unknown as Record<Scale, Twig[]>;
const second = (s: Scale): Twig[] => own[s].filter((t) => /\/s-\w+b$/u.test(t.key));
const laterals = {
  50: ends(plant, 50, [...own[50].filter((t) => !/\/s-\w+a$/u.test(t.key))], { seed: "plane", phyllotaxis: "alternate", nodes: 3, everyM: 0.5, angleDeg: 27, lengthM: 0.6, radiusM: 0.006, lift: 0.3, keep: 0.36 }),
  100: ends(plant, 100, [...own[100].filter((t) => !/\/s-\w+a$/u.test(t.key))], { seed: "plane", phyllotaxis: "alternate", nodes: 2, everyM: 0.7, angleDeg: 27, lengthM: 0.8, radiusM: 0.0075, lift: 0.3, keep: 0.4 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
const all = Object.fromEntries(SCALES.map((s) => [s, [...own[s], ...rods[s], ...laterals[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "plane-twig", tone: 0.4, prefix: "rod" };
const scale1 = { material: "plane-bud", tone: 0.3 };
const young = { material: "plane-leaf-young", tone: 0.7 };
const ball = { material: "plane-ball", tone: 0.45 };
const fallen = { material: "plane-litter", tone: 0.55 };
const white = { material: "plane-snow", tone: 0.96 };

const blade = outline({ kind: "palmate", lengthM: 0.2, widthM: 0.22, lobes: 5, depth: 0.42 });
const bladeCoarse = outline({ kind: "palmate", lengthM: 0.3, widthM: 0.32, lobes: 5, depth: 0.36 });
const leafSites = (s: Scale, everyM: number) => held(plant, s, [...nodes(plant, all[s], { everyM, phyllotaxis: "alternate", angleDeg: 52, from: 0.42, to: 0.96 }), ...tips(plant, all[s])]);
const budSites = (s: Scale) => held(plant, s, [...nodes(plant, all[s], { everyM: 0.21, phyllotaxis: "alternate", angleDeg: 38, from: 0.25, to: 0.97 }), ...tips(plant, all[s])], 0.62);
const ballSites = (s: Scale, count: number) => take(held(plant, s, nodes(plant, [...second(s), ...laterals[s]], { everyM: 0.42, phyllotaxis: "alternate", angleDeg: 75, from: 0.3, to: 0.95 })), count, "chance", { seed: "balls" });
const bark = (s: Scale) => plant.levels[s].wood.filter((w) => !w.id.startsWith("root") && !w.id.startsWith("buttress") && w.id !== "trunk");
const knuckleSpots = KNUCKLES.map((k) => ({ p: plant.frames[`s-${k}a`]!.o, r: 0.24, bone: `k-${k}` }));

const parts = [
  part("rods", { en: "Pollard rods: straight whips from the knuckles and the side shoots of the second summer", de: "Kopfbaumruten: gerade Schosse aus den Köpfen und die Seitentriebe des zweiten Sommers" }, "base", 38, {
    50: twigSolids(plant, [...rods[50], ...laterals[50]], wood),
    100: twigSolids(plant, [...rods[100], ...laterals[100]], wood),
    200: twigSolids(plant, rods[200], wood),
    500: twigSolids(plant, rods[500], wood),
  }, { en: "1:50: twelve more rods a knuckle of 2 to 3 m, 26 mm at the foot and 9 mm at the tip, beside the twelve the plant draws, and the ascending side shoots of the two-year rods; 1:100: nine a knuckle, tips 15 mm; 1:200: a rod of 6 to 3 cm into every leaf mass and five more a knuckle, since the plant draws only the leaders there; 1:500: four to seven rods a knuckle of 14 to 7.5 cm that close the outline of the bare broom.", de: "1:50: zwölf weitere Ruten je Kopf von 2 bis 3 m, 26 mm am Fuss und 9 mm an der Spitze, neben den zwölf, die die Pflanze zeichnet, dazu die aufsteigenden Seitentriebe der zweijährigen Ruten; 1:100: neun je Kopf, Spitzen 15 mm; 1:200: eine Rute von 6 bis 3 cm in jede Laubmasse und fünf weitere je Kopf, weil die Pflanze dort nur die Leittriebe zeichnet; 1:500: vier bis sieben Ruten je Kopf von 14 bis 7,5 cm, die den Umriss des kahlen Besens schliessen." }, "shoot-bark"),
  part("buds", { en: "Conical buds, freed when the leaf stalk falls", de: "Kegelförmige Knospen, frei, sobald der Blattstiel fällt" }, "base", 0.3, {
    50: buds(plant, 50, take(budSites(50), 170, "chance", { seed: "bud" }), { ...scale1, prefix: "bud", lengthM: 0.016, widthM: 0.0103, pressed: 0.35 }),
  }, { en: "1:50: the conical, single-scaled buds of 8 to 10 mm, alternate along the rods and at their tips, drawn 16 by 10 mm; 1:100 and coarser: below the printable feature.", de: "1:50: die kegelförmigen, einschuppigen Knospen von 8 bis 10 mm, wechselständig an den Ruten und an ihren Spitzen, gezeichnet 16 auf 10 mm; 1:100 und gröber: unter der druckbaren Grösse." }, "shoot-bark"),
  part("leaf-tufts", { en: "Palmate leaves along the rods", de: "Gelappte Blätter entlang der Ruten" }, "base", 26, {
    50: leaves(plant, 50, take(leafSites(50, 0.2), 330, "chance", { seed: "leaf" }), { ...young, prefix: "tuft", blade, count: 3, stepDeg: 137.5, spreadDeg: 58, droop: 0.22 }),
    100: leaves(plant, 100, take(leafSites(100, 0.4), 150, "chance", { seed: "leaf" }), { ...young, prefix: "tuft", blade: bladeCoarse, count: 2, stepDeg: 150, spreadDeg: 58, droop: 0.22 }),
    200: tufts(plant, 200, take(leafSites(200, 0.6), 90, "chance", { seed: "leaf" }), { ...young, prefix: "tuft", lengthM: 0.44, widthM: 0.36 }),
    500: tufts(plant, 500, tips(plant, rods[500]), { ...young, prefix: "tuft", lengthM: 0.5, widthM: 0.42 }),
  }, { en: "1:50: three five-lobed leaves of 20 cm at 330 nodes of the outer rods, as sheets with the true outline; 1:100: 150 pairs, the blades drawn 30 cm; 1:200: the leaves of a node as one body of 44 cm at 90 nodes; 1:500: one body of 50 cm at every rod end, so that leafing out shows at these scales too.", de: "1:50: drei fünflappige Blätter von 20 cm an 330 Knoten der äusseren Ruten, als Blätter mit wahrem Umriss; 1:100: 150 Paare, die Spreiten 30 cm gezeichnet; 1:200: das Laub eines Knotens als ein Körper von 44 cm an 90 Knoten; 1:500: ein Körper von 50 cm an jedem Rutenende, damit der Austrieb auch in diesen Maßstäben sichtbar ist." }, "leaf-sun"),
  part("seed-balls", { en: "Bristly seed balls in twos on long stalks", de: "Borstige Fruchtkugeln zu zweit an langen Stielen" }, "base", 0.5, {
    50: stalked(plant, 50, ballSites(50, 12), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 0.52, radii: [0.014, 0.014, 0.014] }, { dress: { ...ball, prefix: "end" }, at: 1, radii: [0.016, 0.016, 0.016] }], stalkM: 0.13, hang: 0.9, stalkRadiusM: 0.0015 }),
    100: stalked(plant, 100, ballSites(100, 10), { stalk: { ...ball, prefix: "stalk" }, heads: [{ dress: { ...ball, prefix: "ball" }, at: 1, radii: [0.018, 0.018, 0.018] }], stalkM: 0.12, hang: 0.9 }),
  }, { en: "1:50: twelve stalks of 13 cm on the two-year leaders and their side shoots only, each with two balls of 3 cm; a rod of one summer never fruits; 1:100: ten stalks with one ball drawn 3.6 cm; 1:200 and 1:500: balls of 3 cm lie at or below the printable feature.", de: "1:50: zwölf Stiele von 13 cm nur an den zweijährigen Leittrieben und ihren Seitentrieben, jeder mit zwei Kugeln von 3 cm; eine einjährige Rute fruchtet nie; 1:100: zehn Stiele mit einer Kugel, 3,6 cm gezeichnet; 1:200 und 1:500: Kugeln von 3 cm liegen an oder unter der druckbaren Grösse." }, "shoot-bark"),
  part("litter", { en: "Fallen leaves under the tree", de: "Falllaub unter dem Baum" }, "centre", 14, {
    50: scatter(plant, 50, { ...fallen, prefix: "litter", radiusM: 4.3, handfuls: 170, leafM: 0.19, widthM: 0.17 }),
    100: scatter(plant, 100, { ...fallen, prefix: "litter", radiusM: 4.3, handfuls: 90, leafM: 0.24, widthM: 0.2 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 2.7, rings: 7, leafM: 0, carpet: true, thicknessM: 0.012 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 2.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 170 loose handfuls of two to five leathery leaves of 19 by 17 cm lying flat; 1:100: 90 handfuls, leaves drawn 24 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 170 lose Handvoll zu je zwei bis fünf Stück ledriger Blätter von 19 auf 17 cm, flach liegend; 1:100: 90 Handvoll, die Blätter 24 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the head, the knuckles and the limbs", de: "Schnee auf Kopf, Knäufen und Ästen" }, "centre", 60, {
    50: [...snow(plant, 50, { ...white, prefix: "snow", on: bark(50), depthM: 0.06, minRadiusM: 0.06, maxSlopeDeg: 58 }), ...caps(plant, knuckleSpots, { ...white, prefix: "cap" }, 0.07)],
    100: [...snow(plant, 100, { ...white, prefix: "snow", on: bark(100), depthM: 0.07, minRadiusM: 0.07, maxSlopeDeg: 58 }), ...caps(plant, knuckleSpots, { ...white, prefix: "cap" }, 0.08)],
    200: [...snow(plant, 200, { ...white, prefix: "snow", on: bark(200), depthM: 0.08, minRadiusM: 0.1, maxSlopeDeg: 58 }), ...caps(plant, knuckleSpots, { ...white, prefix: "cap" }, 0.09)],
    500: caps(plant, knuckleSpots, { ...white, prefix: "cap" }, 0.12),
  }, { en: "1:50 and 1:100: a ridge of 6 to 7 cm on the limbs, burrs and stubs and a cap on each knuckle; the steep thin rods hold no snow; 1:200: ridges on the limbs and the caps; 1:500: the six caps.", de: "1:50 und 1:100: ein Grat von 6 bis 7 cm auf Ästen, Maserknollen und Stummeln und eine Kappe auf jedem Knauf; die steilen dünnen Ruten halten keinen Schnee; 1:200: Grate auf den Ästen und die Kappen; 1:500: die sechs Kappen." }),
];

const early = ["leaf-c-", "leaf-e-", "leaf-nw-", "crown-c-", "crown-e-", "crown-nw-", "crown-heart"];
const late = ["leaf-ne-", "leaf-w-", "leaf-s-", "crown-ne-", "crown-w-", "crown-s-"];
/** ✏️ The drawn sun-leaf shapes of the brooms in the directions `sides`, by whole id: the shapes carry other ids than the solids, so without this neither sun tissue would dress them. */
const drawn = (sides: readonly string[]): string[] => sides.flatMap((d) => [`fol-${d}-sun$`, `fol-${d}-top-sun$`, `s-${d}a-body$`, `s-${d}b-body$`]);
type Three = Parameters<typeof look>;
const leafy = (a: Three, b: Three, c: Three) => ({ "leaves-early": look(...a), "leaves-late": look(...b), "leaves-shade": look(...c) });
const season: Season = {
  asset: "london-plane-pollarded",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Rods, buds, leaves, seed balls, litter and snow handcrafted with the season kit on the knuckles and shoots of the asset, after descriptions of pollarded Platanus × hispanica in winter and through the year (sources in the ticket report).", de: "Ruten, Knospen, Blätter, Fruchtkugeln, Falllaub und Schnee mit dem Jahreszeiten-Baukasten an den Köpfen und Trieben des Assets von Hand gebaut, nach Beschreibungen geköpfter Platanus × hispanica im Winter und durchs Jahr (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstille" }, "summer-breeze": { en: "Breeze", de: "Brise" }, gale: { en: "Gale with rain", de: "Sturm mit Regen" } },
  summary: { en: "A street plane tree held as a pollard: a clear grey-cream mottled bole of 3.8 m ends in a knuckled head from which the straight rods of two years rise as a dense upright broom.", de: "Eine als Kopfbaum gehaltene Strassenplatane: Ein grau-cremefarben gescheckter Schaft von 3,8 m endet in einem knorrigen Kopf, aus dem die geraden Ruten zweier Jahre als dichter, aufrechter Besen steigen." },
  materials: [
    tint("plane-bud", { en: "Red-brown bud scale", de: "Rotbraune Knospenschuppe" }, "#7b4f38"),
    tint("plane-bud-green", { en: "Swelling bud, green under red-brown", de: "Schwellende Knospe, grün unter Rotbraun" }, "#8c8a4e"),
    tint("plane-leaf-young", { en: "Unfolding leaves under tawny felt", de: "Austreibende Blätter unter fahlbraunem Filz" }, "#b9ad74"),
    tint("plane-leaf-fresh", { en: "Pale yellow-green young leaves", de: "Blass gelbgrüne junge Blätter" }, "#9cb35c"),
    tint("plane-leaf-late", { en: "Dull late-summer leaves", de: "Stumpfes Spätsommerlaub" }, "#6c8040"),
    tint("plane-leaf-yellow", { en: "Dull yellow autumn leaves", de: "Stumpf gelbes Herbstlaub" }, "#b9a548"),
    tint("plane-leaf-olive", { en: "Yellowing olive leaves", de: "Vergilbendes olivgrünes Laub" }, "#96994a"),
    tint("plane-leaf-ochre", { en: "Leaves between dull yellow and tan, ochre", de: "Laub zwischen stumpfem Gelb und Lohbraun, ocker" }, "#b48f42"),
    tint("plane-leaf-tan", { en: "Tan-brown curled leaves", de: "Lohbraune, eingerollte Blätter" }, "#9c7745"),
    tint("plane-leaf-dry", { en: "Scorched leaves in drought", de: "Bei Trockenheit versengtes Laub" }, "#a39355"),
    tint("plane-ball-green", { en: "Green seed balls", de: "Grüne Fruchtkugeln" }, "#8a9a58"),
    tint("plane-ball", { en: "Brown bristly seed balls", de: "Braune, borstige Fruchtkugeln" }, "#8a6c48"),
    tint("plane-litter", { en: "Leathery brown fallen leaves", de: "Ledrig braunes Falllaub" }, "#8f6b40"),
    tint("plane-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "plane-bark": "#b3ad93", "plane-bark-scarred": "#9a927a", "plane-twig": "#746c47", "plane-leaf-sun": "#5d8438", "plane-leaf-shade": "#466a30", "plane-wood": "#d2bd98" },
  tissues: [
    { id: "leaves-early", title: { en: "Leaf masses that turn first", de: "Laubmassen, die zuerst färben" }, materials: ["plane-leaf-sun"], ids: early, strokes: drawn(["c", "e", "nw"]), pivot: "centre" },
    { id: "leaves-late", title: { en: "Leaf masses that turn later", de: "Laubmassen, die später färben" }, materials: ["plane-leaf-sun"], ids: late, strokes: drawn(["ne", "w", "s"]), pivot: "centre" },
    { id: "leaves-shade", title: { en: "Shade leaves at the heart of each broom", de: "Schattenlaub im Herzen jedes Besens" }, materials: ["plane-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "dormant", leafy([0], [0], [0]), { rods: look(1), buds: look(1), "leaf-tufts": look([0.14, 0], 1, "plane-leaf-tan"), "seed-balls": look([0.85, 0.5], 1, "plane-ball"), litter: look([1, 0.1], 1, "plane-litter") }, { en: "Bare broom of straight olive-brown rods on the knuckles; a last few tan leaves and the brown seed balls on the two-year wood.", de: "Kahler Besen gerader, olivbrauner Ruten auf den Köpfen; ein letzter Rest lohbrauner Blätter und die braunen Fruchtkugeln am zweijährigen Holz." }),
    stage(plant, "bud-swell", leafy([0], [0], [0]), { rods: look(1), buds: look(1, [1, 1.5], ["plane-bud", "plane-bud-green"]), "seed-balls": look([0.5, 0.25], 1, "plane-ball"), litter: look([0.1, 0], 1, "plane-litter") }, { en: "The conical buds swell and show green; the seed balls break up.", de: "Die kegelförmigen Knospen schwellen und zeigen Grün; die Fruchtkugeln zerfallen." }),
    stage(plant, "leaf-out", leafy([[0, 0, 0, 0.6, 1], [0.5, 0.5, 0.5, 0.72, 0.88], ["plane-leaf-young", "plane-leaf-fresh"]], [[0, 0, 0, 0.4, 1], [0.5, 0.5, 0.5, 0.7, 0.85], ["plane-leaf-young", "plane-leaf-fresh"]], [[0, 0, 0, 0.5, 1], [0.5, 0.5, 0.5, 0.7, 0.85], ["plane-leaf-young", "plane-leaf-fresh"]]), { rods: look(1), buds: look([1, 0], 1.5, "plane-bud-green"), "leaf-tufts": look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.2, 0.42, 0.62, 0.74, 0.8], ["plane-leaf-young", "plane-leaf-fresh"]), "seed-balls": look([0.25, 0], 1, "plane-ball") }, { en: "Late: small felted leaves unfold along the rods, tawny at first, then pale yellow-green.", de: "Spät: Kleine, filzige Blätter entfalten sich entlang der Ruten, erst fahlbraun, dann blass gelbgrün." }),
    stage(plant, "full-leaf", leafy([1, [0.88, 1], ["plane-leaf-fresh", "plane-leaf-sun"]], [1, [0.85, 1], ["plane-leaf-fresh", "plane-leaf-sun"]], [1, [0.85, 1], ["plane-leaf-fresh", "plane-leaf-shade"]]), { rods: look(1), "leaf-tufts": look([1, 0.5], [0.8, 1], ["plane-leaf-fresh", "plane-leaf-sun"]), "seed-balls": look([0, 0.85], [0.3, 1], "plane-ball-green") }, { en: "The drawn summer crown: a dense upright broom of large mid-green leaves; green seed balls on the two-year wood.", de: "Die gezeichnete Sommerkrone: ein dichter, aufrechter Besen grosser, mittelgrüner Blätter; grüne Fruchtkugeln am zweijährigen Holz." }),
    stage(plant, "autumn-colour", leafy([[1, 0.9], 1, ["plane-leaf-sun", "plane-leaf-olive", "plane-leaf-yellow", "plane-leaf-yellow"]], [1, 1, ["plane-leaf-sun", "plane-leaf-sun", "plane-leaf-late", "plane-leaf-olive"]], [[1, 0.9], 1, ["plane-leaf-shade", "plane-leaf-late", "plane-leaf-yellow", "plane-leaf-ochre", "plane-leaf-tan"]]), { rods: look(1), "leaf-tufts": look([0.5, 0.45], 1, ["plane-leaf-sun", "plane-leaf-olive", "plane-leaf-yellow"]), "seed-balls": look(0.85, 1, ["plane-ball-green", "plane-ball"]), litter: look([0, 0.3], 1, "plane-litter") }, { en: "Dull colour, broom by broom: some yellow, some still olive, the hearts already tan.", de: "Stumpfe Farbe, Besen für Besen: einige gelb, einige noch oliv, die Herzen schon lohbraun." }),
    stage(plant, "leaf-fall", leafy([[0.9, 0], [1, 0.7], ["plane-leaf-yellow", "plane-leaf-ochre", "plane-leaf-tan"]], [[1, 0], [1, 0.7], ["plane-leaf-olive", "plane-leaf-yellow", "plane-leaf-ochre", "plane-leaf-tan"]], [[0.9, 0], [1, 0.7], "plane-leaf-tan"]), { rods: look(1), buds: look([0, 1]), "leaf-tufts": look([0.45, 0.4, 0.25, 0.14], 1, ["plane-leaf-yellow", "plane-leaf-ochre", "plane-leaf-tan"]), "seed-balls": look(0.85, 1, "plane-ball"), litter: look([0.3, 1], 1, "plane-litter") }, { en: "The leathery leaves fall slowly, one by one, and lie brown under the tree; the buds come free.", de: "Die ledrigen Blätter fallen langsam, eines nach dem anderen, und liegen braun unter dem Baum; die Knospen werden frei." }),
  ],
  weather: {
    snow: { tissues: { "leaves-early": { share: 1, size: 1, material: "plane-snow" }, "leaves-late": { share: 1, size: 1, material: "plane-snow" }, "leaves-shade": { share: 1, size: 1 } }, parts: ["snow"], notes: { en: "Snow caps the knuckles and lies on the limbs; the steep rods stay bare, leaves whiten.", de: "Schnee bedeckt die Knäufe und liegt auf den Ästen; die steilen Ruten bleiben frei, Laub wird weiss." } },
    drought: { tissues: { "leaves-early": { share: 0.8, size: 0.94, material: "plane-leaf-dry" }, "leaves-late": { share: 0.85, size: 0.94, material: "plane-leaf-dry" }, "leaves-shade": { share: 0.6, size: 0.94, material: "plane-leaf-dry" } }, parts: [], notes: { en: "In drought the plane scorches at the leaf margins and sheds inner leaves early.", de: "Bei Trockenheit versengt die Platane an den Blatträndern und wirft innere Blätter früh ab." } },
  },
  swatches: swatches({ "plane-bark": "grey", "plane-bark-scarred": "grey", "plane-twig": "brown", "plane-leaf-sun": "green", "plane-leaf-shade": "deep", "plane-wood": "cream", "plane-bud": "brown", "plane-bud-green": "fresh", "plane-leaf-young": "straw", "plane-leaf-fresh": "fresh", "plane-leaf-late": "green", "plane-leaf-yellow": "yellow", "plane-leaf-olive": "fresh", "plane-leaf-ochre": "orange", "plane-leaf-tan": "brown", "plane-leaf-dry": "straw", "plane-ball-green": "fresh", "plane-ball": "brown", "plane-litter": "brown", "plane-snow": "snow" }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
