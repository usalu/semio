/** 🎞️ The twenty-four clip designs of the volleyball player (right-handed): keyframe tracks in seconds, metres and degrees with x towards the net, y up
 * and z to the player's left; the court point (0, 0, 0) is the floor point under the hip at t = 0. Timings follow the FIVB coaches manual and the
 * cited kinematic studies: a three-step approach of about 1.0 s, a plant of 0.3 s, ball contact near the apex, a set contact of 0.07 s.
 * @see ./motion.ts @see ./volleyball-player.ts */
import { tx, type T2 } from "../../../../☀️22/STAFFAGE-HUMAN-COLLECTION-WAVE/🧰️scripts/HW-07/lib.ts";
import type { Design, Foot, Hand, Track, Trunk, V3 } from "./motion.ts";

export type Phase = { id: string; fromS: number; toS: number; title: T2; ballistic?: boolean };
export type BallContact = { anchors: string[]; fromS: number; toS: number; title: T2 };
export type ClipDesign = Design & {
  title: T2; description: T2; met: number; phases: Phase[]; ball: BallContact[]; marks?: { t: number; title: T2 }[];
  contacts?: { anchor: string; fromS: number; toS: number }[]; travel: T2; gait?: { speedMS: number; strideM: number; heading: [number, number]; duty: number };
};
export type Named = { id: string; clip: string; t: number; title: T2; description: T2 };

const F = (x: number, z: number, o: Partial<Foot> = {}): Foot => ({ b: [x, z], ...o });
const A = (x: number, y: number, z: number, heel = 0): Foot => ({ rel: [x, y, z], heel });
const T = (t: number, c: number, n: number, h: number, o: Partial<Trunk> = {}): Trunk => ({ t, c, n, h, ...o });
const mirror = (v: V3 | undefined): V3 | undefined => (v ? [v[0], v[1], -v[2]] : undefined);
/** 🙌️ The same keyframe for both hands, mirrored about the sagittal plane (written for the left hand). */
function both(lh: Track<Hand>, rh: Track<Hand>, t: number, m: V3, o: Partial<Hand> = {}): void {
  lh.push([t, { m, ...o }]);
  rh.push([t, { m: mirror(m)!, ...o, ...(o.palm ? { palm: mirror(o.palm) } : {}), ...(o.fingers ? { fingers: mirror(o.fingers) } : {}), ...(o.elbow ? { elbow: mirror(o.elbow) } : {}) }]);
}
/** 🤲️ The forearm platform: both hands joined at (x, y, z) relative to the mid-shoulder point, elbows locked, the radial-volar side of the forearms up. */
function platform(lh: Track<Hand>, rh: Track<Hand>, t: number, x: number, y: number, z = 0): void {
  lh.push([t, { m: [x, y, z + 0.028], plat: true }]);
  rh.push([t, { m: [x, y, z - 0.028], plat: true }]);
}
const phase = (id: string, fromS: number, toS: number, en: string, de: string, ballistic = false): Phase => ({ id, fromS, toS, title: tx(en, de), ...(ballistic ? { ballistic } : {}) });

const READY_T = T(-10, -6, 12, 12);
const READY_HAND: V3 = [0.3, -0.33, 0.2];
const LOW_HAND: V3 = [0.22, -0.42, 0.26];

//#region 🧍️Ready stance
function readyStance(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, READY_HAND); both(lh, rh, 1.2, [0.31, -0.345, 0.2]); both(lh, rh, 2.4, READY_HAND);
  return {
    id: "ready-stance", durationS: 2.4, loop: true, dt: 0.4, met: 4,
    title: tx("Ready stance", "Bereitschaftsstellung"),
    description: tx("Medium ready posture between actions: feet wider than the shoulders, weight on the balls of the feet, knees over the toes, trunk leaning forward, arms loose in front of the body; one calm breath lowers and lifts the hips by 15 mm.", "Mittlere Bereitschaftshaltung zwischen den Aktionen: Füsse breiter als die Schultern, Gewicht auf den Fussballen, Knie über den Zehen, Rumpf vorgeneigt, Arme locker vor dem Körper; ein ruhiger Atemzug senkt und hebt die Hüfte um 15 mm."),
    travel: tx("none", "keiner"),
    hip: [[0, [0, 0.82, 0]], [1.2, [0, 0.805, 0]], [2.4, [0, 0.82, 0]]], pitch: [[0, -20], [2.4, -20]],
    trunk: [[0, READY_T], [1.2, T(-10, -5, 12, 12)], [2.4, READY_T]],
    L: [[0, F(0.13, 0.3, { heel: 3, yaw: 10 })], [2.4, F(0.13, 0.3, { heel: 3, yaw: 10 })]], R: [[0, F(0.13, -0.3, { heel: 3, yaw: -10 })], [2.4, F(0.13, -0.3, { heel: 3, yaw: -10 })]],
    lh, rh, phases: [phase("breath", 0, 2.4, "One breath in the ready stance", "Ein Atemzug in der Bereitschaftsstellung")], ball: [],
  };
}
//#endregion

//#region 🏃️Locomotion in place
/** 🏃️ A looping gait in place: the hip stays over the court point and each foot, while it stands, travels against the heading at the speed of the gait, so a figure whose court point moves at `v` along the heading plants its feet. `dir` is the heading (x forward, z left), `duty` the stance fraction of the cycle (below 0.5 the gait has flight phases), `stance` rows are [stance fraction, heel degrees, ball height], `swing` rows [swing fraction, position along the heading in stance lengths, ball height, heel degrees]. */
type Gait = {
  id: string; title: T2; description: T2; met: number; T: number; v: number; duty: number; dir: [number, number]; lead: "l" | "r";
  hip: number; bounce: number; pitch: number; trunk: Trunk; yaw?: number; base: { l: [number, number]; r: [number, number] }; footYaw: { l: number; r: number };
  stance: number[][]; swing: number[][]; hands: { fwd: V3; back: V3 } | null;
};
const lerpRows = (rows: number[][], f: number): number[] => { let i = 0; while (i < rows.length - 2 && f > rows[i + 1]![0]!) i++; const p = rows[i]!, q = rows[i + 1]!, w = Math.min(1, Math.max(0, (f - p[0]!) / (q[0]! - p[0]!))); return p.map((x, k) => x + (q[k]! - x) * w); };
function gait(g: Gait): ClipDesign {
  const N = 20, S = g.v * g.duty * g.T, r3 = (x: number) => Math.round(x * 1e4) / 1e4, wrap = (p: number) => ((p % 1) + 1) % 1;
  const last = g.stance[g.stance.length - 1]!, first = g.stance[0]!;
  const swing = [[0, -0.5, last[2]!, last[1]!], ...g.swing.slice(0, -1), [1, 0.5, first[2]!, first[1]!]];
  const foot = (side: "l" | "r", p: number): Foot => {
    let s: number, y: number, heel: number;
    if (p <= g.duty) { const row = lerpRows(g.stance, p / g.duty); s = S * (0.5 - p / g.duty); heel = row[1]!; y = row[2]!; }
    else { const row = lerpRows(swing, (p - g.duty) / (1 - g.duty)); s = S * row[1]!; y = row[2]!; heel = row[3]!; }
    return F(r3(g.base[side][0] + g.dir[0] * s), r3(g.base[side][1] + g.dir[1] * s), { y: r3(Math.max(0, y)), heel: r3(heel), yaw: g.footYaw[side] });
  };
  const off = { l: g.lead === "l" ? 0 : 0.5, r: g.lead === "r" ? 0 : 0.5 }, times = Array.from({ length: N + 1 }, (_, k) => r3((k / N) * g.T));
  const L: Track<Foot> = times.map((t, k) => [t, foot("l", wrap(k / N - off.l))]), R: Track<Foot> = times.map((t, k) => [t, foot("r", wrap(k / N - off.r))]);
  const flight = g.duty < 0.5, low = flight ? g.duty / 2 : 0, period = 0.5;
  const hip: Track<V3> = times.map((t, k) => [t, [0, r3(g.hip - g.bounce * Math.cos((2 * Math.PI * (k / N - low)) / period)), 0]]);
  const hand = (side: "l" | "r", k: number): Hand => { const h = g.hands!, w = 0.5 + 0.5 * Math.cos(2 * Math.PI * (k / N - off[side] - 0.5)), z = side === "l" ? 1 : -1; return { m: [r3(h.back[0] + (h.fwd[0] - h.back[0]) * w), r3(h.back[1] + (h.fwd[1] - h.back[1]) * w), r3(z * (h.back[2] + (h.fwd[2] - h.back[2]) * w))] }; };
  const lh: Track<Hand> = times.map((t, k) => [t, g.hands ? hand("l", k) : { m: READY_HAND }]), rh: Track<Hand> = times.map((t, k) => [t, g.hands ? hand("r", k) : { m: mirror(READY_HAND)! }]);
  const span = (side: "l" | "r") => { const a = off[side] * g.T, b = (off[side] + g.duty) * g.T; return b <= g.T + 1e-9 ? [{ anchor: `contact-${side}`, fromS: r3(a), toS: r3(Math.min(b, g.T)) }] : [{ anchor: `contact-${side}`, fromS: r3(a), toS: g.T }, { anchor: `contact-${side}`, fromS: 0, toS: r3(b - g.T) }]; };
  const first2 = g.lead === "l" ? tx("left", "links") : tx("right", "rechts"), second = g.lead === "l" ? tx("right", "rechts") : tx("left", "links"), h = g.T / 2, d = r3(g.duty * g.T);
  const phases = flight
    ? [phase("stance-lead", 0, d, `Stance, ${first2.en}`, `Standphase ${first2.de}`), phase("flight-1", d, h, "Flight", "Flugphase", true), phase("stance-trail", h, r3(h + d), `Stance, ${second.en}`, `Standphase ${second.de}`), phase("flight-2", r3(h + d), g.T, "Flight", "Flugphase", true)]
    : [phase("step-lead", 0, h, `Step, ${first2.en}`, `Schritt ${first2.de}`), phase("step-trail", h, g.T, `Step, ${second.en}`, `Schritt ${second.de}`)];
  const heading = g.dir[0] > 0 ? tx("forward", "vorwärts") : g.dir[0] < 0 ? tx("backward", "rückwärts") : g.dir[1] > 0 ? tx("to the left", "nach links") : tx("to the right", "nach rechts");
  const stride = r3(g.v * g.T), num = (x: number) => String(Math.round(x * 100) / 100), de = (x: number) => num(x).replace(".", ",");
  return {
    id: g.id, durationS: g.T, loop: true, dt: g.T / N, met: g.met, title: g.title,
    description: tx(`${g.description.en} In place: the court point is meant to move ${heading.en} at ${num(g.v)} m/s (${num(stride)} m per cycle of ${num(g.T)} s), then the standing foot rests on the floor; stance takes ${Math.round(g.duty * 100)} % of the cycle${flight ? ", with a flight phase after each stance" : ""}.`, `${g.description.de} Am Ort: der Spielfeldpunkt soll sich mit ${de(g.v)} m/s ${heading.de} bewegen (${de(stride)} m je Zyklus von ${de(g.T)} s), dann ruht der Standfuss am Boden; die Standphase dauert ${Math.round(g.duty * 100)} % des Zyklus${flight ? ", mit einer Flugphase nach jeder Standphase" : ""}.`),
    travel: tx(`in place; move the court point ${heading.en} at ${num(g.v)} m/s`, `am Ort; Spielfeldpunkt mit ${de(g.v)} m/s ${heading.de} bewegen`),
    gait: { speedMS: g.v, strideM: stride, heading: [g.dir[0], g.dir[1]], duty: g.duty },
    hip, pitch: [[0, g.pitch], [g.T, g.pitch]], ...(g.yaw ? { yaw: [[0, g.yaw], [g.T, g.yaw]] as Track<number> } : {}), trunk: [[0, g.trunk], [g.T, g.trunk]],
    L, R, lh, rh, ball: [], contacts: [...span("l"), ...span("r")], phases,
  };
}
const WALK_STANCE = [[0, -12, 0.03], [0.12, 0, 0], [0.7, 0, 0], [1, 50, 0]], WALK_SWING = [[0.2, -0.35, 0.08, 45], [0.55, 0.1, 0.07, 10], [0.85, 0.48, 0.05, -15], [1, 0.5, 0.03, -12]];
const JOG_STANCE = [[0, -5, 0.01], [0.15, 0, 0], [0.6, 5, 0], [1, 55, 0]], JOG_SWING = [[0.25, -0.55, 0.28, 70], [0.55, 0.05, 0.2, 30], [0.85, 0.5, 0.08, 0], [1, 0.5, 0.01, -5]];
const STRAIGHT = { l: [0.14, 0.1] as [number, number], r: [0.14, -0.1] as [number, number] };
const locomotion = (): ClipDesign[] => [
  gait({ id: "walk", title: tx("Walk", "Gehen"), description: tx("Relaxed walk between rallies: heel strike ahead of the body, roll over the flat foot, push off the toes, arms swinging against the legs.", "Lockeres Gehen zwischen den Ballwechseln: Fersenaufsatz vor dem Körper, Abrollen über den flachen Fuss, Abdruck über die Zehen, die Arme schwingen gegengleich."), met: 3.3, T: 1.04, v: 1.4, duty: 0.62, dir: [1, 0], lead: "l", hip: 0.945, bounce: 0.018, pitch: -3, trunk: T(-2, -1, 3, 4), base: STRAIGHT, footYaw: { l: 6, r: -6 }, stance: WALK_STANCE, swing: WALK_SWING, hands: { fwd: [0.2, -0.56, 0.22], back: [-0.2, -0.56, 0.24] } }),
  gait({ id: "jog", title: tx("Jog", "Traben"), description: tx("Easy jog to a new position: midfoot landing under the body, a short flight after each push-off, elbows bent to about 90 degrees.", "Lockerer Trab zu einer neuen Position: Mittelfussaufsatz unter dem Körper, eine kurze Flugphase nach jedem Abdruck, Ellbogen etwa 90 Grad gebeugt."), met: 7, T: 0.72, v: 3, duty: 0.4, dir: [1, 0], lead: "l", hip: 0.925, bounce: 0.03, pitch: -8, trunk: T(-4, -3, 6, 6), base: STRAIGHT, footYaw: { l: 4, r: -4 }, stance: JOG_STANCE, swing: JOG_SWING, hands: { fwd: [0.26, -0.24, 0.2], back: [-0.1, -0.38, 0.25] } }),
  gait({ id: "run", title: tx("Run", "Sprinten"), description: tx("Sprint after a ball: forefoot landing, stance of 0.14 s, heel kicked up behind and the knee driven forward and up, strong arm drive, trunk leaning forward.", "Sprint zum Ball: Vorfussaufsatz, Standphase von 0,14 s, Ferse hinten hochgezogen und das Knie nach vorn oben geführt, kräftiger Armeinsatz, Rumpf vorgeneigt."), met: 12, T: 0.5, v: 5.5, duty: 0.28, dir: [1, 0], lead: "l", hip: 0.92, bounce: 0.035, pitch: -14, trunk: T(-6, -4, 10, 10), base: STRAIGHT, footYaw: { l: 2, r: -2 }, stance: [[0, 5, 0], [0.5, 10, 0], [1, 60, 0]], swing: [[0.2, -0.75, 0.35, 80], [0.45, -0.1, 0.45, 60], [0.7, 0.6, 0.3, 10], [0.9, 0.65, 0.1, 0], [1, 0.5, 0, 5]], hands: { fwd: [0.3, -0.12, 0.18], back: [-0.2, -0.3, 0.26] } }),
  gait({ id: "backpedal", title: tx("Backpedal", "Rückwärtslaufen"), description: tx("Short quick steps backwards with the eyes on the ball: the ball of the foot lands behind the hips, the knees stay bent and the trunk leans slightly forward.", "Kurze schnelle Schritte rückwärts mit Blick zum Ball: der Fussballen setzt hinter der Hüfte auf, die Knie bleiben gebeugt und der Rumpf ist leicht vorgeneigt."), met: 6, T: 0.56, v: 2, duty: 0.55, dir: [-1, 0], lead: "l", hip: 0.88, bounce: 0.015, pitch: -12, trunk: T(-6, -4, 8, 8), base: { l: [0.1, 0.13], r: [0.1, -0.13] }, footYaw: { l: 6, r: -6 }, stance: [[0, 20, 0], [0.3, 3, 0], [0.8, 0, 0], [1, -8, 0.01]], swing: [[0.3, -0.2, 0.05, 5], [0.7, 0.3, 0.05, 15], [1, 0.5, 0, 20]], hands: { fwd: [0.26, -0.3, 0.22], back: [0.06, -0.42, 0.26] } }),
  ...(["l", "r"] as const).map((side) => { const z = side === "l" ? 1 : -1, name = side === "l" ? tx("left", "links") : tx("right", "rechts"); return gait({ id: side === "l" ? "shuffle-left" : "shuffle-right", title: tx(`Shuffle to the ${name.en}`, `Nachstellschritt nach ${name.de}`), description: tx(`Side shuffle to the ${name.en} in the ready posture, facing the net: the lead foot steps out, the trail foot closes without crossing, the hips stay low and level.`, `Seitlicher Nachstellschritt nach ${name.de} in der Bereitschaftshaltung mit Blick zum Netz: der Führungsfuss setzt hinaus, der Nachstellfuss schliesst auf, ohne zu kreuzen, die Hüfte bleibt tief und auf gleicher Höhe.`), met: 6, T: 0.46, v: 1.5, duty: 0.6, dir: [0, z], lead: side, hip: 0.8, bounce: 0, pitch: -20, trunk: READY_T, base: { l: [0.13, 0.28], r: [0.13, -0.28] }, footYaw: { l: 10, r: -10 }, stance: [[0, 3, 0], [1, 3, 0]], swing: [[0.5, 0, 0.05, 3], [1, 0.5, 0, 3]], hands: null }); }),
  ...(["l", "r"] as const).map((side) => { const z = side === "l" ? 1 : -1, name = side === "l" ? tx("left", "links") : tx("right", "rechts"); return gait({ id: side === "l" ? "crossover-left" : "crossover-right", title: tx(`Crossover run to the ${name.en}`, `Kreuzschritt-Lauf nach ${name.de}`), description: tx(`Crossover run to the ${name.en} for a ball out of shuffle range: the hips turn 40 degrees into the run, the far leg crosses in front of the near one, the shoulders stay towards the net.`, `Kreuzschritt-Lauf nach ${name.de} für einen Ball ausserhalb der Reichweite des Nachstellschritts: die Hüfte dreht 40 Grad in die Laufrichtung, das ferne Bein kreuzt vor dem nahen, die Schultern bleiben zum Netz gerichtet.`), met: 8, T: 0.6, v: 2.6, duty: 0.42, dir: [0, z], lead: side, hip: 0.9, bounce: 0.025, pitch: -10, trunk: T(-5, -3, 6, 6, { ct: -30 * z, ht: -8 * z }), yaw: 40 * z, base: side === "l" ? { l: [-0.05, 0.05], r: [0.2, -0.05] } : { l: [0.2, 0.05], r: [-0.05, -0.05] }, footYaw: { l: 50 * z, r: 50 * z }, stance: JOG_STANCE, swing: JOG_SWING, hands: { fwd: [0.26, -0.24, 0.2], back: [-0.08, -0.38, 0.25] } }); }),
];

