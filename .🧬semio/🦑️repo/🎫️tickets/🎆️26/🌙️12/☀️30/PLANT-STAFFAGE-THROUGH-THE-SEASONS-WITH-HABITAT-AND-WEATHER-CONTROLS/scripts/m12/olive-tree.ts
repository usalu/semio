/** 🫒️ The seasons of the olive tree (Olea europaea): `node olive-tree.ts [out.json]` writes `🗂️catalog/🌳️vegetation/olive-tree/🍂️season/🔣️.json`.
 *
 * Evergreen and silver all year; pale shoots with opposite leaves at the outside of the crown in spring, cream panicles in the leaf axils, olives that swell green, turn mottled violet and ripen black, some on the ground, and a few yellow old leaves shed with the new growth.
 *
 * @see ../kit/🟦️.ts — the kit
 * @see ../../report-m12.md — sources and decisions
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, blob, blossom, census, cross, facing, fruit, look, mix, mul, outline, part, rad, readPlant, rnd, SCALES, snow, stage, stepped, sway, tint, turn, unit, UP, writeSeason, type Dress, type Scale, type Site, type Vec } from "../kit/🟦️.ts";
import { hanging, hulls, pierce, scatter, siteAt, sphere, swatchTable } from "./common.ts";

const plant = readPlant("olive-tree", { wood: ["olive-bark", "olive-bark-young"], foliage: ["olive-leaf-sun", "olive-leaf-shade"] });
const main = (id: string): boolean => id.endsWith("-m") || id === "tp-cap" || id.startsWith("crown-");

/** 📍️ Places on the outside of the crown: from the centre of every main lobe `each` directions are tried, those that look out of the crown and not steeply down are kept, and each ends where its ray leaves the foliage for good. */
function outside(scale: Scale, key: string, each: number, down = -0.45): Site[] {
  const all = hulls(plant, scale, (s) => s.material === "olive-leaf-sun" || s.material === "olive-leaf-shade");
  const sites: Site[] = [];
  for (const lobe of plant.levels[scale].masses.filter((m) => main(m.id) && m.material === "olive-leaf-sun")) {
    const away = unit([lobe.centre[0] - plant.crown.centre[0], (lobe.centre[1] - plant.crown.centre[1]) * 0.6, lobe.centre[2] - plant.crown.centre[2]]);
    sphere(`${key}/${lobe.id}`, each).forEach((d, i) => {
      if (d[1] < down || d[0] * away[0] + d[1] * away[1] + d[2] * away[2] < 0.15) return;
      const hit = pierce(all, lobe.centre, d);
      if (hit !== undefined) sites.push(siteAt(plant, `${key}/${lobe.id}/${i}`, hit.p, d, hit.hull.bone));
    });
  }
  return sites;
}

/** 🌱️ Shoots with leaves in crossed opposite pairs: one blade stepped a quarter turn and `pitchM` along the shoot, `count` times; one solid a shoot, its first leaves in the crown. */
function sprigs(sites: readonly Site[], dress: Dress, spec: { readonly lengthM: number; readonly widthM: number; readonly count: number; readonly pitchM: number; readonly spreadDeg: number; readonly lift: number }): VolumeSolid[] {
  const blade = outline({ kind: "simple", lengthM: spec.lengthM, widthM: spec.widthM, pointed: 0.7, stalk: 0.06 });
  return sites.map((site, i) => {
    const frame = plant.frames[site.bone]!;
    const axis = unit(add(mix(site.out, UP, spec.lift), [sway(`${site.key}/x`) * 0.2, 0, sway(`${site.key}/z`) * 0.2]));
    const side = turn(unit(cross(axis, Math.abs(axis[1]) < 0.9 ? UP : [1, 0, 0])), axis, rnd(`${site.key}/turn`) * 6.283);
    const lay = turn(axis, cross(axis, side), -rad(spec.spreadDeg + 8 * sway(`${site.key}/spread`)));
    const foot = add(add(site.p, mul(axis, -spec.pitchM * 1.2)), mul(site.out, -0.012));
    const local = (p: Vec): [number, number, number] => [0, 1, 2].map((k) => Math.round(((p[0] - frame.o[0]) * [frame.u, frame.v, frame.w][k]![0] + (p[1] - frame.o[1]) * [frame.u, frame.v, frame.w][k]![1] + (p[2] - frame.o[2]) * [frame.u, frame.v, frame.w][k]![2]) * 1e4) / 1e4) as [number, number, number];
    return { id: `${dress.prefix}-${String(i + 1).padStart(3, "0")}`, bone: site.bone, material: dress.material, role: "body" as const, tone: dress.tone, sheet: true, kind: "extrude" as const, profile: blade, plane: "xy" as const, from: -0.0004, to: 0.0004, transform: { translation: local(foot), rotation: facing(frame, lay, cross(axis, side)) }, repeat: stepped(frame, spec.count, foot, axis, Math.PI / 2 + 0.2 * sway(`${site.key}/step`), spec.pitchM) };
  });
}

