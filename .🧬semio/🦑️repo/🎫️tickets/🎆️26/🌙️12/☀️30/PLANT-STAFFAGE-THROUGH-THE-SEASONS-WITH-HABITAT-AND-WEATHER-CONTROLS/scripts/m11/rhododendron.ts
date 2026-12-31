/** 🌺️ The seasons of the rhododendron (Rhododendron ponticum hybrid): `node rhododendron.ts [out.json]` writes `🗂️catalog/🌳️vegetation/rhododendron/🍂️season/🔣️.json`.
 *
 * The asset is drawn in full bloom. The rest of its year hangs on the shoot tips: fat flower buds in a collar of leaves from late summer through winter, swelling and showing colour in spring; after the bloom green seed stalks where the trusses stood and upright light green new leaves below them; yellowing inner leaves in summer. In frost and drought the leaves hang and roll.
 *
 * @see ./skin.ts — places on the surface of the leaf lobes
 * @see ../kit/🟦️.ts — the season kit
 */
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, axisSolid, blob, census, fruit, leaves, look, mul, outline, part, readPlant, rnd, SCALES, square, stage, stepped, sub, sway, tint, unit, UP, writeSeason, type Dress, type Scale, type Vec } from "../kit/🟦️.ts";
import { posy, rosette } from "../r6/lib.ts";
import { mottle, scatter, skinOf, type Skin, type Spot } from "./skin.ts";

import { snowOn } from "../m10/conifer.ts";
const plant = readPlant("rhododendron");
const skins = Object.fromEntries(SCALES.map((s) => [s, plant.levels[s].masses.filter((m) => /^(lobe-(?!core)|dome-)/u.test(m.id)).map((m) => skinOf(plant, s, m.id, 10))])) as Record<Scale, Skin[]>;
const core = Object.fromEntries(SCALES.map((s) => [s, plant.levels[s].masses.filter((m) => m.id === "lobe-core").map((m) => skinOf(plant, s, m.id, 10))])) as Record<Scale, Skin[]>;

/** 🌸️ The shoot tips that flower: the place on the leaf lobes under every truss of the asset, pointing as the truss stands off the dome. */
function trussTips(s: Scale): Spot[] {
  const volume = plant.asset.volumes[`${s}`];
  const trusses = volume.status === "authored" ? volume.body.filter((solid) => solid.material === "rhododendron-flower") : [];
  return trusses.map((truss) => {
    const centre = skinOf(plant, s, truss.id, 4).centre;
    let best: { p: Vec; n: Vec; d: number } | undefined;
    for (const skin of skins[s]) for (const f of skin.facets) {
      const mid = mul(add(add(f.a, f.b), f.c), 1 / 3);
      const d = Math.hypot(...sub(mid, centre));
      if (best === undefined || d < best.d) best = { p: mid, n: f.n, d };
    }
    const out = unit(add(mul(best!.n, 0.55), mul(UP, 0.45)));
    return { key: `tip/${truss.id}`, p: best!.p, axis: out, out, r: 0, bone: truss.bone, order: 1, exposure: 1, n: best!.n, skin: truss.id };
  });
}
/** 🌿️ Further shoot tips over the upper and outer skin of the lobes, which carry leaves and, some of them, buds. */
const leafTips = (s: Scale, count: number, apartM: number): Spot[] => scatter(plant, skins[s], { seed: "tip", count, apartM, lift: 0.45, inside: [...skins[s], ...core[s]], weight: (p, n) => (n[1] < -0.25 ? 0 : 0.45 + 0.55 * mottle(p, 0.8, "tip")) });
/** 🪡️ A place drawn 3 cm into its lobe: the organs root in the leaf mass, whose coarse test mesh lies inside the true ellipsoid. */
const rooted = (spots: readonly Spot[]): Spot[] => spots.map((spot) => ({ ...spot, p: add(spot.p, mul(spot.n, -0.03)) }));
const tipsOf = (s: Scale, extra: number, apartM: number): Spot[] => rooted([...trussTips(s), ...leafTips(s, extra, apartM)]);
const inner = (s: Scale, count: number, apartM: number): Spot[] => rooted(scatter(plant, skins[s], { seed: "old", count, apartM, lift: 0, inside: [...skins[s], ...core[s]], weight: (p, n) => (n[1] > 0.35 ? 0 : 0.4 + 0.6 * mottle(p, 0.7, "old")) }));

