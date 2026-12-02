/** 🏐️ Generator of `👤️humans/volleyball-player`: an indoor volleyball player of 1.92 m and 84 kg (right-handed) in a short-sleeved jersey, shorts,
 * knee pads, crew socks and court shoes, with twenty-four clips solved from the keyframe designs of `./clips.ts` on the figure of `./figure.ts`. Writes
 * the asset document and, with `--manifest`, its row and collection entries in the catalog manifest (a read-modify-write of only those).
 * bun volleyball-player.ts [--no-save] [--manifest] [--only <clip,clip>] @see ../../📝️asset-volleyball-player.md */
import { join } from "node:path";
import { mkdirSync } from "node:fs";
import { binding, calibrateAreas, measureDimensions } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/person.ts";
import { decisions, volumeDecisions, type Kit, type PropText } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/texts.ts";
import { STAFFAGE, anchorWorld, duBois, mifflin, r, saveHuman, solidify, tx, type Json, type Offsets } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import { sampleClip } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎞️animation/🟦️.ts";
import { solveChain } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { totalPowerW } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🌡️thermal/⚡️power/🟦️.ts";
import { AGE, BODY_KG, S, STATURE, buildFigure, drawFromBody } from "./figure.ts";
import { CLIPS, NAMED } from "./clips.ts";
import { footSpans, sampleTimes, solveAt, type Rigging } from "./motion.ts";

const arg = (k: string): string | undefined => { const i = process.argv.indexOf(k); return i < 0 ? undefined : process.argv[i + 1]; };
const only = arg("--only")?.split(",");
const GENERATED = join(import.meta.dir, "../../🗑️generated/VP");
const doc = await buildFigure();
const a = doc.asset;
const boneLength = (id: string): number => a.rig.bones.find((b: Json) => b.id === id).lengthM;
const rig: Rigging = { asset: a, upperArm: boneLength("upper-arm-r"), foreArm: boneLength("forearm-r") + a.anchors.find((x: Json) => x.id === "grip-r").x, armReach: 0.7, thigh: boneLength("thigh-r"), shank: boneLength("shank-r"), openDeg: -40 };
const ROOT = { x: 0, y: 0, angleDeg: 0 };
const FEET = ["contact-l", "heel-l", "contact-r", "heel-r"];

//#region 🫁️Respiration
a.thermal.respiration.patterns = [
  { id: "rest", title: tx("Calm breathing between rallies", "Ruhige Atmung zwischen den Ballwechseln"), rateBpm: 15, tidalVolumeL: 0.8, inhaleFraction: 0.4, pauseAfterInhaleFraction: 0.04, exhaleFraction: 0.46, pauseAfterExhaleFraction: 0.1, route: "nose", source: "authored-estimate", reference: "gupta-2010" },
  { id: "play", title: tx("Breathing in the rally through nose and mouth", "Atmung im Ballwechsel durch Nase und Mund"), rateBpm: 30, tidalVolumeL: 1.7, inhaleFraction: 0.44, pauseAfterInhaleFraction: 0.02, exhaleFraction: 0.5, pauseAfterExhaleFraction: 0.04, route: "nose-and-mouth", source: "authored-estimate", reference: "astrand-rodahl-2003" },
];
//#endregion