function transitionToApproach(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, [0.25, 0.1, 0.2]); both(lh, rh, 0.3, LOW_HAND); both(lh, rh, 1.7, LOW_HAND);
  const side = { yaw: -70 };
  return {
    id: "transition-to-approach", durationS: 1.7, loop: false, met: 7,
    title: tx("Transition off the net", "Lösen vom Netz"),
    description: tx("Transition of a front-row attacker from the net to the attack line: the hips open 70 degrees to the right, a drop step with the right foot, a crossover of the left and a third step carry the hips 2.65 m back from the net in 1.4 s while the shoulders and the head stay turned to the ball; the last two steps turn the body back to the net and end in the stance the approach starts from.", "Lösen einer Angriffsperson der Vorderreihe vom Netz zur Angriffslinie: die Hüfte öffnet 70 Grad nach rechts, ein Rückschritt mit dem rechten Fuss, ein Kreuzschritt des linken und ein dritter Schritt tragen die Hüfte in 1,4 s 2,65 m vom Netz weg, während Schultern und Kopf zum Ball gedreht bleiben; die letzten zwei Schritte drehen den Körper zurück zum Netz und enden in der Stellung, aus der der Anlauf beginnt."),
    travel: tx("2.65 m backward (away from the net), facing the net again at the end", "2,65 m rückwärts (vom Netz weg), am Ende wieder mit Blick zum Netz"),
    hip: [[0, [0, 0.93, 0]], [0.3, [-0.3, 0.9, -0.05]], [0.58, [-0.95, 0.92, -0.1]], [0.86, [-1.65, 0.92, -0.1]], [1.14, [-2.35, 0.9, -0.05]], [1.38, [-2.62, 0.9, 0]], [1.7, [-2.65, 0.9, 0]]],
    pitch: [[0, -8], [0.3, -12], [1.14, -12], [1.7, -12]], yaw: [[0, 0], [0.3, -45], [0.58, -70], [0.86, -60], [1.14, -20], [1.38, 0], [1.7, 0]],
    trunk: [[0, T(-4, -2, 6, 8)], [0.58, T(-6, -4, 8, 8, { ct: 30, nt: 20, ht: 20 })], [0.86, T(-6, -4, 8, 8, { ct: 28, nt: 20, ht: 18 })], [1.38, T(-6, -4, 8, 8)], [1.7, T(-6, -4, 8, 8)]],
    L: [[0, F(0.14, 0.2, { yaw: 8 })], [0.32, F(0.14, 0.2, { yaw: 8, heel: 30 })], [0.45, A(0.1, -0.8, 0.12, 15)], [0.58, F(-1.25, -0.05, side)], [0.88, F(-1.25, -0.05, { ...side, heel: 35 })], [1.01, A(0.05, -0.8, 0.14, 15)], [1.14, F(-2.55, 0.2, { yaw: 8 })], [1.7, F(-2.55, 0.2, { yaw: 8 })]],
    R: [[0, F(0.14, -0.2, { yaw: -8 })], [0.05, F(0.14, -0.2, { yaw: -8 })], [0.18, A(0.0, -0.82, -0.2, 10)], [0.3, F(-0.55, -0.35, { yaw: -80 })], [0.6, F(-0.55, -0.35, { yaw: -80, heel: 35 })], [0.73, A(0.05, -0.8, -0.14, 15)], [0.86, F(-2, -0.3, { yaw: -60 })], [1.16, F(-2, -0.3, { yaw: -60, heel: 35 })], [1.27, A(0.1, -0.82, -0.16, 10)], [1.38, F(-2.49, -0.2, { yaw: -8 })], [1.7, F(-2.49, -0.2, { yaw: -8 })]],
    lh, rh, ball: [],
    phases: [phase("open", 0, 0.3, "Hips open, drop step", "Hüfte öffnet, Rückschritt"), phase("run", 0.3, 1.14, "Crossover steps off the net", "Kreuzschritte vom Netz weg"), phase("set-up", 1.14, 1.7, "Turn back to the net, approach stance", "Zurückdrehen zum Netz, Anlaufstellung")],
  };
}
//#endregion

//#region 🏐️Attack: spike and tip
/** 🦵️ Both legs through a flight that starts at `t0` and lasts `T`: toes pointed, heels kicked back by `kick` at `tk`, legs reaching for the floor before the landing at (`lx`, ±`lz`). */
function flightLegs(L: Track<Foot>, R: Track<Foot>, t0: number, Tf: number, tContact: number, lx: number, lz: number, kick = 0.34): void {
  const t1 = t0 + Tf;
  L.push([t0 + 0.1, A(-0.1, -0.95, 0.12, 50)], [t0 + 0.25, A(-kick, -0.82, 0.12, 45)], [tContact, A(-0.05, -0.98, 0.12, 40)], [tContact + 0.13, A(0.18, -0.96, 0.13, 30)], [t1 - 0.1, A(0.13, -1.04, 0.15, 30)], [t1, F(lx + 0.02, lz + 0.03, { heel: 28, yaw: 5 })], [t1 + 0.08, F(lx + 0.02, lz + 0.03, { yaw: 5 })]);
  R.push([t0 + 0.1, A(-0.12, -0.95, -0.12, 50)], [t0 + 0.25, A(-kick - 0.06, -0.78, -0.12, 45)], [tContact, A(-0.1, -0.97, -0.12, 40)], [tContact + 0.13, A(0.15, -0.96, -0.13, 30)], [t1 - 0.1, A(0.1, -1.04, -0.15, 30)], [t1, F(lx, -lz, { heel: 28, yaw: -5 })], [t1 + 0.08, F(lx, -lz, { yaw: -5 })]);
}

