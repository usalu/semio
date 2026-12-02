/** 🏐️ The body of `👤️humans/volleyball-player`: the catalog jogger (same athletic figure) dressed as an indoor volleyball player with knee pads drawn
 * for every scale, rescaled to 1.92 m and 84 kg, set on a fixed court point with a prismatic hip lift, shift and side step and a facing joint, and
 * given the anchors a ball or the floor touches. Every number is a design input of this file.
 * @see ./volleyball-player.ts @see ../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts */
import { loadHuman, r, scaleAsset, setBodyMass, tx, type Json } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { removeParts, retone } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/person.ts";

export const STATURE = 1.92, SOURCE_STATURE = 1.82, BODY_KG = 84, AGE = 25;
export const S = STATURE / SOURCE_STATURE;
const ROT = [0, -0.70711, 0, 0.70711];
const PAD_TONE = 0.12;
/** 🏐️ Radius of the indoor ball (FIVB: circumference 65 to 67 cm). */
export const BALL_RADIUS = 0.105;

/** 🦵️ Knee pad sections per scale in source metres on the shank: [u, v, w, lateral radius, sagittal radius]; the sleeve wraps the knee and the tibial head, 6 mm proud of the calf, with 12 mm of foam over the kneecap. */
const PAD_SECTIONS: Record<string, number[][]> = {
  "50": [[-0.044, 0.006, 0, 0.018, 0.022], [-0.036, 0.007, 0, 0.036, 0.04], [-0.02, 0.008, 0, 0.05, 0.056], [0, 0.009, 0, 0.058, 0.066], [0.045, 0.004, -0.001, 0.06, 0.066], [0.08, -0.004, -0.002, 0.063, 0.068], [0.115, -0.012, -0.003, 0.0655, 0.07]],
  "100": [[-0.044, 0.006, 0, 0.018, 0.022], [-0.03, 0.0075, 0, 0.042, 0.047], [0, 0.009, 0, 0.058, 0.066], [0.06, 0.001, -0.0015, 0.0615, 0.067], [0.115, -0.012, -0.003, 0.0655, 0.07]],
  "200": [[-0.044, 0.006, 0, 0.02, 0.024], [-0.012, 0.0085, 0, 0.054, 0.062], [0.05, 0.003, -0.001, 0.061, 0.067], [0.115, -0.012, -0.003, 0.0655, 0.07]],
  "500": [[0, 0.009, 0, 0.058, 0.066], [0.115, -0.012, -0.003, 0.0655, 0.07]],
};
/** 🦵️ Side outline of the pad on the shank (u along the shank, v forward) per scale. */
const PAD_SIDE: Record<string, number[][]> = {
  "50": [[0.115, 0.052], [0.085, 0.06], [0.05, 0.069], [0.025, 0.075], [-0.005, 0.078], [-0.022, 0.075], [-0.034, 0.066], [-0.042, 0.05], [-0.044, 0.02], [-0.043, -0.012], [-0.036, -0.034], [-0.022, -0.05], [0, -0.058], [0.046, -0.064], [0.085, -0.075], [0.115, -0.083]],
  "100": [[0.115, 0.052], [0.06, 0.067], [0.01, 0.077], [-0.02, 0.075], [-0.04, 0.054], [-0.044, 0.01], [-0.036, -0.034], [-0.012, -0.055], [0.046, -0.064], [0.115, -0.083]],
  "200": [[0.115, 0.052], [0.02, 0.076], [-0.03, 0.068], [-0.044, 0.01], [-0.02, -0.052], [0.115, -0.083]],
};
/** 🦵️ Half profile of the pad about the shank axis (u, lateral radius) for the front and plan views per scale. */
const PAD_PROFILE: Record<string, number[][]> = {
  "50": [[-0.044, 0], [-0.044, 0.018], [-0.036, 0.036], [-0.02, 0.05], [0, 0.058], [0.045, 0.06], [0.08, 0.063], [0.115, 0.0655], [0.115, 0]],
  "100": [[-0.044, 0], [-0.044, 0.018], [-0.03, 0.042], [0, 0.058], [0.06, 0.0615], [0.115, 0.0655], [0.115, 0]],
  "200": [[-0.044, 0], [-0.044, 0.02], [-0.012, 0.054], [0.115, 0.0655], [0.115, 0]],
};
const PAD_CUT = 0.115;

