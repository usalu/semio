/** 🏖️ Generator of `👤️humans/beach-volleyball-player`: an athlete of 1.90 m and 88 kg derived from the catalog jogger (rescaled, segment masses
 * re-weighted), barefoot in a tank top, shorts, sun visor and sunglasses, standing on a fixed `sand` root whose y = 0 is the sand surface: the
 * soles sink 20 mm into it. The hips ride on three prismatic bones (lift, shift ahead, shift left), index and middle finger have bones of their
 * own for the block signals, and the ball contact points (palms, finger pads, knuckles, forearm platform) are attachment anchors. Poses are solved
 * from the designs of `./designs.ts`, clips are written from `./clips.ts`.
 * repo tools exec bun -- beach-volleyball-player.ts [--no-save] [--only id,id] @see ./dsl.ts */
import { join, resolve } from "node:path";
import { mkdirSync } from "node:fs";
import { binding, calibrateAreas, measureDimensions, mergeRegion, restFrame, retone } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/person.ts";
import { decisions, volumeDecisions, type Kit } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/texts.ts";
import { SEED, anchorPoint, armVars, legVars } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/athlete.ts";
import { at, boneBox, clone, comOf, duBois, framesOf, loadHuman, mifflin, r, saveHuman, scaleAsset, setBodyMass, solidify, solvePose, type Goal, type Json, type Offsets } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { totalPowerW } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/⚡️power/🟦️.ts";
import { sampleClip } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { tx, type ClipDesign, type Design, type Foot, type Grip, type Hand, type Side, type T2, type V3 } from "./dsl.ts";
import { designs } from "./designs.ts";
import { clipDesigns } from "./clips.ts";

const TICKET = resolve(import.meta.dir, "../..");
const GENERATED = join(TICKET, "🗑️generated/beach-volleyball-player");
const SELF = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/VOLLEYBALL-TEACHING-WEBSITE-WITH-5-1-ROTATION-SIMULATION/🧰️scripts/beach-volleyball-player/beach-volleyball-player.ts";
const STATURE = 1.9, SOURCE_STATURE = 1.82, BODY_KG = 88, AGE = 27, SINK = 0.02, BALL_RADIUS = 0.107;
const s = STATURE / SOURCE_STATURE;
const SCALES = ["50", "100", "200", "500"] as const, VIEWS = ["elevation", "front", "plan"] as const;
const doc = await loadHuman("jogger");
const a = doc.asset;
/** ✍️ The source draws its finger blades as paths; their coordinates are scaled here, the shared scaling handles everything else. */
const paths: Json[] = [];
for (const k of ["50", "100", "200", "500"]) for (const v of ["elevation", "front", "plan"]) for (const sh of a.representations[k].geometry[v]) if (sh.kind === "path") { sh.d = sh.d.replace(/-?\d+(\.\d+)?/g, (x: string) => String(r(Number(x) * s, 5))); sh.kind = "held-path"; paths.push(sh); }
scaleAsset(a, s);
for (const sh of paths) sh.kind = "path";
setBodyMass(a, BODY_KG);
a.id = "beach-volleyball-player";

//#region 🦴️Rig on the sand
const bone = (id: string) => a.rig.bones.find((b: Json) => b.id === id);
const fixed = { type: "fixed" };
a.rig.root = "sand";
bone("pelvis").parent = "hip-face";
bone("pelvis").joint = { type: "revolute", minDeg: -115, maxDeg: 40, twistMinDeg: -180, twistMaxDeg: 180 };
a.rig.bones.unshift(
  { id: "sand", parent: null, title: tx("Point on the sand surface", "Punkt auf der Sandoberfläche"), x: 0, y: 0, angleDeg: 0, lengthM: 0, joint: fixed },
  { id: "hip-lift", parent: "sand", title: tx("Hip height", "Hüfthöhe"), x: 0, y: 0, angleDeg: 0, lengthM: 0.01, joint: { type: "prismatic", axisDeg: 90, minM: 0, maxM: 2.4 } },
  { id: "hip-shift", parent: "hip-lift", title: tx("Hip shift ahead", "Hüftverschiebung nach vorn"), x: 0, y: 0, angleDeg: 0, lengthM: 0.01, joint: { type: "prismatic", axisDeg: 0, minM: -2, maxM: 6 } },
  { id: "hip-turn", parent: "hip-shift", title: tx("Lateral guide of the hips", "Seitliche Führung der Hüfte"), x: 0, y: 0, angleDeg: 0, abductionDeg: 90, lengthM: 0.01, joint: fixed },
  { id: "hip-side", parent: "hip-turn", title: tx("Hip shift to the left", "Hüftverschiebung nach links"), x: 0, y: 0, angleDeg: 0, lengthM: 0.01, joint: { type: "prismatic", axisDeg: 0, minM: -3, maxM: 3 } },
  { id: "hip-face", parent: "hip-side", title: tx("Facing of the hips", "Ausrichtung der Hüfte"), x: 0, y: 0, angleDeg: 0, abductionDeg: -90, lengthM: 0.01, joint: fixed },
);
for (const side of ["l", "r"] as const) {
  const fingers = bone(`fingers-${side}`);
  fingers.joint = { type: "revolute", minDeg: -50, maxDeg: 95 };
  fingers.title = tx(`Ring and little finger, ${side === "l" ? "left" : "right"}`, `Ring- und Kleinfinger ${side === "l" ? "links" : "rechts"}`);
  const index = a.rig.bones.indexOf(fingers);
  a.rig.bones.splice(index + 1, 0,
    { ...clone(fingers), id: `index-${side}`, title: tx(`Index finger, ${side === "l" ? "left" : "right"}`, `Zeigefinger ${side === "l" ? "links" : "rechts"}`) },
    { ...clone(fingers), id: `middle-${side}`, title: tx(`Middle finger, ${side === "l" ? "left" : "right"}`, `Mittelfinger ${side === "l" ? "links" : "rechts"}`) });
}
const FINGER_BONE: Record<string, string> = { "1": "index", "2": "middle" };
for (const k of SCALES) for (const list of ["body", "structure"]) for (const so of a.volumes[k][list]) {
  const hit = /^(?:finger|sk-phalanx)-([12])(?:-[a-z0-9]+)*-([lr])$/.exec(so.id);
  if (hit && so.bone === `fingers-${hit[2]}`) so.bone = `${FINGER_BONE[hit[1]!]}-${hit[2]}`;
}
//#endregion