//#region 🧍️Poses and clips
const wetted = (w: number) => Object.fromEntries(["head-skin", "arm-skin", "leg-skin", "hand-skin"].map((id) => [id, { wettedness: w }]));
const thermalOf = (met: number, feet: number) => binding(a, met, met > 2.5 ? "play" : "rest", met > 2.5 ? 1 : 0.6, { ...wetted(met > 2.5 ? 0.25 : 0.1), ...(feet > 0 ? { shoes: { contact: { fraction: r(0.26 * feet, 2), tempC: 20 } } } : {}) });
const poses: Json[] = [], clips: Json[] = [], report: Json = { clips: {} };
const fmt = (t: number) => String(r(t, 3));
for (const d of CLIPS) {
  if (only && !only.includes(d.id)) continue;
  const times = sampleTimes(d), spans = [...footSpans(d), ...(d.contacts ?? [])];
  const keys: Json[] = [];
  let seed: Offsets | null = null, legError = 0, armError = 0, jump = 0, jumpAt = "";
  if (d.loop) for (const t of times.slice(-2)) seed = solveAt(rig, d, t, seed).offsets;
  const stepOf = (p: Offsets, q: Offsets): [number, string] => { let m = 0, w = ""; for (const bone of new Set([...Object.keys(p), ...Object.keys(q)])) for (const k of ["angleDeg", "abductionDeg", "twistDeg"] as const) { const st = Math.abs((p[bone]?.[k] ?? 0) - (q[bone]?.[k] ?? 0)); if (st > m) { m = st; w = `${bone}.${k}`; } } return [m, w]; };
  const solvedAt = new Map<number, ReturnType<typeof solveAt>>();
  for (const t of [...times]) { const sol = solveAt(rig, d, t, seed); solvedAt.set(t, sol); seed = sol.offsets; }
  for (let pass = 0; pass < 3; pass++) for (let k = 0; k + 1 < times.length; k++) {
    const t0 = times[k]!, t1 = times[k + 1]!;
    if (t1 - t0 < 0.03 || stepOf(solvedAt.get(t0)!.offsets, solvedAt.get(t1)!.offsets)[0] <= 22) continue;
    const tm = r((t0 + t1) / 2, 4);
    solvedAt.set(tm, solveAt(rig, d, tm, solvedAt.get(t0)!.offsets));
    times.splice(k + 1, 0, tm); k++;
  }
  seed = null;
  times.forEach((t, n) => {
    const solved = solvedAt.get(t)!;
    if (seed) { const [st, w] = stepOf(solved.offsets, seed); if (st > jump) { jump = st; jumpAt = `${w} at ${fmt(t)}`; } }
    seed = solved.offsets;
    legError = Math.max(legError, solved.legError); armError = Math.max(armError, solved.armError);
    const named = NAMED.find((x) => x.clip === d.id && Math.abs(x.t - t) < 1e-6);
    const active = spans.filter((s) => s.fromS <= t + 1e-9 && s.toS >= t - 1e-9 && (s.toS - t > 1e-9 || !d.loop || s.toS >= d.durationS - 1e-9)).map((s) => s.anchor);
    const contacts = [...new Set(active)], feet = (contacts.includes("contact-l") ? 1 : 0) + (contacts.includes("contact-r") ? 1 : 0);
    const id = named?.id ?? `${d.id}-k${String(n).padStart(2, "0")}`;
    poses.push({
      id, ...(named ? {} : { key: true }),
      title: named?.title ?? tx(`${d.title.en}, key ${n + 1}`, `${d.title.de}, Schlüsselpose ${n + 1}`),
      description: named?.description ?? tx(`Key pose ${n + 1} of ${times.length} of the clip "${d.title.en}" at ${fmt(t)} s.`, `Schlüsselpose ${n + 1} von ${times.length} des Clips «${d.title.de}» bei ${fmt(t).replace(".", ",")} s.`),
      bones: solved.offsets, root: ROOT, ground: "authored", contacts, thermal: thermalOf(named?.id === "standing" ? 1.8 : d.met, feet), loads: [],
    });
    keys.push({ t, pose: id, ease: "smooth" });
  });
  const events: Json[] = [];
  for (const s of spans.filter((x) => !x.anchor.startsWith("heel-"))) {
    const an = a.anchors.find((x: Json) => x.id === s.anchor).title;
    if (s.fromS > 1e-9) events.push({ t: s.fromS, kind: "contact-on", title: tx(`Floor contact: ${an.en}`, `Bodenkontakt: ${an.de}`), target: s.anchor });
    if (s.toS < d.durationS - 1e-9) events.push({ t: s.toS, kind: "contact-off", title: tx(`Leaves the floor: ${an.en}`, `Verlässt den Boden: ${an.de}`), target: s.anchor });
  }
  for (const b of d.ball) for (const anchor of b.anchors) {
    if (b.fromS > 1e-9) events.push({ t: b.fromS, kind: "contact-on", title: tx(`Ball contact starts: ${b.title.en}`, `Ballkontakt beginnt: ${b.title.de}`), target: anchor });
    events.push({ t: b.toS, kind: "contact-off", title: tx(`Ball leaves: ${b.title.en}`, `Ball verlässt: ${b.title.de}`), target: anchor });
  }
  for (const m of d.marks ?? []) events.push({ t: m.t, kind: "motion", title: m.title });
  events.sort((p, q) => p.t - q.t);
  clips.push({
    id: d.id, title: d.title, description: d.description, durationS: d.durationS, fps: 30, loop: d.loop, rootMotion: "none", keys,
    contacts: spans, phases: d.phases, events,
    tracks: [{ target: "activityMet", ease: "step", keys: [{ t: 0, v: d.met }] }, { target: "breathing", ease: "step", keys: [{ t: 0, v: 1 }] }, { target: "emitter:plume", ease: "step", keys: [{ t: 0, v: 1 }] }],
  });
  report.clips[d.id] = { durationS: d.durationS, loop: d.loop, keys: times.length, legErrorM: r(legError, 4), armErrorM: r(armError, 4), maxKeyStepDeg: r(jump, 1), maxKeyStepAt: jumpAt, flights: d.flights ?? [], travel: d.travel.en, ...(d.gait ? { gait: d.gait } : {}) };
  console.log(`${d.id.padEnd(18)} keys ${String(times.length).padStart(3)}  leg ${legError.toFixed(4)}  arm ${armError.toFixed(4)}  step ${jump.toFixed(1)} deg ${jumpAt}`);
}
a.poses = poses;
a.clips = clips;
//#endregion

