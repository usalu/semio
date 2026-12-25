// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/🗺️WorldTerrainLayer/component.tsx
/** ⛰️ `🗺️WorldTerrainLayer` — chunked-DEM-tile GIS terrain mesh mounted alongside `WorldInstancesLayer` inside the shared `World3d` viewport, driven by a wasm `TerrainSession`. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "../⚛️react-port/🟦️.ts";
import { BufferAttribute, BufferGeometry, DoubleSide, LineBasicMaterial, MeshBasicMaterial, MeshStandardMaterial, sceneHostPort } from "@semio-tech/ui-react";
import { createTerrainSession } from "../🪪️WasmSessionLoader/🟦️.tsx";
import type { TerrainStatusStore } from "./🚦️load-status/🟦️.ts";
import { parseTerrainMeasureGrid, TerrainMeasurePress, type TerrainMeasureStore } from "./📏️measure/🟦️.ts";
import { TerrainMeasureScene } from "./📏️measure/🧭️scene/🟦️.tsx";
import { terrainPointerHovers, terrainPointerInterrupts } from "./👆️pointer/🟦️.ts";
import { TerrainTileRenderer } from "./🧵️tile-stream/🟦️.ts";
import { parseTerrainOverlayDescriptor, TerrainContourDeclutter, TerrainMapFeatures, type TerrainOverlayTile, type TerrainRegionSource } from "./🗺️overlays/🟦️.tsx";
import { TerrainBrushStroke, type TerrainBrushSample, type TerrainStrokeRelease } from "./🖌️brush/👆️stroke.ts";
import { terrainBrushOutline, terrainBrushOutlineLift } from "./🖌️brush/⭕️outline.ts";
import { TerrainStrokeView } from "./🖌️brush/👁️preview.ts";
import { parseTerrainBrushAction } from "./🖌️brush/🟦️.ts";
import { TerrainPositionDrag, type TerrainPositionMove } from "./🗺️overlays/📍️move-position.ts";
import { attachTerrainRamps, createTerrainRampTexture, relightTerrainRamp, showTerrainRamp, type TerrainTileRampPayload } from "./🎨️shading/🟦️.ts";
import { terrainDisplayMode, terrainSun, type TerrainDisplayMode, type TerrainSun } from "../../../../../../../🔨️modules/🗺️surface/🏔️terrain/🎨️display/🟦️.ts";
export { WorldTerrainLegend } from "./🧭️legend/🟦️.tsx";
export { createTerrainStatusStore } from "./🚦️load-status/🟦️.ts";
export { WorldTerrainStatusLine } from "./🚦️load-status/🪧️line/🟦️.tsx";
export { createTerrainMeasureStore } from "./📏️measure/🟦️.ts";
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
type TerrainTileMeshPayload = TerrainTileRampPayload & {
  readonly positions: number[];
  readonly normals: number[];
  readonly indices: number[];
};

function geometryFromTerrainMesh(mesh: TerrainTileMeshPayload): BufferGeometry {
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new BufferAttribute(new Float32Array(mesh.positions), 3));
  geometry.setAttribute("normal", new BufferAttribute(new Float32Array(mesh.normals), 3));
  attachTerrainRamps(geometry, mesh);
  geometry.setIndex(mesh.indices);
  return geometry;
}
//#endregion TerrainMesh

//#region WorldTerrainLayer
/** ⛰️ Renders GIS 3D terrain as chunked DEM-tile meshes inside the shared `World3d` viewport —
 * mounted alongside `WorldInstancesLayer` when `scene.terrainJson` is present. */
