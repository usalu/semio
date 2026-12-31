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
import { carriers, drifts, withStyles } from "../f01/lib.ts";
import { authored, combed, COMBS, limbs } from "./lime-wood.ts";
import { swatchTable } from "./lib.ts";
import { shapeIds } from "../q2/lib.ts";
import { strewn } from "../r4/crown.ts";
import { sprays as bunches } from "../r5/lib.ts";
import { keepSwatches, woodOf } from "../r8/asset.ts";
import { dealtTo } from "../r8/crown.ts";
import { loose } from "../m06/common.ts";
import { skinSites } from "../r2/lib.ts";

const plant = limbs.plant;
/** 🎈️ The crown masses are drawn this much larger than the pads of the asset, so that the tiers close to the dense dome of a lime. */
const FULL = 1.08;
const aerial = (w: { readonly id: string }): boolean => !w.id.startsWith("root") && !w.id.includes("epi") && w.id !== "trunk" && !combed(w);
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
const arching = Object.fromEntries(SCALES.map((s) => [s, s <= 100 ? [] : sprays(s)])) as unknown as Record<Scale, Twig[]>;
const grown = woodOf("small-leaved-lime");
const main = Object.fromEntries(SCALES.map((s) => [s, grown[s]?.filter((t) => t.order === 1) ?? arching[s]])) as unknown as Record<Scale, Twig[]>;
const sided = Object.fromEntries(SCALES.map((s) => [s, grown[s]?.filter((t) => t.order > 1) ?? []])) as unknown as Record<Scale, Twig[]>;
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
const dome = { 50: [], 100: [], 200: domeTwigs(200, 1.2), 500: domeTwigs(500, 1.9) } as Record<Scale, Twig[]>;
const notSprout = (m: { readonly id: string; readonly material: string }): boolean => m.material !== "lime-leaf-epicormic" && !m.id.startsWith("fol-epi");
const twigs = Object.fromEntries(SCALES.map((s) => [s, [...main[s], ...sided[s]]])) as unknown as Record<Scale, Twig[]>;

const wood = { material: "lime-shoot", tone: 0.34, prefix: "twig" };
const red = { material: "lime-bud", tone: 0.3 };
const young = { material: "lime-leaf-young", tone: 0.72 };
const pale = { material: "lime-bract", tone: 0.8 };
const fallen = { material: "lime-litter", tone: 0.66 };
const snowy = { material: "lime-snow", tone: 0.96 };

const rows = (s: Scale, everyM: number, lastM: number): Site[] => nodes(plant, twigs[s], { everyM, phyllotaxis: "distichous", angleDeg: 58, lastM, from: 0.15, to: 0.95 });
const hung = (s: Scale, count: number, seed: string): Site[] => take(rows(s, 0.1, 0.24), count, "chance", { least: 0.3, seed });

const bractSites = hung(50, 260, "bract");
const below = (sites: readonly Site[], m: number): Site[] => sites.map((site) => ({ ...site, p: add(site.p, [0, -m, 0]), out: UP }));
const faceSprays = (s: Scale, each: number, count: number, sizeM: number, form: "keys" | "mass" = "mass") => fruit(plant, s, take(skinSites(plant, s, { seed: "bract", each, size: 1, sinkM: 0.03, pick: notSprout }), count, "chance", { seed: "face" }), { ...pale, prefix: "face-spray", form, sizeM, widthM: sizeM * 0.42, count: form === "keys" ? 4 : 1, stalkM: 0, hang: 0.55, spreadDeg: 34 });

