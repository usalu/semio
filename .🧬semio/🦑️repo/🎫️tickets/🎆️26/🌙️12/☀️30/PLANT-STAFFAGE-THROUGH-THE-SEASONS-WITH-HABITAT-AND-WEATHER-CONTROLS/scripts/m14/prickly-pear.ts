/** 🌵️ The seasons of the Indian fig opuntia (Opuntia ficus-indica): the year's young pads, buds and cup flowers on the pad margins, the fruits from green ovary to ripe tuna and shrivelled leftover, and snow.
 *
 * `node prickly-pear.ts [--out <file>]`
 *
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/prickly-pear/🌱️habitat/🔣️.json — the calendar and its sources (Arba et al. 2017)
 */
import type { Slug, Vector2, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Season, StageBody } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { SCALES, add, look, mul, readPlant, rnd, sub, tint, unit, type Scale, type Vec } from "../kit/🟦️.ts";
import { swatched, egg, partOf, q, ranked, save, stageTitles, turned, turnedSolid, v3, worldDir, type Paint, type Spot } from "./lib.ts";

const plant = readPlant("prickly-pear");
const bodyOf = (scale: Scale): readonly VolumeSolid[] => (plant.asset.volumes[`${scale}`] as { body: readonly VolumeSolid[] }).body;
type Pad = VolumeSolid & { readonly kind: "extrude"; readonly profile: readonly Vector2[]; readonly from: number; readonly to: number };
const pads = (scale: Scale): Pad[] => bodyOf(scale).filter((solid) => solid.id.startsWith("pad-")) as Pad[];
const bones = plant.asset.rig.bones as readonly { readonly id: Slug; readonly parent: Slug | null; readonly x: number; readonly y: number; readonly z?: number }[];
const childrenOf = (pad: Slug): typeof bones => bones.filter((bone) => bone.parent === pad);

/** 📍️ The margin of a pad at the angle `phi` from its tip (radians, towards +w): the point in the frame of its bone and the outward direction in the plane of the pad. */
function margin(pad: Pad, phi: number): Spot {
  const xs = pad.profile.map(([, x]) => x);
  const mid = (Math.min(...xs) + Math.max(...xs)) * 0.55;
  const want: Vec = [Math.cos(phi), 0, Math.sin(phi)];
  let best: Vec = [0, 0, 0];
  let score = -Infinity;
  for (const [z, x] of pad.profile) {
    const d = unit([x - mid, 0, z]);
    const s = d[0] * want[0] + d[2] * want[2];
    if (s > score) [score, best] = [s, [x, 0, z]];
  }
  return { bone: pad.bone, at: best, dir: unit(sub(best, [mid, 0, 0])) };
}

//#region 🌱️ Young pads
const PAD_PAINT: Paint = { material: "opuntia-cladode-young", tone: 0.58 };
/** 🥏️ The outline of a young pad [z, x], obovate, 1 long. */
const YOUNG: Vector2[] = Array.from({ length: 28 }, (_, i) => {
  const t = (i / 28) * 2 * Math.PI;
  const along = 0.5 - 0.5 * Math.cos(t);
  return [q(0.31 * Math.sin(t) * (0.55 + 0.45 * along) ** 1.2), q(along)] as Vector2;
});

/** 🧷️ The terminal pads that push a new pad, and where: beside the tip, away from the fruits. */
function sprouts(scale: Scale): (Spot & { readonly key: string; readonly length: number; readonly thick: number })[] {
  return pads(scale).filter((pad) => childrenOf(pad.id).every((child) => child.id.startsWith("fruit"))).flatMap((pad) => {
    const fruits = childrenOf(pad.id);
    const count = rnd(`${pad.id}/young`) < 0.62 ? (rnd(`${pad.id}/twin`) < 0.3 ? 2 : 1) : 0;
    return Array.from({ length: count }, (_, k) => {
      const key = `${pad.id}/${k}`;
      const side = fruits.length === 0 ? (rnd(key) < 0.5 ? -1 : 1) : -Math.sign(fruits.reduce((sum, fruit) => sum + (fruit.z ?? 0), 0) || 1);
      const spot = margin(pad, (k === 0 ? side : -side) * (0.52 + 0.33 * rnd(`${key}/phi`)));
      return { ...spot, at: add(spot.at, mul(spot.dir, -0.03)), key, length: 0.17 + 0.1 * rnd(`${key}/length`), thick: pad.to - pad.from };
    });
  });
}

