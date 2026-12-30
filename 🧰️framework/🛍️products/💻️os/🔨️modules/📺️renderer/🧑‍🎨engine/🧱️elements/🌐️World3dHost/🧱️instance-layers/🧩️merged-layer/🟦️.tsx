/** 🧱️ World3d instance layers, merged layer: the pane's {@link ../🧱️merged-chunks/🟦️.ts | merged chunks} filled over frames, tinted by the chrome, culled by screen size and picked by element and face. */
import { world3dFaceHandles } from "../🧊️instance-node/🟦️.tsx";
import { useEffect, useLayoutEffect, useMemo, useRef } from "../../../⚛️react-port/🟦️.ts";
import { BufferAttribute, BufferGeometry, LineBasicMaterial, LineSegments, Matrix4, Vector3 } from "@semio-tech/ui-react";
import { useFrame, useThree } from "../../🎨️mesh-render/🟦️.tsx";
import { type MeshStylePalette, resolveMeshSelectionPreviewStyle, worldInstanceHighlighted } from "../../🎨️mesh-render/🖌️mesh-style-palette/🟦️.ts";
import { type MeshVisuals } from "../../🎨️mesh-render/🔺️mesh-geometry-and-appearance/🟦️.ts";
import { type WorldInstanceRecord, type WorldMeshData, type WorldSelectionTargets } from "../../🔭️scene-schema/🟦️.ts";
import { WORLD_INSTANCE_UNIT_SCALE, worldInstancePosition } from "../🧊️instance-node/🟦️.tsx";
import { type createWorldInstanceChromeStore } from "../🪟️instance-chrome-store/🟦️.ts";
import { WORLD_INSTANCE_BATCH_SLICE_MS, type WorldBatchStatus } from "../🧩️instance-batches/🟦️.ts";
import { WorldMergedChunks, type WorldMergedElement, type WorldMergedLook } from "../🧱️merged-chunks/🟦️.ts";

//#region 🔖️World3dHost
type ChromeStore = ReturnType<typeof createWorldInstanceChromeStore>;

type MergedHit = { readonly object: unknown; readonly instanceId?: number; readonly faceIndex?: number | null; shiftKey: boolean; ctrlKey: boolean; metaKey: boolean; stopPropagation: () => void };

/** ✂️ Marks the merged root like an instance root, so the section plane clips it. */
const MERGED_ROOT_USER_DATA = { world3dInstanceRoot: true } as const;

