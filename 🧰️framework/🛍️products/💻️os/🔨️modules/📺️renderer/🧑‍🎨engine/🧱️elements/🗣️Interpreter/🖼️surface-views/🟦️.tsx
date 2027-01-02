import { SceneTransferProgress } from "./🚦️transfer-progress.tsx";
/** 🖼️ The retained surface views: carrier epoch, paged surface and the surface view.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { canvas2dManifestEntries, canvas2dManifestPicture, type Canvas2dLayerRecord } from "@semio-tech/framework";
import { useMemo, useRef, useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";
import { type SceneLaneRef } from "@semio-tech/framework";
import { decodeScenePackValue } from "@semio-tech/framework/packs";
import { UiDocumentStore, useUiDocumentRevision } from "../../📃️UiDocumentStore/🟦️.tsx";
import { type Component, type ComponentSceneHostProps, type UiNodeRecord, type UiValue } from "@semio-tech/framework";
import { type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";
import { renderComponentSceneHost, surfaceKindSceneFromLanes, surfaceKindSceneLanes } from "../🔌️surface-bridge/🟦️.tsx";
import { surfaceLaneTexts } from "../🚚️surface-scene-lanes/🟦️.ts";
import { worldWithCommittedLaneRevisionV1 } from "../🚚️surface-scene-lanes/world-committed.ts";
import { useWorldLaneVerificationV1 } from "./world-verification.ts";
import { useSceneContent, useSceneImages, useSceneResourceTexts } from "../🚚️surface-scene-lanes/⚛️receive/🟦️.ts";
import { SCENE_CONTENT_LANE_KEY, sceneContentReferences } from "../🚚️surface-scene-lanes/🧊️content/🟦️.ts";
import { sceneImageCache } from "../🚚️surface-scene-lanes/🗃️images/🟦️.ts";
import { paint2dImageReferences, resolvePaint2dAssets } from "../../🖌️Paint2dHost/🖼️images/🟦️.ts";
import { Paint2dImageProgress } from "../../🖌️Paint2dHost/⏳️image-loading/🟦️.tsx";
import { dispatchTrigger } from "../⚡️action-dispatch/🟦️.tsx";
import { SurfaceAccessibilityShell } from "../♿️surface-shell/🟦️.tsx";


const CANVAS_LAYERS_BODY_KEY = "framework.scene.canvas2d.layers";
const PAINT_ASSETS_BODY_KEY = "framework.scene.paint2d.assets";
const PAINT_DOCUMENT_BODY_KEY = "framework.scene.paint2d.documentSync";
//#region 🔖️UiInterpreter
//#region ComponentRenderers
const carrierRecordSerials = new WeakMap<object, number>();
let carrierRecordSerial = 0;

/** 🔢️ A serial per distinct record object: the store copies a record on every patch op, so the serial moves exactly when a carrier leaf was patched, even to a text of the same length. */
function carrierSerial(record: object): number {
  let serial = carrierRecordSerials.get(record);
  if (serial === undefined) {
    carrierRecordSerial += 1;
    serial = carrierRecordSerial;
    carrierRecordSerials.set(record, serial);
  }
  return serial;
}

/** 🚚️ A surface whose scene declares out-of-doc payload lanes (`world-3d`, `canvas-2d`, `board-2d`). Its `doc.bytes` carry only
 * the spine; the lanes are retained text-leaf subtrees hanging off this very node, so this view — and
 * only this view — subscribes to the whole document's revision: a lane leaf changing does NOT change
 * this node's own record, and a tree larger than one reconcile page arrives across several patches. */
function surfaceCarrierEpoch(store: UiDocumentStore, record: UiNodeRecord, excluded: ReadonlySet<string>): string {
  const state = store.getState();
  const stack = (record.children ?? []).filter(id => !excluded.has(state.nodes.get(id)?.key ?? ""));
  const parts: string[] = [];
  while (stack.length > 0) {
    const id = stack.pop()!;
    const child = state.nodes.get(id);
    if (!child) continue;
    parts.push(`${id}:${String(child.key)}:${carrierSerial(child)}`);
    for (const nested of child.children ?? []) stack.push(nested);
  }
  return parts.join("|");
}

