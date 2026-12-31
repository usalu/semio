/** 🌾️ The seasons of common reed (Phragmites australis): straw culms in winter, reddish spears between broken canes, leafy shoots that grow to full height, purplish panicles, grey fluff, golden autumn.
 *
 * `node common-reed.ts [out.json]` writes the season file (default: the catalog).
 *
 * @see ./grass.ts — the swept solids
 * @see ../kit/🟦️.ts — the season kit
 */
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { UP, add, blob, census, look, mul, part, readPlant, sub, tint, unit, writeSeason, type Scale, type Vec } from "../kit/🟦️.ts";
import { arch, between, blade, bodyOf, compass, merged, pointsOf, round, solidOf, spineOf, stalk, sweep, swatchesOf, t, type Mesh } from "./grass.ts";
import { meshes } from "../r8/asset.ts";
import { turned as wavy } from "../r8/leaf.ts";
import { keepSwatches } from "../r8/asset.ts";

const plant = readPlant("common-reed", { wood: ["reed-culm"], foliage: ["reed-leaf"] });
const CULMS = [1, 2, 3, 4, 5, 6, 7, 8, 9];
const calendar = JSON.parse((await import("node:fs")).readFileSync(`${plant.folder}/🌱️habitat/🔣️.json`, "utf8")).habitat.calendar as { id: string; title: { en: string; de: string } }[];
const SCALES: readonly Scale[] = [50, 100, 200, 500];
/** ⛰️ The height of the litter mound at a distance from the middle. */
const mound = (r: number): number => 0.004 + 0.08 * Math.max(0, 1 - (r / 0.66) ** 2);

/** 🥢️ The rolled youngest leaf at the end of a growing culm: a pointed spindle continuing the culm. */
function rolledLeaf(spine: readonly Vec[], key: string, length: number, girth: number): Mesh {
  const top = spine[spine.length - 1]!;
  const dir = unit(add(unit(sub(top, spine[spine.length - 2]!)), [between(`${key}/x`, -0.12, 0.12), 0, between(`${key}/z`, -0.12, 0.12)]));
  const path = arch(add(top, mul(dir, -0.03)), dir, length, 5, (s) => 0.35 * s);
  return sweep(path, (_, s) => round(Math.max(0.0012, girth * (1 - s) ** 0.8), 6));
}

//#region 🌱️ Growth
/** 🟫️ The top of the litter mat of the plant at a place: the highest point of its skin over that place. */
const MAT = (() => { const solid = bodyOf(plant, 50).find((entry) => entry.id === "litter")!; const v = pointsOf(plant, solid); return (solid.kind === "polyhedron" ? solid.triangles : []).map(([a, b, c]) => [v[a]!, v[b]!, v[c]!] as const); })();
const matAt = (x: number, z: number): number => {
  let top = 0;
  for (const [a, b, c] of MAT) {
    const d = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2]);
    if (Math.abs(d) < 1e-12) continue;
    const u = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / d;
    const w = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / d;
    if (u >= 0 && w >= 0 && u + w <= 1) top = Math.max(top, u * a[1] + w * b[1] + (1 - u - w) * c[1]);
  }
  return top;
};

/** 📍️ Where the spears of spring stand: the foot of every culm and of every side shoot, each with its full length. */
const SPEARS: readonly { bone: string; length: number }[] = [...CULMS.map((k) => ({ bone: `culm-${k}a`, length: [0.72, 0.8, 0.76, 0.62, 0.55, 0.5, 0.68, 0.6, 0.45][k - 1]! })), { bone: "shoot-1", length: 0.38 }, { bone: "shoot-2", length: 0.3 }, { bone: "shoot-3", length: 0.34 }];
const spearPath = (bone: string, length: number): Vec[] => {
  const frame = plant.frames[bone]!;
  const foot: Vec = [frame.o[0], matAt(frame.o[0], frame.o[2]) - 0.012, frame.o[2]];
  const path = arch(foot, unit(add(mul(unit([frame.o[0], 0, frame.o[2]]), 0.05 + 0.06 * between(`spear/${bone}`, 0, 1)), UP)), length, 6, () => 0, () => 0, -1);
  path[0] = foot;
  return path;
};

/** 📌️ The buried point of a spear, on the axis of its bone, which holds the spear to its place while it grows. */
const spike = (bone: string, girth: number): Mesh => {
  const { o, u } = plant.frames[bone]!;
  const at = add(o, mul(u, (matAt(o[0], o[2]) - 0.03 - o[1]) / u[1]));
  return sweep([at, add(at, mul(u, 0.05))], (i) => round(i === 0 ? 0.0004 : girth, 6));
};

