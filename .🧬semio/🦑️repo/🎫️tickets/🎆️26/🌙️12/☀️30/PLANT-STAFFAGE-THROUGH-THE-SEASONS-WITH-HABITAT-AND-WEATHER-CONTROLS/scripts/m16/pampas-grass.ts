/** 🌾️ The seasons of pampas grass (Cortaderia selloana): winter tussock, cut-back and regrowth, the fountain, bolting culms with sheathed panicles, silver plumes, ripening.
 *
 * `node pampas-grass.ts [out.json]` writes the season file (default: the catalog).
 *
 * @see ./grass.ts — the swept solids
 * @see ../kit/🟦️.ts — the season kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { UP, add, blob, census, look, mul, part, readPlant, rnd, sub, tint, unit, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { arch, between, blade, bodyOf, compass, pointsOf, solidOf, spineOf, sweep, round, swatchesOf, t } from "./grass.ts";
import { shootsOn, skinOf, tapering } from "../r9b/grass.ts";

const plant = readPlant("pampas-grass", { wood: ["pampas-culm"], foliage: ["pampas-blade"] });
const CULMS = [1, 2, 3, 4, 5, 6, 7, 8];
const calendar = JSON.parse((await import("node:fs")).readFileSync(`${plant.folder}/🌱️habitat/🔣️.json`, "utf8")).habitat.calendar as { id: string; title: { en: string; de: string } }[];

//#region 🍂️ Old blades
const mat = skinOf(plant, bodyOf(plant, 50).find((solid) => solid.id === "crown")!);
/** 🟫️ The combed winter remains: brown old blades cut back to 15 to 35 cm, flat and blunt, the outer ones bent over the rim of the crown. */
function oldTussock(scale: Scale): VolumeSolid[] {
  const wear = { material: "pampas-thatch", tone: 0.42 };
  if (scale === 500) return [blob(plant, "root-plate", [0, 0.24, 0], UP, [1, 0, 0], [0.26, 0.42, 0.4], { ...wear, prefix: "thatch" }, 1)];
  const [count, width] = scale === 50 ? [84, 0.0145] : scale === 100 ? [40, 0.028] : [18, 0.06];
  return Array.from({ length: count }, (_, i) => {
    const key = `thatch/${scale}/${i}`;
    const azimuth = i * 2.39996 + between(`${key}/a`, -0.3, 0.3);
    const ring = Math.sqrt((i + 0.5) / count);
    const at = mul(compass(azimuth), 0.03 + 0.25 * ring);
    const foot: Vec = [at[0], mat(at[0], at[2]) - 0.004, at[2]];
    const lean = 0.08 + 0.72 * ring + between(`${key}/lean`, -0.12, 0.12);
    const dir = unit(add(mul(UP, Math.cos(lean)), mul(compass(azimuth + between(`${key}/yaw`, -0.4, 0.4)), Math.sin(lean))));
    const path = arch(foot, dir, between(`${key}/len`, 0.14, 0.34), 7, (s) => (0.3 + 1.6 * ring) * (0.4 + 1.6 * s), (s) => between(`${key}/swing`, -1.6, 1.6) * (0.3 + 1.4 * s), 0.02);
    return tapering(plant, `thatch-${String(i + 1).padStart(3, "0")}`, path, width * between(`${key}/w`, 0.75, 1.15), wear, 0.45);
  });
}

/** 🌾️ Dead outer blades of autumn and winter: straw-coloured, long, arching out of the crown rim and hanging to the ground as a skirt. */
function strawSkirt(scale: Scale): VolumeSolid[] {
  const wear = { material: "pampas-straw", tone: 0.66 };
  const [count, width] = scale === 50 ? [46, 0.009] : scale === 100 ? [26, 0.019] : scale === 200 ? [12, 0.04] : [5, 0.1];
  return Array.from({ length: count }, (_, i) => {
    const key = `straw/${scale}/${i}`;
    const azimuth = i * 2.39996 + 1.1 + between(`${key}/a`, -0.2, 0.2);
    const foot = add(mul(compass(azimuth), between(`${key}/r`, 0.2, 0.31)), [0, 0.035, 0]);
    const lean = between(`${key}/lean`, 0.7, 1.2);
    const dir = unit(add(mul(UP, Math.cos(lean)), mul(compass(azimuth + between(`${key}/yaw`, -0.2, 0.2)), Math.sin(lean))));
    const length = between(`${key}/len`, 0.7, 1.25);
    const kink = between(`${key}/kink`, 0.3, 0.6);
    const path = arch(foot, dir, length, scale === 500 ? 6 : 11, (s) => 0.9 + 3 * Math.exp(-(((s - kink) / 0.22) ** 2)), (s) => between(`${key}/swing`, -1.2, 1.2) * s, 0.006, 0.1);
    return blade(plant, "root-plate", `straw-${String(i + 1).padStart(3, "0")}`, path, (s) => width * (s < 0.1 ? 0.7 + 3 * s : 1 - 0.85 * ((s - 0.1) / 0.9) ** 1.6), scale === 500 ? 0.004 : 0.0016, wear, 0.1);
  });
}
//#endregion

