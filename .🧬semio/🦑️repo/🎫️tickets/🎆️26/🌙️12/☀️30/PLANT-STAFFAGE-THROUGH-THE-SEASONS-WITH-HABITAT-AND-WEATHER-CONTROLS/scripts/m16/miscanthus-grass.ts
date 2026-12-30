/** 🌾️ The seasons of Chinese silver grass (Miscanthus sinensis): buff winter clump, stubble with bright shoots, the leafing and filling fountain, purplish-silver fans, silver fluff, golden and copper autumn.
 *
 * `node miscanthus-grass.ts [out.json]` writes the season file (default: the catalog).
 *
 * @see ./grass.ts — the swept solids
 * @see ../kit/🟦️.ts — the season kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { UP, add, blob, census, look, mul, part, readPlant, rnd, tint, unit, writeSeason, type Scale } from "../kit/🟦️.ts";
import { arch, between, blade, bodyOf, compass, pointsOf, stalk, swatchesOf, t } from "./grass.ts";

const plant = readPlant("miscanthus-grass", { wood: ["miscanthus-culm"], foliage: ["miscanthus-blade"] });
const CULMS = [1, 2, 3, 4];
const calendar = JSON.parse((await import("node:fs")).readFileSync(`${plant.folder}/🌱️habitat/🔣️.json`, "utf8")).habitat.calendar as { id: string; title: { en: string; de: string } }[];
const SCALES: readonly Scale[] = [50, 100, 200, 500];

//#region ✂️ Cut back
/** ✂️ The stubble after the cut: straw stalks 12 to 17 cm, upright in the middle and leaning at the rim, each cut square. */
function stubble(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  const [count, radius] = scale === 50 ? [36, 0.0035] : scale === 100 ? [19, 0.0055] : [9, 0.01];
  return Array.from({ length: count }, (_, i) => {
    const key = `stubble/${scale}/${i}`;
    const azimuth = i * 2.39996 + 0.9;
    const ring = Math.sqrt((i + 0.5) / count);
    const r = 0.015 + 0.165 * ring;
    const foot = add(mul(compass(azimuth), r), [0, 0.05 - 0.03 * ring, 0]);
    const lean = 0.04 + 0.3 * ring + between(`${key}/lean`, -0.04, 0.08);
    const dir = unit(add(mul(UP, Math.cos(lean)), mul(compass(azimuth + between(`${key}/yaw`, -0.5, 0.5)), Math.sin(lean))));
    const top = add(foot, mul(dir, between(`${key}/h`, 0.12, 0.17) + 0.03 * ring));
    return stalk(plant, "root-plate", `stubble-${String(i + 1).padStart(2, "0")}`, [foot, top], () => radius, 6, { material: "miscanthus-straw", tone: 0.68, slender: true });
  });
}

/** 🌱️ The new shoots: bright-green blades, stiffly upright with only the tip bending, 10 to 40 cm; resized they become the leafing clump. */
function shoots(scale: Scale): VolumeSolid[] {
  const wear = { material: "miscanthus-blade-young", tone: 0.58 };
  const [count, width] = scale === 50 ? [42, 0.0075] : scale === 100 ? [22, 0.014] : scale === 200 ? [10, 0.028] : [5, 0.06];
  return Array.from({ length: count }, (_, i) => {
    const key = `shoot/${scale}/${i}`;
    const azimuth = i * 2.39996 + 2.1;
    const ring = Math.sqrt((i + 0.5) / count);
    const foot = add(mul(compass(azimuth), 0.02 + 0.15 * ring), [0, 0.05 - 0.025 * ring, 0]);
    const lean = 0.05 + 0.5 * ring + between(`${key}/lean`, -0.05, 0.07);
    const dir = unit(add(mul(UP, Math.cos(lean)), mul(compass(azimuth + between(`${key}/yaw`, -0.3, 0.3)), Math.sin(lean))));
    const length = between(`${key}/len`, 0.2, 0.42) * (1 - 0.15 * ring);
    const path = arch(foot, dir, length, scale === 500 ? 4 : 8, (s) => (s < 0.55 ? 0.4 : (2.5 + 5 * ring) * (s - 0.55) * 2.2), () => between(`${key}/swing`, -0.5, 0.5));
    return blade(plant, "root-plate", `shoot-${String(i + 1).padStart(2, "0")}`, path, (s) => width * (s < 0.15 ? 0.6 + 2.7 * s : 1 - 0.92 * ((s - 0.15) / 0.85) ** 1.8), scale === 500 ? 0.004 : 0.0012, wear, 0.2);
  });
}
//#endregion

