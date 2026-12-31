/** 🥬️ The seasons of the hosta clump (Hosta sieboldiana): `node hosta-clump.ts [out.json]` writes `🗂️catalog/🌳️vegetation/hosta-clump/🍂️season/🔣️.json`.
 *
 * A herbaceous year: nothing but four brown resting buds under papery leaf remains, rolled purplish shoots, cupped leaves standing steeply, the authored shingled mound, scapes with one-sided racemes of nodding pale bells, oblong capsules, then butter yellow and collapse.
 *
 * @see ./lib.ts — organs as single meshes
 * @see ../kit/🟦️.ts — the kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, axisSolid, census, cross, look, mul, part, readPlant, rnd, SCALES, stage, sway, tint, unit, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { turned } from "../q1/base.ts";
import { meshes } from "../r8/asset.ts";
import { ribbed, turned as turnedWavy, type Ribbed } from "../r8/leaf.ts";
import { cone, disjoint, egg, heading, idsOf, lean, provenance, swatches } from "./lib.ts";
import { keepSwatches } from "../r8/asset.ts";

const plant = readPlant("hosta-clump", { wood: ["hosta-petiole"], foliage: ["hosta-blade"] });
const UP: Vec = [0, 1, 0];
const SHOOTS = [1, 2, 3, 4].map((n) => ({ bone: `shoot-${n}`, at: plant.frames[`shoot-${n}`]!.o }));
const out = (shoot: (typeof SHOOTS)[number]): number => (Math.atan2(shoot.at[2], shoot.at[0]) * 180) / Math.PI;
/** 🍃️ Ribbed leaves as organs: a stalk and four strips a leaf, alternately a shade lighter, so that the ribs read; the foot of every stalk stands in the soil of its shoot. */
function ribs(prefix: string, stalkMaterial: string, materials: readonly [string, string], stalkR: number, leaves: readonly { readonly shoot: (typeof SHOOTS)[number]; readonly foot: Vec; readonly spec: Ribbed }[]): VolumeSolid[] {
  return leaves.flatMap(({ shoot, foot, spec }, i) => {
    const tags = [`organ-${prefix}-${i + 1}`];
    const { stalk, strips } = ribbed(foot, spec, 0.008);
    const { slender: _slender, ...stem } = axisSolid(plant, shoot.bone, stalk, [stalkR * 1.3, stalkR, stalkR * 0.9, stalkR * 0.8], { material: stalkMaterial, tone: 0.55, prefix: `${prefix}stalk` }, i + 1) as VolumeSolid & { slender?: boolean };
    return [{ ...stem, tags } as VolumeSolid, ...strips.map((mesh, k) => ({ ...meshes(plant, { material: materials[k % 2]!, tone: k % 2 === 0 ? 0.52 : 0.62, prefix }, [{ bone: shoot.bone, mesh }])[0], id: `${prefix}${"abcd"[k]}-${String(i + 1).padStart(3, "0")}`, tags }) as VolumeSolid)];
  });
}
const nearest = (turn: number): (typeof SHOOTS)[number] => SHOOTS.reduce((best, candidate) => (Math.cos(((out(candidate) - turn) * Math.PI) / 180) > Math.cos(((out(best) - turn) * Math.PI) / 180) ? candidate : best));

/** 🌱️ The young leaves of the unfurling stage: four a shoot, the middle ones still half rolled and upright, the outer ones opening and leaning out. */
const youngLeaves = (stalkR = 0.007) => ribs("young", "hosta-petiole", ["hosta-young-inner", "hosta-young"], stalkR, SHOOTS.flatMap((shoot, s) => Array.from({ length: 4 }, (_, i) => {
  const key = `young/${s}/${i}`;
  const open = i / 3;
  const turnDeg = out(shoot) + [0, 96, -88, 20][i]! + 16 * sway(`${key}/turn`);
  return { shoot, foot: add([shoot.at[0], 0.006, shoot.at[2]], mul(heading(turnDeg), 0.012)), spec: { turnDeg, wedge: 0.42, stalkM: 0.15 - 0.075 * open + 0.05 * rnd(`${key}/stalk`), riseDeg: 85 - 38 * open, lengthM: 0.17 + 0.03 * rnd(`${key}/len`), liftDeg: 83 - 36 * open, arcDeg: 6 + 62 * open, cupDeg: 70 - 42 * open, broad: 0.92 + 0.12 * open, skew: 0.06 * sway(`${key}/skew`) } };
})));

