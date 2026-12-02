/** 🎞️ Typed twin of `./🔣️.json` (`semio.volleyball.clips/v1`): the contract between the choreographer and the staffage player clips, derived from the assets and never written by hand.
 *
 * Frame of every number: the clip's own frame, metres, `forward` along the facing at the start of the clip, `height` above the floor, `left` to the left of the facing; the origin is the court point of the clip (the floor point the asset's root bone keeps for the length of the clip, 0.0 to 0.1 m behind the pelvis at t = 0). The pelvis moves away from it over the clip by `travel`; the choreographer places the figure at the court point plus the travel at every instant, so the planted feet stay planted and the ball anchor is at `court + anchor` at the contact time.
 *
 * @see ./🔣️.json — the normative schema
 * @see ../../🗂️catalog/🎞️clips/🧮️derived/🔣️.json — the derived contract of both player assets
 * @see ../../🗂️catalog/🎞️clips/🔗️aliases/🔣️.json — the authored aliases for techniques whose clip a player lacks
 * @see ../../🔨️modules/🎬️rally/📋️clips/🧮️derive/🟦️.ts — the derivation */
import type { Discipline } from "../🎬️timeline/🟦️.ts";

/** 📈️ A path sampled on the frame grid of the clip: `frames = ceil(durationS * hz) + 1` samples at `t = i * durationS / (frames - 1)`. */
export interface PathTrack {
  readonly forwardM: readonly number[];
  readonly leftM: readonly number[];
}

/** 🖐️ A ball anchor over time: forward, height and left of the anchor on the frame grid. */
export interface AnchorTrack extends PathTrack {
  readonly heightM: readonly number[];
}

/** 📍️ One position of an anchor. */
export interface AnchorPoint {
  readonly forwardM: number;
  readonly heightM: number;
  readonly leftM: number;
}

/** 🎞️ The contract of one staffage clip. Every time is seconds from the start of the clip. */
export interface ClipContract {
  readonly durationS: number;
  readonly loop: boolean;
  readonly releaseS?: number;
  readonly releaseAnchor?: string;
  readonly takeoffS?: number;
  readonly landingS?: number;
  readonly contactS?: number;
  readonly contactEndS?: number;
  readonly contactAnchor?: string;
  readonly contact?: AnchorPoint;
  readonly travel?: PathTrack;
  readonly release?: AnchorPoint;
  readonly hold?: AnchorTrack;
  readonly gait?: Gait;
}

/** 🏃️ The gait of a looping clip that runs in place: the velocity in the clip frame at which the court point has to move so that the standing foot rests on the floor (measured on the standing feet of the asset), its magnitude and the travel of one cycle. */
export interface Gait {
  readonly forwardMS: number;
  readonly leftMS: number;
  readonly speedMS: number;
  readonly strideM: number;
}

/** 🧍️ The contracts of the clips of one player asset. */
export interface PlayerClips {
  readonly asset: string;
  readonly clips: Readonly<Record<string, ClipContract>>;
}

/** 🎞️ The derived contract of both disciplines at the grid rate `hz`. */
export interface DerivedClips {
  readonly schema: "semio.volleyball.clips/v1";
  readonly hz: number;
  readonly players: Readonly<Record<Discipline, PlayerClips>>;
}

/** 🔗️ A technique clip a player does not have, played by another clip of that player, turned by `turnRad` about the vertical. */
export interface ClipAlias {
  readonly discipline: Discipline | "both";
  readonly clip: string;
  readonly use: string;
  readonly turnRad: number;
  readonly why: string;
}

/** 🔗️ The authored aliases. */
export interface ClipAliases {
  readonly schema: "semio.volleyball.clip-aliases/v1";
  readonly aliases: readonly ClipAlias[];
}
