import { Progress, SharedBorderRow, SharedBorderRowCell } from "@semio-tech/ui-react";
import { WorldStatusRow, worldStatusActionClass } from "../🪟️status-rail/🟦️.tsx";
import { uiChromeTranslationBundles } from "@semio-tech/ui-react/i18n";
/** 🎯️ Connect rubber band, voxel preview, attraction lines, status panes, engagement preview, suggestion menu items, marquee and click picking math, and the camera, introduction and hit-stamp bridges.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | World3dHost}, which re-exports every public name below so import specifiers stay unchanged.
 */

import * as React from "../../⚛️react-port/🟦️.ts";
import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useSyncExternalStore
} from "../../⚛️react-port/🟦️.ts";
import type { ThreeCamera, ThreePlane } from "@semio-tech/ui-react";
// #region 🔌️Adapters
import {
  cn,
  marqueeModeFromModifiers,
  ndcToViewportPoint,
  registerIntroductionSurfaceResolver,
  type IntroductionResolvedGeometry,
  type SelectionMarqueeCoverage,
  type SelectionMarqueeMethod,
  type SelectionMarqueePoint,
  type UiLabel,
  BoxGeometry,
  BufferAttribute,
  BufferGeometry,
  EdgesGeometry,
  OrthographicCamera,
  Quaternion,
  Vector3 } from "@semio-tech/ui-react";
