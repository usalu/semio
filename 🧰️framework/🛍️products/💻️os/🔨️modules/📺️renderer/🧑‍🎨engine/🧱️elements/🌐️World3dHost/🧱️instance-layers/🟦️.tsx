/** 🧱️ The instances layer and the mesh visuals hook of {@link ../🟦️.tsx | World3dHost}.
 *
 * 🧱️ The scene gumball (`🎛️scene-gumball`), instance node (`🧊️instance-node`), point-cloud layer
 * (`☁️point-cloud-layer`), vortex markers (`🌪️vortex-markers`) and instance chrome store
 * (`🪟️instance-chrome-store`) live in the child folders beside this file; `World3dHost` re-exports
 * the public names from the module that owns each of them.
 */
import { type WorldImageTextures } from "../🎨️mesh-render/🖼️image-store/🟦️.ts";
import { worldInstanceOpacityRequiresNodeV1 } from "../🎨️mesh-render/🌫️instance-opacity/🟦️.ts";

import type { PreviewChannel } from "../../🛠️ShellHelpers/👻️preview-peers/🟦️.ts";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { hopTrace } from "@semio-tech/framework-trace";

// #region 🔌️Adapters
import { reactHostPort, type GumballHandleKind, type GumballPose, type UnifiedGumballProps, BufferGeometry, Group } from "@semio-tech/ui-react";

// #endregion 🔌️Adapters
import { type World3dSubElementPaint } from "../📏️modelling/🟦️.tsx";
import { type MergeMode } from "@semio-tech/framework";
import { worldProjectionGumballPlane, WorldLayerStack, type WorldProjectionSpec } from "@semio-tech/framework/infinite/world/r3f";
import { type WorldEnvironmentRecord, type WorldHoverComponent, type WorldInstanceRecord, type WorldMeshData, type WorldMeshRecord, type WorldSelectionRecord } from "../🔭️scene-schema/🟦️.ts";
import { useThree } from "../🎨️mesh-render/🟦️.tsx";
import { type MeshStylePalette } from "../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { buildMeshVisuals, disposeMeshVisuals, emptyMeshVisuals, worldMeshImageSignature, type MeshVisuals, type VertexPickData } from "../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { parseWorldViewOptions, worldDefaultEdgesShown } from "../🌤️view-environment/🟦️.ts";
import { worldInstanceRootPoseV1, worldMatrixMirrors, writeWorldInstanceRootPose } from "./🔢️instance-matrix/🟦️.ts";
import { worldHoveredInstanceIds, worldInstanceAliases, worldInstanceByIdV1, worldInstanceIdSet } from "./🔖️instance-aliases/🟦️.ts";
import { world3dAuthoredComponents, world3dComponentInteractionTarget, world3dInstanceHoverGroups, world3dSelectedComponentIdsByInstanceV1 } from "../🔗️instance-selection/🟦️.ts";
import { applyGumballLivePreviewDeltaToPose, gumballCommitAnsweredV1, clearWorldGumballTransformPreview, gumballLivePreviewDeltaBetweenPoses, isWorldInstanceRootObject3D, isWorldTransformGumballMode, setWorldGumballTransformPreview, worldComponentScaleFrameV1, worldGumballConfigForProjection, type WorldGumballLivePose, type WorldGumballTransformPreview, type WorldPaintOrigin } from "../🧮️gumball-math/🟦️.ts";
import { componentPickMergeMode, resolveWorldMergeMode } from "../🎯️marquee-and-bridges/🟦️.tsx";
import { SceneGumball } from "./🎛️scene-gumball/🟦️.tsx";
import { createWorldComponentPreview } from "./🧬️component-preview/🟦️.ts";
import { componentPreviewTargetsV1, createComponentPreviewGroupV1 } from "./🤝️component-preview-group/🟦️.ts";
import { createComponentVisualBarrierV1 } from "./🤝️component-preview-group/🧱️visual-barrier.ts";
import { worldTextureRetryMatchesV1 } from "./🧶️texture-retry/🟦️.ts";
import type { WorldGumballLivePreviewDelta } from "../🧮️gumball-math/🟦️.ts";
import { WorldBrushOutline, type WorldBrushOutlineHandle } from "./🖌️brush-outline/🟦️.tsx";
import type { WorldGumballReadoutStateV1 } from "../🔐️gumball-lock/🟦️.ts";
import { WORLD_INSTANCE_UNIT_SCALE, WORLD_NO_COMPONENT_IDS, WorldInstanceNode, worldInstancePosition, worldInstanceQuaternion } from "./🧊️instance-node/🟦️.tsx";
import { createWorldInstanceChromeStore, worldHoverPaintIdV1, WorldInstanceChromeContext } from "./🪟️instance-chrome-store/🟦️.ts";
import { planWorldInstanceDraws, worldComponentSplitIds, WORLD_INSTANCE_BATCH_THRESHOLD, type WorldBatchStatus } from "./🧩️instance-batches/🟦️.ts";
import { WorldMergedLayer } from "./🧩️merged-layer/🟦️.tsx";
import { useCelebratingWorldInstanceIds } from "../🎨️mesh-render/🎊️instance-celebration/🟦️.ts";
import { WorldInstanceBatchLayer } from "./🧩️instance-batch-layer/🟦️.tsx";
import { ToolRunProvisionalIdsContext } from "../⏯️tool-run-trace/🟦️.tsx";

//#region 🔖️World3dHost
//#region WorldInstancesLayer
/** 📏️ Above this many meshes their visuals are built in slices of {@link WORLD_MESH_BUILD_SLICE_MS}, so a large document draws as it arrives. */
export const WORLD_MESH_BUILD_THRESHOLD = 512;
const WORLD_MESH_BUILD_SLICE_MS = 8;
const WORLD_COMPONENT_PREVIEW_SLICE_MS = 4;
const WORLD_COMPONENT_PREVIEW_MAX_STEPS = 1024;

/** 🧊️ Retains the viewport's existing visual leases for both drawing and accessible publication status. A mesh still waiting for its slice is absent, or keeps its previous visual; a newer mesh list replaces what was waiting. */
const visualRevisions = new WeakMap<MeshVisuals, number>();
type VisualBarrier = ReturnType<typeof createComponentVisualBarrierV1<MeshVisuals>>;
type VisualOwner = { barrier: VisualBarrier | null; refresh: () => void; current: ReadonlyMap<string, MeshVisuals> | null; retry: Map<string, MeshVisuals> };
const visualOwners = new WeakMap<ReadonlyMap<string, MeshVisuals>, VisualOwner>();