//#region 🌱️ Regrowth
/** 🌱️ The new blades of spring: fresh grey-green tufts, narrow and pointed, nearly upright, 30 to 65 cm, out of the middle of the cut tussock. */
const shoots = (scale: Scale): VolumeSolid[] => shootsOn(plant, mat, { key: `shoot/${scale}`, radiusM: 0.23, lengthM: [0.4, 0.74], leanAt: (ring) => 0.05 + 0.42 * ring, bend: 3, ...(scale === 50 ? { count: 40, blades: 4, widthM: 0.019 } : scale === 100 ? { count: 15, blades: 3, widthM: 0.03 } : scale === 200 ? { count: 8, blades: 2, widthM: 0.055 } : { count: 4, blades: 1, widthM: 0.13 }) }, { material: "pampas-blade-young", tone: 0.56 });
//#endregion

//#region 🪶️ Panicles
/** 🪶️ The young panicle of every culm, still narrow and half in its sheath, on the upper culm bone with a core down the culm so that it rises with it: 30 to 45 cm long, each with its own length and lean. */
function spears(scale: Scale): VolumeSolid[] {
  const body = bodyOf(plant, scale);
  return CULMS.flatMap((k) => {
    const upper = body.find((solid) => solid.id === `culm-${k}b`);
    if (upper === undefined) return [];
    const spine = spineOf(plant, upper, 8);
    const frame = plant.frames[`plume-${k}`]!;
    const top = spine[spine.length - 1]!;
    const length = [0.42, 0.36, 0.45, 0.33, 0.38, 0.31, 0.4, 0.35][k - 1]!;
    const girth = (scale === 50 ? 0.021 : scale === 100 ? 0.026 : scale === 200 ? 0.034 : 0.06) * (0.85 + 0.3 * rnd(`spear/${k}/girth`));
    const dir = unit(add(frame.u as Vec, mul(unit(sub(top, spine[spine.length - 2]!)), 0.6)));
    const tip = arch(top, dir, length, 6, (s) => 0.5 * s, () => between(`spear/${k}/swing`, -0.3, 0.3));
    const path = [...spine, ...tip.slice(1)];
    const cut = spine.length - 1;
    const radius = (i: number): number => {
      if (i === 0) return 0.0003;
      if (i <= cut) return 0.0026;
      const s = (i - cut) / (path.length - 1 - cut);
      return Math.max(0.0015, girth * Math.sin(Math.PI * Math.min(1, s * 1.08)) ** 0.7 * (1 - 0.35 * s));
    };
    return [solidOf(plant, `culm-${k}b`, `spear-${k}`, sweep(path, (i) => round(radius(i), 8)), { material: "pampas-plume-young", tone: 0.7, role: "detail", slender: scale === 500 })];
  });
}
//#endregion

//#region ❄️ Snow
/** ❄️ Snow on the crown: flat lumps on the mat of old sheaths and between the stubs. */
function snowCrown(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-crown" };
  if (scale === 500) return [blob(plant, "root-plate", [0, 0.15, 0], [1, 0, 0], UP, [0.3, 0.06, 0.3], dress, 1)];
  const lumps: [number, number, number, number][] = [[0, 0, 0.17, 0.05], [0.19, 0.5, 0.13, 0.04], [0.2, 2.5, 0.14, 0.045], [0.22, 4.4, 0.12, 0.04], [0.1, 3.5, 0.1, 0.05]];
  return lumps.slice(0, scale === 200 ? 3 : 5).map(([r, a, size, depth], i) => blob(plant, "root-plate", add(mul(compass(a), r), [0, 0.13 + depth * 0.5, 0]), compass(a + 0.7), UP, [size * 1.2, depth, size], dress, i + 1));
}