// #endregion 🔌️Adapters
import { windowElementId, world3dComputeStatusV1, type ContextMenuItemSpec, type MergeMode, type World3dSection } from "@semio-tech/framework";
import { cadVec3ToThree } from "@semio-tech/framework/infinite/world/r3f";
import { worldInstancePoint,
  type WorldAttractionRecord,
  type WorldEngagementPreviewItem,
  type WorldInstanceRecord,
  type WorldMeshRecord,
  type WorldSuggestionMenuRecord,
  type WorldVortexRecord
} from "../🔭️scene-schema/🟦️.ts";
import { world3dAuthoredComponents, world3dAuthoredReferences, world3dComponentInteractionTarget, world3dPickThresholdWorld, type World3dAuthoredComponent } from "../🔗️instance-selection/🟦️.ts";
import { WORLD3D_TOOL_PICK_TOLERANCE_PX } from "../🎯️tool-pick/🟦️.ts";
import { useFrame, useThree } from "../🎨️mesh-render/🟦️.tsx";
import { type resolveWorld3dToneHex, world3dSectionPlane } from "../📏️modelling/🟦️.tsx";
import { raycastSurfaceHit } from "../📐️working-plane/🧱️surface/🟦️.ts";
import { SECTION_CUT_TOLERANCE } from "../📐️working-plane/🧱️surface/✂️cut-tolerance.ts";
export { rayTriangleDistance } from "../📐️working-plane/🧱️surface/🟦️.ts";
import { world3dAxisPointerV1 } from "../🧲️handle-drag/🟦️.ts";
import { localizedLabelTextV1, localizedTextsV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { buildVertexPickData, disposeWorldMeshAppearance, type MeshVisuals, worldTextureProgress } from "../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { world3dInstanceLocalCorners } from "../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";

//#region 🔖️World3dHost
/** ⏳️ How long the navigation hint of a running tool stays before it fades. */
export const WORLD3D_NAVIGATION_HINT_MS = 5000;

/** 🧭️ The camera gestures of a running tool, shown until the first camera move or a few seconds, then faded out; assistive technology keeps reading it. */
export function World3dNavigationHint({ text, camera, className }: { readonly text: string; readonly camera: unknown; readonly className: string }) {
  const [elapsed, setElapsed] = React.useState(false);
  const pose = JSON.stringify(camera);
  const first = useRef(pose);
  const moved = useRef(false);
  moved.current ||= first.current !== pose;
  useEffect(() => {
    const timer = setTimeout(() => setElapsed(true), WORLD3D_NAVIGATION_HINT_MS);
    return () => clearTimeout(timer);
  }, []);
  const faded = elapsed || moved.current;
  return (
    <p role="note" data-slot="world-navigation-hint" data-glass-chip="" data-faded={faded ? "true" : undefined} className={cn(className, "transition-opacity duration-500 motion-reduce:transition-none", faded && "opacity-0")}>
      {text}
    </p>
  );
}

/** 🧲️ Rubber-band line drawn from the drag-connect source vortex to the currently hovered vortex (or itself, if hovering nothing). */
export function WorldConnectRubberBand({ from, to, color }: { readonly color: string; readonly from: readonly [number, number, number]; readonly to: readonly [number, number, number] }) {
  const geometry = useMemo(() => {
    const positions = new Float32Array([from[0], from[1], from[2], to[0], to[1], to[2]]);
    const geom = new BufferGeometry();
    geom.setAttribute("position", new BufferAttribute(positions, 3));
    return geom;
  }, [from, to]);
  return (
    <lineSegments geometry={geometry} raycast={() => null}>
      <lineBasicMaterial color={color} linewidth={2} />
    </lineSegments>
  );
}

/** 🧊️ Cursor-follow ghost box previewing the target volume that Alt+click would place, sized by the engagement's W/D/H steppers. */
export function WorldVoxelPreviewBox({ origin, dims, gridFactor, color }: { readonly color: string; readonly origin: readonly [number, number, number]; readonly dims: readonly [number, number, number]; readonly gridFactor: number }) {
  return (
    <mesh position={origin as [number, number, number]} raycast={() => null}>
      <boxGeometry args={[dims[0] * gridFactor, dims[1] * gridFactor, dims[2] * gridFactor]} />
      <meshStandardMaterial color={color} transparent opacity={0.48} />
    </mesh>
  );
}

export function WorldAttractionLines({ attractions, color }: { readonly color: string; readonly attractions: readonly WorldAttractionRecord[] }) {
  if (!attractions.length) return null;
  return (
    <group>
      {attractions.map((attraction) => {
        const positions = new Float32Array([attraction.from[0], attraction.from[1], attraction.from[2], attraction.to[0], attraction.to[1], attraction.to[2]]);
        const geometry = new BufferGeometry();
        geometry.setAttribute("position", new BufferAttribute(positions, 3));
        return (
          <lineSegments key={attraction.id} geometry={geometry} raycast={() => null}>
            <lineBasicMaterial color={attraction.color ?? color} linewidth={2} />
          </lineSegments>
        );
      })}
    </group>
  );
}

/** 👻️ GLB URL for a catalogue-drop ghost — scene mesh match when present, else the preview's own `meshUrl`, so a kind not placed yet still renders. */
export function worldGhostMeshUrl(preview: { readonly meshUrl?: string }, meshes: readonly Pick<WorldMeshRecord, "url">[]): string | undefined {
  const meshUrl = preview.meshUrl;
  if (!meshUrl) return undefined;
  return meshes.find((mesh) => mesh.url === meshUrl)?.url ?? meshUrl;
}

const SURFACE_STATUS_TEXTS = {
  en: { loading: "Loading surface textures", failed: "Surface could not be displayed", materialFailed: "A material or texture could not be applied", cancelled: "Surface texture loading cancelled", cancel: "Cancel", retry: "Retry" },
  de: { loading: "Oberflächentexturen werden geladen", failed: "Oberfläche konnte nicht dargestellt werden", materialFailed: "Ein Material oder eine Textur konnte nicht angewendet werden", cancelled: "Laden der Oberflächentexturen abgebrochen", cancel: "Abbrechen", retry: "Erneut versuchen" },
} as const;

/** 🎞️ Demand-frameloop kick when a token changes — box fallbacks and already-cached GLBs otherwise leave a ghost invisible until the next orbit tick. */
export function DemandInvalidateOnToken({ token }: { readonly token: string }) {
  const invalidate = useThree((state) => state.invalidate);
  useLayoutEffect(() => {
    invalidate();
  }, [invalidate, token]);
  return null;
}

/**
 * ⏳️ The compute-status pane: what the producer says it is doing, how far it has got, and —
 * while it says so — a real button that stops it.
 *
 * 🛑️ The affordance is a `<button>`, not a clickable div, so it is in the tab order, answers Enter
 * and Space for free and reads as a control to a screen reader. Its label comes from the shell's own
 * `ui.common.cancel` bundle (both languages, no default) while the PHASE label comes from the
 * producer's `{en, de}` pair — the surface never invents either. Interaction-friendliness is a
 * CLAUDE.md law, and an expensive operation with progress but no stop is only half of it
 * (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
 */
/** 🎨️ Announces the current owned surface publication without copying mesh or appearance state. */
export function WorldSurfaceStatusPane({visuals,locale,onRetry}:{readonly visuals:ReadonlyMap<string,MeshVisuals>;readonly locale?:string;readonly onRetry?:()=>void}){
  const cancelButton = useRef<HTMLButtonElement>(null);
  const snapshot=()=>{let pending=0,failed=0,cancelled=0,missing=0,retryable=0;for(const visual of visuals.values()){pending+=visual.appearance?.closed?0:visual.appearance?.pending ?? 0;if(visual.fault||visual.appearance?.fault && visual.appearance.fault!=="cancelled"){failed++;if(!visual.geometry)missing++;}if(visual.appearance?.fault==="cancelled")cancelled++;if(visual.appearance?.fault==="cancelled"||visual.appearance?.textureFault)retryable++;}return `${pending}:${failed}:${cancelled}:${missing}:${retryable}`;};
  const version=useSyncExternalStore(useCallback(listener=>{const appearances=[...visuals.values()].flatMap(visual=>visual.appearance?[visual.appearance]:[]);for(const appearance of appearances)appearance.listeners.add(listener);return()=>{for(const appearance of appearances)appearance.listeners.delete(listener);};},[visuals]),snapshot,snapshot);
  const [pending,failed,cancelled,missing,retryable]=version.split(":").map(Number);if(pending===undefined||failed===undefined||cancelled===undefined||missing===undefined||retryable===undefined)throw Error("Complete owned surface status required");const labels=localizedTextsV1(SURFACE_STATUS_TEXTS,locale ?? "");
  const active=Boolean(pending||failed||cancelled);
  const progress = pending ? worldTextureProgress(visuals.values()) : null;
  const cancel = () => {
    for (const visual of visuals.values()) {
      const appearance = visual.appearance;
      if (!appearance || appearance.closed || !appearance.pending) continue;
      appearance.fault = "cancelled";
      disposeWorldMeshAppearance(appearance);
    }
  };
  if (!active) return <div role="status" data-slot="world-surface-status" data-surface-pending={0} data-surface-failed={0} data-surface-cancelled={0} className="sr-only" />;
  return (
    <ActiveWorldSurfaceStatus pending={pending} failed={failed} cancelled={cancelled}>
      <SharedBorderRow orientation="vertical" framed={false} data-shared-border-cell="" className="min-w-0 flex-1">
        <SharedBorderRowCell>{failed ? missing ? labels.failed : labels.materialFailed : pending ? labels.loading : labels.cancelled}</SharedBorderRowCell>
        {progress && <Progress value={progress.done} max={progress.total} label={labels.loading} />}
      </SharedBorderRow>
      {pending > 0 ? <button ref={cancelButton} type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={cancel}>{labels.cancel}</button> : retryable > 0 && onRetry ? <button type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={onRetry}>{labels.retry}</button> : null}
      {pending > 0 && retryable > 0 && onRetry && <button type="button" data-shared-border-cell="" className={worldStatusActionClass} onClick={event => { if (document.activeElement === event.currentTarget) cancelButton.current?.focus({ preventScroll: true }); onRetry(); }}>{labels.retry}</button>}
    </ActiveWorldSurfaceStatus>
  );
}

function ActiveWorldSurfaceStatus({ pending, failed, cancelled, children }: { readonly pending: number; readonly failed: number; readonly cancelled: number; readonly children: React.ReactNode }) {
  const row = useRef<HTMLElement | null>(null);
  const previous = useRef<HTMLElement | null>(null);
  useLayoutEffect(() => {
    const element = row.current;
    return () => {
      const target = previous.current, shell = element?.closest("[data-shell-id]");
      if (element && shell && element.contains(document.activeElement) && target?.isConnected && !target.matches(":disabled") && target.closest("[data-shell-id]") === shell) target.focus({ preventScroll: true });
    };
  }, []);
  return <WorldStatusRow ref={row} onFocusCapture={event => { if (event.relatedTarget instanceof HTMLElement && !row.current?.contains(event.relatedTarget)) previous.current = event.relatedTarget; }} role="status" aria-busy={pending > 0 || undefined} data-slot="world-surface-status" data-surface-pending={pending} data-surface-failed={failed} data-surface-cancelled={cancelled}>{children}</WorldStatusRow>;
}

export function WorldComputeStatusPane({
  status,
  locale,
  onCancel,
}: {
  readonly status: ReturnType<typeof world3dComputeStatusV1>;
  readonly locale: string | undefined;
  readonly onCancel: () => void;
}) {
  const idle = !status.computing && !status.cancellable && status.phase !== "cancelled";
  const language = locale?.toLowerCase().split(/[-_]/)[0];
  const common = language === "en" || language === "de" ? uiChromeTranslationBundles[language].translation.ui.common : null;
  const labels = common ? {loading: common.loading.label.normal, cancel: common.cancel.label.normal} : null;
  const phaseText = status.phaseLabel && labels ? localizedLabelTextV1(status.phaseLabel, language!) : null;
  const percent = status.unitsTotal > 0 ? Math.round(status.ratio * 100) : null;
  if (idle) {
    if (!status.hint) return <div className="sr-only" data-slot="world-compute-status" data-compute-phase={status.phase} role="status" aria-busy={undefined} />;
    return (
      <WorldStatusRow data-slot="world-compute-status" data-compute-phase={status.phase} role="status">
        <SharedBorderRowCell data-slot="world-compute-hint" className="flex-1 text-muted-foreground">{status.hint}</SharedBorderRowCell>
      </WorldStatusRow>
    );
  }
  if (!labels) return <div className="sr-only" data-slot="world-compute-status" data-compute-phase={status.phase} data-language-required="" role="status" aria-busy={status.computing ? "true" : undefined} />;
  return (
    <WorldStatusRow
      data-slot="world-compute-status"
      data-compute-phase={status.phase}
      data-compute-cancellable={status.cancellable ? "" : undefined}
      data-compute-ratio={status.unitsTotal > 0 ? String(status.ratio) : undefined}
      data-compute-units-done={status.unitsDone}
      data-compute-units-total={status.unitsTotal}
      role="status"
      aria-busy={status.computing ? "true" : undefined}
    >
      <SharedBorderRow orientation="vertical" framed={false} data-shared-border-cell="" className="min-w-0 flex-1">
        <SharedBorderRowCell data-slot="world-compute-phase">{phaseText ?? labels.loading}</SharedBorderRowCell>
        {percent !== null && <SharedBorderRowCell data-slot="world-compute-progress" className="tabular-nums">{status.unitsDone}/{status.unitsTotal} ({percent}%)</SharedBorderRowCell>}
        {status.computing && <Progress label={phaseText ?? labels.loading} value={percent === null ? undefined : status.unitsDone} max={status.unitsTotal || 1} />}
      </SharedBorderRow>
      {status.cancellable ? (
        <button data-shared-border-cell="" type="button" data-slot="world-compute-cancel" data-cancel-action={status.cancelAction} data-cancel-run-id={status.cancelArgs.runId} data-cancel-generation={status.cancelArgs.generation} className={worldStatusActionClass} onClick={onCancel}>
          {labels.cancel}
        </button>
      ) : null}
    </WorldStatusRow>
  );
}

const PREVIEW_UNIT_SOLIDS: { box?: BoxGeometry; edges?: EdgesGeometry } = {};

/** 🧊️ The unit box and its twelve real edges that every box preview scales, so a pointer move allocates no geometry. */
export function world3dPreviewUnitBox(): { readonly box: BoxGeometry; readonly edges: EdgesGeometry } {
  const box = (PREVIEW_UNIT_SOLIDS.box ??= new BoxGeometry(1, 1, 1));
  return { box, edges: (PREVIEW_UNIT_SOLIDS.edges ??= new EdgesGeometry(box)) };
}

/** 📏️ Places a Box preview at its exact dimensions, with a visible extent for axes the gesture has yet to define. */
export function world3dPreviewBoxTransform(item: { readonly cornerA: readonly [number, number, number]; readonly cornerB: readonly [number, number, number]; readonly height?: number; readonly yaw?: number }) {
  const [ax, ay, az] = item.cornerA;
  const [bx, by] = item.cornerB;
  const previewExtent = (distance: number): number => distance === 0 ? 0.05 : Math.abs(distance);
  const size: [number, number, number] = [previewExtent(bx - ax), previewExtent(by - ay), previewExtent(item.height ?? 0)];
  const yaw = item.yaw ?? 0;
  const [halfWidth, halfDepth] = [size[0] * 0.5, size[1] * 0.5];
  const position: [number, number, number] = [Math.min(ax, bx) + halfWidth * Math.cos(yaw) - halfDepth * Math.sin(yaw), Math.min(ay, by) + halfWidth * Math.sin(yaw) + halfDepth * Math.cos(yaw), az + size[2] * 0.5];
  return { position, size, rotation: [0, 0, yaw] as [number, number, number] };
}

const PREVIEW_UNIT_SEGMENT = new BufferGeometry();
PREVIEW_UNIT_SEGMENT.setAttribute("position", new BufferAttribute(new Float32Array([0, 0, 0, 1, 1, 1]), 3));

export function EngagementPreviewLayer({ items, color, toneHex }: { readonly toneHex: typeof resolveWorld3dToneHex; readonly items: readonly WorldEngagementPreviewItem[]; readonly color: string }) {
  if (!items.length) return null;
  return (
    <group>
      {items.map((item, index) => {
        const paint = "tone" in item && item.tone ? toneHex(item.tone) : color;
        if (item.kind === "point") {
          return (
            <mesh key={`preview-point-${index}`} position={item.position as [number, number, number]} raycast={() => null}>
              <sphereGeometry args={[0.08, 12, 12]} />
              <meshStandardMaterial color={paint} />
            </mesh>
          );
        }
        if (item.kind === "segment") {
          const [x, y, z] = item.from;
          const [endX, endY, endZ] = item.to;
          return (
            <lineSegments key={`preview-segment-${index}`} geometry={PREVIEW_UNIT_SEGMENT} position={[x, y, z]} scale={[endX - x, endY - y, endZ - z]} raycast={() => null}>
              <lineBasicMaterial color={paint} linewidth={2} />
            </lineSegments>
          );
        }
        if (item.kind === "box-preview" && item.cornerA && item.cornerB) {
          const { position, size, rotation } = world3dPreviewBoxTransform({ cornerA: item.cornerA, cornerB: item.cornerB, height: item.height, yaw: item.yaw });
          const unit = world3dPreviewUnitBox();
          return (
            <group key={`preview-box-${index}`} position={position} rotation={rotation} scale={size}>
              <mesh geometry={unit.box} raycast={() => null}>
                <meshBasicMaterial color={paint} transparent opacity={0.18} depthWrite={false} />
              </mesh>
              <lineSegments geometry={unit.edges} raycast={() => null}>
                <lineBasicMaterial color={paint} />
              </lineSegments>
            </group>
          );
        }
        if (item.kind === "linear-handle") {
          const [ox, oy, oz] = item.origin;
          const [dx, dy, dz] = item.axis;
          const length = Math.max(Math.hypot(dx, dy, dz), 0.05);
          const direction = new Vector3(dx, dy, dz).normalize();
          const quaternion = new Quaternion().setFromUnitVectors(new Vector3(0, 1, 0), direction);
          return (
            <mesh key={`preview-handle-${index}`} position={[ox + dx * 0.5, oy + dy * 0.5, oz + dz * 0.5]} quaternion={quaternion} raycast={() => null}>
              <cylinderGeometry args={[0.02, 0.02, length, 8]} />
              <meshBasicMaterial color={paint} transparent opacity={0.6} depthWrite={false} />
            </mesh>
          );
        }
        return null;
      })}
    </group>
  );
}

/** 🧭️ Floating per-vortex candidate popup opened by Alt+right-click or the context menu's "Suggest objects" — a one-shot placement picker that does not switch the active utility into brush mode; hovering a row previews the ghost, clicking places it. Icon + active highlight only (no color swatch — object-kind color stays on the 3D ghost). */
export function suggestionMenuItems(
  menu: Pick<WorldSuggestionMenuRecord, "pending" | "candidates" | "vortexFullId">,
  activeIndex: number,
  labels: { readonly checkingPlacement: UiLabel; readonly noPlacement: UiLabel },
): ContextMenuItemSpec[] {
  if (menu.pending) {
    return [{ id: "pending", label: labels.checkingPlacement, disabled: true }];
  }
  if (menu.candidates.length === 0) {
    return [{ id: "empty", label: labels.noPlacement, disabled: true }];
  }
  return menu.candidates.map((candidate) => ({
    id: `suggestion-${candidate.index}`,
    label: `${candidate.objectLabel} · ${candidate.vortexLabel}`,
    icon: candidate.icon ?? "box",
    checked: candidate.index === activeIndex,
    action: "acceptSuggestion",
    args: { index: candidate.index, ...(menu.vortexFullId ? { fullId: menu.vortexFullId } : {}) },
    hoverAction: "hoverSuggestion",
    hoverArgs: { index: candidate.index },
  }));
}

export const WORLD3D_MARQUEE_DRAG_THRESHOLD_PX = 4;
export const MARQUEE_DRAG_THRESHOLD_PX = WORLD3D_MARQUEE_DRAG_THRESHOLD_PX;

/** 🖱️ Marquee may steal the pointer only after the click slop — otherwise r3f never sees the click. */
export function world3dMarqueePointerCaptureArmed(distancePx: number): boolean {
  return distancePx > MARQUEE_DRAG_THRESHOLD_PX;
}

/** 🖱️ Whether a marquee path left the click slop: a lasso anywhere along the way, so a closed loop counts, a rectangle where it ends. */
export function world3dMarqueePathActive(method: SelectionMarqueeMethod, path: readonly SelectionMarqueePoint[]): boolean {
  const start = path[0];
  if (!start) return false;
  return path.slice(method === "lasso" ? 1 : Math.max(1, path.length - 1)).some((point) => world3dMarqueePointerCaptureArmed(Math.hypot(point.x - start.x, point.y - start.y)));
}

/** 🎯️ The five-word `MergeMode` set algebra for non-string id sets — mirrors `selectionMergeIds`
 * from `@semio-tech/ui-react`, which is string-only. `range` has no ordered topology in a world
 * viewport, so it replaces (see `🕹️interaction/🧫️fixtures/🎯️merge-modes.json`, `range.unorderedDomains`). */
export function mergeIdSet<T>(mode: MergeMode, current: readonly T[], incoming: readonly T[]): T[] {
  const currentSet = new Set(current);
  const incomingSet = new Set(incoming);
  if (mode === "replace" || mode === "range") return [...incomingSet];
  if (mode === "additive") {
    for (const id of incomingSet) currentSet.add(id);
    return [...currentSet];
  }
  if (mode === "subtractive") {
    for (const id of incomingSet) currentSet.delete(id);
    return [...currentSet];
  }
  for (const id of incomingSet) {
    if (currentSet.has(id)) currentSet.delete(id);
    else currentSet.add(id);
  }
  return [...currentSet];
}

/** 🎯️ The marquee's merge on the TARGETS the selection is made of: several rendered instances can stand for one interaction target (`interactionId`), and the current selection holds targets, so merging raw instance ids toggles every extra copy and an invertive chord reads as additive. The hit instances collapse onto their targets, the five-word algebra runs on targets, and the result is told back as every rendered instance of a merged target plus the merged targets nothing renders (a selected kind this pane does not draw stays selected). */
export function mergeMarqueeInstanceIds(mode: MergeMode, instances: readonly Pick<WorldInstanceRecord, "id" | "interactionId">[], current: readonly string[], hits: readonly string[]): string[] {
  const targetOf = new Map(instances.map((instance) => [instance.id, instance.interactionId ?? instance.id]));
  const merged = new Set(mergeIdSet(mode, current, [...new Set(hits.map((id) => targetOf.get(id) ?? id))]));
  const rendered = new Set(targetOf.values());
  return [...instances.filter((instance) => merged.has(targetOf.get(instance.id)!)).map((instance) => instance.id), ...[...merged].filter((id) => !rendered.has(id))];
}

/** 🎯️ Resolves a world surface's declared selection mode before falling back to the shared selection toolbar. */
export function resolveWorldMergeMode(
  configuredMode: MergeMode | undefined,
  modifiers: { readonly shiftKey?: boolean; readonly ctrlKey?: boolean; readonly metaKey?: boolean },
  persistentMode?: MergeMode,
): MergeMode {
  if (configuredMode === undefined) return marqueeModeFromModifiers(modifiers, persistentMode);
  if (configuredMode !== "replace") return configuredMode;
  const shift = modifiers.shiftKey === true;
  const ctrl = modifiers.ctrlKey === true || modifiers.metaKey === true;
  if (shift && ctrl) return "invertive";
  if (shift) return "additive";
  if (ctrl) return "subtractive";
  return "replace";
}

/** 🖱️ The component (vertex/edge/face) pick's one deviation from the whole-instance pick: a BARE
 * click toggles instead of replacing, because component picking is an accumulate gesture. Every other
 * chord resolves exactly as {@link resolveWorldMergeMode} says. The result is a `MergeMode` — the ONE
 * merge vocabulary of `🕹️interaction/🧬️schema/🔣️.json`, pinned by
 * `🕹️interaction/🧫️fixtures/🎯️merge-modes.json`. Ticket 26/09/09/PROCEDURAL-3D-END-TO-END deleted the
 * `instanceMergeArg`/`componentMergeArg` translation into a private `add`/`remove`/`toggle` spelling:
 * the framework's `parse_merge_mode` rejects those words, so every modifier-click on a domain-bound
 * world scene faulted with `interactionSelect: unknown merge '…'`. */
export function componentPickMergeMode(mode: MergeMode): MergeMode {
  return mode === "replace" ? "invertive" : mode;
}

function pointInMarqueeRect(sx: number, sy: number, marquee: readonly SelectionMarqueePoint[]): boolean {
  if (marquee.length < 2) return false;
  const start = marquee[0]!;
  const end = marquee[marquee.length - 1]!;
  const minX = Math.min(start.x, end.x);
  const maxX = Math.max(start.x, end.x);
  const minY = Math.min(start.y, end.y);
  const maxY = Math.max(start.y, end.y);
  return sx >= minX && sx <= maxX && sy >= minY && sy <= maxY;
}

/** 🎯️ Even-odd point-in-polygon test for lasso selection. */
function pointInPolygon(sx: number, sy: number, polygon: readonly SelectionMarqueePoint[]): boolean {
  let inside = false;
  for (let i = 0, j = polygon.length - 1; i < polygon.length; j = i++) {
    const a = polygon[i]!;
    const b = polygon[j]!;
    const intersects = a.y > sy !== b.y > sy && sx < ((b.x - a.x) * (sy - a.y)) / (b.y - a.y) + a.x;
    if (intersects) inside = !inside;
  }
  return inside;
}

/** 🎯️ Whether a screen point lies in the marquee: a rectangle spanned by its first and last point, or the even-odd polygon of a lasso with at least three points. */
export function pointInMarqueeRegion(sx: number, sy: number, method: SelectionMarqueeMethod, marquee: readonly SelectionMarqueePoint[]): boolean {
  if (method === "lasso" && marquee.length >= 3) return pointInPolygon(sx, sy, marquee);
  return pointInMarqueeRect(sx, sy, marquee);
}

/** 🎯️ Window (full containment, all points) vs crossing (partial, any point) semantics for multi-point elements. */
function pointsSatisfyMarquee(points: readonly (readonly [number, number])[], method: SelectionMarqueeMethod, marquee: readonly SelectionMarqueePoint[], coverage: SelectionMarqueeCoverage): boolean {
  if (points.length === 0) return false;
  const test = (point: readonly [number, number]) => pointInMarqueeRegion(point[0], point[1], method, marquee);
  return coverage === "full" ? points.every(test) : points.some(test);
}

export function projectWorldPoint(point: readonly [number, number, number], offset: readonly [number, number, number], camera: ThreeCamera, rect: DOMRect): { readonly x: number; readonly y: number } {
  const projected = new Vector3(point[0] + offset[0], point[1] + offset[1], point[2] + offset[2]).project(camera);
  return {
    x: ((projected.x + 1) / 2) * rect.width,
    y: ((-projected.y + 1) / 2) * rect.height,
  };
}

/** ✂️ The half space the section keeps drawn, as a three.js plane: a point is cut away when its distance is negative. */
type SectionCut = ThreePlane | null;

function sectionCut(section: World3dSection | undefined): SectionCut {
  return section ? world3dSectionPlane(section) : null;
}

/** 📍️ Where an instance draws a mesh-local point, `matrix` included; `fallback` stands in for an absent position. */
function placeInstance(instance: WorldInstanceRecord, fallback: readonly [number, number, number] = [0, 0, 0]): (point: readonly [number, number, number]) => Vector3 {
  const placed = { ...instance, position: instance.position ?? ([...fallback] as [number, number, number]) };
  return (point) => new Vector3(...worldInstancePoint(placed, point[0], point[1], point[2]));
}

/** ✂️ What is left of a point, segment or polygon on the kept side of the section; empty when all of it is cut away. */
function keptPoints(cut: SectionCut, points: readonly Vector3[]): readonly Vector3[] {
  if (!cut) return points;
  const distances = points.map((point) => cut.distanceToPoint(point));
  if (distances.every((distance) => distance >= -SECTION_CUT_TOLERANCE)) return points;
  const kept: Vector3[] = [];
  for (let at = 0; at < points.length; at += 1) {
    const next = (at + 1) % points.length;
    if (distances[at]! >= -SECTION_CUT_TOLERANCE) kept.push(points[at]!);
    if (distances[at]! * distances[next]! < 0 && (points.length > 2 || at === 0)) kept.push(points[at]!.clone().lerp(points[next]!, distances[at]! / (distances[at]! - distances[next]!)));
  }
  return kept;
}

/** ✂️ The points that stand for one instance in a marquee or a click: the corners of its box, cut down to the kept side; empty when the mesh lies wholly on the cut-away side. */
function keptInstanceCorners(instance: WorldInstanceRecord, mesh: WorldMeshRecord | undefined, fallback: readonly [number, number, number], cut: SectionCut, localCorners = world3dInstanceLocalCorners(mesh?.data, mesh?.url)): readonly Vector3[] {
  const place = placeInstance(instance, fallback);
  const corners = localCorners.map((corner) => place(corner as [number, number, number]));
  if (!cut || corners.every((corner) => cut.distanceToPoint(corner) >= -SECTION_CUT_TOLERANCE)) return corners;
  const positions = mesh?.data?.positions;
  if (positions?.length) {
    let kept = false;
    for (const source of [positions, mesh?.data?.edgePositions ?? []]) {
      for (let at = 0; !kept && at + 2 < source.length; at += 3) kept = cut.distanceToPoint(place([source[at]!, source[at + 1]!, source[at + 2]!])) >= -SECTION_CUT_TOLERANCE;
    }
    if (!kept) return [];
  }
  const points = corners.filter((corner) => cut.distanceToPoint(corner) >= -SECTION_CUT_TOLERANCE);
  for (let a = 0; a < corners.length; a += 1) {
    for (let b = a + 1; b < corners.length; b += 1) {
      const from = cut.distanceToPoint(corners[a]!), to = cut.distanceToPoint(corners[b]!);
      if (from * to < 0) points.push(corners[a]!.clone().lerp(corners[b]!, from / (from - to)));
    }
  }
  return points;
}

/** 📦️ Shares each mesh's local bounds within one selection, without retaining them across scene changes. */
function selectionLocalCorners() {
  const cache = new Map<WorldMeshRecord, ReturnType<typeof world3dInstanceLocalCorners>>();
  return (mesh: WorldMeshRecord | undefined) => {
    if (!mesh) return world3dInstanceLocalCorners(undefined, undefined);
    let corners = cache.get(mesh);
    if (!corners) cache.set(mesh, (corners = world3dInstanceLocalCorners(mesh.data, mesh.url)));
    return corners;
  };
}

function screenPoints(points: readonly Vector3[], camera: ThreeCamera, rect: DOMRect): readonly (readonly [number, number])[] {
  return points.map((point) => {
    const screen = projectWorldPoint([point.x, point.y, point.z], [0, 0, 0], camera, rect);
    return [screen.x, screen.y] as const;
  });
}

/** 🎯️ The component ids of one instance's mesh that the marquee covers; full coverage needs every segment or triangle of a component. */
function instanceMarqueeComponentIds(
  instance: WorldInstanceRecord,
  meshes: readonly WorldMeshRecord[],
  selectionMode: string,
  marquee: readonly SelectionMarqueePoint[],
  rect: DOMRect,
  camera: ThreeCamera,
  method: SelectionMarqueeMethod,
  coverage: SelectionMarqueeCoverage,
  cut: SectionCut,
): readonly number[] {
  const meshData = meshes.find((mesh) => mesh.id === (instance.meshId ?? instance.id))?.data;
  if (!meshData) return [];
  const place = placeInstance(instance);
  const hits = new Set<number>();
  const missed = new Set<number>();
  const judge = (id: number, points: readonly (readonly [number, number, number])[]) => {
    const kept = keptPoints(cut, points.map(place));
    if (kept.length > 0) (pointsSatisfyMarquee(screenPoints(kept, camera, rect), method, marquee, coverage) ? hits : missed).add(id);
  };
  if (selectionMode === "vertex") {
    const pick = buildVertexPickData(meshData);
    if (!pick) return [];
    const positions = pick.geometry.attributes.position!;
    for (let index = 0; index < pick.vertexIds.length; index += 1) {
      judge(pick.vertexIds[index]!, [[positions.getX(index), positions.getY(index), positions.getZ(index)]]);
    }
  } else if (selectionMode === "edge" && meshData.edgeIds && meshData.edgePositions) {
    for (let edgeIndex = 0; edgeIndex < meshData.edgeIds.length; edgeIndex += 1) {
      const base = edgeIndex * 6;
      judge(meshData.edgeIds[edgeIndex]!, [
        [meshData.edgePositions[base]!, meshData.edgePositions[base + 1]!, meshData.edgePositions[base + 2]!],
        [meshData.edgePositions[base + 3]!, meshData.edgePositions[base + 4]!, meshData.edgePositions[base + 5]!],
      ]);
    }
  } else if (selectionMode === "face" && meshData.faceIds && meshData.indices.length) {
    for (let faceIndex = 0; faceIndex < meshData.faceIds.length; faceIndex += 1) {
      const i0 = meshData.indices[faceIndex * 3] ?? 0;
      const i1 = meshData.indices[faceIndex * 3 + 1] ?? 0;
      const i2 = meshData.indices[faceIndex * 3 + 2] ?? 0;
      judge(meshData.faceIds[faceIndex]!, [i0, i1, i2].map((at) => [meshData.positions[at * 3]!, meshData.positions[at * 3 + 1]!, meshData.positions[at * 3 + 2]!] as const));
    }
  }
  return [...hits].filter((id) => coverage === "partial" || !missed.has(id));
}

export function resolveMarqueeComponentIds(
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
  selectionMode: string,
  activeObjectId: string | undefined,
  marquee: readonly SelectionMarqueePoint[],
  rect: DOMRect,
  camera: ThreeCamera,
  method: SelectionMarqueeMethod,
  coverage: SelectionMarqueeCoverage,
  section?: World3dSection,
): readonly number[] {
  const active = instances.find((instance) => instance.id === activeObjectId) ?? instances.find((instance) => instance.interactionId === activeObjectId);
  if (!active) return [];
  return instanceMarqueeComponentIds(active, meshes, selectionMode, marquee, rect, camera, method, coverage, sectionCut(section));
}

/** 🏷️ Every authored component of every instance the marquee covers, or `null` when a pickable instance authors no targets at this granularity. */
export function resolveReferencedMarqueeComponents(
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
  granularity: string,
  marquee: readonly SelectionMarqueePoint[],
  rect: DOMRect,
  camera: ThreeCamera,
  method: SelectionMarqueeMethod,
  coverage: SelectionMarqueeCoverage,
  section?: World3dSection,
): readonly World3dAuthoredComponent[] | null {
  const pickable = instances.filter((instance) => instance.componentPickable !== false);
  if (pickable.length === 0 || pickable.some((instance) => !world3dAuthoredReferences(instance, meshes, granularity))) return null;
  return pickable.flatMap((instance) =>
    instanceMarqueeComponentIds(instance, meshes, granularity, marquee, rect, camera, method, coverage, sectionCut(section)).flatMap((id) => {
      const target = world3dComponentInteractionTarget([instance], meshes, instance.id, granularity, id)?.id;
      return target ? [{ objectId: instance.id, id, target }] : [];
    }),
  );
}

/** 🎯️ The marquee's merge on authored targets, told back as the components they name. */
export function mergeReferencedMarqueeComponents(
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
  granularity: string,
  mode: MergeMode,
  current: readonly string[],
  hits: readonly World3dAuthoredComponent[],
): readonly World3dAuthoredComponent[] {
  const authored = world3dAuthoredComponents(instances, meshes, granularity);
  return mergeIdSet(mode, current, hits.map((hit) => hit.target)).flatMap((target) => authored.get(target) ?? []);
}

/** 📍️ Whether the marquee covers a world point; what lies behind the eye is never covered. */
export function marqueeCoversWorldPointV1(marquee: readonly SelectionMarqueePoint[], rect: DOMRect, camera: ThreeCamera, method: SelectionMarqueeMethod): (point: readonly [number, number, number]) => boolean {
  return (point) => {
    const seen = new Vector3(...point).project(camera);
    return Math.abs(seen.z) <= 1 && pointInMarqueeRegion(((seen.x + 1) / 2) * rect.width, ((1 - seen.y) / 2) * rect.height, method, marquee);
  };
}

export function resolveMarqueeInstanceIds(
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
  marquee: readonly SelectionMarqueePoint[],
  rect: DOMRect,
  camera: ThreeCamera,
  method: SelectionMarqueeMethod,
  coverage: SelectionMarqueeCoverage,
  section?: World3dSection,
): readonly string[] {
  const meshById = new Map(meshes.map((mesh) => [mesh.id, mesh]));
  const cut = sectionCut(section);
  const hits: string[] = [];
  const localCorners = selectionLocalCorners();
  instances.forEach((instance, index) => {
    const mesh = meshById.get(instance.meshId ?? instance.id);
    const corners = keptInstanceCorners(instance, mesh, [instance.x ?? index, instance.y ?? 0, instance.z ?? 0], cut, localCorners(mesh));
    if (pointsSatisfyMarquee(screenPoints(corners, camera, rect), method, marquee, coverage)) hits.push(instance.id);
  });
  return hits;
}

/** 🎯️ Screen pixels a click may miss a projected box by and still pick it — thin columns project a few pixels wide. */
export const WORLD3D_PICK_TOLERANCE_PX = 4;

/** 📏️ Screen distance from a click to the axis-aligned box of projected corners; zero inside, `Infinity` without corners. */
export function world3dProjectedAabbGap(click: { readonly x: number; readonly y: number }, corners: readonly (readonly [number, number])[]): number {
  if (corners.length === 0) return Infinity;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const [x, y] of corners) {
    if (x < minX) minX = x;
    if (y < minY) minY = y;
    if (x > maxX) maxX = x;
    if (y > maxY) maxY = y;
  }
  return Math.hypot(Math.max(minX - click.x, 0, click.x - maxX), Math.max(minY - click.y, 0, click.y - maxY));
}

