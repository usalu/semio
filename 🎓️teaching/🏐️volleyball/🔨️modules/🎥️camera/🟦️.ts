/** 🎥️ Camera rigs of the volleyball scene: pure, deterministic math from a {@link Snapshot} to a view and projection matrix.
 *
 * Rigs: `first-person` (the eyes of the selected player, looking at the ball within head-turn limits), `third-person` (behind and above the selected player), `top` and `side` (orthographic), `end-line` (behind our baseline), `broadcast` (elevated sideline following the ball) and `orbit` (free: drag, pinch, pan, keyboard).
 * Every rig yields a goal (`eye`, `target`, `up`, field of view, orthographic extent); a critically damped spring moves the camera to it, so a change of rig is a smooth flight and a moving goal is followed without jitter.
 * The spring is the exact solution of `x'' = -2w x' - w^2 (x - goal)`: stepping `dt` in one piece or in halves gives the same camera.
 * Frame: volleyball metres (`x` towards the opponent, `y` up, `z` right of a player facing the net); matrices are column-major, right-handed, OpenGL clip space (`z` in -1..1), the conventions of gl-matrix `lookAt`, `perspective` and `ortho`.
 *
 * @see ../../🧬️schema/🎬️timeline/🟦️.ts — the Snapshot
 * @see ../../🧪️tests/🎥️camera/🟦️.ts — matrices against gl-matrix and numpy */
import type { Discipline, PlayerState, Snapshot, Vec3 } from "../../🧬️schema/🎬️timeline/🟦️.ts";

/** 🎬️ The rigs, in the order of the view buttons. */
export const RIGS = ["first-person", "third-person", "top", "side", "end-line", "broadcast", "orbit"] as const;
/** 🎬️ One of {@link RIGS}. */
export type RigKind = (typeof RIGS)[number];
/** 🧮️ Three numbers. */
export type V3 = [number, number, number];
/** 🧮️ A 4x4 matrix of 16 numbers (column-major) in any numeric array. */
export type Mat = Float32Array | Float64Array | number[];

/** 🏟️ The playing area: full length (x), width (z) and net height in metres. */
export interface CourtSpec {
  readonly lengthM: number;
  readonly widthM: number;
  readonly netHeightM: number;
}
/** 🏟️ FIVB courts: indoor 18 x 9 m, beach 16 x 8 m, net 2.43 m (men). */
export const COURTS: Readonly<Record<Discipline, CourtSpec>> = { indoor: { lengthM: 18, widthM: 9, netHeightM: 2.43 }, beach: { lengthM: 16, widthM: 8, netHeightM: 2.43 } };

/** 🕸️ The reference net height (men) the camera framing constants were tuned at; the end-line and broadcast rigs follow the match's net by the difference to it. */
export const REFERENCE_NET_M = 2.43;

/** 🏟️ The court of `discipline` with the net at `netHeightM` metres (2.43 men, 2.24 women): what the rigs frame. */
export const courtSpecOf = (discipline: Discipline, netHeightM: number): CourtSpec => ({ ...COURTS[discipline], netHeightM });

/** 🎯️ Where a rig wants the camera. `ortho` rigs show `orthoHeight` metres at the target. */
export interface CameraGoal {
  eye: V3;
  target: V3;
  up: V3;
  fovY: number;
  ortho: boolean;
  orthoHeight: number;
  omega: number;
}
/** 📷️ The camera of one frame. `orthoBlend` is 0 for perspective, 1 for orthographic, between them while a flight changes projection. */
export interface CameraPose {
  eye: V3;
  target: V3;
  up: V3;
  fovY: number;
  orthoHeight: number;
  orthoBlend: number;
  near: number;
  far: number;
}
/** 🌀️ The orbit rig state: `yaw` is the azimuth of the eye around the target from +x towards +z, `pitch` its elevation. */
export interface OrbitState {
  readonly target: V3;
  readonly yaw: number;
  readonly pitch: number;
  readonly distance: number;
}
/** ⚙️ Tunables of the rigs. */
export interface RigOptions {
  readonly eyeHeightM: number;
  readonly maxHeadYawRad: number;
  readonly minHeadPitchRad: number;
  readonly maxHeadPitchRad: number;
  readonly thirdDistanceM: number;
  readonly thirdHeightM: number;
  readonly marginFactor: number;
  readonly transitionS: number;
}
/** ⚙️ The defaults: eyes at 1.75 m, head turn up to 80 degrees sideways, 60 degrees down and 55 up, third person 4.5 m behind and 2.6 m up. */
export const DEFAULT_OPTIONS: RigOptions = { eyeHeightM: 1.75, maxHeadYawRad: (80 * Math.PI) / 180, minHeadPitchRad: (-60 * Math.PI) / 180, maxHeadPitchRad: (55 * Math.PI) / 180, thirdDistanceM: 4.5, thirdHeightM: 2.6, marginFactor: 1.18, transitionS: 0.9 };

