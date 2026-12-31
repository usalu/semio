/** 🌴️ The seasons of the stone pine (Pinus pinea): buds, candles, pollen cones, conelets, the three-year cones, the yellowing of the old needles, the needle carpet and wet snow on the umbrella.
 *
 * `node stone-pine.ts [out.json]` writes `🍂️season/🔣️.json` of the plant.
 *
 * @see ./conifer.ts — places on the skin of the crown
 * @see https://www.conifers.org/pi/Pinus_pinea.php — needles 10–20 cm, cones 8–15 cm ripening in the third year
 * @see https://www.baumkunde.de/Pinus_pinea/ — buds, flowering, cone
 */
import { strewn } from "../r4/crown.ts";
import { buds, look, part, readPlant, tint, writeSeason, census, SCALES, type Scale } from "../kit/🟦️.ts";
import type { Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { aimed, apart, blobsOn, conesOn, shootOf, shootsOn, snowOn, some, spots, stageTitles, swatchesFor } from "./conifer.ts";
import { add, axisSolid, mul, outward } from "../kit/🟦️.ts";

const plant = readPlant("stone-pine");
const titles = stageTitles(plant);
const [SUN, SHADE] = ["stone-pine-needles-sun", "stone-pine-needles-shade"];
const C = { sun: "#5d7838", shade: "#3d5631", winter: "#54693a", fresh: "#6a843f", candle: "#b59a6c", shoot: "#9aa862", pollenYoung: "#c2b25a", pollen: "#d3a03c", spent: "#8f6b42", conelet: "#a5584b", coneletOld: "#7c7a4c", cone: "#6c8744", ripe: "#8a4e2d", old: "#85776a", straw: "#b9a468", litter: "#a58353", bud: "#8b6a49", snow: "#f1f4f7", dry: "#7c8350" };

const per: Record<Scale, { candles: number; cones: number; tufts: number }> = { 50: { candles: 240, cones: 60, tufts: 80 }, 100: { candles: 150, cones: 44, tufts: 40 }, 200: { candles: 90, cones: 36, tufts: 0 }, 500: { candles: 0, cones: 0, tufts: 0 } };
const made = Object.fromEntries(SCALES.map((scale) => {
  const k = scale / 50;
  const top = spots(plant, scale, { seed: "candle", perM2: 3.2, keep: (s) => s.normal[1] > 0.62 });
  const candleSites = apart(some(top, top.length, "candle"), scale === 50 ? 0.36 : scale === 100 ? 0.5 : 0.7).slice(0, per[scale].candles);
  const candleSpec = { lengthM: scale === 50 ? 0.15 : scale === 100 ? 0.19 : 0.24, vary: 0.4, lean: 0.25 };
  const candles = shootsOn(plant, scale, candleSites, { ...candleSpec, material: "pine-candle", tone: 0.7, prefix: "candle", r0M: scale === 50 ? 0.012 : 0.016, r1M: scale === 50 ? 0.007 : 0.01, root: 1, sinkM: 0, slender: scale === 200 });
  const budSolids = scale === 50 ? buds(plant, scale, some(candleSites, 150, "bud").map((s) => aimed(s, add(s.normal, [0, 1.5, 0]), 0.002)), { material: "pine-bud", tone: 0.45, prefix: "bud", lengthM: 0.022, widthM: 0.012 }) : [];
  const flank = apart(some(spots(plant, scale, { seed: "pollen", perM2: 4, openM: 0.5, keep: (s) => s.normal[1] > -0.3 && s.normal[1] < 0.8 && s.exposure < 0.86 }), 9999, "pollen"), scale === 50 ? 0.22 : 0.4);
  const pollenSites = flank.slice(0, scale === 50 ? 120 : scale === 100 ? 70 : 0);
  const pollen = blobsOn(plant, scale, pollenSites, { material: "pine-pollen", tone: 0.85, prefix: "pollen", lengthM: 0.05 * Math.sqrt(k), widthM: 0.034 * Math.sqrt(k), outM: -0.1, lean: 0.2, group: { count: 4, radiusM: 0.09 * Math.sqrt(k) } });
  const conelets = scale === 50 ? some(candleSites.filter((s) => s.exposure >= 0.6), 50, "conelet").map((s, i) => { const { d, length } = shootOf(s, candleSpec); const tip = (t: number) => add(s.p, mul(d, length * t)); return axisSolid(plant, s.bone, [add(s.p, mul(d, -0.02)), tip(0.84), tip(0.93), tip(1.04)], [0.004, 0.004, 0.0068, 0.004], { material: "pine-conelet", tone: 0.5, prefix: "conelet" }, i + 1); }) : [];
  const coneSites = apart(some(spots(plant, scale, { seed: "cone", perM2: 2.4, openM: 0.5, keep: (s) => s.normal[1] > -0.25 && s.normal[1] < 0.8 && s.exposure > 0.3 }), 9999, "cone"), 0.55).slice(0, per[scale].cones).map((s) => aimed(s, add(add(s.normal, mul(outward(plant, s.p), 0.6)), [0, 0.15, 0])));
  const coneSpec = { tone: 0.42, lengthM: 0.165, widthM: 0.105, barrel: 0.15, ridges: scale === 50 ? 5 : 0, vary: 0.2 };
  const cones = conesOn(plant, scale, coneSites.map((s) => ({ ...s, p: add(s.p, mul(s.out, -0.062 * (scale === 200 ? 1.3 : 1))) })), { ...coneSpec, material: "pine-cone-green", prefix: "cone", sinkM: 0, size: scale === 200 ? 1.3 : 1 });
  const conesOld = conesOn(plant, scale, coneSites.map((s) => ({ ...s, p: add(s.p, mul(s.out, -0.068 * (scale === 200 ? 1.3 : 1))) })), { ...coneSpec, material: "pine-cone-ripe", prefix: "cone-old", sinkM: 0, size: (scale === 200 ? 1.3 : 1) * 1.07 });
  const under = some(spots(plant, scale, { seed: "old", perM2: 1.6, keep: (s) => s.normal[1] < -0.35 && s.exposure < 0.8 }), per[scale].tufts, "old");
  const oldNeedles = blobsOn(plant, scale, under, { material: "pine-needles-old", tone: 0.8, prefix: "old-needles", lengthM: 0.24 * Math.sqrt(k), widthM: 0.15 * Math.sqrt(k), flatM: 0.06 * Math.sqrt(k), aim: [0, -1, 0], lean: 0.15, outM: 0 });
  const [handfuls, needles, leafM, widthM, spreadM] = ({ 50: [90, 16, 0.14, 0.022, 0.75], 100: [56, 11, 0.2, 0.03, 0.8], 200: [26, 8, 0.36, 0.06, 1], 500: [10, 5, 0.8, 0.15, 1.3] } as const)[scale];
  const litter = strewn(plant, scale, { material: "pine-litter", tone: 0.75, prefix: "litter", radiusM: 4.6, patches: handfuls, leaves: needles, leafM, widthM, spreadM });
  const snow = snowOn(plant, scale, { material: "season-snow", tone: 0.98, prefix: "snow", depthM: scale <= 100 ? 0.07 : 0.1, patchM: scale === 50 ? 0.95 : scale === 100 ? 1.15 : scale === 200 ? 1.5 : 2.2, perM2: scale === 500 ? 0.12 : scale === 50 ? 0.9 : 0.5, maxSlopeDeg: 34, least: 2, most: scale === 500 ? 2 : scale === 50 ? 14 : 9 });
  return [scale, { candles, budSolids, pollen, conelets, cones, conesOld, oldNeedles, litter, snow }];
})) as unknown as Record<Scale, Record<string, VolumeSolid[]>>;
const at = (name: string) => Object.fromEntries(SCALES.map((s) => [s, made[s][name]!]));

const sunStrokes = ["w1", "e1", "w2", "e2", "top"].flatMap((p) => [`pl-${p}-arcs`, `pl-${p}-leaves`, `pl-${p}-fine`, `pl-${p}-needles`, `p-${p}-`]);
const shadeStrokes = ["w3", "e3", "n", "s"].flatMap((p) => [`pl-${p}-arcs`, `pl-${p}-leaves`, `pl-${p}-fine`, `pl-${p}-needles`, `p-${p}-`]);

const season: Season = {
  asset: "stone-pine",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: { en: "Authored with the season kit; every organ stands on the skin of an umbrella pad. Dimensions after the Gymnosperm Database and baumkunde.de (see the habitat references). The cones of one year are shown from their second winter to their fall: a small green cone sits inside last year's ripe cone and appears when that falls, so that no cone changes its place during the year.", de: "Mit dem Jahreszeiten-Baukasten erstellt; jedes Organ steht auf der Oberfläche eines Schirmpolsters. Maße nach der Gymnosperm Database und baumkunde.de (siehe Quellen der Standortdatei). Die Zapfen eines Jahrgangs sind vom zweiten Winter bis zum Abfallen gezeigt: Ein kleiner grüner Zapfen sitzt im reifen Zapfen des Vorjahrs und erscheint, wenn dieser fällt, sodass im Jahreslauf kein Zapfen seinen Platz wechselt." } },
  poses: { calm: { en: "Calm", de: "Windstill" }, windy: { en: "Fresh breeze", de: "Frische Brise" }, storm: { en: "Gale", de: "Sturm" } },
  materials: [
    tint("pine-needles-winter", { en: "Winter needles", de: "Winternadeln" }, C.winter),
    tint("pine-needles-fresh", { en: "Canopy with young needles", de: "Krone mit jungen Nadeln" }, C.fresh),
    tint("pine-needles-dry", { en: "Drought-stressed needles", de: "Nadeln unter Trockenstress" }, C.dry),
    tint("pine-candle", { en: "Candle", de: "Kerze" }, C.candle),
    tint("pine-shoot", { en: "Young shoot", de: "Junger Trieb" }, C.shoot),
    tint("pine-bud", { en: "Bud scales", de: "Knospenschuppen" }, C.bud),
    tint("pine-pollen-young", { en: "Unripe pollen cones", de: "Unreife Pollenzapfen" }, C.pollenYoung),
    tint("pine-pollen", { en: "Pollen cones", de: "Pollenzapfen" }, C.pollen),
    tint("pine-pollen-spent", { en: "Spent pollen cones", de: "Verblühte Pollenzapfen" }, C.spent),
    tint("pine-conelet", { en: "Female conelet", de: "Weibliches Zäpfchen" }, C.conelet),
    tint("pine-conelet-set", { en: "First-year conelet", de: "Einjähriges Zäpfchen" }, C.coneletOld),
    tint("pine-cone-green", { en: "Green cone", de: "Grüner Zapfen" }, C.cone, { emissivity: 0.95 }),
    tint("pine-cone-ripe", { en: "Ripe cone", de: "Reifer Zapfen" }, C.ripe, { emissivity: 0.94 }),
    tint("pine-cone-old", { en: "Open old cone", de: "Offener alter Zapfen" }, C.old, { emissivity: 0.94 }),
    tint("pine-needles-old", { en: "Old yellow needles", de: "Alte gelbe Nadeln" }, C.straw),
    tint("pine-litter", { en: "Needle litter", de: "Nadelstreu" }, C.litter, { emissivity: 0.95 }),
    tint("season-snow", { en: "Snow", de: "Schnee" }, C.snow, { emissivity: 0.97, solarAbsorptivity: 0.2 }),
  ],
  colours: { "stone-pine-bark": "#8f5f46", "stone-pine-bark-upper": "#a36c4b", "stone-pine-needles-sun": C.sun, "stone-pine-needles-shade": C.shade, "stone-pine-wood": "#b38d62" },
  tissues: [
    { id: "bark", title: { en: "Plated bark", de: "Plattenborke" }, materials: ["stone-pine-bark", "stone-pine-bark-upper"], strokes: ["bark-", "limb-lines", "plate-", "plan-limb-", "trunk-dot"], pivot: "centre" },
    { id: "needles-sun", title: { en: "Sunlit needle pads", de: "Besonnte Nadelpolster" }, materials: [SUN], strokes: sunStrokes, pivot: "centre" },
    { id: "needles-shade", title: { en: "Shaded needle pads", de: "Beschattete Nadelpolster" }, materials: [SHADE], strokes: shadeStrokes, pivot: "centre" },
  ],
  parts: [
    part("buds", { en: "Winter buds", de: "Winterknospen" }, "centre", 0.4, { 50: made[50].budSolids! }, { en: "Egg-shaped buds of 2 cm with reflexed brown scales on 150 pad tops at 1:50; smaller than the printable feature from 1:100.", de: "Eiförmige Knospen von 2 cm mit zurückgebogenen braunen Schuppen auf 150 Polsterkuppen bei 1:50; ab 1:100 kleiner als das druckbare Merkmal." }),
    part("candles", { en: "Candles", de: "Kerzen" }, "centre", 14, at("candles"), { en: "Upright shoots of 9 to 21 cm on the top of every pad, each solid half buried so that it grows out of the pad: 240 at 1:50, 150 thicker ones at 1:100, 90 as lines at 1:200, none at 1:500 where the lighter canopy colour carries the stage.", de: "Aufrechte Triebe von 9 bis 21 cm auf jedem Polster, jeder Körper zur Hälfte versenkt, sodass er aus dem Polster wächst: 240 bei 1:50, 150 dickere bei 1:100, 90 als Linien bei 1:200, keine bei 1:500, wo die hellere Kronenfarbe das Stadium trägt." }, "needles-sun"),
    part("pollen-cones", { en: "Pollen cone clusters", de: "Pollenzapfenbüschel" }, "centre", 3, at("pollen"), { en: "Clusters of 5 by 3.5 cm, four a group, on the open flanks and lower pads of the umbrella, where the weaker shoots flower; clusters at 1:50 and 1:100, too small beyond.", de: "Büschel von 5 mal 3,5 cm, vier je Gruppe, an den offenen Flanken und unteren Polstern des Schirms, wo die schwächeren Triebe blühen; Büschel bei 1:50 und 1:100, darüber zu klein." }),
    part("conelets", { en: "Conelets", de: "Zäpfchen" }, "centre", 0.3, { 50: made[50].conelets! }, { en: "Reddish conelets of 1.4 cm at the tips of the outer candles, each one solid with the axis of its shoot, 1:50 only.", de: "Rötliche Zäpfchen von 1,4 cm an den Spitzen der äußeren Kerzen, je ein Körper mit der Achse ihres Triebs, nur bei 1:50." }),
    part("cones", { en: "Ripening cones", de: "Reifende Zapfen" }, "centre", 26, at("cones"), { en: "Nearly round cones of 16.5 by 10.5 cm, a third nestled in the needles, pointing outwards: 60 with scale rows at 1:50, 44 smooth at 1:100, 36 enlarged at 1:200; at 1:500 a cone is 0.3 mm and left out.", de: "Fast kugelige Zapfen von 16,5 mal 10,5 cm, zu einem Drittel in den Nadeln, nach außen weisend: 60 mit Schuppenreihen bei 1:50, 44 glatte bei 1:100, 36 vergrößerte bei 1:200; bei 1:500 misst ein Zapfen 0,3 mm und entfällt." }, "limb-bark"),
    part("cones-old", { en: "Last year's cones", de: "Vorjährige Zapfen" }, "centre", 20, at("conesOld"), { en: "The same places as the ripening cones, 7 % larger: the ripe cone of the year before, which hides the small green one until it falls.", de: "Dieselben Plätze wie die reifenden Zapfen, 7 % größer: der reife Zapfen des Vorjahrs, der den kleinen grünen verbirgt, bis er fällt." }, "limb-bark"),
    part("old-needles", { en: "Yellowing old needles", de: "Vergilbende alte Nadeln" }, "centre", 9, at("oldNeedles"), { en: "Flat straw-yellow patches of old needles in the underside of the pads, 80 at 1:50 and 40 at 1:100; no feature beyond.", de: "Flache strohgelbe Flecken alter Nadeln in der Unterseite der Polster, 80 bei 1:50 und 40 bei 1:100; darüber kein Merkmal." }, "needles-shade"),
    part("needle-litter", { en: "Needle carpet", de: "Nadelteppich" }, "centre", 60, at("litter"), { en: "Bunches of needles strewn thinly under the crown, thicker near the stem, no closed carpet: 90 handfuls of 16 at 1:50, 56 of 11 at 1:100, 26 of eight at 1:200, ten of five at 1:500, each mark raised to the printable size.", de: "Nadelbüschel, dünn unter der Krone verstreut, zum Stamm hin dichter, kein geschlossener Teppich: 90 Handvoll von je 16 bei 1:50, 56 von je 11 bei 1:100, 26 von je acht bei 1:200, zehn von je fünf bei 1:500, jedes Zeichen auf die druckbare Größe gebracht." }),
    part("snow", { en: "Wet snow", de: "Nassschnee" }, "centre", 900, at("snow"), { en: "Drifts on the skyward skin of the pads, 7 to 10 cm deep, wider and fewer with every coarser scale.", de: "Wehen auf der himmelwärts gerichteten Oberfläche der Polster, 7 bis 10 cm hoch, mit jedem gröberen Maßstab breiter und weniger." }),
  ],
  stages: [
    { stage: "winter-rest", title: titles["winter-rest"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, "pine-needles-winter"), "needles-shade": look(1) }, parts: { buds: look(1, [0.8, 1]), cones: look(1, 0.38), "cones-old": look(1), conelets: look(1, 1, "pine-conelet-set"), "old-needles": look([1, 0]), "needle-litter": look(1, [1, 0.94]) }, notes: { en: "Dull dark umbrella with closed buds; glossy brown ripe cones, the last yellow needles drop.", de: "Stumpf dunkler Schirm mit geschlossenen Knospen; glänzend braune reife Zapfen, die letzten gelben Nadeln fallen." } },
    { stage: "candles", title: titles.candles!, tissues: { bark: look(1), "needles-sun": look(1, 1, ["pine-needles-winter", SUN]), "needles-shade": look(1) }, parts: { candles: look(1, [0.14, 1]), cones: look(1, [0.38, 0.48]), "cones-old": look(1, 1, ["pine-cone-ripe", "pine-cone-old"]), conelets: look(1, 1, "pine-conelet-set"), "needle-litter": look(1, [0.94, 0.88]) }, notes: { en: "The buds stretch into upright light brown candles above the umbrella; last year's cones grey and open.", de: "Die Knospen strecken sich zu aufrechten hellbraunen Kerzen über dem Schirm; die vorjährigen Zapfen vergrauen und öffnen sich." } },
    { stage: "flowering", title: titles.flowering!, tissues: { bark: look(1), "needles-sun": look(1, 1, [SUN, "pine-needles-fresh"]), "needles-shade": look(1) }, parts: { candles: look(1, [1, 1.15], ["pine-candle", "pine-shoot"]), "pollen-cones": look(1, [0.5, 1], ["pine-pollen-young", "pine-pollen"]), conelets: look(1, [0.5, 1]), cones: look(1, [0.48, 0.72]), "cones-old": look([1, 0.15], 1, "pine-cone-old"), "needle-litter": look(1, [0.88, 0.84]) }, notes: { en: "Yellow-orange pollen clusters on the flanks below the greening candles, reddish conelets at their tips; the old open cones fall and the green ones behind them swell.", de: "Gelborange Pollenbüschel an den Flanken unter den ergrünenden Kerzen, rötliche Zäpfchen an ihren Spitzen; die alten offenen Zapfen fallen, die grünen dahinter schwellen." } },
    { stage: "full-foliage", title: titles["full-foliage"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, ["pine-needles-fresh", SUN]), "needles-shade": look(1) }, parts: { candles: look(1, [1.15, 0.05], ["pine-shoot", SUN]), "pollen-cones": look([1, 0], 1, ["pine-pollen", "pine-pollen-spent"]), conelets: look(1, 1, ["pine-conelet", "pine-conelet-set"]), cones: look(1, [0.72, 1]), "cones-old": look([0.15, 0], 1, "pine-cone-old"), "needle-litter": look(1, [0.84, 0.82]) }, notes: { en: "The young needles close the umbrella; large green cones; spent pollen cones drop.", de: "Die jungen Nadeln schließen den Schirm; große grüne Zapfen; verblühte Pollenzapfen fallen ab." } },
    { stage: "cones-ripe", title: titles["cones-ripe"]!, tissues: { bark: look(1), "needles-sun": look(1, 1, [SUN, "pine-needles-winter"]), "needles-shade": look(1) }, parts: { buds: look([0, 1], 0.8), cones: look(1, 1, ["pine-cone-green", "pine-cone-ripe"]), conelets: look(1, 1, "pine-conelet-set"), "old-needles": look([0, 1]), "needle-litter": look(1, [0.82, 1]) }, notes: { en: "The cones turn glossy red-brown; old needles under the pads turn straw yellow and build up the carpet below.", de: "Die Zapfen werden glänzend rotbraun; alte Nadeln unter den Polstern werden strohgelb und mehren den Teppich darunter." } },
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: { en: "Wet snow lies in drifts on the flat umbrella.", de: "Nassschnee liegt in Wehen auf dem flachen Schirm." } },
    drought: { tissues: { "needles-sun": { share: 1, size: 1, material: "pine-needles-dry" }, "needles-shade": { share: 1, size: 0.97, material: "pine-needles-dry" } }, parts: ["old-needles"], notes: { en: "The canopy dulls to a yellowish grey-green and more old needles yellow.", de: "Die Krone wird stumpf gelblich graugrün, mehr alte Nadeln vergilben." } },
  },
  swatches: swatchesFor({ "pine-needles-winter": "green-light", "pine-needles-fresh": "green-light", "pine-needles-dry": "straw", "pine-candle": "straw", "pine-shoot": "green-light", "pine-bud": "brown", "pine-pollen-young": "yellow", "pine-pollen": "yellow", "pine-pollen-spent": "brown", "pine-conelet": "red", "pine-conelet-set": "brown", "pine-cone-green": "green", "pine-cone-ripe": "brown", "pine-cone-old": "grey", "pine-needles-old": "straw", "pine-litter": "straw", "season-snow": "snow" }),
};
const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, Object.entries(made[scale]).map(([k, v]) => `${k} ${v.length}`).join(", "), "|", census(plant, season, scale).map((c) => `${c.stage} ${c.total}`).join(", "));
