/** 🍌️ The seasons of the Japanese fibre banana (Musa basjoo): leaves that collapse brown in the first hard frost, a cigar leaf and small paddles in spring, entire leaves that grow one after the other to full size, the wind-torn crown of late summer, scorched margins in autumn.
 *
 * `node banana-plant.ts [out.json]`
 *
 * @see ./craft.ts — blades, organs in the order of growth, carried solids
 * @see https://www.rhs.org.uk/plants/banana/growing-guide — the year of a hardy banana
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { DOWN, GOLDEN, UP, add, axisSolid, census, cross, look, mul, part, readPlant, rnd, smooth, sway, tint, turn, unit, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { blade, collar, lump, orderedOrgans, printable } from "./craft.ts";
import { spindle, stem } from "../r6/lib.ts";
import { leafOf, midrib, paddle, torn } from "../r6/paddle.ts";
import { meshes } from "../r8/asset.ts";
import { turned as wavy } from "../r8/leaf.ts";
import { calendarTitles, swatchesOf } from "./common.ts";
import { keepSwatches } from "../r8/asset.ts";

const plant = readPlant("banana-plant", { wood: ["banana-pseudostem"], foliage: [] });
const AXIS: Vec = [-0.02, 0, 0];
/** 🍃️ The nine leaves from the oldest to the youngest: the order they unfold in. */
const LEAVES = ["r1", "l1", "r2", "r3", "l2", "r4", "l3", "l4", "r5"] as const;

const lengthOf = (bone: string): number => plant.asset.rig.bones.find((b) => b.id === bone)!.lengthM;
const ROLLS = plant.asset.rig.bones.filter((b) => /^lf-[lr]\da$/u.test(b.id)).map((b) => b.id.slice(3, -1));
/** 🌱️ The leaves before the wind: whole paddles on the midribs of the torn ones of the plant, each one organ on its lower bone, so that a leaf grows as a whole from its sheath. */
function entire(scale: Scale): VolumeSolid[] {
  return orderedOrgans(LEAVES.map((leaf) => {
    const [i, name] = [ROLLS.indexOf(leaf), `lf-${leaf}`];
    const roll = (i % 2 === 0 ? 1 : -1) * (0.3 + 0.45 * rnd(`banana/roll/${name}`));
    const solids = leafOf(plant.frames as never, scale, [`bn-${name}a`, `bn-${name}b`], [`${name}a`, `${name}a`], midrib(plant.frames as never, name, lengthOf), roll, { material: "banana-leaf", tone: 0.5 }, 0.6, false).map((piece) => ({ ...piece.solid, role: "body" }) as VolumeSolid);
    return [collar(`${name}a`, Math.max(0.12, 7 * printable(scale)), Math.max(0.03, 0.6 * printable(scale)), { material: "banana-leaf", tone: 0.5, prefix: "bn-collar" }, 1), ...solids];
  }), "bn-leaf");
}