function approachSpike(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, LOW_HAND); both(lh, rh, 0.4, [0.28, -0.38, 0.26]); both(lh, rh, 0.66, [0, -0.6, 0.27]); both(lh, rh, 0.8, [-0.5, -0.28, 0.3]); both(lh, rh, 0.94, [-0.1, -0.66, 0.26]); both(lh, rh, 1, [0.3, -0.56, 0.25]); both(lh, rh, 1.06, [0.55, -0.1, 0.24]); both(lh, rh, 1.12, [0.45, 0.35, 0.24]);
  rh.push([1.22, { m: [0.25, 0.62, -0.22], open: 0.5 }], [1.36, { m: [-0.3, 0.42, -0.32], elbow: [-0.22, 0.12, -0.42], open: 1 }], [1.45, { m: [-0.05, 0.6, -0.28], elbow: [0.1, 0.34, -0.28], open: 1 }],
    [1.52, { m: [0.2, 0.68, -0.18], palm: [0.75, -0.66, 0], fingers: [0.55, 0.83, 0], open: 1 }], [1.58, { m: [0.48, 0.42, -0.1], palm: [0.3, -0.95, 0], open: 1 }], [1.69, { m: [0.45, -0.2, 0], open: 0.5 }], [1.94, { m: [0.25, -0.42, -0.2] }], [2.5, { m: mirror(LOW_HAND)! }]);
  lh.push([1.22, { m: [0.3, 0.62, 0.2] }], [1.36, { m: [0.36, 0.58, 0.16] }], [1.45, { m: [0.4, 0.25, 0.2] }], [1.52, { m: [0.3, -0.1, 0.24] }], [1.65, { m: [0.25, -0.3, 0.25] }], [1.94, { m: [0.25, -0.42, 0.22] }], [2.5, { m: LOW_HAND }]);
  const L: Track<Foot> = [[0, F(0.1, 0.2, { yaw: 8 })], [0.1, F(0.1, 0.2, { yaw: 8 })], [0.25, A(0.25, -0.82, 0.12, 15)], [0.4, F(0.8, 0.14, { yaw: 0 })], [0.56, F(0.8, 0.14, { yaw: 0, heel: 25 })], [0.66, F(0.8, 0.14, { yaw: 0, heel: 60 })], [0.8, A(-0.25, -0.7, 0.1, 50)], [0.94, F(2.38, 0.36, { yaw: -45 })], [1, F(2.38, 0.36, { yaw: -45 })], [1.06, F(2.38, 0.36, { yaw: -45, heel: 20 })], [1.12, F(2.38, 0.36, { yaw: -45, heel: 55 })]];
  const R: Track<Foot> = [[0, F(0.16, -0.2, { yaw: -8 })], [0.3, F(0.16, -0.2, { yaw: -8 })], [0.42, F(0.16, -0.2, { yaw: -8, heel: 50 })], [0.6, A(0.3, -0.78, -0.12, 10)], [0.8, F(2.05, -0.12, { yaw: -30 })], [1, F(2.05, -0.12, { yaw: -30 })], [1.06, F(2.05, -0.12, { yaw: -30, heel: 15 })], [1.12, F(2.05, -0.12, { yaw: -30, heel: 55 })]];
  flightLegs(L, R, 1.12, 0.82, 1.52, 2.93, 0.17);
  L.push([2.5, F(2.95, 0.2, { yaw: 5 })]); R.push([2.5, F(2.93, -0.17, { yaw: -5 })]);
  return {
    id: "approach-spike", durationS: 2.5, loop: false, met: 8,
    title: tx("Approach and spike", "Anlauf und Angriffsschlag"),
    description: tx("Three-step approach of a right-hander (left, right, left) and spike: a short directional step, a long penultimate step with a low hop while both arms swing back, the step-close plant with the feet turned 30 to 45 degrees to the right, a two-foot take-off 1.02 s after the first step, bow-and-arrow draw in the air, ball contact with the open hand at full reach 0.40 s after take-off at the apex of a 0.82 m rise (ball centre 3.1 m above the floor, fingertips about 3.2 m), wrist snap and follow-through beside the body, landing on both feet after 0.82 s of flight.", "Dreischritt-Anlauf einer rechtshändigen Person (links, rechts, links) und Angriffsschlag: ein kurzer Orientierungsschritt, ein langer vorletzter Schritt mit flachem Sprung, während beide Arme nach hinten schwingen, der Stemmschritt mit 30 bis 45 Grad nach rechts gedrehten Füssen, beidbeiniger Absprung 1,02 s nach dem ersten Schritt, Bogenspannung in der Luft, Ballkontakt mit offener Hand in voller Streckung 0,40 s nach dem Absprung am höchsten Punkt eines Sprungs von 0,82 m (Ballmitte 3,1 m über dem Boden, Fingerspitzen etwa 3,2 m), Handgelenkeinsatz und Ausschwung neben dem Körper, Landung auf beiden Füssen nach 0,82 s Flug."),
    travel: tx("2.26 m forward to the take-off, 2.76 m to the landing; ball contact 2.6 m ahead of the start", "2,26 m vorwärts bis zum Absprung, 2,76 m bis zur Landung; Ballkontakt 2,6 m vor dem Start"),
    hip: [[0, [0, 0.9, 0]], [0.1, [0.03, 0.89, 0]], [0.4, [0.62, 0.9, 0]], [0.66, [1.2, 0.92, 0]], [0.8, [1.62, 0.9, 0]], [0.94, [2.02, 0.8, 0.02]], [1, [2.12, 0.76, 0.03]], [1.12, [2.26, 1.08, 0.03]], [1.94, [2.76, 1.06, 0.03]], [2.12, [2.8, 0.8, 0.03]], [2.5, [2.8, 0.9, 0.03]]],
    pitch: [[0, -12], [0.4, -18], [0.8, -5], [1, -22], [1.12, -2], [1.32, 8], [1.52, -2], [1.65, -15], [1.94, -10], [2.12, -25], [2.5, -12]],
    yaw: [[0, 0], [0.66, 0], [0.8, -25], [0.94, -40], [1.12, -35], [1.32, -40], [1.52, 0], [1.65, 10], [1.94, 0], [2.5, 0]],
    trunk: [[0, T(-6, -4, 8, 8)], [0.8, T(-2, 0, 5, 10)], [1, T(-14, -8, 14, 16)], [1.12, T(4, 6, 0, 10)], [1.32, T(10, 12, 0, 12, { ct: -25, nt: 15 })], [1.52, T(-2, -3, 4, 6, { ct: 18, cs: 10 })], [1.65, T(-16, -14, 10, 10, { ct: 30 })], [1.94, T(-8, -6, 8, 8)], [2.12, T(-14, -8, 12, 12)], [2.5, T(-6, -4, 8, 8)]],
    L, R, lh, rh, flights: [[0.66, 0.8], [1.12, 1.94]], extra: [1.52],
    ball: [{ anchors: ["contact-hitting-hand"], fromS: 1.52, toS: 1.532, title: tx("Spike contact with the open right hand", "Schlagkontakt mit der offenen rechten Hand") }],
    marks: [{ t: 0.8, title: tx("Both arms at the top of the backswing", "Beide Arme am Ende des Rückschwungs") }, { t: 1.36, title: tx("Bow and arrow: hitting elbow high and back", "Bogenspannung: Schlagellbogen hoch und hinten") }, { t: 1.53, title: tx("Apex of the jump", "Höchster Punkt des Sprungs") }],
    phases: [phase("first-step", 0, 0.66, "Directional step with the left foot", "Orientierungsschritt mit dem linken Fuss"), phase("hop", 0.66, 0.8, "Low hop of the long second step", "Flacher Sprung des langen zweiten Schritts", true), phase("plant", 0.8, 1.12, "Step-close plant and take-off", "Stemmschritt und Absprung"), phase("flight", 1.12, 1.94, "Flight with draw, hit and follow-through", "Flug mit Bogenspannung, Schlag und Ausschwung", true), phase("landing", 1.94, 2.5, "Two-foot landing and recovery", "Beidbeinige Landung und Aufrichten")],
  };
}

function tip(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, LOW_HAND); both(lh, rh, 0.3, [-0.48, -0.3, 0.3]); both(lh, rh, 0.44, [-0.1, -0.66, 0.26]); both(lh, rh, 0.52, [0.3, -0.56, 0.25]); both(lh, rh, 0.59, [0.55, -0.1, 0.24]); both(lh, rh, 0.66, [0.45, 0.35, 0.24]); both(lh, rh, 0.76, [0.26, 0.62, 0.21]);
  rh.push([0.88, { m: [-0.26, 0.44, -0.32], elbow: [-0.2, 0.14, -0.42], open: 1 }], [0.97, { m: [0, 0.6, -0.26], elbow: [0.1, 0.32, -0.28], open: 1 }], [1.02, { m: [0.18, 0.62, -0.19], palm: [0.75, 0.65, 0], fingers: [-0.3, 0.95, 0], open: 1 }], [1.08, { m: [0.26, 0.67, -0.19], palm: [0.85, 0.5, 0], fingers: [-0.2, 0.98, 0], open: 1 }], [1.2, { m: [0.34, 0.5, -0.2], open: 0.6 }], [1.4, { m: [0.26, -0.2, -0.24] }], [2, { m: mirror(LOW_HAND)! }]);
  lh.push([0.88, { m: [0.36, 0.58, 0.16] }], [0.97, { m: [0.38, 0.3, 0.2] }], [1.02, { m: [0.3, 0, 0.24] }], [1.2, { m: [0.25, -0.3, 0.25] }], [1.4, { m: [0.25, -0.42, 0.22] }], [2, { m: LOW_HAND }]);
  const R: Track<Foot> = [[0, F(0.14, -0.18, { yaw: -8 })], [0.05, F(0.14, -0.18, { yaw: -8 })], [0.18, A(0.3, -0.8, -0.12, 5)], [0.3, F(0.62, -0.12, { yaw: -30 })], [0.52, F(0.62, -0.12, { yaw: -30 })], [0.59, F(0.62, -0.12, { yaw: -30, heel: 15 })], [0.66, F(0.62, -0.12, { yaw: -30, heel: 55 })]];
  const L: Track<Foot> = [[0, F(0.12, 0.18, { yaw: 8 })], [0.26, F(0.12, 0.18, { yaw: 8 })], [0.32, F(0.12, 0.18, { yaw: 8, heel: 30 })], [0.38, A(0.05, -0.74, 0.14, 30)], [0.44, F(0.92, 0.34, { yaw: -45 })], [0.52, F(0.92, 0.34, { yaw: -45 })], [0.59, F(0.92, 0.34, { yaw: -45, heel: 20 })], [0.66, F(0.92, 0.34, { yaw: -45, heel: 55 })]];
  flightLegs(L, R, 0.66, 0.74, 1.02, 1.17, 0.17, 0.26);
  L.push([2, F(1.19, 0.2, { yaw: 5 })]); R.push([2, F(1.17, -0.17, { yaw: -5 })]);
  return {
    id: "tip", durationS: 2, loop: false, met: 8,
    title: tx("Tip", "Finte (Lob)"),
    description: tx("Off-speed attack from a two-step plant: the same arm draw as for a spike, then the hitting arm slows down, the elbow stays slightly bent and the pads of the firm, spread fingers push the ball up and forward over the block for 0.06 s; no wrist snap, landing on both feet.", "Angriff mit wenig Tempo aus einem Zweischritt-Stemmschritt: dieselbe Ausholbewegung wie beim Schlag, dann bremst der Schlagarm, der Ellbogen bleibt leicht gebeugt und die Kuppen der festen, gespreizten Finger schieben den Ball während 0,06 s nach oben vorn über den Block; kein Handgelenkeinsatz, Landung auf beiden Füssen."),
    travel: tx("0.70 m forward to the take-off, 1.00 m to the landing", "0,70 m vorwärts bis zum Absprung, 1,00 m bis zur Landung"),
    hip: [[0, [0, 0.9, 0]], [0.3, [0.3, 0.88, 0]], [0.44, [0.52, 0.8, 0.02]], [0.52, [0.6, 0.76, 0.02]], [0.66, [0.7, 1.08, 0.02]], [1.4, [1, 1.06, 0.02]], [1.58, [1.03, 0.8, 0.02]], [2, [1.03, 0.9, 0.02]]],
    pitch: [[0, -12], [0.3, -6], [0.52, -22], [0.66, -2], [0.86, 6], [1.02, -4], [1.2, -10], [1.4, -10], [1.58, -24], [2, -12]],
    yaw: [[0, 0], [0.3, -20], [0.44, -35], [0.66, -30], [0.86, -35], [1.02, -8], [1.4, 0], [2, 0]],
    trunk: [[0, T(-6, -4, 8, 8)], [0.3, T(-2, 0, 5, 10)], [0.52, T(-14, -8, 14, 16)], [0.66, T(4, 6, 0, 10)], [0.86, T(8, 10, 0, 12, { ct: -20, nt: 12 })], [1.02, T(-2, -3, 4, 8, { ct: 8 })], [1.4, T(-8, -6, 8, 8)], [1.58, T(-14, -8, 12, 12)], [2, T(-6, -4, 8, 8)]],
    L, R, lh, rh, flights: [[0.66, 1.4]], extra: [1.02, 1.08],
    ball: [{ anchors: ["contact-hitting-hand"], fromS: 1.02, toS: 1.08, title: tx("Tip with the finger pads of the right hand", "Finte mit den Fingerkuppen der rechten Hand") }],
    phases: [phase("plant", 0, 0.66, "Two-step plant and take-off", "Zweischritt-Stemmschritt und Absprung"), phase("flight", 0.66, 1.4, "Flight with draw and tip", "Flug mit Ausholen und Finte", true), phase("landing", 1.4, 2, "Two-foot landing and recovery", "Beidbeinige Landung und Aufrichten")],
  };
}
//#endregion