//#region 🔬️Measured motion: planted feet, ball contact points, reach
const world = (clip: Json, t: number, anchor: string): number[] => { const s: Json = sampleClip(a, clip, t); return anchorWorld(a, solveChain(a.rig, s.offsets, s.root), anchor); };
for (const clip of clips) {
  const d = CLIPS.find((x) => x.id === clip.id)!, out = report.clips[clip.id];
  let slide = 0, sink = 0, lift = 0, low = Infinity;
  for (const s of footSpans(d)) {
    const pts: number[][] = [];
    for (let t = s.fromS; t <= s.toS + 1e-9; t += 1 / 120) pts.push(world(clip, Math.min(t, clip.loop ? clip.durationS - 1e-6 : clip.durationS), s.anchor));
    const mx = pts.reduce((m, p) => [m[0]! + p[0]! / pts.length, m[1]! + p[2]! / pts.length], [0, 0]);
    for (const p of pts) { slide = Math.max(slide, Math.hypot(p[0]! - mx[0]!, p[2]! - mx[1]!)); sink = Math.max(sink, -p[1]!); lift = Math.max(lift, p[1]!); }
  }
  for (let t = 0; t <= clip.durationS - 1e-6; t += 1 / 60) for (const an of FEET) low = Math.min(low, world(clip, t, an)[1]!);
  out.plant = { slideM: r(slide, 4), sinkM: r(sink, 4), liftM: r(lift, 4), lowestFootM: r(low, 4) };
  out.ball = d.ball.map((b) => ({ anchors: b.anchors, fromS: b.fromS, toS: b.toS, title: b.title.en, at: Object.fromEntries(b.anchors.map((an) => [an, { from: world(clip, b.fromS, an).map((x) => r(x, 3)), to: world(clip, b.toS, an).map((x) => r(x, 3)) }])) }));
  if (d.gait) { const vs: number[] = []; for (const sp of d.contacts ?? []) for (let t = sp.fromS + 0.25 * (sp.toS - sp.fromS); t <= sp.fromS + 0.75 * (sp.toS - sp.fromS); t += 1 / 120) { const p = world(clip, t, sp.anchor), q = world(clip, t + 1 / 240, sp.anchor); vs.push(-((q[0]! - p[0]!) * d.gait.heading[0] + (q[2]! - p[2]!) * d.gait.heading[1]) * 240); } out.gait.stanceFootSpeedMS = r(vs.reduce((x, y) => x + y, 0) / Math.max(1, vs.length), 2); let high = 0; for (const sp of d.contacts ?? []) for (let t = sp.fromS; t <= sp.toS; t += 1 / 120) high = Math.max(high, Math.abs(world(clip, Math.min(t, clip.durationS - 1e-6), sp.anchor)[1]!)); out.gait.stanceFootOffFloorM = r(high, 3); }
  let speed = 0, speedAt = 0;
  for (const an of ["grip-l", "grip-r"]) { let prev = world(clip, 0, an); for (let t = 1 / 240; t <= clip.durationS - 1e-6; t += 1 / 240) { const p = world(clip, t, an), v = Math.hypot(p[0]! - prev[0]!, p[1]! - prev[1]!, p[2]! - prev[2]!) * 240; if (v > speed) { speed = v; speedAt = t; } prev = p; } }
  out.maxHandSpeedMS = r(speed, 1); out.maxHandSpeedAtS = r(speedAt, 3);
  const s: Json = sampleClip(a, clip, clip.loop ? 0 : clip.durationS);
  out.endHip = [r(s.offsets["hip-shift"]?.dx ?? 0, 3), r(s.offsets["hip-lift"]?.dy ?? 0, 3), r(s.offsets["hip-side"]?.dx ?? 0, 3)];
  console.log(`${clip.id.padEnd(18)} plant slide ${slide.toFixed(3)} sink ${sink.toFixed(3)} lift ${lift.toFixed(3)} lowest ${low.toFixed(3)} hand ${speed.toFixed(1)} m/s at ${speedAt.toFixed(2)}  ball ${JSON.stringify(out.ball.map((b: Json) => Object.values(b.at).map((p: Json) => p.from)))}`);
}
//#endregion

