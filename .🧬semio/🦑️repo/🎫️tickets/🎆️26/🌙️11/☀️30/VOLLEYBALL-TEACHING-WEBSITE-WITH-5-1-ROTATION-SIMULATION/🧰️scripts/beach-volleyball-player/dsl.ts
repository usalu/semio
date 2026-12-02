/** 🏖️ The pose and clip design language of the beach volleyball player: a pose is stated as hip position, trunk angles, foot placements on the sand
 * and hand targets relative to the shoulders; the generator solves the joint angles from it. Coordinates: x ahead (towards the net), y up from the
 * sand surface, z to the player's left; `inward` components point at the body's midline, so one statement serves both sides.
 * @see ./beach-volleyball-player.ts — the solver and writer @see ./designs.ts — the poses @see ./clips.ts — the clips */
export type T2 = { en: string; de: string };
export const tx = (en: string, de: string): T2 => ({ en, de });
export type V3 = [number, number, number];
export type Side = "l" | "r";

/** 🦶️ A foot: flat on the sand at (x, z) with the toes turned out; on its ball with the heel raised by `heelDeg`; or free in the air by joint angles (thigh, shank, foot, abduction, twist). */
export type Foot =
  | { flat: [x: number, z: number, toeOutDeg?: number] }
  | { ball: [x: number, z: number, heelDeg: number, toeOutDeg?: number]; y?: number }
  | { air: [thighDeg: number, shankDeg: number, footDeg: number, abductionDeg?: number, twistDeg?: number]; toeDeg?: number };

/** ✋️ A hand: the palm centre `to` a point relative to its own shoulder (ahead, up, inward) or `at` a point of the sand frame (x, y, z), with optional
 * elbow hint (same frame as the target), palm facing and finger direction (ahead, up, inward for `to`; world for `at`); or the arm hanging in
 * its rest plane by shoulder flexion and elbow flexion alone. */
export type Hand = { to?: V3; at?: V3; elbow?: V3; palm?: V3; fingers?: V3; weight?: number } | { hang: [shoulderDeg: number, elbowDeg: number] };

/** 🤏️ Finger flexion in degrees beyond the relaxed curl: index, middle, ring with little finger. */
export type Grip = [index: number, middle: number, rest: number];
export const OPEN: Grip = [-18, -18, -18], RELAXED: Grip = [0, 0, 0], CUPPED: Grip = [25, 25, 25], FIST: Grip = [92, 92, 92], ONE: Grip = [-18, 92, 92], TWO: Grip = [-18, -18, 92], KNUCKLES: Grip = [70, 70, 70];

export type Design = {
  id: string; key?: boolean; title: T2; description: T2;
  /** Hip joint height above the sand, forward shift and side shift (left) of the pelvis in metres. */
  hip: number; shift?: number; side?: number;
  /** Pelvis pitch (negative leans ahead), yaw (positive turns left) and roll (positive leans left) in degrees. */
  pelvis?: [pitch: number, yaw?: number, roll?: number];
  /** Flexion of torso, chest, neck and head (negative bends ahead). */
  trunk?: [torso: number, chest: number, neck: number, head: number];
  /** Axial turn of the chest and of the head (positive turns left) and side bend of the chest (positive bends left). */
  turn?: [chest: number, head?: number, sideBend?: number];
  feet: { l: Foot; r: Foot };
  hands: { l: Hand; r: Hand };
  grip?: { l?: Grip; r?: Grip };
  /** Lowers or lifts the hips until the lowest of these anchors touches the sand. */
  settle?: string[];
  /** Contact anchors besides the feet (which follow from `feet`). */
  touch?: string[];
  met: number; breathing: "rest" | "play"; wet?: number;
};

const flipV = (v?: V3): V3 | undefined => (v ? [v[0], v[1], -v[2]] : undefined);
const flipFoot = (f: Foot): Foot => ("flat" in f ? { flat: [f.flat[0], -f.flat[1], f.flat[2]] } : "ball" in f ? { ...f, ball: [f.ball[0], -f.ball[1], f.ball[2], f.ball[3]] } : f);
const flipHand = (h: Hand): Hand => ("hang" in h ? h : { ...h, ...(h.at ? { at: flipV(h.at)!, ...(h.elbow ? { elbow: flipV(h.elbow)! } : {}), ...(h.palm ? { palm: flipV(h.palm)! } : {}), ...(h.fingers ? { fingers: flipV(h.fingers)! } : {}) } : {}) });
/** 🪞️ The mirror image of a pose design (left and right exchanged). */
export const mirror = (d: Design, id: string, title: T2, description: T2): Design => ({
  ...d, id, title, description,
  ...(d.side !== undefined ? { side: -d.side } : {}),
  ...(d.pelvis ? { pelvis: [d.pelvis[0], -(d.pelvis[1] ?? 0), -(d.pelvis[2] ?? 0)] } : {}),
  ...(d.turn ? { turn: [-d.turn[0], -(d.turn[1] ?? 0), -(d.turn[2] ?? 0)] } : {}),
  feet: { l: flipFoot(d.feet.r), r: flipFoot(d.feet.l) },
  hands: { l: flipHand(d.hands.r), r: flipHand(d.hands.l) },
  ...(d.grip ? { grip: { ...(d.grip.r ? { l: d.grip.r } : {}), ...(d.grip.l ? { r: d.grip.l } : {}) } } : {}),
  ...(d.touch ? { touch: d.touch.map((t) => (t.endsWith("-l") ? `${t.slice(0, -2)}-r` : t.endsWith("-r") ? `${t.slice(0, -2)}-l` : t)) } : {}),
});

/** 🎞️ A clip key: a pose at a time, moved as a whole by (dx ahead, dy up, dz left) and optionally with bone overrides. */
export type Key = { t: number; pose: string; ease?: "linear" | "smooth" | "in" | "out" | "step"; dx?: number; dy?: number; dz?: number; hipY?: number; bones?: Record<string, Record<string, number>> };
export type Span = [fromS: number, toS: number];
export type ClipDesign = {
  id: string; title: T2; description: T2; durationS: number; loop?: boolean; plant?: boolean;
  keys: Key[];
  /** Contact spans per anchor group: `l`/`r` (heel and ball of a foot), `lb`/`rb` (ball only) or an anchor id. */
  contacts: [group: string, ...spans: Span[]][];
  phases: { id: string; span: Span; title: T2; ballistic?: boolean }[];
  events: { t: number; kind: "contact-on" | "contact-off" | "motion"; title: T2; target?: string }[];
  met: number; breathing?: number;
};