//#region ❄️ Snow
/** ❄️ Snow on the crown between the stubs. */
function snowCrown(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-crown" };
  if (scale === 500) return [blob(plant, "root-plate", [0, 0.085, 0], [1, 0, 0], UP, [0.19, 0.05, 0.19], dress, 1)];
  const lumps: [number, number, number, number][] = [[0.02, 1.2, 0.11, 0.04], [0.12, 0.1, 0.08, 0.03], [0.13, 2.2, 0.085, 0.035], [0.12, 4.3, 0.075, 0.03]];
  return lumps.slice(0, scale === 200 ? 2 : 4).map(([r, a, size, depth], i) => blob(plant, "root-plate", add(mul(compass(a), r), [0, 0.055 + depth * 0.5, 0]), compass(a + 0.4), UP, [size * 1.2, depth, size], dress, i + 1));
}

/** ❄️ Snow on the fountain: short patches on the crests of the highest blades, lying along each blade. */
function snowBlades(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-blade" };
  const [count, along, depth, across] = scale === 50 ? [16, 0.075, 0.013, 0.026] : scale === 100 ? [10, 0.11, 0.022, 0.045] : scale === 200 ? [7, 0.17, 0.04, 0.075] : [4, 0.26, 0.07, 0.16];
  const crests = bodyOf(plant, scale)
    .filter((solid) => /^(blade|lobe)-[lr]/.test(solid.id))
    .map((solid) => {
      const points = pointsOf(plant, solid);
      const top = points.reduce((best, p) => (p[1] > best[1] ? p : best));
      const near = points.filter((p) => Math.hypot(p[0] - top[0], p[1] - top[1], p[2] - top[2]) < along * 1.5 && p !== top);
      const far = near.reduce((best, p) => (Math.hypot(p[0] - top[0], p[2] - top[2]) > Math.hypot(best[0] - top[0], best[2] - top[2]) ? p : best), near[0] ?? add(top, [0.1, 0, 0]));
      return { solid, top, dir: unit([far[0] - top[0], (far[1] - top[1]) * 0.5, far[2] - top[2]]) };
    })
    .filter((crest) => crest.top[1] > 0.5)
    .sort((a, b) => b.top[1] - a.top[1]);
  const chosen: typeof crests = [];
  for (const crest of crests) {
    if (chosen.length >= count) break;
    if (chosen.every((other) => Math.hypot(other.top[0] - crest.top[0], other.top[2] - crest.top[2]) > along * 1.7)) chosen.push(crest);
  }
  return chosen.map((crest, i) => blob(plant, crest.solid.bone, add(crest.top, [0, depth * 0.55, 0]), crest.dir, UP, [along * (0.8 + 0.4 * rnd(`snow/${scale}/${i}`)), depth, across], dress, i + 1));
}
//#endregion

