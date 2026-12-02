/** 📋️ The contract between the choreographer and the staffage clips, read from the derived contract of the two player assets (`🗂️catalog/🎞️clips/🧮️derived/🔣️.json`, never typed in): how long each clip is, when inside it the ball is released, touched and the feet leave the floor, where the contact anchor is when the ball is touched and how the pelvis travels.
 *
 * The clip owns the body, the choreographer owns the court point: it keeps the court point of a clip still, places the figure at `court + travel(t)` (the clip is baked in place by the pelvis, see `../../../🧍️figures/🟦️.ts`) and the ball on `court + contact` at the contact time. A clip authored for one side (a dig) is played mirrored for the other: forward and height stay, left and the lateral travel change sign. Techniques a player has no clip for are played by an authored alias.
 * Technique data (speed, spin, contact kind) comes from the technique catalog; the clip of a technique is the `clip` field of its catalog row.
 *
 * @see ./🧮️derive/🟦️.ts — how the contract is derived from the assets
 * @see ../../../🗂️catalog/🎯️techniques/🔣️.json — the technique rows
 * @see ../../../🧬️schema/🎞️clips/🟦️.ts — the contract types
 * @see ../../../🧬️schema/🎬️timeline/🟦️.ts — the PlayerKey that carries `clip`, `clipTimeS` and `mirror` */
import aliasData from "../../../🗂️catalog/🎞️clips/🔗️aliases/🔣️.json" with { type: "json" };
import derivedData from "../../../🗂️catalog/🎞️clips/🧮️derived/🔣️.json" with { type: "json" };
import techniqueData from "../../../🗂️catalog/🎯️techniques/🔣️.json" with { type: "json" };
import type { ClipAliases, ClipContract, DerivedClips, PathTrack } from "../../../🧬️schema/🎞️clips/🟦️.ts";
import type { Discipline } from "../../../🧬️schema/🎬️timeline/🟦️.ts";
import type { Vec3 } from "../../📐️units/🟦️.ts";

/** 🎞️ The contract of one clip. */
export type { ClipContract };

/** 🎞️ The derived contract of both player assets. */
export const DERIVED: DerivedClips = derivedData as unknown as DerivedClips;
/** 🔗️ The authored aliases. */
export const ALIASES: ClipAliases = aliasData as unknown as ClipAliases;

/** ↔️ The smallest lateral reach in metres from which a clip is one-sided and may be mirrored. */
export const LATERAL_MIN_M = 0.3;

interface Range {
  readonly min: number;
  readonly max: number;
}
interface TechniqueRow {
  readonly id: string;
  readonly clip: string;
  readonly family: string;
  readonly contact: string;
  readonly discipline: readonly ("indoor" | "beach")[];
  readonly launch: { readonly speed: Range; readonly angle: Range; readonly spin: { readonly kind: string; readonly rate: Range; readonly axis: readonly number[] } };
  readonly contactHeight: Range;
}

/** 🎯️ The catalog techniques by id. */
export const TECHNIQUES: Readonly<Record<string, TechniqueRow>> = Object.fromEntries((techniqueData as unknown as { techniques: TechniqueRow[] }).techniques.map((t) => [t.id, t]));

const mid = (r: Range): number => (r.min + r.max) / 2;

/** 🔎️ The technique row, or an error naming the id. */
export const technique = (id: string): TechniqueRow => {
  const row = TECHNIQUES[id];
  if (!row) throw new RangeError(`unknown technique ${id}`);
  return row;
};

/** 🎬️ The clip a player plays for a technique: its id in the player's asset, the contract and the turn about the vertical the alias asks for. */
export interface Played {
  readonly id: string;
  readonly contract: ClipContract;
  readonly turnRad: number;
}

/** 🎞️ The contract of the clip `id` of the player of `discipline`, or an error naming it. */
export const contractOf = (discipline: Discipline, id: string): ClipContract => {
  const c = DERIVED.players[discipline].clips[id];
  if (!c) throw new RangeError(`the ${discipline} player has no clip ${id}`);
  return c;
};