/** 🖱️ Whether a host-local click sits inside the axis-aligned screen box of projected mesh corners, grown by `tolerancePx`. */
export function world3dProjectedAabbContainsClick(
  click: { readonly x: number; readonly y: number },
  corners: readonly (readonly [number, number])[],
  tolerancePx: number = WORLD3D_PICK_TOLERANCE_PX,
): boolean {
  return world3dProjectedAabbGap(click, corners) <= tolerancePx;
}

/** 🖱️ Best projected AABB for the click: boxes containing it beat padded near-misses, then the nearest box edge, then the camera depth; empty space returns null. */
export function resolveClickInstanceIdFromProjected(
  click: { readonly x: number; readonly y: number },
  candidates: readonly { readonly id: string; readonly corners: readonly (readonly [number, number])[]; readonly depth: number }[],
): string | null {
  let bestId: string | null = null;
  let bestGap = Infinity;
  let bestDepth = Infinity;
  for (const candidate of candidates) {
    const gap = world3dProjectedAabbGap(click, candidate.corners);
    if (gap > WORLD3D_PICK_TOLERANCE_PX) continue;
    if (gap < bestGap || (gap === bestGap && candidate.depth < bestDepth)) {
      bestGap = gap;
      bestDepth = candidate.depth;
      bestId = candidate.id;
    }
  }
  return bestId;
}