/** 🌰️ Fat terminal buds: one pointed body per shoot tip, its foot sunk between the leaves. */
function fatBuds(spots: readonly Spot[], dress: Dress, lengthM: number, widthM: number): VolumeSolid[] {
  return spots.map((spot, i) => {
    const d = unit(add(spot.out, [sway(`${spot.key}/bx`) * 0.18, 0, sway(`${spot.key}/bz`) * 0.18]));
    const size = 0.9 + 0.25 * rnd(`${spot.key}/bud`);
    const foot = add(spot.p, mul(spot.n, -0.008));
    return axisSolid(plant, spot.bone, [foot, add(foot, mul(d, 0.075)), add(foot, mul(d, 0.075 + lengthM * size * 0.45)), add(foot, mul(d, 0.075 + lengthM * size))], [(widthM * size) / 3, (widthM * size) / 2.6, (widthM * size) / 2, (widthM * size) / 5], dress, i + 1);
  });
}

/** 🥀️ Leaves hanging and rolled into tubes about a shoot tip, as hard frost and drought leave them: `count` thin tubes about the plumb line, one solid a tip. */
function rolled(spots: readonly Spot[], dress: Dress, lengthM: number, widthM: number, count: number): VolumeSolid[] {
  return spots.map((spot, i) => {
    const frame = plant.frames[spot.bone]!;
    const side = unit([sway(`${spot.key}/rx`), 0, sway(`${spot.key}/rz`)]);
    const d = unit(add(mul(side, 0.42), [0, -1, 0]));
    const length = lengthM * (0.85 + 0.3 * rnd(`${spot.key}/roll`));
    const tube = axisSolid(plant, spot.bone, [add(spot.p, mul(spot.n, 0.01)), add(add(spot.p, mul(spot.n, 0.01)), mul(d, length))], [widthM / 2, widthM / 2.4], dress, i + 1);
    return { ...tube, repeat: stepped(frame, count, spot.p, UP, (2 * Math.PI) / count) };
  });
}

/** 🌸️ Domed trusses like those of the asset: one lumpy head per shoot tip, its underside sunk between the leaves. */
const domes = (spots: readonly Spot[], dress: Dress, radiusM: number, heightM: number): VolumeSolid[] => spots.map((spot, i) => {
  const size = 0.85 + 0.3 * rnd(`${spot.key}/dome`);
  return posy(plant.frames as never, { id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, bone: spot.bone, material: dress.material, tone: dress.tone }, add(spot.p, mul(spot.n, 0.15)), unit(add(spot.n, mul(UP, 0.12))), radiusM * size, heightM * size, 7, 0.32, 0.12).solid as VolumeSolid;
});

/** 🥚️ One body per place: the coarse stand-in for a tuft. */
const lumps = (spots: readonly Spot[], dress: Dress, lengthM: number, widthM: number): VolumeSolid[] => spots.map((spot, i) => blob(plant, spot.bone, add(spot.p, mul(spot.out, lengthM * 0.3)), spot.out, spot.n, [lengthM / 2, widthM / 2, widthM / 2], dress, i + 1));

const bud = { material: "rhododendron-bud", tone: 0.62 };
const fresh = { material: "rhododendron-leaf-new", tone: 0.76 };
const stalk = { material: "rhododendron-seed", tone: 0.6 };
const yellow = { material: "rhododendron-leaf-yellow", tone: 0.82 };
const limp = { material: "rhododendron-leaf-rolled", tone: 0.4 };
const white = { material: "rhododendron-snow", tone: 0.96 };

const oldLeaf = outline({ kind: "simple", lengthM: 0.15, widthM: 0.048, pointed: 0.35, stalk: 0.1 });