/** ❄️ Snow on the fountain: a patch on the crest of the highest arching blades, lying along each blade. */
function snowBlades(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-blade" };
  const [count, along, depth, across] = scale === 50 ? [18, 0.1, 0.016, 0.034] : scale === 100 ? [12, 0.14, 0.024, 0.05] : scale === 200 ? [8, 0.2, 0.04, 0.085] : [4, 0.3, 0.08, 0.2];
  const crests = bodyOf(plant, scale)
    .filter((solid) => /^blade-(lit|mid)/.test(solid.id))
    .map((solid) => {
      const points = pointsOf(plant, solid);
      const top = points.reduce((best, p) => (p[1] > best[1] ? p : best));
      const near = points.filter((p) => Math.hypot(p[0] - top[0], p[1] - top[1], p[2] - top[2]) < along * 1.5 && p !== top);
      const far = near.reduce((best, p) => (Math.hypot(p[0] - top[0], p[2] - top[2]) > Math.hypot(best[0] - top[0], best[2] - top[2]) ? p : best), near[0] ?? add(top, [0.1, 0, 0]));
      return { solid, top, dir: unit([far[0] - top[0], (far[1] - top[1]) * 0.5, far[2] - top[2]]) };
    })
    .filter((crest) => crest.top[1] > 0.75)
    .sort((a, b) => b.top[1] - a.top[1]);
  const chosen: typeof crests = [];
  for (const crest of crests) {
    if (chosen.length >= count) break;
    if (chosen.every((other) => Math.hypot(other.top[0] - crest.top[0], other.top[2] - crest.top[2]) > along * 1.6)) chosen.push(crest);
  }
  return chosen.map((crest, i) => blob(plant, crest.solid.bone, add(crest.top, [0, depth * 0.55, 0]), crest.dir, UP, [along * (0.8 + 0.4 * rnd(`snow/${scale}/${i}`)), depth, across], dress, i + 1));
}
//#endregion