//#region 🧾️Identity, provenance and texts
a.title = tx("Volleyball Player", "Volleyballspielende Person");
a.summary = tx(
  "A right-handed indoor volleyball player of 1.92 m and 84 kg (athletic build) in a short-sleeved jersey, shorts, knee pads, crew socks and court shoes, with twenty-four clips in seconds on a court point: ready stance, eight looping gaits in place (walk, jog, sprint, backpedal, shuffle and crossover run to either side), the transition off the net, three-step approach and spike (ball contact 3.1 m above the floor), block jump, standing float and topspin serves, jump serve, jump float serve, overhand set, back set, bump set, forearm pass, dig, sprawl, tip and celebration. Palm, finger-pad and forearm anchors mark where the ball touches; four individually drawn scales from 1:500 to 1:50.",
  "Eine rechtshändige Hallenvolleyball spielende Person von 1,92 m und 84 kg (sportlicher Körperbau) in Kurzarmtrikot, Shorts, Knieschonern, Sportsocken und Hallenschuhen, mit vierundzwanzig Clips in Sekunden auf einem Spielfeldpunkt: Bereitschaftsstellung, acht wiederholte Gangarten am Ort (Gehen, Traben, Sprinten, Rückwärtslaufen, Nachstellschritt und Kreuzschritt-Lauf nach beiden Seiten), Lösen vom Netz, Dreischritt-Anlauf mit Angriffsschlag (Ballkontakt 3,1 m über dem Boden), Blocksprung, Flatter- und Topspin-Aufschlag aus dem Stand, Sprungaufschlag, Sprung-Flatteraufschlag, oberes Zuspiel, Rückwärtspass, Zuspiel im Bagger, Bagger, Abwehr, Sprawl, Finte und Jubel. Anker an Handfläche, Fingerkuppen und Unterarm markieren die Ballkontakte; vier einzeln gezeichnete Massstäbe von 1:500 bis 1:50.");
