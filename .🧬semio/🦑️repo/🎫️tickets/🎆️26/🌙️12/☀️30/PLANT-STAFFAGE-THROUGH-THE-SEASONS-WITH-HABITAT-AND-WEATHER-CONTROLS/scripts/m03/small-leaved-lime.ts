/** 💛️ The seasons of the small-leaved lime (Tilia cordata): `node small-leaved-lime.ts [out.json]` writes `🗂️catalog/🌳️vegetation/small-leaved-lime/🍂️season/🔣️.json`.
 *
 * Winter habit: a dense dome of thin, red-brown twigs in two rows that arch outwards and down at the ends, small blunt red buds; small folded leaves; in summer pale strap-shaped bracts with hanging cream flower clusters that lighten the crown and stay, tan, with the nutlets into winter; soft yellow autumn, the top of the crown first.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ./lib.ts — tube wood, swatch table
 * @see https://en.wikipedia.org/wiki/Tilia_cordata — leaves, flowers, bracts, fruit
 * @see https://www.woodlandtrust.org.uk/trees-woods-and-wildlife/british-trees/a-z-of-british-trees/small-leaved-lime/ — twigs, buds, bark
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blossom, buds, census, cross, dot, ends, exit, fruit, leaves, len, litter, look, mul, nodes, outline, outward, part, rnd, SCALES, smooth, snow, stage, sub, sway, take, tint, tips, twigSolids, unit, UP, writeSeason, type Scale, type Site, type Twig, type Vec } from "../kit/🟦️.ts";
import { drifts, hullSites, withStyles } from "../f01/lib.ts";
import { readTubes, swatchTable } from "./lib.ts";

const plant = readTubes("small-leaved-lime");

const COMBS = ["w", "e", "n", "s", "a", "b"].flatMap((side) => [1, 2, 3, 4, 5].flatMap((t) => [1, 2, 3].map((k) => `${side}${t}-b${k}-t`)));
const combed = (w: { readonly id: string }): boolean => COMBS.some((prefix) => w.id.startsWith(prefix));
const aerial = (w: { readonly id: string }): boolean => !w.id.startsWith("root") && w.id !== "trunk" && !combed(w);
const TIP_M: Record<Scale, number> = { 50: 0.005, 100: 0.01, 200: 0.02, 500: 0.05 };

/** 🌿️ One arching spray a leaf mass: from the nearest wood through the mass to its surface, outwards, the end hanging over; as thick at its foot as the wood allows and tapered to the shoot end. */
function sprays(scale: Scale): Twig[] {
  const level = plant.levels[scale];
  const hosts = level.wood.filter(aerial);
  return level.masses.filter((m) => m.material !== "lime-leaf-epicormic" && !m.id.startsWith("fol-epi")).map((m): Twig => {
    let best = { d: Infinity, p: m.centre, r: 0.01, bone: m.bone };
    for (const w of hosts) for (let i = 1; i < w.path.length; i++) {
      const [a, ab] = [w.path[i - 1]!, sub(w.path[i]!, w.path[i - 1]!)];
      const t = Math.max(0, Math.min(1, dot(sub(m.centre, a), ab) / Math.max(dot(ab, ab), 1e-12)));
      const p = add(a, mul(ab, t));
      const d = len(sub(m.centre, p)) * (w.bone === m.bone ? 1 : 1.6);
      if (d < best.d) best = { d, p, r: w.radii[i - 1]! + (w.radii[i]! - w.radii[i - 1]!) * t, bone: w.bone };
    }
    const out = outward(plant, m.centre);
    const through = sub(m.centre, best.p);
    const d = unit(add(add(len(through) < 0.12 ? out : unit(through), mul(out, 0.45)), mul(UP, 0.28)));
    const run = len(through) + Math.max(0.3, exit(m, m.centre, d, 1.05));
    const side = mul(cross(d, UP), sway(`${m.id}/side`) * 0.08 * run);
    const flat = unit([d[0], 0, d[2]]);
    const over = add(mul(flat, 0.3 * run), mul(UP, -0.1 * run));
    const points: Vec[] = [best.p, add(add(best.p, mul(d, run * 0.4)), add(mul(UP, 0.05 * run), side)), add(add(best.p, mul(d, run * 0.78)), add(mul(UP, 0.04 * run), mul(side, 0.6))), add(best.p, mul(d, run)), add(add(best.p, mul(d, run)), over)];
    const r0 = Math.max(TIP_M[scale] * 1.4, Math.min(0.03, best.r * 0.75, 0.011 + 0.016 * run));
    const line = smooth(points, points.map((_, i) => r0 + (TIP_M[scale] - r0) * (i / (points.length - 1)) ** 0.8), 5);
    return { key: `spray/${m.id}`, bone: best.bone, order: 1, path: line.path, radii: line.values, lengthM: line.path.slice(1).reduce((sum, q, i) => sum + len(sub(q, line.path[i]!)), 0) };
  });
}
const main = Object.fromEntries(SCALES.map((s) => [s, sprays(s)])) as unknown as Record<Scale, Twig[]>;
const sided = {
  50: ends(plant, 50, main[50], { seed: "lime", phyllotaxis: "distichous", nodes: 4, everyM: 0.26, angleDeg: 46, lengthM: 0.62, radiusM: 0.005, lift: -0.12, keep: 0.72 }),
  100: ends(plant, 100, main[100], { seed: "lime", phyllotaxis: "distichous", nodes: 1, everyM: 0.35, angleDeg: 42, lengthM: 0.55, radiusM: 0.01, lift: -0.1, keep: 0.4 }),
  200: [], 500: [],
} as Record<Scale, Twig[]>;
/** 🕸️ The twigs that close the bare dome between the tiers of the asset: every `everyM` along the outer part of each limb and branch a thin twig that rises outwards and arches over, every third one hanging below the limb instead; none leaves the dome of the crown. */
function domeTwigs(scale: Scale, everyM: number): Twig[] {
  const { centre, radius, base, top } = plant.crown;
  const inside = (q: Vec): boolean => (Math.hypot(q[0] - centre[0], q[2] - centre[2]) / (radius * 1.02)) ** 2 + ((q[1] - (base + top) / 2) / ((top - base) * 0.52)) ** 2 <= 1;
  const out: Twig[] = [];
  for (const w of plant.levels[scale].wood.filter(aerial)) {
    const total = w.path.slice(1).reduce((sum, q, i) => sum + len(sub(q, w.path[i]!)), 0);
    let [run, next, n] = [0, Math.max(0.3 * total, 0.5) + rnd(`${w.id}/first`) * everyM, 0];
    for (let i = 1; i < w.path.length; i++) {
      const [a, ab] = [w.path[i - 1]!, sub(w.path[i]!, w.path[i - 1]!)];
      const seg = len(ab);
      for (; next <= run + seg && next < total - 0.15; next += everyM * (0.75 + 0.5 * rnd(`${w.id}/${n}/gap`)), n++) {
        const t = (next - run) / seg;
        const [p, r] = [add(a, mul(ab, t)), w.radii[i - 1]! + (w.radii[i]! - w.radii[i - 1]!) * t];
        if (r < TIP_M[scale] * 1.2) continue;
        const key = `dome/${w.id}/${n}`;
        const [o, along, hangs] = [outward(plant, p), unit(ab), n % 3 === 2];
        const side = mul(cross(along, UP), sway(`${key}/side`) * 0.55);
        const d = unit(add(add(mul(UP, hangs ? -0.3 : 0.6 + 0.3 * rnd(`${key}/up`)), mul(o, hangs ? 0.7 : 0.45)), add(mul(along, 0.3), side)));
        let length = (hangs ? 0.45 : 0.7) + (hangs ? 0.45 : 0.8) * rnd(`${key}/length`);
        const tip = (l: number): Vec => add(add(p, mul(d, l)), add(mul(o, 0.22 * l), mul(UP, -(hangs ? 0.22 : 0.05) * l)));
        while (length > 0.3 && !inside(tip(length))) length *= 0.82;
        if (!inside(tip(length))) continue;
        const points: Vec[] = [p, add(p, mul(d, 0.45 * length)), add(add(p, mul(d, 0.8 * length)), mul(o, 0.08 * length)), tip(length)];
        const r0 = Math.max(TIP_M[scale] * 1.4, Math.min(0.013, r * 0.6));
        const line = smooth(points, points.map((_, k) => r0 + (TIP_M[scale] - r0) * (k / (points.length - 1)) ** 0.8), 4);
        out.push({ key, bone: w.bone, order: 1, path: line.path, radii: line.values, lengthM: length });
      }
      run += seg;
    }
  }
  return out;
}
const dome = { 50: domeTwigs(50, 0.5), 100: domeTwigs(100, 0.8), 200: domeTwigs(200, 1.2), 500: domeTwigs(500, 1.9) } as Record<Scale, Twig[]>;
const notSprout = (m: { readonly id: string; readonly material: string }): boolean => m.material !== "lime-leaf-epicormic" && !m.id.startsWith("fol-epi");
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...main[s], ...sided[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "lime-shoot", tone: 0.34, prefix: "twig" };
const red = { material: "lime-bud", tone: 0.3 };
const young = { material: "lime-leaf-young", tone: 0.72 };
const pale = { material: "lime-bract", tone: 0.8 };
const cream = { material: "lime-flower", tone: 0.88 };
const fallen = { material: "lime-litter", tone: 0.66 };
const snowy = { material: "lime-snow", tone: 0.96 };