/** 🔁️ Retries cancelled or failed texture appearances while the same surface owns the visual map. */
export function retryWorldTextures(visuals: ReadonlyMap<string, MeshVisuals>): void {
  const owner = visualOwners.get(visuals);
  if (!owner || owner.current !== visuals) return;
  for (const [id, visual] of visuals) if (visual.appearance?.fault === "cancelled" || visual.appearance?.textureFault) owner.retry.set(id, visual);
  if (owner.retry.size) owner.refresh();
}
function releaseVisualBarrier(owner: VisualOwner, barrier: VisualBarrier): void {
  if (owner.barrier !== barrier) return;
  owner.barrier = null;
  for (const visual of barrier.take().values()) disposeMeshVisuals(visual);
  owner.refresh();
}
/** 🤝️ Holds component visuals until their replacements can be published together. */
export function holdWorldComponentVisualsV1(visuals: ReadonlyMap<string, MeshVisuals>, ids: readonly string[]): (() => void) | undefined {
  const owner = visualOwners.get(visuals);
  if (!owner || owner.current !== visuals || owner.barrier || ids.some(id => !visuals.has(id))) return undefined;
  const barrier = createComponentVisualBarrierV1(new Map(ids.map(id => [id, visuals.get(id)!])));
  owner.barrier = barrier;
  return () => releaseVisualBarrier(owner, barrier);
}

export function useWorldMeshVisuals(meshes:readonly WorldMeshRecord[], revision:number, imageTextures?:WorldImageTextures):Map<string,MeshVisuals>{
  const meshVisualsRef = useRef(new Map<string, MeshVisuals>());
  const retiredMeshVisualsRef = useRef<MeshVisuals[]>([]);
  const pendingRef = useRef(false);
  const [slice, setSlice] = useState(0);
  const visualOwner = useRef<VisualOwner>({ barrier: null, refresh: () => {}, current: null, retry: new Map() });
  visualOwner.current.refresh = () => setSlice(value => value + 1);
  const meshVisuals = useMemo(() => {
    const held = meshVisualsRef.current;
    const next = new Map<string, MeshVisuals>();
    const closeSpan = hopTrace.open("mesh.decode", { meshes: meshes.length });
    const deadline = meshes.length > WORLD_MESH_BUILD_THRESHOLD ? performance.now() + WORLD_MESH_BUILD_SLICE_MS : Infinity;
    let built = 0;
    const images = new Map(meshes.flatMap((mesh) => (mesh.image ? [[mesh.id, { ...mesh.image, key: mesh.content ?? mesh.image.base64 }] as const] : [])));
    let waiting = 0;
    let barrier = visualOwner.current.barrier;
    if (barrier && [...barrier.ids()].some(id => !meshes.some(mesh => mesh.id === id))) {
      for (const candidate of barrier.take().values()) retiredMeshVisualsRef.current.push(candidate);
      visualOwner.current.barrier = barrier = null;
    }
    for (const mesh of meshes) {
      const existing = held.get(mesh.id);
      const retry = worldTextureRetryMatchesV1(visualOwner.current.retry, mesh.id, existing);
      if (existing && barrier?.has(mesh.id) && existing === barrier.original(mesh.id)) {
        const candidate = barrier.candidate(mesh.id);
        const signature = worldMeshImageSignature(mesh, images);
        if (existing.record === mesh && (existing.images ?? "") === signature) {
          const stale = barrier.discard(mesh.id); if (stale) retiredMeshVisualsRef.current.push(stale);
        } else if (!candidate || candidate.record !== mesh || (candidate.images ?? "") !== signature) {
          const stale = barrier.discard(mesh.id); if (stale) retiredMeshVisualsRef.current.push(stale);
          if (built > 0 && performance.now() >= deadline) waiting += 1;
          else {
            let prepared: MeshVisuals;
            try { prepared = buildMeshVisuals(mesh, images, existing, imageTextures); } catch (error) { prepared = emptyMeshVisuals(mesh, error instanceof Error ? error.message : String(error)); }
            if (prepared.geometry) { const prior = barrier.replace(mesh.id, prepared); if (prior) retiredMeshVisualsRef.current.push(prior); }
            else retiredMeshVisualsRef.current.push(prepared);
            built += 1;
          }
        }
        next.set(mesh.id, existing);
        continue;
      }
      if (existing && !retry && existing.record === mesh && (existing.images ?? "") === worldMeshImageSignature(mesh, images)) {
        visualRevisions.set(existing, revision);
        next.set(mesh.id, existing);
        continue;
      }
      if (built > 0 && performance.now() >= deadline) {
        waiting += 1;
        if (existing) next.set(mesh.id, existing);
        continue;
      }
      if (existing) retiredMeshVisualsRef.current.push(existing);
      visualOwner.current.retry.delete(mesh.id);
      try{next.set(mesh.id, buildMeshVisuals(mesh, images, existing, imageTextures, retry));}catch(error){next.set(mesh.id,emptyMeshVisuals(mesh,error instanceof Error?error.message:String(error)));}
      const visual = next.get(mesh.id); if (visual) visualRevisions.set(visual, revision);
      built += 1;
    }
    for (const [meshId, existing] of held) if (!next.has(meshId)) retiredMeshVisualsRef.current.push(existing);
    if (barrier?.ready()) {
      for (const [id, candidate] of barrier.take()) {
        const original = next.get(id); if (original) retiredMeshVisualsRef.current.push(original);
        visualRevisions.set(candidate, revision);
        next.set(id, candidate);
      }
      visualOwner.current.barrier = null;
    }
    for (const id of visualOwner.current.retry.keys()) if (!meshes.some(mesh => mesh.id === id)) visualOwner.current.retry.delete(id);
    visualOwners.set(next, visualOwner.current);
    visualOwner.current.current = next;
    meshVisualsRef.current = next;
    pendingRef.current = waiting > 0 || (!visualOwner.current.barrier && visualOwner.current.retry.size > 0);
    closeSpan({ built, kept: meshes.length - built - waiting });
    return next;
  }, [meshes, revision, slice, imageTextures]);
  useEffect(() => {
    const retired = retiredMeshVisualsRef.current;
    retiredMeshVisualsRef.current = [];
    for (const entry of retired) disposeMeshVisuals(entry);
    if (!pendingRef.current) return undefined;
    const timer = setTimeout(() => setSlice((count) => count + 1));
    return () => clearTimeout(timer);
  }, [meshVisuals]);
  useEffect(
    () => () => {
      const barrier = visualOwner.current.barrier;
      visualOwner.current.barrier = null;
      visualOwner.current.current = null;
      visualOwner.current.retry.clear();
      if (barrier) for (const entry of barrier.take().values()) disposeMeshVisuals(entry);
      for (const entry of meshVisualsRef.current.values()) disposeMeshVisuals(entry);
      meshVisualsRef.current = new Map();
      for (const entry of retiredMeshVisualsRef.current) disposeMeshVisuals(entry);
      retiredMeshVisualsRef.current = [];
    },
    [],
  );
  return meshVisuals;
}