/** 🎯️ The instance whose triangles the camera ray through a click meets first. A box says too little where parts share one origin, as the walls and the roof of a building do. */
export function drawnInstanceIdAt(
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
  click: SelectionMarqueePoint,
  rect: DOMRect,
  camera: ThreeCamera,
  section?: World3dSection,
): string | null {
  const ray = worldRayFromNdc((click.x / rect.width) * 2 - 1, -((click.y / rect.height) * 2 - 1), camera);
  return ray ? raycastSurfaceHit(ray, instances, meshes, sectionCut(section))?.id ?? null : null;
}

/** 🖱️ The instance a click means: the one drawn there, else the best projected box, which also serves near misses and an instance whose triangles are not known here. */
export function resolveClickInstanceId(
  instances: readonly WorldInstanceRecord[],
  meshes: readonly WorldMeshRecord[],
  click: SelectionMarqueePoint,
  rect: DOMRect,
  camera: ThreeCamera,
  section?: World3dSection,
): string | null {
  const meshById = new Map(meshes.map((mesh) => [mesh.id, mesh]));
  const cut = sectionCut(section);
  const cam = camera.position;
  const localCorners = selectionLocalCorners();
  const candidates: { id: string; corners: readonly (readonly [number, number])[]; depth: number; unknown: boolean }[] = [];
  instances.forEach((instance, index) => {
    if (instance.provisional) return;
    const position = (instance.position ?? [instance.x ?? index, instance.y ?? 0, instance.z ?? 0]) as [number, number, number];
    const mesh = meshById.get(instance.meshId ?? instance.id);
    candidates.push({
      id: instance.id,
      unknown: !mesh?.data?.positions.length,
      corners: screenPoints(keptInstanceCorners(instance, mesh, position, cut, localCorners(mesh)), camera, rect),
      depth: Math.hypot(...placeInstance(instance, position)([0, 0, 0]).toArray().map((value, axis) => value - [cam.x, cam.y, cam.z][axis]!)),
    });
  });
  const unknown = candidates.some((candidate) => candidate.unknown && world3dProjectedAabbGap(click, candidate.corners) === 0);
  return (unknown ? null : drawnInstanceIdAt(instances, meshes, click, rect, camera, section)) ?? resolveClickInstanceIdFromProjected(click, candidates);
}