//#region 🧱️Block
function blockJump(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  const up = { palm: [0.9, 0.3, 0] as V3, fingers: [0.2, 0.98, 0] as V3, open: 1 };
  both(lh, rh, 0, [0.25, 0.1, 0.2], up); both(lh, rh, 0.3, [0.24, 0.02, 0.2], up); both(lh, rh, 0.5, [0.22, 0.45, 0.17], up); both(lh, rh, 0.72, [0.2, 0.68, 0.13], up);
  both(lh, rh, 0.85, [0.36, 0.6, 0.095], { palm: [0.8, -0.6, 0], fingers: [0.6, 0.8, 0], open: 1 }); both(lh, rh, 1, [0.26, 0.62, 0.13], up); both(lh, rh, 1.2, [0.25, 0.2, 0.2], up); both(lh, rh, 1.4, [0.25, 0.05, 0.2], up); both(lh, rh, 1.8, [0.25, 0.1, 0.2], up);
  const legs = (side: 1 | -1): Track<Foot> => [[0, F(0.14, 0.22 * side, { yaw: 8 * side })], [0.4, F(0.14, 0.22 * side, { yaw: 8 * side })], [0.5, F(0.14, 0.22 * side, { yaw: 8 * side, heel: 55 })], [0.62, A(0.02, -1, 0.14 * side, 50)], [0.85, A(0.08, -1.02, 0.14 * side, 45)], [1.1, A(0.06, -1.04, 0.16 * side, 30)], [1.2, F(0.16, 0.22 * side, { yaw: 8 * side, heel: 30 })], [1.28, F(0.16, 0.22 * side, { yaw: 8 * side })], [1.8, F(0.16, 0.22 * side, { yaw: 8 * side })]];
  return {
    id: "block-jump", durationS: 1.8, loop: false, met: 8,
    title: tx("Block jump", "Blocksprung"),
    description: tx("Block from the ready position at the net with the hands held in front of the shoulders: counter-movement without dropping the hands, vertical two-foot take-off, arms straight up with spread fingers, shoulders shrugged and both hands pressed 0.3 m forward over the net at the apex of a 0.6 m rise, landing on both feet where the jump started.", "Block aus der Bereitschaftsstellung am Netz mit den Händen vor den Schultern: Ausholbewegung ohne Absenken der Hände, senkrechter beidbeiniger Absprung, Arme gestreckt nach oben mit gespreizten Fingern, Schultern hochgezogen und beide Hände am höchsten Punkt eines Sprungs von 0,6 m 0,3 m nach vorn über das Netz gedrückt, Landung auf beiden Füssen am Absprungort."),
    travel: tx("none", "keiner"),
    hip: [[0, [0, 0.93, 0]], [0.3, [0, 0.76, 0]], [0.5, [0, 1.08, 0]], [1.2, [0.02, 1.06, 0]], [1.4, [0.02, 0.8, 0]], [1.8, [0.02, 0.93, 0]]],
    pitch: [[0, -8], [0.3, -20], [0.5, -2], [0.85, -6], [1.2, -8], [1.4, -20], [1.8, -8]],
    trunk: [[0, T(-4, -2, 6, 8)], [0.3, T(-12, -6, 12, 14)], [0.5, T(0, 2, 2, 8)], [0.85, T(-6, -8, 6, 4)], [1.2, T(-4, -2, 6, 8)], [1.4, T(-12, -6, 12, 14)], [1.8, T(-4, -2, 6, 8)]],
    L: legs(1), R: legs(-1), lh, rh, flights: [[0.5, 1.2]], extra: [0.85],
    ball: [{ anchors: ["contact-hands"], fromS: 0.85, toS: 0.865, title: tx("Block contact on both palms above the net", "Blockkontakt auf beiden Handflächen über dem Netz") }],
    phases: [phase("counter-movement", 0, 0.5, "Counter-movement and take-off", "Ausholbewegung und Absprung"), phase("flight", 0.5, 1.2, "Flight with penetration over the net", "Flug mit Übergreifen über das Netz", true), phase("landing", 1.2, 1.8, "Landing and return to the ready position", "Landung und Rückkehr in die Bereitschaftsstellung")],
  };
}
//#endregion

//#region 🎯️Serves
const SERVE_L = (o: Partial<Foot> = {}): Foot => F(0.42, 0.1, { yaw: -10, ...o });
const SERVE_R = (o: Partial<Foot> = {}): Foot => F(0.02, -0.16, { yaw: -45, ...o });
const PALM_UP = { palm: [0, 1, 0] as V3, fingers: [1, 0, 0] as V3, open: 0.8 };

function floatServe(): ClipDesign {
  const firm = { palm: [1, -0.05, 0] as V3, fingers: [0.1, 1, 0] as V3, open: 0.9 };
  return {
    id: "float-serve", durationS: 2.2, loop: false, met: 4.5,
    title: tx("Standing float serve", "Flatteraufschlag aus dem Stand"),
    description: tx("Standing float serve of a right-hander: left foot ahead, the ball on the left palm in front of the hitting shoulder, hitting elbow drawn back high; a low lift of the ball (release at 2.0 m, 0.4 m of rise), weight shift onto the front foot and a short, straight swing; the heel of the open hand meets the centre of the ball with a firm wrist 0.42 s after the release, and the hand stops 0.1 m behind the contact point: no follow-through, so the ball leaves without spin.", "Flatteraufschlag aus dem Stand einer rechtshändigen Person: linker Fuss vorn, der Ball auf der linken Handfläche vor der Schlagschulter, Schlagellbogen hoch zurückgezogen; ein niedriges Anheben des Balls (Abgabe auf 2,0 m, 0,4 m Steighöhe), Gewichtsverlagerung auf den vorderen Fuss und ein kurzer, gerader Schlag; der Ballen der offenen Hand trifft die Ballmitte mit festem Handgelenk 0,42 s nach der Abgabe, und die Hand stoppt 0,1 m hinter dem Treffpunkt: kein Ausschwung, der Ball fliegt ohne Rotation."),
    travel: tx("0.2 m of weight shift onto the front foot, feet stay", "0,2 m Gewichtsverlagerung auf den vorderen Fuss, die Füsse bleiben"),
    hip: [[0, [0.1, 0.98, 0]], [0.92, [0.1, 0.97, 0]], [1.12, [0.06, 0.96, 0]], [1.34, [0.26, 0.99, 0.02]], [1.5, [0.3, 0.99, 0.02]], [2.2, [0.28, 0.98, 0.02]]],
    pitch: [[0, -4], [1.12, -2], [1.34, -8], [2.2, -5]], yaw: [[0, -30], [1.12, -40], [1.34, -5], [1.5, 0], [2.2, 0]],
    trunk: [[0, T(-3, -2, 4, 6)], [0.92, T(0, 2, 0, 12)], [1.12, T(3, 4, 0, 14, { ct: -15, nt: 10 })], [1.34, T(-5, -5, 4, 6, { ct: 10 })], [2.2, T(-3, -2, 4, 6)]],
    L: [[0, SERVE_L()], [2.2, SERVE_L()]], R: [[0, SERVE_R()], [1.12, SERVE_R()], [1.34, SERVE_R({ heel: 35 })], [1.5, SERVE_R({ heel: 45 })], [2.2, SERVE_R({ heel: 30 })]],
    lh: [[0, { m: [0.4, -0.12, 0.1], ...PALM_UP }], [0.55, { m: [0.4, -0.12, 0.1], ...PALM_UP }], [0.92, { m: [0.44, 0.3, 0.1], ...PALM_UP }], [1.05, { m: [0.44, 0.38, 0.12], ...PALM_UP }], [1.22, { m: [0.38, 0.1, 0.2] }], [1.34, { m: [0.25, -0.25, 0.24] }], [2.2, { m: LOW_HAND }]],
    rh: [[0, { m: [0.3, -0.03, -0.02], palm: [0, -1, 0] }], [0.55, { m: [0.3, -0.03, -0.02], palm: [0, -1, 0] }], [0.92, { m: [-0.16, 0.26, -0.34], elbow: [-0.2, 0.04, -0.46], open: 0.9 }], [1.16, { m: [-0.2, 0.34, -0.34], elbow: [-0.22, 0.08, -0.44], open: 0.9 }], [1.27, { m: [0.02, 0.56, -0.26], elbow: [0.1, 0.28, -0.28], open: 0.9 }],
      [1.34, { m: [0.22, 0.66, -0.2], ...firm }], [1.42, { m: [0.32, 0.61, -0.2], ...firm }], [1.65, { m: [0.32, 0.6, -0.2], ...firm }], [2.2, { m: mirror(LOW_HAND)! }]],
    extra: [0.92, 1.34],
    ball: [{ anchors: ["contact-off-hand"], fromS: 0, toS: 0.92, title: tx("Ball carried and lifted on the left palm", "Ball auf der linken Handfläche getragen und angehoben") }, { anchors: ["contact-hitting-hand"], fromS: 1.34, toS: 1.35, title: tx("Float contact with the heel of the right hand", "Flatterkontakt mit dem Ballen der rechten Hand") }],
    phases: [phase("preparation", 0, 0.55, "Stance with the ball in front of the hitting shoulder", "Stand mit dem Ball vor der Schlagschulter"), phase("toss", 0.55, 0.92, "Low lift of the ball", "Niedriges Anheben des Balls"), phase("swing", 0.92, 1.34, "Draw and straight swing", "Ausholen und gerader Schlag"), phase("freeze", 1.34, 1.65, "Hand stops behind the contact point", "Hand stoppt hinter dem Treffpunkt"), phase("recovery", 1.65, 2.2, "Arms down, step into the court", "Arme senken, Schritt ins Feld")],
  };
}