const OMEGA: Readonly<Record<RigKind, number>> = { "first-person": 22, "third-person": 7, top: 9, side: 9, "end-line": 9, broadcast: 3.2, orbit: 14 };
const TRANSITION_OMEGA = 5.5;

/** 🌀️ The orbit a court starts with: behind our baseline, looking along +x, mid-height. */
export const defaultOrbit = (court: CourtSpec = COURTS.indoor): OrbitState => ({ target: [0, 1, 0], yaw: Math.PI, pitch: 0.42, distance: court.lengthM * 1.45 });

const hypot3 = (x: number, y: number, z: number): number => Math.sqrt(x * x + y * y + z * z);
const clamp = (v: number, lo: number, hi: number): number => (v < lo ? lo : v > hi ? hi : v);

/** 👀️ The gaze of a head at `eye` that faces `facingRad` towards `at`: the yaw relative to the body and the pitch, clamped to the head-turn limits; `limited` says the point lies outside them. */
export function gazeOf(eye: Vec3, facingRad: number, at: Vec3, o: RigOptions = DEFAULT_OPTIONS): { yaw: number; pitch: number; limited: boolean } {
  const dx = at.x - eye.x, dy = at.y - eye.y, dz = at.z - eye.z, l = hypot3(dx, dy, dz) || 1;
  const c = Math.cos(facingRad), s = Math.sin(facingRad);
  const ahead = (dx * c + dz * s) / l, right = (-dx * s + dz * c) / l;
  const yaw = Math.atan2(right, ahead), pitch = Math.asin(clamp(dy / l, -1, 1));
  const cy = clamp(yaw, -o.maxHeadYawRad, o.maxHeadYawRad), cp = clamp(pitch, o.minHeadPitchRad, o.maxHeadPitchRad);
  return { yaw: cy, pitch: cp, limited: cy !== yaw || cp !== pitch };
}

const playerOf = (snapshot: Snapshot, id: string | null | undefined): PlayerState | null => {
  const want = id ?? snapshot.selectedId;
  if (want === null || want === undefined) return snapshot.players[0] ?? null;
  return snapshot.players.find((p) => p.id === want) ?? snapshot.players[0] ?? null;
};

const orbitEye = (s: OrbitState, out: V3): V3 => {
  const cp = Math.cos(s.pitch);
  out[0] = s.target[0] + s.distance * cp * Math.cos(s.yaw);
  out[1] = s.target[1] + s.distance * Math.sin(s.pitch);
  out[2] = s.target[2] + s.distance * cp * Math.sin(s.yaw);
  return out;
};

const set3 = (o: V3, x: number, y: number, z: number): void => {
  o[0] = x; o[1] = y; o[2] = z;
};

const fov = (deg: number): number => (deg * Math.PI) / 180;