/** 🍌️ The flower stalk that bends out of the sheath top and hangs: hands of small green bananas whose fingers turn up, and at its end the pointed purple bud. */
const STALK: readonly Vec[] = [[-0.02, 3.42, 0], [0.1, 3.78, -0.12], [0.36, 3.76, -0.26], [0.47, 3.4, -0.32], [0.48, 2.62, -0.33]];
function bunch(scale: Scale): VolumeSolid[] {
  const wear = { bone: "crown" };
  const [thick, finger] = scale === 50 ? [0.024, 0.0185] : scale === 100 ? [0.026, 0.024] : scale === 200 ? [0.036, 0] : [0.06, 0];
  const made = [stem(plant.frames as never, { id: "bn-bunch-stalk", material: "banana-pseudostem", tone: 0.5, ...wear }, STALK, [thick * 1.15, thick, thick, thick * 0.9, thick * 0.8], scale === 500 ? 0 : 10)];
  const hands = [3.3, 3.17, 3.05, 2.94, 2.84];
  if (finger === 0) made.push(spindle(plant.frames as never, { id: "bn-bunch-hands", material: "banana-fruit", tone: 0.6, ...wear }, [[0.47, 3.42, -0.32], [0.48, 2.76, -0.33]], 7, 5, (t) => (scale === 200 ? 0.16 : 0.2) * (1 - 0.35 * t) * (t < 0.05 || t > 0.95 ? 0.6 : 1), 0.25));
  else hands.forEach((y, h) => { const count = (scale === 50 ? 9 : 6) - (h > 2 ? 1 : 0); for (let i = 0; i < count; i++) {
    const a = h * 1.1 + (i * 2 * Math.PI) / count;
    const out: Vec = [Math.cos(a), 0, Math.sin(a)];
    const c: Vec = [0.475, y, -0.325];
    const long = 1 - 0.07 * h;
    made.push(stem(plant.frames as never, { id: `bn-bunch-finger-${h + 1}-${i + 1}`, material: "banana-fruit", tone: 0.6, role: "detail", ...wear }, [add(c, mul(out, 0.012)), add(add(c, mul(out, 0.075 * long)), [0, -0.012, 0]), add(add(c, mul(out, 0.125 * long)), [0, 0.03, 0]), add(add(c, mul(out, 0.14 * long)), [0, 0.085 * long, 0])], [finger * 0.6, finger, finger, finger * 0.5], 0));
  } });
  const bud = scale === 50 ? 0.07 : scale === 100 ? 0.075 : scale === 200 ? 0.095 : 0.13;
  made.push(spindle(plant.frames as never, { id: "bn-bunch-bud", material: "banana-bud", tone: 0.34, ...wear }, [[0.48, 2.68, -0.33], [0.485, 2.36 - bud * 0.4, -0.335]], 9, 4, (t) => bud * (0.3 + 0.7 * Math.sin(Math.PI * Math.min(1, 0.12 + 0.62 * t))) * (t > 0.75 ? 1 - ((t - 0.75) / 0.25) ** 1.5 * 0.92 : 1), 0.12));
  return made.map((piece) => ({ ...piece.solid, tags: ["organ-bunch"] }) as VolumeSolid);
}

