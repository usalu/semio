// #region 🧲️Header
/** ⏯️ `ToolRunTraceLayer` — the React World3d tool run trace: a keyed record store per window fed by
 * the base64url `ToolRunTraceDelta` pages of `World3dScene.toolRunTrace`, one `THREE.InstancedMesh` per
 * `(mesh, verdict)`, verdict paint from design tokens only, age fade to a floor, the highlighted newest
 * `testing` record, and the `provisional` mesh style for document instances a running tool placed.
 * The Rust twin is `♾️infinite/🌍️world/⏯️tool-run-trace/🦀️.rs`; both are pinned by
 * `🧰️framework/🔨️modules/⏯️tool-run/🧫️fixtures/📼️trace-pages.json`.
 * @see ../../../../../../../../🔨️modules/⏯️tool-run/🟦️.ts
 * @see ../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️13/INTERACTIVE-TOOLS-VISIBLE-PROCESS/📋️tool-run-contract.md */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { createContext, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { useCanvasAppearanceSync, useShellScopeOptional, sceneHostPort, BoxGeometry, BufferGeometry, Color, DoubleSide, DynamicDrawUsage, EdgesGeometry, InstancedBufferAttribute, InstancedMesh, LineBasicMaterial, LineDashedMaterial, LineSegments, Mesh, MeshStandardMaterial } from "@semio-tech/ui-react";
import type { ToolRunTraceCursor, ToolRunVerdict } from "@semio-tech/framework/tool-run";
import { TOOL_RUN_PROVISIONAL_PAINT, resolveToolRunTracePalette, type ToolRunTracePalette, TOOL_RUN_TRACE_METRICS, TOOL_RUN_TRACE_VERDICT_PAINT, TOOL_RUN_TRACE_VISIBLE_ALL, toolRunTraceShows, usePrefersReducedMotion, useToolRunTraceStore, type ToolRunTraceBatch, type ToolRunTraceRecordStore, type ToolRunTraceVisibility } from "../../⏯️tool-run-trace/🟦️.tsx";
export { TOOL_RUN_PROVISIONAL_PAINT, toolRunTraceDataAttributes } from "../../⏯️tool-run-trace/🟦️.tsx";
// #endregion 🔌️Adapters

const { useFrame, useThree } = sceneHostPort.fiber;

//#region 🧊️Instancing
/** 🧊️ Creates the instanced mesh one batch draws through. The material fades each instance by its
 * stamp against `uNewestStamp` in the shader, so an age fade costs one uniform per frame. */
export function createToolRunTraceInstancedMesh(geometry: BufferGeometry, verdict: ToolRunVerdict, capacity: number, color = resolveToolRunTracePalette().fill[verdict]): InstancedMesh {
  const paint = TOOL_RUN_TRACE_VERDICT_PAINT[verdict];
  const material = new MeshStandardMaterial({ color: new Color(color), transparent: true, opacity: paint.opacity, depthWrite: false, side: DoubleSide });
  const uniforms = { uNewestStamp: { value: 0 }, uFadeRecords: { value: TOOL_RUN_TRACE_METRICS.fadeRecords }, uFadeFloor: { value: TOOL_RUN_TRACE_METRICS.fadeFloorOpacity } };
  material.onBeforeCompile = (shader) => {
    Object.assign(shader.uniforms, uniforms);
    shader.vertexShader = `attribute float instanceStamp;\nvarying float vToolRunFade;\nuniform float uNewestStamp;\nuniform float uFadeRecords;\nuniform float uFadeFloor;\n${shader.vertexShader}`.replace(
      "#include <begin_vertex>",
      "#include <begin_vertex>\n  vToolRunFade = max(uFadeFloor, 1.0 - (uNewestStamp - instanceStamp) / uFadeRecords * (1.0 - uFadeFloor));",
    );
    shader.fragmentShader = `varying float vToolRunFade;\n${shader.fragmentShader}`.replace("#include <dithering_fragment>", "#include <dithering_fragment>\n  gl_FragColor.a *= vToolRunFade;");
  };
  const mesh = new InstancedMesh(geometry, material, capacity);
  mesh.instanceMatrix.setUsage(DynamicDrawUsage);
  mesh.geometry = geometry.clone();
  mesh.geometry.setAttribute("instanceStamp", new InstancedBufferAttribute(new Float32Array(capacity), 1).setUsage(DynamicDrawUsage));
  mesh.userData.toolRunTraceUniforms = uniforms;
  mesh.count = 0;
  mesh.frustumCulled = false;
  return mesh;
}

/** 🔁️ Uploads a batch's dirty range into its instanced mesh and sets the live count and fade uniform.
 * Returns `false` when the batch outgrew the mesh capacity and the caller must recreate it. */
export function syncToolRunTraceInstancedMesh(mesh: InstancedMesh, batch: ToolRunTraceBatch, newestStamp: number): boolean {
  const capacity = mesh.instanceMatrix.count;
  if (batch.count > capacity) return false;
  const stamps = mesh.geometry.getAttribute("instanceStamp") as InstancedBufferAttribute;
  if (batch.dirtyTo > batch.dirtyFrom) {
    const from = batch.dirtyFrom;
    const to = Math.min(batch.dirtyTo, batch.count);
    if (to > from) {
      (mesh.instanceMatrix.array as Float32Array).set(batch.matrices.subarray(from * 16, to * 16), from * 16);
      (stamps.array as Float32Array).set(batch.stamps.subarray(from, to), from);
      mesh.instanceMatrix.addUpdateRange(from * 16, (to - from) * 16);
      stamps.addUpdateRange(from, to - from);
      mesh.instanceMatrix.needsUpdate = true;
      stamps.needsUpdate = true;
    }
    batch.dirtyFrom = 0;
    batch.dirtyTo = 0;
  }
  mesh.count = batch.count;
  (mesh.userData.toolRunTraceUniforms as { uNewestStamp: { value: number } }).uNewestStamp.value = newestStamp;
  return true;
}

/** 📐️ Next power-of-two instance capacity for `count` records. */
export function toolRunTraceCapacity(count: number): number {
  return 2 ** Math.max(6, Math.ceil(Math.log2(Math.max(1, count))));
}

const UNIT_BOX = new BoxGeometry(1, 1, 1);

function ToolRunTraceBatchMesh({ batch, store, geometry, color }: { readonly color: string; readonly batch: ToolRunTraceBatch; readonly store: ToolRunTraceRecordStore; readonly geometry: BufferGeometry }) {
  const [capacity, setCapacity] = useState(() => toolRunTraceCapacity(batch.count));
  const mesh = useMemo(() => {
    batch.dirtyFrom = 0;
    batch.dirtyTo = batch.count;
    return createToolRunTraceInstancedMesh(geometry, batch.verdict, capacity, color);
  }, [geometry, batch, capacity]);
  useLayoutEffect(() => {
    (mesh.material as MeshStandardMaterial).color.set(color);
  }, [mesh, color]);
  useEffect(() => () => {
    mesh.dispose();
    mesh.geometry.dispose();
    (mesh.material as MeshStandardMaterial).dispose();
  }, [mesh]);
  useFrame(() => {
    if (!syncToolRunTraceInstancedMesh(mesh, batch, store.newestStamp)) setCapacity(toolRunTraceCapacity(batch.count));
  });
  return <primitive object={mesh} raycast={() => null} />;
}

function ToolRunTraceNewestOutline({ store, geometryForMesh, reducedMotion, highlight }: { readonly highlight: string; readonly store: ToolRunTraceRecordStore; readonly geometryForMesh: (mesh: number) => BufferGeometry; readonly reducedMotion: boolean }) {
  const key = store.newestTesting;
  const slot = key === null ? null : [...store.batches()].find((batch) => batch.verdict === "testing" && batch.keys.includes(key));
  const at = slot && key !== null ? slot.keys.indexOf(key) : -1;
  const subject = slot && at >= 0 ? slot.subjects[at] : undefined;
  const edges = useMemo(() => (subject?.kind === "instance3d" ? new EdgesGeometry(geometryForMesh(subject.mesh)) : null), [subject?.kind === "instance3d" ? subject.mesh : -1, geometryForMesh]);
  const line = useMemo(() => (edges ? new LineSegments(edges, new LineBasicMaterial({ transparent: true, depthTest: false, linewidth: TOOL_RUN_TRACE_METRICS.testingOutlineWidth })) : null), [edges]);
  useLayoutEffect(() => {
    line?.material.color.set(highlight);
  }, [line, highlight]);
  useEffect(() => () => {
    line?.geometry.dispose();
    line?.material.dispose();
  }, [line]);
  useFrame(({ clock }) => {
    if (!line || !slot || at < 0) return;
    line.matrixAutoUpdate = false;
    line.matrix.fromArray(slot.matrices, at * 16);
    line.matrixWorldNeedsUpdate = true;
    (line.material as LineBasicMaterial).opacity = reducedMotion ? 1 : 0.6 + 0.4 * Math.abs(Math.sin((clock.elapsedTime * 1000 * Math.PI) / TOOL_RUN_TRACE_METRICS.testingPulseMs));
  });
  return line && subject?.kind === "instance3d" ? <primitive object={line} renderOrder={3} /> : null;
}

/** 🔦️ The ONE record a host focuses (e.g. the hovered row of a suggestion menu): drawn alone, opaque in its
 * verdict paint and outlined in the highlight token, so the viewport answers "this one" instead of the whole
 * search. Re-reads its slot every frame, so a record that moves batch or index stays tracked. */
function ToolRunTraceFocusedRecord({ store, focus, geometryForMesh, palette }: { readonly palette: ToolRunTracePalette; readonly store: ToolRunTraceRecordStore; readonly focus: bigint; readonly geometryForMesh: (mesh: number) => BufferGeometry }) {
  const slot = store.slot(focus);
  const subject = slot ? slot.batch.subjects[slot.index] : undefined;
  const meshIndex = subject?.kind === "instance3d" ? subject.mesh : -1;
  const verdict = slot?.batch.verdict ?? "success";
  const geometry = meshIndex >= 0 ? geometryForMesh(meshIndex) : null;
  const body = useMemo(() => {
    if (!geometry) return null;
    const mesh = new Mesh(geometry, new MeshStandardMaterial({ side: DoubleSide }));
    const outline = new LineSegments(new EdgesGeometry(geometry), new LineBasicMaterial({ transparent: true, depthTest: false, linewidth: TOOL_RUN_TRACE_METRICS.testingOutlineWidth }));
    outline.renderOrder = 3;
    outline.raycast = () => undefined;
    mesh.add(outline);
    mesh.matrixAutoUpdate = false;
    return mesh;
  }, [geometry]);
  useLayoutEffect(() => {
    if (!body) return;
    body.material.color.set(palette.fill[verdict]);
    const outline = body.children[0] as LineSegments;
    (outline.material as LineBasicMaterial).color.set(palette.highlight);
  }, [body, palette, verdict]);
  useEffect(
    () => () => {
      if (!body) return;
      (body.material as MeshStandardMaterial).dispose();
      for (const child of body.children) {
        const line = child as LineSegments;
        line.geometry.dispose();
        (line.material as LineBasicMaterial).dispose();
      }
    },
    [body],
  );
  useFrame(() => {
    const live = store.slot(focus);
    if (!body) return;
    body.visible = live !== null;
    if (!live) return;
    body.matrix.fromArray(live.batch.matrices, live.index * 16);
    body.matrixWorldNeedsUpdate = true;
  });
  return body ? <primitive object={body} renderOrder={3} raycast={() => null} /> : null;
}

export type ToolRunTraceLayerProps = {
  /** 🚚️ `World3dScene.toolRunTrace`. */
  readonly lane: string | null | undefined;
  /** 🔺️ Geometry of the scene's `meshesJson[mesh]`; a unit box when absent. */
  readonly geometryForMesh?: (mesh: number) => BufferGeometry | null;
  /** 👁️ Legend toggles from the window config. */
  readonly visibility?: ToolRunTraceVisibility;
  /** 🐢️ Overrides the live `prefers-reduced-motion` query. */
  readonly reducedMotion?: boolean;
  /** 🧭️ Receives the cursor the window echoes as `toolRunTraceCursor` in its instance view state. */
  readonly onCursor?: (cursor: ToolRunTraceCursor) => void;
  /** 🗂️ A host-owned store (so the host can also spread {@link toolRunTraceDataAttributes}). */
  readonly store?: { readonly store: ToolRunTraceRecordStore; readonly version: number };
  /** 🔦️ When set, only this record draws — see {@link ToolRunTraceFocusedRecord}. */
  readonly focus?: bigint | null;
};

/** ⏯️ Mounts inside the World3d R3F scene: one instanced mesh per visible `(mesh, verdict)` batch plus the
 * highlighted newest `testing` outline. Placement and entity subjects are counted but not drawn in 3d. */
export function ToolRunTraceLayer({ lane, geometryForMesh, visibility = TOOL_RUN_TRACE_VISIBLE_ALL, reducedMotion, onCursor, store: hosted, focus }: ToolRunTraceLayerProps) {
  const own = useToolRunTraceStore(hosted ? undefined : lane, onCursor);
  const { store, version } = hosted ?? own;
  const scope = useShellScopeOptional();
  const invalidate = useThree(state => state.invalidate);
  const [palette, setPalette] = useState(() => resolveToolRunTracePalette(scope?.rootRef.current ?? undefined));
  useCanvasAppearanceSync(() => {
    setPalette(resolveToolRunTracePalette(scope?.rootRef.current ?? undefined));
  }, true, scope?.rootRef.current ?? undefined);
  useLayoutEffect(() => invalidate(), [invalidate, palette]);
  const prefersReduced = usePrefersReducedMotion();
  const geometries = useRef(new Map<number, BufferGeometry>());
  const resolve = useMemo(() => {
    geometries.current.clear();
    return (mesh: number): BufferGeometry => {
      let geometry = geometries.current.get(mesh);
      if (!geometry) {
        geometry = geometryForMesh?.(mesh) ?? UNIT_BOX;
        geometries.current.set(mesh, geometry);
      }
      return geometry;
    };
  }, [geometryForMesh]);
  const batches = useMemo(() => [...store.batches()].filter((batch) => batch.family === "instance3d" && toolRunTraceShows(visibility, batch.verdict)), [store, version, visibility]);
  if (focus !== undefined && focus !== null) {
    return (
      <group name="tool-run-trace">
        <ToolRunTraceFocusedRecord palette={palette} store={store} focus={focus} geometryForMesh={resolve} />
      </group>
    );
  }
  return (
    <group name="tool-run-trace">
      {batches.map((batch) => (
        <ToolRunTraceBatchMesh color={palette.fill[batch.verdict]} key={batch.id} batch={batch} store={store} geometry={resolve(batch.index)} />
      ))}
      {visibility.testing ? <ToolRunTraceNewestOutline highlight={palette.highlight} key={String(store.newestTesting)} store={store} geometryForMesh={resolve} reducedMotion={reducedMotion ?? prefersReduced} /> : null}
    </group>
  );
}
//#endregion 🧊️Instancing

//#region 🟩️Provisional
/** 🟩️ Instance ids (or interaction ids) a running tool placed provisionally. The host provides the set the
 * framework derives from `ArtifactView::tool_run().provisionalEntities`; the World3d instance path paints
 * members with the `provisional` style and excludes them from picking. */
export const ToolRunProvisionalIdsContext = createContext<ReadonlySet<string>>(new Set());

/** 🟩️ Whether `instance` belongs to the provisional set in context. */
export function useToolRunProvisional(instance: { readonly id: string; readonly interactionId?: string }): boolean {
  const ids = useContext(ToolRunProvisionalIdsContext);
  return ids.size > 0 && (ids.has(instance.id) || (instance.interactionId !== undefined && ids.has(instance.interactionId)));
}

/** 🟩️ The dashed `provisional` outline around one instance's border geometry; it breathes with the
 * `toolRun.provisionalDashPeriodMs` token and stands still under reduced motion. */
export function ToolRunProvisionalOutline({ geometry, reducedMotion, color }: { readonly color: string; readonly geometry: EdgesGeometry; readonly reducedMotion?: boolean }) {
  const prefersReduced = usePrefersReducedMotion();
  const still = reducedMotion ?? prefersReduced;
  const [dashSize, gapSize] = TOOL_RUN_PROVISIONAL_PAINT.dash as readonly [number, number];
  const line = useMemo(() => {
    const segments = new LineSegments(geometry, new LineDashedMaterial({ dashSize: dashSize / 100, gapSize: gapSize / 100, depthTest: false, transparent: true, linewidth: TOOL_RUN_TRACE_METRICS.provisionalOutlineWidth }));
    segments.computeLineDistances();
    return segments;
  }, [geometry, dashSize, gapSize]);
  useLayoutEffect(() => {
    line.material.color.set(color);
  }, [line, color]);
  useEffect(() => () => (line.material as LineDashedMaterial).dispose(), [line]);
  useFrame(({ clock }) => {
    (line.material as LineDashedMaterial).opacity = still ? 1 : 0.55 + 0.45 * Math.abs(Math.cos((clock.elapsedTime * 1000 * Math.PI) / TOOL_RUN_PROVISIONAL_PAINT.dashPeriodMs));
  });
  return <primitive object={line} scale={1.002} renderOrder={3} raycast={() => null} />;
}
//#endregion 🟩️Provisional