function topspinServe(): ClipDesign {
  return {
    id: "topspin-serve", durationS: 2.5, loop: false, met: 5,
    title: tx("Standing topspin serve", "Topspin-Aufschlag aus dem Stand"),
    description: tx("Standing topspin serve of a right-hander: a high toss from the left hand (release at 2.05 m, apex about 3.45 m), the trunk arches and turns away while the hitting elbow is drawn back, then hip, trunk, shoulder, elbow and wrist follow one another; contact 0.99 s after the release at full reach in front of the hitting shoulder, the open hand wraps over the top of the ball with a wrist snap, the arm swings through down in front of the body and the back foot steps into the court.", "Topspin-Aufschlag aus dem Stand einer rechtshändigen Person: ein hoher Anwurf aus der linken Hand (Abgabe auf 2,05 m, Scheitel etwa 3,45 m), der Rumpf geht in die Bogenspannung und dreht ab, während der Schlagellbogen zurückgezogen wird, dann folgen Hüfte, Rumpf, Schulter, Ellbogen und Handgelenk aufeinander; Kontakt 0,99 s nach der Abgabe in voller Streckung vor der Schlagschulter, die offene Hand greift mit Handgelenkeinsatz über den Ball, der Arm schwingt vor dem Körper nach unten durch und der hintere Fuss tritt ins Feld."),
    travel: tx("0.54 m forward, the right foot steps 0.8 m ahead after the contact", "0,54 m vorwärts, der rechte Fuss tritt nach dem Kontakt 0,8 m nach vorn"),
    hip: [[0, [0.08, 0.98, 0]], [0.8, [0.06, 0.99, 0]], [1.3, [0, 0.93, -0.02]], [1.62, [0.12, 0.98, 0]], [1.79, [0.3, 1.05, 0.02]], [2, [0.52, 0.98, 0.03]], [2.5, [0.62, 0.98, 0.03]]],
    pitch: [[0, -4], [1.3, 6], [1.62, 0], [1.79, -8], [2, -22], [2.5, -6]], yaw: [[0, -40], [1.3, -50], [1.79, -5], [2, 20], [2.5, 5]],
    trunk: [[0, T(-3, -2, 4, 6)], [0.95, T(2, 4, 8, 18)], [1.3, T(10, 12, 10, 20, { ct: -20, nt: 15 })], [1.79, T(-4, -6, 6, 8, { ct: 15 })], [2, T(-18, -14, 12, 12, { ct: 30 })], [2.5, T(-4, -3, 5, 6)]],
    L: [[0, SERVE_L()], [1.62, SERVE_L()], [1.79, SERVE_L({ heel: 30 })], [2, SERVE_L({ heel: 10 })], [2.2, SERVE_L()], [2.5, SERVE_L()]],
    R: [[0, SERVE_R()], [1.3, SERVE_R()], [1.62, SERVE_R({ heel: 40 })], [1.76, SERVE_R({ heel: 60 })], [1.9, A(0.05, -0.9, -0.14, 30)], [2.08, F(0.8, -0.18, { yaw: -5 })], [2.5, F(0.8, -0.18, { yaw: -5 })]],
    lh: [[0, { m: [0.4, -0.12, 0.1], ...PALM_UP }], [0.4, { m: [0.4, -0.12, 0.1], ...PALM_UP }], [0.8, { m: [0.42, 0.4, 0.1], ...PALM_UP }], [1, { m: [0.36, 0.62, 0.14] }], [1.3, { m: [0.3, 0.64, 0.16] }], [1.62, { m: [0.36, 0.3, 0.2] }], [1.79, { m: [0.28, -0.12, 0.24] }], [2, { m: [0.2, -0.35, 0.28] }], [2.5, { m: LOW_HAND }]],
    rh: [[0, { m: [0.3, -0.03, -0.02], palm: [0, -1, 0] }], [0.4, { m: [0.3, -0.03, -0.02], palm: [0, -1, 0] }], [0.8, { m: [0.1, -0.2, -0.32] }], [1.1, { m: [-0.25, 0.1, -0.38], elbow: [-0.22, -0.02, -0.46], open: 1 }], [1.3, { m: [-0.3, 0.4, -0.32], elbow: [-0.22, 0.12, -0.42], open: 1 }], [1.55, { m: [-0.26, 0.3, -0.28], elbow: [-0.1, 0.3, -0.34], open: 1 }], [1.7, { m: [-0.02, 0.62, -0.26], elbow: [0.08, 0.34, -0.28], open: 1 }],
      [1.79, { m: [0.16, 0.69, -0.18], palm: [0.8, -0.6, 0], fingers: [0.6, 0.8, 0], open: 1 }], [1.84, { m: [0.4, 0.52, -0.14], palm: [0.2, -1, 0], open: 1 }], [2, { m: [0.42, -0.28, -0.06], open: 0.4 }], [2.2, { m: [0.3, -0.42, -0.16] }], [2.5, { m: mirror(LOW_HAND)! }]],
    extra: [0.8, 1.79],
    ball: [{ anchors: ["contact-off-hand"], fromS: 0, toS: 0.8, title: tx("Ball carried and tossed from the left palm", "Ball auf der linken Handfläche getragen und angeworfen") }, { anchors: ["contact-hitting-hand"], fromS: 1.79, toS: 1.802, title: tx("Topspin contact with the open right hand", "Topspin-Kontakt mit der offenen rechten Hand") }],
    phases: [phase("preparation", 0, 0.4, "Stance with the ball on the left palm", "Stand mit dem Ball auf der linken Handfläche"), phase("toss", 0.4, 0.8, "High toss", "Hoher Anwurf"), phase("draw", 0.8, 1.55, "Arch, turn and elbow draw", "Bogenspannung, Abdrehen und Ellbogenrückführung"), phase("swing", 1.55, 1.79, "Forward swing to the contact", "Vorschwung zum Treffpunkt"), phase("follow-through", 1.79, 2.5, "Wrist snap, follow-through and step into the court", "Handgelenkeinsatz, Ausschwung und Schritt ins Feld")],
  };
}

function jumpServe(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  rh.push([0, { m: [0.34, -0.4, -0.08], ...PALM_UP }], [0.3, { m: [0.3, -0.46, -0.1], ...PALM_UP }], [0.6, { m: [0.48, 0, -0.16], ...PALM_UP }], [0.75, { m: [0.5, 0.34, -0.16], palm: [0.2, 1, 0], fingers: [1, 0.2, 0], open: 0.8 }], [0.9, { m: [0.44, 0.5, -0.18] }], [1.06, { m: [0.2, -0.2, -0.26] }]);
  lh.push([0, { m: [0.34, -0.19, -0.02], palm: [0, -1, 0] }], [0.3, { m: [0.3, -0.3, 0.08] }], [0.75, { m: [0.2, -0.45, 0.26] }], [1.06, { m: [0, -0.6, 0.27] }]);
  both(lh, rh, 1.22, [-0.5, -0.28, 0.3]); both(lh, rh, 1.36, [-0.1, -0.66, 0.26]); both(lh, rh, 1.42, [0.3, -0.56, 0.25]); both(lh, rh, 1.48, [0.55, -0.1, 0.24]); both(lh, rh, 1.53, [0.45, 0.35, 0.24]);
  rh.push([1.66, { m: [0.25, 0.62, -0.22], open: 0.5 }], [1.82, { m: [-0.3, 0.42, -0.32], elbow: [-0.22, 0.12, -0.42], open: 1 }], [1.94, { m: [-0.05, 0.6, -0.28], elbow: [0.1, 0.34, -0.28], open: 1 }], [2.01, { m: [0.2, 0.68, -0.18], palm: [0.75, -0.66, 0], fingers: [0.55, 0.83, 0], open: 1 }], [2.07, { m: [0.48, 0.42, -0.1], palm: [0.3, -0.95, 0], open: 1 }], [2.18, { m: [0.45, -0.2, 0], open: 0.5 }], [2.35, { m: [0.25, -0.42, -0.2] }], [3.2, { m: mirror(LOW_HAND)! }]);
  lh.push([1.66, { m: [0.3, 0.62, 0.2] }], [1.82, { m: [0.36, 0.58, 0.16] }], [1.94, { m: [0.4, 0.25, 0.2] }], [2.01, { m: [0.3, -0.1, 0.24] }], [2.15, { m: [0.25, -0.3, 0.25] }], [2.35, { m: [0.25, -0.42, 0.22] }], [3.2, { m: LOW_HAND }]);
  const L: Track<Foot> = [[0, F(0.12, 0.14, { yaw: 6 })], [0.3, F(0.12, 0.14, { yaw: 6 })], [0.5, A(0.28, -0.86, 0.12, 10)], [0.72, F(0.85, 0.12, { yaw: 0 })], [0.92, F(0.85, 0.12, { yaw: 0, heel: 25 })], [1.06, F(0.85, 0.12, { yaw: 0, heel: 60 })], [1.22, A(-0.25, -0.7, 0.1, 50)], [1.36, F(2.6, 0.36, { yaw: -45 })], [1.42, F(2.6, 0.36, { yaw: -45 })], [1.48, F(2.6, 0.36, { yaw: -45, heel: 20 })], [1.53, F(2.6, 0.36, { yaw: -45, heel: 55 })]];
  const R: Track<Foot> = [[0, F(0.14, -0.14, { yaw: -6 })], [0.55, F(0.14, -0.14, { yaw: -6 })], [0.74, F(0.14, -0.14, { yaw: -6, heel: 45 })], [0.98, A(0.32, -0.78, -0.12, 10)], [1.22, F(2.25, -0.12, { yaw: -30 })], [1.42, F(2.25, -0.12, { yaw: -30 })], [1.48, F(2.25, -0.12, { yaw: -30, heel: 15 })], [1.53, F(2.25, -0.12, { yaw: -30, heel: 55 })]];
  flightLegs(L, R, 1.53, 0.82, 2.01, 3.78, 0.17, 0.36);
  L.push([3.2, F(3.8, 0.2, { yaw: 5 })]); R.push([3.2, F(3.78, -0.17, { yaw: -5 })]);
  return {
    id: "jump-serve", durationS: 3.2, loop: false, met: 8,
    title: tx("Jump serve with topspin", "Sprungaufschlag mit Topspin"),
    description: tx("Topspin jump serve of a right-hander: the hitting hand tosses the ball high and forward during the first left step (release at 2.0 m, apex about 4.6 m), then the spike approach right-left with the arms swung back, a two-foot take-off behind the end line, bow-and-arrow draw and contact at full reach 1.26 s after the release and 0.07 s after the apex of a 0.82 m rise; the jump carries 1.1 m into the court, the arm follows through and both feet land together.", "Sprungaufschlag mit Topspin einer rechtshändigen Person: die Schlaghand wirft den Ball während des ersten linken Schritts hoch und nach vorn (Abgabe auf 2,0 m, Scheitel etwa 4,6 m), dann der Angriffsanlauf rechts-links mit zurückgeschwungenen Armen, beidbeiniger Absprung hinter der Grundlinie, Bogenspannung und Kontakt in voller Streckung 1,26 s nach der Abgabe und 0,07 s nach dem höchsten Punkt eines Sprungs von 0,82 m; der Sprung trägt 1,1 m ins Feld, der Arm schwingt durch und beide Füsse landen gemeinsam."),
    travel: tx("2.50 m forward to the take-off, 3.60 m to the landing; ball contact 3.3 m ahead of the start", "2,50 m vorwärts bis zum Absprung, 3,60 m bis zur Landung; Ballkontakt 3,3 m vor dem Start"),
    hip: [[0, [0, 0.96, 0]], [0.3, [0.02, 0.95, 0]], [0.72, [0.62, 0.93, 0]], [1.06, [1.35, 0.94, 0]], [1.22, [1.84, 0.91, 0]], [1.36, [2.22, 0.8, 0.02]], [1.42, [2.32, 0.76, 0.03]], [1.53, [2.5, 1.08, 0.03]], [2.35, [3.6, 1.06, 0.03]], [2.55, [3.72, 0.8, 0.03]], [3.2, [3.78, 0.93, 0.03]]],
    pitch: [[0, -6], [0.72, -12], [1.22, -4], [1.42, -22], [1.53, -2], [1.78, 8], [2.01, -2], [2.15, -16], [2.35, -10], [2.55, -26], [3.2, -8]],
    yaw: [[0, 0], [1.06, 0], [1.22, -25], [1.36, -40], [1.53, -35], [1.78, -42], [2.01, 0], [2.15, 12], [2.35, 0], [3.2, 0]],
    trunk: [[0, T(-4, -3, 5, 6)], [0.75, T(0, 2, 4, 16)], [1.22, T(-2, 0, 5, 18)], [1.42, T(-14, -8, 14, 22)], [1.53, T(4, 6, 2, 14)], [1.78, T(10, 12, 4, 16, { ct: -25, nt: 15 })], [2.01, T(-2, -3, 4, 6, { ct: 18, cs: 10 })], [2.15, T(-16, -14, 10, 10, { ct: 30 })], [2.35, T(-8, -6, 8, 8)], [2.55, T(-14, -8, 12, 12)], [3.2, T(-4, -3, 5, 6)]],
    L, R, lh, rh, flights: [[1.06, 1.22], [1.53, 2.35]], extra: [0.75, 2.01],
    ball: [{ anchors: ["contact-hitting-hand"], fromS: 0, toS: 0.75, title: tx("Ball carried and tossed from the right palm", "Ball auf der rechten Handfläche getragen und angeworfen") }, { anchors: ["contact-hitting-hand"], fromS: 2.01, toS: 2.022, title: tx("Topspin contact with the open right hand", "Topspin-Kontakt mit der offenen rechten Hand") }],
    marks: [{ t: 1.94, title: tx("Apex of the jump", "Höchster Punkt des Sprungs") }],
    phases: [phase("toss-step", 0, 1.06, "Toss during the first left step", "Anwurf während des ersten linken Schritts"), phase("hop", 1.06, 1.22, "Low hop of the long second step", "Flacher Sprung des langen zweiten Schritts", true), phase("plant", 1.22, 1.53, "Step-close plant and take-off", "Stemmschritt und Absprung"), phase("flight", 1.53, 2.35, "Flight with draw, hit and follow-through", "Flug mit Bogenspannung, Schlag und Ausschwung", true), phase("landing", 2.35, 3.2, "Landing in the court and recovery", "Landung im Feld und Aufrichten")],
  };
}