//#region 🧵️Kit: tank top, shorts, bare feet, visor, sunglasses
const everyShape = (fn: (sh: Json, scale: string, view: string) => void) => { for (const k of SCALES) for (const v of VIEWS) for (const sh of a.representations[k].geometry[v]) fn(sh, k, v); };
const dropShapes = (hit: (sh: Json, scale: string) => boolean) => { for (const k of SCALES) for (const v of VIEWS) a.representations[k].geometry[v] = a.representations[k].geometry[v].filter((sh: Json) => !hit(sh, k)); };
const dropSolids = (ids: readonly string[]) => {
  for (const k of SCALES) {
    const vol = a.volumes[k];
    vol.body = vol.body.filter((so: Json) => !ids.includes(so.id));
    vol.thermal = vol.thermal.filter((so: Json) => !(so.of && ids.includes(so.of)) && !ids.some((id) => so.id === `th-${id}` || so.id.startsWith(`th-${id}-`)));
    vol.structure = vol.structure.filter((so: Json) => !(so.of && ids.includes(so.of)));
  }
};
const mat = (id: string) => a.materials.find((m: Json) => m.id === id);
const region = (id: string) => a.thermal.regions.find((g: Json) => g.id === id);
const DROPPED = ["armband", "armband-pouch", "sleeve-hem-l", "sleeve-hem-r", "sock-top-l", "sock-top-r", "lace-l", "lace-r", "eye-l", "eye-r", "brow", "brow-l", "brow-r"];
dropShapes((sh) => DROPPED.includes(sh.id) || (["sole-l", "sole-r", "sole-toe-l", "sole-toe-r"].includes(sh.id) && sh.role === "detail"));
dropSolids(["armband", "armband-pouch", "eye-l", "eye-r"]);
/** 💪️ The source draws the left sleeve and shoulder cap in front and plan at 1:50 as generated plates that only fit its running arm; here they
 * are the lofts of the volume (the bare left deltoid), so the drawing follows the arm in every pose. */
for (const v of ["front", "plan"] as const) {
  const list = a.representations["50"].geometry[v], under = list.find((sh: Json) => sh.id === "upper-arm-l");
  a.representations["50"].geometry[v] = list.filter((sh: Json) => !/^upper-arm-l-nylon-clothing/.test(sh.id));
  for (const id of ["sleeve-l", "shoulder-l"]) { const so = a.volumes["50"].body.find((x: Json) => x.id === id); a.representations["50"].geometry[v].push({ kind: "loft", id, bone: so.bone, role: "body", z: under.z + (id === "sleeve-l" ? 0.01 : 0.02), filled: true, tone: 0.72, region: "arm-clothing", material: "skin", sections: clone(so.sections) }); }
}
/** 🫧️ Turns a clothing region into bare skin of `into`: its shapes and solids take the skin material and tone, its enclosed air shells go. */
function bare(from: string, into: string): void {
  for (const k of SCALES) a.volumes[k].thermal = a.volumes[k].thermal.filter((so: Json) => !(so.region === from && so.material === "still-air"));
  mergeRegion(a, from, into, "skin", 0.72, SCALES);
}
bare("arm-clothing", "arm-skin");
bare("ankle-socks", "leg-skin");
const shoes = region("shoes"), legSkin = region("leg-skin");
Object.assign(shoes, { title: tx("Bare feet", "Nackte Füsse"), kind: "skin", material: "skin", layers: [], heatCapacityJM2K: legSkin.heatCapacityJM2K, reference: legSkin.reference });
for (const k of SCALES) {
  const vol = a.volumes[k];
  vol.thermal = vol.thermal.filter((so: Json) => !(so.region === "shoes" && so.material === "still-air"));
  const ids = new Set(vol.thermal.filter((t: Json) => t.region === "shoes" && t.of).map((t: Json) => t.of));
  for (const t of vol.thermal) if (t.region === "shoes") { delete t.layer; if (!t.of) t.material = "skin"; }
  for (const b of vol.body) if (ids.has(b.id) || /^(sole|shoe)-/.test(b.id)) { b.material = "skin"; b.tone = 0.72; }
}
everyShape((sh) => { if (sh.region === "shoes") { sh.material = "skin"; sh.tone = 0.72; } });
/** 🏷️ Renames a region everywhere it is bound. */
function renameRegion(from: string, to: string): void {
  region(from).id = to;
  everyShape((sh) => { if (sh.region === from) sh.region = to; if (sh.regions) sh.regions = sh.regions.map((x: string) => (x === from ? to : x)); });
  for (const k of SCALES) for (const t of a.volumes[k].thermal) if (t.region === from) t.region = to;
  for (const e of a.thermal.emitters) if (e.region === from) e.region = to;
}
renameRegion("shoes", "feet");
renameRegion("headband", "visor");
for (const id of ["shoulder-l", "shoulder-r"]) {
  everyShape((sh) => { if (sh.id === id) { sh.region = "arm-skin"; sh.material = "skin"; sh.tone = 0.72; } });
  for (const k of SCALES) { for (const b of a.volumes[k].body) if (b.id === id) { b.material = "skin"; b.tone = 0.72; } for (const t of a.volumes[k].thermal) if (t.of === id || t.id.startsWith(`th-${id}`)) { t.region = "arm-skin"; delete t.layer; if (!t.of) t.material = "skin"; } }
}
for (const k of SCALES) a.volumes[k].thermal = a.volumes[k].thermal.filter((so: Json) => !(so.region === "arm-skin" && so.material === "still-air"));
const fabric = mat("nylon-clothing");
Object.assign(fabric, { id: "jersey", title: tx("Jersey", "Trikot"), solarAbsorptivity: 0.55 });
a.materials.push({ ...clone(fabric), id: "shorts-fabric", title: tx("Board shorts (polyester)", "Boardshorts (Polyester)") }, { ...clone(fabric), id: "visor-fabric", title: tx("Sun visor (polyester)", "Sonnenschirm (Polyester)"), solarAbsorptivity: 0.3 });
/** 🎽️ One material per garment, so a renderer can colour the jersey by team: shapes, solids, regions and their layers follow their region. */
const GARMENT: Record<string, string> = { "torso-clothing": "jersey", "leg-clothing": "shorts-fabric", visor: "visor-fabric" };
const swap = (x: Json, to: string) => { if (x.material === "nylon-clothing") x.material = to; };
for (const g of a.thermal.regions) { const to = GARMENT[g.id] ?? "jersey"; swap(g, to); for (const l of g.layers ?? []) swap(l, to); }
everyShape((sh) => swap(sh, GARMENT[sh.region] ?? "jersey"));
for (const k of SCALES) {
  const vol = a.volumes[k], of: Record<string, string> = {};
  for (const t of vol.thermal) { const to = GARMENT[t.region] ?? "jersey"; swap(t, to); if (t.of) of[t.of] = to; }
  for (const b of vol.body) swap(b, of[b.id] ?? (/^shorts/.test(b.id) ? "shorts-fabric" : /^(headband|visor)/.test(b.id) ? "visor-fabric" : "jersey"));
  for (const x of vol.structure) swap(x, "jersey");
}
a.materials = a.materials.filter((m: Json) => !["cotton-clothing", "leather-shoe"].includes(m.id));
for (const k of SCALES) for (const list of ["body", "thermal", "structure"]) for (const so of a.volumes[k][list]) if (["cotton-clothing", "leather-shoe"].includes(so.material)) so.material = "skin";
everyShape((sh) => { if (["cotton-clothing", "leather-shoe"].includes(sh.material)) sh.material = "skin"; });
a.materials.push({ id: "lens", title: tx("Polycarbonate sunglasses", "Sonnenbrille aus Polycarbonat"), emissivity: 0.9, solarAbsorptivity: 0.85, source: "authored-estimate" });
Object.assign(region("torso-clothing"), { title: tx("Tank top", "Tanktop") });
Object.assign(region("arm-skin"), { title: tx("Bare arms and shoulders", "Nackte Arme und Schultern") });
Object.assign(region("leg-clothing"), { title: tx("Board shorts", "Boardshorts") });
Object.assign(region("leg-skin"), { title: tx("Bare thighs, calves and ankles", "Nackte Oberschenkel, Waden und Knöchel") });
Object.assign(region("visor"), { title: tx("Sun visor and sunglasses", "Sonnenschirm und Sonnenbrille") });
retone(a, "torso-clothing", 0.38);
retone(a, "leg-clothing", 0.2);
/** 🧢️ The brim of the visor and the sunglasses: lofts in the head frame, one definition for the three drawings and the volume. */
const sec = (u: number, v: number, rx: number, ry: number, exponent: number) => ({ at: [r(u * s, 5), r(v * s, 5), 0], rx: r(rx * s, 5), ry: r(ry * s, 5), exponent, rotation: [0, -0.70711, 0, 0.70711] });
const BRIM: Record<string, Json[]> = { "50": [sec(0.079, -0.152, 0.07, 0.062, 2.6), sec(0.089, -0.148, 0.072, 0.06, 2.6)], "100": [sec(0.074, -0.152, 0.07, 0.062, 2.6), sec(0.09, -0.148, 0.072, 0.06, 2.6)] };
const GLASSES = [sec(0.03, -0.108, 0.067, 0.008, 4), sec(0.05, -0.108, 0.068, 0.008, 4)];
const PART_Z: Record<string, number> = { elevation: 5.55, front: 6.55, plan: 6.55 };
for (const [k, sections] of Object.entries(BRIM)) {
  for (const v of VIEWS) a.representations[k].geometry[v].push({ kind: "loft", id: "visor-brim", bone: "head", role: "detail", z: PART_Z[v], filled: true, tone: 0.9, region: "visor", material: "visor-fabric", sections });
  a.volumes[k].body.push({ id: "visor-brim", kind: "loft", bone: "head", material: "visor-fabric", role: "detail", tone: 0.9, sections, capStart: true, capEnd: true });
  a.volumes[k].thermal.push({ id: "th-visor-brim", of: "visor-brim", region: "visor" });
}
for (const v of VIEWS) a.representations["50"].geometry[v].push({ kind: "loft", id: "sunglasses", bone: "head", role: "detail", z: PART_Z[v]! + 0.05, filled: true, tone: 0.1, region: "visor", material: "lens", sections: GLASSES });
a.volumes["50"].body.push({ id: "sunglasses", kind: "loft", bone: "head", material: "lens", role: "detail", tone: 0.1, sections: GLASSES, capStart: true, capEnd: true });
a.volumes["50"].thermal.push({ id: "th-sunglasses", of: "sunglasses", region: "visor" });
/** ☝️ Index and middle finger drawn on their own bones at 1:50 (lofts through the finger capsules), so a signal shows in every view. */
for (const side of ["l", "r"] as const) for (const n of ["1", "2"]) {
  const parts = a.volumes["50"].body.filter((so: Json) => new RegExp(`^finger-${n}(-mid|-tip)?-${side}$`).test(so.id));
  const order = [`finger-${n}-${side}`, `finger-${n}-mid-${side}`, `finger-${n}-tip-${side}`].map((id) => parts.find((p: Json) => p.id === id));
  const sections = [...order.map((p: Json) => ({ at: p.p0, rx: p.r0, ry: p.r0 })), { at: order[2].p1, rx: order[2].r1, ry: order[2].r1 }];
  for (const v of VIEWS) a.representations["50"].geometry[v].push({ kind: "loft", id: `${FINGER_BONE[n]}-finger-${side}`, bone: `${FINGER_BONE[n]}-${side}`, role: "body", z: v === "elevation" ? (side === "l" ? 4.95 : 6.75) : 5.3, filled: true, tone: 0.72, region: "hand-skin", material: "skin", sections });
}
//#endregion