const loft = (id: string, bone: string, sections: number[][]) => ({ id, kind: "loft", bone, material: "pad-foam", role: "body", tone: PAD_TONE, sections: sections.map(([u, v, w, rx, ry]) => ({ at: [u, v, w], rx, ry, exponent: 2, rotation: ROT })), capStart: true, capEnd: true });

/** ✂️ Cuts a thermal skin loft of the shank at `u`: the part above is under the pad. */
function cutLoft(solid: Json, u: number): void {
  const secs = solid.sections as Json[], i = secs.findIndex((x) => x.at[0] > u);
  if (i <= 0) return;
  const a = secs[i - 1], b = secs[i], f = (u - a.at[0]) / (b.at[0] - a.at[0]), mix = (p: number, q: number) => r(p + (q - p) * f, 5);
  solid.sections = [{ ...a, at: [u, mix(a.at[1], b.at[1]), mix(a.at[2], b.at[2])], rx: mix(a.rx, b.rx), ry: mix(a.ry, b.ry), exponent: mix(a.exponent ?? 2, b.exponent ?? 2) }, ...secs.slice(i)];
}

function addKneePads(a: Json): void {
  a.materials.push({ id: "pad-foam", title: tx("Knee pad: EVA foam under a polyester-elastane knit sleeve", "Knieschoner: EVA-Schaum unter einem Strickschlauch aus Polyester-Elasthan"), emissivity: 0.93, solarAbsorptivity: 0.85, densityKgM3: 110, conductivityWmK: 0.04, specificHeatJKgK: 1400, source: "authored-estimate", reference: "iso-9920-2007" });
  removeParts(a, ["patella-l", "patella-r"]);
  for (const [k, rep] of Object.entries(a.representations) as [string, Json][]) for (const view of ["elevation", "front", "plan"]) for (const side of ["l", "r"]) {
    const shapes = rep.geometry[view] as Json[], shank = shapes.find((x) => x.id === `shank-${side}`);
    if (k === "500") { shank.regions = [...shank.regions, "knee-pads"]; continue; }
    const base = { id: `knee-pad-${side}`, bone: `shank-${side}`, role: "body", z: r(shank.z + (view === "plan" ? 0.03 : 0.02), 3), filled: true, tone: PAD_TONE, region: "knee-pads", material: "pad-foam", kind: "poly", closed: true };
    const pad = view === "elevation" ? { ...base, points: PAD_SIDE[k] } : { ...base, points: PAD_PROFILE[k]!.map(([u, x]) => [u, r(x! + 0.004, 4)]), solid: { kind: "revolved", axisBone: `shank-${side}`, axis: "u", axisX: 0.004, axisZ: 0, mirror: true } };
    shapes.splice(shapes.indexOf(shank) + 1, 0, pad);
    if (k === "50" && view === "elevation") shapes.splice(shapes.indexOf(pad) + 1, 0, { id: `knee-pad-cushion-${side}`, bone: `shank-${side}`, role: "detail", z: r(pad.z + 0.005, 3), filled: false, tone: 0.45, region: "knee-pads", material: "pad-foam", kind: "poly", points: [[-0.03, 0.036], [0.0, 0.04], [0.04, 0.038], [0.075, 0.03]], closed: false });
  }
  for (const [k, vol] of Object.entries(a.volumes) as [string, Json][]) for (const side of ["l", "r"]) {
    const bone = `shank-${side}`, skin = vol.thermal.find((x: Json) => x.id === `th-shank-${side}`);
    cutLoft(skin, PAD_CUT);
    if (k === "500") { vol.thermal.push({ ...loft(`th-knee-pad-${side}`, bone, PAD_SECTIONS[k]!), region: "knee-pads", sectionFaces: ["-u", "+u"] }); continue; }
    const at = vol.body.findIndex((x: Json) => x.id === bone);
    vol.body.splice(at + 1, 0, loft(`knee-pad-${side}`, bone, PAD_SECTIONS[k]!));
    vol.thermal.push({ id: `th-knee-pad-${side}`, of: `knee-pad-${side}`, region: "knee-pads", ...(k === "50" || k === "100" ? { layer: "pad" } : {}), sectionFaces: ["+u"] });
  }
  const regions = a.thermal.regions as Json[], leg = regions.find((g) => g.id === "leg-skin");
  leg.areaM2 = r(leg.areaM2 - 0.1, 4);
  leg.body.metabolicShare = r(leg.body.metabolicShare - 0.03, 5);
  leg.body.skinFraction = r(leg.body.skinFraction - 0.035, 5);
  regions.splice(regions.indexOf(leg) + 1, 0, {
    id: "knee-pads", title: tx("Knee pads", "Knieschoner"), kind: "clothing", model: "body", material: "pad-foam", areaM2: 0.115, characteristicLengthM: 0.13, geometry: "cylinder", skyViewFactor: 0.4,
    layers: [{ id: "pad", title: tx("Foam knee pad in a knit sleeve (12 mm EVA)", "Schaumstoff-Knieschoner im Strickschlauch (12 mm EVA)"), kind: "clothing", material: "pad-foam", thicknessM: 0.012, resistanceM2KW: 0.28, vapourResistanceM2PaW: 40, heatCapacityJM2K: 1850, source: "authored-estimate", reference: "iso-9920-2007" }],
    heatCapacityJM2K: 1850, body: { segment: "leg", metabolicShare: 0.03, skinFraction: 0.035 }, source: "authored-estimate", reference: "iso-9920-2007",
  });
}