function useSurfaceCarrierEpoch(store: UiDocumentStore, record: UiNodeRecord, excluded: ReadonlySet<string>): string {
  const childKey = (record.children ?? []).join(",");
  return useSyncExternalStore(
    (onChange) => {
      const state = store.getState();
      const ids: number[] = [];
      const stack = (record.children ?? []).filter(id => !excluded.has(state.nodes.get(id)?.key ?? ""));
      while (stack.length > 0) {
        const id = stack.pop()!;
        ids.push(id);
        const child = state.nodes.get(id);
        for (const nested of child?.children ?? []) stack.push(nested);
      }
      const unsubs = ids.map((id) => store.subscribeNode(id)(onChange));
      return () => {
        for (const unsub of unsubs) unsub();
      };
    },
    () => surfaceCarrierEpoch(store, record, excluded),
    () => surfaceCarrierEpoch(store, record, excluded),
  );
}

const SURFACE_GESTURE_TRIGGERS = ["delta", "commit", "abort"] as const;

/** 🧲️ The scene host's trigger funnel: the node's own `delta`, `commit` and `abort` bindings, `undefined` when it binds none of them. */
function surfaceTriggerFor(record: UiNodeRecord, context: UiInterpreterContext): ComponentSceneHostProps["onTrigger"] {
  if (!(record.bindings ?? []).some((binding) => (SURFACE_GESTURE_TRIGGERS as readonly string[]).includes(binding.trigger))) return undefined;
  return (trigger, input) => dispatchTrigger(context, record, trigger, input as UiValue);
}

/** 🧊️ The newest scene of one mounted surface whose every declared lane and content arrived: the spine, the lane texts it was assembled from and the content they name, kept as one. */
type CompleteScene = Readonly<{ store: UiDocumentStore; key: string; docSchema: string; spine: Record<string, unknown>; texts: ReadonlyMap<string, string>; references: readonly string[]; contents: ReadonlyMap<string, unknown> | undefined }>;