//#region ⚓️Anchors: sunk soles, ball contacts, body on the sand
const anchor = (id: string) => a.anchors.find((x: Json) => x.id === id);
for (const id of ["contact-l", "contact-r", "heel-l", "heel-r"]) Object.assign(anchor(id), { y: r(anchor(id).y + SINK, 5), frictionCoefficient: 0.6 });
const PALM = r(0.055 * s, 4), PALM_SKIN = r(0.017 * s, 4);
const chestBox = boneBox(a, "50", "chest")!, shankBox = boneBox(a, "50", "shank-l")!, forearmBox = boneBox(a, "50", "forearm-r")!;
const sandContact = (id: string, boneId: string, x: number, y: number, z: number, normalDeg: number, tiltDeg: number, length: number, width: number, title: T2) => ({ id, bone: boneId, x: r(x, 4), y: r(y, 4), z: r(z, 4), kind: "contact", title, support: "contact", normalDeg, tiltDeg, footprintLengthM: length, footprintWidthM: width, frictionCoefficient: 0.6 });
const ballContact = (id: string, boneId: string, x: number, y: number, z: number, normalDeg: number, tiltDeg: number, title: T2) => ({ id, bone: boneId, x: r(x, 4), y: r(y, 4), z: r(z, 4), kind: "attachment", title, normalDeg, tiltDeg });
a.anchors.push(
  sandContact("sternum", "chest", 0.16 * s, chestBox.lo[1] + SINK, 0, 90, 0, 0.3, 0.3, tx("Chest on the sand", "Brust im Sand")),
  sandContact("knee-l", "shank-l", 0.02, shankBox.hi[1] - SINK, 0, 90, 0, 0.1, 0.1, tx("Left knee on the sand", "Linkes Knie im Sand")),
  sandContact("knee-r", "shank-r", 0.02, shankBox.hi[1] - SINK, 0, 90, 0, 0.1, 0.1, tx("Right knee on the sand", "Rechtes Knie im Sand")),
  sandContact("palm-l", "hand-l", PALM, 0, -PALM_SKIN + SINK / 2, 90, 0, 0.1, 0.09, tx("Left palm on the sand", "Linke Handfläche im Sand")),
  sandContact("palm-r", "hand-r", PALM, 0, PALM_SKIN - SINK / 2, 90, 0, 0.1, 0.09, tx("Right palm on the sand", "Rechte Handfläche im Sand")),
  ballContact("ball-palm-l", "hand-l", PALM, 0, -PALM_SKIN, 0, -90, tx("Ball contact, left palm", "Ballkontakt linke Handfläche")),
  ballContact("contact-hitting-hand", "hand-r", PALM, 0, PALM_SKIN, 0, 90, tx("Ball contact, right palm", "Ballkontakt rechte Handfläche")),
  ballContact("ball-fingers-l", "middle-l", 0.036 * s, -0.024 * s, 0.01 * s, -90, 0, tx("Ball contact, left finger pads", "Ballkontakt linke Fingerkuppen")),
  ballContact("ball-fingers-r", "middle-r", 0.036 * s, -0.024 * s, -0.01 * s, -90, 0, tx("Ball contact, right finger pads", "Ballkontakt rechte Fingerkuppen")),
  ballContact("ball-knuckles-r", "middle-r", 0.0237 * s, -0.0173 * s - 0.0088 * s, -0.02 * s, -90, 0, tx("Ball contact, right knuckles (pokey)", "Ballkontakt rechte Fingerknöchel (Pokey)")),
  ballContact("contact-hands", "hand-r", PALM, 0, PALM_SKIN, 0, 90, tx("Ball contact, both hands (ball centre of the hand set)", "Ballkontakt beide Hände (Ballmitte beim oberen Zuspiel)")),
  ballContact("contact-platform", "forearm-r", 0.19 * s, 0, forearmBox.hi[2], 0, 90, tx("Ball contact, forearm platform", "Ballkontakt Unterarm-Spielbrett")),
);
//#endregion

