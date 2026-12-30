/** 🖼️ The retained surface views: carrier epoch, paged surface, accessibility shell and the surface view.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { canvas2dManifestEntries, canvas2dManifestPicture, type Canvas2dLayerRecord } from "@semio-tech/framework";
import { useMemo, useRef, useSyncExternalStore, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { type SceneLaneRef } from "@semio-tech/framework";
import { decodeScenePackValue } from "@semio-tech/framework/packs";
import { UiDocumentStore, useUiDocumentRevision } from "../../📃️UiDocumentStore/🟦️.tsx";
import { type Component, type ComponentSceneHostProps, type UiNodeRecord, type UiValue } from "@semio-tech/framework";
import { type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";
import { renderComponentSceneHost, surfaceKindSceneFromLanes, surfaceKindSceneLanes } from "../🔌️surface-bridge/🟦️.tsx";
import { surfaceLaneTexts } from "../🚚️surface-scene-lanes/🟦️.ts";
import { useSceneContent, useSceneImages, useSceneResourceTexts } from "../🚚️surface-scene-lanes/⚛️receive/🟦️.ts";
import { SCENE_CONTENT_LANE_KEY, sceneContentReferences } from "../🚚️surface-scene-lanes/🧊️content/🟦️.ts";
import { sceneImageCache } from "../🚚️surface-scene-lanes/🗃️images/🟦️.ts";
import { paint2dImageReferences, resolvePaint2dAssets } from "../../🖌️Paint2dHost/🖼️images/🟦️.ts";
import { Paint2dImageProgress } from "../../🖌️Paint2dHost/⏳️image-loading/🟦️.tsx";
import { accessibilityAriaProps } from "../📐️layout-accessibility/🟦️.tsx";
import { dispatchTrigger } from "../⚡️action-dispatch/🟦️.tsx";

import { surfaceContentLayout } from "./content-layout";
import { sharedBorderlessBoxProps } from "@semio-tech/ui-react";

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
function surfaceCarrierEpoch(store: UiDocumentStore, record: UiNodeRecord): string {
  const state = store.getState();
  const stack = [...(record.children ?? [])];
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

function useSurfaceCarrierEpoch(store: UiDocumentStore, record: UiNodeRecord): string {
  const childKey = (record.children ?? []).join(",");
  return useSyncExternalStore(
    (onChange) => {
      const state = store.getState();
      const ids: number[] = [];
      const stack = [...(record.children ?? [])];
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
    () => surfaceCarrierEpoch(store, record),
    () => surfaceCarrierEpoch(store, record),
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
  useSurfaceCarrierEpoch(store, record);
  const lanes = surfaceKindSceneLanes(component.kind) ?? [];
  const spine = useMemo((): Record<string, unknown> | undefined => {
    try {
      return decodeScenePackValue(new Uint8Array(component.doc.bytes)) as Record<string, unknown>;
    } catch { return undefined; }
  }, [component.doc.bytes]);
  const declared = Array.isArray(spine?.lanes) ? spine.lanes as readonly SceneLaneRef[] : [];
  const { texts, progress, failed, incompleteMarkers } = useSceneResourceTexts(record, store, declared, lanes);
  const resolved = new Map(surfaceLaneTexts(record, store.getState(), declared, lanes));
  for (const [key, text] of texts) resolved.set(key, text);
  const arrived = spine !== undefined && progress === undefined && !incompleteMarkers && !failed && declared.every((ref) => {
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
  const pending = progress !== undefined || incompleteMarkers || (arrived && !raster && !supplied);
  const held = useRef<CompleteScene | undefined>(undefined);
  const owned = held.current?.store === store && held.current.key === record.key && held.current.docSchema === component.docSchema;
  if (complete) {
    const contents = named.length === 0 ? undefined : new Map(named.map((reference) => [reference, content!.contents.get(reference)]));
    held.current = { store, key: record.key, docSchema: component.docSchema, spine, texts: resolved, references: named, contents };
    content?.retain(named);
  } else if (!owned) held.current = undefined;
  const shown = held.current;
  const paintable = (texts: Map<string, string>): Map<string, string> => {
    const assets = raster ? texts.get(PAINT_ASSETS_BODY_KEY) : undefined;
    return assets === undefined ? texts : texts.set(PAINT_ASSETS_BODY_KEY, resolvePaint2dAssets(assets, (digest) => sceneImageCache.get(digest), (digest) => imagery.interim.get(digest)));
  };
  const assemble = (live: Record<string, unknown>): Record<string, unknown> => {
    if (!shown) return surfaceKindSceneFromLanes(component.kind, live, paintable(new Map(resolved)));
    const merged = new Map(shown.texts);
    for (const lane of lanes) {
      const text = lane.overlay ? resolved.get(lane.bodyKey) : undefined;
      if (text !== undefined) merged.set(lane.bodyKey, text);
    }
    const chunks = canvas2dManifestEntries(merged.get(CANVAS_LAYERS_BODY_KEY) ?? "");
    if (chunks) merged.set(CANVAS_LAYERS_BODY_KEY, canvas2dManifestPicture(chunks, shown.contents, pieces.current).layersJson);
    const scene = surfaceKindSceneFromLanes(component.kind, shown.spine, paintable(merged));
    return shown.contents && !chunks ? { ...scene, meshContent: shown.contents } : scene;
  };
  const label = typeof record.accessibility?.label === "string" ? record.accessibility.label : undefined;
  const bar = shown ? "pointer-events-none absolute inset-x-0 bottom-0 z-10 h-1 w-full" : "absolute inset-x-0 bottom-0 w-full";
  return (
    <>
      {shown || (!pending && !failed) ? renderComponentSceneHost(record, component, context.onAction, store.getState().surface, context.requestContextMenu, assemble, surfaceTriggerFor(record, context)) : null}
      {imagery.progress ? <Paint2dImageProgress {...imagery.progress} cancelled={imagery.cancelled} onCancel={imagery.cancel} onResume={imagery.resume} /> : null}
      {progress ?? contentProgress ? <progress className={bar} aria-label={label} value={(progress ?? contentProgress)!.received} max={(progress ?? contentProgress)!.total} /> : incompleteMarkers ? <progress className={bar} aria-label={label} /> : null}
    </>
  );
}

/**
 * ♿️ The accessible door to a canvas.
 *
 * Every other component view reaches its ARIA for free, because it renders a real HTML element that
 * already carries the role and takes focus. A surface renders a scene host that paints into a
 * `<canvas>` — an opaque texture with no accessible children at all — so without this wrapper the
 * node-graph and World3d surfaces were unnamed, unfocusable and silent: the `AccessibilitySpec` the
 * contract carries on the record was simply dropped on the floor (`renderComponentSceneHost` never
 * received it), which an accessibility-tree probe on 6018 confirmed — three canvases, no `role`, no
 * `aria-label`, no `tabindex`.
 *
 * `role="application"` is the ARIA contract for "this widget handles its own arrow/Enter keys", which
 * is exactly what a scene host does, and it is the role `accessibility_role` already implies for
 * `Component::Surface` on every renderer. `tabIndex` puts the canvas in the Tab order, matching the
 * contract's own `accessibility_is_focusable`, so React and the wgpu `EventRouter` agree about who is
 * reachable. The layout classes mirror what every scene host's own root already sets
 * (`relative h-full min-h-0 w-full`), so inserting this element changes no geometry.
 *
 * @see ../../../../../../🔨️modules/🖱️ui/🧬️contract/♿️accessibility/🦀️.rs
 */