a.tags = [["human", "human", "Mensch"], ["sport", "sport", "Sport"], ["volleyball", "volleyball", "Volleyball"], ["indoor-volleyball", "indoor volleyball", "Hallenvolleyball"], ["ball-sport", "ball sport", "Ballsport"], ["athlete", "athlete", "Sportler"], ["tall", "tall", "hochgewachsen"], ["jump", "jump", "Sprung"], ["knee-pads", "knee pads", "Knieschoner"]].map(([id, en, de]) => ({ id, title: tx(en!, de!) }));
const GEN = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/VOLLEYBALL-TEACHING-WEBSITE-WITH-5-1-ROTATION-SIMULATION/🧰️scripts/VP/volleyball-player.ts";
a.provenance = {
  author: "Semio staffage, volleyball teaching site", method: "handcrafted", created: "2026-11-30",
  references: [
    ...a.provenance.references.filter((x: Json) => !["cavanagh-1980", "dalleau-1998", "bramble-carrier-1983"].includes(x.id)),
    { id: "din-33402-2-2020", citation: "DIN 33402-2:2020-12 Ergonomie, Körpermasse des Menschen, Teil 2: Werte (stature, segment lengths and breadths of adults)." },
    { id: "fivb-rules-2025", citation: "Fédération Internationale de Volleyball (2024). Official Volleyball Rules 2025-2028 (net height 2.43 m for men and 2.24 m for women, ball circumference 65 to 67 cm, mass 260 to 280 g).", url: "https://www.fivb.com/volleyball/the-game/official-volleyball-rules/" },
    { id: "fivb-coaches-manual-2011", citation: "Fédération Internationale de Volleyball (2011). FIVB Coaches Manual, Level I. Lausanne: FIVB (technique of the serve, pass, set, attack, block and floor defence; teaching progressions and key positions)." },
    { id: "wagner-2009", citation: "Wagner, H., Tilp, M., von Duvillard, S. P., Mueller, E. (2009). Kinematic analysis of volleyball spike jump. International Journal of Sports Medicine 30(10), 760-765 (approach, plant and take-off timing, jump height)." },
    { id: "coleman-1993", citation: "Coleman, S. G. S., Benham, A. S., Northcott, S. R. (1993). A three-dimensional cinematographical analysis of the volleyball spike. Journal of Sports Sciences 11(4), 295-302 (arm swing sequence and contact height)." },
    { id: "reeser-2010", citation: "Reeser, J. C., Fleisig, G. S., Bolt, B., Ruan, M. (2010). Upper limb biomechanics during the volleyball serve and spike. Sports Health 2(5), 368-374 (shoulder and elbow kinematics of the float serve, the jump serve and the spike)." },
    { id: "sheppard-2009", citation: "Sheppard, J. M., Gabbett, T. J., Stanganelli, L.-C. R. (2009). An analysis of playing positions in elite men's volleyball: considerations for competition demands and physiologic characteristics. Journal of Strength and Conditioning Research 23(6), 1858-1866 (stature, mass, spike and block jump reach)." },
  ],
  notes: tx(
    `The body is the athletic figure of the catalog jogger rescaled to a stature of 1.92 m (factor ${r(S, 3)}) with the de Leva segment masses re-weighted to 84 kg; the armband is removed, the kit is renamed and retoned, and a knee pad is drawn on each shank for every scale (outline, revolved profile and loft), replacing the bare kneecap. Because the hip of this figure turns and travels in space, every filled part with a body solid of its scale is drawn from that solid, so the side elevation, the front elevation and the plan agree with the volume in every pose. The rig stands on a fixed court point with a prismatic hip lift, forward travel and side travel and a facing joint, so every technique clip carries its true travel and its feet stay where they are planted; the looping gaits run in place and state the speed at which the court point has to move. Poses are not drawn by hand: each clip is designed as keyframe tracks of hip path, pelvis attitude, trunk, feet and hands, airborne hip paths are the ballistic parabola of the flight time, and the joint angles of every key are solved on the rig. Timings follow the cited coaching manual and kinematic studies; they are authored estimates, not motion capture. Generator: ${GEN}.`,
    `Der Körper ist die sportliche Figur des Katalog-Joggers, auf eine Körperhöhe von 1,92 m skaliert (Faktor ${String(r(S, 3)).replace(".", ",")}), mit auf 84 kg gewichteten Segmentmassen nach de Leva; das Armband ist entfernt, die Kleidung umbenannt und neu getönt, und an jedem Unterschenkel ist für jeden Massstab ein Knieschoner gezeichnet (Umriss, Drehprofil und Loft), der die nackte Kniescheibe ersetzt. Weil sich die Hüfte dieser Figur im Raum dreht und bewegt, ist jedes gefüllte Teil mit einem Körper seines Massstabs aus diesem Körper gezeichnet, sodass Seitenansicht, Vorderansicht und Grundriss in jeder Pose mit dem Volumen übereinstimmen. Das Rig steht auf einem festen Spielfeldpunkt mit prismatischem Hüfthub, Vorwärts- und Seitwärtsweg und einem Drehgelenk für die Blickrichtung, sodass jeder Technik-Clip seinen wahren Weg enthält und die Füsse dort bleiben, wo sie aufsetzen; die wiederholten Gangarten laufen am Ort und nennen die Geschwindigkeit, mit der sich der Spielfeldpunkt bewegen muss. Die Posen sind nicht von Hand gezeichnet: jeder Clip ist als Schlüsselbildspuren von Hüftweg, Beckenlage, Rumpf, Füssen und Händen entworfen, Hüftwege in der Luft sind die Wurfparabel der Flugzeit, und die Gelenkwinkel jeder Schlüsselpose sind am Rig gelöst. Die Zeiten folgen dem genannten Trainerhandbuch und den kinematischen Studien; sie sind Autorenschätzungen, keine Bewegungsaufnahmen. Generator: ${GEN}.`),
};
const kit: Kit = { top: tx("short-sleeved jersey", "Kurzarmtrikot"), shorts: tx("volleyball shorts", "Volleyballshorts"), feet: tx("court shoes over crew socks", "Hallenschuhe über Sportsocken"), band: tx("sweatband", "Schweissband") };
const padText: Record<string, PropText> = {
  "50": { silhouette: tx("Each knee carries a dark knee pad: a sleeve from the kneecap to 0.12 m below the knee joint with the foam cushion standing 12 mm proud at the front and its edge drawn as a seam.", "Jedes Knie trägt einen dunklen Knieschoner: ein Schlauch von der Kniescheibe bis 0,12 m unter das Kniegelenk, dessen Schaumpolster vorn 12 mm vorsteht und dessen Rand als Naht gezeichnet ist."), thinElements: tx("The cushion seam of the knee pad is a 0.18 mm detail stroke.", "Die Polsternaht des Knieschoners ist ein 0,18-mm-Detailstrich."), overlays: tx("The knee pads are a clothing region of their own over the knee.", "Die Knieschoner sind eine eigene Kleidungsregion über dem Knie.") },
  "100": { silhouette: tx("Knee pads: one dark form per knee with the cushion bulge at the front.", "Knieschoner: eine dunkle Form je Knie mit der Polsterwölbung vorn."), omitted: tx("The cushion seam of the knee pads.", "Die Polsternaht der Knieschoner.") },
  "200": { silhouette: tx("Knee pads: one dark band per knee of 0.8 mm on paper.", "Knieschoner: ein dunkles Band je Knie von 0,8 mm auf dem Papier."), retained: tx("The knee pads stay a separate dark mass: they identify the sport.", "Die Knieschoner bleiben eine eigene dunkle Masse: sie kennzeichnen die Sportart.") },
  "500": { merged: tx("The knee pads (0.3 mm on paper) are merged into the shank form and painted with it.", "Die Knieschoner (0,3 mm auf dem Papier) sind mit der Unterschenkelform zusammengefasst und werden mit ihr eingefärbt.") },
};
for (const k of ["50", "100", "200", "500"]) a.representations[k].decisions = decisions(k, kit, padText[k]!);
const who = tx("a 1.92 m volleyball player of athletic build", "eine 1,92 m grosse, sportlich gebaute Volleyball spielende Person");
for (const k of ["50", "100", "200", "500"]) a.volumes[k].decisions = volumeDecisions(k, who, {
  body: k === "500" ? tx("The knee pads are below the 75 mm feature and are part of the shank.", "Die Knieschoner liegen unter dem Merkmal von 75 mm und gehören zum Unterschenkel.") : tx("Each knee pad is a loft around the knee and the head of the shank, 6 mm proud of the calf and 12 mm at the kneecap, in place of the bare kneecap.", "Jeder Knieschoner ist ein Loft um das Knie und den Schienbeinkopf, 6 mm über der Wade und 12 mm an der Kniescheibe, anstelle der nackten Kniescheibe."),
  thermal: tx("The knee pads are one clothing region; the skin of the shank starts below them.", "Die Knieschoner sind eine Kleidungsregion; die Haut des Unterschenkels beginnt darunter."),
  structure: tx("The knee pads carry no load; the skeleton is that of the bare leg.", "Die Knieschoner tragen keine Last; das Skelett ist das des nackten Beins."),
});
const area = r(duBois(BODY_KG, STATURE), 2);
a.thermal.assumptions = [
  tx(`DuBois skin area for 1.92 m and 84 kg (${area} m2); a short-sleeved polyester jersey (0.09 clo) and shorts (0.05 clo) after ISO 9920 leave forearms, thighs and calves bare; the knee pads are 12 mm of EVA foam (0.28 m2 K/W, nearly vapour-tight) over about 6 % of the skin; layer resistances include the enclosed air.`, `DuBois-Hautfläche für 1,92 m und 84 kg (${String(area).replace(".", ",")} m2); ein Kurzarmtrikot aus Polyester (0,09 clo) und Shorts (0,05 clo) nach ISO 9920 lassen Unterarme, Oberschenkel und Waden frei; die Knieschoner sind 12 mm EVA-Schaum (0,28 m2 K/W, nahezu dampfdicht) über etwa 6 % der Haut; die Schichtwiderstände enthalten die eingeschlossene Luft.`),
  tx("Metabolic rates after the Compendium of Physical Activities: 4 met in the ready stance (15725, volleyball, general), 6 met in the shuffle and the backpedal (15711, competitive, in gymnasium), 3.3 met walking (17190), 7 met jogging (12020) and 12 met sprinting (12130), 8 met through attack, block, jump serve and sprawl (15720, beach volleyball as the upper bound of rally bursts), 4.5 to 6.5 met for the serves, 5 met for sets and passes, 7 met for the dig, 1.8 met standing between rallies; skin wettedness 0.25 in play. Skin blood flow limits 6.3 to 90 L/(m2 h), set points 36.8/34.1 degrees Celsius after the Gagge two-node model; basal metabolism by the Mifflin-St Jeor equation for men.", "Stoffwechselraten nach dem Compendium of Physical Activities: 4 met in der Bereitschaftsstellung (15725, Volleyball allgemein), 6 met im Nachstellschritt und beim Rückwärtslaufen (15711, Wettkampf in der Halle), 3,3 met beim Gehen (17190), 7 met beim Traben (12020) und 12 met beim Sprinten (12130), 8 met bei Angriff, Block, Sprungaufschlag und Sprawl (15720, Beachvolleyball als obere Grenze der Belastungsspitzen), 4,5 bis 6,5 met bei den Aufschlägen, 5 met bei Zuspiel und Annahme, 7 met in der Abwehr, 1,8 met im Stehen zwischen den Ballwechseln; Hautbenetzung 0,25 im Spiel. Hautdurchblutung 6,3 bis 90 L/(m2 h), Sollwerte 36,8/34,1 Grad Celsius nach dem Zwei-Knoten-Modell von Gagge; Grundumsatz nach der Mifflin-St-Jeor-Gleichung für Männer."),
  tx("Rally breathing 30 breaths per minute with 1.7 L (51 L/min), calm breathing 15 per minute with 0.8 L through the nose; exhaled air 34 degrees Celsius, 95 % humidity. Authored estimates guided by the cited sources.", "Atmung im Ballwechsel 30 Atemzüge pro Minute mit 1,7 L (51 L/min), ruhige Atmung 15 pro Minute mit 0,8 L durch die Nase; Ausatemluft 34 Grad Celsius, 95 % Feuchte. Autorenschätzungen nach den genannten Quellen."),
  tx("Contact conduction through the soles uses 26 % of the shoe area per planted foot at a 20 degrees Celsius hall floor; no ball is part of the asset.", "Die Wärmeleitung durch die Sohlen nutzt 26 % der Schuhfläche je aufgesetztem Fuss bei 20 Grad Celsius Hallenboden; zum Asset gehört kein Ball."),
];
a.structure = {
  gravityMS2: 9.80665, dynamics: "quasi-static", supports: [],
  assumptions: [
    tx("Quasi-static model: segment masses as point masses at the de Leva centres on the foot anchors that stand on the floor and, in the sprawl, on the hand anchors; every instant of a clip is a static equilibrium. The inertia of the motion is not a load here: the real ground reactions at the spike take-off and landing reach several body weights (Wagner et al. 2009) and are not shown.", "Quasistatisches Modell: Segmentmassen als Punktmassen in den Schwerpunkten nach de Leva auf den Fussankern, die am Boden stehen, und beim Sprawl auf den Handankern; jeder Zeitpunkt eines Clips ist ein statisches Gleichgewicht. Die Trägheit der Bewegung ist hier keine Last: die realen Bodenreaktionskräfte bei Absprung und Landung des Angriffsschlags erreichen ein Mehrfaches des Körpergewichts (Wagner et al. 2009) und werden nicht gezeigt."),
    tx("In the flight phases no contact is active: the hip follows the ballistic parabola of the flight time and the structural solution is the free body without reactions. The ball is not part of the asset, so the impulse of a ball contact (about 0.27 kg stopped or accelerated within 10 to 70 ms) is not a load.", "In den Flugphasen ist kein Kontakt aktiv: die Hüfte folgt der Wurfparabel der Flugzeit und die Tragwerkslösung ist der freie Körper ohne Reaktionen. Der Ball gehört nicht zum Asset, der Impuls eines Ballkontakts (etwa 0,27 kg in 10 bis 70 ms gestoppt oder beschleunigt) ist also keine Last."),
    tx("Joint loads are rigid-segment resultants, not clinical bone or muscle forces. The authored mass split assigns the neck and the head separate masses, preserving their combined neutral centre of mass.", "Gelenklasten sind Resultierende starrer Segmente, keine klinischen Knochen- oder Muskelkräfte. Die geschätzte Masse verteilt sich getrennt auf Hals und Kopf; der gemeinsame Schwerpunkt in Neutralstellung bleibt erhalten."),
  ],
  clinical: false,
};
//#endregion