//#region 🫁️Physiology
a.thermal.respiration.patterns = [
  { id: "rest", title: tx("Calm breathing between rallies", "Ruhige Atmung zwischen den Ballwechseln"), rateBpm: 16, tidalVolumeL: 0.9, inhaleFraction: 0.4, pauseAfterInhaleFraction: 0.04, exhaleFraction: 0.46, pauseAfterExhaleFraction: 0.1, route: "nose", source: "authored-estimate", reference: "gupta-2010" },
  { id: "play", title: tx("Breathing in the rally through nose and mouth", "Atmung im Ballwechsel durch Nase und Mund"), rateBpm: 34, tidalVolumeL: 1.9, inhaleFraction: 0.44, pauseAfterInhaleFraction: 0.02, exhaleFraction: 0.5, pauseAfterExhaleFraction: 0.04, route: "nose-and-mouth", source: "authored-estimate", reference: "astrand-rodahl-2003" },
];
a.thermal.body = { ...a.thermal.body, massKg: BODY_KG, skinAreaM2: r(duBois(BODY_KG, STATURE), 3), basalMetabolismW: r(mifflin(BODY_KG, STATURE, AGE, "male"), 1), source: "authored-estimate", reference: "gagge-1971" };
//#endregion

//#region 🧍️Poses: solved from the designs
const ROOT = { x: 0, y: 0, angleDeg: 0 };
const TOE = 0;
const zOf = (side: Side, inward: number) => (side === "r" ? inward : -inward);
const dirOf = (side: Side, v: V3): V3 => [v[0], v[1], zOf(side, v[2])];
function footGoals(side: Side, f: Foot): Goal[] {
  const heel = anchorPoint(a, `heel-${side}`), ball = anchorPoint(a, `contact-${side}`), len = ball[0] - heel[0];
  if ("flat" in f) {
    const [x, z, toe = 0] = f.flat, t = ((side === "l" ? toe : -toe) * Math.PI) / 180;
    return [
      { kind: "point", bone: `foot-${side}`, p: heel, target: [x - (len / 2) * Math.cos(t), 0, z - (len / 2) * Math.sin(t)], weight: 4 },
      { kind: "point", bone: `foot-${side}`, p: ball, target: [x + (len / 2) * Math.cos(t), 0, z + (len / 2) * Math.sin(t)], weight: 4 },
      { kind: "axis", bone: `foot-${side}`, axis: "v", dir: [0, 1, 0], weight: 2 },
    ];
  }
  if ("ball" in f) {
    const [x, z, heelDeg, toe = 0] = f.ball, t = ((side === "l" ? toe : -toe) * Math.PI) / 180, h = (heelDeg * Math.PI) / 180;
    return [
      { kind: "point", bone: `foot-${side}`, p: ball, target: [x, f.y ?? 0, z], weight: 4 },
      { kind: "axis", bone: `foot-${side}`, axis: "u", dir: [Math.cos(h) * Math.cos(t), -Math.sin(h), Math.cos(h) * Math.sin(t)], weight: 2 },
      { kind: "axis", bone: `foot-${side}`, axis: "w", dir: [-Math.sin(t), 0, Math.cos(t)], weight: 1 },
      { kind: "axis", bone: `toe-${side}`, axis: "v", dir: [0, 1, 0], weight: 1.5 },
    ];
  }
  return [];
}
function footContacts(side: Side, f: Foot): string[] {
  if ("flat" in f) return [`heel-${side}`, `contact-${side}`];
  if ("ball" in f && (f.y ?? 0) === 0) return [`contact-${side}`];
  return [];
}
const gripOffsets = (side: Side, g: Grip): Offsets => ({ [`index-${side}`]: { angleDeg: g[0] }, [`middle-${side}`]: { angleDeg: g[1] }, [`fingers-${side}`]: { angleDeg: g[2] } });
function solveDesign(d: Design): { offsets: Offsets; report: string; contacts: string[] } {
  const [pitch, yaw = 0, roll = 0] = d.pelvis ?? [0];
  const [torso, chest, neck, head] = d.trunk ?? [0, 0, 0, 0];
  const [chestTurn, headTurn = 0, sideBend = 0] = d.turn ?? [0];
  const base: Offsets = {
    ...clone(SEED),
    "hip-lift": { dy: r(d.hip, 5) }, "hip-shift": { dx: r(d.shift ?? 0, 5) }, "hip-side": { dx: r(d.side ?? 0, 5) },
    pelvis: { angleDeg: pitch, twistDeg: yaw, abductionDeg: roll },
    torso: { angleDeg: torso, abductionDeg: r(sideBend / 2, 2), twistDeg: r(chestTurn / 3, 2) }, chest: { angleDeg: chest, twistDeg: r((2 * chestTurn) / 3, 2), abductionDeg: r(sideBend / 2, 2) },
    neck: { angleDeg: neck, twistDeg: r(headTurn / 2, 2) }, head: { angleDeg: head, twistDeg: r(headTurn / 2, 2) },
    ...gripOffsets("l", d.grip?.l ?? [0, 0, 0]), ...gripOffsets("r", d.grip?.r ?? [0, 0, 0]),
  };
  const errs: number[] = [];
  let off = base;
  for (const side of ["l", "r"] as const) {
    const f = d.feet[side];
    if ("air" in f) {
      const [thigh, shank, foot, abduction = 0, twist = 0] = f.air;
      off[`thigh-${side}`] = { angleDeg: thigh, abductionDeg: abduction, twistDeg: twist };
      off[`shank-${side}`] = { angleDeg: shank };
      off[`foot-${side}`] = { angleDeg: foot };
      off[`toe-${side}`] = { angleDeg: f.toeDeg ?? TOE };
    } else {
      const res = solvePose(a, off, legVars([side], "ball" in f), footGoals(side, f), { root: ROOT, iterations: 300, reg: 1e-6 });
      off = res.offsets;
      errs.push(res.error);
    }
  }
  if (d.settle) {
    const { frames } = framesOf(a, off, ROOT);
    const lowest = Math.min(...d.settle.map((id) => { const x = anchor(id); return at(frames[x.bone]!, [x.x, x.y, x.z ?? 0])[1]; }));
    off["hip-lift"] = { dy: r(d.hip - lowest, 5) };
  }
  for (const side of ["l", "r"] as const) {
    const h: Hand = d.hands[side];
    if ("hang" in h) {
      for (const id of [`clavicle-${side}`, `hand-${side}`]) delete off[id];
      off[`upper-arm-${side}`] = { angleDeg: h.hang[0] };
      off[`forearm-${side}`] = { angleDeg: h.hang[1] };
      continue;
    }
    const { frames } = framesOf(a, off, ROOT);
    const shoulder = frames[`upper-arm-${side}`]!.o;
    const point = (v: V3): V3 => (h.at ? v : [shoulder[0] + v[0], shoulder[1] + v[1], shoulder[2] + zOf(side, v[2])]);
    const dir = (v: V3): V3 => (h.at ? v : dirOf(side, v));
    const target = point((h.at ?? h.to)!);
    const goals: Goal[] = [{ kind: "point", bone: `hand-${side}`, p: [PALM, 0, 0], target, weight: h.weight ?? 3 }];
    if (h.elbow) goals.push({ kind: "point", bone: `forearm-${side}`, p: [0, 0, 0], target: point(h.elbow), weight: 0.6 });
    if (h.palm) { const n = dir(h.palm); goals.push({ kind: "axis", bone: `hand-${side}`, axis: "w", dir: side === "r" ? n : (n.map((x) => -x) as V3), weight: 0.5 }); }
    if (h.fingers) goals.push({ kind: "axis", bone: `hand-${side}`, axis: "u", dir: dir(h.fingers), weight: 0.5 });
    const res = solvePose(a, off, armVars(side, true), goals, { root: ROOT, iterations: 400, reg: 1e-4 });
    off = res.offsets;
    const { frames: solved } = framesOf(a, off, ROOT);
    const reached = at(solved[`hand-${side}`]!, [PALM, 0, 0]);
    errs.push(Math.hypot(reached[0] - target[0], reached[1] - target[1], reached[2] - target[2]));
  }
  const contacts = [...footContacts("l", d.feet.l), ...footContacts("r", d.feet.r), ...(d.touch ?? [])];
  const { frames } = framesOf(a, off, ROOT);
  const com = comOf(a, frames);
  const ys = contacts.map((id) => { const x = anchor(id); return `${id} ${at(frames[x.bone]!, [x.x, x.y, x.z ?? 0])[1].toFixed(3)}`; });
  const clean: Offsets = {};
  for (const [id, o] of Object.entries(off)) { const kept = Object.fromEntries(Object.entries(o).filter(([, v]) => v !== 0)); if (Object.keys(kept).length) clean[id] = kept; }
  return { offsets: clean, contacts, report: `${d.id.padEnd(24)} err ${errs.map((e) => e.toFixed(3)).join(" ")} | com ${com[0].toFixed(2)} ${com[1].toFixed(2)} ${com[2].toFixed(2)} | ${ys.join(", ")}` };
}
const only = process.argv.includes("--only") ? process.argv[process.argv.indexOf("--only") + 1]!.split(",") : null;
const wetted = (w: number) => Object.fromEntries(["head-skin", "arm-skin", "leg-skin", "hand-skin", "feet"].map((id) => [id, { wettedness: w }]));
const SAND_C = 34;
const poses: Json[] = [];
for (const d of designs) {
  if (only && !only.includes(d.id)) continue;
  const { offsets, report, contacts } = solveDesign(d);
  console.log(report);
  const onSand = contacts.filter((c) => /^(heel|contact)-/.test(c)).length / 4;
  const thermal = binding(a, d.met, d.breathing, d.met > 2 ? 1 : 0.6, { ...wetted(d.wet ?? (d.met > 2 ? 0.3 : 0.1)), ...(onSand > 0 ? { feet: { wettedness: d.wet ?? 0.1, contact: { fraction: r(0.6 * onSand, 2), tempC: SAND_C } } } : {}) });
  poses.push({ id: d.id, ...(d.key ? { key: true } : {}), title: d.title, description: d.description, bones: offsets, root: ROOT, ground: "authored", contacts, thermal, loads: [] });
}
a.poses = poses;
/** 🏐️ The platform anchor sits midway between the forearms of the passing pose, on the surface the ball meets. */
{
  const p = poses.find((x) => x.id === "pass-contact");
  if (p) {
    const { frames } = framesOf(a, p.bones, ROOT);
    const x = anchor("contact-platform").x, top = forearmBox.hi[2];
    const right = at(frames["forearm-r"]!, [x, 0, top]), left = at(frames["forearm-l"]!, [x, 0, -top]);
    const mid: V3 = [(right[0] + left[0]) / 2, Math.max(right[1], left[1]), (right[2] + left[2]) / 2];
    const f = frames["forearm-r"]!, d: V3 = [mid[0] - f.o[0], mid[1] - f.o[1], mid[2] - f.o[2]];
    const local = [f.u, f.v, f.w].map((axis) => r(axis[0] * d[0] + axis[1] * d[1] + axis[2] * d[2], 4));
    const up = [f.u[1], f.v[1], f.w[1]];
    Object.assign(anchor("contact-platform"), { x: local[0], y: local[1], z: local[2], normalDeg: r((Math.atan2(up[1]!, up[0]!) * 180) / Math.PI, 1), tiltDeg: r((Math.asin(Math.max(-1, Math.min(1, up[2]!))) * 180) / Math.PI, 1) });
    console.log("contact-platform", JSON.stringify(anchor("contact-platform")));
  }
  const set = poses.find((x) => x.id === "set-contact");
  if (set) {
    const { frames } = framesOf(a, set.bones, ROOT);
    const right = at(frames["hand-r"]!, [PALM, 0, PALM_SKIN]), left = at(frames["hand-l"]!, [PALM, 0, -PALM_SKIN]), half = Math.hypot(right[0] - left[0], right[1] - left[1], right[2] - left[2]) / 2;
    const nr = frames["hand-r"]!.w, nl = frames["hand-l"]!.w.map((x) => -x), n = [nr[0] + nl[0]!, nr[1] + nl[1]!, 0], nn = Math.hypot(n[0]!, n[1]!) || 1, lift = Math.sqrt(Math.max(0, BALL_RADIUS ** 2 - half ** 2));
    const centre: V3 = [(right[0] + left[0]) / 2 + (n[0]! / nn) * lift, (right[1] + left[1]) / 2 + (n[1]! / nn) * lift, (right[2] + left[2]) / 2];
    const f = frames["hand-r"]!, d: V3 = [centre[0] - f.o[0], centre[1] - f.o[1], centre[2] - f.o[2]];
    const local = [f.u, f.v, f.w].map((axis) => r(axis[0] * d[0] + axis[1] * d[1] + axis[2] * d[2], 4));
    Object.assign(anchor("contact-hands"), { x: local[0], y: local[1], z: local[2] });
    console.log("contact-hands", JSON.stringify(local), "ball centre", centre.map((x) => x.toFixed(3)).join(" "), "palms apart", (2 * half).toFixed(3));
  }
}
//#endregion