/** 🌱️ The spears of spring: one upright, pointed green shoot at the foot of every culm and side shoot, 30 to 80 cm at full size, stout below and drawn out to a point, the leaves still rolled around it. */
function spears(scale: Scale): VolumeSolid[] {
  const girth = scale === 50 ? 0.014 : scale === 100 ? 0.018 : scale === 200 ? 0.022 : 0.05;
  return SPEARS.map(({ bone, length }, i) => solidOf(plant, bone, `spear-${i + 1}`, sweep(spearPath(bone, length), (_, s) => round(girth * (s < 0.4 ? 1 : 1 - ((s - 0.4) / 0.6) ** 1.2 * 0.92), 6)), { material: "reed-shoot", tone: 0.45 })).concat(firstLeaves(scale), sheaths(scale), (scale === 500 ? [] : SPEARS).map(({ bone }, i) => solidOf(plant, bone, `root-${i + 1}`, spike(bone, girth), { material: "reed-shoot", tone: 0.45 }))).map((solid) => ({ ...solid, tags: [`organ-spear-${solid.id.split("-")[1]}`] }) as VolumeSolid);
}

/** 🍃️ The first leaves of the spears at 1:50 and 1:100: two or three a spear, narrow and pointed, leaving it one above the other to both sides, steep at first and arching over. */
function firstLeaves(scale: Scale): VolumeSolid[] {
  if (scale > 100) return [];
  return SPEARS.flatMap(({ bone, length }, i) => { const path = spearPath(bone, length); const top = path.length - 1; return Array.from({ length: length > 0.6 ? 3 : 2 }, (_, k) => {
    const s = 0.42 + 0.2 * k;
    const j = Math.min(top - 1, Math.floor(s * top));
    const from = add(path[j]!, mul(sub(path[j + 1]!, path[j]!), s * top - j));
    const away = compass(0.5 + 2.4 * i + k * Math.PI + between(`first/${i}/${k}`, -0.4, 0.4));
    const long = length * (0.42 - 0.07 * k);
    const line = arch(from, unit(add(mul(away, 0.42), UP)), long, 7, (t0) => 1.25 * t0 * t0 + 0.2 * t0);
    return blade(plant, bone, `first-${i + 1}-${k + 1}`, line, (t0) => (scale === 50 ? 0.026 : 0.036) * Math.max(0.12, Math.sin(Math.PI * Math.min(1, 0.16 + 0.84 * t0)) ** 0.8), scale === 50 ? 0.004 : 0.008, { material: "reed-leaf-young", tone: 0.6 });
  }); });
}

/** 🧥️ The reddish sheaths around the lower third of every spear, a little stouter than the spear they wrap. */
function sheaths(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  const girth = scale === 50 ? 0.0175 : scale === 100 ? 0.022 : 0.025;
  return SPEARS.map(({ bone, length }, i) => solidOf(plant, bone, `sheath-${i + 1}`, sweep(spearPath(bone, length).slice(0, 3), (_, s) => round(girth * (1 - 0.12 * s), 6)), { material: "reed-sheath", tone: 0.4 }));
}

/** 🎍️ The lower culm with its leaves as one solid per culm; with `spear` the rolled youngest leaf stands at its end. */
const lowers = (prefix: string, spear: boolean) => (scale: Scale): VolumeSolid[] => {
  const body = bodyOf(plant, scale);
  return CULMS.map((k) => {
    const culm = body.find((solid) => solid.id === `culm-${k}a`)!;
    const leaves = body.filter((solid) => solid.bone === `culm-${k}a` && solid.material === "reed-leaf");
    const extra = spear ? [rolledLeaf(spineOf(plant, culm, 8), `roll/${k}`, 0.34 + 0.02 * (k % 3), scale === 50 ? 0.007 : scale === 100 ? 0.011 : scale === 200 ? 0.02 : 0.045)] : [];
    return merged(plant, `culm-${k}a`, `${prefix}-${k}`, [culm, ...leaves], extra, { material: "reed-leaf-young", tone: 0.5, slender: true });
  });
};

/** 🎋️ The upper culm with its leaves and the rolled youngest leaf as one solid per culm: the top that rises out of the lower culm. */
function tops(scale: Scale): VolumeSolid[] {
  const body = bodyOf(plant, scale);
  return CULMS.map((k) => {
    const culm = body.find((solid) => solid.id === `culm-${k}b`)!;
    const leaves = body.filter((solid) => solid.bone === `culm-${k}b` && solid.material === "reed-leaf");
    const roll = rolledLeaf(spineOf(plant, culm, 8), `top/${k}`, 0.28 + 0.02 * (k % 4), scale === 50 ? 0.006 : scale === 100 ? 0.01 : scale === 200 ? 0.018 : 0.04);
    return merged(plant, `culm-${k}b`, `top-${k}`, [culm, ...leaves], [roll], { material: "reed-leaf-young", tone: 0.5, slender: true });
  });
}