/** 🎯️ Writes into `goal` where `kind` wants the camera for `snapshot`. `aspect` is width over height of the viewport. Pure: the same inputs give the same goal; `selectedId` overrides the snapshot's selection. */
export function goalOf(goal: CameraGoal, kind: RigKind, snapshot: Snapshot, aspect: number, court: CourtSpec = COURTS[snapshot.discipline], orbit: OrbitState = defaultOrbit(court), selectedId?: string | null, o: RigOptions = DEFAULT_OPTIONS): CameraGoal {
  const L = court.lengthM, W = court.widthM, ball = snapshot.ball.position, p = playerOf(snapshot, selectedId);
  goal.omega = OMEGA[kind];
  goal.ortho = false;
  goal.fovY = fov(50);
  goal.orthoHeight = 10;
  set3(goal.up, 0, 1, 0);
  switch (kind) {
    case "first-person": {
      goal.fovY = fov(78);
      if (!p) { set3(goal.eye, -L / 2, o.eyeHeightM, 0); set3(goal.target, 0, o.eyeHeightM, 0); break; }
      const c = Math.cos(p.facingRad), s = Math.sin(p.facingRad), ex = p.position.x + c * 0.12, ey = p.position.y + o.eyeHeightM, ez = p.position.z + s * 0.12;
      let yaw = 0, pitch = -0.08;
      if (snapshot.ball.visible) {
        const g = gazeOf({ x: ex, y: ey, z: ez }, p.facingRad, ball, o);
        yaw = g.yaw;
        pitch = g.pitch;
      }
      const cp = Math.cos(pitch), cy = Math.cos(yaw), sy = Math.sin(yaw), ax = c * cy - s * sy, az = s * cy + c * sy;
      set3(goal.eye, ex, ey, ez);
      set3(goal.target, ex + ax * cp * 10, ey + Math.sin(pitch) * 10, ez + az * cp * 10);
      break;
    }
    case "third-person": {
      goal.fovY = fov(58);
      if (!p) { set3(goal.eye, -L / 2 - 3, 3, 0); set3(goal.target, 0, 1.2, 0); break; }
      const c = Math.cos(p.facingRad), s = Math.sin(p.facingRad), chestY = p.position.y + 1.2;
      set3(goal.eye, p.position.x - c * o.thirdDistanceM, p.position.y + o.thirdHeightM, p.position.z - s * o.thirdDistanceM);
      const k = snapshot.ball.visible ? 0.22 : 0;
      set3(goal.target, p.position.x + c * 1.5 + (ball.x - p.position.x) * k, chestY + (ball.y - chestY) * k * 0.5, p.position.z + s * 1.5 + (ball.z - p.position.z) * k);
      break;
    }
    case "top": {
      goal.ortho = true;
      goal.fovY = fov(30);
      const h = Math.max(L * o.marginFactor, (W * o.marginFactor) / Math.max(aspect, 1e-3));
      goal.orthoHeight = Math.max(h, W * o.marginFactor);
      const d = goal.orthoHeight / (2 * Math.tan(goal.fovY / 2));
      set3(goal.eye, 0, d, 0);
      set3(goal.target, 0, 0, 0);
      set3(goal.up, 1, 0, 0);
      break;
    }
    case "side": {
      goal.ortho = true;
      goal.fovY = fov(30);
      goal.orthoHeight = Math.max((L * o.marginFactor) / Math.max(aspect, 1e-3), 6.5);
      const d = goal.orthoHeight / (2 * Math.tan(goal.fovY / 2));
      set3(goal.eye, 0, goal.orthoHeight * 0.34, d);
      set3(goal.target, 0, goal.orthoHeight * 0.34, 0);
      break;
    }
    case "end-line": {
      goal.fovY = fov(46);
      const dn = court.netHeightM - REFERENCE_NET_M;
      set3(goal.eye, -L / 2 - 6.5, 3.6 + dn, 0);
      set3(goal.target, 2, 1.4 + dn, 0);
      break;
    }
    case "broadcast": {
      goal.fovY = fov(44);
      const bx = clamp(ball.x, -L / 2, L / 2), bz = clamp(ball.z, -W / 2, W / 2);
      set3(goal.eye, bx * 0.25 - L * 0.36, 9, W / 2 + W * 1.3);
      set3(goal.target, bx * 0.45, 0.8 + (court.netHeightM - REFERENCE_NET_M) * 0.5, bz * 0.15);
      break;
    }
    case "orbit": {
      goal.fovY = fov(45);
      orbitEye(orbit, goal.eye);
      goal.target[0] = orbit.target[0]; goal.target[1] = orbit.target[1]; goal.target[2] = orbit.target[2];
      break;
    }
  }
  return goal;
}

/** 🌊️ Position and velocity of every spring of a camera. */
export interface SmoothState {
  ready: boolean;
  readonly x: Float64Array;
  readonly v: Float64Array;
}
const SLOTS = 12;
const SLOT_EYE = 0, SLOT_TARGET = 3, SLOT_UP = 6, SLOT_FOV = 9, SLOT_ORTHO = 10, SLOT_BLEND = 11;

/** 🌊️ The exact step of a critically damped spring: `x` moves to `goal` with angular rate `omega`, `v` is its velocity; returns the new position and writes the new velocity to `v[i]`. */
export function dampStep(x: number, v: number, goal: number, omega: number, dtS: number, out: { x: number; v: number }): void {
  const e = Math.exp(-omega * dtS), d = x - goal, t = v + omega * d;
  out.x = goal + (d + t * dtS) * e;
  out.v = (v - omega * t * dtS) * e;
}

