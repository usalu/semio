/** 🎥️ The paper window of a clip, measured once over its motion in coordinates relative to the world origin. */
import type { Asset, DepictionOptions, EvaluationQuery, Styling } from "@teaching/staffage";
import { frameTimes } from "../../../../../🔨️modules/🧊️volume/🎞️clips/🟦️.ts";
import { mmPerMetre } from "../../../../../🔨️modules/📐️units/🟦️.ts";
import { axonometricCamera } from "../../../../../🔨️modules/🎨️depiction/🔭️views/🟦️.ts";
import { flowFrameOf, unionFrame } from "../../🌊️flow/🟦️.ts";
import { evaluateState, extentOf, sceneExtent, sceneOf, type SceneFrame } from "../🟦️.ts";
import { textEpoch } from "../🔤️text/🟦️.ts";

const windows = new WeakMap<Asset, Map<string, SceneFrame>>();

/** 🎞️ Samples across one playback period, including its endpoint and authored changes. */
export function framingQueries(asset: Asset, query: Extract<EvaluationQuery, { kind: "clip" }>): readonly EvaluationQuery[] {
  const clip = asset.clips.find(candidate => candidate.id === query.clip);
  if (clip === undefined) return [query];
  const times = new Set(frameTimes(clip, Math.min(clip.fps, 120 / clip.durationS)));
  for (const { t } of [...clip.keys, ...clip.events, ...clip.tracks.flatMap(track => track.keys)]) times.add(t);
  for (const { fromS, toS } of [...clip.contacts, ...clip.phases]) {
    times.add(fromS);
    times.add(toS);
  }
  return [...times].sort((a, b) => a - b).map(timeS => ({ ...query, timeS }));
}

/** 🪟️ One window for playback and scrubbing, independent of the current time and viewport dimensions. */
export function clipWindow(asset: Asset, query: EvaluationQuery, options: DepictionOptions, styling?: Styling, flowing = false): SceneFrame | undefined {
  if (query.kind !== "clip") return undefined;
  let cache = windows.get(asset);
  if (cache === undefined) windows.set(asset, (cache = new Map()));
  const key = JSON.stringify([query.clip, query.space, options, styling?.style.id, flowing, textEpoch()]);
  const known = cache.get(key);
  if (known !== undefined) return known;
  let window: SceneFrame | undefined;
  for (const at of framingQueries(asset, query)) {
    const bounds = windowAt(asset, at, options, styling, flowing, true);
    window = window === undefined ? bounds : unionFrame(window, bounds);
  }
  if (window !== undefined) {
    cache.set(key, window);
    if (cache.size > 64) cache.delete(cache.keys().next().value!);
  }
  return window;
}

/** 🖼️ The paper window of a selected pose or clip. */
export function drawingWindow(asset: Asset, query: EvaluationQuery, options: DepictionOptions, styling?: Styling, flowing = false): SceneFrame {
  return clipWindow(asset, query, options, styling, flowing) ?? windowAt(asset, query, options, styling, flowing, false);
}

function windowAt(asset: Asset, query: EvaluationQuery, options: DepictionOptions, styling: Styling | undefined, flowing: boolean, framing: boolean): SceneFrame {
  const state = evaluateState(asset, query, options.representation, styling);
  const extent = framing ? extentOf(state, options) : sceneExtent(sceneOf(state, options));
  if (!flowing) return extent;
  const camera = options.viewpoint === "axonometric" ? axonometricCamera(options.axonometric) : undefined;
  return unionFrame(extent, flowFrameOf(state, options.viewpoint, mmPerMetre(options.scale), camera));
}