function jumpFloatServe(): ClipDesign {
  const firm = { palm: [1, -0.05, 0] as V3, fingers: [0.1, 1, 0] as V3, open: 0.9 };
  const L: Track<Foot> = [[0, F(0.12, 0.14, { yaw: 6 })], [0.25, F(0.12, 0.14, { yaw: 6 })], [0.44, A(0.26, -0.86, 0.12, 10)], [0.62, F(0.7, 0.12, { yaw: 0 })], [0.8, F(0.7, 0.12, { yaw: 0, heel: 20 })], [0.97, F(0.7, 0.12, { yaw: 0, heel: 50 })], [1.05, A(-0.03, -0.78, 0.14, 35)], [1.12, F(1.9, 0.32, { yaw: -35 })], [1.17, F(1.9, 0.32, { yaw: -35 })], [1.22, F(1.9, 0.32, { yaw: -35, heel: 20 })], [1.27, F(1.9, 0.32, { yaw: -35, heel: 50 })],
    [1.36, A(-0.05, -0.98, 0.12, 45)], [1.52, A(-0.12, -0.94, 0.12, 40)], [1.7, A(0.1, -1.02, 0.14, 30)], [1.79, F(2.39, 0.19, { heel: 28, yaw: 5 })], [1.86, F(2.39, 0.19, { yaw: 5 })], [2.6, F(2.39, 0.19, { yaw: 5 })]];
  const R: Track<Foot> = [[0, F(0.14, -0.14, { yaw: -6 })], [0.6, F(0.14, -0.14, { yaw: -6 })], [0.66, F(0.14, -0.14, { yaw: -6, heel: 40 })], [0.82, A(0.28, -0.8, -0.12, 10)], [0.95, F(1.62, -0.12, { yaw: -20 })], [1.17, F(1.62, -0.12, { yaw: -20 })], [1.22, F(1.62, -0.12, { yaw: -20, heel: 15 })], [1.27, F(1.62, -0.12, { yaw: -20, heel: 50 })],
    [1.36, A(-0.08, -0.98, -0.12, 45)], [1.52, A(-0.2, -0.9, -0.12, 40)], [1.7, A(0.08, -1.02, -0.14, 30)], [1.79, F(2.37, -0.14, { heel: 28, yaw: -5 })], [1.86, F(2.37, -0.14, { yaw: -5 })], [2.6, F(2.37, -0.14, { yaw: -5 })]];
  return {
    id: "jump-float-serve", durationS: 2.6, loop: false, met: 6.5,
    title: tx("Jump float serve", "Sprung-Flatteraufschlag"),
    description: tx("Jump float serve of a right-hander: a slow three-step approach left, right, left with the ball carried in front, a low lift from the left hand during the second step (release at 1.85 m, 1.1 m of rise), a short two-foot take-off, the hitting elbow already high; the heel of the open hand meets the centre of the ball with a firm wrist at the apex of a 0.33 m rise, 0.67 s after the release, and the arm stops: no follow-through and no spin. Landing 0.5 m inside the take-off point.", "Sprung-Flatteraufschlag einer rechtshändigen Person: ein ruhiger Dreischritt-Anlauf links, rechts, links mit dem Ball vor dem Körper, ein niedriges Anheben aus der linken Hand während des zweiten Schritts (Abgabe auf 1,85 m, 1,1 m Steighöhe), ein kurzer beidbeiniger Absprung, der Schlagellbogen ist bereits oben; der Ballen der offenen Hand trifft die Ballmitte mit festem Handgelenk am höchsten Punkt eines Sprungs von 0,33 m, 0,67 s nach der Abgabe, und der Arm stoppt: kein Ausschwung und keine Rotation. Landung 0,5 m hinter dem Absprungpunkt im Feld."),
    travel: tx("1.70 m forward to the take-off, 2.20 m to the landing; ball contact 2.3 m ahead of the start", "1,70 m vorwärts bis zum Absprung, 2,20 m bis zur Landung; Ballkontakt 2,3 m vor dem Start"),
    hip: [[0, [0, 0.96, 0]], [0.25, [0.02, 0.95, 0]], [0.62, [0.5, 0.93, 0]], [0.95, [1.12, 0.9, 0]], [1.12, [1.48, 0.84, 0.02]], [1.17, [1.56, 0.82, 0.02]], [1.27, [1.7, 1.07, 0.02]], [1.79, [2.2, 1.05, 0.02]], [1.97, [2.28, 0.84, 0.02]], [2.6, [2.32, 0.95, 0.02]]],
    pitch: [[0, -6], [0.62, -10], [0.95, -6], [1.17, -18], [1.27, -3], [1.52, -5], [1.79, -8], [1.97, -22], [2.6, -8]],
    yaw: [[0, 0], [0.95, -15], [1.12, -25], [1.27, -22], [1.42, -28], [1.52, 0], [1.79, 0], [2.6, 0]],
    trunk: [[0, T(-4, -3, 5, 6)], [0.85, T(-2, 0, 4, 12)], [1.17, T(-10, -6, 10, 16)], [1.27, T(2, 3, 2, 12)], [1.42, T(4, 5, 2, 12, { ct: -15, nt: 10 })], [1.52, T(-4, -5, 4, 6, { ct: 8 })], [1.79, T(-6, -4, 6, 8)], [1.97, T(-12, -8, 10, 12)], [2.6, T(-4, -3, 5, 6)]],
    L, R,
    lh: [[0, { m: [0.38, -0.2, 0.08], ...PALM_UP }], [0.62, { m: [0.4, -0.12, 0.08], ...PALM_UP }], [0.85, { m: [0.46, 0.22, 0.06], ...PALM_UP }], [1, { m: [0.44, 0.36, 0.1] }], [1.17, { m: [0.4, 0.3, 0.14] }], [1.27, { m: [0.4, 0.45, 0.16] }], [1.42, { m: [0.38, 0.4, 0.18] }], [1.52, { m: [0.28, 0, 0.24] }], [1.79, { m: [0.25, -0.35, 0.24] }], [2.6, { m: LOW_HAND }]],
    rh: [[0, { m: [0.36, -0.1, -0.02], palm: [0, -1, 0] }], [0.62, { m: [0.36, -0.04, -0.04], palm: [0, -1, 0] }], [0.85, { m: [0.05, 0.15, -0.34], elbow: [-0.12, -0.02, -0.44], open: 0.9 }], [1.17, { m: [-0.16, 0.28, -0.34], elbow: [-0.2, 0.04, -0.46], open: 0.9 }], [1.27, { m: [-0.18, 0.32, -0.34], elbow: [-0.2, 0.06, -0.45], open: 0.9 }], [1.42, { m: [-0.2, 0.36, -0.34], elbow: [-0.22, 0.08, -0.44], open: 0.9 }], [1.48, { m: [0.04, 0.56, -0.26], elbow: [0.1, 0.28, -0.28], open: 0.9 }],
      [1.52, { m: [0.28, 0.62, -0.2], ...firm }], [1.6, { m: [0.37, 0.56, -0.2], ...firm }], [1.79, { m: [0.36, 0.5, -0.2], ...firm }], [1.97, { m: [0.3, 0, -0.24] }], [2.6, { m: mirror(LOW_HAND)! }]],
    flights: [[1.27, 1.79]], extra: [0.85, 1.52],
    ball: [{ anchors: ["contact-off-hand"], fromS: 0, toS: 0.85, title: tx("Ball carried and lifted on the left palm", "Ball auf der linken Handfläche getragen und angehoben") }, { anchors: ["contact-hitting-hand"], fromS: 1.52, toS: 1.53, title: tx("Float contact with the heel of the right hand", "Flatterkontakt mit dem Ballen der rechten Hand") }],
    phases: [phase("approach", 0, 1.27, "Approach with a low lift of the ball and take-off", "Anlauf mit niedrigem Anheben des Balls und Absprung"), phase("flight", 1.27, 1.79, "Flight with the firm-wrist contact", "Flug mit Kontakt bei festem Handgelenk", true), phase("landing", 1.79, 2.6, "Landing in the court and recovery", "Landung im Feld und Aufrichten")],
  };
}
//#endregion

//#region 🙌️Sets
function handSet(back: boolean): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  const cup = { palm: [0.35, 0.55, -0.75] as V3, fingers: [-0.3, 0.75, 0.3] as V3, elbow: [0.23, 0.16, 0.37] as V3, open: 1 };
  both(lh, rh, 0, [0.28, -0.2, 0.2]); both(lh, rh, 0.3, [0.1, 0.35, 0.087], cup); both(lh, rh, 0.5, [0.1, 0.35, 0.087], cup);
  if (back) { both(lh, rh, 0.535, [0.07, 0.33, 0.087], cup); both(lh, rh, 0.57, [0.02, 0.44, 0.085], { palm: [0.1, 0.8, -0.6], fingers: [-0.5, 0.8, 0.2], open: 1 }); both(lh, rh, 0.75, [-0.16, 0.66, 0.11], { palm: [-0.2, 0.9, -0.3], fingers: [-0.5, 0.85, 0], open: 1 }); both(lh, rh, 0.95, [-0.16, 0.66, 0.11], { palm: [-0.2, 0.9, -0.3], fingers: [-0.5, 0.85, 0], open: 1 }); }
  else { both(lh, rh, 0.535, [0.09, 0.32, 0.087], cup); both(lh, rh, 0.57, [0.14, 0.42, 0.085], { palm: [0.5, 0.6, -0.6], fingers: [0, 0.9, 0.3], open: 1 }); both(lh, rh, 0.75, [0.28, 0.64, 0.11], { palm: [0.7, 0.6, -0.3], fingers: [0.5, 0.85, 0], open: 1 }); both(lh, rh, 0.95, [0.28, 0.64, 0.11], { palm: [0.7, 0.6, -0.3], fingers: [0.5, 0.85, 0], open: 1 }); }
  both(lh, rh, 1.3, [0.28, -0.2, 0.2]);
  const foot = (x: number, z: number, yaw: number): Track<Foot> => [[0, F(x, z, { yaw })], [0.57, F(x, z, { yaw })], [0.75, F(x, z, { yaw, heel: 25 })], [0.95, F(x, z, { yaw, heel: 25 })], [1.15, F(x, z, { yaw })], [1.3, F(x, z, { yaw })]];
  return {
    id: back ? "back-set" : "overhand-set", durationS: 1.3, loop: false, met: 5,
    title: back ? tx("Back set", "Rückwärtspass") : tx("Overhand set", "Oberes Zuspiel"),
    description: back
      ? tx("Back set: the same preparation as the front set so the block cannot read it (right foot ahead, hands in a ball-shaped window above the forehead), then the hips push forward, the back arches, the head tips back and the arms extend up and backwards; the ball is in the fingers for 0.07 s.", "Rückwärtspass: dieselbe Vorbereitung wie beim Zuspiel nach vorn, damit der Block es nicht lesen kann (rechter Fuss vorn, Hände als ballförmiges Fenster über der Stirn), dann schiebt die Hüfte nach vorn, der Rücken geht ins Hohlkreuz, der Kopf neigt zurück und die Arme strecken nach oben hinten; der Ball ist 0,07 s in den Fingern.")
      : tx("Overhand (hand) set: right foot slightly ahead, knees bent, both hands early above the forehead with thumbs and index fingers forming a ball-shaped window, elbows out and forward, wrists cocked back; the ball sinks into the pads of the spread fingers, and legs, elbows and wrists extend together towards the target. The ball is in the fingers for 0.07 s (0.50 to 0.57 s); the arms finish fully extended.", "Oberes Zuspiel: rechter Fuss leicht vorn, Knie gebeugt, beide Hände früh über der Stirn, Daumen und Zeigefinger bilden ein ballförmiges Fenster, Ellbogen aussen vorn, Handgelenke zurückgeklappt; der Ball sinkt in die Kuppen der gespreizten Finger, und Beine, Ellbogen und Handgelenke strecken gemeinsam zum Ziel. Der Ball ist 0,07 s in den Fingern (0,50 bis 0,57 s); die Arme enden voll gestreckt."),
    travel: tx("none", "keiner"),
    hip: back ? [[0, [0.05, 0.9, 0]], [0.3, [0.06, 0.84, 0]], [0.5, [0.07, 0.86, 0]], [0.57, [0.12, 0.92, 0]], [0.75, [0.16, 1.02, 0]], [0.95, [0.16, 1.02, 0]], [1.3, [0.05, 0.9, 0]]] : [[0, [0.05, 0.9, 0]], [0.3, [0.06, 0.84, 0]], [0.5, [0.07, 0.86, 0]], [0.57, [0.08, 0.9, 0]], [0.75, [0.1, 1.02, 0]], [0.95, [0.1, 1.02, 0]], [1.3, [0.05, 0.9, 0]]],
    pitch: back ? [[0, -10], [0.3, -6], [0.5, -4], [0.57, 4], [0.75, 8], [0.95, 8], [1.3, -10]] : [[0, -10], [0.3, -6], [0.57, -3], [0.75, -2], [0.95, -2], [1.3, -10]],
    trunk: back ? [[0, T(-5, -3, 6, 8)], [0.3, T(-2, 2, 6, 22)], [0.5, T(-2, 2, 6, 22)], [0.57, T(6, 8, 8, 26)], [0.75, T(10, 12, 10, 28)], [0.95, T(10, 12, 10, 28)], [1.3, T(-5, -3, 6, 8)]] : [[0, T(-5, -3, 6, 8)], [0.3, T(-2, 2, 6, 22)], [0.57, T(0, 3, 6, 22)], [0.75, T(2, 4, 4, 16)], [0.95, T(2, 4, 4, 16)], [1.3, T(-5, -3, 6, 8)]],
    L: foot(0.1, 0.2, 8), R: foot(0.24, -0.2, -8), lh, rh, extra: [0.5, 0.57],
    ball: [{ anchors: ["contact-hands"], fromS: 0.5, toS: 0.57, title: back ? tx("Ball in the fingers of both hands (back set)", "Ball in den Fingern beider Hände (Rückwärtspass)") : tx("Ball in the fingers of both hands", "Ball in den Fingern beider Hände") }],
    phases: [phase("preparation", 0, 0.5, "Under the ball, hands above the forehead", "Unter dem Ball, Hände über der Stirn"), phase("contact", 0.5, 0.57, "Ball in the fingers", "Ball in den Fingern"), phase("extension", 0.57, 0.95, back ? "Extension up and backwards" : "Extension towards the target", back ? "Streckung nach oben hinten" : "Streckung zum Ziel"), phase("recovery", 0.95, 1.3, "Return to the ready position", "Rückkehr in die Bereitschaftsstellung")],
  };
}