/** 🌱️ The new shoots: a star of upright leaves on a short shoot out of the old whorl. */
const flush = (spots: readonly Spot[], count: number, lengthM: number, widthM: number, thickM: number): VolumeSolid[] => spots.map((spot, i) => rosette(plant.frames as never, { id: `new-${String(i + 1).padStart(3, "0")}`, bone: spot.bone, ...fresh }, add(spot.p, mul(spot.out, 0.11)), spot.out, count, lengthM * (0.85 + 0.3 * rnd(`${spot.key}/flush`)), widthM, { rise: 0.85, droop: 0.05, turn: 6 * rnd(`${spot.key}/flush/turn`), rootM: 0.12 }, thickM).solid as VolumeSolid);

const parts = [
  part("flower-buds", { en: "Fat flower buds at the shoot tips", de: "Dicke Blütenknospen an den Triebenden" }, "base", 1.2, {
    50: fatBuds(tipsOf(50, 90, 0.2), { ...bud, prefix: "bud" }, 0.032, 0.017),
    100: fatBuds(tipsOf(100, 40, 0.32), { ...bud, prefix: "bud" }, 0.042, 0.022),
  }, { en: "1:50: 142 pointed buds of 3.2 cm by 17 mm, one where every truss of the asset stands and 90 on further shoot tips of the upper and outer skin; a size of 1.5 swells them to 5 cm; 1:100: 67 buds drawn 4.2 cm by 22 mm (1.3 times); 1:200 and 1:500: a bud of 1.7 cm lies below the printable 40 mm.", de: "1:50: 142 spitze Knospen von 3,2 cm auf 17 mm, eine an jeder Stelle, an der ein Blütenstand des Assets steht, und 90 an weiteren Triebenden der oberen und äusseren Haut; die Grösse 1,5 lässt sie auf 5 cm schwellen; 1:100: 67 Knospen, 4,2 cm auf 22 mm gezeichnet (1,3-fach); 1:200 und 1:500: eine Knospe von 1,7 cm liegt unter den druckbaren 40 mm." }, "leaf-sun"),
  part("more-trusses", { en: "Trusses on the further shoot tips", de: "Blütenstände an den weiteren Triebenden" }, "base", 3, {
    50: domes(rooted(leafTips(50, 90, 0.2)), { material: "rhododendron-flower-pale", tone: 0.84, prefix: "bloom" }, 0.105, 0.078),
    100: domes(rooted(leafTips(100, 40, 0.32)), { material: "rhododendron-flower-pale", tone: 0.84, prefix: "bloom" }, 0.12, 0.09),
  }, { en: "1:50: a domed truss of 21 cm, like those of the asset, on each of the 90 further shoot tips that carry a flower bud, so that the dome flowers all over; 1:100: 40 trusses of 24 cm; 1:200 and 1:500: the trusses of the asset alone.", de: "1:50: ein gewölbter Blütenstand von 21 cm, wie jene des Assets, an jedem der 90 weiteren Triebenden mit Blütenknospe, sodass die Kuppel überall blüht; 1:100: 40 Stände von 24 cm; 1:200 und 1:500: allein die Stände des Assets." }, "leaf-sun"),
  part("new-leaves", { en: "Upright light green new leaves", de: "Aufrechte hellgrüne neue Blätter" }, "base", 5, {
    50: flush(tipsOf(50, 150, 0.17), 5, 0.12, 0.036, 0.0084),
    100: flush(tipsOf(100, 80, 0.26), 4, 0.17, 0.06, 0.0165),
    200: lumps(tipsOf(200, 50, 0.36), { ...fresh, prefix: "new" }, 0.16, 0.08),
  }, { en: "1:50: 202 shoots of five upright leaves of 12 by 3.6 cm with the true outline, one below every spent truss and 150 on further shoot tips; a size of 0.3 to 1 lets them grow from 4 to 12 cm; 1:100: 107 shoots of four leaves of 17 cm; 1:200: 61 shoot tips as bodies of 16 by 8 cm; 1:500: below the printable feature, the domes lighten instead.", de: "1:50: 202 Triebe aus fünf aufrechten Blättern von 12 auf 3,6 cm mit wahrem Umriss, einer unter jedem verblühten Stand und 150 an weiteren Triebenden; die Grösse 0,3 bis 1 lässt sie von 4 auf 12 cm wachsen; 1:100: 107 Triebe aus vier Blättern von 17 cm; 1:200: 61 Triebspitzen als Körper von 16 auf 8 cm; 1:500: unter der druckbaren Grösse, stattdessen hellen die Kuppeln auf." }, "leaf-sun"),
  part("seed-stalks", { en: "Seed stalks where the trusses stood", de: "Fruchtstiele anstelle der Blütenstände" }, "base", 0.8, {
    50: fruit(plant, 50, tipsOf(50, 90, 0.2), { ...stalk, prefix: "seed", form: "capsule", sizeM: 0.03, widthM: 0.011, count: 8, stalkM: 0.1, hang: 0, spreadDeg: 34 }),
    100: fruit(plant, 100, tipsOf(100, 40, 0.32), { ...stalk, prefix: "seed", form: "mass", sizeM: 0.07, widthM: 0.06, stalkM: 0, hang: 0 }),
  }, { en: "1:50: at every truss of the asset and of the further tips (142) a ring of eight capsules of 3 cm by 11 mm on stalks of 10 cm, spread like the spokes the flowers stood on; 1:100: one body of 7 by 6 cm a truss; 1:200 and 1:500: below the printable feature.", de: "1:50: an jedem Blütenstand des Assets und der weiteren Triebenden (142) ein Kranz aus acht Kapseln von 3 cm auf 11 mm an 10 cm langen Stielen, gespreizt wie die Speichen, auf denen die Blüten standen; 1:100: ein Körper von 7 auf 6 cm je Stand; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("yellow-leaves", { en: "Oldest inner leaves turning yellow", de: "Vergilbende älteste Innenblätter" }, "base", 0.5, {
    50: leaves(plant, 50, inner(50, 64, 0.22), { ...yellow, prefix: "yellow", blade: oldLeaf, count: 2, stepDeg: 140, spreadDeg: 60, droop: 0.65 }),
    100: leaves(plant, 100, inner(100, 34, 0.34), { ...yellow, prefix: "yellow", blade: oldLeaf, count: 2, stepDeg: 140, spreadDeg: 60, droop: 0.65, size: 1.3 }),
  }, { en: "1:50: 64 pairs of hanging leaves of 15 cm low and between the lobes, where the three-year-old leaves sit; 1:100: 34 pairs drawn 19 cm; 1:200 and 1:500: single leaves do not print. The fallen leaves lie under a dome that reaches to 25 cm above the ground and are not drawn.", de: "1:50: 64 Paare hängender Blätter von 15 cm unten und zwischen den Laubballen, wo die dreijährigen Blätter sitzen; 1:100: 34 Paare, 19 cm gezeichnet; 1:200 und 1:500: Einzelblätter sind nicht druckbar. Das Falllaub liegt unter einer Kuppel, die bis 25 cm über den Boden reicht, und wird nicht gezeichnet." }, "leaf-shade"),
  part("rolled-leaves", { en: "Leaves hanging and rolled", de: "Hängende, eingerollte Blätter" }, "base", 0, {
    50: rolled(tipsOf(50, 150, 0.17), { ...limp, prefix: "rolled" }, 0.13, 0.014, 5),
    100: rolled(tipsOf(100, 80, 0.26), { ...limp, prefix: "rolled" }, 0.15, 0.022, 4),
    200: rolled(tipsOf(200, 50, 0.36), { ...limp, prefix: "rolled" }, 0.18, 0.042, 3),
  }, { en: "1:50: at 202 shoot tips five leaves of 13 cm rolled to tubes of 14 mm that hang steeply about the tip; 1:100: 107 tips with four tubes drawn 22 mm; 1:200: 61 tips with three tubes drawn 42 mm; 1:500: the darker colour of the domes alone.", de: "1:50: an 202 Triebenden fünf Blätter von 13 cm, zu 14 mm dicken Röhren gerollt, die steil um die Spitze hängen; 1:100: 107 Spitzen mit vier Röhren, 22 mm gezeichnet; 1:200: 61 Spitzen mit drei Röhren, 42 mm gezeichnet; 1:500: allein die dunklere Farbe der Kuppeln." }, "leaf-sun"),
  part("snow-cap", { en: "Snow on the upper leaf lobes", de: "Schnee auf den oberen Laubballen" }, "centre", 55, Object.fromEntries(SCALES.map((s) => [s, snowOn(plant, s, { ...white, prefix: "snow", depthM: s === 500 ? 0.12 : 0.08, patchM: s === 50 ? 0.42 : s === 100 ? 0.48 : s === 200 ? 0.6 : 1, perM2: s === 500 ? 1.2 : 3.4, maxSlopeDeg: 50, least: 3, most: 300, pick: (solid) => /^(lobe-(?!core)|dome-)/u.test(solid.id) })])), { en: "Overlapping drifts of 42 cm (48, 60, 100 cm at the coarser scales), 8 to 12 cm deep, lying in the skin of the lobes wherever it faces the sky within 50 degrees: lumpy caps on the top lobes and on the shoulders of the side lobes.", de: "Überlappende Wehen von 42 cm (48, 60, 100 cm in den gröberen Massstäben), 8 bis 12 cm hoch, die in der Haut der Laubballen liegen, wo sie bis 50 Grad zum Himmel weist: bucklige Hauben auf den oberen Ballen und auf den Schultern der seitlichen." }),
];