const pick = (sites: readonly Site[], share: number, seed: string): Site[] => sites.filter((s) => rnd(`${seed}/${s.key}`) < share);
const young = { material: "olive-leaf-young", tone: 0.74, prefix: "sprig" };
const old = { material: "olive-leaf-old", tone: 0.7, prefix: "old" };
const cream = { material: "olive-flower", tone: 0.9, prefix: "panicle" };
const green = { material: "olive-fruit", tone: 0.45 };
const fallen = { material: "olive-fruit-ripe", tone: 0.15, prefix: "fallen" };
const white = { material: "olive-snow", tone: 0.96, prefix: "snow" };
const at = { 50: outside(50, "o", 64), 100: outside(100, "o", 30), 200: outside(200, "o", 14) };
const drupes = (s: Scale, sites: readonly Site[], prefix: string, count: number): VolumeSolid[] => fruit(plant, s, sites, { ...green, prefix, form: "drupe", sizeM: 0.034, widthM: 0.024, count, stalkM: 0.005, hang: 0.85, spreadDeg: 28 });
const lobes = (s: Scale) => plant.levels[s].masses.filter((m) => main(m.id) && m.material === "olive-leaf-sun");
const limbs = (s: Scale, r: number) => plant.levels[s].wood.filter((w) => !w.id.startsWith("root") && w.id !== "knot" && Math.max(...w.radii) >= r);