/** 🏃️ The looping clip the player of `discipline` moves with at the velocity (`forwardMS`, `leftMS`) in its own frame, and the playback rate that makes its feet match that speed: of the gaits of the player (the looping clips with a `gait`) those within 20 degrees of the best heading match, and of them the one whose speed is nearest in ratio; the rate stays within 0.6 and 1.6. `null` when the player has no gait. */
export const locomotionOf = (discipline: Discipline, forwardMS: number, leftMS: number): { readonly clip: string; readonly rate: number } | null => {
  const speed = Math.hypot(forwardMS, leftMS);
  const gaits = Object.entries(DERIVED.players[discipline].clips).flatMap(([id, c]) => (c.gait ? [{ id, gait: c.gait, match: (c.gait.forwardMS * forwardMS + c.gait.leftMS * leftMS) / (c.gait.speedMS * speed) }] : []));
  if (gaits.length === 0 || speed === 0) return null;
  const best = Math.max(...gaits.map((g) => g.match)), near = gaits.filter((g) => Math.acos(Math.min(1, g.match)) - Math.acos(Math.min(1, best)) <= (20 * Math.PI) / 180);
  const pick = near.reduce((a, b) => (Math.abs(Math.log(b.gait.speedMS / speed)) < Math.abs(Math.log(a.gait.speedMS / speed)) ? b : a));
  return { clip: pick.id, rate: Math.min(1.6, Math.max(0.6, speed / pick.gait.speedMS)) };
};

/** 🎬️ The clip the player of `discipline` plays for technique `techniqueId`: the catalog clip when the player has it, else its alias. */
export const playedBy = (techniqueId: string, discipline: Discipline): Played => {
  const wanted = technique(techniqueId).clip;
  const own = DERIVED.players[discipline].clips[wanted];
  if (own) return { id: wanted, contract: own, turnRad: 0 };
  const alias = ALIASES.aliases.find((a) => a.clip === wanted && (a.discipline === discipline || a.discipline === "both"));
  if (!alias) throw new RangeError(`the ${discipline} player has no clip ${wanted} and no alias`);
  return { id: alias.use, contract: contractOf(discipline, alias.use), turnRad: alias.turnRad };
};

/** ↔️ Whether a clip reaches to one side so far that it is played mirrored for the other side. */
export const mirrorable = (c: ClipContract): boolean => c.contact !== undefined && Math.abs(c.contact.leftM) >= LATERAL_MIN_M;

/** 📏️ The height of the contact anchor above the floor of the clip a technique plays, in metres. */
export const reachOf = (techniqueId: string, discipline: Discipline): number => playedBy(techniqueId, discipline).contract.contact!.heightM;

/** 🧭️ The world offset of a clip-frame point `(forward, left)` for a figure that faces `facingRad`: forward along the heading `(cos, sin)`, left along `(sin, -cos)`, left negated when `mirror`. */
export const offsetOf = (forwardM: number, leftM: number, facingRad: number, mirror: boolean): { readonly x: number; readonly z: number } => {
  const l = mirror ? -leftM : leftM;
  return { x: Math.cos(facingRad) * forwardM + Math.sin(facingRad) * l, z: Math.sin(facingRad) * forwardM - Math.cos(facingRad) * l };
};

/** 📍️ The ball position at the contact time of a clip played from the court point `court` facing `facingRad`. */
export const contactAt = (court: Vec3, facingRad: number, c: ClipContract, mirror = false): Vec3 => {
  const p = c.contact!, o = offsetOf(p.forwardM, p.leftM, facingRad, mirror);
  return { x: court.x + o.x, y: p.heightM, z: court.z + o.z };
};

/** 📍️ The court point of a clip whose contact lands on `at`: the inverse of {@link contactAt} on the floor. */
export const courtFor = (at: Vec3, facingRad: number, c: ClipContract, mirror = false): Vec3 => {
  const p = c.contact!, o = offsetOf(p.forwardM, p.leftM, facingRad, mirror);
  return { x: at.x - o.x, y: 0, z: at.z - o.z };
};

/** 📍️ The contact anchor of a figure whose court point is `court` while it plays `techniqueId` in `discipline` facing `facingRad` (`turnRad` of an alias is included in the facing the caller passes). */
export const contactAnchor = (court: Vec3, facingRad: number, techniqueId: string, discipline: Discipline, mirror = false): Vec3 => contactAt(court, facingRad, playedBy(techniqueId, discipline).contract, mirror);

/** 📍️ The court point under a contact: the inverse of {@link contactAnchor}. */
export const rootFor = (at: Vec3, facingRad: number, techniqueId: string, discipline: Discipline, mirror = false): Vec3 => courtFor(at, facingRad, playedBy(techniqueId, discipline).contract, mirror);