/** 🧊️ The instances layer. Memoized: a host re-render that changes no input (a camera gesture's navigation flags, a settled camera pose) skips it, and its nodes keep their props. */
export const WorldInstancesLayer = reactHostPort.memo(function WorldInstancesLayer({
  meshVisuals,
  sceneRevision,
  committedRevision,
  instances,
  meshes,
  selection,
  windowInstanceId,
  interactionDomainId,
  persistentSelectionMode,
  palette,
  projectionSpec,
  onInstancePointerDown,
  onInstancePointerMove,
  onLocalHoverRelease,
  onLocalHoverInvalidated,
  onHoverPaint,
  onWorldPick,
  onComponentHover,
  onPaintAt,
  gumballDragActive,
  controllerId,
  gumballPreviewSourceId,
  sharedGumballPreview,
  onGumballDraggingChanged,
  onGumballHandleHit,
  onGumballReadout,
  gumballLiveDispatch,
  onGumballDragStart,
  onGumballDrag,
  onGumballDragEnd,
  onGumballDragCancel,
  onFaceDragStart,
  mergedComponentIds,
  mergedInstanceIds,
  mergedComponentTargets,
  blockPick,
  environment,
  subElementPaint,
  onBatchStatus,
}: {
  readonly meshVisuals:ReadonlyMap<string,MeshVisuals>;
  readonly sceneRevision?: number;
  readonly committedRevision?: string;
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshes: readonly WorldMeshRecord[];
  readonly selection: WorldSelectionRecord;
  readonly windowInstanceId?: string | null;
  readonly interactionDomainId?: string | null;
  /** 🐚️ This shell's own `SelectionModeStore` value — see `resolveWorldMergeMode`'s doc. */
  readonly persistentSelectionMode: MergeMode;
  readonly palette: MeshStylePalette;
  readonly projectionSpec?: WorldProjectionSpec;
  readonly onInstancePointerDown: (id: string, index: number, event: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean }) => void;
  readonly onInstancePointerMove: (id: string | null) => void;
  /** 🎯️ Subscribes a "the pointer left this pane" listener; returns the unsubscribe. The host fires it
   * from the canvas root's `pointerleave` so the layer withdraws its local hover claim. */
  readonly onLocalHoverRelease?: (listener: () => void) => () => void;
  readonly onLocalHoverInvalidated?: (ownsAuthoredHover: boolean) => void;
  /** 🩺️ What the hover chrome currently paints (raycast claim merged with the guest echo) — the host
   * mirrors it onto `data-hover-paint-id` so a probe reads the painted hover, not only the echoed one. */
  readonly onHoverPaint?: (id: string | null) => void;
  readonly onWorldPick: (args: { granularity: string; id: number; merge: string; objectId?: string }) => void;
  readonly onComponentHover: (args: { objectId: string; mode: string; id: number } | null) => void;
  readonly onPaintAt?: (objectId: string, u: number, v: number, origin: WorldPaintOrigin) => void;
  readonly gumballDragActive: boolean;
  readonly controllerId: PreviewChannel;
  readonly gumballPreviewSourceId: string;
  readonly sharedGumballPreview: WorldGumballTransformPreview | null;
  readonly onGumballDraggingChanged: (dragging: boolean) => void;
  readonly onGumballHandleHit?: (kind: GumballHandleKind | null) => void;
  readonly onGumballReadout?: (state: WorldGumballReadoutStateV1 | null) => void;
  /** ⚡️ The document owns the mid-drag pose (see `WorldSelectionRecord.gumballLiveDispatch`): no local
   * instance preview is written or shared, the instances draw whatever `instancesJson` says. */
  readonly gumballLiveDispatch: boolean;
  readonly onGumballDragStart?: (kind: GumballHandleKind, before: GumballPose) => void;
  readonly onGumballDrag?: (kind: GumballHandleKind, pose: GumballPose) => void;
  readonly onGumballDragEnd: (kind: GumballHandleKind, before: GumballPose, after: GumballPose) => Promise<boolean> | void;
  readonly onGumballDragCancel: NonNullable<UnifiedGumballProps["onDragCancel"]>;
  readonly onFaceDragStart?: (args: { objectId: string; faceId: number; normal: readonly [number, number, number]; point: readonly [number, number, number]; faceExtent?: readonly [number, number] }) => void;
  /** 🧬️ Live drag-preview merged component id set (null when no marquee drag is in progress). */
  readonly mergedComponentIds?: readonly number[] | null;
  /** 🤝️ Live drag-preview merged whole-instance id set (null when no marquee drag is in progress). */
  readonly mergedInstanceIds?: readonly string[] | null;
  /** 🏷️ Live drag-preview merged authored component targets across all instances (null when none). */
  readonly mergedComponentTargets?: readonly string[] | null;
  /** 🔳️ Disables instance picking; passed for brush engagements so a click meant for a vortex marker can't fall through and select/gumball the underlying object instead. */
  readonly blockPick?: boolean;
  readonly environment?: WorldEnvironmentRecord | null;
  readonly subElementPaint: World3dSubElementPaint;
  readonly onBatchStatus?: (status: WorldBatchStatus | null) => void;
}) {
  const meshById = useMemo(() => new Map(meshes.map((mesh) => [mesh.id, mesh])), [meshes]);
  const [localHoveredComponent, setLocalHoveredComponent] = useState<WorldHoverComponent | null>(null);
  const onComponentHoverPainted = useCallback(
    (args: { objectId: string; mode: string; id: number } | null) => {
      setLocalHoveredComponent((prior) => {
        const next = args && args.mode !== "mesh" && args.mode !== "object" ? args : null;
        if (prior === next || (prior && next && prior.objectId === next.objectId && prior.mode === next.mode && prior.id === next.id)) return prior;
        return next;
      });
      onComponentHover(args);
    },
    [onComponentHover],
  );
  const hoveredComponent = localHoveredComponent ?? selection.hoveredComponent;
  const geometries = useMemo(() => {
    const map = new Map<string, BufferGeometry>();
    for (const [meshId, entry] of meshVisuals) if (entry.geometry) map.set(meshId, entry.geometry);
    return map;
  }, [meshVisuals]);
  const edgeGeometryByMeshId = useMemo(() => {
    const map = new Map<string, BufferGeometry | null>();
    for (const [meshId, entry] of meshVisuals) if (entry.record.data) map.set(meshId, entry.edge);
    return map;
  }, [meshVisuals]);
  const targets = useMemo(() => selection.targets ?? { mesh: true, vertex: false, edge: false, face: false }, [selection.targets]);
  const viewOptions = useMemo(() => parseWorldViewOptions(environment), [environment]);
  const selectionMode = selection.selectionMode ?? selection.granularity ?? "mesh";
  const componentMode = (selectionMode !== "mesh" && selectionMode !== "object") || Boolean(targets.vertex || targets.edge || targets.face);
  const [pointedInstance, setPointedInstance] = useState<string | null>(null);
  const currentComponentIds = useMemo(() => new Set(selection.componentIds ?? []), [selection.componentIds]);
  const mergedComponentIdsSet = useMemo(() => (mergedComponentIds ? new Set(mergedComponentIds) : null), [mergedComponentIds]);
  const selectedComponentIds = useMemo(
    () => (mergedComponentIdsSet ? new Set([...currentComponentIds].filter((id) => mergedComponentIdsSet.has(id))) : currentComponentIds),
    [currentComponentIds, mergedComponentIdsSet],
  );
  const previewComponentIds = useMemo(
    () => (mergedComponentIdsSet ? new Set([...mergedComponentIdsSet].filter((id) => !currentComponentIds.has(id))) : new Set<number>()),
    [currentComponentIds, mergedComponentIdsSet],
  );
  const mergedComponentTargetsSet = useMemo(() => (mergedComponentTargets ? new Set(mergedComponentTargets) : null), [mergedComponentTargets]);
  const authoredComponentIdsByInstance = useMemo(() => {
    const byInstance = new Map<string, { readonly selected: Set<number>; readonly preview: Set<number> }>();
    const held = new Set(selection.componentSelectionIds ?? selection.ids ?? []);
    for (const component of world3dAuthoredComponents(instances, meshes, selectionMode).values()) {
      const isHeld = held.has(component.target), isMerged = mergedComponentTargetsSet?.has(component.target) === true;
      if (!isHeld && !isMerged) continue;
      let groups = byInstance.get(component.objectId);
      if (!groups) byInstance.set(component.objectId, groups = { selected: new Set(), preview: new Set() });
      if (!isHeld) groups.preview.add(component.id);
      else if (!mergedComponentTargetsSet || isMerged) groups.selected.add(component.id);
    }
    return byInstance;
  }, [instances, meshes, selection.ids, selection.componentSelectionIds, selectionMode, mergedComponentTargetsSet]);
  const analyticComponentIdsByInstance = useMemo(() => world3dSelectedComponentIdsByInstanceV1(instances, meshes, selectionMode, selection), [instances, meshes, selection.ids, selection.gumballSelectionIds, selection.componentSelectionIds, selectionMode]);
  const instanceAliases = useMemo(() => worldInstanceAliases(instances), [instances]);
  const mergedInstanceIdsSet = useMemo(() => (mergedInstanceIds ? worldInstanceIdSet(instanceAliases, mergedInstanceIds) : null), [instanceAliases, mergedInstanceIds]);
  const selectedInstanceIds = useMemo(() => worldInstanceIdSet(instanceAliases, selection.ids ?? []), [instanceAliases, selection.ids]);
  const instanceChromeStore = useMemo(() => createWorldInstanceChromeStore(windowInstanceId), [windowInstanceId]);
  const localHoverGroups = useMemo(() => interactionDomainId ? world3dInstanceHoverGroups(instances) : undefined, [instances, interactionDomainId]);
  reactHostPort.useLayoutEffect(() => {
    const localHover = instanceChromeStore.localHover();
    const hoveredId = selection.hoveredId && instanceAliases.has(selection.hoveredId) ? selection.hoveredId : null;
    const hoveredIds = selection.hoveredIds?.filter(id => instanceAliases.has(id));
    instanceChromeStore.setSnapshot({
      selectedIds: selectedInstanceIds,
      hoveredId,
      hoveredIds: worldHoveredInstanceIds(instanceAliases, hoveredIds, hoveredId),
      localHoverGroups,
      hoverSourceWindowId: selection.hoverSourceWindowId,
      hoveredKindId: selection.hoveredKindId ?? null,
      previewInstanceIds: mergedInstanceIdsSet,
    });
    if (typeof localHover !== "string" || instanceAliases.get(localHover)?.includes(localHover)) return;
    instanceChromeStore.setLocalHover(undefined);
    setPointedInstance(prior => prior === localHover ? null : prior);
    setLocalHoveredComponent(prior => prior?.objectId === localHover ? null : prior);
    const source = selection.hoverSourceWindowId;
    onLocalHoverInvalidated?.(source == null || source === windowInstanceId);
  }, [instanceAliases, instanceChromeStore, localHoverGroups, mergedInstanceIdsSet, onLocalHoverInvalidated, selectedInstanceIds, selection.hoveredId, selection.hoveredIds, selection.hoverSourceWindowId, selection.hoveredKindId, windowInstanceId]);
  const handleLocalInstancePointerMove = useCallback(
    (id: string | null) => {
      instanceChromeStore.setLocalHover(id);
      if (componentMode && id !== null) setPointedInstance(id);
      onInstancePointerMove(id);
    },
    [componentMode, instanceChromeStore, onInstancePointerMove],
  );
  reactHostPort.useEffect(() => {
    if (!onLocalHoverRelease) return undefined;
    return onLocalHoverRelease(() => instanceChromeStore.setLocalHover(undefined));
  }, [instanceChromeStore, onLocalHoverRelease]);
  reactHostPort.useEffect(() => {
    if (!onHoverPaint) return undefined;
    const publish = () => onHoverPaint(worldHoverPaintIdV1(instanceChromeStore.localHover(), instanceChromeStore.getSnapshot().hoveredId));
    publish();
    return instanceChromeStore.subscribe(publish);
  }, [instanceChromeStore, onHoverPaint]);
  const pickEnabled = selection.interactive !== false && !selection.toolPick && !gumballDragActive && !onPaintAt && !blockPick && !mergedComponentIdsSet && !mergedInstanceIdsSet && !mergedComponentTargetsSet;
  const transformMode = selection.transformMode;
  const transformGumballMode = isWorldTransformGumballMode(transformMode);
  const gumballConfig = useMemo(() => {
    if (selection.gumballConfig) {
      const plane = worldProjectionGumballPlane(projectionSpec);
      return plane ? { ...selection.gumballConfig, plane } : selection.gumballConfig;
    }
    return worldGumballConfigForProjection(transformMode ?? "move", projectionSpec);
  }, [selection.gumballConfig, transformMode, projectionSpec]);
  const paintMode = selection.interactionMode === "paint";
  const gumballVisible = Boolean(selection.gumballActive) && transformGumballMode && !paintMode;
  const invalidate = useThree((state) => state.invalidate);
  const provisionalIds = reactHostPort.useContext(ToolRunProvisionalIdsContext);
  const componentSplit = useMemo(
    () => worldComponentSplitIds({ componentMode, held: selection.ids ?? [], hovered: [selection.hoveredId, pointedInstance], shown: [analyticComponentIdsByInstance.keys(), authoredComponentIdsByInstance.keys()] }),
    [analyticComponentIdsByInstance, authoredComponentIdsByInstance, componentMode, pointedInstance, selection.hoveredId, selection.ids],
  );
  const componentTransformInstances = useMemo(() => {
    const targets = selection.componentTransforms?.map(entry => entry.instanceId) ?? (selection.componentTransform ? [selection.componentTransform.instanceId] : []);
    return new Set(targets);
  }, [selection.componentTransform, selection.componentTransforms]);
  const celebrating = useCelebratingWorldInstanceIds();
  const partition = useMemo(() => {
    const activeId = selectionMode === "mesh" || selectionMode === "object" ? undefined : selection.activeObjectId;
    const dragged = gumballVisible && selectedInstanceIds.size <= WORLD_INSTANCE_BATCH_THRESHOLD ? selectedInstanceIds : null;
    const waiting = (instance: WorldInstanceRecord) => {
      const meshId = instance.meshId ?? instance.id;
      return !meshVisuals.has(meshId) && (meshById.get(meshId)?.data?.indices.length ?? 0) > 0;
    };
    const drawable = instances.some(waiting) ? instances.filter((instance) => !waiting(instance)) : instances;
    const posed = new Set(drawable.flatMap((instance) => (instance.matrix ? [instance.meshId ?? instance.id] : [])));
    const overridden = viewOptions?.shading !== undefined && viewOptions.shading !== "material" && viewOptions.shading !== "overlay";
    const plan = planWorldInstanceDraws(drawable, {
      structural: (instance) => {
        const meshId = instance.meshId ?? instance.id;
        const data = meshById.get(meshId)?.data;
        return worldInstanceOpacityRequiresNodeV1(instance.opacity) || paintMode || !data || data.indices.length === 0 || data.paintTextureBase64 !== undefined || !meshVisuals.get(meshId)?.geometry
          || data.mode === "lines" || data.mode === "points" || data.joints !== undefined || data.morphs !== undefined
          || (instance.matrix !== undefined && worldMatrixMirrors(instance.matrix));
      },
      transient: (instance) =>
        celebrating.has(instance.id) || componentTransformInstances.has(instance.id) || instance.provisional === true || instance.animated === true
        || (instance.componentSource !== undefined && componentSplit.has(instance.id))
        || provisionalIds.has(instance.id) || (instance.interactionId !== undefined && provisionalIds.has(instance.interactionId))
        || (activeId != null && (instance.id === activeId || instance.interactionId === activeId))
        || dragged?.has(instance.id) === true,
      bakeable: (meshId) => {
        const appearance = meshVisuals.get(meshId)?.appearance;
        return !overridden && viewOptions?.shading !== "overlay" && !posed.has(meshId) && (appearance?.textures.size ?? 0) === 0 && (appearance?.leases.length ?? 0) === 0;
      },
    });
    return { ...plan, drawable, waiting: instances.length - drawable.length };
  }, [celebrating, componentSplit, componentTransformInstances, gumballVisible, instances, meshById, meshVisuals, paintMode, provisionalIds, selection.activeObjectId, selectedInstanceIds, selectionMode, viewOptions]);
  const statusRef = useRef<{ batches: WorldBatchStatus | null; merged: WorldBatchStatus | null; waiting: number }>({ batches: null, merged: null, waiting: 0 });
  const onBatchStatusRef = useRef(onBatchStatus);
  onBatchStatusRef.current = onBatchStatus;
  const publishStatus = useCallback(() => {
    const { batches, merged, waiting } = statusRef.current;
    const total = (batches?.total ?? 0) + (merged?.total ?? 0) + waiting;
    onBatchStatusRef.current?.(total === 0 ? null : { drawn: (batches?.drawn ?? 0) + (merged?.drawn ?? 0), total, outlined: (batches?.outlined ?? 0) + (merged?.outlined ?? 0), outlinable: (batches?.outlinable ?? 0) + (merged?.outlinable ?? 0) });
  }, []);
  const publishBatchStatus = useCallback((status: WorldBatchStatus | null) => {
    statusRef.current.batches = status;
    publishStatus();
  }, [publishStatus]);
  const publishMergedStatus = useCallback((status: WorldBatchStatus | null) => {
    statusRef.current.merged = status;
    publishStatus();
  }, [publishStatus]);
  useLayoutEffect(() => {
    statusRef.current.waiting = partition.waiting;
    publishStatus();
  }, [partition.waiting, publishStatus]);
  const meshDataById = useMemo(() => new Map(meshes.flatMap((mesh) => (mesh.data ? [[mesh.id, mesh.data] as const] : []))), [meshes]);
  const instanceRootsRef = useRef(new Map<string, Group>());
  const gumballLiveBasesRef = useRef(new Map<string, WorldGumballLivePose>());
  type GroupSample = { delta: WorldGumballLivePreviewDelta | null; pivot: readonly [number, number, number]; frame?: readonly [number, number, number, number] };
  const latestComponentState = useRef({ selection, instances, meshVisuals });
  latestComponentState.current = { selection, instances, meshVisuals };
  const groupPreviewRef = useRef<{ group: ReturnType<typeof createComponentPreviewGroupV1<GroupSample>>; current: () => boolean; pivot: GroupSample["pivot"]; frame: GroupSample["frame"]; releaseVisuals?: () => void; holding: boolean; accepted: boolean; timer?: ReturnType<typeof setTimeout>; retire?: ReturnType<typeof setTimeout> } | null>(null);
  const closeGroupPreview = useCallback(() => {
    const held = groupPreviewRef.current;
    if (!held) return;
    groupPreviewRef.current = null;
    if (held.timer !== undefined) clearTimeout(held.timer);
    if (held.retire !== undefined) clearTimeout(held.retire);
    held.group.dispose();
    held.releaseVisuals?.();
    invalidate();
  }, [invalidate]);
  const driveGroupPreview = useCallback((): void => {
    const held = groupPreviewRef.current;
    if (!held) return;
    held.timer = undefined;
    let more: boolean;
    const deadline = performance.now() + WORLD_COMPONENT_PREVIEW_SLICE_MS;
    try { more = held.group.step(WORLD_COMPONENT_PREVIEW_MAX_STEPS, () => performance.now() < deadline); } catch (error) { closeGroupPreview(); throw error; }
    if (held.group.closed) { closeGroupPreview(); return; }
    if (more) held.timer = setTimeout(driveGroupPreview, 0);
    else if (held.holding && held.accepted && held.retire === undefined) held.retire = setTimeout(() => { if (groupPreviewRef.current === held) closeGroupPreview(); }, 1000);
  }, [closeGroupPreview]);
  /** ⚡️ Final local poses held across the post-drag React frame(s) until `instancesJson` answers — prevents a one-frame snap-back to the pre-drag pose. */
  const gumballCommitHoldRef = useRef(new Map<string, WorldGumballLivePose>());
  const gumballCommitStartRef = useRef(new Map<string, WorldGumballLivePose>());
  const gumballLiveStartPoseRef = useRef<GumballPose | null>(null);
  const gumballLivePoseRef = useRef<GumballPose | null>(null);
  const gumballLiveKindRef = useRef<GumballHandleKind | null>(null);
  const gumballPreviewPivotRef = useRef<readonly [number, number, number]>([0, 0, 0]);
  const gumballUseSelectionPivotRef = useRef(false);
  /** 🌪️ Picked ids that name no instance: vortex markers, which follow the gumball through the shared preview. */
  const markerTargetsRef = useRef<readonly string[]>([]);

  const publishGumballPreview = useCallback(
    (before: GumballPose, after: GumballPose, handleKind: GumballHandleKind | null, instanceIds: readonly string[]) => {
      if (!controllerId || instanceIds.length === 0) return;
      setWorldGumballTransformPreview(controllerId, {
        sourceId: gumballPreviewSourceId,
        transformMode,
        handleKind,
        before,
        after,
        instanceIds,
        pivot: gumballPreviewPivotRef.current,
        useSelectionPivot: gumballUseSelectionPivotRef.current,
      });
    },
    [controllerId, gumballPreviewSourceId, transformMode],
  );

  const registerInstanceRoot = useCallback((id: string, group: Group | null) => {
    if (isWorldInstanceRootObject3D(group)) instanceRootsRef.current.set(id, group);
    else instanceRootsRef.current.delete(id);
  }, []);

  const writeGumballPreviewPoses = useCallback(
    (poses: ReadonlyMap<string, WorldGumballLivePose>) => {
      for (const [id, pose] of poses) {
        const root = instanceRootsRef.current.get(id);
        if (!root) continue;
        writeWorldInstanceRootPose(root, pose);
      }
      invalidate();
    },
    [invalidate],
  );

  const applyGumballLivePreview = useCallback(
    (before: GumballPose, after: GumballPose, handleKind: GumballHandleKind | null) => {
      const delta = gumballLivePreviewDeltaBetweenPoses(transformMode, before, after, handleKind ?? undefined);
      const poses = new Map<string, WorldGumballLivePose>();
      const group = groupPreviewRef.current;
      if (group) {
        group.group.submit({ delta, pivot: group.pivot, frame: group.frame });
        if (group.timer === undefined) group.timer = setTimeout(driveGroupPreview, 0);
        return poses;
      }
      for (const [id, base] of gumballLiveBasesRef.current) {
        poses.set(id, delta ? applyGumballLivePreviewDeltaToPose(base, delta, gumballUseSelectionPivotRef.current ? gumballPreviewPivotRef.current : undefined) : base);
      }
      writeGumballPreviewPoses(poses);
      publishGumballPreview(before, after, handleKind, [...gumballLiveBasesRef.current.keys(), ...markerTargetsRef.current]);
      return poses;
    },
    [driveGroupPreview, publishGumballPreview, transformMode, writeGumballPreviewPoses],
  );

  const applySharedGumballPreview = useCallback(
    (preview: WorldGumballTransformPreview) => {
      const delta = gumballLivePreviewDeltaBetweenPoses(preview.transformMode, preview.before, preview.after, preview.handleKind ?? undefined);
      const poses = new Map<string, WorldGumballLivePose>();
      for (const id of preview.instanceIds) {
        const instance = worldInstanceByIdV1(instances, id);
        if (!instance) continue;
        const position = instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0];
        const scale = instance.scale ?? [1, 1, 1];
        const rotation = instance.rotation ?? [0, 0, 0, 1];
        const base: WorldGumballLivePose = {
          position: [position[0], position[1], position[2]],
          quaternion: [rotation[0], rotation[1], rotation[2], rotation[3]],
          scale: [scale[0], scale[1], scale[2]],
        };
        poses.set(id, delta ? applyGumballLivePreviewDeltaToPose(base, delta, preview.useSelectionPivot ? preview.pivot : undefined) : base);
      }
      writeGumballPreviewPoses(poses);
    },
    [instances, writeGumballPreviewPoses],
  );

  const resetGumballPreviewPosesFromInstances = useCallback(() => {
    for (const instance of instances) {
      const root = instanceRootsRef.current.get(instance.id);
      if (!root) continue;
      const position = instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0];
      const scale = instance.scale ?? [1, 1, 1];
      const rotation = instance.rotation ?? [0, 0, 0, 1];
      writeWorldInstanceRootPose(root, instance.matrix ? worldInstanceRootPoseV1(instance.matrix) : {
        position: [position[0], position[1], position[2]],
        quaternion: [rotation[0], rotation[1], rotation[2], rotation[3]],
        scale: [scale[0], scale[1], scale[2]],
      });
    }
    invalidate();
  }, [instances, invalidate]);

  useLayoutEffect(() => {
    const before = gumballLiveStartPoseRef.current;
    const after = gumballLivePoseRef.current;
    if (gumballDragActive && before && after) {
      applyGumballLivePreview(before, after, gumballLiveKindRef.current);
      return;
    }
    const group = groupPreviewRef.current;
    if (group && !group.current()) { closeGroupPreview(); return; }
    if (group?.holding) return;
    if (!gumballDragActive && sharedGumballPreview && sharedGumballPreview.sourceId !== gumballPreviewSourceId) {
      applySharedGumballPreview(sharedGumballPreview);
      return;
    }
    if (!gumballDragActive && !sharedGumballPreview && gumballCommitHoldRef.current.size === 0) {
      resetGumballPreviewPosesFromInstances();
      return;
    }
    const hold = gumballCommitHoldRef.current;
    if (hold.size === 0) return;
    const answered = [...gumballCommitStartRef.current].some(([id, start]) => {
      const instance = worldInstanceByIdV1(instances, id);
      return instance !== undefined && gumballCommitAnsweredV1(start, {
        position: instance.position ?? [instance.x ?? 0, instance.y ?? 0, instance.z ?? 0],
        quaternion: instance.rotation ?? [0, 0, 0, 1],
        scale: instance.scale ?? [1, 1, 1],
      });
    });
    if (!answered) {
      writeGumballPreviewPoses(hold);
      return;
    }
    hold.clear();
    resetGumballPreviewPosesFromInstances();
  }, [applyGumballLivePreview, applySharedGumballPreview, closeGroupPreview, gumballDragActive, gumballPreviewSourceId, instances, meshVisuals, resetGumballPreviewPosesFromInstances, selection, sharedGumballPreview, writeGumballPreviewPoses]);

  useEffect(
    () => () => {
      closeGroupPreview();
      clearWorldGumballTransformPreview(controllerId, gumballPreviewSourceId);
    },
    [closeGroupPreview, controllerId, gumballPreviewSourceId],
  );

  const handleGumballDraggingChanged = useCallback(
    (dragging: boolean) => {
      if (dragging) gumballCommitHoldRef.current.clear();
      onGumballDraggingChanged(dragging);
    },
    [onGumballDraggingChanged],
  );

  const handleGumballDragStart = useCallback(
    (kind: GumballHandleKind, before: GumballPose) => {
      closeGroupPreview();
      if (gumballLiveDispatch) {
        gumballLiveBasesRef.current.clear();
        gumballCommitHoldRef.current.clear();
        onGumballDragStart?.(kind, before);
        return;
      }
      gumballPreviewPivotRef.current = selection.gumballTarget ?? [before.position[0], before.position[1], before.position[2]];
      gumballUseSelectionPivotRef.current = selection.gumballPivotScope === "selection";
      const grouped = selection.componentTransforms !== undefined;
      const transforms = componentPreviewTargetsV1(selection);
      if (transforms?.length) {
        const unique = new Set(transforms.map(entry => entry.instanceId));
        const entries = transforms.map(entry => {
          const instance = worldInstanceByIdV1(instances, entry.instanceId);
          const root = instanceRootsRef.current.get(entry.instanceId);
          const meshId = instance?.meshId ?? instance?.id;
          const record = meshId ? meshVisuals.get(meshId)?.record : undefined;
          return root && meshId && record && entry.vertexIds.length ? { entry, root, meshId, record } : null;
        });
        const owner = grouped ? visualOwners.get(meshVisuals) : undefined;
        if ((!grouped || (owner && !owner.barrier)) && unique.size === transforms.length && entries.every(entry => entry !== null)) {
          const members = entries.filter(entry => entry !== null);
          let releaseVisuals: (() => void) | undefined;
          if (owner) {
            releaseVisuals = holdWorldComponentVisualsV1(meshVisuals, members.map(member => member.meshId));
          }
          const selectionSignature = (value: WorldSelectionRecord) => JSON.stringify([value.componentTransform, value.componentTransforms, value.ids, value.componentSelectionIds, value.gumballSelectionIds, value.selectionMode, value.transformMode, value.gumballTarget, value.gumballFrame]);
          let observed = { selection, instances, meshVisuals };
          let signature: string | undefined;
          const current = () => {
            const latest = latestComponentState.current;
            if (latest.selection !== observed.selection && selectionSignature(latest.selection) !== (signature ??= selectionSignature(selection))) return false;
            if (latest.instances !== observed.instances || latest.meshVisuals !== observed.meshVisuals) {
              if (!members.every(member => {
                const instance = worldInstanceByIdV1(latest.instances, member.entry.instanceId);
                return (instance?.meshId ?? instance?.id) === member.meshId && latest.meshVisuals.get(member.meshId)?.record === member.record;
              })) return false;
            }
            observed = latest;
            return members.every(member => instanceRootsRef.current.get(member.entry.instanceId) === member.root);
          };
          const group = createComponentPreviewGroupV1<GroupSample>(members.map(({ entry, root }) => {
            const draw = createWorldComponentPreview(entry.vertexIds);
            return { stage: sample => draw.stage(root, sample.delta, sample.pivot, sample.frame), canPresent: draw.canPresent, present: draw.present, dispose: draw.dispose };
          }), current, invalidate);
          const pivot = [...gumballPreviewPivotRef.current] as [number, number, number];
          const frame = worldComponentScaleFrameV1(selection);
          groupPreviewRef.current = { group, current, pivot, frame, releaseVisuals, holding: false, accepted: false };
        }
      }
      const bases = new Map<string, WorldGumballLivePose>();
      for (const id of transforms !== undefined ? [] : selectedInstanceIds) {
        const root = instanceRootsRef.current.get(id);
        if (!root) continue;
        bases.set(id, {
          position: [root.position.x, root.position.y, root.position.z],
          quaternion: [root.quaternion.x, root.quaternion.y, root.quaternion.z, root.quaternion.w],
          scale: [root.scale.x, root.scale.y, root.scale.z],
        });
      }
      gumballLiveBasesRef.current = bases;
      markerTargetsRef.current = transforms !== undefined ? [] : (selection.gumballSelectionIds ?? selection.ids ?? []).filter((id) => !instanceRootsRef.current.has(id));
      gumballCommitHoldRef.current.clear();
      gumballLiveStartPoseRef.current = before;
      gumballLivePoseRef.current = before;
      gumballLiveKindRef.current = kind;
      if (transforms === undefined) publishGumballPreview(before, before, kind, [...selectedInstanceIds, ...markerTargetsRef.current]);
      onGumballDragStart?.(kind, before);
    },
    [closeGroupPreview, gumballLiveDispatch, instances, invalidate, meshVisuals, onGumballDragStart, publishGumballPreview, selectedInstanceIds, selection],
  );

  const handleGumballDrag = useCallback(
    (kind: GumballHandleKind, pose: GumballPose) => {
      if (gumballLiveDispatch) {
        onGumballDrag?.(kind, pose);
        return;
      }
      const before = gumballLiveStartPoseRef.current ?? pose;
      gumballLiveStartPoseRef.current = before;
      gumballLivePoseRef.current = pose;
      gumballLiveKindRef.current = kind;
      applyGumballLivePreview(before, pose, kind);
      onGumballDrag?.(kind, pose);
    },
    [applyGumballLivePreview, gumballLiveDispatch, onGumballDrag],
  );

  const handleGumballDragEnd = useCallback(
    (kind: GumballHandleKind, before: GumballPose, after: GumballPose) => {
      if (gumballLiveDispatch) {
        onGumballDragEnd(kind, before, after);
        return;
      }
      const start = gumballLiveStartPoseRef.current ?? before;
      const finals = applyGumballLivePreview(start, after, kind);
      gumballCommitHoldRef.current = finals;
      gumballCommitStartRef.current = new Map(gumballLiveBasesRef.current);
      gumballLiveBasesRef.current.clear();
      gumballLiveStartPoseRef.current = null;
      gumballLivePoseRef.current = null;
      gumballLiveKindRef.current = null;
      const marked = markerTargetsRef.current.length > 0;
      markerTargetsRef.current = [];
      if (!marked) clearWorldGumballTransformPreview(controllerId, gumballPreviewSourceId);
      const group = groupPreviewRef.current;
      if (group) group.holding = true;
      const settled = onGumballDragEnd(kind, before, after);
      if (marked) void Promise.resolve(settled).finally(() => clearWorldGumballTransformPreview(controllerId, gumballPreviewSourceId));
      if (group) {
        const retire = () => { if (groupPreviewRef.current === group) closeGroupPreview(); };
        void Promise.resolve(settled).then(accepted => {
          if (!accepted) retire();
          else if (groupPreviewRef.current === group) { group.accepted = true; if (group.timer === undefined) group.timer = setTimeout(driveGroupPreview, 0); }
        }, retire);
      }
    },
    [applyGumballLivePreview, closeGroupPreview, controllerId, driveGroupPreview, gumballLiveDispatch, gumballPreviewSourceId, onGumballDragEnd],
  );

  const handleGumballDragCancel = useCallback<NonNullable<UnifiedGumballProps["onDragCancel"]>>(reason => {
    if (!gumballLiveDispatch) {
      closeGroupPreview();
      writeGumballPreviewPoses(gumballLiveBasesRef.current);
      gumballCommitHoldRef.current.clear();
      gumballLiveBasesRef.current.clear();
      gumballLiveStartPoseRef.current = null;
      gumballLivePoseRef.current = null;
      gumballLiveKindRef.current = null;
      clearWorldGumballTransformPreview(controllerId, gumballPreviewSourceId);
    }
    onGumballDragCancel(reason);
  }, [closeGroupPreview, controllerId, gumballLiveDispatch, gumballPreviewSourceId, onGumballDragCancel, writeGumballPreviewPoses]);

  const mergeMode = useCallback(
    (event: { shiftKey?: boolean; ctrlKey?: boolean; metaKey?: boolean }) => componentPickMergeMode(resolveWorldMergeMode(selection.selectionMergeMode, event, persistentSelectionMode)),
    [selection.selectionMergeMode, persistentSelectionMode],
  );

  const brushOutlineRef = useRef<WorldBrushOutlineHandle | null>(null);
  const onPaintHover = useCallback<WorldBrushOutlineHandle["show"]>((hit) => brushOutlineRef.current?.show(hit), []);
  const paintFromHit = useCallback((objectId: string, mesh: WorldMeshData, event: { faceIndex?: number | null; uv?: { x: number; y: number } }, origin: WorldPaintOrigin) => {
    if (!onPaintAt) return;
    let u = event.uv?.x;
    let v = event.uv?.y;
    if (u == null || v == null) {
      if (event.faceIndex == null || !mesh.indices.length) return;
      const i0 = mesh.indices[event.faceIndex * 3] ?? 0;
      const i1 = mesh.indices[event.faceIndex * 3 + 1] ?? 0;
      const i2 = mesh.indices[event.faceIndex * 3 + 2] ?? 0;
      if (!mesh.uvs || mesh.uvs.length < 6) return;
      u = (mesh.uvs[i0 * 2]! + mesh.uvs[i1 * 2]! + mesh.uvs[i2 * 2]!) / 3;
      v = (mesh.uvs[i0 * 2 + 1]! + mesh.uvs[i1 * 2 + 1]! + mesh.uvs[i2 * 2 + 1]!) / 3;
    }
    onPaintAt(objectId, u, v, origin);
  }, [onPaintAt]);

  return (
    <WorldInstanceChromeContext.Provider value={instanceChromeStore}>
    <WorldLayerStack>
      <group>
        {partition.detailed.map((index) => {
          const instance = partition.drawable[index]!;
          const meshId = instance.meshId ?? instance.id;
          const meshRecord = meshById.get(meshId);
          const meshData = meshRecord?.data;
          const geometry = geometries.get(meshId);
          const place = worldInstancePosition(instance, index);
          const scale = instance.scale ?? WORLD_INSTANCE_UNIT_SCALE;
          const quaternion = worldInstanceQuaternion(instance);
          const isActiveObject = instance.id === selection.activeObjectId || (instance.interactionId != null && instance.interactionId === selection.activeObjectId);
          const visuals = meshVisuals.get(meshId);
          const provisional = instance.provisional === true || provisionalIds.has(instance.id) || (instance.interactionId !== undefined && provisionalIds.has(instance.interactionId));
          const edgesShown = worldDefaultEdgesShown(selection.showEdges, meshData, viewOptions);
          const componentIds = analyticComponentIdsByInstance.get(instance.id) ?? (selection.componentSelectionIds === undefined && !instance.componentSource && isActiveObject ? selectedComponentIds : WORLD_NO_COMPONENT_IDS);
          const selectedIds = instance.componentSource && isActiveObject && mergedComponentIdsSet ? new Set([...componentIds].filter(id => mergedComponentIdsSet.has(id))) : componentIds;
          const authored = authoredComponentIdsByInstance.get(instance.id);
          return (
            <WorldInstanceNode
              key={instance.id}
              instance={instance}
              sceneRevision={sceneRevision}
              committedRevision={committedRevision}
              visualCurrent={visuals !== undefined && visualRevisions.get(visuals) === sceneRevision}
              previewInstanceSelected={undefined}
              index={index}
              meshRecord={meshRecord}
              meshData={meshData}
              geometry={geometry}
              appearance={meshVisuals.get(meshId)?.appearance}
              borderGeometry={edgesShown || provisional || selectedInstanceIds.has(instance.id) ? visuals?.border ?? undefined : undefined}
              palette={palette}
              vertexPick={targets.vertex ? visuals?.vertexPick ?? null : null}
              edgeGeometry={edgeGeometryByMeshId.get(meshId) ?? null}
              paintTextureBase64={meshData?.paintTextureBase64}
              position={place as [number, number, number]}
              scale={scale as [number, number, number]}
              quaternion={quaternion}
              targets={targets}
              activeObjectId={selection.activeObjectId ?? undefined}
              selectionMode={selectionMode}
              selectedComponentIds={authored?.selected ?? selectedIds}
              previewComponentIds={authored?.preview ?? (isActiveObject ? previewComponentIds : WORLD_NO_COMPONENT_IDS)}
              hoveredComponent={hoveredComponent}
              showEdges={edgesShown}
              viewShading={viewOptions?.shading}
              shading={selection.shading}
              pickEnabled={pickEnabled}
              onPaintAt={onPaintAt}
              paintFromHit={paintFromHit}
              onPaintHover={onPaintHover}
              flatShading={instance.smoothShading === false}
              onInstancePointerDown={onInstancePointerDown}
              onInstancePointerMove={handleLocalInstancePointerMove}
              onWorldPick={onWorldPick}
              onComponentHover={onComponentHoverPainted}
              mergeMode={mergeMode}
              faceDragActive={selection.faceDragActive === true}
              onFaceDragStart={onFaceDragStart}
              environmentMaterial={environment?.material}
              environmentShadowEnabled={environment?.shadow?.enabled === true}
              subElementPaint={subElementPaint}
              onRootRef={registerInstanceRoot}
            />
          );
        })}
      </group>
      {partition.batches.length > 0 ? (
        <WorldInstanceBatchLayer
          shading={selection.shading}
          batches={partition.batches}
          instances={partition.drawable}
          meshVisuals={meshVisuals}
          meshDataById={meshDataById}
          palette={palette}
          chrome={instanceChromeStore}
          targets={targets}
          pickEnabled={pickEnabled}
          showEdges={selection.showEdges ?? viewOptions === null}
          viewShading={viewOptions?.shading}
          onStatus={publishBatchStatus}
          onInstancePointerDown={onInstancePointerDown}
          onInstancePointerMove={handleLocalInstancePointerMove}
          onWorldPick={onWorldPick}
          onComponentHover={onComponentHoverPainted}
          mergeMode={mergeMode}
        />
      ) : null}
      {partition.merged.length > 0 ? (
        <WorldMergedLayer
          indexes={partition.merged}
          suppressed={partition.suppressed}
          instances={partition.drawable}
          meshVisuals={meshVisuals}
          meshDataById={meshDataById}
          palette={palette}
          chrome={instanceChromeStore}
          celebrating={celebrating}
          targets={targets}
          pickEnabled={pickEnabled}
          showEdges={selection.showEdges ?? viewOptions === null}
          shading={selection.shading}
          onStatus={publishMergedStatus}
          onInstancePointerDown={onInstancePointerDown}
          onInstancePointerMove={handleLocalInstancePointerMove}
          onWorldPick={onWorldPick}
          onComponentHover={onComponentHoverPainted}
          mergeMode={mergeMode}
        />
      ) : null}
      {paintMode && selection.paintBrush ? <WorldBrushOutline brush={selection.paintBrush} handle={brushOutlineRef} /> : null}
      <SceneGumball
        target={selection.gumballTarget}
        frame={selection.gumballFrame}
        onReadout={onGumballReadout}
        config={gumballConfig}
        active={gumballVisible}
        onDraggingChanged={handleGumballDraggingChanged}
        onHandleHit={onGumballHandleHit}
        onDragStart={handleGumballDragStart}
        onDrag={handleGumballDrag}
        onDragEnd={handleGumballDragEnd}
        onDragCancel={handleGumballDragCancel}
      />
    </WorldLayerStack>
    </WorldInstanceChromeContext.Provider>
  );
});
//#endregion WorldInstancesLayer
//#endregion 🔖️World3dHost