function bumpSet(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, [0.28, -0.25, 0.2]); platform(lh, rh, 0.35, 0.48, -0.4); platform(lh, rh, 0.55, 0.56, -0.22); platform(lh, rh, 0.8, 0.62, 0.02); platform(lh, rh, 1, 0.62, 0.02); both(lh, rh, 1.4, [0.28, -0.25, 0.2]);
  return {
    id: "bump-set", durationS: 1.4, loop: false, met: 5,
    title: tx("Bump set", "Zuspiel im Bagger"),
    description: tx("Forearm set for a ball too low or too far from the net for the hands: the platform is formed early and held nearly level (18 degrees below the horizontal at contact), and the ball is lifted high by the legs and by raising the locked arms from the shoulders to shoulder height; contact at 0.55 s about 1.1 m above the floor.", "Zuspiel mit den Unterarmen für einen Ball, der für die Hände zu tief oder zu weit vom Netz ist: die Spielfläche wird früh gebildet und fast waagrecht gehalten (18 Grad unter der Waagrechten beim Kontakt), und der Ball wird durch die Beine und durch Anheben der gestreckten Arme aus den Schultern bis auf Schulterhöhe hoch gespielt; Kontakt bei 0,55 s etwa 1,1 m über dem Boden."),
    travel: tx("none", "keiner"),
    hip: [[0, [0.04, 0.88, 0]], [0.35, [0.05, 0.74, 0]], [0.55, [0.06, 0.8, 0]], [0.8, [0.08, 0.98, 0]], [1, [0.08, 0.98, 0]], [1.4, [0.04, 0.88, 0]]],
    pitch: [[0, -12], [0.35, -14], [0.55, -10], [0.8, -4], [1, -4], [1.4, -12]],
    trunk: [[0, T(-6, -4, 8, 8)], [0.35, T(-8, -4, 10, 14)], [0.55, T(-5, -2, 8, 16)], [0.8, T(0, 2, 4, 14)], [1, T(0, 2, 4, 14)], [1.4, T(-6, -4, 8, 8)]],
    L: [[0, F(0.1, 0.24, { yaw: 8 })], [1.4, F(0.1, 0.24, { yaw: 8 })]], R: [[0, F(0.2, -0.24, { yaw: -8 })], [1.4, F(0.2, -0.24, { yaw: -8 })]], lh, rh, extra: [0.55],
    ball: [{ anchors: ["contact-platform"], fromS: 0.55, toS: 0.565, title: tx("Ball on the forearm platform", "Ball auf der Unterarmfläche") }],
    phases: [phase("preparation", 0, 0.55, "Platform formed under the ball", "Spielfläche unter dem Ball gebildet"), phase("lift", 0.55, 1, "Lift with legs and shoulders", "Anheben mit Beinen und Schultern"), phase("recovery", 1, 1.4, "Return to the ready position", "Rückkehr in die Bereitschaftsstellung")],
  };
}
//#endregion

//#region 🤲️Reception and defence
function forearmPass(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, READY_HAND); platform(lh, rh, 0.3, 0.44, -0.5); platform(lh, rh, 0.5, 0.5, -0.45); platform(lh, rh, 0.75, 0.55, -0.36); platform(lh, rh, 0.95, 0.55, -0.36); both(lh, rh, 1.4, READY_HAND);
  return {
    id: "forearm-pass", durationS: 1.4, loop: false, met: 5,
    title: tx("Forearm pass", "Unteres Zuspiel (Bagger)"),
    description: tx("Serve reception with the forearms: wide stance with the right foot slightly ahead, hips low, the platform formed early and away from the body with locked elbows, wrists pressed down and thumbs side by side; at contact (0.50 s) the arms slope 41 degrees below the horizontal and the platform faces the target, the legs drive the hips 0.12 m up through the ball and the arms hardly swing.", "Annahme mit den Unterarmen: breiter Stand mit dem rechten Fuss leicht vorn, tiefe Hüfte, die Spielfläche früh und vom Körper weg gebildet, Ellbogen gestreckt, Handgelenke nach unten gedrückt und Daumen nebeneinander; beim Kontakt (0,50 s) sind die Arme 41 Grad unter die Waagrechte geneigt und die Spielfläche zeigt zum Ziel, die Beine schieben die Hüfte 0,12 m durch den Ball nach oben und die Arme schwingen kaum."),
    travel: tx("none", "keiner"),
    hip: [[0, [0, 0.82, 0]], [0.3, [-0.1, 0.7, 0]], [0.5, [-0.06, 0.74, 0]], [0.75, [0.02, 0.82, 0]], [0.95, [0.02, 0.82, 0]], [1.4, [0, 0.82, 0]]],
    pitch: [[0, -20], [0.3, -26], [0.5, -22], [0.75, -16], [0.95, -16], [1.4, -20]],
    trunk: [[0, READY_T], [0.3, T(-12, -8, 14, 16)], [0.5, T(-10, -6, 12, 14)], [0.75, T(-6, -4, 10, 14)], [0.95, T(-6, -4, 10, 14)], [1.4, READY_T]],
    L: [[0, F(0.08, 0.34, { yaw: 12 })], [1.4, F(0.08, 0.34, { yaw: 12 })]], R: [[0, F(0.2, -0.34, { yaw: -12 })], [1.4, F(0.2, -0.34, { yaw: -12 })]], lh, rh, extra: [0.5],
    ball: [{ anchors: ["contact-platform"], fromS: 0.5, toS: 0.515, title: tx("Ball on the forearm platform", "Ball auf der Unterarmfläche") }],
    phases: [phase("preparation", 0, 0.5, "Low stance, platform out early", "Tiefer Stand, Spielfläche früh gebildet"), phase("drive", 0.5, 0.95, "Leg drive through the ball", "Beinstreckung durch den Ball"), phase("recovery", 0.95, 1.4, "Return to the ready stance", "Rückkehr in die Bereitschaftsstellung")],
  };
}

function dig(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, [0.3, -0.36, 0.2]); platform(lh, rh, 0.24, 0.46, -0.52, -0.05); platform(lh, rh, 0.34, 0.52, -0.5, -0.08); platform(lh, rh, 0.44, 0.46, -0.48, -0.08); platform(lh, rh, 0.6, 0.46, -0.48, -0.08); platform(lh, rh, 0.9, 0.44, -0.44, -0.04); both(lh, rh, 1.15, [0.3, -0.36, 0.2]); both(lh, rh, 1.5, [0.3, -0.36, 0.2]);
  return {
    id: "dig", durationS: 1.5, loop: false, met: 7,
    title: tx("Dig", "Abwehr (Dig)"),
    description: tx("Defence of a hard-driven ball beside the body: from the low defensive stance the right foot lunges 0.46 m to the right, the hips drop to 0.5 m and lean over the bent right knee, and the platform reaches low in front of the right thigh; contact 0.34 s after the start about 0.4 m above the floor, then the arms give 0.06 m towards the body to take the speed off the ball, and the player pushes back to the stance.", "Abwehr eines hart geschlagenen Balls neben dem Körper: aus der tiefen Abwehrstellung macht der rechte Fuss einen Ausfallschritt von 0,46 m nach rechts, die Hüfte sinkt auf 0,5 m und lehnt über das gebeugte rechte Knie, und die Spielfläche reicht tief vor den rechten Oberschenkel; Kontakt 0,34 s nach dem Start etwa 0,4 m über dem Boden, dann geben die Arme 0,06 m zum Körper nach, um dem Ball das Tempo zu nehmen, und die Person drückt sich zurück in die Stellung."),
    travel: tx("0.36 m to the right at the contact, back at the start at the end", "0,36 m nach rechts beim Kontakt, am Ende zurück am Start"),
    hip: [[0, [0, 0.74, 0]], [0.24, [0.08, 0.58, -0.28]], [0.34, [0.1, 0.5, -0.36]], [0.5, [0.1, 0.48, -0.38]], [0.9, [0.06, 0.62, -0.25]], [1.15, [0, 0.72, 0]], [1.5, [0, 0.74, 0]]],
    pitch: [[0, -24], [0.34, -38], [0.5, -38], [1.15, -26], [1.5, -24]], roll: [[0, 0], [0.34, -12], [0.5, -12], [1.15, 0], [1.5, 0]], yaw: [[0, 0], [0.34, -12], [0.5, -12], [1.15, 0], [1.5, 0]],
    trunk: [[0, T(-12, -8, 14, 14)], [0.34, T(-16, -10, 16, 20)], [0.5, T(-16, -10, 16, 20)], [1.15, T(-12, -8, 14, 14)], [1.5, T(-12, -8, 14, 14)]],
    L: [[0, F(0.1, 0.32, { yaw: 12 })], [1.5, F(0.1, 0.32, { yaw: 12 })]],
    R: [[0, F(0.14, -0.32, { yaw: -12 })], [0.04, F(0.14, -0.32, { yaw: -12 })], [0.14, A(0.2, -0.62, -0.5, 5)], [0.24, F(0.3, -0.78, { yaw: -35 })], [0.86, F(0.3, -0.78, { yaw: -35 })], [1, A(0.14, -0.66, -0.45, 5)], [1.15, F(0.14, -0.32, { yaw: -12 })], [1.5, F(0.14, -0.32, { yaw: -12 })]],
    lh, rh, extra: [0.34],
    ball: [{ anchors: ["contact-platform"], fromS: 0.34, toS: 0.355, title: tx("Ball on the low forearm platform", "Ball auf der tiefen Unterarmfläche") }],
    phases: [phase("lunge", 0, 0.34, "Lunge to the right and drop", "Ausfallschritt nach rechts und Absenken"), phase("cushion", 0.34, 0.6, "Contact and cushioning", "Kontakt und Abfedern"), phase("recovery", 0.6, 1.5, "Push back to the stance", "Zurückdrücken in die Stellung")],
  };
}