type OrbitTarget = { readonly target: { toArray(): number[] } };
const liveCameraTargets = new WeakMap<ThreeCamera, OrbitTarget>();

/** 🔭️ Remembers which orbit controls aim `camera`, so a gesture reads the target the rig holds now. */
export function trackWorld3dCameraTarget(camera: ThreeCamera, controls: OrbitTarget | null): void {
  if (controls) liveCameraTargets.set(camera, controls);
  else liveCameraTargets.delete(camera);
}

/** 🎥️ The pose of the LIVE camera a gesture was made with: auto-fit moves the camera without a `setCamera`, so no stored pose can stand in for it. `fallbackTarget` serves a camera no controls aim.
 * @see ../🧬️schema/🧭️engagement/🔣️.json */
export function world3dPointerCamera(camera: ThreeCamera, fallbackTarget: readonly number[]) {
  return {
    position: camera.position.toArray(),
    target: liveCameraTargets.get(camera)?.target.toArray() ?? [...fallbackTarget],
    up: camera.up.toArray(),
    projection: (camera as { readonly isOrthographicCamera?: boolean }).isOrthographicCamera ? "orthographic" as const : "perspective" as const,
  };
}

export function CameraRefBridge({ cameraRef }: { readonly cameraRef: React.MutableRefObject<ThreeCamera | null> }) {
  const camera = useThree((state) => state.camera);
  const controls = useThree((state) => state.controls) as OrbitTarget | null;
  useEffect(() => {
    cameraRef.current = camera;
    trackWorld3dCameraTarget(camera, controls);
  }, [camera, cameraRef, controls]);
  return null;
}