function SurfaceAccessibilityShell({ record, context, children }: { readonly record: UiNodeRecord; readonly context: UiInterpreterContext; readonly children: ReactNode }) {
  const { props: aria, describedBy } = accessibilityAriaProps(record.accessibility, `node-${record.id}`);
  const activateBinding = (record.bindings ?? []).find((binding) => binding.trigger === "activate");
  return (
    <div
      data-ui-node-id={record.id}
      data-ui-node-key={record.key}
      data-ui-surface-shell=""
      data-window-content-layout={record.component.type === "surface" ? surfaceContentLayout(record.component.kind) : undefined}
      data-ui-surface-kind={record.component.type === "surface" ? record.component.kind : undefined}
      role="application"
      tabIndex={record.disabled ? -1 : 0}
      aria-disabled={record.disabled || undefined}
      aria-busy={record.activity === "loading" || record.activity === "waiting" || undefined}
      {...sharedBorderlessBoxProps} className="relative h-full min-h-0 w-full min-w-0 outline-none"
      onKeyDown={
        activateBinding && !record.disabled
          ? (event) => {
              if (event.key !== "Enter" && event.key !== " ") return;
              event.preventDefault();
              dispatchTrigger(context, record, "activate");
            }
          : undefined
      }
      {...aria}
    >
      {describedBy}
      {children}
    </div>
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