/** 🍂️ The collapsed leaves: ten about the crown, their stalks lying on the soil, the shrivelled blades arched over it with the rim curled under, so that their ribs show. */
const remains = (stalkR = 0.006) => ribs("remains", "hosta-straw", ["hosta-straw", "hosta-straw-shade"], stalkR, Array.from({ length: 10 }, (_, i) => {
  const key = `remains/${i}`;
  const turnDeg = i * 36 + 12 * sway(`${key}/turn`);
  const shoot = nearest(turnDeg);
  return { shoot, foot: add([shoot.at[0], 0.014, shoot.at[2]], mul(heading(turnDeg), 0.02)), spec: { turnDeg, stalkM: 0.09 + 0.09 * rnd(`${key}/stalk`), riseDeg: 9 + 5 * rnd(`${key}/rise`), lengthM: 0.21 + 0.06 * rnd(`${key}/len`), liftDeg: 34 + 8 * rnd(`${key}/lift`), arcDeg: 84 + 10 * rnd(`${key}/arc`), cupDeg: -20 - 8 * rnd(`${key}/cup`), broad: 0.6 + 0.2 * rnd(`${key}/broad`), skew: 0.16 * sway(`${key}/skew`) } };
}).filter(({ spec }) => spec.lengthM > 0));

/** 🪻️ The four scapes: one a shoot, bowing out a little, 0.80 to 0.92 m. */
const scapeLines = SHOOTS.map((shoot, s) => {
  const foot: Vec = [shoot.at[0], 0.004, shoot.at[2]];
  const away = heading(out(shoot) + 25 * sway(`scape/${s}/turn`));
  return { shoot, foot, away, dir: lean(away, 3 + 5 * rnd(`scape/${s}/lean`)), bow: 0.05 + 0.09 * rnd(`scape/${s}/bow`), height: 0.8 + 0.12 * rnd(`scape/${s}/h`) };
});
/** 📍️ The point at the share `t` of a scape, which bows outwards towards its end. */
const along = (line: (typeof scapeLines)[number], t: number): Vec => add(add(line.foot, mul(line.dir, line.height * t)), mul(line.away, line.bow * line.height * t * t));
const SHARES = [0, 0.34, 0.67, 1];
const PIECES = [["scape", 0, 0.42], ["scapemid", 0.3, 1], ["scapetop", 0.6, 1]] as const;

/** 🎋️ A scape as three pieces of one organ (foot in the mound, the length above collapsed leaves, the top above the full mound): a piece hidden by the leaves leaves the drawing alone and a longer one runs through behind it, so the scape never breaks, the pieces grow together about the foot. As thick as the printable feature of the scale. */
function scapes(scale: Scale) {
  const r = Math.max(0.005, scale / 10000);
  return scapeLines.flatMap((line, s) => (scale === 200 ? ([["scape", 0, 0.36], ["scapetop", 0.36, 1]] as const) : PIECES).map(([prefix, from, to]) => {
    const { slender: _slender, ...solid } = axisSolid(plant, line.shoot.bone, SHARES.map((t) => along(line, from + t * (to - from))), SHARES.map(() => r), { material: "hosta-scape", tone: 0.5, prefix, role: "detail" }, s + 1) as VolumeSolid & { slender?: boolean };
    return solid as VolumeSolid;
  }));
}

/** 🔔️ The organs of the one-sided racemes on the upper third of every scape, as [bone, where it leaves the scape, the way it points]. */
const stations = (count: number, droop: number) => scapeLines.flatMap((line, s) => Array.from({ length: count }, (_, i) => {
  const t = 0.74 + (0.25 * i) / (count - 1);
  const away = unit(add(heading((Math.atan2(line.away[2], line.away[0]) * 180) / Math.PI + 24 * sway(`raceme/${s}/${i}`)), mul(UP, -droop * (1 - 0.5 * (i / (count - 1))))));
  return { bone: line.shoot.bone, from: along(line, t), away, key: s * count + i + 1 };
}));

function flowers(scale: Scale): VolumeSolid[] {
  const dress = { material: "hosta-flower", tone: 0.9, prefix: "flower" };
  if (scale === 200) return [...scapeLines.map((line, s) => egg(plant, line.shoot.bone, add(along(line, 0.87), mul(line.away, 0.04)), line.dir, UP, [0.11, 0.03, 0.03], dress, s + 1))];
  return [...stations(11, 0.55).map(({ bone, from, away, key }) => cone(plant, bone, from, add(from, mul(away, 0.046)), 0.006, 0.013, dress, key))];
}