//#region 🎞️Clips
const poseOf = (id: string) => { const p = poses.find((x) => x.id === id); if (!p) throw new Error(`clip key names unknown pose ${id}`); return p; };
const FOOT_GROUPS: Record<string, string[]> = { l: ["heel-l", "contact-l"], r: ["heel-r", "contact-r"], lb: ["contact-l"], rb: ["contact-r"], lh: ["heel-l"], rh: ["heel-r"] };
function clipOf(c: ClipDesign): Json {
  const keys = c.keys.map((k) => {
    const p = poseOf(k.pose);
    const bones: Json = { ...(k.bones ?? {}) };
    if (k.dx) bones["hip-shift"] = { dx: r((p.bones["hip-shift"]?.dx ?? 0) + k.dx, 5) };
    if (k.dz) bones["hip-side"] = { dx: r((p.bones["hip-side"]?.dx ?? 0) + k.dz, 5) };
    if (k.dy || k.hipY !== undefined) bones["hip-lift"] = { dy: r(k.hipY ?? (p.bones["hip-lift"]?.dy ?? 0) + k.dy!, 5) };
    return { t: k.t, pose: k.pose, ease: k.ease ?? "smooth", ...(Object.keys(bones).length ? { bones } : {}) };
  });
  const contacts = c.contacts.flatMap(([group, ...spans]) => (FOOT_GROUPS[group] ?? [group]).flatMap((id) => spans.map(([fromS, toS]) => ({ anchor: id, fromS, toS }))));
  const clip: Json = {
    id: c.id, title: c.title, description: c.description, durationS: c.durationS, fps: 30, loop: c.loop ?? false, rootMotion: c.plant ? "plant" : "none",
    keys, contacts,
    phases: c.phases.map((p) => ({ id: p.id, fromS: p.span[0], toS: p.span[1], title: p.title, ...(p.ballistic ? { ballistic: true } : {}) })),
    events: c.events.map((e) => ({ t: e.t, kind: e.kind, title: e.title, ...(e.target ? { target: e.target } : {}) })),
    tracks: [{ target: "activityMet", ease: "step", keys: [{ t: 0, v: c.met }] }, { target: "breathing", ease: "step", keys: [{ t: 0, v: c.breathing ?? 1 }] }, { target: "emitter:plume", ease: "step", keys: [{ t: 0, v: c.met > 2 ? 1 : 0.6 }] }],
  };
  return clip;
}
a.clips = only ? a.clips.slice(0, 0) : clipDesigns.map(clipOf);
a.presentation = { defaultPose: "standing", defaultClip: "ready-stance", defaultScale: 100 };
for (const clip of a.clips) if (clip.rootMotion === "plant" && clip.loop) {
  clip.advanceM = 0;
  clip.advanceM = r(sampleClip(a, clip, clip.durationS - 1e-9).root.x - sampleClip(a, clip, 0).root.x, 4);
  console.log(`advance ${clip.id} ${clip.advanceM} m`);
}
//#endregion