/** 🌿️ The three late side shoots with their leaves, one solid each, so that they grow as a whole. */
function sideShoots(scale: Scale): VolumeSolid[] {
  const body = bodyOf(plant, scale);
  return [1, 2, 3].map((k) => merged(plant, `shoot-${k}`, `side-${k}`, body.filter((solid) => solid.bone === `shoot-${k}`), [], { material: "reed-leaf-young", tone: 0.5, slender: true }));
}
//#endregion

//#region 🍂️ Remains
/** 🦴️ Last year's stand as straw stubble: many short, straw-yellow stubs of cut and snapped canes standing upright all over the litter, a few of them knee-high. */
function stubs(scale: Scale): VolumeSolid[] {
  if (scale === 50 || scale === 100) {
    const wide = scale === 50 ? 0.019 : 0.026;
    return Array.from({ length: scale === 50 ? 34 : 22 }, (_, i) => i).flatMap((i): VolumeSolid[] => {
      const key = `cane/${i}`;
      const azimuth = i * 2.39996 + 0.8;
      const at = mul(compass(azimuth), 0.08 + 0.48 * Math.sqrt((i + 0.5) / 34));
      if (at[2] < -0.3) return [];
      const foot = add(at, [0, matAt(at[0], at[2]) - 0.01, 0]);
      const lean = unit(add(UP, mul(compass(azimuth + between(`${key}/yaw`, -1.5, 1.5)), between(`${key}/lean`, 0.02, 0.24))));
      const height = i % 5 === 2 ? between(`${key}/tall`, 0.36, 0.52) : between(`${key}/h`, 0.12, 0.28);
      const node = (h: number): [number, number, number, number][] => [[h - 0.03, 0.4, 0.4, 0], [h, 0.52, 0.52, 0], [h + 0.03, 0.4, 0.4, 0]];
      const cane = { ...meshes(plant, { material: "reed-stubble", tone: 0.7, prefix: "cane" }, [{ bone: "root-plate", mesh: wavy(foot, lean, height, wide, 3, [[0, 0.46, 0.44, 0], ...node(0.34), ...node(0.72), [1, 0.4, 0.38, i % 3 === 0 ? 0.12 : 0.05]]) }])[0], id: `stub-old-${i + 1}` } as VolumeSolid;
      if (i % 3 !== 1) return [cane];
      const line = arch(add(foot, mul(lean, height * 0.72)), unit(add(mul(compass(azimuth + 1.2), 0.9), mul(UP, 0.5))), 0.26 + 0.1 * between(`${key}/leaf`, 0, 1), 6, (t0) => 2.3 * t0);
      return [cane, blade(plant, "root-plate", `rag-old-${i + 1}`, line, (t0) => (scale === 50 ? 0.024 : 0.034) * Math.max(0.15, Math.sin(Math.PI * Math.min(1, 0.2 + 0.8 * t0))), scale === 50 ? 0.004 : 0.008, { material: "reed-leaf-straw", tone: 0.75 })];
    });
  }
  const [count, radius] = scale === 50 ? [30, 0.003] : scale === 100 ? [20, 0.0055] : scale === 200 ? [10, 0.011] : [5, 0.05];
  return Array.from({ length: count }, (_, i) => {
    const key = `stub/${i}`;
    const azimuth = i * 2.39996 + 0.8;
    const r = 0.06 + 0.5 * Math.sqrt((i + 0.5) / count);
    const at = mul(compass(azimuth), r);
    const foot = add(at, [0, matAt(at[0], at[2]) - 0.012, 0]);
    const lean = between(`${key}/lean`, 0, 0.11);
    const up = unit(add(mul(UP, Math.cos(lean)), mul(compass(azimuth + between(`${key}/yaw`, -1.5, 1.5)), Math.sin(lean))));
    const height = Math.max(scale === 500 ? 0.22 : 0, i % 7 === 3 ? between(`${key}/tall`, 0.34, 0.5) : between(`${key}/h`, 0.06, 0.26));
    const standing = arch(foot, up, height, 3, () => 0.02);
    return stalk(plant, "root-plate", `stub-old-${i + 1}`, standing, (s) => radius * (1 - 0.2 * s), 6, { material: "reed-stubble", tone: 0.7, slender: true });
  });
}

