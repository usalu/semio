import type { Asset, DepictionOptions, DrawingScene, EvaluationQuery, Styling } from "@teaching/staffage";
import { unpackAsset, type PackedAsset } from "../../📚️catalog/🗜️payload/🟦️.ts";
import { evaluateState, inlineSvg, sceneOf, statePoints } from "../🟦️.ts";
import { clipWindow } from "../🎥️framing/🟦️.ts";
import type { Season } from "../../../../../🧬️schema/🍂️season/🟦️.ts";
import type { SeasonState } from "../../../../../🔨️modules/🍂️season/🟦️.ts";

/** 🎞️ Display data sent back from the drawing worker; `points` is what the drawn instant weighs ({@link statePoints}). */
export type Drawing = Pick<DrawingScene, "widthMm" | "heightMm"> & Pick<DrawingScene["metadata"], "origin" | "mmPerMetre" | "fidelity"> & { readonly markup: string; readonly rootM: number; readonly points: number };

function drawingQueryOf(asset: Asset, query: EvaluationQuery, options: DepictionOptions): EvaluationQuery {
  if (query.kind !== "clip" || !(options.view.endsWith("-line") || options.view.endsWith("-solid"))) return query;
  const clip = asset.clips.find(candidate => candidate.id === query.clip);
  if (!clip?.loop || clip.durationS <= 0) return query;
  const nanosPerSecond = 1e9;
  const duration = Math.round(clip.durationS * nanosPerSecond);
  const time = Math.round((query.timeS % clip.durationS) * nanosPerSecond);
  return duration > 0 ? { ...query, timeS: ((time % duration) + duration) % duration / nanosPerSecond } : query;
}

/** 🖌️ Draws one instant using the shared scene and SVG pipeline. */
export function drawFigure(asset: Asset, options: DepictionOptions, query: EvaluationQuery, wrapLoops = false, styling?: Styling): Drawing {
  const state = evaluateState(asset, wrapLoops ? drawingQueryOf(asset, query, options) : query, options.representation, styling);
  const scene = sceneOf(state, options);
  const { origin, mmPerMetre, fidelity } = scene.metadata;
  const rootM = options.viewpoint === "front" ? 0 : state.bones[asset.rig.root]?.origin.x ?? 0;
  return { widthMm: scene.widthMm, heightMm: scene.heightMm, origin, mmPerMetre, fidelity, markup: inlineSvg(scene, wrapLoops ? undefined : clipWindow(asset, query, options)), rootM, points: statePoints(state) };
}

/** 📬️ The drawing request protocol, independent of the transport. A catalog asset travels as the compressed payload it was shipped as (`packed`), any other asset as it is.
 * @see ../../📚️catalog/🗜️payload/🟦️.ts */
export type DrawingRequest =
  | ShippedAsset
  | { readonly kind: "season"; readonly source: ShippedAsset; readonly season: Season; readonly state: SeasonState }
  | { readonly kind: "release"; readonly id: number }
  | { readonly kind: "release-styling"; readonly lease: number }
  | { readonly kind: "styling"; readonly lease: number; readonly styling: Styling }
  | { readonly kind: "draw"; readonly id: number; readonly lease: number; readonly options: DepictionOptions; readonly query: EvaluationQuery; readonly wrapLoops: boolean };

/** 📦️ An authored asset on its way to a worker. */
export type ShippedAsset = { readonly kind: "asset"; readonly id: number; readonly asset: Asset } | { readonly kind: "packed"; readonly id: number; readonly packed: PackedAsset };

/** 🍂️ The season transform of the side that can afford it. */
export type Seasoner = (asset: Asset, season: Season, state: SeasonState) => Asset;

/** 📨️ Replies to draw requests, with the owning lease for cancellation. */
export type DrawingReply =
  | { readonly lease: number; readonly drawing: Drawing }
  | { readonly lease: number; readonly error: string };

/** 🧰️ The worker's side of the protocol: keeps the assets it was handed and answers each draw request; every other request has no answer. A plant in a season is made from its authored asset by `season`, so only the authored asset travels. A plant shipped compressed is read once, with its season file, so every further state starts from the same objects and only what the state changes is worked out again. */
export function drawingBench(season?: Seasoner): (request: DrawingRequest) => DrawingReply | null {
  const assets = new Map<number, Asset>();
  const stylings = new Map<number, Styling>();
  const plants = new Map<string, { readonly authored: Asset; readonly season: Season }>();
  const plantOf = (source: ShippedAsset, file: Season): { readonly authored: Asset; readonly season: Season } => {
    if (source.kind === "asset") return { authored: source.asset, season: file };
    let plant = plants.get(source.packed.header);
    if (plant === undefined) plants.set(source.packed.header, (plant = { authored: unpackAsset(source.packed), season: file }));
    return plant;
  };
  return (request) => {
    if (request.kind === "asset") return assets.set(request.id, request.asset), null;
    if (request.kind === "packed") return assets.set(request.id, unpackAsset(request.packed)), null;
    if (request.kind === "season") {
      const plant = plantOf(request.source, request.season);
      return assets.set(request.source.id, season === undefined ? plant.authored : season(plant.authored, plant.season, request.state)), null;
    }
    if (request.kind === "release") return assets.delete(request.id), null;
    if (request.kind === "styling") return stylings.set(request.lease, request.styling), null;
    if (request.kind === "release-styling") return stylings.delete(request.lease), null;
    try {
      const asset = assets.get(request.id);
      if (!asset) throw new Error("Drawing worker does not hold the requested asset");
      return { lease: request.lease, drawing: drawFigure(asset, request.options, request.query, request.wrapLoops, stylings.get(request.lease)) };
    } catch (error) {
      return { lease: request.lease, error: error instanceof Error ? error.message : String(error) };
    }
  };
}
