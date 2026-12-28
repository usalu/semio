// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🗺️WorldTerrainLayer/component.tsx
/** ⛰️ `🗺️WorldTerrainLayer` — chunked-DEM-tile GIS terrain mesh mounted alongside `WorldInstancesLayer` inside the shared `World3d` viewport, driven by a wasm `TerrainSession`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { editorOwnsEscape } from "../⌨️editor-input/🟦️.ts";
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { BufferAttribute, BufferGeometry, DoubleSide, LineBasicMaterial, MeshBasicMaterial, MeshStandardMaterial, sceneHostPort } from "@semio-tech/ui-react";
import { createTerrainSession } from "../🪪️WasmSessionLoader/🟦️.tsx";
import type { TerrainStatusStore } from "./🚦️load-status/🟦️.ts";
import { parseTerrainMeasureGrid, type TerrainMeasurePoint } from "./📏️measure/🟦️.ts";
import { TerrainMeasurePress, type TerrainMeasureStore } from "./📏️measure/🗂️store/🟦️.ts";
import type { TerrainReadoutStore } from "./🎯️readout/🟦️.ts";
import { useTerrainReadout } from "./🎯️readout/🪝️pointer/🟦️.ts";
import { attachTerrainLight, useTerrainShadows } from "./🌘️shadows/🪝️apply/🟦️.ts";
import { floodTerrainMaterial, TERRAIN_DRY } from "./🌊️water/🎨️material/🟦️.ts";
import { TerrainBrushRing, TerrainTileVisual, type TerrainStrokeDrawing, type TerrainTileMeshPayload } from "./🧱️tile/🟦️.tsx";
import { TerrainMeasureScene } from "./📏️measure/🧭️scene/🟦️.tsx";
import { TerrainTileRenderer } from "./🧵️tile-stream/🟦️.ts";
import { parseTerrainOverlayDescriptor, TerrainContourDeclutter, type TerrainRegionSource } from "./🗺️overlays/🟦️.tsx";
import type { TerrainPicksV1 } from "./🗺️overlays/🎯️picks/🟦️.ts";
import { TerrainBrushStroke, type TerrainBrushSample } from "./🖌️brush/👆️stroke.ts";
import { TerrainStrokeView } from "./🖌️brush/👁️preview.ts";
import { parseTerrainBrushAction } from "./🖌️brush/🟦️.ts";
import { TerrainPositionDrag, type TerrainPositionMove } from "./🗺️overlays/📍️move-position.ts";
import { attachTerrainRamps, createTerrainRampTexture, relightTerrainRamp, showTerrainRamp } from "./🎨️shading/🟦️.ts";
import { terrainDisplayMode, terrainSun, type TerrainDisplayMode, type TerrainSun } from "../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🎨️display/🟦️.ts";
export { WorldTerrainLegend } from "./🧭️legend/🟦️.tsx";
export { createTerrainStatusStore } from "./🚦️load-status/🟦️.ts";
export { WorldTerrainStatusLine } from "./🚦️load-status/🪧️line/🟦️.tsx";
export { createTerrainMeasureStore } from "./📏️measure/🗂️store/🟦️.ts";
export { createTerrainReadoutStore } from "./🎯️readout/🟦️.ts";
export { WorldTerrainReadoutLine } from "./🎯️readout/🪧️line/🟦️.tsx";
export { createTerrainCompassStore } from "./🧭️compass/🟦️.ts";
export { WorldTerrainCompass } from "./🧭️compass/🪧️control/🟦️.tsx";
export { WorldTerrainCompassFlight } from "./🧭️compass/🎥️flight/🟦️.tsx";
export { useTerrainWaterV1 } from "./🌊️water/🪝️kept/🟦️.ts";
export { WorldTerrainWaterControl } from "./🌊️water/🪧️control/🟦️.tsx";
export { WorldTerrainHud } from "./🖥️hud/🟦️.tsx";
export { WorldTerrainMeasurePanel } from "./📏️measure/🪧️panel/🟦️.tsx";
// #endregion 🔌️Adapters

//#region 🔖️WorldTerrainLayerHost
//#region TerrainStyle
export type WorldTerrainStyle = {
  readonly tileUrlTemplate: string;
  readonly elevationGridJson?: string;
  readonly projectOriginLon: number;
  readonly projectOriginLat: number;
  readonly exaggeration: number;
  readonly colorRamp: string;
  readonly displayMode: TerrainDisplayMode;
  readonly sun: TerrainSun;
  readonly minZoom: number;
  readonly maxZoom: number;
};

export function parseWorldTerrainStyle(json: string | undefined): WorldTerrainStyle | null {
  if (!json) return null;
  try {
    const parsed = JSON.parse(json) as Partial<WorldTerrainStyle> & { readonly elevationGrid?: unknown; readonly sunAzimuthDegrees?: unknown; readonly sunAltitudeDegrees?: unknown };
    const elevationGridJson = parsed.elevationGrid == null ? undefined : JSON.stringify(parsed.elevationGrid);
    if (!elevationGridJson && typeof parsed.tileUrlTemplate !== "string") return null;
    return {
      tileUrlTemplate: parsed.tileUrlTemplate ?? "",
      elevationGridJson,
      projectOriginLon: parsed.projectOriginLon ?? 0,
      projectOriginLat: parsed.projectOriginLat ?? 0,
      exaggeration: parsed.exaggeration ?? 1,
      colorRamp: parsed.colorRamp ?? "hypsometric",
      displayMode: terrainDisplayMode(parsed.displayMode),
      sun: terrainSun(parsed.sunAzimuthDegrees, parsed.sunAltitudeDegrees),
      minZoom: terrainZoom(parsed.minZoom, 6),
      maxZoom: terrainZoom(parsed.maxZoom, 14),
    };
  } catch {
    return null;
  }
}

function terrainZoom(value: unknown, fallback: number): number {
  return typeof value === "number" && Number.isInteger(value) && value >= 0 ? Math.min(value, 31) : fallback;
}
//#endregion TerrainStyle

//#region TerrainMesh
function geometryFromTerrainMesh(mesh: TerrainTileMeshPayload): BufferGeometry {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(mesh.positions), 3));
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array(mesh.normals), 3));
  attachTerrainRamps(geometry, mesh);
  attachTerrainLight(geometry);
  geometry.setIndex(mesh.indices);
  return geometry;
}
//#endregion TerrainMesh

//#region WorldTerrainLayer
/** ⛰️ Renders GIS 3D terrain as chunked DEM-tile meshes inside the shared `World3d` viewport —
 * mounted alongside `WorldInstancesLayer` when `scene.terrainJson` is present. */