const each = (make: (scale: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((scale) => [scale, make(scale)]));
const numbered = (make: (k: number) => string): string[] => CULMS.map(make);
const stage = (id: string, tissues: StageBody["tissues"], parts: StageBody["parts"], en: string, de: string): StageBody => ({ stage: id, title: calendar.find((c) => c.id === id)!.title, tissues, parts, notes: t(en, de) });
const gone = look(0, 0);
const bare = { blades: look(0), "culm-leaves": look(0), tillers: look(0), "culm-lower": look(0), "culm-upper": look(0), plumes: look(0), tussock: look(1) };

const season: Season = {
  asset: "miscanthus-grass",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: t("Seasons of Miscanthus sinensis after the habitat calendar; colours after the stage descriptions of the calendar and its references (green blades, purplish-silver panicles turning silver-white, yellow to copper autumn foliage, buff winter straw).", "Jahreslauf von Miscanthus sinensis nach dem Habitatkalender; Farben nach den Stadienbeschreibungen des Kalenders und seinen Quellen (grüne Blätter, violett-silberne, silberweiß werdende Rispen, gelbes bis kupfernes Herbstlaub, beiges Winterstroh).") },
  poses: { calm: t("Calm", "Windstill"), windy: t("Fresh breeze", "Frische Brise"), storm: t("Gale", "Sturm") },
  summary: t("A clump of Chinese silver grass (Miscanthus sinensis) 1.75 m tall in flower and about 2 m across: a dense crown of old stubble, a fountain of narrow arching blades on leafy shoots and, from late summer, four flowering culms that rise through the clump and end in silky fan-shaped panicles nodding to one side.", "Ein Horst Chinaschilf (Miscanthus sinensis), blühend 1,75 m hoch und etwa 2 m breit: eine dichte Basis alter Stoppeln, eine Fontäne schmaler, überhängender Blätter an Blatttrieben und ab dem Spätsommer vier Blütenhalme, die den Horst überragen und in seidigen, fächerförmigen, einseitig nickenden Rispen enden."),
  materials: [
    tint("miscanthus-blade-young", t("Bright young blades", "Hellgrüne junge Blätter"), "#8bac67"),
    tint("miscanthus-blade-streaked", t("Late blades with yellow streaks", "Späte Blätter mit gelben Streifen"), "#8f9a5e"),
    tint("miscanthus-blade-autumn", t("Golden to copper autumn blades", "Goldgelbe bis kupferne Herbstblätter"), "#bd8d4b"),
    tint("miscanthus-blade-dry", t("Rolled dry blades", "Eingerollte trockene Blätter"), "#a3a374"),
    tint("miscanthus-blade-snowed", t("Snow-dusted blades", "Verschneite Blätter"), "#d2d4c8"),
    tint("miscanthus-straw", t("Buff winter straw", "Beiges Winterstroh"), "#ccb788"),
    tint("miscanthus-culm-straw", t("Dry straw culm", "Trockener Strohhalm"), "#cdb37c", { emissivity: 0.9 }),
    tint("miscanthus-plume-fluffy", t("Silver-white fluffy plume", "Silberweißer flauschiger Wedel"), "#e2ded5", { emissivity: 0.9 }),
    tint("miscanthus-plume-cream", t("Creamy autumn plume", "Cremefarbener Herbstwedel"), "#e5dbc2", { emissivity: 0.9 }),
    tint("miscanthus-plume-bleached", t("Bleached winter plume", "Ausgebleichter Winterwedel"), "#d3cab4", { emissivity: 0.9 }),
    tint("snow", t("Snow", "Schnee"), "#f2f5f7", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
  ],
  colours: { "miscanthus-blade": "#6f8f5f", "miscanthus-culm-mat": "#a08a62", "miscanthus-plume": "#b9a3a9", "miscanthus-culm": "#99a771" },
  tissues: [
    { id: "blades", title: t("Blades of the fountain", "Blätter der Fontäne"), materials: ["miscanthus-blade"], ids: ["basal-", "blade-l", "blade-r", ...numbered((k) => `blade-c${k}t`), "lobe-", "bl-", "foot", "blade-fold-", "crown", "falling-", "rising-", "fall-", "strap-", "east-tip", "high-left", "high-right", "low-east", "low-west", "near-cascade", "near-stem", "rear-cascade", "rear-stem", "upper-leaf", "upper-return", "west-tip", "blade-rise-", "drooping-blade-"], regions: ["blades"], pivot: "base" },
    { id: "culm-leaves", title: t("Leaves on the flowering culms", "Blätter an den Blütenhalmen"), materials: ["miscanthus-blade"], ids: [...numbered((k) => `blade-c${k}a`), ...numbered((k) => `blade-c${k}b`)], pivot: "base" },
    { id: "tillers", title: t("Leafy shoots of the fountain", "Blatttriebe der Fontäne"), materials: ["miscanthus-culm"], ids: ["stem-l", "stem-r", "tiller-", "sheaf-"], pivot: "base" },
    { id: "culm-lower", title: t("Flowering culms, lower part", "Blütenhalme, unterer Teil"), materials: ["miscanthus-culm", "miscanthus-culm-mat"], ids: [...numbered((k) => `culm-${k}a`), "cane-", "shaft-", "high-stem", "outer-return", "outer-stem", "tall-return", "culm-base-"], pivot: "base" },
    { id: "culm-upper", title: t("Flowering culms, upper part", "Blütenhalme, oberer Teil"), materials: ["miscanthus-culm", "miscanthus-culm-mat"], ids: [...numbered((k) => `culm-${k}b`), "upper-", "neck-", "culm-upper-"], pivot: "base" },
    { id: "plumes", title: t("Panicles", "Rispen"), materials: ["miscanthus-plume"], regions: ["plumes"], pivot: "base" },
    { id: "tussock", title: t("Crown of old stubble", "Horstbasis aus alten Stoppeln"), materials: ["miscanthus-culm-mat"], ids: ["crown", "stub-", "stubble", "base", "cushion", "root-cushion"], pivot: "base" },
  ],
  parts: [
    part("stubble", t("Cut stubble", "Geschnittene Stoppeln"), "base", 0.5, each(stubble), t("36 cut stalks at 1:50, 19 thicker at 1:100, 9 at 1:200; none at 1:500, where the crown stands for them.", "36 geschnittene Halme bei 1:50, 19 dickere bei 1:100, 9 bei 1:200; keine bei 1:500, wo die Horstbasis für sie steht."), "culms"),
    part("green-shoots", t("New green shoots", "Neue grüne Triebe"), "base", 0.6, each(shoots), t("42 blades at 1:50, 22 at 1:100, 10 tufts at 1:200, 5 lobes at 1:500.", "42 Blätter bei 1:50, 22 bei 1:100, 10 Büschel bei 1:200, 5 Lappen bei 1:500."), "blades"),
    part("snow-crown", t("Snow on the crown", "Schnee auf der Horstbasis"), "centre", 0, each(snowCrown), t("Four lumps, two at 1:200, one cap at 1:500.", "Vier Polster, zwei bei 1:200, eine Haube bei 1:500.")),
    part("snow-blades", t("Snow on the arching blades", "Schnee auf den überhängenden Blättern"), "centre", 0, each(snowBlades), t("Patches on the crests of the highest blades: 16, 10, 7 and 4 from fine to coarse, each larger.", "Flecken auf den Scheiteln der höchsten Blätter: 16, 10, 7 und 4 von fein zu grob, jeweils größer.")),
  ],
  stages: [
    stage("winter-straw", { blades: look(1, 1, ["miscanthus-blade-autumn", "miscanthus-straw"]), "culm-leaves": look(1, 1, ["miscanthus-blade-autumn", "miscanthus-straw"]), tillers: look(1, 1, "miscanthus-culm-straw"), "culm-lower": look(1, 1, "miscanthus-culm-straw"), "culm-upper": look(1, 1, "miscanthus-culm-straw"), plumes: look(1, [1.1, 0.92], ["miscanthus-plume-cream", "miscanthus-plume-bleached"]), tussock: look(1) }, {}, "The whole clump dries to buff straw; the panicles bleach and thin.", "Der ganze Horst trocknet zu beigem Stroh; die Rispen bleichen aus und lichten sich."),
    stage("new-shoots", bare, { stubble: look(1), "green-shoots": look([0.6, 1], [0.3, 1]), "snow-blades": gone }, "Cut back to a stubble crown; bright-green shoots push up between the stubs.", "Auf Stoppelhöhe zurückgeschnitten; hellgrüne Triebe schieben zwischen den Stoppeln hoch."),
    stage("leafing", bare, { stubble: look([1, 0.5]), "green-shoots": look(1, [1, 2.2]), "snow-blades": gone }, "The blades lengthen, upright at first and then arching, to a clump 0.5 to 0.9 m high.", "Die Blätter strecken sich, erst aufrecht, dann überhängend, zu einem 0,5 bis 0,9 m hohen Horst."),
    stage("full-foliage", { blades: look([0, 1, 1, 1, 1, 1, 1, 1, 1], 1, ["miscanthus-blade-young", "miscanthus-blade"]), "culm-leaves": look(0), tillers: look(1), "culm-lower": look([0, 0, 0, 0, 0, 0.5, 1]), "culm-upper": look(0), plumes: look(0), tussock: look(1) }, { stubble: look([0.5, 0]), "green-shoots": look([1, 0.5, 0, 0, 0, 0, 0, 0, 0], 2.2, ["miscanthus-blade-young", "miscanthus-blade"]), "snow-blades": gone }, "The fountain fills to its full width; late in the stage the culms stand hidden among the blades.", "Die Fontäne füllt sich auf ihre volle Breite; spät stehen die Halme noch verborgen zwischen den Blättern."),
    stage("flowering", { blades: look(1), "culm-leaves": look([0, 0, 1, 1, 1, 1, 1, 1, 1]), tillers: look(1), "culm-lower": look(1), "culm-upper": look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.15, 0.6, 1, 1, 1, 1, 1, 1, 1]), plumes: look([0, 0, 0, 1, 1, 1, 1, 1, 1]), tussock: look(1) }, {}, "The culms rise out of the fountain one after the other and the fans unfold at their ends; from the middle of the stage the plant stands as drawn: four culms with silky, purplish-silver fans over the green fountain.", "Die Halme steigen nacheinander aus der Fontäne und an ihren Enden entfalten sich die Fächer; ab der Mitte des Stadiums steht die Pflanze wie gezeichnet: vier Halme mit seidigen, violett-silbernen Fächern über der grünen Fontäne."),
    stage("fluffy-seed", { blades: look(1, 1, ["miscanthus-blade", "miscanthus-blade-streaked"]), "culm-leaves": look(1, 1, ["miscanthus-blade", "miscanthus-blade-streaked"]), tillers: look(1), "culm-lower": look(1), "culm-upper": look(1), plumes: look(1, [1, 1.1], ["miscanthus-plume", "miscanthus-plume-fluffy"]), tussock: look(1) }, {}, "The panicles curl and fluff out silver-white; first yellow streaks in the foliage.", "Die Rispen kräuseln sich und werden silberweiß flauschig; erste gelbe Streifen im Laub."),
    stage("autumn-colour", { blades: look(1, 1, ["miscanthus-blade-streaked", "miscanthus-blade-autumn"]), "culm-leaves": look(1, 1, ["miscanthus-blade-streaked", "miscanthus-blade-autumn"]), tillers: look(1, 1, ["miscanthus-culm", "miscanthus-culm-straw"]), "culm-lower": look(1, 1, ["miscanthus-culm", "miscanthus-culm-straw"]), "culm-upper": look(1, 1, ["miscanthus-culm", "miscanthus-culm-straw"]), plumes: look(1, 1.1, ["miscanthus-plume-fluffy", "miscanthus-plume-cream"]), tussock: look(1) }, {}, "Blades turn golden-yellow to copper, the plumes creamy white.", "Die Blätter färben sich goldgelb bis kupfern, die Wedel cremeweiß."),
  ],
  weather: {
    snow: { tissues: { blades: { share: 1, size: 1, material: "miscanthus-blade-snowed" }, plumes: { share: 1, size: 1, material: "snow" } }, parts: ["snow-crown"], pose: "snow", notes: t("Snow lies on the crown and dusts the bent clump and its plumes.", "Schnee liegt auf der Horstbasis und bestäubt den gebeugten Horst und seine Wedel.") },
    drought: { tissues: { blades: { share: 1, size: 1, material: "miscanthus-blade-dry" }, "culm-leaves": { share: 1, size: 1, material: "miscanthus-blade-dry" } }, parts: [], notes: t("Blades roll into tubes and turn dull.", "Die Blätter rollen sich zu Röhren und werden stumpf.") },
    frost: { tissues: { blades: { share: 1, size: 1, material: "miscanthus-straw" }, "culm-leaves": { share: 1, size: 1, material: "miscanthus-straw" } }, parts: [], notes: t("The first hard frost ends the season: the foliage turns to straw within days.", "Der erste starke Frost beendet die Saison: das Laub wird binnen Tagen zu Stroh.") },
  },
  swatches: swatchesOf(plant, {
    goofy: { "miscanthus-blade-young": "grass", "miscanthus-blade-streaked": "grass", "miscanthus-blade-autumn": "sunflower", "miscanthus-blade-dry": "sunflower", "miscanthus-blade-snowed": "cream", "miscanthus-straw": "cream", "miscanthus-culm-straw": "sunflower", "miscanthus-plume-fluffy": "cream", "miscanthus-plume-cream": "cream", "miscanthus-plume-bleached": "cream", snow: "cream" },
    aquarell: { "miscanthus-blade-young": "sap-green-pale", "miscanthus-blade-streaked": "sap-green", "miscanthus-blade-autumn": "burnt-sienna-pale", "miscanthus-blade-dry": "yellow-ochre-pale", "miscanthus-blade-snowed": "shadow-blue", "miscanthus-straw": "yellow-ochre-pale", "miscanthus-culm-straw": "yellow-ochre", "miscanthus-plume-fluffy": "paper", "miscanthus-plume-cream": "yellow-ochre-pale", "miscanthus-plume-bleached": "neutral-tint-pale", snow: "paper" },
    manga: { "miscanthus-blade-young": "white", "miscanthus-blade-streaked": "tone-light", "miscanthus-blade-autumn": "tone-dark", "miscanthus-blade-dry": "tone-light", "miscanthus-blade-snowed": "white", "miscanthus-straw": "white", "miscanthus-culm-straw": "white", "miscanthus-plume-fluffy": "white", "miscanthus-plume-cream": "white", "miscanthus-plume-bleached": "tone-light", snow: "white" },
    futuristic: { "miscanthus-blade-young": "holo", "miscanthus-blade-streaked": "visor", "miscanthus-blade-autumn": "magenta", "miscanthus-blade-dry": "hull-lift", "miscanthus-blade-snowed": "holo", "miscanthus-straw": "hull-lift", "miscanthus-culm-straw": "hull-lift", "miscanthus-plume-fluffy": "glow", "miscanthus-plume-cream": "holo", "miscanthus-plume-bleached": "hull-lift", snow: "glow" },
    retro: { "miscanthus-blade-young": "teal-flat", "miscanthus-blade-streaked": "teal-flat", "miscanthus-blade-autumn": "burnt-orange-flat", "miscanthus-blade-dry": "mustard-flat", "miscanthus-blade-snowed": "cream", "miscanthus-straw": "mustard-flat", "miscanthus-culm-straw": "mustard-flat", "miscanthus-plume-fluffy": "cream", "miscanthus-plume-cream": "cream", "miscanthus-plume-bleached": "mustard-flat", snow: "cream" },
  }),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, census(plant, season, scale).map((row) => `${row.stage} ${row.asset}+${row.parts}`).join(", "));