const parts = [
  part("limbs", { en: "Stout stem and arching limbs in place of the straight wood of the asset", de: "Kräftiger Stamm und bogige Äste anstelle des geraden Holzes des Assets" }, "base", 0, limbs.solids, { en: "Every stem piece, limb and branch of the asset on its own bone and between its own ends, the stem a third to twice as thick, the limbs half as thick again, each limb lifted into an arch of 13 % of its length and bowed by up to 35 cm.", de: "Jedes Stammstück, jeder Ast und Zweig des Assets auf seinem eigenen Knochen und zwischen seinen eigenen Enden, der Stamm um ein Drittel bis doppelt so dick, die Äste um die Hälfte dicker, jeder Ast zu einem Bogen von 13 % seiner Länge gehoben und um bis zu 35 cm gebogen." }, "limb-bark"),
  part("twigs", { en: "Thin red-brown twigs in two rows, arching at the ends", de: "Dünne rotbraune, zweizeilige Zweige mit überhängenden Enden" }, "base", 60, {
    50: twigSolids(plant, main[50], { ...wood, material: "lime-bark-young" }),
    100: twigSolids(plant, main[100], { ...wood, material: "lime-bark-young" }),
    200: twigSolids(plant, main[200], { ...wood, material: "lime-bark-young" }),
    500: twigSolids(plant, main[500], { ...wood, material: "lime-bark-young" }),
  }, { en: "1:50 and 1:100: grey branches at stated nodes that leave the limbs forwards, rise and arch over, closing the dome evenly; they carry the red shoots of the next part; 1:200: one spray a leaf mass with 40 mm ends; 1:500: the same with 100 mm ends.", de: "1:50 und 1:100: graue Zweige an festgelegten Knoten, die die Äste nach vorn verlassen, steigen und überhängen und die Kuppel gleichmäßig schließen; sie tragen die roten Triebe des nächsten Teils; 1:200: ein Zweig je Laubmasse mit 40-mm-Enden; 1:500: dieselben mit 100-mm-Enden." }, "limb-bark"),
  part("side-twigs", { en: "Side twigs in two rows", de: "Zweizeilige Seitenzweige" }, "base", 20, {
    50: twigSolids(plant, sided[50], { ...wood, prefix: "side" }),
    100: twigSolids(plant, sided[100], { ...wood, prefix: "side" }),
  }, { en: "1:50 and 1:100: the red-brown shoots of the last years on the grey branches, each rooted in the branch it grows from, arching over at the end; 1:200 and 1:500: the grey sprays alone.", de: "1:50 und 1:100: die rotbraunen Triebe der letzten Jahre an den grauen Zweigen, jeder in dem Zweig verwurzelt, aus dem er wächst, am Ende überhängend; 1:200 und 1:500: nur die grauen Zweige." }, "limb-bark"),
  part("dome-twigs", { en: "Thin twigs that close the bare dome between the tiers", de: "Dünne Zweige, die die kahle Kuppel zwischen den Etagen schliessen" }, "base", 14, {
    200: twigSolids(plant, dome[200], { ...wood, material: "lime-bark-young", prefix: "dome" }),
    500: twigSolids(plant, dome[500], { ...wood, material: "lime-bark-young", prefix: "dome" }),
  }, { en: "The leafed crown of the asset is drawn in tiers of leaf pads with open gaps, and the sprays follow the pads; a lime in winter is a dense dome of fine twigs. 1:50 and 1:100: none, the grown branches close the dome themselves; 1:200: every 1.2 m with 40 mm ends; 1:500: every 1.9 m with 100 mm ends.", de: "Die belaubte Krone des Assets ist in Etagen aus Laubpolstern mit offenen Lücken gezeichnet, und die Zweige folgen den Polstern; eine Linde im Winter ist eine dichte Kuppel aus feinem Geäst. 1:50 und 1:100: keine, die gewachsenen Zweige schließen die Kuppel selbst; 1:200: alle 1,2 m mit 40-mm-Enden; 1:500: alle 1,9 m mit 100-mm-Enden." }, "limb-bark"),
  part("buds", { en: "Plump red buds", de: "Pralle rote Knospen" }, "base", 0.2, {
    50: buds(plant, 50, take(tips(plant, twigs[50]), 260, "exposure"), { ...red, prefix: "bud", lengthM: 0.055, widthM: 0.036 }),
  }, { en: "1:50: the plump end buds of the 260 freest shoots, 8 mm in the tree, drawn 55 by 36 mm so that their red reads, shown from bud swell until the leaves are out (resting buds of under 4 mm are below the feature); 1:100 to 1:500: below the printable feature, the red of the twigs carries them.", de: "1:50: die prallen Endknospen der 260 freiesten Triebe, am Baum 8 mm, 55 auf 36 mm gezeichnet, damit ihr Rot lesbar ist, vom Knospenschwellen bis zum Austrieb gezeigt (ruhende Knospen von unter 4 mm liegen unter der druckbaren Grösse); 1:100 bis 1:500: unter der druckbaren Grösse, das Rot der Zweige trägt sie." }),
  part("young-leaves", { en: "Small folded heart-shaped leaves", de: "Kleine gefaltete, herzförmige Blätter" }, "base", 12, {
    200: blossom(plant, 200, take(tips(plant, twigs[200]), 70, "exposure"), { ...young, prefix: "heart", form: "mass", flowerM: 0.1, lengthM: 0.16, widthM: 0.12, hang: 0.3 }),
    500: blossom(plant, 500, take(tips(plant, twigs[500]), 60, "chance", { seed: "leaf" }), { ...young, prefix: "heart", form: "mass", flowerM: 0.3, lengthM: 0.45, widthM: 0.3, hang: 0.3 }),
  }, { en: "1:50 and 1:100: none, the heart leaves of the plant itself unfold small and grow; 1:200: one mass of 16 cm a twig end; 1:500: one mass of 45 cm at up to 60 twig ends.", de: "1:50 und 1:100: keine, die Herzblätter der Pflanze selbst entfalten sich klein und wachsen; 1:200: eine Masse von 16 cm je Zweigende; 1:500: eine Masse von 45 cm an bis zu 60 Zweigenden." }, "leaf-sun"),
  part("bracts", { en: "Strap-shaped wing bracts", de: "Zungenförmige Flügelblätter" }, "base", 8, {
    50: fruit(plant, 50, bractSites, { ...pale, prefix: "bract", form: "keys", sizeM: 0.42, widthM: 0.11, count: 2, stalkM: 0, hang: 0.94, spreadDeg: 16 }),
    100: fruit(plant, 100, hung(100, 110, "bract"), { ...pale, prefix: "bract", form: "keys", sizeM: 0.42, widthM: 0.12, count: 2, stalkM: 0, hang: 0.94, spreadDeg: 16 }),
    200: fruit(plant, 200, hung(200, 70, "bract"), { ...pale, prefix: "bract", form: "mass", sizeM: 0.14, widthM: 0.07, stalkM: 0, hang: 0.7 }),
  }, { en: "1:50: at 260 places of the outer twigs two hanging strap-shaped bracts drawn 42 by 11 cm (5 to 9 cm in the tree), pale over the flowers, dry and tan while the crown is bare; 1:100: two bracts drawn 42 cm at 110 axils; 1:200: one hanging mass of 14 cm at 70 axils; 1:500: below the printable feature, the lighter green of the leaf masses carries the flowering.", de: "1:50: an 260 Stellen der äusseren Zweige zwei hängende, zungenförmige Flügelblätter, 42 auf 11 cm gezeichnet (am Baum 5 bis 9 cm), blass über den Blüten, trocken und lohfarben, solange die Krone kahl ist; 1:100: zwei Flügelblätter, 42 cm gezeichnet, in 110 Achseln; 1:200: eine hängende Masse von 14 cm in 70 Achseln; 1:500: unter der druckbaren Grösse, das hellere Grün der Laubmassen trägt die Blüte." }, "leaf-sun"),
  part("blossoms", { en: "Hanging clusters of flowers, later of round nutlets", de: "Hängende Büschel von Blüten, später von runden Nüsschen" }, "base", 6, {
    50: bunches(plant, below(bractSites, 0.22), { material: "lime-flower", tone: 0.85, prefix: "bloom", seed: "bloom", member: [0.046, 0.046, 0.046], ringM: 0.065, count: 6, lengthM: 0.12, rise: -1, lift: 0, sinkM: 0 }),
    100: bunches(plant, below(hung(100, 110, "bract"), 0.22), { material: "lime-flower", tone: 0.85, prefix: "bloom", seed: "bloom", member: [0.055, 0.055, 0.055], ringM: 0.075, count: 5, lengthM: 0.15, rise: -1, lift: 0, sinkM: 0 }),
  }, { en: "1:50: under each pair of bracts a cluster of six round flowers or nutlets drawn 9 cm (1 cm and 6 mm in the tree); 1:100: five of 11 cm; 1:200 and 1:500: the bracts alone.", de: "1:50: unter jedem Paar Flügelblätter ein Büschel aus sechs runden Blüten oder Nüsschen, 9 cm gezeichnet (am Baum 1 cm und 6 mm); 1:100: fünf von 11 cm; 1:200 und 1:500: nur die Flügelblätter." }, "leaf-sun"),
  part("crown-bracts", { en: "Flowering sprays on the face of the crown", de: "Blühende Triebe auf der Kronenoberfläche" }, "base", 10, {
    200: faceSprays(200, 20, 170, 0.32),
  }, { en: "What makes the lime in flower look lighter: hanging sprays of pale bracts and cream flowers on the outer surface of the leaf masses, where no other mass covers them; shown only while the masses are complete (from the bracts' appearing until the nutlets ripen). 1:50 and 1:100: none, the bracts on the twigs show between the leaves; 1:200: 170 of 32 cm; 1:500: below what reads, the lighter green carries the flowering.", de: "Was die blühende Linde heller macht: hängende Triebe mit blassen Flügelblättern und rahmgelben Blüten auf der Aussenfläche der Laubmassen, wo keine andere Masse sie verdeckt; nur gezeigt, solange die Massen vollständig sind (vom Erscheinen der Flügelblätter bis zur Reife der Nüsschen). 1:50 und 1:100: keine, die Flügelblätter an den Zweigen sind zwischen dem Laub zu sehen; 1:200: 170 mit 32 cm; 1:500: unter dem Lesbaren, das hellere Grün trägt die Blüte." }, "leaf-sun"),
  part("litter", { en: "Fallen yellow leaves under the crown", de: "Abgefallene gelbe Blätter unter der Krone" }, "centre", 14, {
    50: [...strewn(plant, 50, { ...fallen, prefix: "litter", radiusM: 5.2, patches: 80, leaves: 9, leafM: 0.12, widthM: 0.1, spreadM: 0.55 }), ...drifts(plant, { ...fallen, prefix: "drift", radiusM: 5, count: 22, sizeM: 0.9, heightM: 0.05 })],
    100: strewn(plant, 100, { ...fallen, prefix: "litter", radiusM: 5.2, patches: 48, leaves: 8, leafM: 0.18, widthM: 0.15, spreadM: 0.7 }),
    200: litter(plant, 200, { ...fallen, prefix: "litter", radiusM: 4.4, rings: 7, leafM: 0, carpet: true, thicknessM: 0.01 }),
    500: litter(plant, 500, { ...fallen, prefix: "litter", radiusM: 4.6, rings: 1, leafM: 0, carpet: true, thicknessM: 0.02 }),
  }, { en: "1:50: 80 handfuls of hearts strewn without rows and 22 drifts up to 0.9 m across and 5 cm high, which carry the litter in the elevations; 1:100: 48 handfuls; 1:200: seven patches; 1:500: one disc under the crown.", de: "1:50: 80 Handvoll Herzen, ohne Reihen gestreut, und 22 bis 0,9 m breite, 5 cm hohe Laubwehen, die das Falllaub in den Ansichten tragen; 1:100: 48 Handvoll; 1:200: sieben Flecken; 1:500: eine Scheibe unter der Krone." }),
  part("snow", { en: "Snow on the upper side of limbs and branches", de: "Schnee auf der Oberseite von Ästen und Zweigen" }, "centre", 110, {
    50: snow(plant, 50, { ...snowy, prefix: "snow", on: plant.levels[50].wood.filter(aerial), depthM: 0.05, minRadiusM: 0.02 }),
    100: snow(plant, 100, { ...snowy, prefix: "snow", on: plant.levels[100].wood.filter(aerial), depthM: 0.06, minRadiusM: 0.025 }),
    200: snow(plant, 200, { ...snowy, prefix: "snow", on: plant.levels[200].wood.filter(aerial), depthM: 0.07, minRadiusM: 0.03 }),
    500: snow(plant, 500, { ...snowy, prefix: "snow", on: plant.levels[500].wood.filter(aerial), depthM: 0.1, minRadiusM: 0.05 }),
  }, { en: "1:50: a ridge of 5 cm on every limb and branch from 40 mm that rises less than 50 degrees; 1:100: from 50 mm; 1:200: from 60 mm; 1:500: on the limbs from 10 cm.", de: "1:50: ein 5 cm hoher Grat auf jedem Ast und Zweig ab 40 mm, der flacher als 50 Grad steigt; 1:100: ab 50 mm; 1:200: ab 60 mm; 1:500: auf den Ästen ab 10 cm." }),
];