/** 🥀️ The leaves after the first hard frost: the stalk snapped over the sheath, the blade folded and hanging limp against the pseudostem. */
function collapsed(scale: Scale): VolumeSolid[] {
  if (scale <= 100) return Array.from({ length: 6 }, (_x, i) => i).flatMap((i) => {
    const azimuth = 0.35 + (i * 2 * Math.PI) / 6 + 0.3 * sway(`limp/${i}/turn`);
    const out: Vec = [Math.cos(azimuth), 0, Math.sin(azimuth)];
    const at = (r: number, y: number): Vec => add([AXIS[0], y, 0], mul(out, r));
    const top = 3.26 + 0.035 * i;
    const long = 1.15 + 0.45 * rnd(`limp/${i}/l`);
    const path = smooth([at(0.04, top), at(0.17, top + 0.13), at(0.27, top - 0.05), at(0.26, top - long * 0.5), at(0.2 + 0.05 * rnd(`limp/${i}/in`), top - long)], [1, 1, 1, 1, 1], 13).path;
    const wear = { bone: "crown", material: "leaf-collapsed", tone: 0.36 + 0.06 * (i % 2), role: "detail" as const };
    const lap = (t: number): number => 0.27 * (t < 0.24 ? 0.14 : Math.min(1, 0.4 + (t - 0.24) * 3) * (1 - 0.55 * Math.max(0, (t - 0.65) / 0.35) ** 2));
    return [
      stem(plant.frames as never, { ...wear, id: `bn-limp-${i + 1}-stalk` }, path.slice(0, 5), [0.034, 0.03, 0.026, 0.022, 0.018], 0),
      torn(plant.frames as never, { ...wear, id: `bn-limp-${i + 1}-blade` }, path, turn(unit(cross(out, UP)), out, 0.4 * sway(`limp/${i}/lie`)), lap, 10, 0.24, scale === 100 ? 0.018 : 0.01, true),
    ].map((piece) => ({ ...piece.solid, tags: [`organ-limp-${i + 1}`] }) as VolumeSolid);
  });
  const count = scale === 500 ? 4 : 7;
  const dress: Dress = { material: "leaf-collapsed", tone: 0.36, prefix: "bn-limp" };
  return orderedOrgans(Array.from({ length: count }, (_x, i) => {
    const azimuth = 0.6 + i * GOLDEN;
    const out: Vec = [Math.cos(azimuth), 0, Math.sin(azimuth)];
    const side = cross(out, UP);
    const base = add(add(AXIS, mul(out, 0.045)), [0, 3.3 + 0.045 * i, 0]);
    const knee = add(base, add(mul(out, 0.2 + 0.06 * rnd(`limp/${i}/k`)), mul(UP, 0.12)));
    const hang = 1.05 + 0.5 * rnd(`limp/${i}/l`);
    const n = 10;
    const kink = 0.3 + 0.4 * rnd(`limp/${i}/kink`);
    const spine = Array.from({ length: n + 1 }, (_y, k) => {
      const t = k / n;
      const fold = t > kink ? (t - kink) * 0.22 * sway(`limp/${i}/fold`) : 0;
      return add(knee, add(mul(DOWN, 0.06 + hang * t), add(mul(out, 0.1 * Math.sin(Math.PI * t) - 0.12 * t + 0.045 * sway(`limp/${i}/${k}`)), mul(side, fold + 0.04 * sway(`limp/${i}/s/${k}`)))));
    });
    const wide = scale === 500 ? 0.16 : 0.125;
    const widths = spine.map((_y, k) => wide * (0.3 + 0.7 * Math.sin(Math.PI * Math.min(1, (k + 0.7) / (n + 0.4)))) * (0.62 + 0.5 * rnd(`limp/${i}/w/${k}`)));
    const twist = 1.1 * sway(`limp/${i}/twist`);
    const stalk = axisSolid(plant, "crown", [base, knee, spine[0]!, spine[1]!], [0.03, 0.024, 0.02, 0.018].map((r) => (scale === 500 ? r * 1.6 : r)), dress, 1);
    return [stalk, blade(plant, "crown", spine, widths, (k) => add(mul(side, Math.cos((twist * k) / n)), mul(out, Math.sin((twist * k) / n))), scale === 50 ? 0.012 : 0.025, dress, 2, { cup: 0.45 })];
  }), "bn-limp");
}