function addAnchors(a: Json): void {
  const floor = { kind: "contact", support: "contact", normalDeg: 90 };
  for (const side of ["l", "r"]) {
    const w = side === "r" ? 1 : -1, name = side === "l" ? tx("left", "links") : tx("right", "rechts");
    a.anchors.push(
      { id: `knee-${side}`, bone: `shank-${side}`, x: 0, y: 0.075, ...floor, footprintLengthM: 0.09, footprintWidthM: 0.09, frictionCoefficient: 0.5, title: tx(`Knee pad on the floor, ${name.en}`, `Knieschoner am Boden, ${name.de}`) },
      { id: `hand-floor-${side}`, bone: `hand-${side}`, x: 0.03, y: 0, z: 0.015 * w, ...floor, footprintLengthM: 0.1, footprintWidthM: 0.085, frictionCoefficient: 0.8, title: tx(`Heel of the hand on the floor, ${name.en}`, `Handballen am Boden, ${name.de}`) },
    );
  }
  const ball = (id: string, bone: string, x: number, y: number, z: number, en: string, de: string) => a.anchors.push({ id, bone, x, y, z, kind: "attachment", title: tx(en, de) });
  const R = BALL_RADIUS / S;
  ball("contact-hitting-hand", "hand-r", 0.0776, 0, 0.015 + R, "Ball contact of the hitting (right) hand: centre of a ball on the palm", "Ballkontakt der Schlaghand (rechts): Mittelpunkt eines Balls auf der Handfläche");
  ball("contact-off-hand", "hand-l", 0.0776, 0, -0.015 - R, "Ball contact of the left hand (toss): centre of a ball on the palm", "Ballkontakt der linken Hand (Anwurf): Mittelpunkt eines Balls auf der Handfläche");
  ball("contact-hands", "hand-r", 0.11, 0, 0.022 + R, "Ball contact of both hands (set, block): centre of a ball in the fingers", "Ballkontakt beider Hände (Zuspiel, Block): Mittelpunkt eines Balls in den Fingern");
  ball("contact-platform", "forearm-r", 0.19, -0.025 + 0.7071 * R, 0.067 + 0.7071 * R, "Ball contact of the forearm platform: centre of a ball on both forearms", "Ballkontakt der Unterarmfläche: Mittelpunkt eines Balls auf beiden Unterarmen");
}