const parts = [
  part("new-shoots", { en: "New shoots with pale opposite leaves", de: "Neutriebe mit hellen, gegenständigen Blättern" }, "base", 14, {
    50: sprigs(pick(at[50], 0.42, "sprig"), young, { lengthM: 0.062, widthM: 0.013, count: 6, pitchM: 0.02, spreadDeg: 42, lift: 0.3 }),
    100: sprigs(pick(at[100], 0.45, "sprig"), young, { lengthM: 0.085, widthM: 0.022, count: 4, pitchM: 0.035, spreadDeg: 42, lift: 0.3 }),
    200: pick(at[200], 0.5, "sprig").map((s, i) => blob(plant, s.bone, add(s.p, mul(unit(mix(s.out, UP, 0.3)), 0.04)), unit(mix(s.out, UP, 0.3)), s.axis, [0.1, 0.0225, 0.0225], young, i + 1)),
  }, { en: "1:50: shoots of 10 to 12 cm with three crossed pairs of lanceolate leaves of 62 by 13 mm, at four in ten places on the outside of the crown; 1:100: two pairs of leaves drawn 85 by 22 mm; 1:200: every shoot one spindle of 20 by 4.5 cm; 1:500: the flush shows as the paler colour of the crown.", de: "1:50: Triebe von 10 bis 12 cm mit drei gekreuzten Paaren lanzettlicher Blätter von 62 auf 13 mm, an vier von zehn Stellen der Kronenaussenseite; 1:100: zwei Blattpaare, 85 auf 22 mm gezeichnet; 1:200: jeder Trieb eine Spindel von 20 auf 4,5 cm; 1:500: der Austrieb zeigt sich als hellere Farbe der Krone." }, "leaf-sun"),
  part("panicles", { en: "Panicles of small cream-white flowers", de: "Rispen kleiner cremeweisser Blüten" }, "base", 6, {
    50: hanging(plant, 50, blossom(plant, 50, pick(at[50], 0.42, "panicle"), { ...cream, form: "raceme", flowerM: 0.022, count: 7, lengthM: 0.08, widthM: 0.05, hang: 0.3 })),
    100: blossom(plant, 100, pick(at[100], 0.5, "panicle"), { ...cream, form: "mass", flowerM: 0.02, lengthM: 0.05, widthM: 0.026, hang: 0.3 }),
    200: blossom(plant, 200, pick(at[200], 0.5, "panicle"), { ...cream, form: "mass", flowerM: 0.04, lengthM: 0.085, widthM: 0.045, hang: 0.3 }),
  }, { en: "1:50: a panicle drawn 80 by 50 mm (true 20 to 40 mm) as seven knots of flowers on a spiral, at half of the places on the outside of the crown; 1:100: every panicle one mass of 5 by 2.6 cm; 1:200: fewer masses raised to 8.5 by 4.5 cm; 1:500: panicles of 2 to 4 cm lie below the printable 100 mm.", de: "1:50: eine Rispe, 80 auf 50 mm gezeichnet (wahr 20 bis 40 mm), als sieben Blütenknäuel auf einer Spirale, an der Hälfte der Stellen der Kronenaussenseite; 1:100: jede Rispe eine Masse von 5 auf 2,6 cm; 1:200: weniger Massen, auf 8,5 auf 4,5 cm angehoben; 1:500: Rispen von 2 bis 4 cm liegen unter den druckbaren 100 mm." }, "leaf-sun"),
  part("olives", { en: "Olives on last year's wood", de: "Oliven am vorjährigen Holz" }, "base", 22, {
    50: [...drupes(50, pick(at[50], 0.2, "olive-1"), "olive-single", 1), ...drupes(50, pick(at[50], 0.14, "olive-2"), "olive-pair", 2), ...drupes(50, pick(at[50], 0.07, "olive-3"), "olive-bunch", 3)],
    100: fruit(plant, 100, pick(at[100], 0.4, "olive"), { ...green, prefix: "olive", form: "mass", sizeM: 0.036, widthM: 0.025, stalkM: 0.004, hang: 0.85 }),
    200: fruit(plant, 200, pick(at[200], 0.4, "olive"), { ...green, prefix: "olive", form: "mass", sizeM: 0.06, widthM: 0.045, stalkM: 0.004, hang: 0.85 }),
  }, { en: "1:50: olives drawn 34 by 24 mm (true 23 by 16 mm, which would print as dots of 0.4 mm) hanging singly, in pairs and in threes at four in ten places on the outside of the crown, beside the 42 of the plant; 1:100: a bunch as one mass of 36 by 25 mm; 1:200: fewer, raised to 6 by 4.5 cm; 1:500: below the printable feature, as in the plant.", de: "1:50: Oliven, 34 auf 24 mm gezeichnet (wahre 23 auf 16 mm würden als Punkte von 0,4 mm drucken), einzeln, zu zweit und zu dritt hängend an vier von zehn Stellen der Kronenaussenseite, neben den 42 der Pflanze; 1:100: ein Büschel als eine Masse von 36 auf 25 mm; 1:200: weniger, auf 6 auf 4,5 cm angehoben; 1:500: unter der druckbaren Grösse, wie in der Pflanze." }, "fruit"),
  part("old-leaves", { en: "Yellowed old leaves", de: "Vergilbte Altblätter" }, "base", 1, {
    50: sprigs(pick(at[50], 0.07, "old"), old, { lengthM: 0.06, widthM: 0.013, count: 2, pitchM: 0.012, spreadDeg: 75, lift: -0.3 }),
    100: sprigs(pick(at[100], 0.09, "old"), old, { lengthM: 0.085, widthM: 0.022, count: 2, pitchM: 0.02, spreadDeg: 75, lift: -0.3 }),
  }, { en: "1:50: pairs of yellow leaves of 60 by 13 mm at a few places; 1:100: fewer, drawn 85 by 22 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: Paare gelber Blätter von 60 auf 13 mm an wenigen Stellen; 1:100: weniger, 85 auf 22 mm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }, "leaf-sun"),
  part("fallen-olives", { en: "Olives on the ground", de: "Oliven am Boden" }, "centre", 3, {
    50: scatter(plant, { ...fallen, rings: 16, lengthM: 0.023, widthM: 0.016, thicknessM: 0.016, footM: 0.5, reachM: 3.8, everyM: 0.9 }),
    100: scatter(plant, { ...fallen, rings: 9, lengthM: 0.03, widthM: 0.024, thicknessM: 0.022, footM: 0.5, reachM: 3.8, everyM: 1.1 }),
  }, { en: "1:50: 16 loose arcs of olives of 23 by 16 mm that run out from the root flare under the crown; 1:100: nine arcs, drawn 30 by 24 mm; 1:200 and 1:500: below the printable feature.", de: "1:50: 16 lockere Bögen aus Oliven von 23 auf 16 mm, die vom Stammanlauf unter die Krone hinauslaufen; 1:100: neun Bögen, 30 auf 24 mm gezeichnet; 1:200 und 1:500: unter der druckbaren Grösse." }),
  part("snow", { en: "Snow on the crown and the limbs", de: "Schnee auf Krone und Ästen" }, "centre", 220, {
    50: snow(plant, 50, { ...white, on: limbs(50, 0.03), masses: lobes(50), depthM: 0.05, minRadiusM: 0.03 }),
    100: snow(plant, 100, { ...white, on: limbs(100, 0.04), masses: lobes(100), depthM: 0.06, minRadiusM: 0.04 }),
    200: snow(plant, 200, { ...white, on: limbs(200, 0.06), masses: lobes(200), depthM: 0.08, minRadiusM: 0.06 }),
    500: snow(plant, 500, { ...white, on: [], masses: lobes(500), depthM: 0.12 }),
  }, { en: "1:50: a cap 5 cm proud on every main lobe of the crown and a ridge on limbs from 6 cm; 1:100: 6 cm, limbs from 8 cm; 1:200: 8 cm, limbs from 12 cm; 1:500: caps of 12 cm on the lobes alone.", de: "1:50: eine 5 cm überstehende Haube auf jedem Hauptlappen der Krone und ein Grat auf Ästen ab 6 cm; 1:100: 6 cm, Äste ab 8 cm; 1:200: 8 cm, Äste ab 12 cm; 1:500: nur Hauben von 12 cm auf den Lappen." }),
];

type M = string | readonly [string, string];
const crown = (sun?: M, shade?: M) => ({ "top-leaves": look(1, 1, sun), "sun-leaves": look(1, 1, sun), "shade-leaves": look(1, 1, shade) });
const marks = ["fol-e1", "fol-e2", "fol-w1", "fol-w2", "fol-top"].flatMap((bone) => [`${bone}-arc`, `${bone}-leaf`]);

const season: Season = {
  asset: "olive-tree",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Shoots, panicles, olives and old leaves set where rays from the main lobes leave the authored crown; sizes and colours after descriptions of Olea europaea (sources in the ticket report of modeller m12).", de: "Triebe, Rispen, Oliven und Altblätter dort gesetzt, wo Strahlen aus den Hauptlappen die gezeichnete Krone verlassen; Masse und Farben nach Beschreibungen von Olea europaea (Quellen im Ticketbericht von Modellierer m12)." } },
  poses: { calm: { en: "Calm", de: "Windstille" }, windy: { en: "Breeze", de: "Brise" }, storm: { en: "Storm", de: "Sturm" } },
  summary: { en: "An old, gnarled olive tree (Olea europaea) of 6.9 m with a massive, fissured stem of 0.70 m that forks at 1.4 m into heavy scaffold limbs, and a broad, silvery-green evergreen crown 8.2 m across.", de: "Ein alter, knorriger Ölbaum (Olea europaea) von 6,9 m mit einem mächtigen, rissigen Stamm von 0,70 m, der sich in 1,4 m in schwere Leitäste gabelt, und einer breiten, silbergrünen immergrünen Krone von 8,2 m Durchmesser." },
  materials: [
    tint("olive-leaf-young", { en: "Pale grey-green young olive leaves", de: "Hell graugrüne junge Olivenblätter" }, "#a9b494", { solarAbsorptivity: 0.38 }),
    tint("olive-leaf-flush", { en: "Olive crown lightened by new growth", de: "Vom Austrieb aufgehellte Olivenkrone" }, "#8d9a80", { solarAbsorptivity: 0.4 }),
    tint("olive-leaf-bloom", { en: "Olive crown dusted cream by its flowers", de: "Von ihren Blüten cremefarben überhauchte Olivenkrone" }, "#a3ab8e", { solarAbsorptivity: 0.38 }),
    tint("olive-leaf-silver", { en: "Olive leaves rolled to their silver underside", de: "Zur silbrigen Unterseite eingerollte Olivenblätter" }, "#a8b0a2", { solarAbsorptivity: 0.34 }),
    tint("olive-leaf-old", { en: "Yellowed old olive leaves", de: "Vergilbte alte Olivenblätter" }, "#c1ab58", { solarAbsorptivity: 0.45 }),
    tint("olive-leaf-frost", { en: "Olive leaves bronzed by frost", de: "Vom Frost gebräunte Olivenblätter" }, "#8a8566", { solarAbsorptivity: 0.6 }),
    tint("olive-bud", { en: "Greenish-white flower buds", de: "Grünlich weisse Blütenknospen" }, "#b7c097", { solarAbsorptivity: 0.4 }),
    tint("olive-flower", { en: "Cream-white olive flowers", de: "Cremeweisse Olivenblüten" }, "#e9e3c2", { solarAbsorptivity: 0.3 }),
    tint("olive-flower-spent", { en: "Spent brown olive flowers", de: "Verblühte braune Olivenblüten" }, "#a48f62", { solarAbsorptivity: 0.55 }),
    tint("olive-fruit-turning", { en: "Olives turning red-violet", de: "Rotviolett umfärbende Oliven" }, "#74506a", { solarAbsorptivity: 0.75 }),
    tint("olive-fruit-blush", { en: "Yellow-green olives beginning to mottle", de: "Gelbgrüne Oliven mit ersten Flecken" }, "#8d8c57", { solarAbsorptivity: 0.65 }),
    tint("olive-fruit-ripe", { en: "Purple-black ripe olives", de: "Violettschwarze reife Oliven" }, "#2e2431", { solarAbsorptivity: 0.9 }),
    tint("olive-fruit-dry", { en: "Shrivelled brown olives", de: "Geschrumpfte braune Oliven" }, "#6a5743", { solarAbsorptivity: 0.75 }),
    tint("olive-snow", { en: "Settled snow", de: "Liegender Schnee" }, "#f1f4f6", { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "olive-bark": "#7c766d", "olive-bark-young": "#8e8b82", "olive-twig": "#8f957f", "olive-leaf-sun": "#7f9078", "olive-leaf-shade": "#5c6d59", "olive-fruit": "#7f9a4c", "olive-wood": "#b89c66" },
  tissues: [
    { id: "top-leaves", title: { en: "Lobes of the crown top", de: "Lappen der Kronenspitze" }, materials: ["olive-leaf-sun"], ids: ["tp-", "crown-tp-", "crown-top"], pivot: "centre" },
    { id: "sun-leaves", title: { en: "Sunlit lobes of the flanks", de: "Besonnte Lappen der Flanken" }, materials: ["olive-leaf-sun"], ids: ["up-", "mi-", "lo-", "sk-", "crown-up-", "crown-mi-", "crown-lo-", "crown-sk-"], regions: ["leaf-sun"], strokes: marks, pivot: "centre" },
    { id: "shade-leaves", title: { en: "Shaded core of the crown", de: "Beschatteter Kern der Krone" }, materials: ["olive-leaf-shade"], regions: ["leaf-shade"], pivot: "centre" },
    { id: "fruit", title: { en: "Olives of the plant", de: "Oliven der Pflanze" }, materials: ["olive-fruit"], regions: ["fruit"], pivot: "centre" },
  ],
  parts,
  stages: [
    stage(plant, "winter-rest", { ...crown(), fruit: look([0.6, 0], 1.12, "olive-fruit-ripe") }, { olives: look([0.6, 0], 1.12, "olive-fruit-ripe"), "fallen-olives": look([1, 0.2]), "new-shoots": look([0.25, 0], 1, "olive-leaf-sun") }, { en: "Silver-grey and evergreen; the last black olives are picked or drop.", de: "Silbergrau und immergrün; die letzten schwarzen Oliven werden geerntet oder fallen." }),
    stage(plant, "new-shoots", { ...crown(["olive-leaf-sun", "olive-leaf-flush"]), fruit: look(0) }, { "new-shoots": look([0, 1], [0.5, 1]), panicles: look([0, 0.8], 0.8, "olive-bud"), "old-leaves": look([0, 1]), "fallen-olives": look([0.2, 0]) }, { en: "Pale shoots lengthen at the outside of the crown, closed greenish-white panicles show in the leaf axils, a few old leaves yellow.", de: "Helle Triebe strecken sich an der Aussenseite der Krone, geschlossene grünlich weisse Rispen zeigen sich in den Blattachseln, einige Altblätter vergilben." }),
    stage(plant, "flowering", { ...crown(["olive-leaf-flush", "olive-leaf-bloom"]), fruit: look(0) }, { "new-shoots": look(1, 1, ["olive-leaf-young", "olive-leaf-sun"]), panicles: look([0.8, 1], [0.8, 1], ["olive-bud", "olive-flower"]), "old-leaves": look([1, 0]) }, { en: "The panicles open cream-white all through the silver crown, which they dust pale, while the shoots mature.", de: "Die Rispen öffnen sich cremeweiss in der ganzen silbrigen Krone und überhauchen sie hell, während die Triebe ausreifen." }),
    stage(plant, "fruit-green", { ...crown(["olive-leaf-bloom", "olive-leaf-sun"]), fruit: look([0, 1], [0.6, 1]) }, { "new-shoots": look([1, 0.7], 1, "olive-leaf-sun"), panicles: look([1, 0], [1, 0.7], ["olive-flower", "olive-flower-spent"]), olives: look([0, 1], [0.4, 1]) }, { en: "The spent panicles drop and the olives swell hard and green: the authored plant with more fruit.", de: "Die verblühten Rispen fallen, die Oliven schwellen hart und grün: die gezeichnete Pflanze mit mehr Früchten." }),
    stage(plant, "fruit-turning", { ...crown(), fruit: look(1, [1, 1.12], ["olive-fruit", "olive-fruit-turning"]) }, { "new-shoots": look([0.7, 0.45], 1, "olive-leaf-sun"), olives: look(1, [1, 1.12], ["olive-fruit", "olive-fruit-blush"]) }, { en: "Some olives turn red-violet, others are still yellow-green.", de: "Ein Teil der Oliven färbt rotviolett um, andere sind noch gelbgrün." }),
    stage(plant, "fruit-ripe", { ...crown(), fruit: look([1, 0.6], 1.12, ["olive-fruit-turning", "olive-fruit-ripe"]) }, { "new-shoots": look([0.45, 0.25], 1, "olive-leaf-sun"), olives: look([1, 0.6], 1.12, ["olive-fruit-blush", "olive-fruit-ripe"]), "fallen-olives": look([0, 1]) }, { en: "The olives ripen glossy purple-black; the first lie on the ground.", de: "Die Oliven reifen glänzend violettschwarz; die ersten liegen am Boden." }),
  ],
  weather: {
    snow: { tissues: { "top-leaves": { share: 1, size: 1, material: "olive-snow" }, fruit: { share: 0.8, size: 1 } }, parts: ["snow"], notes: { en: "Rare snow whitens the top of the crown, lies in caps on the lobes below and in ridges on the limbs.", de: "Seltener Schnee macht die Kronenspitze weiss, liegt als Hauben auf den Lappen darunter und als Grate auf den Ästen." } },
    drought: { tissues: { "top-leaves": { share: 1, size: 0.98, material: "olive-leaf-silver" }, "sun-leaves": { share: 1, size: 0.98, material: "olive-leaf-silver" }, "shade-leaves": { share: 1, size: 0.98, material: "olive-leaf-silver" }, fruit: { share: 0.6, size: 0.8, material: "olive-fruit-dry" } }, parts: [], notes: { en: "The leaves roll and show their silver underside; olives shrivel and many drop.", de: "Die Blätter rollen sich ein und zeigen ihre silbrige Unterseite; Oliven schrumpfen, viele fallen." } },
    frost: { tissues: { "top-leaves": { share: 1, size: 1, material: "olive-leaf-frost" }, fruit: { share: 0.5, size: 0.85, material: "olive-fruit-dry" } }, parts: [], notes: { en: "Hard frost bronzes the exposed leaves at the top of the crown; olives shrivel.", de: "Strenger Frost bräunt das ungeschützte Laub an der Kronenspitze; Oliven schrumpfen." } },
  },
  swatches: swatchTable({
    "olive-bark": ["sepia", "hull", "shade", "black", "brown-black"],
    "olive-bark-young": ["burnt-sienna", "hull", "shade", "black", "burnt-orange-flat"],
    "olive-twig": ["burnt-sienna-pale", "hull-lift", "shade", "black", "burnt-orange-flat"],
    "olive-leaf-sun": ["sap-green-pale", "holo", "grass", "white", "cream"],
    "olive-leaf-shade": ["sap-green", "visor", "sky", "black", "teal-flat"],
    "olive-fruit": ["sap-green", "magenta", "shade", "black", "brown-black"],
    "olive-wood": ["yellow-ochre", "hull-lift", "shade", "black", "brown-black"],
    "olive-leaf-young": ["sap-green-pale", "holo", "grass", "white", "cream"],
    "olive-leaf-flush": ["sap-green-pale", "holo", "grass", "white", "mustard-flat"],
    "olive-leaf-bloom": ["yellow-ochre-pale", "holo", "cream", "white", "cream"],
    "olive-leaf-silver": ["shadow-blue", "hull-lift", "sky", "tone-light", "cream"],
    "olive-leaf-old": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "olive-leaf-frost": ["burnt-sienna-pale", "hull", "shade", "tone-dark", "burnt-orange-flat"],
    "olive-bud": ["yellow-ochre-pale", "hull-lift", "cream", "white", "cream"],
    "olive-flower": ["paper", "glow", "cream", "white", "cream"],
    "olive-flower-spent": ["burnt-sienna-pale", "hull", "shade", "tone-light", "mustard-flat"],
    "olive-fruit-turning": ["alizarin", "magenta", "cherry", "tone-dark", "burnt-orange-flat"],
    "olive-fruit-blush": ["yellow-ochre", "cyan", "sunflower", "tone-light", "mustard-flat"],
    "olive-fruit-ripe": ["sepia", "hull-deep", "ink", "black", "brown-black"],
    "olive-fruit-dry": ["burnt-sienna", "hull", "shade", "tone-dark", "brown-black"],
    "olive-snow": ["paper", "glow", "cream", "white", "cream"],
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const s of SCALES) console.log(`1:${s}`, parts.map((p) => `${p.id} ${p.scales[`${s}`].body.length}`).join(", "), "|", census(plant, season, s).map((c) => `${c.stage} ${c.total}`).join(", "));