/** 🧭️ Registers this window's live camera and entity data as the introduction demonstration
 * engine's resolver for `windowElementId(windowInstanceId)` — the same element id `windowElementId(kind.id)`
 * builds for authoring (see `mit-bestand/demonstrator/🪧️brand.ts`). Only the base (non-split) window instance
 * registers under its exact kind id this way, since `windowInstanceId` equals `kind.id` verbatim for it;
 * a split/spawned extra instance registers under its own instance id instead (last-write-wins if multiple
 * instances of a kind are open — acceptable for a single demonstration target, not a general
 * multi-instance broadcast). Supports `scenePoint` (raw 3D → screen), `canvasPoint` (ground-plane 2D →
 * screen, z = 0), and `entity` for domains `"vortex"` (`WorldVortexRecord.fullId`), `"object"`
 * (`WorldInstanceRecord.id`, reveal-cutoff-hidden instances resolve to null), and `"attraction"`
 * (`WorldAttractionRecord.id`, exposes a `polyline` of its projected endpoints for `Curve` targeting) —
 * `entity: "*"` picks whichever visible record projects nearest the window's own viewport center. Reads
 * the latest arrays via a ref so the registration effect (keyed on camera/gl/window id, not on scene data)
 * never has to re-run just because the scene updated. */
export function IntroductionWorldResolverBridge({
  windowInstanceId,
  vortices,
  instances,
  attractions,
}: {
  readonly windowInstanceId: string;
  readonly vortices: readonly WorldVortexRecord[];
  readonly instances: readonly WorldInstanceRecord[];
  readonly attractions: readonly WorldAttractionRecord[];
}) {
  const camera = useThree((state) => state.camera);
  const gl = useThree((state) => state.gl);
  const dataRef = useRef({ vortices, instances, attractions });
  dataRef.current = { vortices, instances, attractions };

  useEffect(() => {
    const windowId = windowElementId(windowInstanceId);
    const project = (position: readonly [number, number, number]): { readonly x: number; readonly y: number; readonly visible: boolean } => {
      const projected = new Vector3(...cadVec3ToThree(position)).project(camera);
      if (projected.z >= 1 || Math.abs(projected.x) > 1.05 || Math.abs(projected.y) > 1.05) return { x: 0, y: 0, visible: false };
      const rect = gl.domElement.getBoundingClientRect();
      const { x, y } = ndcToViewportPoint(projected, rect);
      return { x, y, visible: true };
    };
    const nearestToCenter = <T,>(
      records: readonly T[],
      positionOf: (record: T) => readonly [number, number, number],
    ): { readonly record: T; readonly projected: { readonly x: number; readonly y: number } } | null => {
      const rect = gl.domElement.getBoundingClientRect();
      const centerX = rect.left + rect.width / 2;
      const centerY = rect.top + rect.height / 2;
      let best: { record: T; projected: { x: number; y: number } } | null = null;
      let bestDistance = Infinity;
      for (const record of records) {
        const projected = project(positionOf(record));
        if (!projected.visible) continue;
        const distance = Math.hypot(projected.x - centerX, projected.y - centerY);
        if (distance < bestDistance) {
          bestDistance = distance;
          best = { record, projected };
        }
      }
      return best;
    };
    const instancePosition = (instance: WorldInstanceRecord): readonly [number, number, number] => instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0];
    const attractionMidpoint = (attraction: WorldAttractionRecord): readonly [number, number, number] => [
      (attraction.from[0] + attraction.to[0]) / 2,
      (attraction.from[1] + attraction.to[1]) / 2,
      (attraction.from[2] + attraction.to[2]) / 2,
    ];

    return registerIntroductionSurfaceResolver(windowId, {
      scenePoint: project,
      canvasPoint: (x, y) => project([x, y, 0]),
      entity: (domain, entity): IntroductionResolvedGeometry | null => {
        const { vortices: liveVortices, instances: liveInstances, attractions: liveAttractions } = dataRef.current;
        if (domain === "vortex") {
          if (entity === "*") {
            const nearest = nearestToCenter(liveVortices, (vortex) => vortex.position);
            return nearest ? { point: nearest.projected, visible: true } : null;
          }
          const vortex = liveVortices.find((candidate) => candidate.fullId === entity);
          if (!vortex) return null;
          const projected = project(vortex.position);
          return projected.visible ? { point: projected, visible: true } : null;
        }
        if (domain === "object") {
          const visibleInstances = liveInstances;
          if (entity === "*") {
            const nearest = nearestToCenter(visibleInstances, instancePosition);
            return nearest ? { point: nearest.projected, visible: true } : null;
          }
          const instance = visibleInstances.find((candidate) => candidate.id === entity);
          if (!instance) return null;
          const projected = project(instancePosition(instance));
          return projected.visible ? { point: projected, visible: true } : null;
        }
        if (domain === "attraction") {
          const attraction = entity === "*" ? nearestToCenter(liveAttractions, attractionMidpoint)?.record : liveAttractions.find((candidate) => candidate.id === entity);
          if (!attraction) return null;
          const from = project(attraction.from);
          const to = project(attraction.to);
          if (!from.visible || !to.visible) return null;
          return { point: { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 }, polyline: [from, to], visible: true };
        }
        return null;
      },
    });
  }, [camera, gl, windowInstanceId]);
  return null;
}

