/** 🏭️ The model pipeline of the 3D view: an asset at a request becomes a procedural neutral model for the selected or explicitly requested scales and each mode (`modelOfAsset`), tessellated at each scale's download quality within its triangle budget and given feature edges in cancellable cooperative slices. The prepared document is cached by scales, asset, pose or clip and analytic settings; the clip keeps its root motion and complete travel determines the viewer’s camera fit.
 * The air flow is shown once: the stage animates it live over the model (the flow overlay), so the model of the stage is built without flow geometry (`flowGeometry: false`); the downloads carry the developed flow as geometry instead.
 *
 * Progress is one fraction over four weighted phases (the viewer's own scene preparation is the fourth and is reported by the stage). Cancellation rejects with an `AbortError`, never with a half-built document.
 *
 * @see ../🟦️.ts — the request, the level of detail and the key
 * @see ../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts — the kernel
 */
import { ModelRequestError, EDGE_ANGLE_RAD, authoredScales, edgeMaterialOf, modelOfAsset, qualityOf, resolveScenes, sceneBudget, seamsOf } from "@teaching/staffage";
import type { Asset, AssetModelOptions } from "@teaching/staffage";
import { CancelledError, featureEdges, type ModelDocument, type Operation } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { exportQuality } from "../../../../../🔨️modules/📤️export/🗿️model/🎚️quality/🟦️.ts";
import { modelKey, type SpatialRequest } from "../🟦️.ts";
import { ensureAssetVolumes, isIndexedAsset } from "../../📚️catalog/🧩️parts/🧱️asset.ts";

/** 🏷️ The phases of preparing a model, in order. */
export const PREPARE_PHASES = ["model", "tessellate", "edges", "scene"] as const;

/** 📤️ One of {@link PREPARE_PHASES}. */
export type PreparePhase = (typeof PREPARE_PHASES)[number];

/** 📐️ How much of the whole bar each phase is. */
export const PHASE_WEIGHTS: Readonly<Record<PreparePhase, number>> = { model: 0.45, tessellate: 0.3, edges: 0.1, scene: 0.15 };

/** ⏱️ Where a phase starts on the whole bar. */
export const phaseStart = (phase: PreparePhase): number => PREPARE_PHASES.slice(0, PREPARE_PHASES.indexOf(phase)).reduce((sum, next) => sum + PHASE_WEIGHTS[next], 0);

/** 🎛️ Progress and cancellation of a preparation. */
export type PrepareControl = { readonly signal?: AbortSignal; readonly progress?: (fraction: number, phase: PreparePhase) => void };

const CAPACITY = 3;
const prepared = new WeakMap<Asset, Map<string, ModelDocument>>();

/** 🧾️ The options of a model that do not name a pose or clip: the style and the analytic settings (environment, thermal span, quantities, theme) of a request. */
export function analyticOptionsOf(request: Pick<SpatialRequest, "style" | "styling" | "environment" | "thermalQuantity" | "forceQuantity" | "range" | "theme">): Pick<AssetModelOptions, "style" | "styling" | "environment" | "thermalSpanK" | "thermalQuantity" | "forceQuantity" | "theme"> {
  return {
    style: request.style,
    ...(request.styling === undefined ? {} : { styling: request.styling }),
    ...(request.environment === undefined ? {} : { environment: request.environment }),
    ...(request.thermalQuantity === undefined ? {} : { thermalQuantity: request.thermalQuantity }),
    ...(request.forceQuantity === undefined ? {} : { forceQuantity: request.forceQuantity }),
    ...(request.range?.mode === "span" ? { thermalSpanK: request.range.spanK } : {}),
    ...(request.theme === undefined ? {} : { theme: request.theme }),
  };
}