const sample = (values: readonly number[], t: number, durationS: number): number => {
  const f = Math.min(Math.max(t / durationS, 0), 1) * (values.length - 1), i = Math.min(Math.floor(f), values.length - 2), u = f - i;
  const a = values[i]!, b = values[i + 1]!, delta = b - a;
  const startSlope = i === 0 ? 0 : (b - values[i - 1]!) / 2;
  const endSlope = i + 2 === values.length ? 0 : (values[i + 2]! - a) / 2;
  return a + u * (startSlope + u * (3 * delta - 2 * startSlope - endSlope + u * (startSlope + endSlope - 2 * delta)));
};

/** 📍️ The ball position at the contact time of a figure seen at `position` (court point plus travel) at clip time `clipTimeS`: how a test or a renderer finds the anchor from a timeline key. */
export const contactFromPosition = (position: Vec3, facingRad: number, c: ClipContract, clipTimeS: number, mirror = false): Vec3 => {
  const v = travelAt(c, clipTimeS, mirror), o = offsetOf(v.forwardM, v.leftM, facingRad, false);
  return contactAt({ x: position.x - o.x, y: 0, z: position.z - o.z }, facingRad, c, mirror);
};

/** ⏱️ Seconds the body needs after the ball left it (or the feet landed) before the next act may start. */
export const RECOVER_S = 0.2;
const SETTLED_MPS = 0.25;

/** ⏱️ The seconds of a clip that are played: until the feet have landed or the ball has left the hands (`RECOVER_S` later) and the pelvis has come to rest (below 0.25 m/s); the rest of the clip is a slow recovery the next act does not wait for. */
export const playedS = (c: ClipContract): number => {
  const anchor = (c.landingS ?? c.contactEndS ?? c.contactS ?? c.durationS) + RECOVER_S;
  if (!c.travel) return Math.min(c.durationS, anchor);
  const f = c.travel.forwardM, l = c.travel.leftM, n = f.length, dt = c.durationS / (n - 1);
  let i = n - 1;
  while (i > 1 && Math.hypot(f[i]! - f[i - 1]!, l[i]! - l[i - 1]!) / dt <= SETTLED_MPS) i--;
  return Math.min(c.durationS, Math.max(anchor, i * dt));
};

/** 🏃️ The travel of the pelvis at clip time `t`: forward and left, with cubic Hermite interpolation through the sampled frames and centred tangents shared by neighbouring intervals, zero for a clip without travel. */
export const travelAt = (c: ClipContract, t: number, mirror = false): { readonly forwardM: number; readonly leftM: number } => {
  const p: PathTrack | undefined = c.travel;
  if (!p) return { forwardM: 0, leftM: 0 };
  const l = sample(p.leftM, t, c.durationS);
  return { forwardM: sample(p.forwardM, t, c.durationS), leftM: mirror ? -l : l };
};

/** 📍️ The figure position (court point plus pelvis travel) at clip time `t`. */
export const positionAt = (court: Vec3, facingRad: number, c: ClipContract, t: number, mirror = false): Vec3 => {
  const v = travelAt(c, t, mirror), o = offsetOf(v.forwardM, v.leftM, facingRad, false);
  return { x: court.x + o.x, y: 0, z: court.z + o.z };
};

/** ✋️ The release anchor (the ball holding hand of a serve) at clip time `t` up to the release, relative to the court point of the clip, as a world position. */
export const holdAt = (court: Vec3, facingRad: number, c: ClipContract, t: number, mirror = false): Vec3 => {
  const h = c.hold!, tt = Math.min(Math.max(t, 0), c.releaseS!), step = c.durationS / (Math.max(2, Math.ceil(c.durationS * DERIVED.hz) + 1) - 1);
  const f = tt / step, i = Math.min(Math.floor(f), h.forwardM.length - 1), j = Math.min(i + 1, h.forwardM.length - 1), u = f - i;
  const mix = (a: readonly number[]): number => a[i]! + (a[j]! - a[i]!) * u;
  const o = offsetOf(mix(h.forwardM), mix(h.leftM), facingRad, mirror);
  return { x: court.x + o.x, y: mix(h.heightM), z: court.z + o.z };
};

/** 🚀️ The nominal launch of a technique: the middle of the speed range in m/s, the elevation in radians and the spin rate in rad/s, with the spin axis for a ball that travels towards `+x`. */
export const nominalLaunch = (id: string): { readonly speed: number; readonly angleRad: number; readonly spinRate: number; readonly spinAxis: Vec3 } => {
  const l = technique(id).launch;
  const [x, y, z] = l.spin.axis as [number, number, number];
  return { speed: mid(l.speed), angleRad: (mid(l.angle) * Math.PI) / 180, spinRate: mid(l.spin.rate), spinAxis: { x, y, z } };
};
