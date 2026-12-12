/** 🖼️ The retained surface views: carrier epoch, paged surface, accessibility shell and the surface view.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { useCallback, useMemo, useSyncExternalStore, type ReactNode } from "../../⚛️react-port/🟦️.ts";
import { type SceneLaneRef } from "@semio-tech/framework";
import { decodeScenePackValue } from "@semio-tech/framework/packs";
import { UiDocumentStore, useUiDocumentRevision } from "../../📃️UiDocumentStore/🟦️.tsx";
import { type Component, type ComponentSceneHostProps, type UiNodeRecord, type UiValue } from "@semio-tech/framework";
import { type UiInterpreterContext } from "../🧷️interpreter-context/🟦️.ts";
import { renderComponentSceneHost, surfaceKindSceneFromLanes, surfaceKindSceneLanes } from "../🔌️surface-bridge/🟦️.tsx";
import { surfaceLaneTexts } from "../🚚️surface-scene-lanes/🟦️.ts";
import { useSceneResourceTexts } from "../🚚️surface-scene-lanes/⚛️receive/🟦️.ts";
import { accessibilityAriaProps } from "../📐️layout-accessibility/🟦️.tsx";
import { dispatchTrigger } from "../⚡️action-dispatch/🟦️.tsx";

import { surfaceContentLayout } from "./content-layout";
import { sharedBorderlessBoxProps } from "@semio-tech/ui-react";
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

function PagedSurfaceView({ record, component, context }: { readonly record: UiNodeRecord; readonly component: Extract<Component, { type: "surface" }>; readonly context: UiInterpreterContext }) {
  const store = context.store;
  const revision = useUiDocumentRevision(store);
  const carrierEpoch = useSurfaceCarrierEpoch(store, record);
  const lanes = surfaceKindSceneLanes(component.kind) ?? [];
  const declared = useMemo((): readonly SceneLaneRef[] => {
    try {
      const spine = decodeScenePackValue(new Uint8Array(component.doc.bytes)) as { lanes?: unknown };
      return Array.isArray(spine.lanes) ? spine.lanes as readonly SceneLaneRef[] : [];
    } catch { return []; }
  }, [component.doc.bytes]);
  const { texts, progress, failed, incompleteMarkers } = useSceneResourceTexts(record, store, declared, lanes);
  const assemble = useCallback(
    (spine: Record<string, unknown>): Record<string, unknown> => {
      void revision;
      void carrierEpoch;
      const declared = Array.isArray(spine.lanes) ? (spine.lanes as readonly SceneLaneRef[]) : [];
      const resolved = new Map(surfaceLaneTexts(record, store.getState(), declared, lanes));
      for (const [key, text] of texts) resolved.set(key, text);
      return surfaceKindSceneFromLanes(component.kind, spine, resolved);
    },
    [record, store, revision, carrierEpoch, lanes, texts, component.kind],
  );
  const label = typeof record.accessibility?.label === "string" ? record.accessibility.label : undefined;
  if (progress) return <progress className="absolute inset-x-0 bottom-0 w-full" aria-label={label} value={progress.received} max={progress.total} />;
  if (incompleteMarkers) return <progress className="absolute inset-x-0 bottom-0 w-full" aria-label={label} />;
  return failed ? null : <>{renderComponentSceneHost(record, component, context.onAction, store.getState().surface, context.requestContextMenu, assemble, surfaceTriggerFor(record, context))}</>;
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