/** 🏗️ The dressed, rescaled and rigged figure without poses and clips. */
export async function buildFigure(): Promise<Json> {
  const doc = await loadHuman("jogger");
  const a = doc.asset;
  a.id = "volleyball-player";
  removeParts(a, ["armband", "armband-pouch"]);
  addKneePads(a);
  addAnchors(a);
  const paths = (Object.values(a.representations) as Json[]).flatMap((rep) => ["elevation", "front", "plan"].flatMap((v) => (rep.geometry[v] as Json[]).filter((x) => x.kind === "path")));
  for (const p of paths) { if (/[^MLZ0-9eE.\- ]/.test(p.d)) throw new Error(`path ${p.id}: only absolute M, L and Z are scaled`); p.d = p.d.replace(/-?\d+(\.\d+)?(e-?\d+)?/g, (x: string) => (Number(x) * S).toFixed(5)); p.kind = "path-scaled"; }
  scaleAsset(a, S);
  for (const p of paths) p.kind = "path";
  setBodyMass(a, BODY_KG);

  const mat = (id: string) => a.materials.find((m: Json) => m.id === id);
  Object.assign(mat("nylon-clothing"), { solarAbsorptivity: 0.7 });
  Object.assign(mat("leather-shoe"), { title: tx("Indoor court shoe (mesh and synthetic upper, non-marking gum rubber sole)", "Hallenschuh (Mesh- und Synthetikobermaterial, abriebfeste Gummisohle)"), solarAbsorptivity: 0.3 });
  Object.assign(mat("cotton-clothing"), { title: tx("Cotton-polyamide crew sock", "Sportsocke aus Baumwolle und Polyamid") });
  Object.assign(mat("nylon-clothing"), { title: tx("Polyester shorts and sweatband fabric", "Polyestergewebe von Shorts und Schweissband") });
  a.materials.splice(a.materials.indexOf(mat("nylon-clothing")), 0, { ...mat("nylon-clothing"), id: "jersey", title: tx("Jersey", "Trikot") });
  const worn = ["torso-clothing", "arm-clothing"];
  for (const g of a.thermal.regions) if (worn.includes(g.id)) { g.material = "jersey"; for (const l of g.layers) if (l.material === "nylon-clothing") l.material = "jersey"; }
  for (const rep of Object.values(a.representations) as Json[]) for (const v of ["elevation", "front", "plan"]) for (const sh of rep.geometry[v]) if ((worn.includes(sh.region) || sh.regions?.some((x: string) => worn.includes(x))) && sh.material === "nylon-clothing") sh.material = "jersey";
  for (const vol of Object.values(a.volumes) as Json[]) {
    const ids = new Set(vol.thermal.filter((t: Json) => worn.includes(t.region) && t.of).map((t: Json) => t.of));
    for (const t of vol.thermal) if (worn.includes(t.region) && t.material === "nylon-clothing") t.material = "jersey";
    for (const b of vol.body) if (ids.has(b.id) && b.material === "nylon-clothing") b.material = "jersey";
  }
  const region = (id: string) => a.thermal.regions.find((g: Json) => g.id === id);
  Object.assign(region("torso-clothing"), { title: tx("Short-sleeved jersey", "Kurzarmtrikot") });
  Object.assign(region("arm-clothing"), { title: tx("Jersey sleeves", "Trikotärmel") });
  Object.assign(region("leg-clothing"), { title: tx("Volleyball shorts", "Volleyballshorts") });
  Object.assign(region("leg-skin"), { title: tx("Bare thighs and calves", "Nackte Oberschenkel und Waden") });
  Object.assign(region("ankle-socks"), { title: tx("Crew socks", "Sportsocken") });
  Object.assign(region("shoes"), { title: tx("Indoor court shoes", "Hallenschuhe") });
  Object.assign(region("headband"), { title: tx("Sweatband", "Schweissband") });
  retone(a, "torso-clothing", 0.32);
  retone(a, "arm-clothing", 0.32);
  retone(a, "leg-clothing", 0.18);
  retone(a, "shoes", 0.92);

  const bone = (id: string) => a.rig.bones.find((b: Json) => b.id === id);
  a.rig.root = "court";
  Object.assign(bone("pelvis"), { parent: "hip-yaw" });
  Object.assign(bone("pelvis").joint, { minDeg: -100, maxDeg: 30 });
  const fixed = { x: 0, y: 0, angleDeg: 0 };
  a.rig.bones.unshift(
    { id: "court", parent: null, title: tx("Court floor point", "Punkt am Spielfeldboden"), ...fixed, lengthM: 0, joint: { type: "fixed" } },
    { id: "hip-lift", parent: "court", title: tx("Hip height", "Hüfthöhe"), ...fixed, lengthM: 0.01, joint: { type: "prismatic", axisDeg: 90, minM: 0, maxM: 2.4 } },
    { id: "hip-shift", parent: "hip-lift", title: tx("Hip travel forward", "Hüftweg nach vorn"), ...fixed, lengthM: 0.01, joint: { type: "prismatic", axisDeg: 0, minM: -5, maxM: 5 } },
    { id: "hip-turn", parent: "hip-shift", title: tx("Lateral guide of the hip", "Seitliche Führung der Hüfte"), ...fixed, abductionDeg: 90, lengthM: 0.01, joint: { type: "fixed" } },
    { id: "hip-side", parent: "hip-turn", title: tx("Hip travel to the left", "Hüftweg nach links"), ...fixed, lengthM: 0.01, joint: { type: "prismatic", axisDeg: 0, minM: -2, maxM: 2 } },
    { id: "hip-yaw", parent: "hip-side", title: tx("Facing (turn about the vertical, left positive)", "Blickrichtung (Drehung um die Senkrechte, links positiv)"), ...fixed, abductionDeg: -90, lengthM: 0.01, joint: { type: "revolute", minDeg: 0, maxDeg: 0 } },
  );
  a.symbols = a.symbols.map((sym: Json) => ({ ...sym, geometry: Object.fromEntries(Object.entries(sym.geometry).map(([v, shapes]) => [v, (shapes as Json[]).map((sh) => ({ ...sh, bone: "court" }))])), id: "player-position-mark", title: tx("Player position and facing mark", "Positions- und Blickrichtungsmarke der Spielperson"), description: tx("A small circle with a facing tick marking where a player stands and which way they face, for court plans and rotation diagrams with twelve players.", "Ein kleiner Kreis mit Richtungsstrich, der Standort und Blickrichtung einer Spielperson markiert, für Spielfeldpläne und Rotationsschemata mit zwölf Spielenden."), dimensionalNote: tx("Only the insertion point is true (the court point under the hip); circle and tick are fixed paper sizes of 1 mm and 1.1 mm and carry no dimension.", "Nur der Einfügepunkt ist massgebend (der Spielfeldpunkt unter der Hüfte); Kreis und Strich haben feste Papiergrössen von 1 mm und 1,1 mm und tragen keine Masse.") }));
  return doc;
}