function youngPads(scale: Scale): VolumeSolid[] {
  const places = sprouts(scale);
  const ids = ranked("young-pad", places.length);
  return places.map((site, k): VolumeSolid => {
    const frame = plant.frames[site.bone]!;
    const lean = unit(add(site.dir, [0, 0.35 * (rnd(`${site.key}/lean`) - 0.5), 0]));
    const made: VolumeSolid = { id: ids[k]!, kind: "extrude", bone: site.bone, material: PAD_PAINT.material, role: "body", tone: PAD_PAINT.tone, plane: "zx", profile: YOUNG.map(([z, x]) => [q(z * site.length * (scale === 500 ? 1.25 : 1)), q(x * site.length)] as Vector2), from: q(-site.thick * 0.3), to: q(site.thick * 0.3), transform: { translation: v3(site.at), rotation: turned(plant, { ...site, dir: lean }, worldDir(frame, [0, 1, 0])) } };
    return made;
  });
}
//#endregion

//#region 🌼️ Buds and flowers
const BUD: Paint = { material: "opuntia-bud", tone: 0.5 };
const PETAL: Paint = { material: "opuntia-flower", tone: 0.9 };
const BUD_PROFILE: Vector2[] = [[-0.008, 0], [-0.008, 0.009], [0.008, 0.016], [0.022, 0.019], [0.034, 0.017], [0.043, 0.01], [0.047, 0]];
const CUP_PROFILE: Vector2[] = [[-0.03, 0], [-0.03, 0.012], [0, 0.017], [0.012, 0.027], [0.028, 0.035], [0.044, 0.039], [0.05, 0.036], [0.042, 0.022], [0.034, 0.008], [0.032, 0]];

/** 🌸️ The flower places in blooming order: the top of every fruit of the plant, and rows on the upper margin of the pads of that age that carry none. */
function blooms(scale: Scale): (Spot & { readonly key: string; readonly size: number; readonly fruit: boolean })[] {
  const onFruit = bodyOf(scale).filter((solid) => solid.material === "opuntia-fruit").map((solid) => ({ bone: solid.bone, at: [0, 0, 0] as Vec, dir: [1, 0, 0] as Vec, key: solid.id, size: 0.9 + 0.2 * rnd(`${solid.id}/size`), fruit: true }));
  const bare = pads(scale).filter((pad) => /^pad-[a-e]\d{3}$/.test(pad.id) && childrenOf(pad.id).every((child) => !child.id.startsWith("fruit")));
  const onMargin = bare.flatMap((pad) => [-0.55, -0.1, 0.4].map((phi, k) => {
    const key = `${pad.id}/bloom-${k}`;
    const spot = margin(pad, phi + 0.25 * (rnd(key) - 0.5));
    return { ...spot, at: add(spot.at, mul(spot.dir, -0.01)), key, size: 0.85 + 0.25 * rnd(`${key}/size`), fruit: false };
  }));
  return [...onFruit, ...onMargin].map((site) => ({ site, order: rnd(`${site.key}/order`) })).sort((a, b) => a.order - b.order).map(({ site }) => site);
}

function buds(scale: Scale): VolumeSolid[] {
  if (scale >= 200) return [];
  const places = blooms(scale);
  const ids = ranked("bud", places.length);
  return places.map((site, k) => turnedSolid(plant, ids[k]!, site, BUD_PROFILE, site.size, BUD));
}

function flowers(scale: Scale): VolumeSolid[] {
  const places = blooms(scale);
  if (scale === 500) {
    const rows = pads(500).filter((pad) => /^pad-[a-e]\d{3}$/.test(pad.id));
    const ids = ranked("flower", rows.length);
    return rows.map((pad, k) => { const top = margin(pad, 0); return egg(plant, ids[k]!, { bone: pad.bone, at: top.at, dir: [0, 0, 1] }, [0.13, 0.06, 0.07], 0, PETAL, { transform: { translation: v3(add(top.at, [0.035, 0, 0])) } }); });
  }
  const ids = ranked("flower", places.length);
  const rise = (site: { fruit: boolean }): number => (site.fruit ? 0.04 : 0.012);
  return places.map((site, k) => turnedSolid(plant, ids[k]!, { ...site, at: add(site.at, mul(site.dir, rise(site))) }, scale === 50 ? CUP_PROFILE : [[-0.03, 0], [-0.03, 0.012], [0, 0.017], [0.02, scale === 100 ? 0.034 : 0.04], [0.046, scale === 100 ? 0.038 : 0.044], [0.052, 0]], site.size, PETAL));
}
//#endregion

