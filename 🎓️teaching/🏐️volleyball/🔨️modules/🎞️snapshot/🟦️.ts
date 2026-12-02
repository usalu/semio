/** 🎞️ `sampleTimeline`: a keyed {@link Timeline} at one time becomes the {@link Snapshot} every renderer draws.
 *
 * Players: position linear, facing along the shortest arc, clip stepped at its key with a smoothstep crossfade from the previous clip over `blendS` and a clip time that advances with `clipRate`. Ball: cubic Hermite where both neighbouring keys carry a velocity, linear otherwise; two keys at one time are a contact (a jump the trail never crosses). Markers, arrows and guides show between `fromS` and `toS`.
 * Deterministic and independent of any earlier call: scrubbing backwards gives the same snapshot as playing forwards.
 *
 * @see ../../🧬️schema/🎬️timeline/🟦️.ts */
import type { BallKey, Highlight, PlayerKey, PlayerState, Snapshot, Timeline, Vec3 } from "../../🧬️schema/🎬️timeline/🟦️.ts";

/** ⚙️ How to sample: the selected player and the trail (`trailCount` points `trailStepS` apart, 0 for none). */
export interface SampleOptions {
  readonly selectedId?: string | null;
  readonly trailCount?: number;
  readonly trailStepS?: number;
}

/** 🔎️ The index of the last key with `timeS <= t` (the first key when `t` precedes all). */
export function locate(keys: readonly { readonly timeS: number }[], t: number): number {
  let lo = 0, hi = keys.length - 1;
  if (t < keys[0]!.timeS) return 0;
  while (lo < hi) {
    const mid = (lo + hi + 1) >> 1;
    if (keys[mid]!.timeS <= t) lo = mid;
    else hi = mid - 1;
  }
  return lo;
}

const lerp = (a: number, b: number, u: number): number => a + (b - a) * u;
const mix = (a: Vec3, b: Vec3, u: number): Vec3 => ({ x: lerp(a.x, b.x, u), y: lerp(a.y, b.y, u), z: lerp(a.z, b.z, u) });
const smooth = (u: number): number => u * u * (3 - 2 * u);

type Orientation = Snapshot["ball"]["orientation"];
const rest: Orientation = [0, 0, 0, 1];
const spinPrefixes = new WeakMap<readonly BallKey[], Orientation[]>();

function rotateWorld(q: Orientation, x: number, y: number, z: number): Orientation {
  const angle = Math.hypot(x, y, z);
  if (!angle) return q;
  const s = Math.sin(angle / 2) / angle, w = Math.cos(angle / 2);
  x *= s; y *= s; z *= s;
  const [a, b, c, d] = q;
  const qx = w * a + x * d + y * c - z * b, qy = w * b - x * c + y * d + z * a;
  const qz = w * c + x * b - y * a + z * d, qw = w * d - x * a - y * b - z * c;
  const norm = Math.hypot(qx, qy, qz, qw);
  return [qx / norm, qy / norm, qz / norm, qw / norm];
}

/** 🌪️ Fourth-order Magnus step for linearly varying world spin. Parallel endpoint axes commute and integrate exactly. */
function integrateSpin(q: Orientation, a: Vec3, b: Vec3, dt: number): Orientation {
  if (dt <= 0) return q;
  const cx = a.y * b.z - a.z * b.y, cy = a.z * b.x - a.x * b.z, cz = a.x * b.y - a.y * b.x;
  if (cx === 0 && cy === 0 && cz === 0) return rotateWorld(q, (a.x + b.x) * dt / 2, (a.y + b.y) * dt / 2, (a.z + b.z) * dt / 2);
  const maxSpeed = Math.max(Math.hypot(a.x, a.y, a.z), Math.hypot(b.x, b.y, b.z));
  const n = Math.max(1, Math.ceil(maxSpeed * dt / 0.1)), h = dt / n, correction = h * h / (12 * n);
  for (let j = 0; j < n; j++) {
    const mid = (j + 0.5) / n;
    q = rotateWorld(q, lerp(a.x, b.x, mid) * h - cx * correction, lerp(a.y, b.y, mid) * h - cy * correction, lerp(a.z, b.z, mid) * h - cz * correction);
  }
  return q;
}

function orientationAt(keys: readonly BallKey[], i: number, timeS: number, omega: Vec3): Orientation {
  let prefix = spinPrefixes.get(keys);
  if (!prefix) { prefix = [rest]; spinPrefixes.set(keys, prefix); }
  while (prefix.length <= i) {
    const j = prefix.length, a = keys[j - 1]!, b = keys[j]!;
    prefix.push(integrateSpin(prefix[j - 1]!, a.angularVelocity, b.angularVelocity, b.timeS - a.timeS));
  }
  const key = keys[i]!;
  return integrateSpin(prefix[i]!, key.angularVelocity, omega, timeS - key.timeS);
}