/** 🚚️ While a successor scene is paged in, the host keeps rendering the last complete one, so its canvas, camera and selection stay mounted and progress only lies on top. Overlay lanes carry the running gesture and stay live. A raster scene is never held back for its images: each one appears as it arrives in the page's image cache. */
function PagedSurfaceView({ record, component, context }: { readonly record: UiNodeRecord; readonly component: Extract<Component, { type: "surface" }>; readonly context: UiInterpreterContext }) {
  const store = context.store;
  useUiDocumentRevision(store);
  const lanes = surfaceKindSceneLanes(component.kind) ?? [];
  const spine = useMemo((): Record<string, unknown> | undefined => {
    try {
      return decodeScenePackValue(new Uint8Array(component.doc.bytes)) as Record<string, unknown>;
    } catch { return undefined; }
  }, [component.doc.bytes]);
  const declared = Array.isArray(spine?.lanes) ? spine.lanes as readonly SceneLaneRef[] : [];
  const { texts, progress, failed, stalled, incompleteMarkers, retry, canRetry, cancel, canCancel, cancelledBodyKeys, restart, canRestart } = useSceneResourceTexts(record, store, declared, lanes);
  useSurfaceCarrierEpoch(store, record, cancelledBodyKeys);
  const resolved = new Map(surfaceLaneTexts(record, store.getState(), declared, lanes.filter(lane => !cancelledBodyKeys.has(lane.bodyKey))));
  for (const [key, text] of texts) resolved.set(key, text);
  const arrived = spine !== undefined && cancelledBodyKeys.size === 0 && progress === undefined && !incompleteMarkers && !failed && declared.every((ref) => {
    const lane = lanes.find((lane) => lane.lane === ref.lane);
    return !lane || lane.optional || ref.bytes === 0 || resolved.has(lane.bodyKey);
  });
  const layersText = resolved.get(CANVAS_LAYERS_BODY_KEY);
  const manifest = layersText === undefined ? undefined : canvas2dManifestEntries(layersText);
  const pieces = useRef(new Map<string, readonly Canvas2dLayerRecord[]>());
  const laneText = manifest ? layersText : resolved.get(SCENE_CONTENT_LANE_KEY);
  const named = useMemo(() => sceneContentReferences(laneText), [laneText]);
  const raster = component.kind === "paint-2d";
  const { content, complete: supplied, progress: contentProgress } = useSceneContent(record, store, arrived && !raster ? named : undefined);
  const complete = arrived && (raster || supplied || manifest !== undefined);
  const assetsText = raster ? resolved.get(PAINT_ASSETS_BODY_KEY) : undefined;
  const documentText = raster ? resolved.get(PAINT_DOCUMENT_BODY_KEY) : undefined;
  const images = useMemo(() => (assetsText === undefined ? undefined : paint2dImageReferences(assetsText, documentText)), [assetsText, documentText]);
  const imagery = useSceneImages(record, store, raster, images, spine);
  const selectionPending = declared.some(ref => ref.lane === "selection" && ref.bytes > 0 && lanes.some(lane => lane.lane === ref.lane && !lane.optional && !resolved.has(lane.bodyKey)));
  const pending = cancelledBodyKeys.size > 0 || progress !== undefined || incompleteMarkers || selectionPending || (arrived && !raster && !supplied);
  const held = useRef<CompleteScene | undefined>(undefined);
  const owned = held.current?.store === store && held.current.key === record.key && held.current.docSchema === component.docSchema;
  if (complete) {
    const previousContents = owned && held.current?.references === named ? held.current.contents : undefined;
    const bodies = content?.contents;
    let contents = previousContents;
    if (named.length > 0 && (!previousContents || named.some((reference) => previousContents.get(reference) !== bodies?.get(reference)))) {
      contents = new Map(named.map((reference) => [reference, bodies?.get(reference)]));
    }
    held.current = { store, key: record.key, docSchema: component.docSchema, spine, texts: resolved, references: named, contents };
    content?.retain(named);
  } else if (!owned) held.current = undefined;
  const shown = held.current;
  const verificationSpine = component.kind === "world-3d" && complete && shown?.spine === spine ? shown.spine : undefined;
  const verificationTexts = verificationSpine ? shown?.texts : undefined;
  const worldVerification = useWorldLaneVerificationV1(verificationSpine, verificationTexts, { store, id: record.id, key: record.key, schema: component.docSchema });
  const paintable = (texts: Map<string, string>): Map<string, string> => {
    const assets = raster ? texts.get(PAINT_ASSETS_BODY_KEY) : undefined;
    return assets === undefined ? texts : texts.set(PAINT_ASSETS_BODY_KEY, resolvePaint2dAssets(assets, (digest) => sceneImageCache.get(digest), (digest) => imagery.interim.get(digest)));
  };
  const correlateWorld = (scene: Record<string, unknown>, source: Record<string, unknown>, texts: ReadonlyMap<string, string>): Record<string, unknown> => {
    if (component.kind !== "world-3d") return scene;
    if (verificationSpine !== source) return scene.committedRevision === undefined ? scene : { ...scene, committedRevision: undefined };
    return worldWithCommittedLaneRevisionV1(scene, source, texts, worldVerification);
  };
  const assemble = (live: Record<string, unknown>): Record<string, unknown> => {
    if (!shown) {
      const lanes = paintable(new Map(resolved));
      return correlateWorld(surfaceKindSceneFromLanes(component.kind, live, lanes), live, lanes);
    }
    const merged = new Map(shown.texts);
    for (const lane of lanes) {
      const text = lane.overlay ? resolved.get(lane.bodyKey) : undefined;
      if (text !== undefined) merged.set(lane.bodyKey, text);
    }
    const chunks = canvas2dManifestEntries(merged.get(CANVAS_LAYERS_BODY_KEY) ?? "");
    if (chunks) merged.set(CANVAS_LAYERS_BODY_KEY, canvas2dManifestPicture(chunks, shown.contents, pieces.current).layersJson);
    const scene = correlateWorld(surfaceKindSceneFromLanes(component.kind, shown.spine, paintable(merged)), shown.spine, merged);
    return shown.contents && !chunks ? { ...scene, meshContent: shown.contents } : scene;
  };
  return (
    <>
      {shown || (!pending && !failed) ? renderComponentSceneHost(record, component, context.onAction, store.getState().surface, context.requestContextMenu, assemble, surfaceTriggerFor(record, context)) : null}
      {imagery.progress ? <Paint2dImageProgress {...imagery.progress} cancelled={imagery.cancelled} onCancel={imagery.cancel} onResume={imagery.resume} /> : null}
      <SceneTransferProgress progress={progress} contentProgress={contentProgress} failed={failed} stalled={stalled} incompleteMarkers={incompleteMarkers || selectionPending} cancelled={cancelledBodyKeys.size > 0} shown={Boolean(shown)} canRetry={canRetry} canCancel={canCancel} canRestart={canRestart} retry={retry} cancel={cancel} restart={restart} />
    </>
  );
}

export function SurfaceView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiInterpreterContext }) {
  const component = record.component as Extract<Component, { type: "surface" }>;
  const body = surfaceKindSceneLanes(component.kind) ? <PagedSurfaceView record={record} component={component} context={context} /> : <>{renderComponentSceneHost(record, component, context.onAction, context.store.getState().surface, context.requestContextMenu, undefined, surfaceTriggerFor(record, context))}</>;
  return (
    <SurfaceAccessibilityShell record={record} context={context}>
      {body}
    </SurfaceAccessibilityShell>
  );
}
//#endregion ComponentRenderers
//#endregion 🔖️UiInterpreter