//#region 🧾️Identity, provenance and texts
a.title = tx("Beach Volleyball Player", "Beachvolleyball spielende Person");
a.summary = tx(
  "A beach volleyball player of 1.90 m and 88 kg (male build) in a tank top, board shorts, sun visor and sunglasses, barefoot with the soles sunk 20 mm into the sand: the wide, low ready stance of the sand game with every skill as a clip adapted to sand (lower jumps, wider stance, sand steps): walk, jog, run, backpedal, shuffle and crossover to both sides, approach and spike, block, five serves including the sky ball, hand set, back set, bump set, pass, dig, sprawl, sand dive, tip, cut shot, roll shot, pokey, the block signals behind the back, celebration and the walk for the side switch; the ball contact points on palms, fingers, knuckles and forearm platform are anchors; four individually drawn scales from 1:500 to 1:50.",
  "Eine Beachvolleyball spielende Person von 1,90 m und 88 kg (männlicher Körperbau) in Tanktop, Boardshorts, Sonnenschirm und Sonnenbrille, barfuss mit 20 mm in den Sand eingesunkenen Sohlen: die breite, tiefe Bereitschaftsstellung des Sandspiels mit jeder Technik als an den Sand angepasstem Clip (niedrigere Sprünge, breiterer Stand, Sandschritte): Gehen, Traben, Laufen, Rückwärtslaufen, Nachstell- und Kreuzschritt nach beiden Seiten, Anlauf und Angriffsschlag, Block, fünf Aufschläge samt Skyball, oberes Zuspiel, Zuspiel über Kopf nach hinten, Baggerzuspiel, Annahme, Abwehr, Hechtbagger, Sandhecht, Lob, Cut-Shot, Roll-Shot, Pokey, die Blockzeichen hinter dem Rücken, Jubel und der Gang zum Seitenwechsel; die Ballkontaktpunkte an Handflächen, Fingern, Knöcheln und Unterarm-Spielbrett sind Anker; vier einzeln gezeichnete Massstäbe von 1:500 bis 1:50.");
