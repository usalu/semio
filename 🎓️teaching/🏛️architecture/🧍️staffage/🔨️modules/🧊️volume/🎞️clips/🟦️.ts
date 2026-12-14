/** 🎞️ Clip sampling into animation tracks: the clip is evaluated by `evaluate` at its own fps (root motion, looping, respiration and events included) and every moving property streams, frame by frame, into the key reduction of the kernel (`trackSink`), so that no frame is kept and a property becomes a track of the node or material it drives with keys only where linear interpolation would miss.
 *
 * Sampling times are `k / fps` for `k = 0 … ⌈duration · fps⌉`, the last one clamped to the duration, so the closing key of a looping clip is on the absolute timeline (a planted root has advanced by one cycle there). The reduction measures rotations as angles on the short way (`q` and `-q` are one rotation); a track whose every sample equals the value the node or material already has is omitted, except the translation of the rig root, which is always written so that a clip that moves nothing still has its duration (an animation without a track is not an animation in glTF or FBX).
 *
 * @see ../../🧮️evaluation/🟦️.ts — `evaluate`
 */
import type { Clip, Slug } from "../../../🧬️schema/🟦️.ts";
import { tabulate, trackSink, type Animation, type TimedTrack, type TrackSink } from "../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import type { Triple, Quat } from "../🧭️frame/🟦️.ts";

/** ⏱️ The sampling times of a clip in seconds: `k / fps` up to the duration, the duration included. */
export function frameTimes(clip: Pick<Clip, "durationS" | "fps">, fps = clip.fps): number[] {
  const count = Math.ceil(clip.durationS * fps - 1e-9);
  const times: number[] = [];
  for (let k = 0; k < count; k++) times.push(k / fps);
  times.push(clip.durationS);
  return times;
}

/** 📌️ The events of a clip as model events: `<kind>` or `<kind>-<target>`. */
export function eventsOf(clip: Pick<Clip, "events">): { readonly t: number; readonly id: Slug }[] {
  return clip.events.map((e) => ({ t: e.t, id: e.target === undefined ? e.kind : `${e.kind}-${e.target}` }));
}

/** 🧩️ The full local transform of a node at one instant. */
export type Local = { readonly translation: Triple; readonly rotation: Quat; readonly scale: Triple };

/** 🚰️ The streaming tracks of one node: the samples of `paths` go in per frame, the tracks that left `base` come out; `keep` names the paths written even when they never move. */
export type NodeSink = {
  push(timeS: number, local: Partial<Local>): void;
  finish(cycleTranslation?: Triple): TimedTrack[];
  readonly sinks: ReadonlyMap<"translation" | "rotation" | "scale", TrackSink>;
};

/** 🎬️ A {@link NodeSink} of one node against the transform it already has (`base`). */
export function nodeSink(node: Slug, base: Local, paths: readonly ("translation" | "rotation" | "scale")[], keep: readonly ("translation" | "rotation" | "scale")[] = []): NodeSink {
  const sinks = new Map(paths.map((path) => [path, trackSink({ target: { node, path }, baseline: base[path], keep: keep.includes(path) })] as const));
  return {
    sinks,
    push(timeS, local) {
      for (const [path, sink] of sinks) sink.push(timeS, local[path]!);
    },
    finish(cycleTranslation) {
      return paths.flatMap((path) => {
        const track = sinks.get(path)!.finish(path === "translation" ? cycleTranslation : undefined);
        return track === null ? [] : [track];
      });
    },
  };
}

/** 🎨️ A {@link TrackSink} of the base colour of a material against its static colour. */
export const colourSink = (material: Slug, base: readonly number[]): TrackSink => trackSink({ target: { material, path: "baseColor" }, baseline: base });

/** 🏷️ An animation of a clip from its tracks: the time table is the union of their key times. */
export function animationOf(clip: Pick<Clip, "id" | "title" | "durationS" | "loop" | "events">, tracks: readonly TimedTrack[]): Animation {
  return tabulate({ id: clip.id, title: clip.title, durationS: clip.durationS, loop: clip.loop, events: eventsOf(clip) }, tracks);
}