const rows = (s: Scale, everyM: number, lastM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "distichous", angleDeg: 58, lastM, from: 0.15, to: 0.95 });
const heart = outline({ kind: "simple", lengthM: 0.042, widthM: 0.04, pointed: 0.7, stalk: 0.2 });
const heartCoarse = outline({ kind: "simple", lengthM: 0.07, widthM: 0.065, pointed: 0.7, stalk: 0.2 });
const hung = (s: Scale, count: number, seed: string): Site[] => take(rows(s, 0.1, 0.55), count, "chance", { least: 0.3, seed });

const heartSites = [...take(tips(plant, twigs[50]), 130, "chance", { seed: "leaf-end" }), ...take(rows(50, 0.09, 0.35), 90, "chance", { least: 0.2, seed: "leaf" })];
const bractSites = hung(50, 110, "bract");
const faceSprays = (s: Scale, each: number, count: number, sizeM: number) => fruit(plant, s, take(hullSites(plant, s, { seed: "bract", each, sinkM: sizeM * 0.3, lift: 0, pick: notSprout }), count, "chance", { seed: "face" }), { ...pale, prefix: "face-spray", form: "mass", sizeM, widthM: sizeM * 0.62, stalkM: 0, hang: 0.75 });

const parts = [
  part("twigs", { en: "Thin red-brown twigs in two rows, arching at the ends", de: "Dünne rotbraune, zweizeilige Zweige mit überhängenden Enden" }, "base", 60, {
    50: twigSolids(plant, twigs[50], wood),
    100: twigSolids(plant, twigs[100], wood),
    200: twigSolids(plant, twigs[200], wood),
    500: twigSolids(plant, twigs[500], wood),
  }, { en: "1:50: one arching spray into every leaf mass with side twigs in two rows, the shoots drawn at the printable 10 mm (3 mm in the tree; their zigzag from bud to bud is below the feature); 1:100: the sprays with 20 mm ends and a side twig on two of five; 1:200: the sprays alone with 40 mm ends; 1:500: one spray for each of the coarser masses with 100 mm ends, which close the bare dome.", de: "1:50: ein überhängender Zweig in jede Laubmasse mit zweizeiligen Seitenzweigen, die Triebe mit den druckbaren 10 mm gezeichnet (am Baum 3 mm; ihr Zickzack von Knospe zu Knospe liegt unter der druckbaren Grösse); 1:100: die Zweige mit 20-mm-Enden und einem Seitenzweig an zwei von fünf; 1:200: nur die Zweige mit 40-mm-Enden; 1:500: ein Zweig für jede der gröberen Massen mit 100-mm-Enden, die die kahle Kuppel schliessen." }, "limb-bark"),
  part("dome-twigs", { en: "Thin twigs that close the bare dome between the tiers", de: "Dünne Zweige, die die kahle Kuppel zwischen den Etagen schliessen" }, "base", 14, {
    50: twigSolids(plant, dome[50], { ...wood, prefix: "dome" }),
    100: twigSolids(plant, dome[100], { ...wood, prefix: "dome" }),
    200: twigSolids(plant, dome[200], { ...wood, prefix: "dome" }),
    500: twigSolids(plant, dome[500], { ...wood, prefix: "dome" }),
  }, { en: "The leafed crown of the asset is drawn in tiers of leaf pads with open gaps, and the sprays follow the pads; a lime in winter is a dense dome of fine twigs. 1:50: every 0.5 m along the outer two thirds of each limb and branch a twig of 0.7 to 1.5 m that rises outwards and arches over, every third one hanging 0.45 to 0.9 m below the limb, none beyond the dome of the crown; shown while the crown is bare and through leaf-out, hidden once the leaf pads are full (a bare twig between leaf pads would be wrong in summer); 1:100: every 0.8 m with 20 mm ends; 1:200: every 1.2 m with 40 mm ends; 1:500: every 1.9 m with 100 mm ends.", de: "Die belaubte Krone des Assets ist in Etagen aus Laubpolstern mit offenen Lücken gezeichnet, und die Zweige folgen den Polstern; eine Linde im Winter ist eine dichte Kuppel aus feinem Geäst. 1:50: alle 0,5 m entlang der äusseren zwei Drittel jedes Asts und Zweigs ein Zweig von 0,7 bis 1,5 m, der nach aussen steigt und überhängt, jeder dritte hängt 0,45 bis 0,9 m unter dem Ast, keiner über die Kuppel der Krone hinaus; gezeigt, solange die Krone kahl ist und während des Austriebs, verborgen, sobald die Laubpolster voll sind (ein kahler Zweig zwischen Laubpolstern wäre im Sommer falsch); 1:100: alle 0,8 m mit 20-mm-Enden; 1:200: alle 1,2 m mit 40-mm-Enden; 1:500: alle 1,9 m mit 100-mm-Enden." }, "limb-bark"),
  part("buds", { en: "Plump red buds", de: "Pralle rote Knospen" }, "base", 0.2, {
    50: buds(plant, 50, [...take(tips(plant, twigs[50]), 90, "exposure"), ...take(rows(50, 0.09, 0.35), 40, "chance", { least: 0.3, seed: "bud" })], { ...red, prefix: "bud", lengthM: 0.0095, widthM: 0.0072, pressed: 0.35 }),
  }, { en: "1:50: the swollen buds of the outer twigs, 8 mm and drawn at the printable 10 mm, in two rows, shown from bud swell until the leaves are out (resting buds of under 4 mm are below the feature); 1:100 to 1:500: below the printable feature, the red of the twigs carries them.", de: "1:50: die geschwollenen Knospen der äusseren Zweige, 8 mm und mit den druckbaren 10 mm gezeichnet, zweizeilig, vom Knospenschwellen bis zum Austrieb gezeigt (ruhende Knospen von unter 4 mm liegen unter der druckbaren Grösse); 1:100 bis 1:500: unter der druckbaren Grösse, das Rot der Zweige trägt sie." }),
  part("young-leaves", { en: "Small folded heart-shaped leaves", de: "Kleine gefaltete, herzförmige Blätter" }, "base", 12, {
    50: [...blossom(plant, 50, heartSites, { ...young, prefix: "flush", form: "mass", flowerM: 0.2, lengthM: 0.3, widthM: 0.2, hang: 0.3 }), ...leaves(plant, 50, heartSites, { ...young, prefix: "heart", blade: heart, count: 3, spreadDeg: 62, droop: 0.3 })],
    100: leaves(plant, 100, take(tips(plant, twigs[100]), 100, "exposure"), { ...young, prefix: "heart", blade: heartCoarse, count: 3, spreadDeg: 62, droop: 0.3 }),
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 70, "exposure"), { ...young, prefix: "heart", form: "mass", flowerM: 0.1, lengthM: 0.16, widthM: 0.12, hang: 0.3 }),
    500: blossom(plant, 500, take(tips(plant, twigs[500]), 60, "chance", { seed: "leaf" }), { ...young, prefix: "heart", form: "mass", flowerM: 0.3, lengthM: 0.45, widthM: 0.3, hang: 0.3 }),
  }, { en: "1:50: at 130 twig ends and 90 nodes of the outer 35 cm three folded leaves of 4 cm about a soft body of 30 by 20 cm that stands for the small leaves of the whole shoot (one organ); 1:100: three leaves drawn 7 cm at the twig ends; 1:200: one mass of 16 cm a twig end; 1:500: one mass of 45 cm at up to 60 twig ends.", de: "1:50: an 130 Zweigenden und 90 Knoten der äusseren 35 cm drei gefaltete Blätter von 4 cm um einen weichen Körper von 30 auf 20 cm, der für die kleinen Blätter des ganzen Triebs steht (ein Organ); 1:100: drei Blätter, 7 cm gezeichnet, an den Zweigenden; 1:200: eine Masse von 16 cm je Zweigende; 1:500: eine Masse von 45 cm an bis zu 60 Zweigenden." }, "leaf-sun"),
  part("bracts", { en: "Strap-shaped wing bracts", de: "Zungenförmige Flügelblätter" }, "base", 8, {
    50: [...fruit(plant, 50, bractSites, { ...pale, prefix: "spray", form: "mass", sizeM: 0.24, widthM: 0.16, stalkM: 0, hang: 0.7 }), ...fruit(plant, 50, bractSites, { ...pale, prefix: "bract", form: "keys", sizeM: 0.065, widthM: 0.017, count: 4, stalkM: 0.01, hang: 0.7, spreadDeg: 34 })],
    100: fruit(plant, 100, hung(100, 110, "bract"), { ...pale, prefix: "bract", form: "keys", sizeM: 0.09, widthM: 0.026, count: 2, stalkM: 0.01, hang: 0.7, spreadDeg: 24 }),
    200: fruit(plant, 200, hung(200, 70, "bract"), { ...pale, prefix: "bract", form: "mass", sizeM: 0.14, widthM: 0.07, stalkM: 0, hang: 0.7 }),
  }, { en: "1:50: at 110 places of the outer twigs four bracts of 65 by 17 mm about a hanging body of 24 by 16 cm that stands for the bracts of a whole flowering shoot (one organ), so that the crown turns lighter; 1:100: two bracts drawn 9 cm at 110 axils; 1:200: one hanging mass of 14 cm at 70 axils; 1:500: below the printable feature, the lighter green of the leaf masses carries the flowering.", de: "1:50: an 110 Stellen der äusseren Zweige vier Flügelblätter von 65 auf 17 mm um einen hängenden Körper von 24 auf 16 cm, der für die Flügelblätter eines ganzen blühenden Triebs steht (ein Organ), sodass die Krone heller wird; 1:100: zwei Flügelblätter, 9 cm gezeichnet, in 110 Achseln; 1:200: eine hängende Masse von 14 cm in 70 Achseln; 1:500: unter der druckbaren Grösse, das hellere Grün der Laubmassen trägt die Blüte." }, "leaf-sun"),
  part("crown-bracts", { en: "Flowering sprays on the face of the crown", de: "Blühende Triebe auf der Kronenoberfläche" }, "base", 10, {
    50: faceSprays(50, 3, 190, 0.3),
    100: faceSprays(100, 2, 120, 0.32),
    200: faceSprays(200, 2, 80, 0.36),
    500: faceSprays(500, 2, 40, 0.5),
  }, { en: "What makes the lime in flower look lighter: hanging sprays of pale bracts and cream flowers on the outer surface of the leaf masses, where no other mass covers them; shown only while the masses are complete (from the bracts' appearing until the nutlets ripen). 1:50: up to 190 bodies of 30 by 19 cm; 1:100: 120 of 32 cm; 1:200: 80 of 36 cm; 1:500: 40 of 50 cm.", de: "Was die blühende Linde heller macht: hängende Triebe mit blassen Flügelblättern und rahmgelben Blüten auf der Aussenfläche der Laubmassen, wo keine andere Masse sie verdeckt; nur gezeigt, solange die Massen vollständig sind (vom Erscheinen der Flügelblätter bis zur Reife der Nüsschen). 1:50: bis zu 190 Körper von 30 auf 19 cm; 1:100: 120 mit 32 cm; 1:200: 80 mit 36 cm; 1:500: 40 mit 50 cm." }, "leaf-sun"),
  part("flowers", { en: "Hanging clusters of cream-yellow flowers", de: "Hängende Büschel rahmgelber Blüten" }, "base", 5, {
    50: blossom(plant, 50, bractSites.slice(0, 80), { ...cream, prefix: "cyme", form: "panicle", tiers: 1, flowerM: 0.034, count: 6, widthM: 0.1, lengthM: 0.03, hang: 0.9 }),
    100: blossom(plant, 100, hung(100, 110, "bract").slice(0, 70), { ...cream, prefix: "cyme", form: "mass", flowerM: 0.04, lengthM: 0.05, widthM: 0.05, hang: 0.9 }),
  }, { en: "1:50: a hanging cluster of 12 cm, a ring of flower knots of 34 mm, under 80 of the bract sprays; 1:100: one mass of 5 cm under 70 bracts; 1:200 and 1:500: below the printable feature.", de: "1:50: ein hängendes Büschel von 12 cm, ein Kranz aus Blütenknäueln von 34 mm, unter 80 der Flügelblatt-Triebe; 1:100: eine Masse von 5 cm unter 70 Flügelblättern; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("litter", { en: "Fallen yellow leaves under the crown", de: "Abgefallene gelbe Blätter unter der Krone" }, "centre", 14, {
    50: [...litter(plant, 50, { ...fallen, prefix: "litter", radiusM: 5.2, rings: 40, leafM: 0.06, widthM: 0.055, density: 0.5 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 5, count: 22, sizeM: 0.9, heightM: 0.05 })],
    100: litter(plant, 100, { ...fallen, prefix: "litter", radiusM: 5.2, rings: 24, leafM: 0.08, widthM: 0.07, density: 0.4 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 4.4, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 4.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 120 groups of hearts of 6 cm and 22 drifts up to 0.9 m across and 5 cm high, which carry the litter in the elevations; 1:100: 72 groups of hearts drawn 8 cm; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 120 Gruppen aus Herzen von 6 cm und 22 bis 0,9 m breite, 5 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 72 Gruppen, die Herzen 8 cm gezeichnet; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 110, {
    50: snow(plant, 50, { ...snowy, prefix: "snow", on: plant.levels[50].wood.filter(aerial), depthM: 0.05, minRadiusM: 0.02 }),
    100: snow(plant, 100, { ...snowy, prefix: "snow", on: plant.levels[100].wood.filter(aerial), depthM: 0.06, minRadiusM: 0.025 }),
    200: snow(plant, 200, { ...snowy, prefix: "snow", on: plant.levels[200].wood.filter(aerial), depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...snowy, prefix: "snow", on: plant.levels[500].wood.filter(aerial), depthM: 0.1, minRadiusM: 0.05 }),
  }, { en: "1:50: a ridge of 5 cm on every limb and branch from 40 mm that rises less than 50 degrees; 1:100: from 50 mm; 1:200: from 60 mm; 1:500: on the limbs from 10 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Ast und Zweig ab 40 mm, der flacher als 50 Grad steigt; 1:100: ab 50 mm; 1:200: ab 60 mm; 1:500: auf den Ästen ab 10 cm." }),
];

/** 🌱️ The leaf masses of the sprouts at the stem base are drawn at this share of their size: separate small tufts on the sprouts instead of one closed lump against the stem. */
const SPROUT = 0.5;
const tier = (...tiers: readonly number[]): string[] => tiers.flatMap((t) => ["w", "e", "n", "s", "a", "b"].map((side) => `fol-${side}${t}`));
const LEAVES = ["leaves-lower", "leaves-middle", "leaves-upper", "shade-leaves", "sprout-leaves"] as const;
type L = ReturnType<typeof look>;
const crown = (lower: L, middle: L, upper: L, shade: L, sprout: L) => ({ "leaves-lower": lower, "leaves-middle": middle, "leaves-upper": upper, "shade-leaves": shade, "sprout-leaves": { ...sprout, size: typeof sprout.size === "number" ? sprout.size * SPROUT : sprout.size.map((x) => x * SPROUT) }, combs: look(0) });
const all = (l: L) => crown(l, l, l, l, l);

const season: Season = {
  asset: "small-leaved-lime",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts grown with the season kit from the limbs and branches of the asset into its leaf masses and tuned by eye against descriptions of Tilia cordata in winter, leaf-out, flower, fruit and autumn (sources in the ticket report).", de: "Teile mit dem Jahreszeiten-Baukasten aus den Ästen und Zweigen des Assets in seine Laubmassen gewachsen und nach Augenmass an Beschreibungen von Tilia cordata im Winter, im Austrieb, in Blüte, Frucht und Herbst abgestimmt (Quellen im Ticketbericht)." } },
  poses: { "summer-calm": { en: "Calm", de: "Windstill" }, "summer-breeze": { en: "Breeze", de: "Brise" }, gale: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("lime-shoot", { en: "Red-brown young twigs", de: "Rotbraune junge Zweige" }, "#7a4a3a"),
    tint("lime-bud", { en: "Dull red bud scales", de: "Mattrote Knospenschuppen" }, "#8a3b33"),
    tint("lime-bud-burst", { en: "Bright red buds with green tips", de: "Leuchtend rote Knospen mit grünen Spitzen" }, "#a8563a"),
    tint("lime-leaf-young", { en: "Translucent light-green unfolding leaves", de: "Durchscheinend hellgrüne, sich entfaltende Blätter" }, "#b3c46b"),
    tint("lime-leaf-fresh", { en: "Fresh green young leaves", de: "Frischgrüne junge Blätter" }, "#84a84a"),
    tint("lime-leaf-flowering", { en: "Crown lightened by bracts and flowers", de: "Von Flügelblättern und Blüten aufgehellte Krone" }, "#7d9a4c"),
    tint("lime-leaf-late", { en: "Dark late-summer leaves", de: "Dunkles Spätsommerlaub" }, "#476a34"),
    tint("lime-leaf-turning", { en: "Leaves lightening to yellow-green", de: "Zu Gelbgrün aufhellendes Laub" }, "#9cb649"),
    tint("lime-leaf-yellow", { en: "Soft pale-yellow autumn leaves", de: "Weich blassgelbes Herbstlaub" }, "#cdbb55"),
    tint("lime-leaf-gold", { en: "Golden-yellow autumn leaves", de: "Goldgelbes Herbstlaub" }, "#c9a23c"),
    tint("lime-leaf-dry", { en: "Leaves yellowing early in drought", de: "Bei Trockenheit früh vergilbendes Laub" }, "#a5a04f"),
    tint("lime-bract", { en: "Pale yellow-green wing bracts", de: "Blass gelbgrüne Flügelblätter" }, "#c3cc86"),
    tint("lime-bract-dry", { en: "Dried tan bracts with brown nutlets", de: "Trockene, lohfarbene Flügelblätter mit braunen Nüsschen" }, "#b0915c"),
    tint("lime-flower-bud", { en: "Pale green flower buds", de: "Blassgrüne Blütenknospen" }, "#c0c88a"),
    tint("lime-flower", { en: "Cream-yellow flowers", de: "Rahmgelbe Blüten" }, "#e6dc9c"),
    tint("lime-nutlet", { en: "Grey-green nutlets", de: "Graugrüne Nüsschen" }, "#9aa07a"),
    tint("lime-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#b99a48"),
    tint("lime-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "lime-bark": "#6a655d", "lime-bark-young": "#756b60", "lime-twig": "#7a5a45", "lime-wood": "#dccba6", "lime-leaf-sun": "#527c38", "lime-leaf-shade": "#3f6431", "lime-leaf-epicormic": "#5f8a3e" },
  tissues: withStyles(plant, [
    { id: "leaves-lower", title: { en: "Sun leaf masses of the two lowest tiers", de: "Sonnenlaub-Massen der zwei untersten Etagen" }, materials: ["lime-leaf-sun"], ids: tier(1, 2), strokes: ["fol-e1-body$", "fol-w1-body$"], pivot: "centre" },
    { id: "leaves-middle", title: { en: "Sun leaf masses of the middle tier", de: "Sonnenlaub-Massen der mittleren Etage" }, materials: ["lime-leaf-sun"], ids: tier(3), pivot: "centre" },
    { id: "leaves-upper", title: { en: "Sun leaf masses of the upper tiers and the top", de: "Sonnenlaub-Massen der oberen Etagen und des Wipfels" }, materials: ["lime-leaf-sun"], ids: [...tier(4, 5), "fol-top"], strokes: ["fol-w5-body$"], pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shade leaf masses", de: "Schattenlaub-Massen" }, materials: ["lime-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "combs", title: { en: "Straight twigs of the asset, replaced by the arching sprays", de: "Gerade Zweige des Assets, durch die überhängenden Zweige ersetzt" }, materials: ["lime-bark-young"], ids: COMBS, pivot: "base" },
    { id: "sprout-leaves", title: { en: "Leaves of the sprouts at the stem base", de: "Laub der Stockausschläge am Stammfuss" }, materials: ["lime-leaf-epicormic"], pivot: "centre" },
  ], ["leaves-upper", "leaves-middle", "leaves-lower"]),
  parts,
  stages: [
    stage(plant, "dormant", all(look(0)), { twigs: look(1), "dome-twigs": look(1), bracts: look([0.35, 0.1], 0.6, "lime-bract-dry"), litter: look([1, 0.1]) }, { en: "A bare dense dome of thin red-brown twigs; their red buds of under 4 mm are below what prints; bare sprouts at the stem base, a few tan bracts still hang.", de: "Eine kahle, dichte Kuppel aus dünnen rotbraunen Zweigen; ihre roten Knospen von unter 4 mm liegen unter dem Druckbaren; kahle Stockausschläge am Stammfuss, einige lohfarbene Flügelblätter hängen noch." }),
    stage(plant, "bud-swell", all(look(0)), { twigs: look(1), "dome-twigs": look(1), buds: look([0, 1], [0.8, 1.05], ["lime-bud", "lime-bud-burst"]), bracts: look([0.1, 0], 0.6, "lime-bract-dry"), litter: look([0.1, 0]) }, { en: "Still bare; the buds swell bright red and show green tips.", de: "Noch kahl; die Knospen schwellen leuchtend rot und zeigen grüne Spitzen." }),
    stage(plant, "leaf-out", all(look(0)), { twigs: look(1), "dome-twigs": look(1), buds: look([1, 0.3, 0], 1.05, "lime-bud-burst"), "young-leaves": look([0, 0.8, 1], [0.35, 1], ["lime-leaf-young", "lime-leaf-fresh"]) }, { en: "Small folded hearts of translucent light green along the twigs.", de: "Kleine gefaltete Herzen in durchscheinendem Hellgrün entlang der Zweige." }),
    stage(plant, "full-leaf", crown(look([0, 1, 1, 1, 1], [0.4, 0.85, 1, 1, 1], ["lime-leaf-fresh", "lime-leaf-sun"]), look([0, 1, 1, 1, 1], [0.4, 0.85, 1, 1, 1], ["lime-leaf-fresh", "lime-leaf-sun"]), look([0, 1, 1, 1, 1], [0.4, 0.85, 1, 1, 1], ["lime-leaf-fresh", "lime-leaf-sun"]), look([0, 1, 1, 1, 1], [0.4, 0.85, 1, 1, 1], ["lime-leaf-fresh", "lime-leaf-shade"]), look([0, 1, 1, 1, 1], [0.4, 0.85, 1, 1, 1], ["lime-leaf-fresh", "lime-leaf-epicormic"])), { twigs: look([1, 1, 0.4, 0, 0]), "dome-twigs": look([1, 0.5, 0, 0, 0]), "young-leaves": look([1, 0.4, 0, 0], 1, ["lime-leaf-fresh", "lime-leaf-sun"]), bracts: look([0, 0, 1], [0.4, 1]), "crown-bracts": look([0, 0, 0, 0, 0, 0.3, 0.6, 0.8, 1], [0.5, 0.5, 0.5, 0.5, 0.5, 0.6, 0.7, 0.8, 0.9]), flowers: look([0, 0, 1], [0.4, 0.8], "lime-flower-bud") }, { en: "The leaf masses fill out to the authored dense dome; pale bracts with flower buds appear under the leaves.", de: "Die Laubmassen wachsen zur gezeichneten dichten Kuppel aus; unter dem Laub erscheinen blasse Flügelblätter mit Blütenknospen." }),
    stage(plant, "flowering", crown(look(1, 1, ["lime-leaf-sun", "lime-leaf-flowering"]), look(1, 1, ["lime-leaf-sun", "lime-leaf-flowering"]), look(1, 1, ["lime-leaf-sun", "lime-leaf-flowering"]), look(1, 1, "lime-leaf-shade"), look(1, 1, "lime-leaf-epicormic")), { twigs: look(0), bracts: look(1), "crown-bracts": look(1, [0.9, 1, 1], ["lime-bract", "lime-flower"]), flowers: look(1, [0.8, 1], ["lime-flower-bud", "lime-flower"]) }, { en: "Cream flower clusters under pale bracts all over the crown, which looks lighter.", de: "Rahmgelbe Blütenbüschel unter blassen Flügelblättern über die ganze Krone, die heller wirkt." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, ["lime-leaf-flowering", "lime-leaf-late"]), look(1, 1, ["lime-leaf-flowering", "lime-leaf-late"]), look(1, 1, ["lime-leaf-flowering", "lime-leaf-late"]), look(1, 1, ["lime-leaf-shade", "lime-leaf-late"]), look(1, 1, "lime-leaf-epicormic")), { twigs: look(0), bracts: look(1, 1, ["lime-bract", "lime-bract-dry"]), "crown-bracts": look([1, 0.6, 0.2, 0], [1, 0.7], ["lime-flower", "lime-bract-dry"]), flowers: look([1, 0.6], [1, 0.6], ["lime-flower", "lime-nutlet"]) }, { en: "The bracts dry to tan and carry round nutlets; the leaves are dark green.", de: "Die Flügelblätter trocknen lohfarben ein und tragen runde Nüsschen; das Laub ist dunkelgrün." }),
    stage(plant, "autumn-colour", crown(look(1, 1, ["lime-leaf-late", "lime-leaf-late", "lime-leaf-turning", "lime-leaf-yellow"]), look([1, 0.9], 1, ["lime-leaf-late", "lime-leaf-late", "lime-leaf-turning", "lime-leaf-yellow", "lime-leaf-gold"]), look([1, 0.7], 1, ["lime-leaf-late", "lime-leaf-turning", "lime-leaf-yellow", "lime-leaf-gold"]), look([1, 0.8], 1, ["lime-leaf-late", "lime-leaf-late", "lime-leaf-turning", "lime-leaf-yellow"]), look(1, 1, ["lime-leaf-epicormic", "lime-leaf-turning", "lime-leaf-yellow"])), { twigs: look([0, 0, 0, 0.5, 1]), bracts: look([1, 0.8], 1, "lime-bract-dry"), flowers: look([0.6, 0], 0.6, "lime-nutlet"), litter: look([0, 0.4]) }, { en: "Soft pale to golden yellow, the top of the crown first; brown nutlet clusters remain.", de: "Weiches Blass- bis Goldgelb, der Wipfel zuerst; braune Fruchtbüschel bleiben hängen." }),
    stage(plant, "leaf-fall", crown(look([1, 0], [1, 0.85], ["lime-leaf-yellow", "lime-leaf-gold"]), look([0.9, 0], [1, 0.85], "lime-leaf-gold"), look([0.7, 0], [1, 0.85], "lime-leaf-gold"), look([0.8, 0], [1, 0.85], ["lime-leaf-yellow", "lime-leaf-gold"]), look([1, 0], [1, 0.85], ["lime-leaf-yellow", "lime-leaf-gold"])), { twigs: look(1), "dome-twigs": look([0, 0.3, 1]), bracts: look([0.8, 0.35], [1, 0.6], "lime-bract-dry"), litter: look([0.4, 1]) }, { en: "Yellow hearts drift down, the crown opens from the top; bracts with nutlets hang into winter.", de: "Gelbe Herzen segeln herab, die Krone lichtet sich vom Wipfel her; Flügelblätter mit Nüsschen hängen in den Winter." }),
  ],
  weather: {
    snow: { tissues: Object.fromEntries(LEAVES.map((id) => [id, { share: 1, size: 1, material: "lime-snow" }])), parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: Object.fromEntries(LEAVES.map((id, i) => [id, { share: [0.8, 0.75, 0.7, 0.55, 0.8][i]!, size: 0.93, material: "lime-leaf-dry" }])), parts: [], notes: { en: "Leaves hang, yellow and are shed early, the inner crown first.", de: "Das Laub hängt, vergilbt und fällt früh, zuerst in der inneren Krone." } },
  },
  swatches: swatchTable({
    "lime-bark": ["sepia", "hull-deep", "shade", "black", "brown-black"],
    "lime-bark-young": ["neutral-tint", "hull", "shade", "black", "brown-black"],
    "lime-twig": ["burnt-sienna", "hull", "shade", "tone-dark", "brown-black"],
    "lime-wood": ["yellow-ochre-pale", "hull-lift", "cream", "tone-light", "cream"],
    "lime-leaf-sun": ["sap-green", "holo", "grass", "tone-light", "teal"],
    "lime-leaf-shade": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "lime-leaf-epicormic": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "lime-shoot": ["burnt-sienna", "magenta", "cherry", "black", "burnt-orange"],
    "lime-bud": ["alizarin", "magenta", "cherry", "black", "burnt-orange"],
    "lime-bud-burst": ["alizarin-pale", "magenta", "cherry", "tone-dark", "burnt-orange-flat"],
    "lime-leaf-young": ["sap-green-pale", "cyan", "grass", "tone-light", "mustard"],
    "lime-leaf-fresh": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "lime-leaf-flowering": ["sap-green-pale", "holo", "grass", "tone-light", "teal"],
    "lime-leaf-late": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "lime-leaf-turning": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "lime-leaf-yellow": ["yellow-ochre-pale", "cyan", "sunflower", "tone-light", "mustard"],
    "lime-leaf-gold": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "lime-leaf-dry": ["yellow-ochre", "visor", "sunflower", "tone-dark", "mustard-flat"],
    "lime-bract": ["yellow-ochre-pale", "glow", "cream", "white", "cream"],
    "lime-bract-dry": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "mustard-flat"],
    "lime-flower-bud": ["sap-green-pale", "holo", "cream", "tone-light", "cream"],
    "lime-flower": ["yellow-ochre-pale", "glow", "sunflower", "white", "mustard"],
    "lime-nutlet": ["neutral-tint-pale", "hull-lift", "shade", "tone-dark", "brown-black"],
    "lime-litter": ["yellow-ochre", "hull-lift", "sunflower", "tone-dark", "mustard-flat"],
    "lime-snow": ["shadow-blue", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