/** 🧭️ The angle between two yaws along the shortest arc, in `(-pi, pi]`. */
export const arc = (from: number, to: number): number => {
  const d = (to - from) % (2 * Math.PI);
  return d > Math.PI ? d - 2 * Math.PI : d <= -Math.PI ? d + 2 * Math.PI : d;
};

function playerAt(track: Timeline["players"][number], t: number, selectedId: string | null): PlayerState {
  const keys = track.keys, i = locate(keys, t), a = keys[i]!, b = keys[Math.min(i + 1, keys.length - 1)]!;
  const span = b.timeS - a.timeS, u = span > 0 && t > a.timeS ? Math.min((t - a.timeS) / span, 1) : 0;
  const rate = a.clipRate ?? 1;
  let blend: PlayerState["blend"];
  if (i > 0) {
    const prev = keys[i - 1]!, w = a.blendS ?? 0.15;
    if (prev.clip !== a.clip && w > 0 && t - a.timeS < w) blend = { clip: prev.clip, clipTimeS: prev.clipTimeS + (t - prev.timeS) * (prev.clipRate ?? 1), mirror: prev.mirror ?? false, weight: 1 - smooth(Math.max(0, (t - a.timeS) / w)) };
  }
  const highlight: Highlight = track.id === selectedId ? "selected" : (a as PlayerKey).highlight ?? "none";
  return {
    id: track.id, team: track.team, role: track.role, ...(track.number === undefined ? {} : { number: track.number }), ...(track.nameKey === undefined ? {} : { nameKey: track.nameKey }),
    position: mix(a.position, b.position, u), facingRad: a.facingRad + arc(a.facingRad, b.facingRad) * u, clip: a.clip, clipTimeS: a.clipTimeS + Math.max(0, t - a.timeS) * rate, mirror: a.mirror ?? false, ...(blend ? { blend } : {}), highlight,
  };
}

function hermite(a: BallKey, b: BallKey, u: number): Vec3 {
  const h = b.timeS - a.timeS, u2 = u * u, u3 = u2 * u, h00 = 2 * u3 - 3 * u2 + 1, h10 = u3 - 2 * u2 + u, h01 = -2 * u3 + 3 * u2, h11 = u3 - u2;
  const c = (p0: number, p1: number, m0: number, m1: number): number => h00 * p0 + h10 * h * m0 + h01 * p1 + h11 * h * m1;
  return { x: c(a.position.x, b.position.x, a.velocity!.x, b.velocity!.x), y: c(a.position.y, b.position.y, a.velocity!.y, b.velocity!.y), z: c(a.position.z, b.position.z, a.velocity!.z, b.velocity!.z) };
}

/** 🏐️ The ball position at `t` along its keys. */
export function ballPositionAt(keys: readonly BallKey[], t: number): Vec3 {
  const i = locate(keys, t), a = keys[i]!, b = keys[Math.min(i + 1, keys.length - 1)]!, span = b.timeS - a.timeS;
  if (span <= 0 || t <= a.timeS) return a.position;
  const u = Math.min((t - a.timeS) / span, 1);
  return a.velocity && b.velocity ? hermite(a, b, u) : mix(a.position, b.position, u);
}

const within = (item: { readonly fromS?: number; readonly toS?: number }, t: number): boolean => (item.fromS === undefined || t >= item.fromS) && (item.toS === undefined || t <= item.toS);

/** 📸️ The snapshot of `timeline` at `timeS`. */
export function sampleTimeline(timeline: Timeline, timeS: number, options: SampleOptions = {}): Snapshot {
  const selectedId = options.selectedId ?? null, keys = timeline.ball.keys, i = locate(keys, timeS), a = keys[i]!, b = keys[Math.min(i + 1, keys.length - 1)]!;
  const span = b.timeS - a.timeS, u = span > 0 && timeS > a.timeS ? Math.min((timeS - a.timeS) / span, 1) : 0;
  const angularVelocity = mix(a.angularVelocity, b.angularVelocity, u);
  let cut = keys[0]!.timeS;
  for (let j = i; j > 0; j--) if (keys[j]!.timeS === keys[j - 1]!.timeS) { cut = keys[j]!.timeS; break; }
  const trail: Vec3[] = [], n = options.trailCount ?? 0, step = options.trailStepS ?? 1 / 30;
  for (let k = 1; k <= n; k++) {
    const at = timeS - k * step;
    if (at < cut) break;
    trail.push(ballPositionAt(keys, at));
  }
  return {
    timeS, discipline: timeline.discipline, selectedId,
    players: timeline.players.map((p) => playerAt(p, timeS, selectedId)),
    ball: { position: ballPositionAt(keys, timeS), angularVelocity, orientation: orientationAt(keys, i, timeS, angularVelocity), visible: a.visible ?? true, ...(timeline.ball.radiusM === undefined ? {} : { radiusM: timeline.ball.radiusM }), trail },
    markers: (timeline.markers ?? []).filter((m) => within(m, timeS)),
    arrows: (timeline.arrows ?? []).filter((m) => within(m, timeS)),
    guides: (timeline.guides ?? []).filter((m) => within(m, timeS)),
  };
}