const SPREAD = ["pelvis", "torso", "chest", "neck", "head", "thigh-l", "shank-l", "foot-l", "toe-l", "thigh-r", "shank-r", "foot-r", "toe-r"];
a.presentation = { defaultPose: "standing", defaultClip: "ready-stance", defaultScale: 100 };
a.completion = "authored";
a.thermal.body = { ...a.thermal.body, massKg: BODY_KG, skinAreaM2: r(duBois(BODY_KG, STATURE), 3), basalMetabolismW: r(mifflin(BODY_KG, STATURE, AGE, "male"), 1), source: "authored-estimate", reference: "gagge-1971" };
if (!only) {
  const native = (Object.values(a.representations) as Json[]).flatMap((rep) => ["elevation", "front", "plan"].flatMap((v) => (rep.geometry[v] as Json[]).filter((x) => (x.kind === "loft" || x.kind === "path") && !x.solid)));
  for (const x of native) x.solid = { kind: "native" };
  console.log("solidified", solidify(a, SPREAD));
  for (const x of native) delete x.solid;
  console.log("drawn from body", drawFromBody(a));
  console.log("areas", calibrateAreas(a));
  const dims = measureDimensions(a);
  console.log("dims", JSON.stringify(a.dimensions), JSON.stringify(dims.byScale));
}
mkdirSync(GENERATED, { recursive: true });
await Bun.write(join(GENERATED, "motion-report.json"), JSON.stringify(report, null, 1));
if (!process.argv.includes("--no-save")) console.log(await saveHuman(doc));
else await Bun.write(join(GENERATED, "volleyball-player.json"), JSON.stringify(doc));