//#region ❄️ Snow
function snow(scale: Scale): VolumeSolid[] {
  return pads(scale).filter((pad) => childrenOf(pad.id).filter((child) => !child.id.startsWith("fruit")).length < 2).flatMap((pad): VolumeSolid[] => {
    const frame = plant.frames[pad.bone]!;
    const up = unit([frame.u[1], 0, frame.w[1]]);
    const phi = Math.atan2(up[2], up[0]);
    if (frame.u[1] < 0.2 && Math.abs(frame.w[1]) < 0.3) return [];
    const top = margin(pad, phi);
    const along: Vec = [-top.dir[2], 0, top.dir[0]];
    const width = (Math.max(...pad.profile.map(([z]) => z)) - Math.min(...pad.profile.map(([z]) => z))) * 0.36;
    return [egg(plant, `snow-${pad.id}`, { bone: pad.bone, at: top.at, dir: along }, [width, scale === 500 ? 0.06 : 0.035, Math.max((pad.to - pad.from) * 0.75, scale === 500 ? 0.06 : 0.03)], 0, { material: "opuntia-snow", tone: 0.98 })];
  });
}
//#endregion

//#region 📄️ The file
const text = (en: string, de: string) => ({ en, de });
const titles = stageTitles(plant);
const stage = (id: Slug, tissues: { readonly pads: StageBody["tissues"][string]; readonly fruit: StageBody["tissues"][string] }, parts: StageBody["parts"], notes: StageBody["notes"]): StageBody => ({ stage: id, title: titles[id]!, tissues: { ...tissues, wood: look(1, 1, "opuntia-cork"), areoles: look(1, 1, "opuntia-areole") }, parts, notes });