function capsules(scale: Scale): VolumeSolid[] {
  const dress = { material: "hosta-capsule", tone: 0.5, prefix: "capsule" };
  if (scale === 100) return [...scapeLines.map((line, s) => egg(plant, line.shoot.bone, add(along(line, 0.87), mul(line.away, 0.012)), line.dir, UP, [0.1, 0.012, 0.012], dress, s + 1))];
  return [...stations(7, 0.35).map(({ bone, from, away, key }) => cone(plant, bone, from, add(from, mul(away, 0.03)), 0.0055, 0.0065, dress, key))];
}

/** 🌱️ The rolled shoots, three about every resting bud, of unequal height, each a tight cigar drawn out to a point; two short sheath scales clasp the foot of every one. */
const SPEARS = SHOOTS.flatMap((shoot, s) => [0, 1, 2].map((i) => {
  const key = `shoot/${s}/${i}`;
  const turn = out(shoot) + (i - 1) * 100 + 20 * sway(`${key}/turn`);
  const foot = add([shoot.at[0], 0.002, shoot.at[2]] as Vec, mul(heading(turn), i === 1 ? 0.012 : 0.05));
  return { shoot, turn, foot, up: lean(heading(turn), i === 1 ? 3 : 9 + 5 * rnd(`${key}/lean`)), length: (i === 1 ? 0.2 : 0.12) - 0.045 * rnd(`${key}/len`), n: s * 3 + i + 1 };
}));
const rolls = (): VolumeSolid[] => SPEARS.map(({ shoot, foot, up, length, n }) => ({ ...meshes(plant, { material: "hosta-shoot-green", tone: 0.5, prefix: "roll" }, [{ bone: shoot.bone, mesh: turnedWavy(foot, up, length, 0.036, 3, [[0, 0.34, 0.3, 0], [0.22, 0.46, 0.38, 0], [0.5, 0.5, 0.4, 0], [0.78, 0.3, 0.24, 0], [1, 0.05, 0.04, 0]]) }])[0], id: `roll-${String(n).padStart(3, "0")}` }) as VolumeSolid);
const sheaths = (): VolumeSolid[] => SPEARS.flatMap(({ shoot, foot, turn, length, n }) => [70, -110].map((side, k) => {
  const away = heading(turn + side);
  return { ...meshes(plant, { material: "hosta-shoot", tone: 0.36, prefix: "sheath" }, [{ bone: shoot.bone, mesh: turnedWavy(add(foot, mul(away, 0.009)), lean(away, 11), length * (k === 0 ? 0.46 : 0.34), 0.034, 2, [[0, 0.44, 0.36, 0], [0.3, 0.5, 0.34, 0], [0.7, 0.3, 0.2, 0], [1, 0.05, 0.05, 0]]) }])[0], id: `sheath-${String(2 * n - 1 + k).padStart(3, "0")}` } as VolumeSolid;
}));
/** 🟤️ The resting buds: two pointed brown noses on the crown of every shoot. */
const noses = (): VolumeSolid[] => SHOOTS.flatMap((shoot, s) => [0, 1].map((k) => {
  const away = heading(out(shoot) + 150 * k);
  return { ...meshes(plant, { material: "hosta-bud", tone: 0.32, prefix: "nose" }, [{ bone: shoot.bone, mesh: turnedWavy(add([shoot.at[0], 0.002, shoot.at[2]], mul(away, 0.03 * k)), lean(away, 8 + 10 * k), 0.075 - 0.02 * k, 0.046, 3, [[0, 0.4, 0.34, 0], [0.32, 0.5, 0.42, 0], [0.7, 0.32, 0.26, 0], [1, 0.05, 0.04, 0]]) }])[0], id: `nose-${String(2 * s + k + 1).padStart(3, "0")}` } as VolumeSolid;
}));

/** ❄️ Snow lying over the crown: a low drift that the leaf mound hides while it stands. */
const snow = (scale: Scale) => [turned(plant.frames, "snow-drift-001", "shoot-1", "hosta-snow", 0.96, [0, 0, 0], UP, scale === 500 ? [[0, 0.44], [0.05, 0.42], [0.1, 0.2], [0.11, 0]] : [[0, 0.43], [0.03, 0.4], [0.055, 0.3], [0.07, 0.16], [0.075, 0]])];