const wood = look(1);
type Green = string | readonly [string, string];
/** 🌗️ The leaves in three greens: between light and shade, in the light, in the shade with the dark inside. */
const leaf = (mid: Green, lit: Green, dim: Green) => ({ foliage: look(1, 1, mid), "foliage-lit": look(1, 1, lit), "foliage-dim": look(1, 1, dim) });
const season: Season = {
  asset: "rhododendron",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Parts set on the leaf lobes of the asset, at the shoot tips its trusses mark and at further tips of the skin, and tuned by eye against descriptions of Rhododendron ponticum through the year (terminal flower buds, new growth below the spent truss, capsules, shedding of the oldest leaves, leaves rolling in frost); sources in the habitat file.", de: "Teile auf den Laubballen des Assets gesetzt, an den Triebenden, die seine Blütenstände bezeichnen, und an weiteren Enden der Haut, und nach Augenmass an Beschreibungen von Rhododendron ponticum im Jahreslauf abgestimmt (endständige Blütenknospen, Austrieb unter dem verblühten Stand, Kapseln, Abwurf der ältesten Blätter, Einrollen bei Frost); Quellen in der Habitatdatei." } },
  poses: { "flowering-calm": { en: "Calm", de: "Windstille" }, "flowering-breeze": { en: "Breeze", de: "Brise" }, storm: { en: "Gale", de: "Sturm" } },
  summary: { en: "A mature evergreen rhododendron (Rhododendron ponticum hybrid) grown as a dense dome 3 m high and 3.5 m wide on nine crooked stems; leathery dark leaves clothe it to 25 cm above the ground.", de: "Ein ausgewachsener immergrüner Rhododendron (Rhododendron-ponticum-Hybride) als dichte Kuppel von 3 m Höhe und 3,5 m Breite auf neun krummen Stämmen; ledrige dunkle Blätter bekleiden ihn bis 25 cm über dem Boden." },
  materials: [
    tint("rhododendron-leaf-light", { en: "Leathery leaf in the light", de: "Ledriges Blatt im Licht" }, "#5f8a49"),
    tint("rhododendron-leaf-deep", { en: "Leaf in the shade", de: "Blatt im Schatten" }, "#21361f"),
    tint("rhododendron-flower-pale", { en: "Paler mauve-pink flowers", de: "Hellere lilarosa Blüten" }, "#d3a9cf"),
    tint("rhododendron-leaf-new", { en: "Light green new leaves", de: "Hellgrüne neue Blätter" }, "#9bb85c"),
    tint("rhododendron-leaf-flush", { en: "Dome lightened by new growth", de: "Vom Austrieb aufgehellte Kuppel" }, "#4c6c35"),
    tint("rhododendron-leaf-yellow", { en: "Yellow oldest leaves", de: "Gelbe älteste Blätter" }, "#c9b34e"),
    tint("rhododendron-leaf-winter", { en: "Dull dark winter leaves", de: "Stumpfes dunkles Winterlaub" }, "#2f452b"),
    tint("rhododendron-leaf-rolled", { en: "Hanging leaves rolled to tubes, showing their pale underside", de: "Hängende, zu Röhren gerollte Blätter mit blasser Unterseite" }, "#5b6b45"),
    tint("rhododendron-leaf-dry", { en: "Dull, limp leaves in drought", de: "Stumpfes, schlaffes Laub bei Trockenheit" }, "#59673a"),
    tint("rhododendron-bud", { en: "Green-brown bud scales", de: "Grünbraune Knospenschuppen" }, "#8b8a57"),
    tint("rhododendron-bud-colour", { en: "Bud tips showing purple-pink", de: "Knospenspitzen mit Purpurrosa" }, "#a9668f"),
    tint("rhododendron-flower-spent", { en: "Limp, browning spent flowers", de: "Schlaffe, bräunende verblühte Blüten" }, "#9a7868"),
    tint("rhododendron-frostbitten", { en: "Flowers browned by late frost", de: "Vom Spätfrost gebräunte Blüten" }, "#8a6a4d"),
    tint("rhododendron-seed", { en: "Sticky green seed stalks", de: "Klebrige grüne Fruchtstiele" }, "#829a54"),
    tint("rhododendron-capsule", { en: "Dry brown capsules", de: "Trockene braune Kapseln" }, "#6e5339"),
    tint("rhododendron-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "rhododendron-bark": "#6a5848", "rhododendron-wood": "#c8ac84", "rhododendron-leaf-sun": "#355a2e", "rhododendron-leaf-shade": "#263f25", "rhododendron-flower": "#b885b4" },
  tissues: [
    { id: "foliage", title: { en: "Whorls of leaves", de: "Blattquirle" }, materials: ["rhododendron-leaf-sun"], ids: ["whorl-mid"], pivot: "base" },
    { id: "foliage-lit", title: { en: "Whorls in the light", de: "Quirle im Licht" }, materials: ["rhododendron-leaf-sun"], ids: ["whorl-lit"], pivot: "base" },
    { id: "foliage-dim", title: { en: "Whorls in the shade and the inside of the dome", de: "Quirle im Schatten und das Innere der Kuppel" }, materials: ["rhododendron-leaf-sun", "rhododendron-leaf-shade"], ids: ["whorl-dim", "lobe-", "dome-"], pivot: "centre" },
    { id: "trusses", title: { en: "Flower trusses", de: "Blütenstände" }, materials: ["rhododendron-flower"], regions: ["flowers"], pivot: "centre" },
    { id: "wood", title: { en: "Stems and root collar", de: "Stämme und Wurzelhals" }, materials: ["rhododendron-bark"], regions: ["stem-bark"], pivot: "base" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { ...leaf(["rhododendron-leaf-sun", "rhododendron-leaf-winter"], ["rhododendron-leaf-light", "rhododendron-leaf-sun"], "rhododendron-leaf-deep"), trusses: look(0), wood }, { "flower-buds": look(1), "seed-stalks": look([0.5, 0.3], 1, "rhododendron-capsule") }, { en: "A dark dome with a fat green-brown bud on every flowering shoot tip; a few dry capsules remain.", de: "Eine dunkle Kuppel mit einer dicken grünbraunen Knospe an jedem blühfähigen Triebende; einige trockene Kapseln bleiben." }),
    stage(plant, "bud-swell", { ...leaf(["rhododendron-leaf-winter", "rhododendron-leaf-sun"], ["rhododendron-leaf-sun", "rhododendron-leaf-light"], "rhododendron-leaf-deep"), trusses: look(0), wood }, { "flower-buds": look(1, [1, 1.5], ["rhododendron-bud", "rhododendron-bud-colour"]), "seed-stalks": look([0.3, 0.1], 1, "rhododendron-capsule") }, { en: "The buds swell to 4 to 5 cm and their tips show purple-pink.", de: "Die Knospen schwellen auf 4 bis 5 cm, ihre Spitzen zeigen Purpurrosa." }),
    stage(plant, "flowering", { ...leaf("rhododendron-leaf-sun", "rhododendron-leaf-light", "rhododendron-leaf-deep"), trusses: look([0.3, 0.85, 1, 1], [0.7, 1, 1, 1]), wood }, { "flower-buds": look([1, 0.3, 0, 0], 1.5, "rhododendron-bud-colour"), "more-trusses": look([0.2, 0.8, 1, 1], [0.7, 1, 1, 1]) }, { en: "The authored shrub: the buds open one after the other into domed mauve-pink trusses.", de: "Der gezeichnete Strauch: die Knospen öffnen sich nach und nach zu gewölbten lilarosa Ständen." }),
    stage(plant, "new-shoots", { ...leaf(["rhododendron-leaf-sun", "rhododendron-leaf-flush"], "rhododendron-leaf-light", ["rhododendron-leaf-deep", "rhododendron-leaf-shade"]), trusses: look([1, 0], [1, 0.7], ["rhododendron-flower", "rhododendron-flower-spent"]), wood }, { "more-trusses": look([1, 0], [1, 0.7], ["rhododendron-flower", "rhododendron-flower-spent"]), "seed-stalks": look([0.2, 1], [0.6, 1]), "new-leaves": look([0.3, 1], [0.3, 1]) }, { en: "The trusses wilt to sticky green seed stalks; upright light green leaves push from below them.", de: "Die Stände welken zu klebrigen grünen Fruchtstielen; darunter schieben sich aufrechte hellgrüne Blätter hervor." }),
    stage(plant, "old-leaf-shed", { ...leaf(["rhododendron-leaf-flush", "rhododendron-leaf-sun"], "rhododendron-leaf-light", "rhododendron-leaf-shade"), trusses: look(0), wood }, { "seed-stalks": look(1, 1, ["rhododendron-seed", "rhododendron-capsule"]), "new-leaves": look([1, 0.5], 1, ["rhododendron-leaf-new", "rhododendron-leaf-sun"]), "yellow-leaves": look([0.2, 1]) }, { en: "The new leaves darken; the oldest inner leaves turn yellow and drop, the capsules brown.", de: "Das neue Laub dunkelt nach; die ältesten Innenblätter vergilben und fallen, die Kapseln werden braun." }),
    stage(plant, "summer-bud-set", { ...leaf("rhododendron-leaf-sun", "rhododendron-leaf-light", "rhododendron-leaf-deep"), trusses: look(0), wood }, { "seed-stalks": look([1, 0.5], 1, "rhododendron-capsule"), "new-leaves": look([0.5, 0], 1, "rhododendron-leaf-sun"), "yellow-leaves": look([1, 0]), "flower-buds": look([0.3, 1], [0.45, 1]) }, { en: "An even dark dome; next year's flower buds fatten at the tips beside the dry brown capsules.", de: "Eine gleichmäßig dunkle Kuppel; an den Spitzen werden die Blütenknospen fürs nächste Jahr dick, daneben die trockenen braunen Kapseln." }),
  ],
  weather: {
    snow: { tissues: { trusses: { share: 1, size: 0.9, material: "rhododendron-frostbitten" } }, parts: ["snow-cap"], notes: { en: "Snow caps the top lobes; open flowers collapse and brown under it.", de: "Schnee liegt als Haube auf den oberen Ballen; offene Blüten fallen darunter zusammen und bräunen." } },
    drought: { tissues: { foliage: { share: 1, size: 1, material: "rhododendron-leaf-dry" }, "foliage-lit": { share: 1, size: 1, material: "rhododendron-leaf-dry" }, "foliage-dim": { share: 1, size: 1, material: "rhododendron-leaf-winter" }, trusses: { share: 0.7, size: 0.85, material: "rhododendron-flower-spent" } }, parts: ["rolled-leaves"], notes: { en: "The leaves hang limp and roll; flowers wilt early.", de: "Die Blätter hängen schlaff und rollen sich ein; Blüten welken vorzeitig." } },
    frost: { tissues: { foliage: { share: 1, size: 1, material: "rhododendron-leaf-winter" }, "foliage-lit": { share: 1, size: 1, material: "rhododendron-leaf-winter" }, "foliage-dim": { share: 1, size: 1, material: "rhododendron-leaf-winter" }, trusses: { share: 1, size: 0.8, material: "rhododendron-frostbitten" } }, parts: ["rolled-leaves"], notes: { en: "In frost the leaves hang and roll into tubes; a late frost browns the open flowers.", de: "Bei Frost hängen die Blätter und rollen sich zu Röhren; Spätfrost bräunt die offenen Blüten." } },
  },
  swatches: {
    goofy: { "rhododendron-leaf-light": "grass", "rhododendron-leaf-deep": "grass", "rhododendron-flower-pale": "cherry", "rhododendron-leaf-new": "sunflower", "rhododendron-leaf-flush": "grass", "rhododendron-leaf-yellow": "sunflower", "rhododendron-leaf-winter": "grass", "rhododendron-leaf-rolled": "sky", "rhododendron-leaf-dry": "sunflower", "rhododendron-bud": "cream", "rhododendron-bud-colour": "cherry", "rhododendron-flower-spent": "shade", "rhododendron-frostbitten": "shade", "rhododendron-seed": "grass", "rhododendron-capsule": "shade", "rhododendron-snow": "cream" },
    aquarell: { "rhododendron-leaf-light": "sap-green-pale", "rhododendron-leaf-deep": "neutral-tint", "rhododendron-flower-pale": "alizarin-pale", "rhododendron-leaf-new": "sap-green-pale", "rhododendron-leaf-flush": "sap-green", "rhododendron-leaf-yellow": "yellow-ochre-pale", "rhododendron-leaf-winter": "sap-green", "rhododendron-leaf-rolled": "neutral-tint-pale", "rhododendron-leaf-dry": "yellow-ochre", "rhododendron-bud": "yellow-ochre", "rhododendron-bud-colour": "alizarin", "rhododendron-flower-spent": "burnt-sienna-pale", "rhododendron-frostbitten": "burnt-sienna", "rhododendron-seed": "sap-green-pale", "rhododendron-capsule": "sepia", "rhododendron-snow": "paper" },
    manga: { "rhododendron-leaf-light": "white", "rhododendron-leaf-deep": "black", "rhododendron-flower-pale": "white", "rhododendron-leaf-new": "white", "rhododendron-leaf-flush": "tone-light", "rhododendron-leaf-yellow": "white", "rhododendron-leaf-winter": "black", "rhododendron-leaf-rolled": "tone-dark", "rhododendron-leaf-dry": "tone-light", "rhododendron-bud": "tone-light", "rhododendron-bud-colour": "white", "rhododendron-flower-spent": "tone-dark", "rhododendron-frostbitten": "tone-dark", "rhododendron-seed": "tone-light", "rhododendron-capsule": "black", "rhododendron-snow": "white" },
    futuristic: { "rhododendron-leaf-light": "cyan", "rhododendron-leaf-deep": "hull-deep", "rhododendron-flower-pale": "magenta", "rhododendron-leaf-new": "cyan", "rhododendron-leaf-flush": "holo", "rhododendron-leaf-yellow": "glow", "rhododendron-leaf-winter": "visor", "rhododendron-leaf-rolled": "hull-lift", "rhododendron-leaf-dry": "hull-lift", "rhododendron-bud": "holo", "rhododendron-bud-colour": "magenta", "rhododendron-flower-spent": "hull", "rhododendron-frostbitten": "hull", "rhododendron-seed": "cyan", "rhododendron-capsule": "hull-deep", "rhododendron-snow": "glow" },
    retro: { "rhododendron-leaf-light": "mustard-flat", "rhododendron-leaf-deep": "teal-flat", "rhododendron-flower-pale": "burnt-orange-flat", "rhododendron-leaf-new": "mustard-flat", "rhododendron-leaf-flush": "teal-flat", "rhododendron-leaf-yellow": "mustard-flat", "rhododendron-leaf-winter": "teal", "rhododendron-leaf-rolled": "teal", "rhododendron-leaf-dry": "mustard", "rhododendron-bud": "mustard", "rhododendron-bud-colour": "burnt-orange-flat", "rhododendron-flower-spent": "burnt-orange", "rhododendron-frostbitten": "brown-black", "rhododendron-seed": "mustard", "rhododendron-capsule": "brown-black", "rhododendron-snow": "cream" },
  },
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