/** 🎯️ Widens Line/Points raycast hit area so thin edge/vertex geometry is reliably pickable without stealing face clicks. */
export function RaycasterPickTuning() {
  const raycaster = useThree((state) => state.raycaster);
  const camera = useThree((state) => state.camera);
  const height = useThree((state) => state.size.height);
  const controls = useThree((state) => state.controls as { readonly target?: Vector3 } | null);
  useFrame(() => {
    const distance = controls?.target ? camera.position.distanceTo(controls.target) : camera.position.length();
    raycaster.params.Line = { threshold: world3dPickThresholdWorld(WORLD3D_TOOL_PICK_TOLERANCE_PX.edge, camera, distance, height) };
    raycaster.params.Points = { threshold: world3dPickThresholdWorld(WORLD3D_TOOL_PICK_TOLERANCE_PX.vertex, camera, distance, height) };
  });
  return null;
}

export function WorldGumballHitStamp({
  target,
  active,
  hostRef,
}: {
  readonly target?: readonly [number, number, number];
  readonly active: boolean;
  readonly hostRef: React.RefObject<HTMLDivElement | null>;
}) {
  const camera = useThree((state) => state.camera);
  const size = useThree((state) => state.size);
  useFrame(() => {
    const el = hostRef.current;
    if (!el) return;
    if (!active || !target) {
      if (el.getAttribute("data-gumball-hits") !== "[]") el.setAttribute("data-gumball-hits", "[]");
      return;
    }
    const origin = new Vector3(target[0], target[1], target[2]);
    const scale = Math.max(camera.position.distanceTo(origin) / 8, 1e-4);
    const tip = 0.85;
    const handles = [
      { kind: "moveX", x: target[0] + scale * tip, y: target[1], z: target[2] },
      { kind: "moveY", x: target[0], y: target[1] + scale * tip, z: target[2] },
      { kind: "moveZ", x: target[0], y: target[1], z: target[2] + scale * tip },
      { kind: "origin", x: target[0], y: target[1], z: target[2] },
    ];
    const hits = handles.map((handle) => {
      const projected = new Vector3(handle.x, handle.y, handle.z).project(camera);
      return {
        kind: handle.kind,
        sx: Math.round((projected.x * 0.5 + 0.5) * size.width),
        sy: Math.round((-projected.y * 0.5 + 0.5) * size.height),
        ndcZ: Number(projected.z.toFixed(3)),
      };
    });
    const next = JSON.stringify(hits);
    if (el.getAttribute("data-gumball-hits") !== next) el.setAttribute("data-gumball-hits", next);
  });
  return null;
}