const each = <T,>(make: (scale: Scale) => T): Record<Scale, T> => Object.fromEntries(SCALES.map((s) => [s, make(s)])) as Record<Scale, T>;
const parts = [
  part("shoot-sheaths", { en: "Purplish sheaths of the shoots", de: "Violett überlaufene Scheiden der Austriebe" }, "base", 0.1, { 50: sheaths(), 100: sheaths() }, {
    en: "1:50 and 1:100: twenty-four pointed purplish scales of 3 to 9 cm, two clasping the foot of every rolled shoot; 1:200 and 1:500: below the printable feature.",
    de: "1:50 und 1:100: vierundzwanzig spitze, violett überlaufene Schuppen von 3 bis 9 cm, zwei um den Fuß jedes gerollten Triebs; 1:200 und 1:500: unter der druckbaren Größe.",
  }, "blades-inner"),
  part("shoot-rolls", { en: "Rolled blue-green shoots", de: "Gerollte blaugrüne Austriebe" }, "base", 0.1, { 50: rolls(), 100: rolls() }, {
    en: "1:50 and 1:100: twelve tightly rolled blue-green spears of 8 to 20 cm, 36 mm thick below the middle and drawn out to a point, three a resting bud, each growing about its foot; 1:200 and 1:500: below the printable feature.",
    de: "1:50 und 1:100: zwölf eng gerollte blaugrüne Speere von 8 bis 20 cm, unterhalb der Mitte 36 mm dick und zu einer Spitze ausgezogen, drei je Ruheknospe, jeder wächst um seinen Fuß; 1:200 und 1:500: unter der druckbaren Größe.",
  }, "blades-inner"),
  part("young-leaves", { en: "Unfurling leaves", de: "Sich entfaltende Blätter" }, "base", 0.5, { 50: youngLeaves(), 100: youngLeaves(), 200: youngLeaves(0.017), 500: [egg(plant, SHOOTS[0]!.bone, [0, 0.16, 0], UP, [1, 0, 0], [0.16, 0.19, 0.18], { material: "hosta-young", tone: 0.6, prefix: "young" }, 1)] }, {
    en: "1:50 to 1:200: sixteen half-open leaves, four a shoot, each a stalk of 8 to 20 cm that widens into a cupped blade of 17 to 20 cm in four strips between its ribs, the inner ones still rolled and upright, the outer ones opening; 1:500: one rounded clump.",
    de: "1:50 bis 1:200: sechzehn halb geöffnete Blätter, vier je Trieb, jedes ein Stiel von 8 bis 20 cm, der sich in eine schalenförmige Spreite von 17 bis 20 cm weitet, in vier Streifen zwischen ihren Rippen, die inneren noch gerollt und aufrecht, die äußeren sich öffnend; 1:500: ein gerundeter Horst.",
  }, "blades-inner"),
  part("leaf-remains", { en: "Collapsed leaves on the soil", de: "Eingesunkene Blätter am Boden" }, "base", 0.3, { 50: remains(), 100: remains(), 200: remains(0.017), 500: [egg(plant, SHOOTS[0]!.bone, [0, 0.052, 0], UP, [1, 0, 0], [0.052, 0.3, 0.27], { material: "hosta-straw", tone: 0.6, prefix: "remains" }, 1)] }, {
    en: "1:50 to 1:200: ten shrivelled leaves about the crown, each a stalk on the soil and a blade of 21 to 27 cm in four strips between its ribs that arches 5 to 9 cm over the soil with its rim curled under; 1:500: one flat heap 10 cm high.",
    de: "1:50 bis 1:200: zehn eingeschrumpfte Blätter um die Krone, jedes ein Stiel am Boden und eine Spreite von 21 bis 27 cm in vier Streifen zwischen ihren Rippen, die sich 5 bis 9 cm über den Boden wölbt, den Rand eingerollt; 1:500: ein flacher Haufen, 10 cm hoch.",
  }, "blades-outer"),
  part("resting-buds", { en: "Resting buds on the crown", de: "Ruheknospen auf der Krone" }, "base", 0.1, { 50: noses(), 100: noses() }, {
    en: "1:50 and 1:100: eight pointed brown buds of 5 to 7 cm, two a shoot; 1:200 and 1:500: below the printable feature.",
    de: "1:50 und 1:100: acht spitze braune Knospen von 5 bis 7 cm, zwei je Trieb; 1:200 und 1:500: unter der druckbaren Größe.",
  }),
  part("scapes", { en: "Flower scapes", de: "Blütenschäfte" }, "base", 0.08, { 50: scapes(50), 100: scapes(100), 200: scapes(200) }, {
    en: "1:50 to 1:200: four leafless scapes of 0.80 to 0.92 m, one a shoot, bowing outwards, each three pieces of one organ that grows out of the crown through the mound, 10 mm thick at 1:50, 20 mm at 1:100, 40 mm at 1:200 (the printable feature), there in two pieces; 1:500: below the printable feature.",
    de: "1:50 bis 1:200: vier blattlose, nach außen gebogene Schäfte von 0,80 bis 0,92 m, einer je Trieb, jeder drei Stücke eines Organs, das aus der Krone durch den Horst wächst, 10 mm stark in 1:50, 20 mm in 1:100, 40 mm in 1:200 (die druckbare Größe), dort in zwei Stücken; 1:500: unter der druckbaren Größe.",
  }, "petioles"),
  part("flowers", { en: "One-sided racemes of nodding bells", de: "Einseitswendige Trauben nickender Glocken" }, "base", 0.06, { 50: flowers(50), 100: flowers(100), 200: flowers(200) }, {
    en: "1:50 and 1:100: eleven nodding bells of 5 cm by 26 mm on the upper quarter of every scape, all turned to the side the scape leans to, seated in the scape; 1:200: one raceme of 22 by 6 cm beside every scape; 1:500: below the printable feature.",
    de: "1:50 und 1:100: elf nickende Glocken von 5 cm auf 26 mm am oberen Viertel jedes Schafts, alle zur Seite gewandt, zu der sich der Schaft neigt, im Schaft sitzend; 1:200: eine Traube von 22 auf 6 cm neben jedem Schaft; 1:500: unter der druckbaren Größe.",
  }, "blades-inner"),
  part("capsules", { en: "Seed capsules", de: "Samenkapseln" }, "base", 0.03, { 50: capsules(50), 100: capsules(100) }, {
    en: "1:50: seven oblong capsules of 3 cm by 13 mm on every scape; 1:100: one string of capsules 20 cm by 24 mm a scape; 1:200 and 1:500: below the printable feature.",
    de: "1:50: sieben längliche Kapseln von 3 cm auf 13 mm an jedem Schaft; 1:100: eine Kapselreihe von 20 cm auf 24 mm je Schaft; 1:200 und 1:500: unter der druckbaren Größe.",
  }),
  part("snow", { en: "Snow over the crown", de: "Schnee über der Krone" }, "centre", 8, each(snow), {
    en: "All scales: one drift 0.84 m across and 8 cm deep over the crown and the collapsed leaves, which the leaf mound hides while it stands; the leaves themselves whiten.",
    de: "Alle Maßstäbe: eine Schneelage von 0,84 m Breite und 8 cm Höhe über der Krone und den eingesunkenen Blättern, die der Blatthorst verdeckt, solange er steht; die Blätter selbst werden weiß.",
  }),
];

