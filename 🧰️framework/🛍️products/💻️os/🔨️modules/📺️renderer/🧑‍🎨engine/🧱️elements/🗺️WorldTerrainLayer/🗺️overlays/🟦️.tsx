import { BufferAttribute, DoubleSide, Line, sceneHostPort, Vector3, type BufferGeometry, type Group, type Object3D, type OrthographicCamera, type ThreeEvent } from "@semio-tech/ui-react";
import { useMemo, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { declutterTerrainContourLabels, terrainContourLabelOccluded, terrainContourLabelText } from "./🏷️contour-label.ts";
import { TerrainBadge } from "./🪧️badge/🟦️.tsx";
import { terrainRegionFill, type TerrainLocalRing } from "./🟫️region-fill.ts";
import { terrainLocalPoint, type TerrainMeasureGrid } from "../📏️measure/🟦️.ts";

type Point = [number, number, number];
type Segment = [Point, Point];
type TerrainFeature = { readonly id: string; readonly name: string };
type TerrainFeatureGroups<T extends TerrainFeature> = {
  readonly positions: readonly T[];
  readonly routes: readonly T[];
  readonly regions: readonly T[];
};

export type TerrainOverlayTile = {
  readonly positions: readonly (TerrainFeature & { readonly point: Point })[];
  readonly routes: readonly (TerrainPath & { readonly label?: { readonly elevation: number; readonly point: Point } })[];
  readonly regions: readonly TerrainPath[];
};
type TerrainPath = TerrainFeature & { readonly segments: readonly Segment[] };
type Attribution = { readonly url: string; readonly label: string };
type TerrainOverlayDescriptor = { readonly overlays?: TerrainFeatureGroups<TerrainFeature>; readonly attribution?: Attribution; readonly tileUrlTemplate?: unknown; readonly elevationGrid?: unknown };

const ELEVATION_TILE_CREDIT = {
  url: "https://github.com/tilezen/joerd/blob/master/docs/attribution.md",
  en: "Terrain Tiles (Mapzen/Tilezen): elevation data © its providers",
  de: "Terrain Tiles (Mapzen/Tilezen): Höhendaten © ihre Anbieter",
} as const;

/** 🧾️ The legally required credit of a scene that streams the `/dem` elevation tiles; an unknown locale reads every language. */
function elevationTileCredit(scene: TerrainOverlayDescriptor | null, locale: string): Attribution | undefined {
  if (!scene || scene.elevationGrid || typeof scene.tileUrlTemplate !== "string" || !/\/dem\/\{z\}\/\{x\}\/\{y\}\.png$/.test(scene.tileUrlTemplate)) return undefined;
  const primary = locale.toLowerCase().split(/[-_]/)[0];
  const label = primary === "en" || primary === "de" ? ELEVATION_TILE_CREDIT[primary] : `${ELEVATION_TILE_CREDIT.en} / ${ELEVATION_TILE_CREDIT.de}`;
  return { url: ELEVATION_TILE_CREDIT.url, label };
}

export function parseTerrainOverlayDescriptor(json: string | undefined, locale = ""): TerrainOverlayDescriptor {
  try {
    const parsed = JSON.parse(json ?? "null") as TerrainOverlayDescriptor | null;
    const attribution = parsed?.attribution;
    const overlays = parsed?.overlays;
    return {
      overlays: overlays && Array.isArray(overlays.positions) && Array.isArray(overlays.routes) && Array.isArray(overlays.regions) ? overlays : undefined,
      attribution: attribution && typeof attribution.label === "string" && typeof attribution.url === "string" && /^https:\/\//i.test(attribution.url) ? attribution : elevationTileCredit(parsed, locale),
    };
  } catch {
    return {};
  }
}

const MARKER_HEIGHT = 0.024;
const LABEL_HEIGHT = 0.03;
/** 👆️ How far a press may wander and still be a click, the tolerance of the objects of a 3D view. */
const CLICK_TRAVEL_PX = 4;
/** 🎨️ Cores on a dark casing read on any terrain colour in either theme; the accent marks what is hovered or selected. */
const COLORS = { casing: "#10141a", position: "#ffd21f", route: "#ff9d00", region: "#00c2e0", accent: "#ff2e93" } as const;

/** 🗺️ Where region rings come from: their geographic coordinates and the grid bounds that place them on the mesh. */
export type TerrainRegionSource = {
  readonly bounds: TerrainMeasureGrid["bounds"];
  readonly regions: readonly { readonly id: string; readonly rings?: readonly (readonly (readonly [number, number])[])[] }[];
};

export function TerrainMapFeatures({ tile, tileWidth, geometry, regionSource, selectedIds, onFeatureHover, onFeatureSelect, onPositionDown, onPositionMove, onPositionUp }: {
  readonly tile: TerrainOverlayTile;
  readonly tileWidth: number;
  readonly geometry: BufferGeometry;
  readonly regionSource?: TerrainRegionSource;
  readonly selectedIds?: ReadonlySet<string>;
  readonly onFeatureHover?: (name: string | null) => void;
  readonly onFeatureSelect?: (id: string, event: MouseEvent) => void;
  readonly onPositionDown?: (id: string, event: ThreeEvent<PointerEvent>) => void;
  readonly onPositionMove?: (event: ThreeEvent<PointerEvent>) => void;
  readonly onPositionUp?: (event: ThreeEvent<PointerEvent>) => void;
}) {
  const lift = tileWidth * 0.003;
  const [hovered, setHovered] = useState<string | null>(null);
  const show = (feature: TerrainFeature) => (event: ThreeEvent<PointerEvent | MouseEvent>) => {
    event.stopPropagation();
    setHovered(feature.id);
    onFeatureHover?.(feature.name || null);
  };
  const pick = (feature: TerrainFeature) => (event: ThreeEvent<MouseEvent>) => {
    show(feature)(event);
    if (event.delta <= CLICK_TRAVEL_PX) onFeatureSelect?.(feature.id, event.nativeEvent);
  };
  const hide = () => {
    setHovered(null);
    onFeatureHover?.(null);
  };
  const lit = (id: string) => hovered === id || (selectedIds?.has(id) ?? false);
  const positions = useMemo(() => [...tile.positions].sort((a, b) => a.id < b.id ? -1 : Number(a.id > b.id)), [tile.positions]);
  return (
    <group onPointerMissed={hide}>
      {tile.regions.map((feature) => <TerrainRegionArea key={feature.id} geometry={geometry} source={regionSource} id={feature.id} lift={lift / 2} lit={lit(feature.id)} />)}
      {tile.regions.map((feature) => <TerrainPathLine key={feature.id} path={feature} color={lit(feature.id) ? COLORS.accent : COLORS.region} width={lit(feature.id) ? 5 : 3} lift={lift} order={3} onEnter={show(feature)} onLeave={hide} onPick={pick(feature)} />)}
      {tile.routes.map((feature) => <TerrainPathLine key={feature.id} path={feature} color={lit(feature.id) ? COLORS.accent : COLORS.route} width={lit(feature.id) ? 6 : 4} lift={lift} order={5} onEnter={show(feature)} onLeave={hide} onPick={pick(feature)} />)}
      {tile.routes.map((feature) => feature.label && <TerrainContourSprite key={feature.id} id={feature.id} segments={feature.segments} elevation={feature.label.elevation} point={feature.label.point} lift={lift} />)}
      {positions.map((feature) => {
        const [x, y, z] = feature.point;
        const active = lit(feature.id);
        return (
          <group key={feature.id}>
            <TerrainBadge name={feature.name} look={{ kind: "disc", fill: active ? COLORS.accent : COLORS.position }} position={[x, y, z + lift]} screenHeight={active ? MARKER_HEIGHT * 1.4 : MARKER_HEIGHT} order={32} onPointerOver={show(feature)} onPointerOut={hide} onClick={pick(feature)} onPointerDown={onPositionDown && ((event) => onPositionDown(feature.id, event))} onPointerMove={onPositionMove} onPointerUp={onPositionUp} />
            {feature.name ? <TerrainBadge look={{ kind: "label", text: feature.name, accent: active ? COLORS.accent : undefined }} position={[x, y, z + lift]} screenHeight={LABEL_HEIGHT} center={[0.5, -0.35]} userData={{ contourLabel: { id: feature.id, length: active ? Number.MAX_VALUE : Number.MAX_SAFE_INTEGER, anchor: [x, y, z + lift] } }} order={33} /> : null}
          </group>
        );
      })}
    </group>
  );
}

/** 🟫️ The translucent area of one region on an embedded grid; streamed tiles draw the outline only. */
function TerrainRegionArea({ geometry, source, id, lift, lit }: { readonly geometry: BufferGeometry; readonly source: TerrainRegionSource | undefined; readonly id: string; readonly lift: number; readonly lit: boolean }) {
  const vertices = useMemo(() => {
    const rings = source?.regions.find((region) => region.id === id)?.rings;
    const index = geometry.getIndex();
    if (!source || !rings || !index) return undefined;
    const positions = geometry.getAttribute("position").array;
    const local: TerrainLocalRing[] = rings.map((ring) => ring.map((point) => terrainLocalPoint(source, positions, point)));
    return new BufferAttribute(new Float32Array(terrainRegionFill(positions, index.array, local, lift)), 3);
  }, [geometry, source, id, lift]);
  if (!vertices) return null;
  return (
    <mesh raycast={ignoreRaycast} renderOrder={1}>
      <bufferGeometry attributes-position={vertices} />
      <meshBasicMaterial color={lit ? COLORS.accent : COLORS.region} transparent opacity={lit ? 0.45 : 0.26} side={DoubleSide} depthWrite={false} polygonOffset polygonOffsetFactor={-2} polygonOffsetUnits={-2} toneMapped={false} />
    </mesh>
  );
}

const ignoreRaycast = (): void => {};

const CONTOUR_LABEL_SCREEN_HEIGHT = 0.032;

type ContourLabelData = { readonly id: string; readonly length: number; readonly anchor: Point };

/** 🧹️ Once per changed view, hides the contour labels of every mounted tile that the terrain occludes or a longer line's label overlaps. */
export function TerrainContourDeclutter({ revision, pick }: { readonly revision: unknown; readonly pick: (origin: Point, direction: Point) => readonly number[] | null | undefined }) {
  const group = useRef<Group>(null);
  const seen = useRef<{ readonly revision: unknown; readonly view: string }>({ revision: undefined, view: "" });
  sceneHostPort.fiber.useFrame(({ camera, size }) => {
    const sprites: Object3D[] = [];
    group.current?.parent?.traverse((node) => { if (node.userData.contourLabel) sprites.push(node); });
    if (sprites.length === 0) return;
    camera.updateMatrixWorld();
    const view = [size.width, size.height, ...camera.matrixWorld.elements, ...camera.projectionMatrix.elements, ...sprites.map((sprite) => sprite.uuid + sprite.position.toArray().join() + sprite.scale.x + (sprite.userData.contourLabel as ContourLabelData).length)].join();
    if (seen.current.revision === revision && seen.current.view === view) return;
    seen.current = { revision, view };
    const shown = sprites.flatMap((sprite) => {
      const { id, length, anchor } = sprite.userData.contourLabel as ContourLabelData;
      sprite.visible = false;
      const target = new Vector3(...anchor);
      const ndc = target.clone().project(camera);
      if (Math.abs(ndc.x) > 1 || Math.abs(ndc.y) > 1 || Math.abs(ndc.z) > 1) return [];
      const origin = (camera as OrthographicCamera).isOrthographicCamera ? new Vector3(ndc.x, ndc.y, -1).unproject(camera) : new Vector3().setFromMatrixPosition(camera.matrixWorld);
      const ray = origin.toArray();
      if (terrainContourLabelOccluded(ray, anchor, pick(ray, target.clone().sub(origin).normalize().toArray()))) return [];
      const width = sprite.scale.x * camera.projectionMatrix.elements[0]! * size.width / 2;
      const height = sprite.scale.y * camera.projectionMatrix.elements[5]! * size.height / 2;
      const { center } = sprite as Object3D & { readonly center: { readonly x: number; readonly y: number } };
      return [{ sprite, id, length, rect: [(ndc.x + 1) * size.width / 2 - width * center.x, (1 - ndc.y) * size.height / 2 - height * (1 - center.y), width, height] as const }];
    });
    for (const index of declutterTerrainContourLabels(shown)) shown[index]!.sprite.visible = true;
  });
  return <group ref={group} />;
}

function TerrainContourSprite({ id, segments, elevation, point: [x, y, z], lift }: { readonly id: string; readonly segments: readonly Segment[]; readonly elevation: number; readonly point: Point; readonly lift: number }) {
  const data = useMemo((): ContourLabelData => ({ id, length: segments.reduce((total, [a, b]) => total + Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]), 0), anchor: [x, y, z] }), [id, segments, x, y, z]);
  const text = terrainContourLabelText(elevation, document.documentElement.lang);
  return <TerrainBadge name={text} look={{ kind: "label", text }} userData={{ contourLabel: data }} position={[x, y, z + lift * 2]} screenHeight={CONTOUR_LABEL_SCREEN_HEIGHT} order={31} />;
}