export function WorldVortexHitStamp({
  vortices,
  hostRef,
}: {
  readonly vortices: readonly WorldVortexRecord[];
  readonly hostRef: React.RefObject<HTMLDivElement | null>;
}) {
  const camera = useThree((state) => state.camera);
  const size = useThree((state) => state.size);
  useFrame(() => {
    const el = hostRef.current;
    if (!el) return;
    const hits = vortices.map((vortex) => {
      const projected = new Vector3(vortex.position[0], vortex.position[1], vortex.position[2]).project(camera);
      return {
        fullId: vortex.fullId,
        x: vortex.position[0],
        y: vortex.position[1],
        z: vortex.position[2],
        sx: Math.round((projected.x * 0.5 + 0.5) * size.width),
        sy: Math.round((-projected.y * 0.5 + 0.5) * size.height),
        ndcZ: Number(projected.z.toFixed(3)),
      };
    });
    const next = JSON.stringify(hits);
    if (el.getAttribute("data-vortex-hits") !== next) el.setAttribute("data-vortex-hits", next);
  });
  return null;
}

export function paneSuffixFromSurfaceId(surfaceId?: string): string | undefined {
  if (!surfaceId) return undefined;
  const slash = surfaceId.lastIndexOf("/");
  return slash >= 0 ? surfaceId.slice(slash + 1) : surfaceId;
}

/** 📡️ World-space camera ray through an NDC point — orthographic uses parallel near→far unproject rays;
 * perspective uses the pinhole from `camera.position`. Duck-types `isOrthographicCamera` (not `instanceof`) so
 * R3F-swapped cameras stay correct. */
export function worldRayFromNdc(ndcX: number, ndcY: number, camera: ThreeCamera): { origin: Vector3; direction: Vector3 } | null {
  const ortho = camera as OrthographicCamera & { readonly isOrthographicCamera?: boolean };
  if (ortho.isOrthographicCamera) {
    const origin = new Vector3(ndcX, ndcY, -1).unproject(camera);
    const direction = new Vector3(ndcX, ndcY, 1).unproject(camera).sub(origin);
    if (direction.lengthSq() < 1e-12) return null;
    return { origin, direction: direction.normalize() };
  }
  const origin = camera.position.clone();
  const direction = new Vector3(ndcX, ndcY, 0.5).unproject(camera).sub(origin);
  if (direction.lengthSq() < 1e-12) return null;
  return { origin, direction: direction.normalize() };
}

/** 🎯️ Intersects the camera ray through a client point with the world Z=0 ground plane (catalogue drop + face drag). */
export function raycastGroundPoint(clientX: number, clientY: number, hostRect: DOMRect, camera: ThreeCamera): [number, number, number] | null {
  return raycastWorldPlanePoint(clientX, clientY, hostRect, camera, 2, 0);
}

/** 🕹️ The `position` an engagement's pointer sends, for a press and a move alike: on a `pointer-axis` record the point of
 * that line closest to the pointer ray (`[]` when the ray runs along it), else the ground point; `null` sends nothing. */
export function world3dEngagementPoint(clientX: number, clientY: number, hostRect: DOMRect, camera: ThreeCamera, preview: readonly WorldEngagementPreviewItem[] | undefined): readonly number[] | null {
  const drag = preview?.find((item) => item.kind === "pointer-axis");
  if (drag?.kind !== "pointer-axis") return raycastGroundPoint(clientX, clientY, hostRect, camera);
  if (hostRect.width <= 0 || hostRect.height <= 0) return null;
  const ray = worldRayFromNdc(((clientX - hostRect.left) / hostRect.width) * 2 - 1, -(((clientY - hostRect.top) / hostRect.height) * 2 - 1), camera);
  if (!ray) return null;
  return world3dAxisPointerV1([ray.origin.x, ray.origin.y, ray.origin.z], [ray.direction.x, ray.direction.y, ray.direction.z], drag.origin, drag.axis) ?? [];
}

/** 🔢️ The revision of the preview a pointer's point is computed from: its `pointer-axis` record's, 0 without one. The engine ignores a pointer of an outdated revision. */
export function world3dEngagementRevision(preview: readonly WorldEngagementPreviewItem[] | undefined): number {
  const drag = preview?.find((item) => item.kind === "pointer-axis");
  return drag?.kind === "pointer-axis" ? (drag.revision ?? 0) : 0;
}

/** 📐️ Intersects the client ray with the coordinate plane at a fixed axis value. */
export function raycastWorldPlanePoint(clientX: number, clientY: number, hostRect: DOMRect, camera: ThreeCamera, axis: 0 | 1 | 2, coordinate: number): [number, number, number] | null {
  if (hostRect.width <= 0 || hostRect.height <= 0) return null;
  const ndcX = ((clientX - hostRect.left) / hostRect.width) * 2 - 1;
  const ndcY = -(((clientY - hostRect.top) / hostRect.height) * 2 - 1);
  const ray = worldRayFromNdc(ndcX, ndcY, camera);
  if (!ray) return null;
  const direction = ray.direction.getComponent(axis);
  if (Math.abs(direction) < 1e-6) return null;
  const t = (coordinate - ray.origin.getComponent(axis)) / direction;
  if (t < 0) return null;
  const hit = ray.origin.add(ray.direction.multiplyScalar(t));
  const point: [number, number, number] = [hit.x, hit.y, hit.z];
  point[axis] = coordinate;
  return point;
}
//#endregion 🔖️World3dHost