const tag = (id: string, en: string, de: string) => ({ id, title: tx(en, de) });
a.tags = [tag("human", "human", "Mensch"), tag("sport", "sport", "Sport"), tag("beach-volleyball", "beach volleyball", "Beachvolleyball"), tag("volleyball", "volleyball", "Volleyball"), tag("ball-sport", "ball sport", "Ballsport"), tag("athlete", "athlete", "Sportler"), tag("barefoot", "barefoot", "barfuss"), tag("sand", "sand", "Sand"), tag("jump", "jump", "Sprung")];
a.provenance = {
  author: "Semio staffage volleyball worker (Fable 5.2)", method: "handcrafted", created: "2026-11-30",
  references: [
    ...a.provenance.references.filter((x: Json) => !["cavanagh-1980", "dalleau-1998", "bramble-carrier-1983"].includes(x.id)),
    { id: "din-33402-2-2020", citation: "DIN 33402-2:2020-12 Ergonomie, Körpermasse des Menschen, Teil 2: Werte (stature, segment lengths and breadths of adults)." },
    { id: "fivb-beach-rules-2025", citation: "FIVB (2025). Official Beach Volleyball Rules 2025-2028: court 16 m by 8 m, net height 2.43 m (men) and 2.24 m (women), ball circumference 66 to 68 cm and mass 260 to 280 g, side switches every 7 points (5 in the deciding set), open-hand tip is a fault.", url: "https://www.fivb.com/beach-volleyball/the-game/official-beach-volleyball-rules/" },
    { id: "giatsis-2018", citation: "Giatsis, G., Panoutsakopoulos, V., Kollias, I. A. (2018). Biomechanical differences of arm swing countermovement jumps on sand and rigid surface performed by elite beach volleyball players. Journal of Sports Sciences 36(9), 997-1008 (jump height on sand about 10 to 15 % lower, longer push-off)." },
    { id: "tilp-2008", citation: "Tilp, M., Wagner, H., Mueller, E. (2008). Differences in 3D kinematics between volleyball and beach volleyball spike movements. Sports Biomechanics 7(3), 386-397 (lower approach speed and jump, flatter foot plant and longer contact on sand)." },
    { id: "koch-tilp-2009", citation: "Koch, C., Tilp, M. (2009). Beach volleyball techniques and tactics: a comparison of male and female playing characteristics. Kinesiology 41(1), 52-59 (shares of spike, shot, hand set and bump set)." },
    { id: "wagner-2009", citation: "Wagner, H., Tilp, M., von Duvillard, S. P., Mueller, E. (2009). Kinematic analysis of volleyball spike jump. International Journal of Sports Medicine 30(10), 760-765 (approach, arm swing, bow-and-arrow and contact at full reach)." },
  ],
  notes: tx(
    `Derived from the catalog jogger: rig, outlines and volumes rescaled to a stature of 1.90 m (factor ${r(s, 3)}), segment masses re-weighted to 88 kg with the de Leva fractions, the rig set on a fixed sand point with prismatic hip lift, shift ahead and shift left, sleeves and socks turned into bare skin, the shoes into bare feet whose contact anchors lie 20 mm above the sole so the feet sink into the sand, the headband into a sun visor with brim, sunglasses added at 1:50, index and middle finger given bones of their own, and anchors, poses, clips and physiology authored anew. Jump heights on sand: spike 0.50 m, jump serve 0.42 m, block 0.40 m, jump float serve 0.28 m. Generator: ${SELF}.`,
    `Aus der Katalogfigur Jogger abgeleitet: Rig, Umrisse und Volumen auf eine Körperhöhe von 1,90 m skaliert (Faktor ${String(r(s, 3)).replace(".", ",")}), Segmentmassen mit den Anteilen nach de Leva auf 88 kg gewichtet, das Rig auf einen festen Sandpunkt mit prismatischem Hüfthub, Schub nach vorn und Schub nach links gestellt, Ärmel und Socken zu nackter Haut gemacht, die Schuhe zu nackten Füssen, deren Kontaktanker 20 mm über der Sohle liegen, sodass die Füsse im Sand einsinken, das Stirnband zu einem Sonnenschirm mit Schild, eine Sonnenbrille bei 1:50 ergänzt, Zeige- und Mittelfinger mit eigenen Knochen versehen und Anker, Posen, Clips und Physiologie neu verfasst. Sprunghöhen im Sand: Angriff 0,50 m, Sprungaufschlag 0,42 m, Block 0,40 m, Sprungflatteraufschlag 0,28 m. Generator: ${SELF}.`),
};
const kit: Kit = { top: tx("tank top", "Tanktop"), shorts: tx("board shorts", "Boardshorts"), feet: tx("bare feet", "nackte Füsse"), band: tx("sun visor", "Sonnenschirm") };
const extra: Record<string, Json> = {
  "50": { silhouette: tx("The visor has a brim ahead of the forehead and the eyes sit behind sunglasses; index and middle finger are forms of their own so the block signals show; the feet are bare and drawn to the sole, of which the lowest 20 mm lie in the sand.", "Der Schirm hat ein Schild vor der Stirn und die Augen liegen hinter einer Sonnenbrille; Zeige- und Mittelfinger sind eigene Formen, damit die Blockzeichen sichtbar sind; die Füsse sind nackt und bis zur Sohle gezeichnet, deren unterste 20 mm im Sand liegen."), omitted: tx("Eyes and brows (behind the sunglasses), toe gaps.", "Augen und Brauen (hinter der Sonnenbrille), Zehenzwischenräume.") },
  "100": { silhouette: tx("The visor keeps its brim; the arms are bare from the shoulder and the feet are bare.", "Der Schirm behält sein Schild; die Arme sind ab der Schulter nackt und die Füsse sind nackt."), omitted: tx("Sunglasses and the separate signal fingers.", "Sonnenbrille und die einzelnen Zeichenfinger.") },
  "200": { silhouette: tx("The visor is its band only; the feet are bare.", "Der Schirm ist nur sein Band; die Füsse sind nackt."), omitted: tx("The brim of the visor, sunglasses.", "Das Schild des Schirms, die Sonnenbrille.") },
  "500": { silhouette: tx("The feet are bare; the hand signals are not readable at this size.", "Die Füsse sind nackt; die Handzeichen sind in dieser Grösse nicht lesbar.") },
};
for (const k of SCALES) a.representations[k].decisions = decisions(k, kit, extra[k]);
const who = tx("a 1.90 m beach volleyball player", "eine 1,90 m grosse Beachvolleyball spielende Person");
for (const k of SCALES) a.volumes[k].decisions = volumeDecisions(k, who, {
  body: tx("The arms are bare from the shoulder and the feet are bare; index and middle finger follow bones of their own at 1:50, the visor has a brim down to 1:100.", "Die Arme sind ab der Schulter nackt und die Füsse sind nackt; Zeige- und Mittelfinger folgen bei 1:50 eigenen Knochen, der Schirm hat bis 1:100 ein Schild."),
  thermal: tx("Bare feet are a skin region of their own for the contact with the sand.", "Die nackten Füsse sind eine eigene Hautregion für den Kontakt mit dem Sand."),
  structure: tx("The foot contact anchors lie 20 mm above the soles (the sand surface); chest, knees and palms carry the body where it lies on the sand.", "Die Fusskontaktanker liegen 20 mm über den Sohlen (Sandoberfläche); Brust, Knie und Handflächen tragen den Körper, wo er im Sand liegt."),
});
a.thermal.assumptions = [
  tx(`DuBois skin area for 1.90 m and 88 kg (${r(duBois(BODY_KG, STATURE), 2)} m2); a polyester tank top (0.06 clo) and board shorts (0.06 clo) after ISO 9920 leave arms, legs and feet bare; layer resistances include the enclosed air.`, `DuBois-Hautfläche für 1,90 m und 88 kg (${String(r(duBois(BODY_KG, STATURE), 2)).replace(".", ",")} m2); ein Tanktop aus Polyester (0,06 clo) und Boardshorts (0,06 clo) nach ISO 9920 lassen Arme, Beine und Füsse frei; die Schichtwiderstände enthalten die eingeschlossene Luft.`),
  tx("Metabolic rate 8 met in the rally (Compendium 15725, beach volleyball in sand), 9 to 10 met in jumps and dives, 4 met in the ready stance and while signalling, 3.5 met walking in sand, 1.8 met standing; skin wettedness 0.3 in play. Skin blood flow limits 6.3 to 90 L/(m2 h), set points 36.8/34.1 degrees Celsius after the Gagge two-node model; basal metabolism by the Mifflin-St Jeor equation for men.", "Stoffwechsel 8 met im Ballwechsel (Compendium 15725, Beachvolleyball im Sand), 9 bis 10 met bei Sprüngen und Hechten, 4 met in der Bereitschaftsstellung und beim Zeichengeben, 3,5 met beim Gehen im Sand, 1,8 met im Stehen; Hautbenetzung 0,3 im Spiel. Hautdurchblutung 6,3 bis 90 L/(m2 h), Sollwerte 36,8/34,1 Grad Celsius nach dem Zwei-Knoten-Modell von Gagge; Grundumsatz nach der Mifflin-St-Jeor-Gleichung für Männer."),
  tx("Breathing in the rally 34 breaths per minute with 1.9 L (65 L/min), calm breathing 16 per minute with 0.9 L through the nose; exhaled air 34 degrees Celsius, 95 % humidity. Authored estimates guided by the cited sources.", "Atmung im Ballwechsel 34 Atemzüge pro Minute mit 1,9 L (65 L/min), ruhige Atmung 16 pro Minute mit 0,9 L durch die Nase; Ausatemluft 34 Grad Celsius, 95 % Feuchte. Autorenschätzungen nach den genannten Quellen."),
  tx(`Contact conduction through the bare soles uses 30 % of the foot area per planted foot at a sand surface of ${SAND_C} degrees Celsius.`, `Die Wärmeleitung durch die nackten Sohlen nutzt 30 % der Fussfläche je aufgesetztem Fuss bei einer Sandoberfläche von ${SAND_C} Grad Celsius.`),
];
a.structure = {
  gravityMS2: 9.80665, dynamics: "quasi-static", supports: [],
  assumptions: [
    tx("Quasi-static model: segment masses as point masses at the de Leva centres on the foot contact anchors, which lie on the sand surface 20 mm above the soles; where the body lies on the sand, chest, knees and palms are contacts. Jumps and the flight of the dive are ballistic phases without support by design; every clip is a sequence of static equilibria.", "Quasistatisches Modell: Segmentmassen als Punktmassen in den Schwerpunkten nach de Leva auf den Fusskontaktankern, die 20 mm über den Sohlen auf der Sandoberfläche liegen; wo der Körper im Sand liegt, sind Brust, Knie und Handflächen Kontakte. Sprünge und der Flug des Hechts sind bewusst ballistische Phasen ohne Auflager; jeder Clip ist eine Folge statischer Gleichgewichte."),
    tx("Joint loads are rigid-segment resultants, not clinical bone or muscle forces.", "Gelenklasten sind Resultierende starrer Segmente, keine klinischen Knochen- oder Muskelkräfte."),
  ],
  clinical: false,
};
a.symbols = a.symbols.map((sym: Json) => ({ ...sym, geometry: Object.fromEntries(Object.entries(sym.geometry).map(([v, shapes]) => [v, (shapes as Json[]).map((sh) => ({ ...sh, bone: "sand" }))])), id: "player-position-mark", title: tx("Player position and facing mark", "Positions- und Blickrichtungsmarke der Spielperson"), description: tx("A small circle with a facing tick marking where a player stands on the sand and which way they face, for court plans with both pairs.", "Ein kleiner Kreis mit Richtungsstrich, der Standort und Blickrichtung einer Spielperson im Sand markiert, für Spielfeldpläne mit beiden Paaren."), dimensionalNote: tx("Only the insertion point is true (the hip position); circle and tick are fixed paper sizes of 1 mm and 1.1 mm and carry no dimension.", "Nur der Einfügepunkt ist massgebend (Hüftposition); Kreis und Strich haben feste Papiergrössen von 1 mm und 1,1 mm und tragen keine Masse.") }));
//#endregion