const tmp = { x: 0, v: 0 };
const goalBuffer = (): number[] => new Array<number>(SLOTS).fill(0);

/** 🎛️ A camera: its rig, orbit state, springs and the goal it chases. */
export interface CameraRig {
  kind: RigKind;
  orbit: OrbitState;
  readonly smooth: SmoothState;
  readonly goal: CameraGoal;
  readonly pose: CameraPose;
  readonly aim: number[];
  transitionLeftS: number;
}

/** 🆕️ A camera in `kind` that snaps to its first goal. */
export const createCameraRig = (kind: RigKind = "broadcast", court: CourtSpec = COURTS.indoor): CameraRig => ({
  kind, orbit: defaultOrbit(court), smooth: { ready: false, x: new Float64Array(SLOTS), v: new Float64Array(SLOTS) },
  goal: { eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, ortho: false, orthoHeight: 10, omega: 5 }, pose: { eye: [0, 0, 0], target: [0, 0, 0], up: [0, 1, 0], fovY: 1, orthoHeight: 10, orthoBlend: 0, near: 0.1, far: 150 }, aim: goalBuffer(), transitionLeftS: 0,
});

/** 🔀️ Changes the rig; the camera flies there over `transitionS`. */
export function setRig(rig: CameraRig, kind: RigKind, o: RigOptions = DEFAULT_OPTIONS): void {
  if (rig.kind === kind) return;
  rig.kind = kind;
  rig.transitionLeftS = o.transitionS;
}

/** ⏩️ Jumps the camera to its goal (reduced motion, first frame, seeking). */
export function snapCamera(rig: CameraRig): void {
  const g = rig.goal, s = rig.smooth;
  const fill = (slot: number, v: readonly number[]): void => {
    for (let i = 0; i < v.length; i++) { s.x[slot + i] = v[i]!; s.v[slot + i] = 0; }
  };
  fill(SLOT_EYE, g.eye); fill(SLOT_TARGET, g.target); fill(SLOT_UP, g.up);
  s.x[SLOT_FOV] = g.fovY; s.x[SLOT_ORTHO] = g.orthoHeight; s.x[SLOT_BLEND] = g.ortho ? 1 : 0;
  s.v[SLOT_FOV] = s.v[SLOT_ORTHO] = s.v[SLOT_BLEND] = 0;
  s.ready = true;
}

/** 🎬️ Advances `rig` by `dtS` towards the goal of its rig for `snapshot` and returns the pose to draw (a shared object, valid until the next call). `reducedMotion` snaps instead of flying. Deterministic and allocation-free. */
export function updateCamera(rig: CameraRig, snapshot: Snapshot, aspect: number, dtS: number, reducedMotion = false, court: CourtSpec = COURTS[snapshot.discipline], selectedId?: string | null, o: RigOptions = DEFAULT_OPTIONS): CameraPose {
  goalOf(rig.goal, rig.kind, snapshot, aspect, court, rig.orbit, selectedId, o);
  const s = rig.smooth, g = rig.goal;
  if (!s.ready || reducedMotion) snapCamera(rig);
  else {
    const omega = rig.transitionLeftS > 0 ? Math.min(g.omega, TRANSITION_OMEGA) : g.omega;
    rig.transitionLeftS = Math.max(0, rig.transitionLeftS - dtS);
    const a = rig.aim;
    for (let i = 0; i < 3; i++) { a[SLOT_EYE + i] = g.eye[i]!; a[SLOT_TARGET + i] = g.target[i]!; a[SLOT_UP + i] = g.up[i]!; }
    a[SLOT_FOV] = g.fovY; a[SLOT_ORTHO] = g.orthoHeight; a[SLOT_BLEND] = g.ortho ? 1 : 0;
    for (let i = 0; i < SLOTS; i++) {
      dampStep(s.x[i]!, s.v[i]!, a[i]!, omega, dtS, tmp);
      s.x[i] = tmp.x;
      s.v[i] = tmp.v;
    }
  }
  const p = rig.pose, x = s.x;
  for (let i = 0; i < 3; i++) { p.eye[i] = x[SLOT_EYE + i]!; p.target[i] = x[SLOT_TARGET + i]!; p.up[i] = x[SLOT_UP + i]!; }
  p.fovY = clamp(x[SLOT_FOV]!, 0.05, 2.4);
  p.orthoHeight = Math.max(x[SLOT_ORTHO]!, 0.5);
  p.orthoBlend = clamp(x[SLOT_BLEND]!, 0, 1);
  p.near = 0.1;
  p.far = 200;
  return p;
}