/** 🍂️ Shed leaves on the litter: flat, straw-coloured blades lying as they fell, following the mound. */
function fallen(scale: Scale): VolumeSolid[] {
  if (scale === 500) return [];
  const [count, width] = scale === 50 ? [38, 0.022] : scale === 100 ? [22, 0.03] : [10, 0.05];
  return Array.from({ length: count }, (_, i) => {
    const key = `fallen/${scale}/${i}`;
    const azimuth = i * 2.39996 + 0.2;
    const r = 0.1 + 0.42 * Math.sqrt((i + 0.5) / count);
    const heading = azimuth + between(`${key}/turn`, 0.6, 2.5);
    const length = between(`${key}/len`, 0.26, 0.46);
    const start = mul(compass(azimuth), r);
    const path = Array.from({ length: 5 }, (_, j) => {
      const p = add(start, mul(compass(heading + 0.25 * (j / 4 - 0.5) * between(`${key}/curl`, -2, 2)), (j / 4 - 0.5) * length));
      return [p[0], mound(Math.hypot(p[0], p[2])) + 0.006 + 0.012 * between(`${key}/lift/${j}`, 0, 1), p[2]] as Vec;
    });
    return { ...blade(plant, "root-plate", `fallen-${String(i + 1).padStart(2, "0")}`, path, (s) => width * Math.sin(Math.PI * (0.12 + 0.82 * s)) ** 0.7, 0.002, { material: "reed-leaf-straw", tone: 0.7 }) };
  });
}
//#endregion

//#region ❄️ Snow
/** ❄️ Snow on the litter between the culms: flat lumps on the mound. */
function snowLitter(scale: Scale): VolumeSolid[] {
  const dress = { material: "snow", tone: 0.96, prefix: "snow-litter" };
  if (scale === 500) return [blob(plant, "root-plate", [0, 0.09, 0], [1, 0, 0], UP, [0.5, 0.06, 0.5], dress, 1)];
  const lumps: [number, number, number, number][] = [[0.05, 0.3, 0.2, 0.045], [0.3, 1.4, 0.17, 0.04], [0.33, 3.1, 0.19, 0.045], [0.3, 4.9, 0.16, 0.04], [0.5, 0.2, 0.13, 0.03], [0.52, 2.3, 0.14, 0.03], [0.5, 4.0, 0.12, 0.03]];
  return lumps.slice(0, scale === 200 ? 4 : 7).map(([r, a, size, depth], i) => blob(plant, "root-plate", add(mul(compass(a), r), [0, mound(r) + depth * 0.4, 0]), compass(a + 0.9), UP, [size * 1.25, depth, size], dress, i + 1));
}
//#endregion

const each = (make: (scale: Scale) => VolumeSolid[]) => Object.fromEntries(SCALES.map((scale) => [scale, make(scale)]));
const numbered = (make: (k: number) => string): string[] => CULMS.map(make);
const stage = (id: string, tissues: StageBody["tissues"], parts: StageBody["parts"], en: string, de: string): StageBody => ({ stage: id, title: calendar.find((c) => c.id === id)!.title, tissues, parts, notes: t(en, de) });
const none = { "culm-lower": look(0), "culm-upper": look(0), shoots: look(0), leaves: look(0), "shoot-leaves": look(0), panicles: look(0), "panicle-branches": look(0), litter: look(1), "old-culms": look(0) };
const merge = t("The solids of the plant itself at every scale, joined per culm so that they grow as one.", "Die Körper der Pflanze selbst in jedem Maßstab, je Halm vereint, damit sie als Ganzes wachsen.");

