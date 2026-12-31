/** 🧊️ World3d instance layers, batch layer: one instanced draw per {@link ../🧩️instance-batches/🟦️.ts | batch}, filled over frames, styled per instance and picked by draw slot. */
import { world3dFaceHandles } from "../🧊️instance-node/🟦️.tsx";
import { useEffect, useLayoutEffect, useMemo, useRef, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { Box3, BufferAttribute, BufferGeometry, DoubleSide, InstancedBufferAttribute, InstancedMesh, LineBasicMaterial, LineSegments, MeshStandardMaterial } from "@semio-tech/ui-react";
import { useFrame, useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { type MeshStylePalette, resolveMeshSelectionPreviewStyle, worldInstanceHighlighted } from "../../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { type MeshVisuals, syncWorldSurfaceMaps, worldAppearanceRedraw } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldFaceOrientationMaterialV1 } from "../../🎨️mesh-render/🧭️face-orientation/🟦️.ts";
import { WORLD_SOLID_MESH_USER_DATA } from "../../🎨️mesh-render/🪟️glb-bounds-and-styling/🟦️.ts";
import { applyWorldSurfaceTint, WORLD_BLENDED_SHADOW_HOOKS, WORLD_SURFACE_DEPTH_OFFSET, worldGroupMaterials, worldShadowCastsV1, worldInstanceTintV1, worldSurfaceCopy, type WorldSurfaceTint } from "../../🎨️mesh-render/🪟️surface-look/🟦️.ts";
import { useCelebratingWorldInstanceIds } from "../../🎨️mesh-render/🎊️instance-celebration/🟦️.ts";
import { worldInstancedOverlay } from "../🧩️instance-batches/🕸️overlay/🟦️.ts";
import { WorldInstancePickIndex, worldInstancedRaycast } from "../../🎨️mesh-render/🌲️surface-raycast/🟦️.ts";
import { worldShadingMaterial, worldWireOverlayMaterial } from "../../🎨️mesh-render/🌓️shading-materials/🟦️.ts";
import { type WorldViewOptions } from "../../🌤️view-environment/🟦️.ts";
import { worldShadingOpacityV1, worldShadingShowsHiddenEdgesV1, type WorldInstanceRecord, type WorldMeshData, type WorldSelectionTargets } from "../../🔭️scene-schema/🟦️.ts";
import { WORLD_INSTANCE_UNIT_SCALE, worldInstancePosition } from "../🧊️instance-node/🟦️.tsx";
import { type createWorldInstanceChromeStore } from "../🪟️instance-chrome-store/🟦️.ts";
import { advanceWorldBatchFill, createWorldBatchStatusStore, WORLD_INSTANCE_BATCH_SLICE_MS, worldBatchCapacity, worldBatchStatusText, worldOutlineAllowance, WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET, writeWorldInstanceMatrix, writeWorldInstanceOutline, type WorldBatchStatus, type WorldInstanceBatch } from "../🧩️instance-batches/🟦️.ts";

//#region 🔖️World3dHost
type ChromeStore = ReturnType<typeof createWorldInstanceChromeStore>;

type BatchHandlers = {
  readonly onInstancePointerDown: (id: string, index: number, event: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean }) => void;
  readonly onInstancePointerMove: (id: string | null) => void;
  readonly onWorldPick: (args: { granularity: string; id: number; merge: string; objectId?: string }) => void;
  readonly onComponentHover: (args: { objectId: string; mode: string; id: number } | null) => void;
  readonly mergeMode: (event: { shiftKey?: boolean; ctrlKey?: boolean; metaKey?: boolean }) => string;
};

type BatchProps = BatchHandlers & {
  readonly batch: WorldInstanceBatch;
  readonly instances: readonly WorldInstanceRecord[];
  readonly visuals: MeshVisuals;
  readonly meshData: WorldMeshData;
  readonly palette: MeshStylePalette;
  readonly chrome: ChromeStore;
  readonly celebrating: ReadonlySet<string>;
  readonly targets: WorldSelectionTargets;
  readonly pickEnabled: boolean;
  readonly outlines: number;
  readonly shading?: string;
  readonly viewShading?: WorldViewOptions["shading"];
  readonly onDrawn: (key: string, drawn: number) => void;
  readonly fills: Set<BatchFill>;
};

/** ⏳️ Writes one batch until the frame's deadline; `true` while instances remain. */
type BatchFill = (deadline: number) => boolean;

function outlineVertices(visuals: MeshVisuals): ArrayLike<number> | null {
  const source = visuals.edge ?? visuals.border;
  return source ? (source.getAttribute("position").array as ArrayLike<number>) : null;
}

/** 🧩️ The mesh's buffers shared by reference under a geometry of their own, which adds the per-instance tint of one batch. */
function worldBatchGeometry(source: BufferGeometry, capacity: number): BufferGeometry {
  const geometry = new BufferGeometry();
  geometry.setIndex(source.index);
  for (const [name, attribute] of Object.entries(source.attributes)) geometry.setAttribute(name, attribute);
  for (const group of source.groups) geometry.addGroup(group.start, group.count, group.materialIndex);
  geometry.userData = { ...source.userData };
  geometry.setAttribute("world3dTint", new InstancedBufferAttribute(new Float32Array(capacity * 4), 4));
  return geometry;
}

/** 📦️ One instanced draw with its merged outline: refilled when its records change, repainted on chrome changes, picked by draw slot; selected slots are outlined again over everything. Instances needing a node of their own (textures, component picking, provisional, gumball preview) never reach it. */
function WorldInstanceBatchDraw({ batch, instances, visuals, meshData, palette, chrome, celebrating, targets, pickEnabled, outlines, shading, viewShading, onDrawn, fills, onInstancePointerDown, onInstancePointerMove, onWorldPick, onComponentHover, mergeMode }: BatchProps) {
  const invalidate = useThree((state) => state.invalidate);
  const renderer = useThree((state) => state.gl);
  const capacity = worldBatchCapacity(batch.indexes.length);
  const geometry = useMemo(() => worldBatchGeometry(visuals.geometry!, capacity), [capacity, visuals]);
  useEffect(() => () => geometry.dispose(), [geometry]);
  const vertexColors = geometry.hasAttribute("color");
  const heatmap = geometry.userData.world3dHeatmap === true;
  const oriented = shading === "orientation";
  const factor = worldShadingOpacityV1(shading);
  const override = !oriented && factor === 1 && viewShading && viewShading !== "material" && viewShading !== "overlay" ? worldShadingMaterial(renderer, viewShading, batch.flatShading || geometry.userData.world3dFlat === true) : null;
  const authored = !override && !oriented && factor === 1 && visuals.appearance && !visuals.appearance.closed ? visuals.appearance.materials : null;
  const opacity = (batch.disabled ? palette.disabled.opacity : 1) * factor;
  const mesh = useMemo(() => {
    const material = oriented
      ? worldFaceOrientationMaterialV1()
      : override
        ? applyWorldSurfaceTint(worldSurfaceCopy(override as MeshStandardMaterial), "instance")
        : authored?.map((source) => applyWorldSurfaceTint(worldSurfaceCopy(source as MeshStandardMaterial), "instance"))
        ?? worldGroupMaterials(geometry, applyWorldSurfaceTint(new MeshStandardMaterial({ ...WORLD_SURFACE_DEPTH_OFFSET, vertexColors, side: DoubleSide, flatShading: batch.flatShading || geometry.userData.world3dFlat === true, metalness: 0, roughness: 1, transparent: opacity < 1, opacity, depthWrite: factor === 1 }), "instance"));
    const next = new InstancedMesh(geometry, material, capacity);
    next.count = 0;
    next.frustumCulled = false;
    next.raycast = worldInstancedRaycast;
    next.userData = { ...WORLD_SOLID_MESH_USER_DATA };
    next.castShadow = factor === 1 && worldShadowCastsV1(geometry);
    next.receiveShadow = true;
    if (geometry.userData.world3dBlended === true) Object.assign(next, WORLD_BLENDED_SHADOW_HOOKS);
    return next;
  }, [authored, batch.flatShading, capacity, factor, geometry, opacity, oriented, override, vertexColors]);
  useEffect(() => () => {
    for (const material of [mesh.material].flat()) material.dispose();
    mesh.dispose();
  }, [mesh]);
  useEffect(() => {
    if (oriented || override || authored) return;
    for (const material of [mesh.material].flat()) (material as MeshStandardMaterial).color.set(vertexColors ? "#ffffff" : palette[batch.disabled ? "disabled" : "neutral"].meshColor);
    invalidate();
  }, [authored, batch.disabled, invalidate, mesh, oriented, override, palette, vertexColors]);
  const wired = viewShading === "overlay" && !oriented;
  const wire = useMemo(() => (wired ? worldInstancedOverlay(mesh, worldWireOverlayMaterial(renderer)) : null), [mesh, renderer, wired]);
  const appearance = visuals.appearance;
  useEffect(() => worldAppearanceRedraw(appearance, () => {
    if (authored) syncWorldSurfaceMaps(authored, [mesh.material].flat());
    invalidate();
  }), [appearance, authored, invalidate, mesh]);
  useLayoutEffect(() => invalidate(), [invalidate, wire]);
  const source = outlines > 0 ? outlineVertices(visuals) : null;
  const outlined = source ? Math.min(outlines, capacity) : 0;
  const lines = useMemo(() => {
    if (!source || outlined === 0) return null;
    const buffer = new BufferGeometry();
    buffer.setAttribute("position", new BufferAttribute(new Float32Array(outlined * source.length), 3));
    buffer.setDrawRange(0, 0);
    buffer.boundingBox = new Box3();
    const next = new LineSegments(buffer, new LineBasicMaterial({ depthTest: !worldShadingShowsHiddenEdgesV1(shading) }));
    next.frustumCulled = false;
    next.renderOrder = 2;
    next.raycast = () => {};
    return next;
  }, [outlined, shading, source]);
  const haloSource = outlineVertices(visuals);
  const halo = useMemo(() => {
    if (!haloSource) return null;
    const next = new LineSegments(new BufferGeometry(), new LineBasicMaterial({ depthTest: false }));
    next.userData = { world3dSelectionHalo: true };
    next.visible = false;
    next.frustumCulled = false;
    next.renderOrder = 3;
    next.raycast = () => {};
    return next;
  }, [haloSource]);
  useEffect(() => () => {
    halo?.geometry.dispose();
    (halo?.material as LineBasicMaterial | undefined)?.dispose();
  }, [halo]);
  useEffect(() => {
    if (!halo) return;
    (halo.material as LineBasicMaterial).color.set(palette.selected.lineColor);
    invalidate();
  }, [halo, invalidate, palette]);
  const selectedSlotsRef = useRef(new Set<number>());
  const haloStaleRef = useRef(false);
  const writeHaloRef = useRef<() => void>(() => {});
  writeHaloRef.current = () => {
    if (!halo || !haloSource || !haloStaleRef.current) return;
    haloStaleRef.current = false;
    const vertices = haloSource.length / 3;
    const slots = [...selectedSlotsRef.current].slice(0, Math.floor(WORLD_INSTANCE_OUTLINE_VERTEX_BUDGET / vertices));
    halo.visible = slots.length > 0;
    if (slots.length === 0) return;
    let positions = halo.geometry.getAttribute("position") as BufferAttribute | undefined;
    if (!positions || positions.array.length < slots.length * haloSource.length) {
      halo.geometry.dispose();
      positions = new BufferAttribute(new Float32Array(worldBatchCapacity(slots.length) * haloSource.length), 3);
      halo.geometry.setAttribute("position", positions);
    }
    slots.forEach((slot, position) => writeWorldInstanceOutline(positions.array as Float32Array, position, haloSource, mesh.instanceMatrix.array, slot * 16));
    positions.needsUpdate = true;
    halo.geometry.setDrawRange(0, slots.length * vertices);
  };
  useEffect(() => () => {
    lines?.geometry.dispose();
    (lines?.material as LineBasicMaterial | undefined)?.dispose();
  }, [lines]);
  useEffect(() => {
    if (!lines) return;
    (lines.material as LineBasicMaterial).color.set(palette.neutral.lineColor);
    invalidate();
  }, [invalidate, lines, palette]);

  const cursorRef = useRef(0);
  const pickIndex = useMemo(() => new WorldInstancePickIndex(mesh), [mesh]);
  useLayoutEffect(() => {
    cursorRef.current = 0;
    pickIndex.reset();
    selectedSlotsRef.current.clear();
    haloStaleRef.current = true;
    writeHaloRef.current();
    mesh.count = 0;
    lines?.geometry.setDrawRange(0, 0);
    invalidate();
  }, [batch, instances, invalidate, lines, mesh, outlined, pickIndex, source]);

  const paintRef = useRef<(slot: number) => void>(() => {});
  paintRef.current = useMemo(() => {
    const tints = new Map<string, WorldSurfaceTint>();
    const attribute = geometry.getAttribute("world3dTint") as BufferAttribute;
    return (slot: number) => {
      const instance = instances[batch.indexes[slot]!]!;
      const kind = resolveMeshSelectionPreviewStyle(
        { disabled: instance.disabled, selected: chrome.isSelected(instance.id), hovered: chrome.isHovered(instance.id), highlighted: worldInstanceHighlighted(chrome.isHighlighted(instance.objectKind), instance), celebrating: celebrating.has(instance.id) },
        chrome.previewSelected(instance.id),
      );
      const paint = `${kind}:${instance.tint ?? ""}`;
      let tint = tints.get(paint);
      if (!tint) tints.set(paint, tint = worldInstanceTintV1(kind, palette, heatmap, instance.tint, Boolean(visuals.appearance)));
      (attribute.array as Float32Array).set(tint, slot * 4);
      if (kind === "selected") {
        selectedSlotsRef.current.add(slot);
        haloStaleRef.current = true;
      } else if (selectedSlotsRef.current.delete(slot)) haloStaleRef.current = true;
    };
  }, [batch, celebrating, chrome, geometry, heatmap, instances, palette]);
  const publishPaint = () => {
    geometry.getAttribute("world3dTint").needsUpdate = true;
    writeHaloRef.current();
  };
  const publishPaintRef = useRef(publishPaint);
  publishPaintRef.current = publishPaint;

  const repaint = () => {
    for (let slot = 0; slot < cursorRef.current; slot += 1) paintRef.current(slot);
    publishPaintRef.current();
    invalidate();
  };
  useEffect(repaint, [celebrating, palette]);

  const slotById = useMemo(() => new Map(batch.indexes.map((index, slot) => [instances[index]!.id, slot])), [batch, instances]);
  const touchedRef = useRef<ReadonlySet<string>>(new Set());
  const wideRef = useRef(false);
  useEffect(() => chrome.subscribe(() => {
    const snapshot = chrome.getSnapshot();
    const local = chrome.localHover();
    const touched = new Set([...snapshot.selectedIds, ...(snapshot.hoveredIds ?? []), ...((local ? snapshot.localHoverGroups?.get(local) : undefined) ?? [])]);
    for (const id of [snapshot.hoveredId, local]) if (id) touched.add(id);
    const wide = snapshot.previewInstanceIds !== null || snapshot.hoveredKindId !== null;
    const everything = wide || wideRef.current;
    const changed = new Set([...touchedRef.current, ...touched]);
    wideRef.current = wide;
    touchedRef.current = touched;
    if (everything) return repaint();
    let painted = false;
    for (const id of changed) {
      const slot = slotById.get(id);
      if (slot === undefined || slot >= cursorRef.current) continue;
      paintRef.current(slot);
      painted = true;
    }
    if (!painted) return;
    publishPaintRef.current();
    invalidate();
  }), [chrome, mesh, slotById]);

  const fillRef = useRef<BatchFill>(() => false);
  fillRef.current = (deadline) => {
    const total = batch.indexes.length;
    const start = cursorRef.current;
    if (start >= total) return false;
    if (performance.now() >= deadline) return true;
    const matrices = mesh.instanceMatrix.array as Float32Array;
    const positions = lines?.geometry.getAttribute("position") as BufferAttribute | undefined;
    const next = advanceWorldBatchFill(start, total, (slot) => {
      const index = batch.indexes[slot]!;
      const instance = instances[index]!;
      if (instance.matrix) matrices.set(instance.matrix, slot * 16);
      else writeWorldInstanceMatrix(matrices, slot * 16, worldInstancePosition(instance, index), instance.rotation, instance.scale ?? WORLD_INSTANCE_UNIT_SCALE);
      pickIndex.append(slot);
      paintRef.current(slot);
      if (positions && source && slot < outlined) writeWorldInstanceOutline(positions.array as Float32Array, slot, source, matrices, slot * 16);
    }, () => performance.now(), deadline - performance.now());
    cursorRef.current = next;
    mesh.count = next;
    mesh.instanceMatrix.needsUpdate = true;
    pickIndex.publish(next === total);
    publishPaintRef.current();
    if (positions && source) {
      positions.needsUpdate = true;
      lines!.geometry.setDrawRange(0, Math.min(mesh.count, outlined) * source.length / 3);
    }
    mesh.boundingSphere = null;
    mesh.boundingBox = null;
    onDrawn(batch.key, next);
    return next < total;
  };
  useLayoutEffect(() => {
    const fill: BatchFill = (deadline) => fillRef.current(deadline);
    fills.add(fill);
    return () => void fills.delete(fill);
  }, [fills]);

  const hoveringFace = useRef(false);
  const hit = (slot: number | undefined) => {
    const index = slot === undefined ? undefined : batch.indexes[slot];
    return index === undefined ? null : { index, instance: instances[index]! };
  };
  const faceId = (face: number | null | undefined) => (targets.face && face != null ? meshData.faceIds?.[face] : undefined);
  return (
    <>
      <primitive
        object={mesh}
        dispose={null}
        onClick={(event: { instanceId?: number; faceIndex?: number | null; shiftKey: boolean; ctrlKey: boolean; metaKey: boolean; stopPropagation: () => void }) => {
          const target = hit(event.instanceId);
          if (!target) return;
          if (batch.disabled) {
            event.stopPropagation();
            onInstancePointerDown(target.instance.id, target.index, event);
            return;
          }
          if (!pickEnabled || !world3dFaceHandles(targets, false, event.faceIndex, meshData.faceIds)) return;
          event.stopPropagation();
          const face = faceId(event.faceIndex);
          if (face !== undefined) onWorldPick({ granularity: "face", id: face, merge: mergeMode(event), objectId: target.instance.id });
          else if (targets.mesh) onInstancePointerDown(target.instance.id, target.index, event);
        }}
        onPointerMove={(event: { instanceId?: number; faceIndex?: number | null; stopPropagation: () => void }) => {
          const target = hit(event.instanceId);
          const handled = target !== null && !batch.disabled && pickEnabled && world3dFaceHandles({ ...targets, mesh: !targets.exclusive || targets.mesh === true }, false, event.faceIndex, meshData.faceIds);
          const face = handled ? faceId(event.faceIndex) : undefined;
          if (face === undefined && hoveringFace.current) onComponentHover(null);
          hoveringFace.current = face !== undefined;
          if (!handled) return;
          event.stopPropagation();
          if (face !== undefined) onComponentHover({ objectId: target.instance.id, mode: "face", id: face });
          else onInstancePointerMove(target.instance.id);
        }}
        onPointerOut={() => {
          hoveringFace.current = false;
          onInstancePointerMove(null);
          onComponentHover(null);
        }}
      />
      {lines ? <primitive object={lines} dispose={null} /> : null}
      {halo ? <primitive object={halo} dispose={null} /> : null}
      {wire ? <primitive object={wire} dispose={null} /> : null}
    </>
  );
}

/** 🧊️ Every batch of one pane, with its drawing progress and outline allowance reported as one status. */
export function WorldInstanceBatchLayer({ batches, instances, meshVisuals, meshDataById, showEdges, onStatus, ...shared }: BatchHandlers & {
  readonly batches: readonly WorldInstanceBatch[];
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshVisuals: ReadonlyMap<string, MeshVisuals>;
  readonly meshDataById: ReadonlyMap<string, WorldMeshData>;
  readonly palette: MeshStylePalette;
  readonly chrome: ChromeStore;
  readonly targets: WorldSelectionTargets;
  readonly pickEnabled: boolean;
  readonly showEdges: boolean;
  readonly shading?: string;
  readonly viewShading?: WorldViewOptions["shading"];
  readonly onStatus?: (status: WorldBatchStatus | null) => void;
}) {
  const celebrating = useCelebratingWorldInstanceIds();
  const outline = useMemo(() => worldOutlineAllowance(batches.map((batch) => {
    const visuals = meshVisuals.get(batch.meshId);
    return { count: batch.indexes.length, verticesPerInstance: showEdges && visuals ? (outlineVertices(visuals)?.length ?? 0) / 3 : 0 };
  })), [batches, meshVisuals, showEdges]);
  const invalidate = useThree((state) => state.invalidate);
  const fills = useMemo(() => new Set<BatchFill>(), []);
  useFrame(() => {
    const deadline = performance.now() + WORLD_INSTANCE_BATCH_SLICE_MS;
    for (const fill of fills) {
      if (!fill(deadline)) continue;
      invalidate();
      return;
    }
  });
  const drawnRef = useRef(new Map<string, number>());
  const reportRef = useRef<() => void>(() => {});
  reportRef.current = () => {
    let drawn = 0, total = 0;
    for (const batch of batches) {
      drawn += Math.min(batch.indexes.length, drawnRef.current.get(batch.key) ?? 0);
      total += batch.indexes.length;
    }
    onStatus?.(total === 0 ? null : { drawn, total, outlined: outline.shown, outlinable: outline.total });
  };
  useLayoutEffect(() => {
    drawnRef.current = new Map();
  }, [batches, instances]);
  useLayoutEffect(() => reportRef.current(), [batches, instances, outline]);
  useEffect(() => () => onStatus?.(null), [onStatus]);
  const onDrawn = useMemo(() => (key: string, drawn: number) => {
    drawnRef.current.set(key, drawn);
    reportRef.current();
  }, []);
  return (
    <group userData={BATCH_ROOT_USER_DATA}>
      {batches.map((batch, position) => (
        <WorldInstanceBatchDraw key={batch.key} {...shared} batch={batch} instances={instances} visuals={meshVisuals.get(batch.meshId)!} meshData={meshDataById.get(batch.meshId)!} celebrating={celebrating} outlines={outline.allowed[position]!} onDrawn={onDrawn} fills={fills} />
      ))}
    </group>
  );
}

/** ✂️ Marks the batch root like an instance root, so the section plane clips it. */
const BATCH_ROOT_USER_DATA = { world3dInstanceRoot: true } as const;
/** 💬️ The pane's drawing status line; it alone re-renders while a document fills. */
export function WorldBatchStatusLine({ store, locale }: { readonly store: ReturnType<typeof createWorldBatchStatusStore>; readonly locale: string }) {
  const status = useSyncExternalStore(store.subscribe, store.get, store.get);
  const text = status && worldBatchStatusText(status, locale);
  return <span role="status" aria-live="polite" data-slot="instance-batch-status" className={text ? "pointer-events-none absolute inset-x-2 bottom-2 z-40 bg-background/90 px-2 py-1 text-sm text-foreground" : "sr-only"}>{text}</span>;
}
//#endregion 🔖️World3dHost