/** 🧮️ Column-major right-handed look-at (gl-matrix `lookAt`); a view direction parallel to `up` falls back to another axis. */
export function viewMatrix(pose: Pick<CameraPose, "eye" | "target" | "up">, out: Mat = new Array<number>(16).fill(0)): Mat {
  const e = pose.eye, t = pose.target;
  let fx = t[0] - e[0], fy = t[1] - e[1], fz = t[2] - e[2];
  const fl = hypot3(fx, fy, fz) || 1;
  fx /= fl; fy /= fl; fz /= fl;
  let ux = pose.up[0], uy = pose.up[1], uz = pose.up[2];
  let sx = fy * uz - fz * uy, sy = fz * ux - fx * uz, sz = fx * uy - fy * ux;
  let sl = hypot3(sx, sy, sz);
  if (sl < 1e-9) {
    ux = Math.abs(fy) < 0.9 ? 0 : 1; uy = Math.abs(fy) < 0.9 ? 1 : 0; uz = 0;
    sx = fy * uz - fz * uy; sy = fz * ux - fx * uz; sz = fx * uy - fy * ux;
    sl = hypot3(sx, sy, sz);
  }
  sx /= sl; sy /= sl; sz /= sl;
  const vx = sy * fz - sz * fy, vy = sz * fx - sx * fz, vz = sx * fy - sy * fx;
  out[0] = sx; out[1] = vx; out[2] = -fx; out[3] = 0;
  out[4] = sy; out[5] = vy; out[6] = -fy; out[7] = 0;
  out[8] = sz; out[9] = vz; out[10] = -fz; out[11] = 0;
  out[12] = -(sx * e[0] + sy * e[1] + sz * e[2]); out[13] = -(vx * e[0] + vy * e[1] + vz * e[2]); out[14] = fx * e[0] + fy * e[1] + fz * e[2]; out[15] = 1;
  return out;
}

/** 🧮️ Column-major perspective projection, clip `z` in -1..1 (gl-matrix `perspectiveNO`). */
export function perspectiveMatrix(fovY: number, aspect: number, near: number, far: number, out: Mat = new Array<number>(16).fill(0)): Mat {
  const f = 1 / Math.tan(fovY / 2), nf = 1 / (near - far);
  for (let i = 0; i < 16; i++) out[i] = 0;
  out[0] = f / aspect; out[5] = f; out[10] = (far + near) * nf; out[11] = -1; out[14] = 2 * far * near * nf;
  return out;
}

/** 🧮️ Column-major orthographic projection, clip `z` in -1..1 (gl-matrix `orthoNO`). */
export function orthographicMatrix(left: number, right: number, bottom: number, top: number, near: number, far: number, out: Mat = new Array<number>(16).fill(0)): Mat {
  const lr = 1 / (left - right), bt = 1 / (bottom - top), nf = 1 / (near - far);
  for (let i = 0; i < 16; i++) out[i] = 0;
  out[0] = -2 * lr; out[5] = -2 * bt; out[10] = 2 * nf; out[12] = (left + right) * lr; out[13] = (top + bottom) * bt; out[14] = (far + near) * nf; out[15] = 1;
  return out;
}

const persp = new Float64Array(16), ortho = new Float64Array(16);

/** 🧮️ The projection of `pose` for `aspect`: perspective, orthographic or, in flight, the element-wise blend of both. The orthographic extent is `orthoHeight` metres at the target. */
export function projectionMatrix(pose: CameraPose, aspect: number, out: Mat = new Array<number>(16).fill(0)): Mat {
  const b = pose.orthoBlend;
  const dist = hypot3(pose.target[0] - pose.eye[0], pose.target[1] - pose.eye[1], pose.target[2] - pose.eye[2]) || 1;
  if (b <= 1e-4) return perspectiveMatrix(pose.fovY, aspect, pose.near, pose.far, out);
  const hh = pose.orthoHeight / 2, hw = hh * aspect;
  orthographicMatrix(-hw, hw, -hh, hh, pose.near, pose.far, ortho);
  if (b >= 1 - 1e-4) {
    for (let i = 0; i < 16; i++) out[i] = ortho[i]!;
    return out;
  }
  const f = pose.orthoHeight / 2 / dist;
  perspectiveMatrix(2 * Math.atan(f), aspect, pose.near, pose.far, persp);
  for (let i = 0; i < 16; i++) out[i] = persp[i]! * (1 - b) + ortho[i]! * b;
  return out;
}

