/** 🧱️ One terrain tile: its mesh with the brush, measure and position gestures, its map features and the brush ring. */
import { BufferAttribute, BufferGeometry, LineBasicMaterial, type MeshBasicMaterial, type MeshStandardMaterial } from "@semio-tech/ui-react";
import { useEffect, useLayoutEffect, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import type { TerrainMeasurePress, TerrainMeasureStore } from "../📏️measure/🗂️store/🟦️.ts";
import { terrainPointerHovers, terrainPointerInterrupts } from "../👆️pointer/🟦️.ts";
import type { TerrainTileRenderer } from "../🧵️tile-stream/🟦️.ts";
import { TerrainMapFeatures, type TerrainOverlayTile, type TerrainRegionSource } from "../🗺️overlays/🟦️.tsx";
import type { TerrainPicksV1 } from "../🗺️overlays/🎯️picks/🟦️.ts";
import type { TerrainBrushSample, TerrainBrushStroke, TerrainStrokeRelease } from "../🖌️brush/👆️stroke.ts";
import { terrainBrushOutline, terrainBrushOutlineLift } from "../🖌️brush/⭕️outline.ts";
import type { TerrainPositionDrag, TerrainPositionMove } from "../🗺️overlays/📍️move-position.ts";
import type { TerrainTileRampPayload } from "../🎨️shading/🟦️.ts";

export type TerrainTileMeshPayload = TerrainTileRampPayload & {
  readonly positions: number[];
  readonly normals: number[];
  readonly indices: number[];
};

export type TerrainStrokeDrawing = {
  readonly begin: (geometry: BufferGeometry, sample: TerrainBrushSample) => void;
  readonly show: (samples: readonly TerrainBrushSample[]) => void;
  readonly end: TerrainStrokeRelease;
};

const ignoreRaycast = (): void => {};

/** ⭕️ The brush footprint draped on the grid tile; it never takes pointer events from the surface below. */
export function TerrainBrushRing({ geometry, dimensions, sample, radius }: { readonly geometry: BufferGeometry; readonly dimensions: readonly [number, number]; readonly sample: TerrainBrushSample; readonly radius: number }) {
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

export function TerrainTileVisual({ locale, tileKey, geometry, material, renderer, overlaysJson, regionSource, selectedIds, onFeatureHover, onFeatureSelect, picks, stroke, radius, onBrushHover, onElevationStroke, previewStroke, positionDrag, onPositionMoved, measurePress, measure }: {
  readonly locale: string;
  readonly tileKey: string;
  readonly geometry: BufferGeometry;
  readonly material: MeshStandardMaterial | MeshBasicMaterial;
  readonly renderer: TerrainTileRenderer<BufferGeometry, TerrainTileMeshPayload> | null;
  readonly overlaysJson: string | undefined;
  readonly regionSource?: TerrainRegionSource;
  readonly selectedIds?: ReadonlySet<string>;
  readonly onFeatureHover?: (name: string | null) => void;
  readonly onFeatureSelect?: (id: string, event: MouseEvent) => void;
  readonly picks?: TerrainPicksV1;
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
  useEffect(() => overlays && picks ? picks.show(tileKey, overlays) : undefined, [picks, tileKey, overlays]);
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
          const click = measurePress.finish(event.pointerId, event.clientX, event.clientY);
          if (click === "double") return measure.finish();
          const point = click && measured(event.ray);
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
        locale={locale}
        tile={overlays}
        tileWidth={width}
        geometry={geometry}
        regionSource={regionSource}
        selectedIds={selectedIds}
        onFeatureHover={hoverFeature}
        onFeatureSelect={onFeatureSelect}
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