/** 🛣️ A draped outline of constant pixel width on a dark casing, pulled towards the eye so it never flickers into the surface. */
function TerrainPathLine({ path, color, width, lift, order, onEnter, onLeave, onPick }: { readonly path: TerrainPath; readonly color: string; readonly width: number; readonly lift: number; readonly order: number; readonly onEnter: (event: ThreeEvent<PointerEvent | MouseEvent>) => void; readonly onLeave: () => void; readonly onPick: (event: ThreeEvent<MouseEvent>) => void }) {
  const points = useMemo(() => path.segments.flatMap(([a, b]) => [[a[0], a[1], a[2] + lift], [b[0], b[1], b[2] + lift]] as Point[]), [path, lift]);
  if (points.length === 0) return null;
  return (
    <group name={path.name}>
      <Line points={points} segments color={COLORS.casing} lineWidth={width + 3} renderOrder={order} polygonOffset polygonOffsetFactor={-4} polygonOffsetUnits={-4} onPointerOver={onEnter} onPointerOut={onLeave} onClick={onPick} />
      <Line points={points} segments color={color} lineWidth={width} renderOrder={order + 1} polygonOffset polygonOffsetFactor={-8} polygonOffsetUnits={-8} raycast={ignoreRaycast} />
    </group>
  );
}