/** 🌀️ The orbit that reproduces `pose`: free orbit starts where the previous rig left the camera. */
export function orbitFromPose(pose: Pick<CameraPose, "eye" | "target">): OrbitState {
  const dx = pose.eye[0] - pose.target[0], dy = pose.eye[1] - pose.target[1], dz = pose.eye[2] - pose.target[2], d = hypot3(dx, dy, dz) || 1;
  return { target: [pose.target[0], pose.target[1], pose.target[2]], yaw: Math.atan2(dz, dx), pitch: clamp(Math.asin(clamp(dy / d, -1, 1)), 0.03, 1.5), distance: clamp(d, 3, 80) };
}

/** 🖱️ Drag: `dxPx`, `dyPx` of pointer travel in a viewport `heightPx` tall turn the orbit (one viewport height is half a turn). */
export function orbitRotate(s: OrbitState, dxPx: number, dyPx: number, heightPx: number): OrbitState {
  const k = Math.PI / Math.max(heightPx, 1);
  return { ...s, yaw: s.yaw + dxPx * k, pitch: clamp(s.pitch + dyPx * k, 0.03, 1.5) };
}

/** 🤏️ Pinch or wheel: `scale` above 1 zooms in. */
export const orbitZoom = (s: OrbitState, scale: number): OrbitState => ({ ...s, distance: clamp(s.distance / Math.max(scale, 1e-3), 3, 80) });

/** ✌️ Two-finger pan: moves the target along the camera's right and up by the pointer travel; the target stays over the court (plus a margin) and below 6 m. */
export function orbitPan(s: OrbitState, dxPx: number, dyPx: number, heightPx: number, court: CourtSpec = COURTS.indoor, fovY: number = fov(45)): OrbitState {
  const per = (2 * s.distance * Math.tan(fovY / 2)) / Math.max(heightPx, 1);
  const rx = Math.sin(s.yaw), rz = -Math.cos(s.yaw), fx = -Math.cos(s.yaw), fz = -Math.sin(s.yaw);
  const tx = s.target[0] + (-rx * dxPx + fx * dyPx) * per, tz = s.target[2] + (-rz * dxPx + fz * dyPx) * per;
  return { ...s, target: [clamp(tx, -court.lengthM, court.lengthM), s.target[1], clamp(tz, -court.widthM, court.widthM)] };
}

/** ⌨️ Keyboard control of the orbit for accessibility: arrows turn (shift pans), `+`/`=` and `-` zoom, `0` or `Home` resets; unknown keys return the same state. */
export function orbitKey(s: OrbitState, key: string, shift = false, court: CourtSpec = COURTS.indoor): OrbitState {
  const turn = 0.12, move = 40;
  if (shift) {
    if (key === "ArrowLeft") return orbitPan(s, move, 0, 800, court);
    if (key === "ArrowRight") return orbitPan(s, -move, 0, 800, court);
    if (key === "ArrowUp") return orbitPan(s, 0, move, 800, court);
    if (key === "ArrowDown") return orbitPan(s, 0, -move, 800, court);
  }
  switch (key) {
    case "ArrowLeft": return { ...s, yaw: s.yaw - turn };
    case "ArrowRight": return { ...s, yaw: s.yaw + turn };
    case "ArrowUp": return { ...s, pitch: clamp(s.pitch + turn, 0.03, 1.5) };
    case "ArrowDown": return { ...s, pitch: clamp(s.pitch - turn, 0.03, 1.5) };
    case "+": case "=": return orbitZoom(s, 1.15);
    case "-": case "_": return orbitZoom(s, 1 / 1.15);
    case "0": case "Home": return defaultOrbit(court);
    default: return s;
  }
}

/** 🏷️ The spoken name of a camera for assistive technology, as a translation key. */
export const rigKey = (kind: RigKind): string => `camera.${kind}`;