const SCALES: readonly Scale[] = [50, 100, 200, 500];
const each = (make: (scale: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((scale) => [scale, make(scale)]));
const numbered = (prefix: string): string[] => CULMS.map((k) => `${prefix}${k}`);

const stage = (id: string, tissues: StageBody["tissues"], parts: StageBody["parts"], en: string, de: string): StageBody => ({ stage: id, title: calendar.find((c) => c.id === id)!.title, tissues: { ...tissues, "old-stubs": look(id === "spring-regrowth" ? 0 : 1) }, parts, notes: t(en, de) });
const gone = look(0, 0);
type Paint = string | readonly string[];
/** 🌗️ The fountain in three tones: between light and shade, in the light, in the shade. */
const fountain = (share: number | readonly number[], mid: Paint, lit: Paint, dim: Paint) => ({ blades: look(share as never, 1, mid as never), "blades-lit": look(share as never, 1, lit as never), "blades-dim": look(share as never, 1, dim as never) });

const season: Season = {
  asset: "pampas-grass",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: t("Seasons of Cortaderia selloana after the habitat calendar; colours after the stage descriptions of the calendar and the NC State Extension plant toolbox it cites (grey-green blades, silvery-white plumes ageing to buff).", "Jahreslauf von Cortaderia selloana nach dem Habitatkalender; Farben nach den Stadienbeschreibungen des Kalenders und der dort zitierten NC State Extension (graugrüne Blätter, silberweiße, beige alternde Wedel).") },
  poses: { calm: t("Calm", "Windstill"), windy: t("Fresh breeze", "Frische Brise"), storm: t("Gale", "Sturm") },
  summary: t("A tussock of pampas grass (Cortaderia selloana) 2.5 m tall in flower, 2.2 m wide and 2 m deep: a broad crown of old leaf bases, a dense fountain of long, narrow, sharp-edged arching blades and, from late summer, eight stout culms with dense, upright plumes 60 cm long.", "Ein Horst Pampasgras (Cortaderia selloana), blühend 2,5 m hoch, 2,2 m breit und 2 m tief: eine breite Basis aus alten Blattscheiden, eine dichte Fontäne langer, schmaler, scharfkantiger, überhängender Blätter und ab dem Spätsommer acht kräftige Halme mit dichten, aufrechten, 60 cm langen Wedeln."),
  materials: [
    tint("pampas-blade-young", t("Young pampas blades", "Junge Pampasgras-Blätter"), "#93a57a"),
    tint("pampas-blade-silver", t("Grey-green blades in the light", "Graugrüne Blätter im Licht"), "#a3b190"),
    tint("pampas-blade-deep", t("Blades in the shade", "Blätter im Schatten"), "#566849"),
    tint("pampas-blade-autumn", t("Autumn pampas blades", "Herbstliche Pampasgras-Blätter"), "#8b9069"),
    tint("pampas-blade-winter", t("Greyed winter blades", "Vergraute Winterblätter"), "#94937b"),
    tint("pampas-blade-dry", t("Rolled dry blades", "Eingerollte trockene Blätter"), "#a29f78"),
    tint("pampas-blade-frosted", t("Frost-browned blades", "Frostbraune Blätter"), "#a3906c"),
    tint("pampas-straw", t("Straw-coloured dead blades", "Strohfarbene tote Blätter"), "#c3ad7c"),
    tint("pampas-thatch", t("Brown old blades", "Braune alte Blätter"), "#a58d63"),
    tint("pampas-culm-straw", t("Dry straw culm", "Trockener Strohhalm"), "#c8b584", { emissivity: 0.9 }),
    tint("pampas-plume-young", t("Young panicle, pinkish silver", "Junge Rispe, rosa-silbern"), "#cfbbb6", { emissivity: 0.9 }),
    tint("pampas-plume-ripe", t("Ripe plume, cream to buff", "Reifer Wedel, creme bis beige"), "#dccca8", { emissivity: 0.9 }),
    tint("pampas-plume-weathered", t("Weathered plume", "Verwitterter Wedel"), "#b8aa8f", { emissivity: 0.9 }),
    tint("snow", t("Snow", "Schnee"), "#f2f5f7", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
    tint("pampas-blade-snowed", t("Snow-dusted blades", "Verschneite Blätter"), "#cdd3cb"),
  ],
  colours: { "pampas-blade": "#7b8c6b", "pampas-culm-mat": "#9c875f", "pampas-plume": "#e8e3d5", "pampas-culm": "#a6af7b" },
  tissues: [
    { id: "blades", title: t("Blades of the fountain", "Blätter der Fontäne"), materials: ["pampas-blade"], ids: ["blade-mid"], pivot: "base" },
    { id: "blades-lit", title: t("Blades in the light", "Blätter im Licht"), materials: ["pampas-blade"], ids: ["blade-lit"], pivot: "base" },
    { id: "blades-dim", title: t("Blades in the shade", "Blätter im Schatten"), materials: ["pampas-blade"], ids: ["blade-dim"], pivot: "base" },
    { id: "culm-leaves", title: t("Leaves on the flowering culms", "Blätter an den Blütenhalmen"), materials: ["pampas-blade"], ids: ["culmleaf-"], pivot: "base" },
    { id: "tillers", title: t("Leafy shoots of the fountain", "Blatttriebe der Fontäne"), materials: ["pampas-culm"], ids: ["stem-l", "stem-r", "tiller-"], pivot: "base" },
    { id: "culm-lower", title: t("Flowering culms, lower part", "Blütenhalme, unterer Teil"), materials: ["pampas-culm", "pampas-culm-mat"], ids: [...numbered("culm-").map((p) => `${p}a`), "reed-low-", ...numbered("stem-"), "stalk-", "plume-stem-low-"], pivot: "base" },
    { id: "culm-upper", title: t("Flowering culms, upper part", "Blütenhalme, oberer Teil"), materials: ["pampas-culm", "pampas-culm-mat"], ids: [...numbered("culm-").map((p) => `${p}b`), "reed-tip-", "shaft-", "plume-stem-high-"], pivot: "base" },
    { id: "plumes", title: t("Plumes", "Wedel"), materials: ["pampas-plume"], regions: ["plumes"], pivot: "base" },
    { id: "tussock", title: t("Crown of old sheaths", "Horstbasis aus alten Scheiden"), materials: ["pampas-culm-mat"], ids: ["crown", "stool", "tufted-mat"], pivot: "base" },
    { id: "old-stubs", title: t("Stubs of old culms", "Stümpfe alter Halme"), materials: ["pampas-culm-mat"], ids: ["stub-"], pivot: "base" },
  ],
  parts: [
    part("old-tussock", t("Combed old tussock", "Ausgekämmter alter Horst"), "base", 2.4, each(oldTussock), t("1:50 84 single cut blades, 1:100 40 broader ones, 1:200 18 tufts, 1:500 one dome: single blades are below the printable feature there.", "1:50 84 einzelne gekappte Blätter, 1:100 40 breitere, 1:200 18 Büschel, 1:500 eine Kuppel: Einzelblätter liegen dort unter der druckbaren Größe."), "blades"),
    part("straw-skirt", t("Skirt of dead straw blades", "Schürze aus toten Strohblättern"), "base", 1.1, each(strawSkirt), t("1:50 46 blades, 1:100 26, 1:200 12 broad ones, 1:500 5 lobes that keep the skirt in the outline.", "1:50 46 Blätter, 1:100 26, 1:200 12 breite, 1:500 5 Lappen, die die Schürze im Umriss halten."), "blades"),
    part("spring-shoots", t("New spring blades", "Neue Frühjahrsblätter"), "base", 0.9, each(shoots), t("1:50 40 tufts of four pointed blades, 1:100 15 of three, 1:200 8 of two, 1:500 4 lobes.", "1:50 40 Büschel aus vier spitzen Blättern, 1:100 15 aus drei, 1:200 8 aus zwei, 1:500 4 Lappen."), "blades"),
    part("panicle-spears", t("Sheathed young panicles", "Eingehüllte junge Rispen"), "base", 0.16, each(spears), t("One spindle per culm at every scale, thickened towards the coarse scales so that it stays printable; its core runs down the upper culm so that it rises with it.", "Je Halm eine Spindel in jedem Maßstab, zu den groben Maßstäben hin verdickt, damit sie druckbar bleibt; ihr Kern läuft den oberen Halm hinab, damit sie mit ihm aufsteigt."), "plumes"),
    part("snow-crown", t("Snow on the crown", "Schnee auf der Horstbasis"), "centre", 0, each(snowCrown), t("Five lumps, three at 1:200, one cap at 1:500.", "Fünf Polster, drei bei 1:200, eine Haube bei 1:500.")),
    part("snow-blades", t("Snow on the arching blades", "Schnee auf den überhängenden Blättern"), "centre", 0, each(snowBlades), t("Patches on the crests of the highest blades: 18, 12, 8 and 4 from fine to coarse, each larger.", "Flecken auf den Scheiteln der höchsten Blätter: 18, 12, 8 und 4 von fein zu grob, jeweils größer.")),
  ],
  stages: [
    stage("winter-tussock", { ...fountain(1, ["pampas-blade-autumn", "pampas-blade-winter"], ["pampas-blade-dry", "pampas-straw"], ["pampas-blade-deep", "pampas-blade-autumn"]), "culm-leaves": look(1, 1, "pampas-straw"), tillers: look(1, 1, ["pampas-culm", "pampas-culm-straw"]), "culm-lower": look(1, 1, "pampas-culm-straw"), "culm-upper": look(1, 1, "pampas-culm-straw"), plumes: look(1, [1.04, 0.82], ["pampas-plume-ripe", "pampas-plume-weathered"]), tussock: look(1) }, { "straw-skirt": look([0.75, 1]), "snow-crown": look(0), "snow-blades": look(0) }, "Blades greyed, the outer ones dead and straw-coloured; the old culms stand with thinned, weathered plumes.", "Blätter vergraut, die äußeren tot und strohfarben; die alten Halme stehen mit gelichteten, verwitterten Wedeln."),
    stage("spring-regrowth", { ...fountain(0, "pampas-blade", "pampas-blade", "pampas-blade"), "culm-leaves": look(0), tillers: look(0), "culm-lower": look(0), "culm-upper": look(0), plumes: look(0), tussock: look(1) }, { "old-tussock": look(1), "spring-shoots": look([0.5, 1], [0.4, 1]), "snow-blades": gone }, "Cut back and combed: a brown brush of cut old blades, fresh grey-green blades pushing up from the crown.", "Zurückgeschnitten und ausgekämmt: ein brauner Schopf gekappter alter Blätter, aus der Mitte schieben frische graugrüne Blätter."),
    stage("full-foliage", { ...fountain([0, 0.6, 1, 1, 1, 1, 1, 1, 1], ["pampas-blade-young", "pampas-blade"], ["pampas-blade-young", "pampas-blade-silver"], ["pampas-blade", "pampas-blade-deep"]), "culm-leaves": look(0), tillers: look(1), "culm-lower": look(0), "culm-upper": look(0), plumes: look(0), tussock: look(1) }, { "old-tussock": look([1, 0.45]), "spring-shoots": look([1, 1, 0.5, 0, 0, 0, 0, 0, 0], [1, 1.6, 2.1, 2.1, 2.1, 2.1, 2.1, 2.1, 2.1], ["pampas-blade-young", "pampas-blade"]), "snow-blades": gone }, "The fountain fills: the young blades lengthen and arch over, the old brown ones disappear under them.", "Die Fontäne füllt sich: die jungen Blätter strecken sich und hängen über, die alten braunen verschwinden darunter."),
    stage("plume-emergence", { ...fountain(1, "pampas-blade", "pampas-blade-silver", "pampas-blade-deep"), "culm-leaves": look([0, 0, 1, 1, 1]), tillers: look(1), "culm-lower": look([0, 1, 1, 1, 1, 1, 1, 1, 1]), "culm-upper": look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.2, 0.6, 1, 1, 1]), plumes: look(1, [0, 0, 0, 0.5, 1], ["pampas-plume-young", "pampas-plume"]), tussock: look(1) }, { "old-tussock": look([0.45, 0]), "panicle-spears": look([0, 1, 1, 1, 1, 1, 1, 1, 0], [0.2, 0.6, 1, 1, 1]), "snow-blades": gone }, "The culms bolt through the fountain, each tipped by a narrow, still sheathed, pinkish-silver panicle; at the end of the stage the panicles push out of their sheaths and open.", "Die Halme schießen durch die Fontäne, jeder mit einer schmalen, noch eingehüllten, rosa-silbernen Rispe; am Ende des Stadiums schieben sich die Rispen aus den Scheiden und öffnen sich."),
    stage("flowering", { ...fountain(1, "pampas-blade", "pampas-blade-silver", "pampas-blade-deep"), "culm-leaves": look(1), tillers: look(1), "culm-lower": look(1), "culm-upper": look(1), plumes: look(1), tussock: look(1) }, {}, "The plant as drawn: eight culms with dense, silvery-white plumes over the green fountain.", "Die Pflanze wie gezeichnet: acht Halme mit dichten, silberweißen Wedeln über der grünen Fontäne."),
    stage("plume-ripening", { ...fountain(1, ["pampas-blade", "pampas-blade-autumn"], ["pampas-blade-silver", "pampas-blade-dry"], "pampas-blade-deep"), "culm-leaves": look(1, 1, ["pampas-blade", "pampas-straw"]), tillers: look(1), "culm-lower": look(1, 1, ["pampas-culm", "pampas-culm-straw"]), "culm-upper": look(1, 1, ["pampas-culm", "pampas-culm-straw"]), plumes: look(1, [1, 1.04], ["pampas-plume", "pampas-plume-ripe"]), tussock: look(1) }, { "straw-skirt": look([0, 0.75]) }, "Plumes open and fluffy, cream to buff; the culms yellow and the outer blades die off as a straw skirt.", "Wedel offen und flauschig, creme bis beige; die Halme vergilben, die äußeren Blätter sterben zur Strohschürze ab."),
  ],
  weather: {
    snow: { tissues: { "blades-lit": { share: 1, size: 1, material: "pampas-blade-snowed" }, plumes: { share: 1, size: 0.94, material: "snow" } }, parts: ["snow-crown", "snow-blades"], pose: "snow", notes: t("Snow lies on the crown and on the crests of the arching blades and dusts the foliage; the wet plumes cling together.", "Schnee liegt auf der Horstbasis und den Scheiteln der überhängenden Blätter und bestäubt das Laub; die nassen Wedel kleben zusammen.") },
    drought: { tissues: { blades: { share: 1, size: 1, material: "pampas-blade-dry" }, "blades-lit": { share: 1, size: 1, material: "pampas-straw" }, "blades-dim": { share: 1, size: 1, material: "pampas-blade-autumn" } }, parts: [], notes: t("Blades roll lengthwise and dull to grey straw.", "Die Blätter rollen sich längs ein und werden stumpf graustrohig.") },
    frost: { tissues: { blades: { share: 1, size: 1, material: "pampas-blade-frosted" }, "blades-lit": { share: 1, size: 1, material: "pampas-straw" }, "blades-dim": { share: 1, size: 1, material: "pampas-blade-autumn" }, "culm-leaves": { share: 1, size: 1, material: "pampas-blade-frosted" } }, parts: [], notes: t("Hard frost browns the foliage from the tips.", "Starker Frost bräunt das Laub von den Spitzen her.") },
  },
  swatches: swatchesOf(plant, {
    goofy: { "pampas-blade-silver": "grass", "pampas-blade-deep": "grass", "pampas-blade-young": "grass", "pampas-blade-autumn": "grass", "pampas-blade-winter": "shade", "pampas-blade-dry": "sunflower", "pampas-blade-frosted": "shade", "pampas-straw": "sunflower", "pampas-thatch": "shade", "pampas-culm-straw": "sunflower", "pampas-plume-young": "cherry", "pampas-plume-ripe": "cream", "pampas-plume-weathered": "cream", snow: "cream", "pampas-blade-snowed": "cream" },
    aquarell: { "pampas-blade-silver": "sap-green-pale", "pampas-blade-deep": "neutral-tint", "pampas-blade-young": "sap-green-pale", "pampas-blade-autumn": "sap-green", "pampas-blade-winter": "neutral-tint-pale", "pampas-blade-dry": "yellow-ochre-pale", "pampas-blade-frosted": "burnt-sienna-pale", "pampas-straw": "yellow-ochre-pale", "pampas-thatch": "yellow-ochre", "pampas-culm-straw": "yellow-ochre-pale", "pampas-plume-young": "alizarin-pale", "pampas-plume-ripe": "yellow-ochre-pale", "pampas-plume-weathered": "neutral-tint-pale", snow: "paper", "pampas-blade-snowed": "shadow-blue" },
    manga: { "pampas-blade-silver": "white", "pampas-blade-deep": "tone-dark", "pampas-blade-young": "white", "pampas-blade-autumn": "tone-light", "pampas-blade-winter": "tone-light", "pampas-blade-dry": "tone-light", "pampas-blade-frosted": "tone-dark", "pampas-straw": "white", "pampas-thatch": "tone-dark", "pampas-culm-straw": "white", "pampas-plume-young": "tone-light", "pampas-plume-ripe": "white", "pampas-plume-weathered": "tone-light", snow: "white", "pampas-blade-snowed": "white" },
    futuristic: { "pampas-blade-silver": "cyan", "pampas-blade-deep": "hull-deep", "pampas-blade-young": "holo", "pampas-blade-autumn": "visor", "pampas-blade-winter": "hull-lift", "pampas-blade-dry": "hull-lift", "pampas-blade-frosted": "hull", "pampas-straw": "hull-lift", "pampas-thatch": "hull", "pampas-culm-straw": "hull-lift", "pampas-plume-young": "magenta", "pampas-plume-ripe": "holo", "pampas-plume-weathered": "hull-lift", snow: "glow", "pampas-blade-snowed": "holo" },
    retro: { "pampas-blade-silver": "mustard-flat", "pampas-blade-deep": "teal-flat", "pampas-blade-young": "teal-flat", "pampas-blade-autumn": "mustard-flat", "pampas-blade-winter": "mustard-flat", "pampas-blade-dry": "mustard-flat", "pampas-blade-frosted": "burnt-orange-flat", "pampas-straw": "mustard-flat", "pampas-thatch": "burnt-orange-flat", "pampas-culm-straw": "mustard-flat", "pampas-plume-young": "burnt-orange-flat", "pampas-plume-ripe": "cream", "pampas-plume-weathered": "mustard-flat", snow: "cream", "pampas-blade-snowed": "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, census(plant, season, scale).map((row) => `${row.stage} ${row.asset}+${row.parts}`).join(", "));
