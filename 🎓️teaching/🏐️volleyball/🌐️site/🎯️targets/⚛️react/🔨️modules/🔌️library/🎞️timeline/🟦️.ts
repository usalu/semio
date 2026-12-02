/** 🎞️ The timeline vocabulary of the site: the Timeline and Snapshot every stage draws, the sampler, the top-down SVG board and the seven camera rigs, re-exported from the library through this one door.
 * @see ../../../../../../🧬️schema/🎬️timeline/🟦️.ts — the contract
 * @see ../../../../../../🔨️modules/🎞️snapshot/🟦️.ts — the sampler
 * @see ../../../../../../🔨️modules/🖼️scene2d/🟦️.ts — the board
 * @see ../../../../../../🔨️modules/🎥️camera/🟦️.ts — the rigs */
export type { Arrow, BallState, Caption, Guide, Highlight, Marker, PlayerState, PlayerTrack, Snapshot, Timeline } from "../../../../../../🧬️schema/🎬️timeline/🟦️.ts";
export { sampleTimeline } from "../../../../../../🔨️modules/🎞️snapshot/🟦️.ts";
export { renderSceneSvg, zoneCentres, type Scene2dTexts } from "../../../../../../🔨️modules/🖼️scene2d/🟦️.ts";
export { COURTS as CAMERA_COURTS, RIGS, type CourtSpec, type RigKind } from "../../../../../../🔨️modules/🎥️camera/🟦️.ts";
import type { Timeline } from "../../../../../../🧬️schema/🎬️timeline/🟦️.ts";

/** 🤝️ The times at which the ball is touched: the captions of the timeline when it has them, else the keys of the ball track where its velocity changes; the step buttons jump between them. */
export function contactTimes(timeline: Timeline): readonly number[] {
  const captions = (timeline.events ?? []).map((event) => event.timeS);
  const times = captions.length > 0 ? captions : timeline.ball.keys.map((key) => key.timeS);
  return [...new Set(times.map((time) => Math.round(time * 1000) / 1000))].sort((a, b) => a - b).filter((time) => time <= timeline.durationS);
}
