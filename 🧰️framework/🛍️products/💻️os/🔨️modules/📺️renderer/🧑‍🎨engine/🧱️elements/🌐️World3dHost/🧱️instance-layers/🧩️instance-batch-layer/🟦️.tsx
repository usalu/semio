/** 🧊️ World3d instance layers, batch layer: one instanced draw per {@link ../🧩️instance-batches/🟦️.ts | batch}, filled over frames, styled per instance and picked by draw slot. */
import { useEffect, useLayoutEffect, useMemo, useRef, useSyncExternalStore } from "../../../⚛️react-port/🟦️.ts";
import { Box3, BufferAttribute, BufferGeometry, Color, DoubleSide, InstancedMesh, LineBasicMaterial, LineSegments, MeshStandardMaterial } from "@semio-tech/ui-react";
import { useFrame, useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { type MeshStylePalette, resolveMeshSelectionPreviewStyle, worldInstanceHighlighted } from "../../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { type MeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { worldFaceOrientationMaterialV1 } from "../../🎨️mesh-render/🧭️face-orientation/🟦️.ts";
import { useCelebratingWorldInstanceIds } from "../../🎨️mesh-render/🎊️instance-celebration/🟦️.ts";
import { worldShadingOpacityV1, worldShadingShowsHiddenEdgesV1, type WorldInstanceRecord, type WorldMeshData, type WorldSelectionTargets } from "../../🔭️scene-schema/🟦️.ts";
import { WORLD_INSTANCE_UNIT_SCALE, worldInstancePosition } from "../🧊️instance-node/🟦️.tsx";
import { type createWorldInstanceChromeStore } from "../🪟️instance-chrome-store/🟦️.ts";
import { advanceWorldBatchFill, createWorldBatchStatusStore, WORLD_INSTANCE_BATCH_SLICE_MS, worldBatchCapacity, worldBatchStatusText, worldOutlineAllowance, writeWorldInstanceMatrix, writeWorldInstanceOutline, type WorldBatchStatus, type WorldInstanceBatch } from "../🧩️instance-batches/🟦️.ts";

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
  readonly onDrawn: (key: string, drawn: number) => void;
  readonly fills: Set<BatchFill>;
};

/** ⏳️ Writes one batch until the frame's deadline; `true` while instances remain. */
type BatchFill = (deadline: number) => boolean;

function outlineVertices(visuals: MeshVisuals): ArrayLike<number> | null {
  const source = visuals.edge ?? visuals.border;
  return source ? (source.getAttribute("position").array as ArrayLike<number>) : null;
}

/** 📦️ One instanced draw with its merged outline: refilled when its records change, repainted on chrome changes, picked by draw slot. Instances needing a node of their own (textures, component picking, provisional, gumball preview) never reach it; section caps and per-instance glow are not drawn. */
function WorldInstanceBatchDraw({ batch, instances, visuals, meshData, palette, chrome, celebrating, targets, pickEnabled, outlines, shading, onDrawn, fills, onInstancePointerDown, onInstancePointerMove, onWorldPick, onComponentHover, mergeMode }: BatchProps) {
  const invalidate = useThree((state) => state.invalidate);
  const geometry = visuals.geometry!;
  const capacity = worldBatchCapacity(batch.indexes.length);
  const vertexColors = geometry.hasAttribute("color");
  const oriented = shading === "orientation";
  const factor = worldShadingOpacityV1(shading);
  const authored = !oriented && factor === 1 && visuals.appearance && !visuals.appearance.closed ? visuals.appearance.materials : null;
  const opacity = (batch.disabled ? palette.disabled.opacity : 1) * factor;
  const mesh = useMemo(() => {
    const material = authored ?? (oriented ? worldFaceOrientationMaterialV1() : new MeshStandardMaterial({ color: "#ffffff", vertexColors, side: DoubleSide, polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1, flatShading: batch.flatShading, metalness: 0, roughness: 1, transparent: opacity < 1, opacity, depthWrite: factor === 1 }));
    const next = new InstancedMesh(geometry, material, capacity);
    next.count = 0;
    next.frustumCulled = false;
    return next;
  }, [authored, batch.flatShading, capacity, factor, geometry, opacity, oriented, vertexColors]);
  useEffect(() => () => {
    if (!authored) (mesh.material as MeshStandardMaterial).dispose();
    mesh.dispose();
  }, [authored, mesh]);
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
  useLayoutEffect(() => {
    cursorRef.current = 0;
    mesh.count = Math.min(mesh.count, batch.indexes.length);
    lines?.geometry.setDrawRange(0, Math.min(mesh.count, outlined) * (source?.length ?? 0) / 3);
    invalidate();
  }, [batch, instances, invalidate, lines, mesh, outlined, source]);

  const paintRef = useRef<(slot: number) => void>(() => {});
  paintRef.current = useMemo(() => {
    const colors = new Map<string, Color>();
    const color = (hex: string) => {
      let value = colors.get(hex);
      if (!value) colors.set(hex, value = new Color(hex));
      return value;
    };
    return (slot: number) => {
      const instance = instances[batch.indexes[slot]!]!;
      const kind = resolveMeshSelectionPreviewStyle(
        { disabled: instance.disabled, selected: chrome.isSelected(instance.id), hovered: chrome.isHovered(instance.id), highlighted: worldInstanceHighlighted(chrome.isHighlighted(instance.objectKind), instance), celebrating: celebrating.has(instance.id) },
        chrome.previewSelected(instance.id),
      );
      const untinted = (vertexColors || authored !== null) && (kind === "neutral" || kind === "disabled");
      mesh.setColorAt(slot, color(oriented || untinted ? "#ffffff" : palette[kind].meshColor));
    };
  }, [authored, batch, celebrating, chrome, instances, mesh, oriented, palette, vertexColors]);

  const repaint = () => {
    for (let slot = 0; slot < cursorRef.current; slot += 1) paintRef.current(slot);
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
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
    if (!painted || !mesh.instanceColor) return;
    mesh.instanceColor.needsUpdate = true;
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
      writeWorldInstanceMatrix(matrices, slot * 16, worldInstancePosition(instance, index), instance.rotation, instance.scale ?? WORLD_INSTANCE_UNIT_SCALE);
      paintRef.current(slot);
      if (positions && source && slot < outlined) writeWorldInstanceOutline(positions.array as Float32Array, slot, source, matrices, slot * 16);
    }, () => performance.now(), deadline - performance.now());
    cursorRef.current = next;
    mesh.count = Math.max(mesh.count, next);
    mesh.instanceMatrix.needsUpdate = true;
    if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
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
          if (!pickEnabled) return;
          event.stopPropagation();
          const face = faceId(event.faceIndex);
          if (face !== undefined) onWorldPick({ granularity: "face", id: face, merge: mergeMode(event), objectId: target.instance.id });
          else if (targets.mesh) onInstancePointerDown(target.instance.id, target.index, event);
        }}
        onPointerMove={(event: { instanceId?: number; faceIndex?: number | null; stopPropagation: () => void }) => {
          const target = hit(event.instanceId);
          if (!target || batch.disabled || !pickEnabled) return;
          event.stopPropagation();
          const face = faceId(event.faceIndex);
          if (face !== undefined) onComponentHover({ objectId: target.instance.id, mode: "face", id: face });
          else onInstancePointerMove(target.instance.id);
        }}
        onPointerOut={() => {
          onInstancePointerMove(null);
          onComponentHover(null);
        }}
      />
      {lines ? <primitive object={lines} dispose={null} /> : null}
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