/** 🌱️ The first leaves of the new year out of the brown sheath top, each an organ: a stout rolled scroll in the middle, one leaf half unrolled and still a trough, and two short, whole paddles on thick stalks that arch over to both sides. */
function firstPaddles(scale: Scale): VolumeSolid[] {
  const thick = { 50: 0.012, 100: 0.02, 200: 0.038, 500: 0.09 }[scale];
  const rise = 3.32;
  const leaves = ([[0.25, 1.35, 0.42, 0.26, 0.16], [3.05, 1.15, 0.38, 0.26, 0.2], [1.5, 1.2, 0.2, 0.06, 0.95]] as const).flatMap(([azimuth, long, wide, nod, cup], i) => {
    const out: Vec = [Math.cos(azimuth), 0, Math.sin(azimuth) - 0.25];
    const at = (r: number, y: number): Vec => add([AXIS[0], y, 0], mul(out, r * long));
    const path = smooth([at(0.02, rise - 0.05), at(0.1, rise + 0.28 * long), at(0.1 + nod, rise + 0.56 * long), at(0.1 + 2.1 * nod, rise + (0.72 - 0.35 * nod) * long), at(0.1 + 3 * nod, rise + (0.86 - 1.7 * nod) * long)], [1, 1, 1, 1, 1], 13).path;
    const chord = unit(add(path[12]!, mul(path[0]!, -1)));
    const level = turn(unit(cross(UP, [Math.cos(azimuth), 0, Math.sin(azimuth)])), chord, 0.55 * (i === 1 ? -1 : 1));
    const lap = (t: number): number => wide * (scale >= 200 ? 1.2 : 1) * (t < 0.2 ? 0.14 : Math.min(1, 0.35 + (t - 0.2) * 3.4) * (t < 0.72 ? 1 : Math.sqrt(Math.max(0.01, 1 - ((t - 0.72) / 0.285) ** 2))));
    const wear = { bone: "crown", role: scale === 500 ? "body" as const : "detail" as const };
    return [
      paddle(plant.frames as never, { ...wear, id: `bn-first-${i + 1}-blade`, material: "leaf-fresh", tone: 0.6 + 0.06 * i }, path, level, lap, cup, thick, 12),
      stem(plant.frames as never, { ...wear, id: `bn-first-${i + 1}-rib`, material: "banana-rib", tone: 0.8 }, path.slice(0, 12), Array.from({ length: 12 }, (_, k) => Math.max(thick * 0.75, 0.03 * (1 - k / 14))), 0),
    ].map((piece) => ({ ...piece.solid, tags: [`organ-first-${i + 1}`] }) as VolumeSolid);
  });
  const girth = { 50: 0.09, 100: 0.1, 200: 0.12, 500: 0.2 }[scale];
  const scroll = { ...meshes(plant, { material: "leaf-fresh", tone: 0.72, prefix: "bn-scroll" }, [{ bone: "crown", mesh: wavy([AXIS[0], rise - 0.1, 0], unit([0.05, 1, -0.03]), 1.25, girth, 2, [[0, 0.5, 0.42, 0], [0.45, 0.52, 0.42, 0], [0.8, 0.36, 0.28, 0], [1, 0.07, 0.05, 0]]) }])[0], tags: ["organ-scroll"] } as VolumeSolid;
  return [scroll, ...leaves];
}

/** ⛰️ The mulched mound of earth that covers the corm and the runners, so that the stem and its suckers rise from the ground. */
const mound = (_scale: Scale): VolumeSolid[] => meshes(plant, { material: "banana-mulch", tone: 0.4, prefix: "bn-mound" }, [{ bone: "root-plate", mesh: wavy([0.02, 0, 0], UP, 0.3, 1.36, 13, [[0, 0.5, 0.46, 0], [0.3, 0.44, 0.41, 0], [0.7, 0.32, 0.3, 0], [1, 0.13, 0.12, 0]]) }]) as VolumeSolid[];

/** ❄️ Snow where something stands all year: a cap on the sheaths and on the two suckers. */
function snowCaps(scale: Scale): VolumeSolid[] {
  const dress: Dress = { material: "season-snow", tone: 0.97, prefix: "bn-snow" };
  const tops = ["crown-sheaths", "sk1-stem", "sk2-stem"].map((id) => plant.levels[scale].wood.find((w) => w.id === id)!).map((w) => ({ p: w.path[w.path.length - 1]!, r: w.radii[w.radii.length - 1]! }));
  const grown = scale === 500 ? 2.2 : scale === 200 ? 1.5 : 1;
  return tops.map((top, i) => lump(plant, "root-plate", add(top.p, mul(UP, 0.015)), [1, 0, 0], [Math.max(top.r * 1.5, 0.045) * grown, 0.035 * grown, Math.max(top.r * 1.4, 0.04) * grown], dress, i + 1, `snow/${i}`, 0.12));
}

const each = (make: (scale: Scale) => VolumeSolid[]) => ({ 50: make(50), 100: make(100), 200: make(200), 500: make(500) });