/** 🧱️ Draws the merged elements of one pane. */
export function WorldMergedLayer({ indexes, suppressed, instances, meshVisuals, meshDataById, palette, chrome, celebrating, targets, pickEnabled, showEdges, shading, onStatus, onInstancePointerDown, onInstancePointerMove, onWorldPick, onComponentHover, mergeMode }: {
  readonly indexes: readonly number[];
  readonly suppressed: ReadonlySet<string>;
  readonly instances: readonly WorldInstanceRecord[];
  readonly meshVisuals: ReadonlyMap<string, MeshVisuals>;
  readonly meshDataById: ReadonlyMap<string, WorldMeshData>;
  readonly palette: MeshStylePalette;
  readonly chrome: ChromeStore;
  readonly celebrating: ReadonlySet<string>;
  readonly targets: WorldSelectionTargets;
  readonly pickEnabled: boolean;
  readonly showEdges: boolean;
  readonly shading?: string;
  readonly onStatus: (status: WorldBatchStatus | null) => void;
  readonly onInstancePointerDown: (id: string, index: number, event: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean }) => void;
  readonly onInstancePointerMove: (id: string | null) => void;
  readonly onWorldPick: (args: { granularity: string; id: number; merge: string; objectId?: string }) => void;
  readonly onComponentHover: (args: { objectId: string; mode: string; id: number } | null) => void;
  readonly mergeMode: (event: { shiftKey?: boolean; ctrlKey?: boolean; metaKey?: boolean }) => string;
}) {
  const invalidate = useThree((state) => state.invalidate);
  const statusRef = useRef(onStatus);
  statusRef.current = onStatus;
  const engine = useMemo(() => new WorldMergedChunks(), []);
  const halo = useMemo(() => {
    const next = new LineSegments(new BufferGeometry(), new LineBasicMaterial({ depthTest: false }));
    next.userData = { world3dSelectionHalo: true };
    next.visible = false;
    next.frustumCulled = false;
    next.renderOrder = 3;
    next.raycast = () => {};
    return next;
  }, []);
  const byId = useMemo(() => new Map(indexes.map((index) => [instances[index]!.id, index])), [indexes, instances]);
  const culled = useMemo(() => ({ height: -1, world: new Matrix4(), projection: new Matrix4() }), []);
  const stateRef = useRef({ byId, instances, chrome, celebrating, selected: new Set<string>(), kept: new Set<string>(), haloStale: true, culled });
  Object.assign(stateRef.current, { byId, instances, chrome, celebrating });

  const look = useMemo((): WorldMergedLook => ({
    palette,
    shading,
    showEdges,
    kindOf: (id) => {
      const { byId: indexById, instances: records, chrome: store, celebrating: celebrated, selected, kept, culled } = stateRef.current;
      const instance = records[indexById.get(id)!]!;
      const isSelected = store.isSelected(id), isHovered = store.isHovered(id);
      const kind = resolveMeshSelectionPreviewStyle({ disabled: instance.disabled, selected: isSelected, hovered: isHovered, highlighted: worldInstanceHighlighted(store.isHighlighted(instance.objectKind), instance), celebrating: celebrated.has(id) }, store.previewSelected(id));
      const keep = isSelected || isHovered;
      if (keep !== kept.has(id)) {
        if (keep) kept.add(id);
        else kept.delete(id);
        culled.height = -1;
      }
      if ((kind === "selected") !== selected.has(id)) {
        if (kind === "selected") selected.add(id);
        else selected.delete(id);
        stateRef.current.haloStale = true;
      }
      return kind;
    },
  }), [palette, shading, showEdges]);

  const repaint = () => {
    const state = stateRef.current;
    if (state.haloStale && !engine.pending) {
      state.haloStale = false;
      const positions = engine.outlinePositions(state.selected);
      halo.geometry.dispose();
      halo.geometry.setAttribute("position", new BufferAttribute(positions, 3));
      halo.visible = positions.length > 0;
    }
    invalidate();
  };
  const repaintRef = useRef(repaint);
  repaintRef.current = repaint;
  const publish = () => {
    repaint();
    statusRef.current(engine.progress);
  };
  const publishRef = useRef(publish);
  publishRef.current = publish;

  useLayoutEffect(() => {
    const state = stateRef.current;
    for (const id of [...state.selected]) if (!byId.has(id)) state.selected.delete(id);
    for (const id of [...state.kept]) if (!byId.has(id)) state.kept.delete(id);
    engine.setLook(look);
    const elements: WorldMergedElement[] = indexes.map((index) => {
      const instance = instances[index]!;
      const meshId = instance.meshId ?? instance.id;
      return { id: instance.id, position: worldInstancePosition(instance, index), rotation: instance.rotation, scale: instance.scale ?? WORLD_INSTANCE_UNIT_SCALE, visuals: meshVisuals.get(meshId)!, disabled: instance.disabled === true, flatShading: instance.smoothShading === false || meshVisuals.get(meshId)!.geometry?.userData.world3dFlat === true, tint: instance.tint };
    });
    engine.sync(elements, suppressed);
    engine.fill(performance.now() + WORLD_INSTANCE_BATCH_SLICE_MS);
    engine.paint();
    state.haloStale = true;
    state.culled.height = -1;
    publishRef.current();
  }, [byId, engine, indexes, instances, look, meshVisuals, suppressed]);
  useLayoutEffect(() => () => {
    engine.dispose();
    halo.geometry.dispose();
    (halo.material as LineBasicMaterial).dispose();
    statusRef.current(null);
  }, [engine, halo]);
  useEffect(() => {
    (halo.material as LineBasicMaterial).color.set(palette.selected.lineColor);
    invalidate();
  }, [halo, invalidate, palette]);
  useEffect(() => {
    engine.paint();
    publishRef.current();
  }, [celebrating, engine]);

  const touchedRef = useRef<ReadonlySet<string>>(new Set());
  const wideRef = useRef(false);
  useEffect(() => {
    const follow = () => {
      const snapshot = chrome.getSnapshot();
      const local = chrome.localHover();
      const touched = new Set([...snapshot.selectedIds, ...(snapshot.hoveredIds ?? []), ...((local ? snapshot.localHoverGroups?.get(local) : undefined) ?? [])]);
      for (const id of [snapshot.hoveredId, local]) if (id) touched.add(id);
      const wide = snapshot.previewInstanceIds !== null || snapshot.hoveredKindId !== null;
      const changed = wide || wideRef.current ? undefined : new Set([...touchedRef.current, ...touched]);
      wideRef.current = wide;
      touchedRef.current = touched;
      const before = engine.stats.tint;
      const view = stateRef.current.culled;
      const lastHeight = view.height;
      engine.paint(changed);
      if (engine.stats.tint === before && view.height === lastHeight) return;
      view.height = -1;
      repaintRef.current();
    };
    const release = chrome.subscribe(follow);
    follow();
    return release;
  }, [chrome, engine]);

  useFrame(({ camera, size }) => {
    const state = stateRef.current;
    if (engine.pending) {
      engine.fill(performance.now() + WORLD_INSTANCE_BATCH_SLICE_MS);
      state.culled.height = -1;
      publishRef.current();
      return;
    }
    camera.updateMatrixWorld();
    const view = state.culled;
    if (size.height === view.height && view.world.equals(camera.matrixWorld) && view.projection.equals(camera.projectionMatrix)) return;
    view.height = size.height;
    view.world.copy(camera.matrixWorld);
    view.projection.copy(camera.projectionMatrix);
    if (engine.cull(camera as unknown as Parameters<WorldMergedChunks["cull"]>[0] & { position: Vector3 }, size.height, state.kept)) invalidate();
  });

  const hoveringFace = useRef(false);
  const hit = (event: MergedHit) => {
    const id = engine.elementAt(event.object, event.instanceId);
    const index = id === null ? undefined : stateRef.current.byId.get(id);
    return index === undefined ? null : { index, instance: instances[index]! };
  };
  const faceId = (instance: WorldInstanceRecord, face: number | null | undefined) => (targets.face && face != null ? meshDataById.get(instance.meshId ?? instance.id)?.faceIds?.[face] : undefined);
  return (
    <group userData={MERGED_ROOT_USER_DATA}>
      <primitive
        object={engine.root}
        dispose={null}
        onClick={(event: MergedHit) => {
          const target = hit(event);
          if (!target) return;
          if (target.instance.disabled) {
            event.stopPropagation();
            onInstancePointerDown(target.instance.id, target.index, event);
            return;
          }
          if (!pickEnabled || !world3dFaceHandles(targets, false, event.faceIndex, meshDataById.get(target.instance.meshId ?? target.instance.id)?.faceIds)) return;
          event.stopPropagation();
          const face = faceId(target.instance, event.faceIndex);
          if (face !== undefined) onWorldPick({ granularity: "face", id: face, merge: mergeMode(event), objectId: target.instance.id });
          else if (targets.mesh) onInstancePointerDown(target.instance.id, target.index, event);
        }}
        onPointerMove={(event: MergedHit) => {
          const target = hit(event);
          const handled = target !== null && !target.instance.disabled && pickEnabled && world3dFaceHandles({ ...targets, mesh: !targets.exclusive || targets.mesh === true }, false, event.faceIndex, meshDataById.get(target.instance.meshId ?? target.instance.id)?.faceIds);
          const face = handled ? faceId(target.instance, event.faceIndex) : undefined;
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
      <primitive object={halo} dispose={null} />
    </group>
  );
}
//#endregion 🔖️World3dHost