export function WorldTerrainLayer({ locale, terrainJson, cameraPosition, cameraTarget, onFeatureHover, onOriginElevation, brush, onElevationStroke, movePosition, onPositionMoved, statusStore, measure, readout, shadows, waterLevel, selectedIds, onFeatureSelect, picks }: {
  readonly locale: string;
  readonly terrainJson: string | undefined;
  readonly cameraPosition: readonly [number, number, number];
  readonly cameraTarget: readonly [number, number, number];
  readonly onFeatureHover?: (name: string | null) => void;
  readonly onOriginElevation?: (elevation: number) => void;
  readonly brush?: { readonly radius: number; readonly key: string };
  readonly onElevationStroke?: (samples: readonly TerrainBrushSample[]) => void;
  readonly movePosition?: string;
  readonly onPositionMoved?: (move: TerrainPositionMove) => void;
  readonly statusStore?: TerrainStatusStore;
  readonly measure?: TerrainMeasureStore;
  readonly readout?: TerrainReadoutStore;
  readonly shadows?: boolean;
  readonly waterLevel?: number | null;
  readonly selectedIds?: readonly string[];
  readonly onFeatureSelect?: (id: string, event: MouseEvent) => void;
  readonly picks?: TerrainPicksV1;
}) {
  const style = useMemo(() => parseWorldTerrainStyle(terrainJson), [terrainJson]);
  const overlaysJson = useMemo(() => JSON.stringify(parseTerrainOverlayDescriptor(terrainJson).overlays), [terrainJson]);
  const grid = useMemo(() => parseTerrainMeasureGrid(terrainJson), [terrainJson]);
  const regionSource = useMemo((): TerrainRegionSource | undefined => grid ? { bounds: grid.bounds, regions: parseTerrainOverlayDescriptor(terrainJson).overlays?.regions ?? [] } : undefined, [grid, terrainJson]);
  const selected = useMemo(() => new Set(selectedIds), [selectedIds]);
  const rendererRef = useRef<TerrainTileRenderer<BufferGeometry, TerrainTileMeshPayload> | null>(null);
  const stroke = useMemo(() => new TerrainBrushStroke(), []);
  const positionDrag = useMemo(() => new TerrainPositionDrag(), []);
  const measurePress = useMemo(() => new TerrainMeasurePress(), []);
  const [geometries, setGeometries] = useState<Map<string, BufferGeometry>>(new Map());
  const canvas = sceneHostPort.fiber.useThree(state => state.gl.domElement);
  const invalidate = sceneHostPort.fiber.useThree((state) => state.invalidate);
  const strokeView = useMemo(() => new TerrainStrokeView(() => invalidate()), [invalidate]);
  const displayMode = style?.displayMode ?? "elevation";
  const colorRamp = style?.colorRamp ?? "hypsometric";
  const water = useMemo(() => ({ value: TERRAIN_DRY }), []);
  const hasTerrain = style !== null;
  const material = useMemo(() => {
    if (!hasTerrain) return null;
    const map = createTerrainRampTexture(displayMode, colorRamp);
    const result = displayMode === "elevation"
      ? new MeshStandardMaterial({ map, side: DoubleSide, roughness: 1, metalness: 0, vertexColors: true })
      : new MeshBasicMaterial({ map, side: DoubleSide, toneMapped: false, vertexColors: true });
    floodTerrainMaterial(result, water);
    return result;
  }, [hasTerrain, displayMode, colorRamp, water]);

  useEffect(() => () => {
    material?.map?.dispose();
    material?.dispose();
  }, [material]);

  useLayoutEffect(() => {
    for (const geometry of geometries.values()) showTerrainRamp(geometry, displayMode);
  }, [geometries, displayMode]);

  useEffect(() => {
    if (style || !terrainJson) return undefined;
    statusStore?.publish({ kind: "failed", failure: "data" });
    return () => statusStore?.publish(null);
  }, [style, terrainJson, statusStore]);

  useEffect(() => {
    setGeometries(new Map());
    if (!style) return undefined;
    const renderer = new TerrainTileRenderer(style, setGeometries, { createSession: createTerrainSession, geometry: geometryFromTerrainMesh, shade: relightTerrainRamp, publish: (status) => statusStore?.publish(status) });
    rendererRef.current = renderer;
    const unbind = statusStore?.bind({ retry: () => renderer.retry(), cancel: () => renderer.cancel() });
    void renderer.init();
    return () => {
      unbind?.();
      renderer.dispose();
      if (rendererRef.current === renderer) rendererRef.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- only another tile source needs another session; `update` takes everything else.
  }, [style?.tileUrlTemplate, !style?.elevationGridJson, statusStore]);

  useEffect(() => {
    if (style) rendererRef.current?.update(style);
  }, [style]);

  useEffect(() => {
    if (!style) return;
    rendererRef.current?.relight(style.sun);
    invalidate();
    // eslint-disable-next-line react-hooks/exhaustive-deps -- only the angles relight the mounted tiles.
  }, [style?.sun.azimuthDegrees, style?.sun.altitudeDegrees]);

  const brushRadius = style?.elevationGridJson && onElevationStroke ? brush?.radius : undefined;
  const [brushAt, setBrushAt] = useState<TerrainBrushSample>();
  const hoverBrush = useCallback((sample: TerrainBrushSample | undefined) => setBrushAt((previous) => previous?.[0] === sample?.[0] && previous?.[1] === sample?.[1] ? previous : sample), []);
  useEffect(() => setBrushAt(undefined), [brush?.key]);
  const gridDimensions = useMemo((): readonly [number, number] | undefined => {
    if (!style?.elevationGridJson) return undefined;
    const rows = (JSON.parse(style.elevationGridJson) as { readonly rowsMillimetres?: readonly (readonly number[])[] }).rowsMillimetres;
    return rows?.[0] ? [rows[0].length, rows.length] : undefined;
  }, [style?.elevationGridJson]);

  const readPoint = useCallback((origin: readonly number[], direction: readonly number[]): TerrainMeasurePoint | undefined => rendererRef.current?.pickElevationGrid(origin, direction)?.coordinates, []);
  useTerrainReadout(readout, grid, readPoint);
  const shaded = shadows && (displayMode === "elevation" || displayMode === "hillshade");
  useTerrainShadows(geometries, { dimensions: gridDimensions, exaggeration: style?.exaggeration ?? 1, sun: shaded ? style?.sun : undefined, invalidate });

  const submerged = typeof waterLevel === "number" && style?.elevationGridJson ? waterLevel * style.exaggeration : TERRAIN_DRY;
  useLayoutEffect(() => {
    water.value = submerged;
    invalidate();
  }, [water, submerged, invalidate]);

  useEffect(() => {
    if (!style) return;
    rendererRef.current?.scheduleRefresh(JSON.stringify({ position: cameraPosition, target: cameraTarget, minZoom: style.minZoom, maxZoom: style.maxZoom }));
  }, [style, cameraPosition, cameraTarget]);

  useEffect(() => {
    if (!onOriginElevation) return;
    for (const key of geometries.keys()) {
      const elevation = rendererRef.current?.getOriginElevation(key);
      if (elevation === undefined) continue;
      onOriginElevation(elevation);
      break;
    }
  }, [geometries, onOriginElevation]);

  /** 👁️ Starts, extends or ends the drawn preview of the open stroke. */
  const previewStroke = useMemo((): TerrainStrokeDrawing => {
    const show = (samples: readonly TerrainBrushSample[]) => {
      if (stroke.limited) rendererRef.current?.limitStroke(true);
      if (strokeView.follow(samples) && style) for (const geometry of geometries.values()) relightTerrainRamp(geometry, style.exaggeration, style.sun);
      invalidate();
    };
    return {
      begin: (geometry, sample) => {
        rendererRef.current?.limitStroke(false);
        const action = brush?.key ? parseTerrainBrushAction(JSON.parse(brush.key)) : undefined;
        if (action && style?.elevationGridJson) strokeView.begin(style.elevationGridJson, action.arguments, style.exaggeration, geometry, sample);
        show([sample]);
      },
      show,
      end: (committed, samples) => {
        if (committed) show(samples);
        strokeView.end(committed);
        if (!committed && style) for (const geometry of geometries.values()) relightTerrainRamp(geometry, style.exaggeration, style.sun);
        invalidate();
      },
    };
  }, [stroke, strokeView, brush?.key, style, geometries, invalidate]);

  useEffect(() => {
    const cancel = () => stroke.cancel();
    if (!brush?.key || !style?.elevationGridJson) return cancel;
    const keyDown = (event: KeyboardEvent) => { if (editorOwnsEscape(canvas, event)) cancel(); };
    const pointerCancel = (event: PointerEvent) => stroke.cancel(event.pointerId);
    const captureLost = (event: PointerEvent) => stroke.captureLost(event.pointerId, window.requestAnimationFrame.bind(window));
    window.addEventListener("blur", cancel);
    window.addEventListener("keydown", keyDown);
    window.addEventListener("pointercancel", pointerCancel, true);
    window.addEventListener("lostpointercapture", captureLost, true);
    return () => {
      window.removeEventListener("blur", cancel);
      window.removeEventListener("keydown", keyDown);
      window.removeEventListener("pointercancel", pointerCancel, true);
      window.removeEventListener("lostpointercapture", captureLost, true);
      cancel();
      strokeView.reset();
    };
  }, [canvas, stroke, strokeView, brush?.key, style?.elevationGridJson, style?.projectOriginLon, style?.projectOriginLat, style?.exaggeration]);

  useLayoutEffect(() => {
    if (!movePosition || !style?.elevationGridJson) return;
    const cancel = () => positionDrag.cancel();
    const keyDown = (event: KeyboardEvent) => { if (editorOwnsEscape(canvas, event)) cancel(); };
    const cancelPointer = (event: PointerEvent) => positionDrag.cancel(event.pointerId);
    window.addEventListener("keydown", keyDown, true);
    window.addEventListener("blur", cancel);
    window.addEventListener("wheel", cancel, true);
    window.addEventListener("pointercancel", cancelPointer, true);
    window.addEventListener("lostpointercapture", cancelPointer, true);
    return () => {
      window.removeEventListener("keydown", keyDown, true);
      window.removeEventListener("blur", cancel);
      window.removeEventListener("wheel", cancel, true);
      window.removeEventListener("pointercancel", cancelPointer, true);
      window.removeEventListener("lostpointercapture", cancelPointer, true);
      cancel();
    };
  }, [canvas, positionDrag, movePosition, terrainJson, style?.elevationGridJson]);

  useEffect(() => {
    if (!measure) return;
    const down = (event: PointerEvent) => measurePress.interrupt(event.pointerId, event.pointerType);
    const cancel = (event: PointerEvent) => measurePress.cancel(event.pointerId);
    window.addEventListener("pointerdown", down, true);
    window.addEventListener("pointercancel", cancel, true);
    return () => {
      window.removeEventListener("pointerdown", down, true);
      window.removeEventListener("pointercancel", cancel, true);
    };
  }, [measurePress, measure]);

  if (!style || !material) return null;

  return (
    <group>
      {[...geometries.entries()].map(([key, geometry]) => (
        <TerrainTileVisual key={key} locale={locale} tileKey={key} geometry={geometry} material={material} renderer={rendererRef.current} overlaysJson={overlaysJson} regionSource={regionSource} selectedIds={selected} onFeatureHover={onFeatureHover} onFeatureSelect={onFeatureSelect} picks={picks} stroke={stroke} radius={brushRadius} onBrushHover={hoverBrush} onElevationStroke={onElevationStroke} previewStroke={previewStroke} positionDrag={positionDrag} onPositionMoved={style.elevationGridJson && movePosition ? onPositionMoved : undefined} measurePress={measurePress} measure={style.elevationGridJson ? measure : undefined} />
      ))}
      {measure && grid ? [...geometries.entries()].map(([key, geometry]) => <TerrainMeasureScene key={key} store={measure} grid={grid} geometry={geometry} exaggeration={style.exaggeration} />) : null}
      <TerrainContourDeclutter revision={geometries} pick={(origin, direction) => rendererRef.current?.pickElevationGrid(origin, direction)?.position} />
      {brushRadius !== undefined && brushAt && gridDimensions ? [...geometries.entries()].map(([key, geometry]) => (
        <TerrainBrushRing key={key} geometry={geometry} dimensions={gridDimensions} sample={brushAt} radius={brushRadius} />
      )) : null}
    </group>
  );
}

//#endregion WorldTerrainLayer
//#endregion 🔖️WorldTerrainLayerHost