const LEAVES = ["leaves-lower", "leaves-middle", "leaves-upper", "leaf-tufts", "shade-leaves"] as const;
type L = ReturnType<typeof look>;
const scaledBy = (l: L, k: number): L => ({ ...l, size: typeof l.size === "number" ? l.size * k : l.size.map((x) => x * k) });
const crown = (lower: L, middle: L, upper: L, shade: L, tufts: L = middle) => ({ "leaves-lower": scaledBy(lower, FULL), "leaves-middle": scaledBy(middle, FULL), "leaves-upper": scaledBy(upper, FULL), "leaf-tufts": scaledBy(tufts, FULL), "shade-leaves": scaledBy(shade, 1.12), "sprout-leaves": look(0), combs: look(0) });
const all = (l: L) => crown(l, l, l, l);
const wooded = { limbs: look(1), twigs: look(1), "side-twigs": look(1), "dome-twigs": look(1) };
const thinning = [1, 0.95, 0.9, 0.86, 0.86];
const going = [1, 0.9, 0.6, 0.25, 0];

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
    tint("lime-leaf-flowering", { en: "Crown lightened by bracts and flowers", de: "Von Flügelblättern und Blüten aufgehellte Krone" }, "#8da659"),
    tint("lime-leaf-lit", { en: "Leaves in the light", de: "Blätter im Licht" }, "#6d9a48"),
    tint("lime-leaf-late", { en: "Dark late-summer leaves", de: "Dunkles Spätsommerlaub" }, "#476a34"),
    tint("lime-leaf-turning", { en: "Leaves lightening to yellow-green", de: "Zu Gelbgrün aufhellendes Laub" }, "#9cb649"),
    tint("lime-leaf-yellow", { en: "Soft pale-yellow autumn leaves", de: "Weich blassgelbes Herbstlaub" }, "#cdbb55"),
    tint("lime-leaf-gold", { en: "Golden-yellow autumn leaves", de: "Goldgelbes Herbstlaub" }, "#c9a23c"),
    tint("lime-leaf-dry", { en: "Leaves yellowing early in drought", de: "Bei Trockenheit früh vergilbendes Laub" }, "#a5a04f"),
    tint("lime-bract", { en: "Pale yellow-green wing bracts", de: "Blass gelbgrüne Flügelblätter" }, "#c3cc86"),
    tint("lime-bract-dry", { en: "Dried tan bracts with brown nutlets", de: "Trockene, lohfarbene Flügelblätter mit braunen Nüsschen" }, "#b0915c"),
    tint("lime-flower", { en: "Cream-yellow flowers", de: "Rahmgelbe Blüten" }, "#e6dc9c"),
    tint("lime-nutlet", { en: "Round tan nutlets", de: "Runde, lohfarbene Nüsschen" }, "#9a7a48"),
    tint("lime-litter", { en: "Fallen leaves, yellow to brown", de: "Falllaub, gelb bis braun" }, "#b99a48"),
    tint("lime-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "lime-bark": "#6a655d", "lime-bark-young": "#756b60", "lime-twig": "#7a5a45", "lime-wood": "#dccba6", "lime-leaf-sun": "#527c38", "lime-leaf-shade": "#3f6431", "lime-leaf-epicormic": "#5f8a3e" },
  tissues: withStyles(plant, [
    ...dealtTo(plant, "lime-leaf-sun", { en: "Heart leaves", de: "Herzblätter" }, ["leaves-upper", "leaves-middle", "leaf-tufts", "leaves-lower"], { strokes: ["fol-e1-body$", "fol-w1-body$", "fol-w5-body$"] }),
    { id: "shade-leaves", title: { en: "Shade leaf masses", de: "Schattenlaub-Massen" }, materials: ["lime-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "combs", title: { en: "Straight stem, limbs and twigs of the asset, replaced by the arching ones", de: "Gerader Stamm, gerade Äste und Zweige des Assets, durch die bogigen ersetzt" }, materials: ["lime-bark", "lime-bark-young", "lime-twig"], ids: [...COMBS, ...limbs.hidden, "epi-", "fol-epi-"], strokes: shapeIds(authored, (shape) => (shape.material === "lime-bark" || shape.material === "lime-bark-young" || shape.material === "lime-twig") && !shape.id.startsWith("root")), pivot: "base" },
    { id: "sprout-leaves", title: { en: "Leaves of the sprouts at the stem base, left out on the clean stout bole", de: "Laub der Stockausschläge am Stammfuss, am sauberen kräftigen Schaft weggelassen" }, materials: ["lime-leaf-epicormic"], pivot: "centre" },
  ], ["leaves-upper", "leaves-middle", "leaf-tufts", "leaves-lower"]),
  parts,
  stages: [
    stage(plant, "dormant", all(look(0)), { ...wooded, buds: look(1, 0.8, "lime-bud"), bracts: look([0.5, 0.15], 1, "lime-bract-dry"), blossoms: look(0), litter: look([1, 0.1]) }, { en: "A bare dense dome of thin red-brown twigs; plump red buds at their ends; a few tan bracts still hang.", de: "Eine kahle, dichte Kuppel aus dünnen rotbraunen Zweigen; pralle rote Knospen an ihren Enden; einige lohfarbene Flügelblätter hängen noch." }),
    stage(plant, "bud-swell", all(look(0)), { ...wooded, buds: look(1, [0.8, 1.15], ["lime-bud", "lime-bud-burst"]), bracts: look([0.15, 0], 1, "lime-bract-dry"), blossoms: look(0), litter: look([0.1, 0]) }, { en: "Still bare; the buds swell bright red and show green tips.", de: "Noch kahl; die Knospen schwellen leuchtend rot und zeigen grüne Spitzen." }),
    stage(plant, "leaf-out", crown(look([0, 0.3, 0.8, 1], [0.24, 0.3, 0.42, 0.6], ["lime-leaf-young", "lime-leaf-fresh"]), look([0, 0.5, 1, 1], [0.24, 0.3, 0.42, 0.6], ["lime-leaf-young", "lime-leaf-fresh"]), look([0, 0.6, 1, 1], [0.24, 0.3, 0.42, 0.6], ["lime-leaf-young", "lime-leaf-fresh"]), look([0, 0.4, 0.9, 1], [0.24, 0.3, 0.42, 0.6], ["lime-leaf-young", "lime-leaf-fresh"])), { ...wooded, buds: look([1, 0.3, 0], 1.05, "lime-bud-burst"), "young-leaves": look([0, 0.8, 1], [0.35, 1], ["lime-leaf-young", "lime-leaf-fresh"]) }, { en: "Small folded hearts of translucent light green along the twigs.", de: "Kleine gefaltete Herzen in durchscheinendem Hellgrün entlang der Zweige." }),
    stage(plant, "full-leaf", crown(look(1, [0.6, 0.85, 1, 1], ["lime-leaf-fresh", "lime-leaf-sun"]), look(1, [0.6, 0.85, 1, 1], ["lime-leaf-fresh", "lime-leaf-lit"]), look(1, [0.6, 0.85, 1, 1], ["lime-leaf-fresh", "lime-leaf-sun"]), look(1, [0.6, 0.85, 1, 1], ["lime-leaf-fresh", "lime-leaf-shade"])), { limbs: look(1), twigs: look(1), "side-twigs": look(1), "dome-twigs": look([1, 0.5, 0, 0, 0]), "young-leaves": look([1, 0.5, 0, 0, 0, 0, 0, 0, 0], 1, ["lime-leaf-fresh", "lime-leaf-sun"]), bracts: look([0, 0, 0.3, 0.6, 0.8], 1, "lime-bract"), "crown-bracts": look([0, 0, 0, 0, 0, 0.1, 0.3, 0.5, 0.7], 1, "lime-bract") }, { en: "The leaf masses fill out to the authored dense dome; pale bracts with flower buds appear under the leaves.", de: "Die Laubmassen wachsen zur gezeichneten dichten Kuppel aus; unter dem Laub erscheinen blasse Flügelblätter mit Blütenknospen." }),
    stage(plant, "flowering", crown(look(1, 1, ["lime-leaf-sun", "lime-leaf-sun"]), look(1, 1, ["lime-leaf-lit", "lime-leaf-flowering"]), look(1, 1, ["lime-leaf-sun", "lime-leaf-lit"]), look(1, 1, "lime-leaf-shade")), { limbs: look(1), twigs: look(1), "side-twigs": look(1), bracts: look(1, 1, "lime-bract"), blossoms: look([0, 1, 1], [0.85, 1, 1], ["lime-bract", "lime-flower", "lime-flower"]), "crown-bracts": look([0.7, 1, 1, 1], 1, ["lime-bract", "lime-flower", "lime-flower"]) }, { en: "Cream flower clusters under pale bracts all over the crown, which looks lighter.", de: "Rahmgelbe Blütenbüschel unter blassen Flügelblättern über die ganze Krone, die heller wirkt." }),
    stage(plant, "fruit-ripe", crown(look(1, 1, ["lime-leaf-sun", "lime-leaf-late"]), look(1, 1, ["lime-leaf-flowering", "lime-leaf-sun"]), look(1, 1, ["lime-leaf-lit", "lime-leaf-late"]), look(1, 1, ["lime-leaf-shade", "lime-leaf-late"])), { limbs: look(1), twigs: look(1), "side-twigs": look(1), bracts: look(1, 1, ["lime-bract", "lime-bract-dry", "lime-bract-dry"]), blossoms: look(1, [1, 0.8, 0.8], ["lime-flower", "lime-nutlet"]), "crown-bracts": look([1, 0.8], 1, ["lime-flower", "lime-bract-dry", "lime-bract-dry"]) }, { en: "The bracts dry to tan and carry round nutlets; the leaves are dark green.", de: "Die Flügelblätter trocknen lohfarben ein und tragen runde Nüsschen; das Laub ist dunkelgrün." }),
    stage(plant, "autumn-colour", crown(look(1, 1, ["lime-leaf-late", "lime-leaf-turning", "lime-leaf-turning", "lime-leaf-yellow"]), look(1, 1, ["lime-leaf-late", "lime-leaf-turning", "lime-leaf-yellow", "lime-leaf-gold", "lime-leaf-gold"]), look(1, 1, ["lime-leaf-late", "lime-leaf-yellow", "lime-leaf-gold", "lime-leaf-gold"]), look(1, 1, ["lime-leaf-late", "lime-leaf-turning", "lime-leaf-turning", "lime-leaf-yellow"]), look(1, 1, ["lime-leaf-late", "lime-leaf-turning", "lime-leaf-yellow", "lime-leaf-yellow", "lime-leaf-yellow"])), { limbs: look(1), twigs: look(1), "side-twigs": look(1), bracts: look(1, 1, "lime-bract-dry"), blossoms: look([1, 0.4, 0], 0.8, "lime-nutlet"), "crown-bracts": look([0.8, 0.6, 0.4, 0], 1, "lime-bract-dry"), litter: look([0, 0.4]) }, { en: "Soft pale to golden yellow, the top of the crown first; brown nutlet clusters remain.", de: "Weiches Blass- bis Goldgelb, der Wipfel zuerst; braune Fruchtbüschel bleiben hängen." }),
    stage(plant, "leaf-fall", crown(look([1, 1, 0.8, 0.4, 0], thinning, ["lime-leaf-yellow", "lime-leaf-gold"]), look(going, thinning, "lime-leaf-gold"), look([1, 0.7, 0.35, 0.1, 0], thinning, "lime-leaf-gold"), look(going, thinning, ["lime-leaf-yellow", "lime-leaf-gold"]), look([1, 1, 0.85, 0.5, 0], thinning, ["lime-leaf-yellow", "lime-leaf-gold"])), { limbs: look(1), twigs: look(1), "side-twigs": look(1), "dome-twigs": look([0, 0.6, 1]), bracts: look([1, 0.5], 1, "lime-bract-dry"), blossoms: look(0), litter: look([0.4, 1]) }, { en: "Yellow hearts drift down, the crown opens from the top; bracts with nutlets hang into winter.", de: "Gelbe Herzen segeln herab, die Krone lichtet sich vom Wipfel her; Flügelblätter mit Nüsschen hängen in den Winter." }),
  ],
  weather: {
    snow: { tissues: Object.fromEntries(LEAVES.map((id) => [id, { share: 1, size: 1, material: "lime-snow" }])), parts: ["snow"], notes: { en: "Snow ridges on limbs and branches; leaves, where there are any, whiten.", de: "Schneegrate auf Ästen und Zweigen; Laub, wo vorhanden, wird weiss." } },
    drought: { tissues: Object.fromEntries(LEAVES.map((id, i) => [id, { share: [0.8, 0.75, 0.7, 0.7, 0.55][i]!, size: 0.93, material: "lime-leaf-dry" }])), parts: [], notes: { en: "Leaves hang, yellow and are shed early, the inner crown first.", de: "Das Laub hängt, vergilbt und fällt früh, zuerst in der inneren Krone." } },
  },
  swatches: keepSwatches("small-leaved-lime", swatchTable({
    "lime-nutlet": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "mustard-flat"],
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
    "lime-leaf-lit": ["sap-green-pale", "holo", "grass", "white", "teal"],
    "lime-leaf-late": ["sap-green", "visor", "grass", "tone-dark", "teal-flat"],
    "lime-leaf-turning": ["sap-green-pale", "holo", "grass", "tone-light", "mustard"],
    "lime-leaf-yellow": ["yellow-ochre-pale", "cyan", "sunflower", "tone-light", "mustard"],
    "lime-leaf-gold": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "lime-leaf-dry": ["yellow-ochre", "visor", "sunflower", "tone-dark", "mustard-flat"],
    "lime-bract": ["yellow-ochre-pale", "glow", "cream", "white", "cream"],
    "lime-bract-dry": ["burnt-sienna-pale", "hull-lift", "shade", "tone-dark", "mustard-flat"],
    "lime-flower": ["yellow-ochre-pale", "glow", "sunflower", "white", "mustard"],
    "lime-litter": ["yellow-ochre", "hull-lift", "sunflower", "tone-dark", "mustard-flat"],
    "lime-snow": ["shadow-blue", "glow", "cream", "white", "cream"],
  })),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
if (process.env["LOOSE"]) for (const w of plant.levels[50].wood.filter((x) => x.id.startsWith("limb-")).flatMap((x) => loose(plant.levels[50].wood, [{ key: x.id, bone: x.bone, order: 1, path: x.path, radii: x.radii, lengthM: 1 }], 0))) console.log(w, plant.levels[50].wood.find((x) => w.includes(` ${x.id} `))?.bone);
