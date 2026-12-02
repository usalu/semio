/** 🎬️ Typed twin of `./🔣️.json` (`semio.volleyball.timeline/v1`): the Timeline the rally choreographer writes and the Snapshot every renderer and camera reads.
 *
 * Frame: metres, origin at the court centre on the floor, `x` towards the opponent (net at `x = 0`, our side `x < 0`), `y` up, `z` to the right of a player on our side who faces the net. Yaw `0` faces `+x`, positive yaw turns towards `+z`: heading `(cos yaw, 0, sin yaw)`.
 * Staffage figures live in their own frame (`x` ahead, `y` up, `z` left); `../../🔨️modules/🧍️figures/🟦️.ts` owns the one documented transform between the two.
 *
 * @see ./🔣️.json — the normative schema
 * @see ../../🔨️modules/🎞️snapshot/🟦️.ts — `sampleTimeline`: Timeline + time → Snapshot
 */

/** 🧭️ A point or vector in the volleyball frame. */
export interface Vec3 {
  readonly x: number;
  readonly y: number;
  readonly z: number;
}

/** 🏟️ Indoor or beach. */
export type Discipline = "indoor" | "beach";
/** 🪪️ A lowercase kebab id. */
export type Slug = string;
/** 🌐️ A translation key. */
export type Key = string;
/** 🎽️ The side a player belongs to. */
export type Team = "home" | "away";
/** ✨️ How strongly a player is emphasised. */
export type Highlight = "none" | "selected" | "related";

/** 🔑️ One key of a player track. */
export interface PlayerKey {
  readonly timeS: number;
  readonly position: Vec3;
  readonly facingRad: number;
  readonly clip: Slug;
  readonly clipTimeS: number;
  readonly clipRate?: number;
  readonly mirror?: boolean;
  readonly blendS?: number;
  readonly highlight?: Highlight;
}

/** 👤️ The keyed track of one player. */
export interface PlayerTrack {
  readonly id: Slug;
  readonly team: Team;
  readonly role: Slug;
  readonly number?: number;
  readonly nameKey?: Key;
  readonly keys: readonly PlayerKey[];
}

/** 🔑️ One key of the ball track. */
export interface BallKey {
  readonly timeS: number;
  readonly position: Vec3;
  readonly velocity?: Vec3;
  readonly angularVelocity: Vec3;
  readonly visible?: boolean;
}

/** 🏐️ The keyed track of the ball. */
export interface BallTrack {
  readonly keys: readonly BallKey[];
  readonly radiusM?: number;
}

/** 📍️ A floor or air marker. */
export interface Marker {
  readonly id: Slug;
  readonly kind: "target" | "serve-spot" | "landing" | "note";
  readonly position: Vec3;
  readonly playerId?: Slug;
  readonly labelKey?: Key;
  readonly fromS?: number;
  readonly toS?: number;
}

/** ➡️ A polyline arrow: a player's path or a ball preview. */
export interface Arrow {
  readonly id: Slug;
  readonly kind: "movement" | "ball" | "overlap";
  readonly points: readonly Vec3[];
  readonly playerId?: Slug;
  readonly labelKey?: Key;
  readonly fromS?: number;
  readonly toS?: number;
}

/** 📏️ A helper line of the overlap rule. */
export interface Guide {
  readonly id: Slug;
  readonly kind: "overlap-row" | "overlap-column" | "line";
  readonly from: Vec3;
  readonly to: Vec3;
  readonly status: "ok" | "fault" | "info";
  readonly playerIds?: readonly Slug[];
  readonly labelKey?: Key;
  readonly fromS?: number;
  readonly toS?: number;
}

/** 💬️ A caption that starts at a time. */
export interface Caption {
  readonly timeS: number;
  readonly key: Key;
  readonly args?: Readonly<Record<string, string | number>>;
}

/** 🎬️ The whole choreography of a rally. */
export interface Timeline {
  readonly schema: "semio.volleyball.timeline/v1";
  readonly discipline: Discipline;
  readonly durationS: number;
  readonly players: readonly PlayerTrack[];
  readonly ball: BallTrack;
  readonly markers?: readonly Marker[];
  readonly arrows?: readonly Arrow[];
  readonly guides?: readonly Guide[];
  readonly events?: readonly Caption[];
}

/** 🔀️ The outgoing clip of a crossfade. */
export interface ClipBlend {
  readonly clip: Slug;
  readonly clipTimeS: number;
  readonly mirror: boolean;
  readonly weight: number;
}

/** 👤️ One player at one instant. */
export interface PlayerState {
  readonly id: Slug;
  readonly team: Team;
  readonly role: Slug;
  readonly number?: number;
  readonly nameKey?: Key;
  readonly position: Vec3;
  readonly facingRad: number;
  readonly clip: Slug;
  readonly clipTimeS: number;
  readonly mirror: boolean;
  readonly blend?: ClipBlend;
  readonly highlight: Highlight;
}

/** 🏐️ The ball at one instant; `trail` is newest first. */
export interface BallState {
  readonly position: Vec3;
  /** 🌀️ Unit quaternion [x, y, z, w] from the resting ball to its current world orientation. */
  readonly orientation: readonly [number, number, number, number];
  readonly angularVelocity: Vec3;
  readonly visible: boolean;
  readonly radiusM?: number;
  readonly trail: readonly Vec3[];
}

/** 📸️ One instant of a Timeline: everything a renderer or a camera needs. */
export interface Snapshot {
  readonly timeS: number;
  readonly discipline: Discipline;
  readonly selectedId: Slug | null;
  readonly players: readonly PlayerState[];
  readonly ball: BallState;
  readonly markers: readonly Marker[];
  readonly arrows: readonly Arrow[];
  readonly guides: readonly Guide[];
}

/** 🔖️ The schema id of a Timeline. */
export const TIMELINE_SCHEMA = "semio.volleyball.timeline/v1" as const;

const finite = (v: Vec3 | undefined): boolean => v !== undefined && Number.isFinite(v.x) && Number.isFinite(v.y) && Number.isFinite(v.z);

/** ✅️ The findings of a Timeline against the invariants the JSON schema cannot state (sorted keys, finite numbers, unique ids); empty when valid. */
export function timelineIssues(t: Timeline): readonly string[] {
  const out: string[] = [];
  if (t.schema !== TIMELINE_SCHEMA) out.push(`schema: ${String(t.schema)}`);
  const ids = new Set<string>();
  for (const p of t.players) {
    if (ids.has(p.id)) out.push(`player ${p.id}: duplicate id`);
    ids.add(p.id);
    if (p.keys.length === 0) out.push(`player ${p.id}: no keys`);
    p.keys.forEach((k, i) => {
      if (!finite(k.position) || !Number.isFinite(k.facingRad) || !Number.isFinite(k.timeS) || !Number.isFinite(k.clipTimeS)) out.push(`player ${p.id} key ${i}: not finite`);
      if (i > 0 && k.timeS < p.keys[i - 1]!.timeS) out.push(`player ${p.id} key ${i}: unsorted`);
    });
  }
  if (t.ball.keys.length === 0) out.push("ball: no keys");
  t.ball.keys.forEach((k, i) => {
    if (!finite(k.position) || !finite(k.angularVelocity) || !Number.isFinite(k.timeS)) out.push(`ball key ${i}: not finite`);
    if (i > 0 && k.timeS < t.ball.keys[i - 1]!.timeS) out.push(`ball key ${i}: unsorted`);
  });
  return out;
}