const season: Season = {
  asset: "common-reed",
  provenance: { author: "semio", method: "handcrafted", created: "2026-12-30", notes: t("Seasons of Phragmites australis after the habitat calendar; growth is modelled by the plant's own culms and leaves joined per culm, colours after the stage descriptions of the calendar and its references (grey-green leaves, purplish-brown panicles turning grey and silky, straw-yellow winter culms).", "Jahreslauf von Phragmites australis nach dem Habitatkalender; das Wachstum zeigen die eigenen Halme und Blätter der Pflanze, je Halm vereint, Farben nach den Stadienbeschreibungen des Kalenders und seinen Quellen (graugrüne Blätter, violettbraune, grau und seidig werdende Rispen, strohgelbe Winterhalme).") },
  poses: { calm: t("Calm", "Windstill"), windy: t("Fresh breeze", "Frische Brise"), storm: t("Gale", "Sturm") },
  summary: t("A patch of common reed (Phragmites australis) 3 m tall, 1.56 m wide and 1.37 m deep at the edge of a reed bed: nine slender culms rising from a creeping rhizome, each with ten long, two-ranked leaves that spread and droop at the tip, dense panicles nodding to one side, three leafy side shoots and last year's broken culms in the litter.", "Ein Bestand Schilfrohr (Phragmites australis), 3 m hoch, 1,56 m breit und 1,37 m tief am Rand eines Röhrichts: neun schlanke Halme aus einem kriechenden Rhizom, jeder mit zehn langen, zweizeiligen, abstehenden und an der Spitze überhängenden Blättern, dichte, einseitig nickende Rispen, drei beblätterte Seitentriebe und die geknickten Halme des Vorjahrs in der Streu."),
  materials: [
    tint("reed-shoot", t("Fresh green young shoot", "Frischgrüner junger Trieb"), "#86a25a"),
    tint("reed-sheath", t("Reddish sheath of a young shoot", "Rötliche Scheide eines jungen Triebs"), "#a06a52"),
    tint("reed-stubble", t("Straw stubble of last year's canes", "Strohstoppeln der vorjährigen Halme"), "#c6a55e", { emissivity: 0.9 }),
    tint("reed-leaf-young", t("Fresh young reed leaves", "Frische junge Schilfblätter"), "#8fa47a"),
    tint("reed-leaf-dull", t("Dull late-summer leaves", "Stumpfe Spätsommerblätter"), "#87906a"),
    tint("reed-leaf-golden", t("Golden autumn leaves", "Goldene Herbstblätter"), "#c3a55b"),
    tint("reed-leaf-straw", t("Straw-coloured dead leaves", "Strohfarbene tote Blätter"), "#ccb98b"),
    tint("reed-leaf-dry", t("Rolled dry leaves", "Eingerollte trockene Blätter"), "#a3a27a"),
    tint("reed-leaf-snowed", t("Snow-dusted leaves", "Verschneite Blätter"), "#d3d6cc"),
    tint("reed-culm-straw", t("Straw-yellow winter culm", "Strohgelber Winterhalm"), "#d0bc85", { emissivity: 0.9 }),
    tint("reed-bleached", t("Bleached old cane", "Ausgebleichter alter Halm"), "#d5caab", { emissivity: 0.9 }),
    tint("reed-panicle-ripe", t("Grey-brown ripe panicle", "Graubraune reife Rispe"), "#8b796a", { emissivity: 0.9 }),
    tint("reed-panicle-fluffy", t("Grey fluffy panicle", "Graue flauschige Rispe"), "#b2a89b", { emissivity: 0.9 }),
    tint("reed-panicle-faded", t("Faded winter panicle", "Verblasste Winterrispe"), "#9b907f", { emissivity: 0.9 }),
    tint("reed-panicle-snowed", t("Snow-laden panicle", "Schneebeladene Rispe"), "#d2cfcb", { emissivity: 0.95 }),
    tint("snow", t("Snow", "Schnee"), "#f2f5f7", { emissivity: 0.98, solarAbsorptivity: 0.2 }),
  ],
  colours: { "reed-leaf": "#7f9272", "reed-culm": "#93a06c", "reed-litter": "#a39373", "reed-panicle": "#6e4f55" },
  tissues: [
    { id: "culm-lower", title: t("Culms, lower part", "Halme, unterer Teil"), materials: ["reed-culm"], ids: [...numbered((k) => `culm-${k}a`), "stalk-", "culm-a", "outer-culm", ...numbered((k) => `stem-${k}-lower`)], pivot: "base" },
    { id: "culm-upper", title: t("Culms, upper part", "Halme, oberer Teil"), materials: ["reed-culm"], ids: [...numbered((k) => `culm-${k}b`), "upper-stalk-", "culm-b", "elbow-", "outer-elbow", ...numbered((k) => `stem-${k}-upper`)], pivot: "base" },
    { id: "shoots", title: t("Side shoots", "Seitentriebe"), materials: ["reed-culm"], ids: ["shoot-"], pivot: "base" },
    { id: "leaves", title: t("Leaves of the culms", "Blätter der Halme"), materials: ["reed-leaf"], ids: [...numbered((k) => `leaf-${k}`), "culm-", "lance-", "stalk-", "upper-stalk-", "blade-", "bent-", "reed-blade-"], regions: ["leaves"], pivot: "base" },
    { id: "shoot-leaves", title: t("Leaves of the side shoots", "Blätter der Seitentriebe"), materials: ["reed-leaf"], ids: ["leaf-s", "shoot-", "helical-leaf"], pivot: "base" },
    { id: "panicles", title: t("Panicles", "Rispen"), materials: ["reed-panicle"], ids: ["rachis-", "panicle-", "plume-", "head", "wind-plume", "lit-joint", "elbow-", "seed-head-"], regions: ["panicles"], pivot: "base" },
    { id: "panicle-branches", title: t("Panicle branches", "Rispenäste"), materials: ["reed-panicle"], ids: ["branch-", "awn-"], pivot: "base" },
    { id: "litter", title: t("Litter mat", "Streuschicht"), materials: ["reed-litter"], ids: ["litter", "woven-mat", "tussock", "marsh-litter"], pivot: "base" },
    { id: "old-culms", title: t("Last year's leaning culms", "Schräg stehende Halme des Vorjahrs"), materials: ["reed-litter"], ids: ["dead-culm-"], pivot: "base" },
  ],
  parts: [
    part("spring-spears", t("Spring spears", "Frühjahrssprosse"), "base", 0.3, each(spears), t("Twelve upright spears at every scale, one at the foot of every culm and side shoot, 28 mm thick at 1:50 and thickened towards the coarse scales; a reddish sheath wraps the lower third of each down to 1:200; at 1:50 and 1:100 each carries two or three narrow pointed first leaves that arch over to both sides.", "Zwölf aufrechte Sprosse in jedem Maßstab, je einer am Fuß jedes Halms und Seitentriebs, 28 mm dick bei 1:50 und zu den groben Maßstäben hin verdickt; eine rötliche Scheide umhüllt bis 1:200 das untere Drittel; bei 1:50 und 1:100 trägt jeder zwei bis drei schmale, spitze erste Blätter, die sich nach beiden Seiten überbiegen."), "culms"),
    part("young-culms", t("Young leafy culms", "Junge beblätterte Halme"), "base", 1.2, each(lowers("young", true)), merge, "leaves"),
    part("grown-lowers", t("Lower culms in leaf", "Untere Halme im Laub"), "base", 1.2, each(lowers("lower", false)), merge, "leaves"),
    part("rising-tops", t("Rising culm tops", "Aufsteigende Halmspitzen"), "base", 0.8, each(tops), merge, "leaves"),
    part("side-shoots", t("Growing side shoots", "Wachsende Seitentriebe"), "base", 0.3, each(sideShoots), merge, "leaves"),
    part("old-stubs", t("Last year's broken canes", "Geknickte Halme des Vorjahrs"), "base", 0.5, each(stubs), t("1:50: some 30 broken canes of 12 to 28 cm and 19 mm with two nodes each, every fifth knee-high, a dry leaf hanging from every third; 1:100: some 20 of 26 mm; 10 and 5 thicker ones at the coarser scales.", "1:50: rund 30 geknickte Halme von 12 bis 28 cm und 19 mm mit je zwei Knoten, jeder fünfte kniehoch, an jedem dritten ein trockenes Blatt; 1:100: rund 20 von 26 mm; 10 und 5 dickere in den gröberen Maßstäben."), "culms"),
    part("fallen-leaves", t("Shed leaves on the litter", "Abgeworfene Blätter auf der Streu"), "centre", 0.2, each(fallen), t("38 leaves at 1:50, 22 at 1:100, 10 broad ones at 1:200; none at 1:500, where they merge with the litter.", "38 Blätter bei 1:50, 22 bei 1:100, 10 breite bei 1:200; keine bei 1:500, wo sie in der Streu aufgehen.")),
    part("snow-litter", t("Snow on the litter", "Schnee auf der Streu"), "centre", 0, each(snowLitter), t("Seven lumps, four at 1:200, one cap at 1:500.", "Sieben Polster, vier bei 1:200, eine Decke bei 1:500.")),
  ],
  stages: [
    stage("winter-straw", { "culm-lower": look(1, 1, "reed-culm-straw"), "culm-upper": look(1, 1, "reed-culm-straw"), shoots: look(1, 1, "reed-culm-straw"), leaves: look([0.6, 0.08], 1, ["reed-leaf-golden", "reed-leaf-straw"]), "shoot-leaves": look([0.6, 0.1], 1, ["reed-leaf-golden", "reed-leaf-straw"]), panicles: look(1, [1.08, 0.95], ["reed-panicle-fluffy", "reed-panicle-faded"]), "panicle-branches": look([1, 0.5], [1.08, 0.95], ["reed-panicle-fluffy", "reed-panicle-faded"]), litter: look(1), "old-culms": look(0) }, { "fallen-leaves": look([0.6, 1]) }, "Straw-yellow culms, the leaves shed one after the other, the panicles thinned and faded.", "Strohgelbe Halme, die Blätter fallen nach und nach, die Rispen gelichtet und verblasst."),
    stage("shoots", none, { "old-stubs": look(1), "spring-spears": look(1, [0.3, 1]), "fallen-leaves": look([1, 0.5]) }, "Pointed green spears in reddish sheaths push upright, their first leaves arching over, out of the straw stubble of last year's canes.", "Spitze grüne Sprosse in rötlichen Scheiden, deren erste Blätter sich überbiegen, schieben sich aufrecht aus den Strohstoppeln der vorjährigen Halme."),
    stage("leafing", none, { "young-culms": look(1, [0.55, 1], ["reed-shoot", "reed-leaf-young"]), "old-stubs": look([1, 0.6]), "fallen-leaves": look([0.5, 0]) }, "The shoots lengthen and unfold two-ranked leaves; the youngest stands rolled as a spear at the tip.", "Die Triebe strecken sich und entfalten zweizeilige Blätter; das jüngste steht eingerollt als Spieß an der Spitze."),
    stage("full-leaf", none, { "grown-lowers": look(1, 1, ["reed-leaf-young", "reed-leaf"]), "rising-tops": look(1, [0.15, 1], ["reed-leaf-young", "reed-leaf"]), "side-shoots": look(1, [0.3, 1], ["reed-leaf-young", "reed-leaf"]), "old-stubs": look([0.6, 0]) }, "The culms rise to their full height near 3 m with all their leaves; no panicles yet.", "Die Halme steigen mit allen Blättern auf ihre volle Höhe nahe 3 m; noch keine Rispen."),
    stage("flowering", { "culm-lower": look(1), "culm-upper": look(1), shoots: look(1), leaves: look(1), "shoot-leaves": look(1), panicles: look([0, 1, 1, 1, 1, 1, 1, 1, 1], [0.4, 1, 1, 1, 1, 1, 1, 1, 1]), "panicle-branches": look([0, 0, 0.6, 1, 1, 1, 1, 1, 1]), litter: look(1), "old-culms": look(0) }, {}, "The panicles push out of the top leaves one after the other and spread their branches; from the middle of the stage the plant as drawn: dense purplish-brown panicles nodding above grey-green foliage.", "Die Rispen schieben sich nacheinander aus den obersten Blättern und breiten ihre Äste aus; ab der Mitte des Stadiums die Pflanze wie gezeichnet: dichte violettbraune Rispen nicken über graugrünem Laub."),
    stage("seed-ripe", { "culm-lower": look(1), "culm-upper": look(1), shoots: look(1), leaves: look(1, 1, ["reed-leaf", "reed-leaf-dull"]), "shoot-leaves": look(1, 1, ["reed-leaf", "reed-leaf-dull"]), panicles: look(1, [1, 1.05], ["reed-panicle", "reed-panicle-ripe"]), "panicle-branches": look(1, [1, 1.05], ["reed-panicle", "reed-panicle-ripe"]), litter: look(1), "old-culms": look(0) }, {}, "Panicles turn grey-brown and silky; the leaves dull.", "Die Rispen werden graubraun und seidig; die Blätter stumpf."),
    stage("autumn-yellow", { "culm-lower": look(1, 1, ["reed-culm", "reed-culm-straw"]), "culm-upper": look(1, 1, ["reed-culm", "reed-culm-straw"]), shoots: look(1, 1, ["reed-culm", "reed-culm-straw"]), leaves: look([1, 0.6], 1, ["reed-leaf-dull", "reed-leaf-golden"]), "shoot-leaves": look([1, 0.6], 1, ["reed-leaf-dull", "reed-leaf-golden"]), panicles: look(1, [1.05, 1.08], ["reed-panicle-ripe", "reed-panicle-fluffy"]), "panicle-branches": look(1, [1.05, 1.08], ["reed-panicle-ripe", "reed-panicle-fluffy"]), litter: look(1), "old-culms": look(0) }, { "fallen-leaves": look([0, 0.6]) }, "Culms and leaves turn golden to straw-yellow, the first leaves fall, the panicles are grey and fluffy.", "Halme und Blätter werden golden bis strohgelb, die ersten Blätter fallen, die Rispen sind grau und flauschig."),
  ],
  weather: {
    snow: { tissues: { leaves: { share: 0.9, size: 1, material: "reed-leaf-snowed" }, "shoot-leaves": { share: 0.9, size: 1, material: "reed-leaf-snowed" }, panicles: { share: 1, size: 0.95, material: "reed-panicle-snowed" }, "panicle-branches": { share: 0.8, size: 0.9, material: "reed-panicle-snowed" } }, parts: ["snow-litter"], pose: "snow", notes: t("Snow lies on the litter and clings to panicles and leaves; some leaves break off.", "Schnee liegt auf der Streu und haftet an Rispen und Blättern; einzelne Blätter brechen ab.") },
    drought: { tissues: { leaves: { share: 0.85, size: 0.95, material: "reed-leaf-dry" }, "shoot-leaves": { share: 0.8, size: 0.95, material: "reed-leaf-dry" } }, parts: [], notes: t("On a dried-out bank the leaves roll, yellow from the tip and the lowest fall.", "Am ausgetrockneten Ufer rollen sich die Blätter ein, vergilben von der Spitze her, die untersten fallen.") },
    frost: { tissues: { leaves: { share: 0.85, size: 1, material: "reed-leaf-straw" }, "shoot-leaves": { share: 0.8, size: 1, material: "reed-leaf-straw" } }, parts: [], notes: t("The first frosts kill the leaves: they turn straw-coloured at once.", "Die ersten Fröste töten die Blätter: sie werden schlagartig strohfarben.") },
  },
  swatches: keepSwatches("common-reed", swatchesOf(plant, {
    goofy: { "reed-shoot": "grass", "reed-sheath": "cherry", "reed-stubble": "sunflower", "reed-leaf-young": "grass", "reed-leaf-dull": "grass", "reed-leaf-golden": "sunflower", "reed-leaf-straw": "cream", "reed-leaf-dry": "sunflower", "reed-leaf-snowed": "cream", "reed-culm-straw": "sunflower", "reed-bleached": "cream", "reed-panicle-ripe": "shade", "reed-panicle-fluffy": "cream", "reed-panicle-faded": "shade", "reed-panicle-snowed": "cream", snow: "cream" },
    aquarell: { "reed-shoot": "sap-green-pale", "reed-sheath": "alizarin-pale", "reed-stubble": "yellow-ochre", "reed-leaf-young": "sap-green-pale", "reed-leaf-dull": "sap-green", "reed-leaf-golden": "yellow-ochre", "reed-leaf-straw": "yellow-ochre-pale", "reed-leaf-dry": "yellow-ochre-pale", "reed-leaf-snowed": "shadow-blue", "reed-culm-straw": "yellow-ochre-pale", "reed-bleached": "neutral-tint-pale", "reed-panicle-ripe": "burnt-sienna-pale", "reed-panicle-fluffy": "neutral-tint-pale", "reed-panicle-faded": "neutral-tint-pale", "reed-panicle-snowed": "paper", snow: "paper" },
    manga: { "reed-shoot": "tone-light", "reed-sheath": "tone-dark", "reed-stubble": "white", "reed-leaf-young": "white", "reed-leaf-dull": "tone-light", "reed-leaf-golden": "tone-light", "reed-leaf-straw": "white", "reed-leaf-dry": "tone-light", "reed-leaf-snowed": "white", "reed-culm-straw": "white", "reed-bleached": "white", "reed-panicle-ripe": "tone-dark", "reed-panicle-fluffy": "tone-light", "reed-panicle-faded": "tone-light", "reed-panicle-snowed": "white", snow: "white" },
    futuristic: { "reed-shoot": "holo", "reed-sheath": "magenta", "reed-stubble": "hull-lift", "reed-leaf-young": "holo", "reed-leaf-dull": "visor", "reed-leaf-golden": "hull-lift", "reed-leaf-straw": "hull-lift", "reed-leaf-dry": "hull-lift", "reed-leaf-snowed": "holo", "reed-culm-straw": "hull-lift", "reed-bleached": "hull-lift", "reed-panicle-ripe": "hull", "reed-panicle-fluffy": "holo", "reed-panicle-faded": "hull", "reed-panicle-snowed": "glow", snow: "glow" },
    retro: { "reed-shoot": "teal-flat", "reed-sheath": "burnt-orange-flat", "reed-stubble": "mustard-flat", "reed-leaf-young": "teal-flat", "reed-leaf-dull": "teal-flat", "reed-leaf-golden": "mustard-flat", "reed-leaf-straw": "mustard-flat", "reed-leaf-dry": "mustard-flat", "reed-leaf-snowed": "cream", "reed-culm-straw": "mustard-flat", "reed-bleached": "cream", "reed-panicle-ripe": "burnt-orange-flat", "reed-panicle-fluffy": "cream", "reed-panicle-faded": "mustard-flat", "reed-panicle-snowed": "cream", snow: "cream" },
  })),
};

const written = writeSeason(plant, season, process.argv[2]);
console.log(written.path, `${(written.bytes / 1024).toFixed(0)} kB`);
for (const scale of SCALES) console.log(`1:${scale}`, census(plant, season, scale).map((row) => `${row.stage} ${row.asset}+${row.parts}`).join(", "));