if (process.argv.includes("--manifest")) {
  const path = join(STAFFAGE, "🗂️catalog/🔣️.json");
  const row = {
    id: a.id, category: a.category, styles: ["realistic"], title: a.title, heightM: a.dimensions.heightM, widthM: a.dimensions.widthM, powerW: Math.round(totalPowerW(a) * 10) / 10,
    poses: a.poses.filter((p: Json) => !p.key).map((p: Json) => p.id), clips: a.clips.map((c: Json) => c.id),
    representations: Object.fromEntries(["50", "100", "200", "500"].map((k) => [k, a.representations[k].status])), symbols: a.symbols.map((s: Json) => s.id), analytics: ["thermal", "transport", "structural"], exports: a.exports,
    distinction: tx("The only person of the catalog that leaves the floor for a whole technique and comes back to it: twenty-four volleyball clips on a court point, the techniques with their true travel and the gaits in place, ballistic flights of up to 0.82 s, and anchors on palm, finger pads and forearms where a ball touches.", "Die einzige Person des Katalogs, die für eine ganze Technik den Boden verlässt und wieder landet: vierundzwanzig Volleyball-Clips auf einem Spielfeldpunkt, die Techniken mit ihrem wahren Weg und die Gangarten am Ort, Flugphasen von bis zu 0,82 s und Anker an Handfläche, Fingerkuppen und Unterarmen, wo ein Ball berührt."),
    completion: a.completion,
  };
  /** The manifest is edited as text so that no other row is re-serialised: only the block of this row is replaced or inserted, and this id is appended to its collections. */
  let text = await Bun.file(path).text();
  const block = JSON.stringify(row, null, 2).split("\n").map((l) => `    ${l}`).join("\n");
  const lines = text.split("\n");
  const entryStart = (id: string): number => lines.findIndex((l, k) => l === `      "id": "${id}",` && lines[k + 1]?.startsWith(`      "category"`));
  const endOf = (start: number): number => { let k = start; while (!/^    \},?$/.test(lines[k]!)) k++; return k; };
  const mine = entryStart(a.id);
  if (mine >= 0) { const end = endOf(mine); lines.splice(mine - 1, end - mine + 2, ...(block + (lines[end]!.endsWith(",") ? "," : "")).split("\n")); }
  else { const end = endOf(entryStart("basketball-player")); lines.splice(end + 1, 0, ...(block + ",").split("\n")); }
  text = lines.join("\n");
  const manifest = JSON.parse(text);
  for (const id of ["sports-and-leisure", "volleyball"]) {
    const c = manifest.collections.find((x: Json) => x.id === id);
    if (!c) throw new Error(`collection ${id} is missing: add it by hand once`);
    if (!c.assets.includes(a.id)) { const last = c.assets[c.assets.length - 1], at = text.indexOf(`"${last}"\n      ]`, text.indexOf(`"id": "${id}"`)); text = `${text.slice(0, at)}"${last}",\n        "${a.id}"${text.slice(at + last.length + 2)}`; }
  }
  JSON.parse(text);
  await Bun.write(path, text);
  console.log("manifest row", JSON.stringify(row).slice(0, 300));
}