const parts = [
  part("entire-leaves", { en: "Entire young leaves", de: "Unversehrte junge Blätter" }, "base", 9, each(entire), { en: "The nine leaves of the plant without a tear, each one organ on its lower leaf bone: a leaf appears and grows as a whole from its sheath, the oldest first; a pointed collar at the joint fixes the point it grows from. The solids are those of the scale, so every scale keeps its own level of detail.", de: "Die neun Blätter der Pflanze ohne Riss, jedes ein Organ an seinem unteren Blattknochen: ein Blatt erscheint und wächst als Ganzes aus seiner Scheide, das älteste zuerst; ein spitzer Kragen am Gelenk legt den Punkt fest, aus dem es wächst. Die Körper sind die des Maßstabs, jeder Maßstab behält also seine Detailstufe." }, "leaves"),
  part("first-paddles", { en: "First paddles of the new year", de: "Erste Paddel des neuen Jahres" }, "base", 3, each(firstPaddles), { en: "Every scale: a rolled scroll of 1.25 m, a leaf of 1.2 m half unrolled and two whole paddles of 1.15 and 1.35 m with a pale midrib, all out of the sheath top; laminae 12, 20, 38 and 90 mm thick from 1:50 to 1:500.", de: "Jeder Maßstab: eine Rolle von 1,25 m, ein halb entrolltes Blatt von 1,2 m und zwei ganze Paddel von 1,15 und 1,35 m mit heller Mittelrippe, alle aus dem Scheidenende; Spreiten 12, 20, 38 und 90 mm dick von 1:50 bis 1:500." }, "leaves"),
  part("mound", { en: "Mulched mound over the corm", de: "Gemulchter Hügel über dem Rhizom" }, "centre", 60, each(mound), { en: "One low mound 1.36 m wide and 30 cm high at every scale.", de: "Ein niedriger Hügel, 1,36 m breit und 30 cm hoch, in jedem Maßstab." }),
  part("collapsed-leaves", { en: "Collapsed frosted leaves", de: "Zusammengefallene erfrorene Blätter" }, "base", 6, each(collapsed), { en: "1:50 and 1:100: six leaves of 1.1 to 1.6 m snapped over at the stalk and hanging in strips around the top of the pseudostem; 1:200: seven limp folded ones; four broader ones at 1:500, where a folded blade of 25 cm would fall below the 75 mm feature once foreshortened.", de: "1:50 und 1:100: sechs Blätter von 1,1 bis 1,6 m, am Stiel geknickt und in Streifen um das obere Ende des Scheinstamms hängend; 1:200: sieben schlaffe, gefaltete; vier breitere bei 1:500, wo eine gefaltete Spreite von 25 cm verkürzt unter das 75-mm-Merkmal fiele." }, "dead-leaves"),
  part("bunch", { en: "Flower stalk with hands of bananas and the purple bud", de: "Blütenstand mit Händen von Bananen und der violetten Knospe" }, "base", 7, each(bunch), { en: "1:50: a stalk of 4.8 cm that arches out of the sheath top and hangs beside the stem, five hands of eight or nine upturned fingers of 14 cm and a pointed purple bud of 30 cm; 1:100: six thicker fingers a hand; 1:200 and 1:500: the hands as one mass.", de: "1:50: ein Stiel von 4,8 cm, der aus dem Scheidenende bogenförmig neben den Stamm hängt, fünf Hände aus acht oder neun aufwärts gebogenen Fingern von 14 cm und eine spitze violette Knospe von 30 cm; 1:100: sechs dickere Finger je Hand; 1:200 und 1:500: die Hände als eine Masse." }),
  part("snow", { en: "Snow caps", de: "Schneehauben" }, "centre", 0.8, each(snowCaps), { en: "By the time snow falls the leaves have collapsed, so snow lies only where something stands all year: on the sheaths at the top of the pseudostem and on the two suckers. The caps are enlarged at 1:200 and 1:500 to stay printable.", de: "Wenn Schnee fällt, sind die Blätter zusammengefallen; Schnee liegt daher nur, wo ganzjährig etwas steht: auf den Scheiden am oberen Ende des Scheinstamms und auf den zwei Kindeln. Die Hauben sind bei 1:200 und 1:500 vergrößert, damit sie druckbar bleiben." }),
];