export function WorldTerrainLayer({ terrainJson, cameraPosition, cameraTarget, onFeatureHover, onOriginElevation, brush, onElevationStroke, movePosition, onPositionMoved, statusStore, measure, selectedIds }: {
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
  readonly selectedIds?: readonly string[];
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
  const invalidate = sceneHostPort.fiber.useThree((state) => state.invalidate);
  const strokeView = useMemo(() => new TerrainStrokeView(() => invalidate()), [invalidate]);
  const displayMode = style?.displayMode ?? "elevation";
  const colorRamp = style?.colorRamp ?? "hypsometric";
  const material = useMemo(() => {
    const map = createTerrainRampTexture(displayMode, colorRamp);
    return displayMode === "elevation"
      ? new MeshStandardMaterial({ map, side: DoubleSide, roughness: 1, metalness: 0 })
      : new MeshBasicMaterial({ map, side: DoubleSide, toneMapped: false });
  }, [displayMode, colorRamp]);

  useEffect(() => () => {
    material.map?.dispose();
    material.dispose();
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
    const keyDown = (event: KeyboardEvent) => { if (event.key === "Escape") cancel(); };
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
  }, [stroke, strokeView, brush?.key, style?.elevationGridJson, style?.projectOriginLon, style?.projectOriginLat, style?.exaggeration]);

  useLayoutEffect(() => {
    if (!movePosition || !style?.elevationGridJson) return;
    const cancel = () => positionDrag.cancel();
    const keyDown = (event: KeyboardEvent) => { if (event.key === "Escape") cancel(); };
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
  }, [positionDrag, movePosition, terrainJson, style?.elevationGridJson]);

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

  if (!style) return null;

  return (
    <group>
      {[...geometries.entries()].map(([key, geometry]) => (
        <TerrainTileVisual key={key} tileKey={key} geometry={geometry} material={material} renderer={rendererRef.current} overlaysJson={overlaysJson} regionSource={regionSource} selectedIds={selected} onFeatureHover={onFeatureHover} stroke={stroke} radius={brushRadius} onBrushHover={hoverBrush} onElevationStroke={onElevationStroke} previewStroke={previewStroke} positionDrag={positionDrag} onPositionMoved={style.elevationGridJson && movePosition ? onPositionMoved : undefined} measurePress={measurePress} measure={style.elevationGridJson ? measure : undefined} />
      ))}
      {measure && grid ? [...geometries.entries()].map(([key, geometry]) => <TerrainMeasureScene key={key} store={measure} grid={grid} geometry={geometry} exaggeration={style.exaggeration} />) : null}
      <TerrainContourDeclutter revision={geometries} pick={(origin, direction) => rendererRef.current?.pickElevationGrid(origin, direction)?.position} />
      {brushRadius !== undefined && brushAt && gridDimensions ? [...geometries.entries()].map(([key, geometry]) => (
        <TerrainBrushRing key={key} geometry={geometry} dimensions={gridDimensions} sample={brushAt} radius={brushRadius} />
      )) : null}
    </group>
  );
}

type TerrainStrokeDrawing = {
  readonly begin: (geometry: BufferGeometry, sample: TerrainBrushSample) => void;
  readonly show: (samples: readonly TerrainBrushSample[]) => void;
  readonly end: TerrainStrokeRelease;
};

const ignoreRaycast = (): void => {};

/** ⭕️ The brush footprint draped on the grid tile; it never takes pointer events from the surface below. */
function TerrainBrushRing({ geometry, dimensions, sample, radius }: { readonly geometry: BufferGeometry; readonly dimensions: readonly [number, number]; readonly sample: TerrainBrushSample; readonly radius: number }) {
  const ring = useMemo(() => {
    const positions = geometry.getAttribute("position").array;
    const lift = terrainBrushOutlineLift(positions);
    const segments = terrainBrushOutline(positions, geometry.getIndex()!.array, dimensions, sample, radius)
      .flatMap((line) => line.slice(1).flatMap((point, index) => [line[index]!, point]));
    const result = new BufferGeometry();
    result.setAttribute("position", new BufferAttribute(new Float32Array(segments.flatMap(([x, y, z]) => [x, y, z + lift])), 3));
    return result;
  }, [geometry, dimensions, sample, radius]);
  const material = useMemo(() => new LineBasicMaterial({ color: "#ff3399", toneMapped: false }), []);
  useEffect(() => () => ring.dispose(), [ring]);
  useEffect(() => () => material.dispose(), [material]);
  return <lineSegments geometry={ring} material={material} raycast={ignoreRaycast} />;
}

function TerrainTileVisual({ tileKey, geometry, material, renderer, overlaysJson, regionSource, selectedIds, onFeatureHover, stroke, radius, onBrushHover, onElevationStroke, previewStroke, positionDrag, onPositionMoved, measurePress, measure }: {
  readonly tileKey: string;
  readonly geometry: BufferGeometry;
  readonly material: MeshStandardMaterial | MeshBasicMaterial;
  readonly renderer: TerrainTileRenderer<BufferGeometry, TerrainTileMeshPayload> | null;
  readonly overlaysJson: string | undefined;
  readonly regionSource?: TerrainRegionSource;
  readonly selectedIds?: ReadonlySet<string>;
  readonly onFeatureHover?: (name: string | null) => void;
  readonly stroke: TerrainBrushStroke;
  readonly radius: number | undefined;
  readonly onBrushHover: (sample: TerrainBrushSample | undefined) => void;
  readonly onElevationStroke?: (samples: readonly TerrainBrushSample[]) => void;
  readonly previewStroke: TerrainStrokeDrawing;
  readonly positionDrag: TerrainPositionDrag;
  readonly onPositionMoved?: (move: TerrainPositionMove) => void;
  readonly measurePress: TerrainMeasurePress;
  readonly measure?: TerrainMeasureStore;
}) {
  const measured = (ray: { readonly origin: { toArray(): [number, number, number] }; readonly direction: { toArray(): [number, number, number] } }) => renderer?.pickElevationGrid(ray.origin.toArray(), ray.direction.toArray())?.coordinates;
  const overlays = useMemo(() => overlaysJson && renderer ? renderer.getTerrainOverlayTile<TerrainOverlayTile>(tileKey, overlaysJson) : null, [renderer, tileKey, geometry, overlaysJson]);
  useLayoutEffect(() => () => positionDrag.cancel(), [positionDrag, geometry]);
  const hovering = useRef(false);
  const hoverFeature = onFeatureHover && ((name: string | null) => {
    hovering.current = name !== null;
    onFeatureHover(name);
  });
  useEffect(() => () => { if (hovering.current) onFeatureHover?.(null); }, [onFeatureHover]);
  const positions = geometry.getAttribute("position");
  const width = positions.getX(positions.count - 1) - positions.getX(0);
  return (
    <group>
      <mesh
        geometry={geometry}
        material={material}
        receiveShadow
        onPointerOut={measure ? () => measure.hover(null) : radius === undefined ? undefined : () => onBrushHover(undefined)}
        onPointerDown={measure ? (event) => measurePress.begin(event.pointerId, event.clientX, event.clientY, event.button === 0 && event.isPrimary !== false, event.pointerType) : radius === undefined && !onPositionMoved ? undefined : (event) => {
          if (event.button !== 0 || event.isPrimary === false) return;
          if (radius === undefined) {
            event.stopPropagation();
            return;
          }
          const sample = renderer?.pickElevationGrid(event.ray.origin.toArray(), event.ray.direction.toArray())?.sample;
          if (!sample) return;
          const { pointerId, pointerType } = event;
          const target = event.target as unknown as Pick<Element, "hasPointerCapture" | "setPointerCapture" | "releasePointerCapture"> | null;
          const source = event.nativeEvent.target;
          if (!target || !(source instanceof HTMLElement)) return;
          const otherTouch = (touch: PointerEvent) => {
            if (touch.pointerType === "touch" && touch.pointerId !== pointerId) stroke.cancel(pointerId);
          };
          if (!stroke.begin(pointerId, radius, sample, (committed, samples) => {
            previewStroke.end(committed, samples);
            source.removeEventListener("pointerdown", otherTouch);
            if (target.hasPointerCapture(pointerId)) target.releasePointerCapture(pointerId);
            if (!terrainPointerHovers(pointerType, false)) onBrushHover(undefined);
          })) return;
          previewStroke.begin(geometry, sample);
          try {
            target.setPointerCapture(pointerId);
            if (event.pointerType === "touch") source.addEventListener("pointerdown", otherTouch);
            event.stopPropagation();
          } catch {
            stroke.cancel(pointerId);
          }
        }}
        onPointerMove={measure ? (event) => { if (event.buttons === 0) measure.hover(measured(event.ray) ?? null); } : radius === undefined ? undefined : (event) => {
          const sample = renderer?.pickElevationGrid(event.ray.origin.toArray(), event.ray.direction.toArray())?.sample;
          if (terrainPointerHovers(event.pointerType, stroke.owns(event.pointerId))) onBrushHover(sample);
          if (!stroke.owns(event.pointerId)) return;
          event.stopPropagation();
          stroke.move(event.pointerId, sample);
          previewStroke.show(stroke.samples);
        }}
        onPointerUp={measure ? (event) => {
          if (!measurePress.finish(event.pointerId, event.clientX, event.clientY)) return;
          const point = measured(event.ray);
          if (point) measure.pick(point);
        } : radius === undefined ? undefined : (event) => {
          if (!stroke.owns(event.pointerId)) return;
          event.stopPropagation();
          if (event.button !== 0) return;
          const samples = stroke.finish(event.pointerId, renderer?.pickElevationGrid(event.ray.origin.toArray(), event.ray.direction.toArray())?.sample);
          if (samples) onElevationStroke?.(samples);
        }}
      />
      {overlays && width > 0 ? <TerrainMapFeatures
        tile={overlays}
        tileWidth={width}
        geometry={geometry}
        regionSource={regionSource}
        selectedIds={selectedIds}
        onFeatureHover={hoverFeature}
        onPositionDown={onPositionMoved && ((id, event) => {
          if (event.button !== 0 || event.isPrimary === false) return;
          const { pointerId, pointerType, clientX, clientY } = event;
          const target = event.target as unknown as Pick<Element, "hasPointerCapture" | "setPointerCapture" | "releasePointerCapture">;
          const source = event.nativeEvent.target;
          if (!target || !(source instanceof HTMLElement)) return;
          const otherPointer = (other: PointerEvent) => {
            if ((other.button !== 0 && other.pointerType === "mouse") || (other.pointerId !== pointerId && terrainPointerInterrupts(pointerType, other.pointerType))) positionDrag.cancel(pointerId);
          };
          if (!positionDrag.begin(pointerId, id, clientX, clientY, () => {
            source.removeEventListener("pointerdown", otherPointer);
            if (target.hasPointerCapture(pointerId)) target.releasePointerCapture(pointerId);
          }, pointerType)) return;
          try {
            target.setPointerCapture(pointerId);
            source.addEventListener("pointerdown", otherPointer);
            event.stopPropagation();
          } catch {
            positionDrag.cancel(pointerId);
          }
        })}
        onPositionMove={onPositionMoved && ((event) => {
          if (positionDrag.owns(event.pointerId)) event.stopPropagation();
        })}
        onPositionUp={onPositionMoved && ((event) => {
          const { pointerId, clientX, clientY } = event;
          if (event.button !== 0 || !positionDrag.owns(pointerId)) return;
          event.stopPropagation();
          const bounds = (event.nativeEvent.target as Element).getBoundingClientRect();
          const hit = clientX >= bounds.left && clientX < bounds.right && clientY >= bounds.top && clientY < bounds.bottom
            ? renderer?.pickElevationGrid(event.ray.origin.toArray(), event.ray.direction.toArray())
            : null;
          const move = positionDrag.finish(pointerId, clientX, clientY, hit?.coordinates);
          if (move) onPositionMoved(move);
        })}
      /> : null}
    </group>
  );
}
//#endregion WorldTerrainLayer
//#endregion 🔖️WorldTerrainLayerHost