//#region 💾️Solids, dimensions, files
/** 👕️ At 1:200 and 1:500 the source draws the back of the top deeper in plan than in the side elevation (it was drawn for a leaning runner); the
 * plan outline behind the spine is drawn in to the back of the side elevation, so both views give the same depth for an upright player. */
{
  const chest = framesOf(a, {}, { x: 0, y: 0, angleDeg: 0 }).frames["chest"]!;
  for (const k of ["200", "500"]) {
    const sideShape = a.representations[k].geometry.elevation.find((sh: Json) => sh.id === "shirt"), planShape = a.representations[k].geometry.plan.find((sh: Json) => sh.id === "shirt" && !sh.solid);
    const side = Math.min(...sideShape.points.map((p: number[]) => chest.o[0] + chest.u[0] * p[0]! + chest.v[0] * p[1]!)), top = Math.min(...planShape.points.map((p: number[]) => p[0]!)), spine = chest.o[0];
    if (top < side - 0.004) planShape.points = planShape.points.map((p: number[]) => (p[0]! < spine ? [r(spine + ((p[0]! - spine) * (side - spine)) / (top - spine), 5), p[1]] : p));
    console.log(`shirt back 1:${k} side ${side.toFixed(3)} plan ${top.toFixed(3)}`);
  }
}
const lofts: Json[] = [];
everyShape((sh) => { if (sh.kind === "loft" && !sh.solid) { sh.solid = { kind: "held" }; lofts.push(sh); } });
console.log("solidified", solidify(a, a.rig.bones.map((b: Json) => b.id)));
for (const sh of lofts) delete sh.solid;
a.completion = "authored";
if (!only) console.log("areas", calibrateAreas(a));
mkdirSync(GENERATED, { recursive: true });
await Bun.write(join(GENERATED, "asset.json"), JSON.stringify(doc));
if (poses.some((p) => p.id === "standing")) { try { const dims = measureDimensions(a); console.log("dims", JSON.stringify(a.dimensions), JSON.stringify(dims.byScale)); } catch (error) { console.log(String((error as Error).message).replace(/(\d\.\d{3})\d+/g, "$1")); process.exitCode = 1; } }
await Bun.write(join(GENERATED, "asset.json"), JSON.stringify(doc));
if (!process.argv.includes("--no-save") && !only) {
  console.log(await saveHuman(doc));
  const row = {
    id: a.id, category: a.category, styles: ["realistic"], title: a.title, heightM: a.dimensions.heightM, widthM: a.dimensions.widthM, powerW: Math.round(totalPowerW(a) * 10) / 10,
    poses: a.poses.filter((p: Json) => !p.key).map((p: Json) => p.id), clips: a.clips.map((c: Json) => c.id),
    representations: Object.fromEntries(SCALES.map((k) => [k, a.representations[k].status])), symbols: a.symbols.map((x: Json) => x.id), analytics: ["thermal", "transport", "structural"], exports: a.exports,
    distinction: tx("The only person of the catalog who plays in sand: barefoot with sunk soles on a sand root, with every beach volleyball skill as a clip, block signals shown by index and middle finger bones behind the back, and the ball contact points as anchors for a simulator.", "Die einzige Person des Katalogs, die im Sand spielt: barfuss mit eingesunkenen Sohlen auf einem Sandpunkt, mit jeder Beachvolleyball-Technik als Clip, Blockzeichen mit Zeige- und Mittelfingerknochen hinter dem Rücken und den Ballkontaktpunkten als Anker für einen Simulator."),
    completion: a.completion,
  };
  await Bun.write(join(TICKET, "🧰️scripts/beach-volleyball-player/manifest-row.json"), JSON.stringify(row, null, 1) + "\n");
  console.log("manifest row at manifest-row.json");
}
//#endregion