const numbered = (from: number, to: number, stem: string): string[] => Array.from({ length: to - from + 1 }, (_, i) => `${stem}-${String(from + i).padStart(2, "0")}`);
const bladeNo = (bone: string): number => (bone.startsWith("blade-") ? Number(bone.slice(6)) : 0);
const TISSUES: Season["tissues"] = [
  { id: "outer-blades", title: { en: "Outer, spreading blades", de: "Äußere, ausgebreitete Spreiten" }, materials: ["hosta-blade"], ids: idsOf(plant, ["hosta-blade"], (_, bone) => bladeNo(bone) >= 1 && bladeNo(bone) <= 10), strokes: [...numbered(1, 10, "blade"), "outer-skirt"], pivot: "centre" },
  { id: "inner-blades", title: { en: "Rising and heart blades", de: "Aufsteigende und Herzspreiten" }, materials: ["hosta-blade"], ids: idsOf(plant, ["hosta-blade"], (_, bone) => bladeNo(bone) >= 11), strokes: [...numbered(11, 25, "blade"), "heart-mound"], pivot: "centre" },
  { id: "petioles", title: { en: "Petioles", de: "Blattstiele" }, materials: ["hosta-petiole"], ids: idsOf(plant, ["hosta-petiole"], (_, bone) => bone.startsWith("petiole-")), strokes: ["petiole-"], pivot: "centre" },
  { id: "bud-scales", title: { en: "Scale leaves of the shoot necks", de: "Niederblätter der Triebhälse" }, materials: ["hosta-petiole"], ids: idsOf(plant, ["hosta-petiole"], (id, bone) => bone.startsWith("shoot-") && id.includes("-scale-")), pivot: "base" },
  { id: "crown", title: { en: "Shoot necks on the rhizome crown", de: "Triebhälse auf der Rhizomkrone" }, materials: ["hosta-petiole"], ids: idsOf(plant, ["hosta-petiole"], (id, bone) => bone === "root-plate" || (bone.startsWith("shoot-") && !id.includes("-scale-"))), strokes: ["shoot-"], pivot: "base" },
];
disjoint(TISSUES);
type Looks = Season["stages"][number]["tissues"][string];
const body = (outer: Looks, inner: Looks, petioles: Looks, crown: Looks, scales: Looks = crown) => ({ "outer-blades": outer, "inner-blades": inner, petioles, crown, "bud-scales": scales });
const none = look(0);
const season: Season = {
  asset: plant.id,
  provenance: provenance("Handcrafted from the habitat calendar; shoots, scapes and collapse after the species descriptions in the references of the habitat file.", "Von Hand nach dem Standortkalender gebaut; Austrieb, Schäfte und Einziehen nach den Artbeschreibungen in den Quellen der Standortdatei."),
  poses: {
    "summer-full": { en: "Calm", de: "Windstill" },
    "rain-bowed": { en: "Heavy rain, blades bowed", de: "Starkregen, Spreiten gebeugt" },
  },
  summary: { en: "A clump of hosta (Hosta sieboldiana type), in full leaf 0.62 m high and 1.0 m wide: four shoots on one rhizome crown carry 25 broad, cupped, ribbed, glaucous-green leaves in a shingled mound; herbaceous, with scapes of pale bells above the leaves and nothing above ground in winter.", de: "Ein Funkienhorst (Typ Hosta sieboldiana), voll belaubt 0,62 m hoch und 1,0 m breit: vier Triebe auf einer Rhizomkrone tragen 25 breite, schalenförmige, gerippte, blaugrüne Blätter in einem dachziegelartigen Horst; eine Staude mit Schäften blasser Glocken über dem Laub und ohne oberirdische Teile im Winter." },
  materials: [
    tint("hosta-young", { en: "Unfurling hosta leaf (fresh glaucous green)", de: "Sich entfaltendes Funkienblatt (frisches Blaugrün)" }, "#8aa888"),
    tint("hosta-young-inner", { en: "Unfurling hosta leaf, inner face (deeper glaucous green)", de: "Sich entfaltendes Funkienblatt, Innenseite (tieferes Blaugrün)" }, "#7b9b80"),
    tint("hosta-shoot", { en: "Hosta shoot (purplish)", de: "Funkienaustrieb (violett überlaufen)" }, "#86607c"),
    tint("hosta-shoot-green", { en: "Hosta shoot (blue-green)", de: "Funkienaustrieb (blaugrün)" }, "#6a9a8c"),
    tint("hosta-tired", { en: "Hosta leaf in late summer (duller green)", de: "Funkienblatt im Spätsommer (stumpferes Grün)" }, "#7b8b6b"),
    tint("hosta-browned", { en: "Hosta leaf with browned margins", de: "Funkienblatt mit braunen Rändern" }, "#8a8459"),
    tint("hosta-shoot-slate", { en: "Hosta shoot (slate blue, the purple fading)", de: "Funkienaustrieb (schieferblau, das Violett vergeht)" }, "#6f7f9a"),
    tint("hosta-lime", { en: "Hosta leaf paling to yellow-green", de: "Funkienblatt, das zu Gelbgrün verblasst" }, "#aab563"),
    tint("hosta-butter", { en: "Hosta leaf in autumn (pale greenish yellow)", de: "Funkienblatt im Herbst (blass grünlich gelb)" }, "#d2cc6e"),
    tint("hosta-gold", { en: "Hosta leaf in autumn (golden, ochre at the margin)", de: "Funkienblatt im Herbst (golden, am Rand ocker)" }, "#cfab4b"),
    tint("hosta-yellow", { en: "Hosta leaf in autumn (butter yellow)", de: "Funkienblatt im Herbst (buttergelb)" }, "#dcc45c"),
    tint("hosta-ochre", { en: "Hosta leaf in autumn (ochre)", de: "Funkienblatt im Herbst (ocker)" }, "#bc923f"),
    tint("hosta-sheath-dry", { en: "Shoot sheath drying (pale mauve-brown)", de: "Eintrocknende Triebscheide (blass mauvebraun)" }, "#9a7c78"),
    tint("hosta-straw", { en: "Papery leaf remains (straw)", de: "Papierene Blattreste (strohfarben)" }, "#cdbd90"),
    tint("hosta-straw-shade", { en: "Papery leaf remains, shaded furrow", de: "Papierene Blattreste, schattige Furche" }, "#b39c68"),
    tint("hosta-frosted", { en: "Hosta leaf after frost (glassy olive-brown)", de: "Funkienblatt nach Frost (glasig olivbraun)" }, "#67663f"),
    tint("hosta-dry", { en: "Hosta leaf after drought (scorched)", de: "Funkienblatt nach Trockenheit (versengt)" }, "#96895a"),
    tint("hosta-bud", { en: "Resting bud (brown)", de: "Ruheknospe (braun)" }, "#6d4e35"),
    tint("hosta-scape", { en: "Scape (grey-green)", de: "Blütenschaft (graugrün)" }, "#8b9b70"),
    tint("hosta-scape-dry", { en: "Dry scape (tan)", de: "Trockener Schaft (hellbraun)" }, "#a8946a"),
    tint("hosta-flower-bud", { en: "Hosta flower bud (pale green-lilac)", de: "Funkienblütenknospe (blass grünlila)" }, "#c4c8b4"),
    tint("hosta-flower", { en: "Hosta flower (white to pale lilac)", de: "Funkienblüte (weiß bis blasslila)" }, "#ddd3ea"),
    tint("hosta-capsule", { en: "Seed capsule (green)", de: "Samenkapsel (grün)" }, "#819a5c"),
    tint("hosta-capsule-ripe", { en: "Ripe seed capsule (tan)", de: "Reife Samenkapsel (hellbraun)" }, "#a68b5e"),
    tint("hosta-snow", { en: "Snow", de: "Schnee" }, "#f1f4f7", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "hosta-blade": "#6f8e7a", "hosta-petiole": "#9aa97b" },
  tissues: TISSUES,
  parts,
  stages: [
    stage(plant, "dormant", body(none, none, none, none), { "resting-buds": look(1), "leaf-remains": look([1, 0.9, 0.6]), scapes: look([1, 0.75, 0.5], 1, "hosta-scape-dry"), capsules: look(0) }, { en: "Pointed brown resting buds between the collapsed leaves, which bleach to papery straw and thin out over the winter; some dry scapes still stand.", de: "Spitze braune Ruheknospen zwischen den eingesunkenen Blättern, die zu papierenem Stroh ausbleichen und über den Winter weniger werden; einige trockene Schäfte stehen noch." }),
    stage(plant, "shoots", body(none, none, none, none), { "resting-buds": look([1, 0.5, 0]), "shoot-sheaths": look(1, [0.5, 1], "hosta-shoot"), "shoot-rolls": look(1, [0.35, 0.8, 1], ["hosta-shoot", "hosta-shoot-slate", "hosta-shoot-green"]), "leaf-remains": look([0.6, 0.3, 0]) }, { en: "Tightly rolled, pointed shoots push out of the bare crown between purplish sheaths, purplish at first, then blue-green.", de: "Eng gerollte, spitze Triebe schieben sich zwischen violett überlaufenen Scheiden aus der kahlen Krone, erst violett überlaufen, dann blaugrün." }),
    stage(plant, "unfurling", body(none, none, none, none), { "young-leaves": look([0.5, 1, 1], [0.6, 0.85, 1]), "shoot-rolls": look([1, 0.5, 0], 1, "hosta-shoot-green"), "shoot-sheaths": look([1, 1, 0], [1, 0.8], ["hosta-shoot", "hosta-sheath-dry"]) }, { en: "Half-open cupped leaves stand steeply and grow to a mound of 0.3 m; the sheaths at their feet dry away.", de: "Halb geöffnete, schalenförmige Blätter stehen steil und wachsen zu einem Horst von 0,3 m; die Scheiden an ihrem Fuß trocknen ein." }),
    stage(plant, "full-leaf", body(look(1, 1, ["hosta-young", "hosta-blade"]), look(1, 1, ["hosta-young", "hosta-blade"]), look(1), look(1)), { scapes: look(1, [0.05, 0.4, 1]) }, { en: "The authored shingled mound; the scapes rise out of its heart and clear the leaves at the end.", de: "Der gezeichnete dachziegelartige Horst; die Schäfte wachsen aus seinem Herz und überragen zuletzt das Laub." }),
    stage(plant, "flowering", body(look(1), look(1), look(1), look(1)), { scapes: look(1), flowers: look([0.3, 1, 1], [0.7, 1, 1], ["hosta-flower-bud", "hosta-flower"]) }, { en: "Nodding white to pale lilac bells open up the one-sided racemes just above the mound.", de: "Nickende weiße bis blasslila Glocken öffnen sich die einseitswendigen Trauben hinauf, knapp über dem Horst." }),
    stage(plant, "seed-capsules", body(look(1, 1, ["hosta-blade", "hosta-browned"]), look(1, 1, ["hosta-blade", "hosta-tired"]), look(1), look(1)), { scapes: look(1, 1, ["hosta-scape", "hosta-scape-dry"]), capsules: look(1, [0.6, 1, 1], ["hosta-capsule", "hosta-capsule-ripe"]) }, { en: "Green, then tan capsules on the scapes; the leaves duller, the outer ones with browned margins.", de: "Grüne, dann hellbraune Kapseln an den Schäften; das Laub matter, die äußeren Blätter mit braunen Rändern." }),
    { ...stage(plant, "autumn-yellow", body(look(1, 1, ["hosta-browned", "hosta-lime", "hosta-yellow", "hosta-gold", "hosta-ochre"]), look(1, 1, ["hosta-tired", "hosta-tired", "hosta-lime", "hosta-butter", "hosta-yellow"]), look(1, 1, ["hosta-petiole", "hosta-lime", "hosta-butter", "hosta-yellow"]), look(1)), { scapes: look(1, 1, "hosta-scape-dry"), capsules: look([1, 0.5, 0], 1, "hosta-capsule-ripe") }, { en: "Butter yellow to ochre; the petioles give way and the blades lie on the soil, under the dry scapes.", de: "Buttergelb bis ocker; die Stiele knicken ein und die Spreiten liegen am Boden, unter den trockenen Schäften." }), pose: "autumn-collapse" },
  ],
  weather: {
    snow: { tissues: { "outer-blades": { share: 1, size: 1, material: "hosta-snow" }, "inner-blades": { share: 1, size: 1, material: "hosta-snow" } }, parts: ["snow"], notes: { en: "Snow lies over the crown; where leaves stand, it covers them.", de: "Schnee liegt über der Krone; wo Blätter stehen, deckt er sie zu." } },
    drought: { tissues: { "outer-blades": { share: 1, size: 1, material: "hosta-dry" }, "inner-blades": { share: 1, size: 1, material: "hosta-tired" } }, parts: [], notes: { en: "The blades lose their bloom, the outer ones scorch from the margins.", de: "Die Spreiten verlieren ihren Reif, die äußeren versengen von den Rändern her." } },
    frost: { tissues: { "outer-blades": { share: 1, size: 1, material: "hosta-frosted" }, "inner-blades": { share: 1, size: 1, material: "hosta-frosted" }, petioles: { share: 1, size: 1, material: "hosta-frosted" } }, parts: [], pose: "autumn-collapse", notes: { en: "Frost turns the leaves glassy olive-brown and limp; they collapse onto the soil.", de: "Frost macht die Blätter glasig olivbraun und schlaff; sie sinken auf den Boden." } },
  },
  swatches: keepSwatches("hosta-clump", swatches({ "hosta-straw-shade": "ochre", "hosta-shoot-slate": "leaf", "hosta-lime": "young", "hosta-butter": "yellow", "hosta-gold": "ochre", "hosta-blade": "leaf", "hosta-petiole": "stem", "hosta-young": "young", "hosta-young-inner": "leaf", "hosta-shoot": "bronze", "hosta-shoot-green": "leaf", "hosta-sheath-dry": "brown", "hosta-tired": "leaf", "hosta-browned": "dry", "hosta-yellow": "yellow", "hosta-ochre": "ochre", "hosta-straw": "yellow", "hosta-frosted": "brown", "hosta-dry": "dry", "hosta-bud": "brown", "hosta-scape": "leaf", "hosta-scape-dry": "ochre", "hosta-flower-bud": "flower", "hosta-flower": "flower", "hosta-capsule": "young", "hosta-capsule-ripe": "ochre", "hosta-snow": "snow" })),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