const season: Season = {
  asset: "prickly-pear",
  provenance: { author: "Semio staffage content (seasons, m14)", method: "handcrafted", created: "2026-12-30", notes: text("The pads of the plant stay all year and change colour; the fruits of the plant are its ovaries, small and green under the flowers, ripe in late summer, a few shrivelled in winter. The young pads of the year are a part: they vanish when the next spring begins, where the real plant would keep them as one-year-old pads.", "Die Glieder des Gewächses bleiben das ganze Jahr und wechseln die Farbe; die Früchte des Gewächses sind seine Fruchtknoten, klein und grün unter den Blüten, reif im Spätsommer, einige verschrumpelt im Winter. Die jungen Glieder des Jahres sind ein Teil: sie verschwinden, wenn der nächste Frühling beginnt, wo die wirkliche Pflanze sie als einjährige Glieder behielte.") },
  poses: { fruiting: text("Calm", "Windstill"), "night-stomata-open": text("Night, stomata open (CAM)", "Nacht, Spaltöffnungen offen (CAM)"), windy: text("Windy (10 m/s)", "Windig (10 m/s)"), storm: text("Storm (25 m/s)", "Sturm (25 m/s)") },
  summary: text("An Indian fig opuntia (Opuntia ficus-indica) of 2.6 m: a short woody trunk and four lignified old segments carry forty flat, obovate cladodes (pads) of 24-48 cm in four generations, each growing from the margin of the pad that bore it, most facing east and west; flowers and fruits stand on the upper margins of the one-year-old pads. A CAM plant: its stomata open at night.", "Ein Feigenkaktus (Opuntia ficus-indica) von 2,6 m: ein kurzer verholzter Stamm und vier verholzte alte Glieder tragen vierzig flache, verkehrt eiförmige Kladodien (Glieder) von 24-48 cm in vier Generationen, jedes aus dem Rand des Glieds gewachsen, das es trug, die meisten nach Osten und Westen gerichtet; Blüten und Früchte stehen auf den oberen Rändern der einjährigen Glieder. Eine CAM-Pflanze: ihre Spaltöffnungen öffnen sich nachts."),
  materials: [
    tint("opuntia-cork", text("Corky grey-brown foot", "Verkorkter, graubrauner Fuß"), "#94866c", { emissivity: 0.95 }),
    tint("opuntia-areole", text("Areoles with pale glochids", "Areolen mit hellen Glochiden"), "#dcd6b4", { emissivity: 0.96 }),
    tint("opuntia-cladode-winter", text("Pad in winter, matt grey-green with a violet tinge", "Glied im Winter, matt graugrün mit violettem Hauch"), "#7f8873", { emissivity: 0.97 }),
    tint("opuntia-cladode-spring", text("Plump pad in spring, fresh green", "Pralles Glied im Frühling, frischgrün"), "#74995a", { emissivity: 0.97 }),
    tint("opuntia-cladode-dry", text("Thirsty pad, dull yellowish green", "Durstiges Glied, stumpf gelblichgrün"), "#96995f", { emissivity: 0.97 }),
    tint("opuntia-cladode-frost", text("Frosted pad, violet-brown", "Glied nach Frost, violettbraun"), "#7b6a68", { emissivity: 0.97 }),
    tint("opuntia-cladode-young", text("Young pad, bright green", "Junges Glied, hellgrün"), "#8db45a"),
    tint("opuntia-bud", text("Flower bud on its green ovary", "Blütenknospe auf grünem Fruchtknoten"), "#8aa659"),
    tint("opuntia-flower", text("Fresh flower, yellow", "Frische Blüte, gelb"), "#efc93b"),
    tint("opuntia-flower-old", text("Ageing flower, orange", "Alternde Blüte, orange"), "#e39236"),
    tint("opuntia-fruit-green", text("Unripe fruit, green", "Unreife Frucht, grün"), "#8fa65b"),
    tint("opuntia-fruit-turning", text("Fruit turning, yellowish green", "Frucht im Umfärben, gelblich grün"), "#aeab54"),
    tint("opuntia-fruit-dry", text("Shrivelled leftover fruit", "Verschrumpelte Restfrucht"), "#6c4c3c"),
    tint("opuntia-snow", text("Wet snow", "Nasser Schnee"), "#f2f4f5", { emissivity: 0.98, solarAbsorptivity: 0.15 }),
  ],
  colours: { "opuntia-cladode": "#7b9862", "opuntia-wood": "#8b8372", "opuntia-fruit": "#cd5b33" },
  tissues: [
    { id: "pads", title: text("Pads", "Glieder"), materials: ["opuntia-cladode"], regions: ["young-cladodes", "mature-cladodes"], pivot: "base" },
    { id: "fruit", title: text("Ovaries and fruits", "Fruchtknoten und Früchte"), materials: ["opuntia-fruit"], regions: ["fruit"], pivot: "base" },
    { id: "wood", title: text("Woody trunk and old segments", "Verholzter Stamm und alte Glieder"), materials: ["opuntia-wood"], ids: ["trunk"], regions: ["woody-trunk"], pivot: "base" },
    { id: "areoles", title: text("Areoles", "Areolen"), materials: ["opuntia-wood"], ids: ["areole-"], pivot: "centre" },
  ],
  parts: [
    partOf("young-pads", text("Young pads of the year", "Junge Glieder des Jahres"), "base", 2.5, Object.fromEntries(SCALES.map((s) => [s, youngPads(s)])), text("One or two new pads of 15 to 25 cm beside the tip of about six in ten terminal pads, away from the fruits, at every scale; their conical leaves of 3 to 5 mm are below the printable feature even at 1:50.", "Ein bis zwei neue Glieder von 15 bis 25 cm neben der Spitze von etwa sechs von zehn Endgliedern, abseits der Früchte, in jedem Massstab; ihre kegelförmigen Blättchen von 3 bis 5 mm liegen selbst in 1:50 unter dem druckbaren Mass."), { region: "young-cladodes" }),
    partOf("buds", text("Flower buds", "Blütenknospen"), "base", 0.4, Object.fromEntries(SCALES.map((s) => [s, buds(s)])), text("1:50 and 1:100 a round bud of 4 to 5 cm at every place of a fruit and in rows of three on the pads of that age without fruit; 1:200 and 1:500 none, 0.2 mm and less on paper.", "1:50 und 1:100 eine runde Knospe von 4 bis 5 cm an jedem Platz einer Frucht und in Dreierreihen auf den gleich alten Gliedern ohne Frucht; 1:200 und 1:500 keine, 0,2 mm und weniger auf dem Papier."), { region: "fruit" }),
    partOf("flowers", text("Cup flowers", "Schalenblüten"), "base", 0.5, Object.fromEntries(SCALES.map((s) => [s, flowers(s)])), text("1:50 a cup of 6 to 8 cm on top of each ovary and in the rows; 1:100 and 1:200 the cup as a plain bell; 1:500 one yellow row per flowering pad, a single flower being 0.15 mm.", "1:50 eine Schale von 6 bis 8 cm auf jedem Fruchtknoten und in den Reihen; 1:100 und 1:200 die Schale als schlichte Glocke; 1:500 eine gelbe Reihe je blühendem Glied, eine einzelne Blüte wäre 0,15 mm."), { region: "fruit" }),
    partOf("snow", text("Snow on the pad margins", "Schnee auf den Gliedrändern"), "base", 4, Object.fromEntries(SCALES.map((s) => [s, snow(s)])), text("A ridge of wet snow on the upper margin of every pad that stands free, at every scale.", "Ein Wulst aus nassem Schnee auf dem oberen Rand jedes frei stehenden Glieds, in jedem Massstab."), { region: "mature-cladodes" }),
  ],
  stages: [
    stage("winter-rest", { pads: { ...look(1, 1, ["opuntia-cladode", "opuntia-cladode-winter"]), girth: [0.97, 0.92] }, fruit: look([0.45, 0.12], [0.9, 0.6], ["opuntia-fruit", "opuntia-fruit-dry"]) }, { "young-pads": look(1, 1, ["opuntia-cladode-young", "opuntia-cladode-winter"]) }, text("The pads turn matt and violet-tinged and thin a little; the last fruits shrivel and drop.", "Die Glieder werden matt und violett überhaucht und etwas dünner; die letzten Früchte verschrumpeln und fallen.")),
    stage("budding", { pads: { ...look(1, 1, ["opuntia-cladode-winter", "opuntia-cladode-spring"]), girth: [0.92, 1] }, fruit: look([0.12, 0], 0.6, "opuntia-fruit-dry") }, { "young-pads": look([0.4, 1], [0.2, 0.5]), buds: look([0.2, 1], [0.35, 1]) }, text("New pads and round buds push from the upper margins.", "Neue Glieder und runde Knospen schieben aus den oberen Rändern.")),
    stage("flowering", { pads: look(1, 1, "opuntia-cladode-spring"), fruit: look([0.1, 1], [0.4, 0.55], "opuntia-fruit-green") }, { "young-pads": look(1, [0.5, 0.8]), buds: look([1, 0.15]), flowers: look([0.1, 0.7], 1, ["opuntia-flower", "opuntia-flower-old"]) }, text("Yellow cups open in rows along the margins and turn orange as they age; the ovaries swell beneath.", "Gelbe Schalen öffnen sich in Reihen an den Rändern und werden im Altern orange; darunter schwellen die Fruchtknoten.")),
    stage("fruit-green", { pads: look(1, 1, ["opuntia-cladode-spring", "opuntia-cladode"]), fruit: look(1, [0.55, 0.9], ["opuntia-fruit-green", "opuntia-fruit-turning"]) }, { "young-pads": look(1, [0.8, 1]), buds: look([0.15, 0]), flowers: look([0.7, 0.2, 0, 0], [1, 0.8], "opuntia-flower-old") }, text("The flowers drop; barrel-shaped green fruits fill out.", "Die Blüten fallen; tonnenförmige grüne Früchte füllen sich.")),
    stage("fruit-ripe", { pads: { ...look(1, 1), girth: [1, 0.97] }, fruit: look([1, 0.45], [0.9, 1], ["opuntia-fruit-turning", "opuntia-fruit"]) }, { "young-pads": look(1, 1) }, text("The fruits colour orange to red; ripe ones are picked or fall.", "Die Früchte färben sich orange bis rot; reife werden geerntet oder fallen.")),
  ],
  weather: {
    snow: { tissues: {}, parts: ["snow"], notes: text("Wet snow rides on the upper margins.", "Nasser Schnee sitzt auf den oberen Rändern.") },
    drought: { tissues: { pads: { share: 1, size: 1, girth: 0.88, material: "opuntia-cladode-dry" } }, parts: [], notes: text("The pads thin, wrinkle and yellow.", "Die Glieder werden dünn, runzlig und gelblich.") },
    frost: { tissues: { pads: { share: 1, size: 1, material: "opuntia-cladode-frost" }, fruit: { share: 0.5, size: 0.8, material: "opuntia-fruit-dry" } }, parts: [], notes: text("Hard frost stains the pads violet-brown and spoils the fruit.", "Starker Frost färbt die Glieder violettbraun und verdirbt die Früchte.") },
  },
  swatches: swatched({ "opuntia-cork": "brown", "opuntia-areole": "brown", "opuntia-cladode": "green", "opuntia-wood": "brown", "opuntia-fruit": "red", "opuntia-cladode-winter": "green", "opuntia-cladode-spring": "green", "opuntia-cladode-dry": "dry", "opuntia-cladode-frost": "brown", "opuntia-cladode-young": "young", "opuntia-bud": "young", "opuntia-flower": "yellow", "opuntia-flower-old": "orange", "opuntia-fruit-green": "young", "opuntia-fruit-turning": "yellow", "opuntia-fruit-dry": "brown", "opuntia-snow": "white" }),
};
save(plant, season);
//#endregion