/** 🌟️ The options `modelOfAsset` makes the model of the stage from: the selected scale or explicitly requested scales, pose or clip and no flow geometry. A transition has no model. */
export function modelOptionsOf(_asset: Asset, request: SpatialRequest): AssetModelOptions {
  const { query } = request;
  if (query.kind === "transition") throw new ModelRequestError("model-bad-option", "transition");
  const base = { ...analyticOptionsOf(request), flowGeometry: false, scales: request.scales ?? [request.scale], ...(request.modes === undefined ? {} : { modes: request.modes }) };
  return query.kind === "pose" ? { ...base, at: { kind: "pose", pose: query.pose }, poses: [query.pose], clips: [] } : { ...base, at: { ...query, timeS: 0 }, poses: [], clips: [query.clip] };
}

/** ✂️ The document without the feature edges of its glyphs: a glyph (arrow, arc, centre of mass) is drawn only by the analytic variants that give it a visible material, so the outline of a glyph that is invisible in the other variants would hang in the picture as stray lines. */
export function withoutGlyphEdges(document: ModelDocument): ModelDocument {
  const glyphMeshes = new Set(document.nodes.filter((node) => node.mesh !== undefined && node.tags?.includes("glyph") === true).map((node) => node.mesh));
  return { ...document, meshes: document.meshes.map((mesh) => (glyphMeshes.has(mesh.id) ? { ...mesh, primitives: mesh.primitives.filter((primitive) => primitive.mode !== "lines") } : mesh)) };
}

const operationOf = (control: PrepareControl, phase: PreparePhase): Operation => ({
  report: (fraction) => control.progress?.(phaseStart(phase) + PHASE_WEIGHTS[phase] * Math.min(1, Math.max(0, fraction)), phase),
  cancelled: () => control.signal?.aborted === true,
});

/** 🗃️ The prepared document of a request if it is still kept. */
export const preparedOf = (asset: Asset, request: SpatialRequest): ModelDocument | undefined => prepared.get(asset)?.get(modelKey(asset, request));

/** 🚨️ Prepares the resolved model of a request: model, tessellation of every scene at its scale's quality, feature edges. Rejects with the signal's reason (an `AbortError`) when cancelled and with a {@link ModelRequestError} for an asset without an authored scale or a request that makes no model. */
export async function prepareModel(asset: Asset, request: SpatialRequest, control: PrepareControl = {}): Promise<ModelDocument> {
  control.signal?.throwIfAborted();
  const key = modelKey(asset, request);
  const kept = prepared.get(asset)?.get(key);
  if (kept !== undefined) {
    control.progress?.(phaseStart("scene"), "scene");
    return kept;
  }
  try {
    if (authoredScales(asset.volumes).length === 0) throw new ModelRequestError("model-no-authored-scale", asset.id);
    const scoped = isIndexedAsset(asset);
    const next: PrepareControl = scoped ? { ...control, progress: (fraction, phase) => control.progress?.(0.15 + fraction * 0.85, phase) } : control;
    if (scoped) await ensureAssetVolumes(asset, request.scales ?? [request.scale], { signal: control.signal, progress: (fraction) => control.progress?.(fraction * 0.15, "model") });
    const procedural = await modelOfAsset(asset, modelOptionsOf(asset, request), operationOf(next, "model"));
    const resolved = await resolveScenes(procedural, (scale) => exportQuality(qualityOf(asset, scale), request.geometryQuality), operationOf(next, "tessellate"), request.geometryQuality === "fine" ? undefined : sceneBudget);
    const edged = withoutGlyphEdges(await featureEdges(resolved, EDGE_ANGLE_RAD, { material: edgeMaterialOf(procedural), seams: seamsOf(procedural) }, operationOf(next, "edges")));
    let cache = prepared.get(asset);
    if (cache === undefined) prepared.set(asset, (cache = new Map()));
    cache.set(key, edged);
    if (cache.size > CAPACITY) cache.delete(cache.keys().next().value as string);
    return edged;
  } catch (error) {
    if (error instanceof CancelledError || control.signal?.aborted === true) throw control.signal?.reason ?? new DOMException("This operation was aborted", "AbortError");
    throw error;
  }
}