const T = calendarTitles("banana-plant");
const stage = (id: string, tissues: StageBody["tissues"], shown: StageBody["parts"], notes: StageBody["notes"], pose?: string): StageBody => ({ stage: id, title: T[id]!, tissues, parts: shown, ...(pose === undefined ? {} : { pose }), notes });
const GREEN = { pseudostem: look(1), sheaths: look(1), "dead-leaves": look(1) };

const season: Season = {
  asset: "banana-plant",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts authored by scripts/m13/banana-plant.ts on the rig of the asset. The pseudostem is shown as it overwinters in mild regions or wrapped; the plant is shown in a warm summer in which it flowers and sets its small green bananas.", de: "Teile mit scripts/m13/banana-plant.ts auf dem Rig des Assets erstellt. Der Scheinstamm ist gezeigt, wie er in milden Lagen oder eingepackt überdauert; Musa basjoo kommt im gemäßigten Garten selten zum Blühen, ein Blütenstand ist daher nicht modelliert." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: plant.asset.summary.en, de: plant.asset.summary.de.replace("winterharten", "frostharten") },
  materials: [
    tint("banana-fruit", { en: "Unripe green banana", de: "Unreife grüne Banane" }, "#a9b84e"),
    tint("banana-bud", { en: "Purple bracts of the bud", de: "Violette Hochblätter der Knospe" }, "#6e3a55"),
    tint("banana-rib", { en: "Pale midrib", de: "Helle Mittelrippe" }, "#c9d58c"),
    tint("banana-mulch", { en: "Mulched earth", de: "Gemulchte Erde" }, "#7a6248"),
    tint("leaf-fresh", { en: "Fresh light green young lamina", de: "Frisch hellgrüne junge Spreite" }, "#8fb04e"),
    tint("leaf-scorched", { en: "Frost-scorched yellow-brown lamina", de: "Vom Frost versengte gelbbraune Spreite" }, "#a8914d"),
    tint("leaf-collapsed", { en: "Collapsed brown leaf", de: "Zusammengefallenes braunes Blatt" }, "#7b6040"),
    tint("leaf-dry", { en: "Drought-yellowed lamina", de: "Trockenheitsvergilbte Spreite" }, "#9fa252"),
    tint("pseudostem-winter", { en: "Brown-green winter pseudostem", de: "Braungrüner Winter-Scheinstamm" }, "#7c7347", { emissivity: 0.95 }),
    tint("sheath-blackened", { en: "Frost-blackened sheath tops", de: "Frostgeschwärzte Scheidenenden" }, "#3d3528", { emissivity: 0.95 }),
    tint("season-snow", { en: "Snow", de: "Schnee" }, "#f3f6f9", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "banana-pseudostem": "#8a9a58", "banana-leaf": "#5f9140", "dead-banana-leaf": "#8a6a43" },
  tissues: [
    { id: "blades", title: { en: "Leaves of the mother plant", de: "Blätter der Mutterpflanze" }, materials: ["banana-leaf"], ids: ["lf-"], pivot: "base" },
    { id: "cigar", title: { en: "Cigar leaf", de: "Zigarrenblatt" }, materials: ["banana-leaf"], ids: ["cigar-leaf"], pivot: "base" },
    { id: "sucker-leaves", title: { en: "Leaves of the suckers", de: "Blätter der Kindel" }, materials: ["banana-leaf"], ids: ["sa-", "sb-"], pivot: "base" },
    { id: "dead-leaves", title: { en: "Dead leaves on the pseudostem", de: "Tote Blätter am Scheinstamm" }, materials: ["dead-banana-leaf"], pivot: "base" },
    { id: "pseudostem", title: { en: "Pseudostem and suckers", de: "Scheinstamm und Kindel" }, materials: ["banana-pseudostem"], ids: ["corm-collar", "pstem-", "sk"], strokes: ["pstem-"], pivot: "centre" },
    { id: "sheaths", title: { en: "Sheath tops", de: "Scheidenenden" }, materials: ["banana-pseudostem"], ids: ["crown-sheaths"], pivot: "base" },
  ],
  parts,
  stages: [
    stage("winter-dieback", { pseudostem: look(1, 1, "pseudostem-winter"), sheaths: look(1, 1, "sheath-blackened"), "dead-leaves": look(1), blades: look(0), cigar: look(0), "sucker-leaves": look(0) }, { mound: look(1), "collapsed-leaves": look([1, 0.3]) }, { en: "The first hard frost has turned every leaf to brown pulp; they hang folded against the brown-green pseudostem and are cut off or rot away one after the other. The sheath tops are black.", de: "Der erste strenge Frost hat alle Blätter zu braunem Brei gemacht; sie hängen gefaltet am braungrünen Scheinstamm und werden nach und nach abgeschnitten oder verrotten. Die Scheidenenden sind schwarz." }),
    stage("regrowth", { pseudostem: look(1, 1, ["pseudostem-winter", "banana-pseudostem"]), sheaths: look(1, 1, ["sheath-blackened", "banana-pseudostem"]), "dead-leaves": look(1), blades: look(0), cigar: look(0), "sucker-leaves": look(1, [0.85, 1], "leaf-fresh") }, { mound: look(1), "first-paddles": look([0.3, 1, 1], [0.4, 0.75, 1]), "collapsed-leaves": look([0.35, 0]) }, { en: "The pseudostem greens again; a rolled leaf pushes out of the brown sheath top, the next is half unrolled and the first paddles, whole and light green, arch over; the suckers leaf out too. The last brown remains go.", de: "Der Scheinstamm ergrünt wieder; ein gerolltes Blatt schiebt aus dem braunen Scheidenende, das nächste ist halb entrollt, und die ersten Paddel, unversehrt und hellgrün, neigen sich über; auch die Kindel treiben aus. Die letzten braunen Reste verschwinden." }),
    stage("leaf-unfolding", { ...GREEN, blades: look(0), cigar: look(1, [0.75, 1], "leaf-fresh"), "sucker-leaves": look(1, 1, ["leaf-fresh", "banana-leaf"]) }, { mound: look(1), "first-paddles": look([1, 0.5, 0, 0]), "entire-leaves": look([0.12, 1], [0.42, 1], "leaf-fresh") }, { en: "Leaf after leaf unrolls entire and fresh green, each larger than the one before, until nine stand in the crown.", de: "Blatt um Blatt entrollt sich unversehrt und frischgrün, jedes größer als das vorige, bis neun im Schopf stehen." }),
    stage("full-leaf", { ...GREEN, blades: look(0), cigar: look(1, 1, ["leaf-fresh", "banana-leaf"]), "sucker-leaves": look(1) }, { mound: look(1), "entire-leaves": look(1, 1, ["leaf-fresh", "banana-leaf"]), bunch: look([0, 1, 1, 1], [0.3, 0.6, 1, 1]) }, { en: "The full crown darkens to its summer green while the blades fill out the last of their width; they are still whole.", de: "Der volle Schopf dunkelt zu seinem Sommergrün nach, während die Spreiten ihre letzte Breite erreichen; noch sind sie ganz." }),
    stage("wind-torn", { ...GREEN, blades: look(1), cigar: look(1), "sucker-leaves": look(1) }, { mound: look(1), bunch: look(1) }, { en: "Wind has slit the blades along the veins into strips.", de: "Der Wind hat die Spreiten entlang der Adern in Streifen geschlitzt." }),
    stage("frost-scorched", { ...GREEN, blades: look(1, 1, ["banana-leaf", "leaf-scorched"]), cigar: look(1, [1, 0.8], ["banana-leaf", "leaf-scorched"]), "sucker-leaves": look(1, 1, ["banana-leaf", "leaf-scorched"]) }, { mound: look(1), bunch: look(1) }, { en: "Cold nights yellow and brown the leaves from the margins and they hang limp, while the pseudostem stays green.", de: "Kalte Nächte lassen die Blätter vom Rand her vergilben und bräunen und schlaff hängen, während der Scheinstamm grün bleibt." }, "midday-wilt"),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Snow caps the sheaths and the suckers.", de: "Schnee liegt als Haube auf den Scheiden und den Kindeln." } },
    drought: { pose: "midday-wilt", tissues: { blades: { share: 1, size: 1, material: "leaf-dry" }, "sucker-leaves": { share: 1, size: 1, material: "leaf-dry" }, cigar: { share: 1, size: 0.85 } }, parts: [], notes: { en: "A thirsty banana yellows and stops pushing its cigar leaf.", de: "Eine durstige Banane vergilbt und schiebt ihr Zigarrenblatt nicht weiter." } },
    frost: { tissues: { blades: { share: 1, size: 1, material: "leaf-collapsed" }, "sucker-leaves": { share: 1, size: 1, material: "leaf-collapsed" }, cigar: { share: 1, size: 0.7, material: "sheath-blackened" }, sheaths: { share: 1, size: 1, material: "sheath-blackened" } }, parts: [], notes: { en: "Frost blackens the lamina within a night: the leaves turn brown and the cigar leaf dies back.", de: "Frost schwärzt die Spreite in einer Nacht: die Blätter werden braun, das Zigarrenblatt stirbt zurück." } },
  },
  swatches: keepSwatches("banana-plant", swatchesOf(plant.id, plant.asset.materials.map((m) => m.id), {
    goofy: { "banana-rib": "cream", "banana-mulch": "shade", "banana-fruit": "sunflower", "banana-bud": "cherry", "leaf-fresh": "grass", "leaf-scorched": "sunflower", "leaf-collapsed": "shade", "leaf-dry": "sunflower", "pseudostem-winter": "shade", "sheath-blackened": "ink", "season-snow": "cream" },
    aquarell: { "banana-rib": "yellow-ochre-pale", "banana-mulch": "sepia", "banana-fruit": "yellow-ochre", "banana-bud": "alizarin", "leaf-fresh": "sap-green-pale", "leaf-scorched": "yellow-ochre", "leaf-collapsed": "burnt-sienna", "leaf-dry": "yellow-ochre-pale", "pseudostem-winter": "burnt-sienna-pale", "sheath-blackened": "sepia", "season-snow": "paper" },
    manga: { "banana-rib": "white", "banana-mulch": "tone-dark", "banana-fruit": "white", "banana-bud": "black", "leaf-fresh": "white", "leaf-scorched": "tone-light", "leaf-collapsed": "tone-dark", "leaf-dry": "tone-light", "pseudostem-winter": "tone-light", "sheath-blackened": "black", "season-snow": "white" },
    futuristic: { "banana-rib": "glow", "banana-mulch": "hull-deep", "banana-fruit": "cyan", "banana-bud": "magenta", "leaf-fresh": "holo", "leaf-scorched": "hull-lift", "leaf-collapsed": "hull", "leaf-dry": "hull-lift", "pseudostem-winter": "hull", "sheath-blackened": "hull-deep", "season-snow": "glow" },
    retro: { "banana-rib": "cream", "banana-mulch": "brown-black", "banana-fruit": "mustard-flat", "banana-bud": "burnt-orange-flat", "leaf-fresh": "mustard-flat", "leaf-scorched": "mustard", "leaf-collapsed": "burnt-orange", "leaf-dry": "mustard", "pseudostem-winter": "burnt-orange", "sheath-blackened": "brown-black", "season-snow": "cream" },
  })),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path.slice(-26), `${(written.bytes / 1024).toFixed(0)} kB`, JSON.stringify(census(plant, season, 50).map((c) => `${c.stage}:${c.total}`)));