function sprawl(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  const down = { palm: [0, -1, 0] as V3, fingers: [1, 0, 0] as V3, open: 1 };
  both(lh, rh, 0, [0.3, -0.36, 0.2]); platform(lh, rh, 0.34, 0.5, -0.5); platform(lh, rh, 0.5, 0.62, -0.42);
  both(lh, rh, 0.75, [0.42, -0.42, 0.24], down); both(lh, rh, 1.1, [0.42, -0.42, 0.24], down); both(lh, rh, 1.3, [0.4, -0.5, 0.22], { palm: [0, -1, 0], open: 0.5 }); both(lh, rh, 1.75, [0.3, -0.36, 0.2]); both(lh, rh, 2.2, [0.3, -0.36, 0.2]);
  const LF = (heel = 0): Foot => F(1.25, 0.3, { yaw: 40, heel }), RF = (heel: number): Foot => F(0.14, -0.26, { yaw: -10, heel });
  return {
    id: "sprawl", durationS: 2.2, loop: false, met: 8,
    title: tx("Sprawl", "Abwehr im tiefen Ausfallschritt (Sprawl)"),
    description: tx("Emergency defence of a short ball: a 1.1 m lunge with the left foot, the trunk drops along the inside of the left thigh while the left knee turns out, and the platform plays the ball 0.4 m above the floor at 0.50 s; the body keeps sinking, both hands catch the floor ahead of the shoulders with the chest low above it, the right leg stretched out behind on its toes; then the hands push off, the right foot steps up and the player is back in the low stance 1.1 m ahead of the start.", "Notabwehr eines kurzen Balls: ein Ausfallschritt von 1,1 m mit dem linken Fuss, der Rumpf sinkt an der Innenseite des linken Oberschenkels ab, während das linke Knie nach aussen dreht, und die Spielfläche spielt den Ball bei 0,50 s 0,4 m über dem Boden; der Körper sinkt weiter, beide Hände fangen vor den Schultern am Boden ab, die Brust knapp darüber, das rechte Bein nach hinten gestreckt auf den Zehen; dann drücken die Hände ab, der rechte Fuss setzt nach und die Person steht 1,1 m vor dem Start wieder in der tiefen Stellung."),
    travel: tx("0.70 m forward at the contact, 0.95 m at the lowest point, 1.10 m at the end", "0,70 m vorwärts beim Kontakt, 0,95 m am tiefsten Punkt, 1,10 m am Ende"),
    hip: [[0, [0, 0.76, 0]], [0.2, [0.28, 0.68, 0]], [0.34, [0.52, 0.54, 0]], [0.5, [0.7, 0.44, 0]], [0.75, [0.92, 0.34, 0]], [1.1, [0.92, 0.34, 0]], [1.3, [0.92, 0.46, 0]], [1.5, [0.95, 0.58, 0]], [1.75, [1.05, 0.7, 0]], [2.2, [1.1, 0.76, 0]]],
    pitch: [[0, -22], [0.34, -30], [0.5, -36], [0.75, -42], [1.1, -42], [1.3, -36], [1.5, -30], [1.75, -26], [2.2, -22]],
    trunk: [[0, T(-12, -8, 14, 14)], [0.34, T(-20, -12, 18, 22)], [0.5, T(-26, -14, 20, 26)], [0.75, T(-30, -16, 22, 28)], [1.1, T(-30, -16, 22, 28)], [1.3, T(-22, -12, 18, 22)], [1.75, T(-12, -8, 14, 14)], [2.2, T(-12, -8, 14, 14)]],
    L: [[0, F(0.12, 0.26, { yaw: 10 })], [0.04, F(0.12, 0.26, { yaw: 10 })], [0.2, A(0.5, -0.56, 0.18, -5)], [0.34, LF()], [2.2, LF()]],
    R: [[0, RF(0)], [0.2, RF(0)], [0.34, RF(40)], [0.5, RF(65)], [0.75, RF(80)], [1.1, RF(80)], [1.45, RF(60)], [1.6, A(0.05, -0.5, -0.2, 15)], [1.75, F(1.25, -0.28, { yaw: -10 })], [2.2, F(1.25, -0.28, { yaw: -10 })]],
    lh, rh, extra: [0.5],
    contacts: [{ anchor: "hand-floor-l", fromS: 0.75, toS: 1.1 }, { anchor: "hand-floor-r", fromS: 0.75, toS: 1.1 }],
    ball: [{ anchors: ["contact-platform"], fromS: 0.5, toS: 0.515, title: tx("Ball on the forearm platform just above the floor", "Ball auf der Unterarmfläche knapp über dem Boden") }],
    phases: [phase("lunge", 0, 0.5, "Lunge and reach under the ball", "Ausfallschritt und Reichen unter den Ball"), phase("catch", 0.5, 1.1, "Sink onto both hands", "Absinken auf beide Hände"), phase("recovery", 1.1, 2.2, "Push off, step up, low stance", "Abdrücken, Nachsetzen, tiefe Stellung")],
  };
}
//#endregion

//#region 🎉️Celebrate
function celebrate(): ClipDesign {
  const lh: Track<Hand> = [], rh: Track<Hand> = [];
  both(lh, rh, 0, [0.08, -0.62, 0.24]); both(lh, rh, 0.22, [-0.22, -0.52, 0.26]); both(lh, rh, 0.33, [0.3, -0.5, 0.25]); both(lh, rh, 0.42, [0.5, 0.1, 0.27]); both(lh, rh, 0.5, [0.3, 0.5, 0.33]); both(lh, rh, 0.58, [0.1, 0.62, 0.4]); both(lh, rh, 0.9, [0.12, 0.56, 0.38]);
  rh.push([1.15, { m: [0.24, 0.05, -0.28], elbow: [0.05, -0.28, -0.28] }], [1.6, { m: [0.08, -0.62, -0.24] }]);
  lh.push([1.15, { m: [0.14, -0.4, 0.3] }], [1.6, { m: [0.08, -0.62, 0.24] }]);
  const legs = (side: 1 | -1): Track<Foot> => [[0, F(0.16, 0.17 * side, { yaw: 8 * side })], [0.34, F(0.16, 0.17 * side, { yaw: 8 * side })], [0.42, F(0.16, 0.17 * side, { yaw: 8 * side, heel: 50 })], [0.58, A(0.03, -1.02, 0.15 * side, 45)], [0.74, F(0.16, 0.17 * side, { yaw: 8 * side, heel: 28 })], [0.82, F(0.16, 0.17 * side, { yaw: 8 * side })], [1.6, F(0.16, 0.17 * side, { yaw: 8 * side })]];
  return {
    id: "celebrate", durationS: 1.6, loop: true, met: 4.5,
    title: tx("Celebrate", "Jubel"),
    description: tx("Point won: a quick dip, a small two-foot hop of 0.13 m with both fists thrown up into a V, landing, and a fist pump of the right arm before the arms drop; loops for a longer celebration.", "Punktgewinn: kurzes Absenken, ein kleiner beidbeiniger Sprung von 0,13 m mit beiden Fäusten im V nach oben, Landung und eine Faust des rechten Arms, bevor die Arme sinken; wiederholbar für längeren Jubel."),
    travel: tx("none", "keiner"),
    hip: [[0, [0, 0.99, 0]], [0.25, [0, 0.86, 0]], [0.42, [0, 1.07, 0]], [0.74, [0, 1.05, 0]], [0.9, [0, 0.9, 0]], [1.2, [0, 0.98, 0]], [1.6, [0, 0.99, 0]]],
    pitch: [[0, -3], [0.25, -14], [0.42, 0], [0.58, 3], [0.74, -4], [0.9, -12], [1.6, -3]],
    trunk: [[0, T(-2, -1, 3, 4)], [0.25, T(-8, -4, 8, 10)], [0.42, T(2, 4, 0, 10)], [0.58, T(4, 6, 0, 14)], [0.9, T(-6, -4, 6, 8)], [1.15, T(-4, -4, 4, 6, { ct: 12 })], [1.6, T(-2, -1, 3, 4)]],
    L: legs(1), R: legs(-1), lh, rh, flights: [[0.42, 0.74]], ball: [],
    phases: [phase("dip", 0, 0.42, "Dip and take-off", "Absenken und Absprung"), phase("hop", 0.42, 0.74, "Hop with both fists up", "Sprung mit beiden Fäusten oben", true), phase("fist-pump", 0.74, 1.6, "Landing and fist pump", "Landung und Faust")],
  };
}
//#endregion

export const CLIPS: ClipDesign[] = [readyStance(), ...locomotion(), transitionToApproach(), approachSpike(), blockJump(), floatServe(), topspinServe(), jumpServe(), jumpFloatServe(), handSet(false), handSet(true), bumpSet(), forearmPass(), dig(), sprawl(), tip(), celebrate()];

/** 🧍️ The named poses: instants of the clips that are offered as static poses. */
export const NAMED: Named[] = [
  { id: "ready-stance", clip: "ready-stance", t: 0, title: tx("Ready stance", "Bereitschaftsstellung"), description: tx("Medium ready posture: feet wider than the shoulders, weight on the balls of the feet, knees bent, trunk leaning forward, arms loose in front.", "Mittlere Bereitschaftshaltung: Füsse breiter als die Schultern, Gewicht auf den Fussballen, Knie gebeugt, Rumpf vorgeneigt, Arme locker vor dem Körper.") },
  { id: "spike-contact", clip: "approach-spike", t: 1.52, title: tx("Spike, ball contact", "Angriffsschlag, Ballkontakt") , description: tx("At the apex of the spike jump: the hitting arm fully extended in front of the right shoulder, the open hand on the ball about 3.1 m above the floor, the left arm pulled down, legs trailing.", "Am höchsten Punkt des Angriffssprungs: der Schlagarm voll gestreckt vor der rechten Schulter, die offene Hand am Ball etwa 3,1 m über dem Boden, der linke Arm nach unten gezogen, die Beine hängen nach.") },
  { id: "block-apex", clip: "block-jump", t: 0.85, title: tx("Block, apex", "Block, höchster Punkt"), description: tx("At the apex of the block jump: both arms straight, shoulders shrugged, hands with spread fingers pressed forward over the net.", "Am höchsten Punkt des Blocksprungs: beide Arme gestreckt, Schultern hochgezogen, Hände mit gespreizten Fingern nach vorn über das Netz gedrückt.") },
  { id: "float-serve-contact", clip: "float-serve", t: 1.34, title: tx("Float serve, ball contact", "Flatteraufschlag, Ballkontakt"), description: tx("Contact of the standing float serve: weight on the front foot, the heel of the firm open hand behind the centre of the ball in front of the hitting shoulder.", "Kontakt des Flatteraufschlags aus dem Stand: Gewicht auf dem vorderen Fuss, der Ballen der festen offenen Hand hinter der Ballmitte vor der Schlagschulter.") },
  { id: "set-contact", clip: "overhand-set", t: 0.5, title: tx("Overhand set, ball contact", "Oberes Zuspiel, Ballkontakt"), description: tx("The ball enters the hands above the forehead: thumbs and index fingers form a ball-shaped window, elbows out, knees bent.", "Der Ball kommt über der Stirn in die Hände: Daumen und Zeigefinger bilden ein ballförmiges Fenster, Ellbogen aussen, Knie gebeugt.") },
  { id: "pass-contact", clip: "forearm-pass", t: 0.5, title: tx("Forearm pass, ball contact", "Bagger, Ballkontakt"), description: tx("Reception contact: low wide stance, locked arms sloping 41 degrees below the horizontal, the ball on both forearms.", "Annahmekontakt: tiefer breiter Stand, gestreckte Arme 41 Grad unter der Waagrechten, der Ball auf beiden Unterarmen.") },
  { id: "dig-contact", clip: "dig", t: 0.34, title: tx("Dig, ball contact", "Abwehr, Ballkontakt"), description: tx("Lunge to the right with the hips at 0.5 m, the platform low in front of the right thigh.", "Ausfallschritt nach rechts mit der Hüfte auf 0,5 m, die Spielfläche tief vor dem rechten Oberschenkel.") },
  { id: "standing", clip: "celebrate", t: 0, title: tx("Standing", "Stehen"), description: tx("Upright and relaxed between rallies, arms hanging.", "Aufrecht und locker zwischen den Ballwechseln, die Arme hängen.") },
];