/** 🥚️ The loft sections that draw a body solid: a loft keeps its sections, a capsule becomes circles along its axis with rounded ends; other solids have none. */
function sectionsOf(so: Json): Json[] | null {
  if (so.kind === "loft") return so.sections;
  if (so.kind !== "capsule") return null;
  const d = [0, 1, 2].map((k) => so.p1[k] - so.p0[k]), l = Math.hypot(...d) || 1, u = d.map((x) => x / l), round = [0.97, 0.8, 0.5];
  const at = (p: number[], t: number) => p.map((x, k) => r(x + u[k]! * t, 6));
  return [...round.map((k) => ({ at: at(so.p0, -so.r0 * k), rx: r(so.r0 * Math.sqrt(1 - k * k), 6), ry: r(so.r0 * Math.sqrt(1 - k * k), 6) })), { at: so.p0, rx: so.r0, ry: so.r0 }, { at: so.p1, rx: so.r1, ry: so.r1 }, ...[...round].reverse().map((k) => ({ at: at(so.p1, so.r1 * k), rx: r(so.r1 * Math.sqrt(1 - k * k), 6), ry: r(so.r1 * Math.sqrt(1 - k * k), 6) }))];
}

/** 🌿️ Draws every filled part that has a loft or capsule body solid of the same id at its scale as that solid (a `loft` shape with the sections of the solid, on the bone of the solid): drawing and volume are then one 3D definition in the side elevation, the front elevation and the plan at every pose, however the hip is turned. The body solids no filled shape of a view is named after (finger and thumb segments, a nose under a stroke) are drawn as lofts beside a drawn part of their bone with their material (else its first drawn part); on a bone without any drawn part they take the place of its first filled outline or, where the view draws nothing on that bone, the tone and region of the parent bone's part. Filled outlines without a solid that share a region with a drawn part of their bone are dropped (the part now casts them). The hem strokes of socks and shorts leave the front elevation (the tone change of the parts shows the hem; a stroke fixed in the rest plane would stand off a spread leg). Other strokes, textures, ears and eyes keep their geometry, and so do the hands at 1:500, whose drawn fist is deliberately thicker than the 55 mm hand of the body. Returns the number of lofts drawn. */
export function drawFromBody(a: Json): number {
  let n = 0;
  const regionsOf = (sh: Json): string[] => [...(sh.region ? [sh.region] : []), ...(sh.regions ?? [])];
  for (const [k, rep] of Object.entries(a.representations) as [string, Json][]) {
    const body = (a.volumes[k].body as Json[]).filter((x) => x.role !== "texture" && sectionsOf(x)), byId = new Map<string, Json>(body.map((x) => [x.id, x]));
    const parent = (bone: string): string | null => a.rig.bones.find((b: Json) => b.id === bone)?.parent ?? null;
    for (const v of ["elevation", "front", "plan"]) {
      const out: Json[] = [], drawn = new Map<string, Json[]>(), cast = new Set<string>();
      const host = (sh: Json, bone: string): Json => { const { points: _p, closed: _c, solid: _s, sections: _x, d: _d, weights: _w, ...rest } = sh; const made = { ...rest, bone, kind: "host", of: [] as string[] }; drawn.set(bone, [...(drawn.get(bone) ?? []), made]); return made; };
      for (const sh of rep.geometry[v] as Json[]) {
        if (sh.kind === "loft" && byId.get(sh.id)?.bone === sh.bone) { cast.add(sh.id); out.push(sh); }
        else if (k === "500" && sh.bone.startsWith("hand-")) { cast.add(sh.id); out.push(sh); }
        else if (sh.filled && byId.has(sh.id) && !cast.has(sh.id)) { cast.add(sh.id); const made = host(sh, byId.get(sh.id)!.bone); made.of.push(sh.id); out.push(made); }
        else out.push(sh);
      }
      const orphans = body.filter((x) => !cast.has(x.id));
      for (const bone of new Set(orphans.map((x) => x.bone))) {
        if (!drawn.has(bone)) {
          const at = out.findIndex((x) => x.bone === bone && x.role === "body" && x.filled && x.kind !== "host" && x.kind !== "loft");
          if (at >= 0) out[at] = host(out[at], bone);
          else { let up = parent(bone); while (up && !drawn.has(up)) up = parent(up); if (!up) continue; const like = drawn.get(up)![0]; out.splice(out.indexOf(like) + 1, 0, host({ ...like, id: `${bone}-body` }, bone)); }
        }
        for (const so of orphans.filter((x) => x.bone === bone)) (drawn.get(bone)!.find((x) => x.material === so.material) ?? drawn.get(bone)![0]).of.push(so.id);
      }
      const ids = new Set(out.filter((x) => x.kind !== "host").map((x) => x.id));
      rep.geometry[v] = out.filter((sh) => !(v === "front" && !sh.filled && /^(sock-top|shorts-hem)-/.test(sh.id)) && !(sh.role === "body" && sh.filled && sh.kind !== "host" && sh.kind !== "loft" && (drawn.get(sh.bone) ?? []).some((x) => regionsOf(x).some((g) => regionsOf(sh).includes(g))))).flatMap((sh) => {
        if (sh.kind !== "host") return [sh];
        const { of, ...rest } = sh;
        return (of as string[]).map((id, i) => { const so = byId.get(id)!; n++; let name = i === 0 && (id === sh.id || !byId.has(sh.id)) ? sh.id : id; while (i > 0 && ids.has(name)) name = `${name}-body`; ids.add(name); return { ...rest, id: name, z: Math.round((sh.z + i * 0.0001) * 1e5) / 1e5, kind: "loft", sections: sectionsOf(so), ...(so.weights ? { weights: so.weights } : {}) }; });
      });
    }
  }
  return n;
}
