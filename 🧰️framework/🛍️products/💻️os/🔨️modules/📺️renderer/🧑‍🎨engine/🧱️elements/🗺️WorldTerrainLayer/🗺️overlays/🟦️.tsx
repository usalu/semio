import { BufferAttribute, CanvasTexture, DoubleSide, sceneHostPort, SRGBColorSpace, Vector3, type Group, type Object3D, type OrthographicCamera, type ThreeEvent } from "@semio-tech/ui-react";
import { useEffect, useMemo, useRef } from "../../⚛️react-port/🟦️.ts";
import { declutterTerrainContourLabels, terrainContourLabelOccluded, terrainContourLabelText } from "./🏷️contour-label.ts";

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
type TerrainOverlayDescriptor = { readonly overlays?: TerrainFeatureGroups<TerrainFeature>; readonly attribution?: Attribution };

export function parseTerrainOverlayDescriptor(json: string | undefined): TerrainOverlayDescriptor {
  try {
    const parsed = JSON.parse(json ?? "null") as TerrainOverlayDescriptor | null;
    const attribution = parsed?.attribution;
    const overlays = parsed?.overlays;
    return {
      overlays: overlays && Array.isArray(overlays.positions) && Array.isArray(overlays.routes) && Array.isArray(overlays.regions) ? overlays : undefined,
      attribution: attribution && typeof attribution.label === "string" && typeof attribution.url === "string" && /^https:\/\//i.test(attribution.url) ? attribution : undefined,
    };
  } catch {
    return {};
  }
}

export function TerrainMapFeatures({ tile, tileWidth, onFeatureHover, onPositionDown, onPositionMove, onPositionUp }: {
  readonly tile: TerrainOverlayTile;
  readonly tileWidth: number;
  readonly onFeatureHover?: (name: string | null) => void;
  readonly onPositionDown?: (id: string, event: ThreeEvent<PointerEvent>) => void;
  readonly onPositionMove?: (event: ThreeEvent<PointerEvent>) => void;
  readonly onPositionUp?: (event: ThreeEvent<PointerEvent>) => void;
}) {
  const lift = tileWidth * 0.003;
  const radius = tileWidth * 0.004;
  const show = (feature: TerrainFeature) => () => onFeatureHover?.(feature.name || null);
  const hide = () => onFeatureHover?.(null);
  const positions = useMemo(() => [...tile.positions].sort((a, b) => a.id < b.id ? -1 : Number(a.id > b.id)), [tile.positions]);
  return (
    <group>
      {positions.map((feature) => {
        const [x, y, z] = feature.point;
        return (
          <mesh key={feature.id} name={feature.name} position={[x, y, z + radius * 2]} scale={[radius, radius, radius * 2]} onPointerOver={show(feature)} onPointerOut={hide} onPointerDown={onPositionDown && ((event) => onPositionDown(feature.id, event))} onPointerMove={onPositionMove} onPointerUp={onPositionUp}>
            <octahedronGeometry args={[1]} />
            <meshBasicMaterial color="#f8d94e" toneMapped={false} />
          </mesh>
        );
      })}
      {tile.routes.map((feature) => <TerrainPathMesh key={feature.id} path={feature} color="#f7f4e8" halfWidth={tileWidth * 0.0011} lift={lift} onEnter={show(feature)} onLeave={hide} />)}
      {tile.routes.map((feature) => feature.label && <TerrainContourSprite key={feature.id} id={feature.id} segments={feature.segments} elevation={feature.label.elevation} point={feature.label.point} lift={lift} />)}
      {tile.regions.map((feature) => <TerrainPathMesh key={feature.id} path={feature} color="#4fd4e8" halfWidth={tileWidth * 0.0009} lift={lift} onEnter={show(feature)} onLeave={hide} />)}
    </group>
  );
}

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
    const view = [size.width, size.height, ...camera.matrixWorld.elements, ...camera.projectionMatrix.elements, ...sprites.map((sprite) => sprite.uuid + sprite.position.toArray().join() + sprite.scale.x)].join();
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
      return [{ sprite, id, length, rect: [(ndc.x + 1) * size.width / 2 - width / 2, (1 - ndc.y) * size.height / 2 - height / 2, width, height] as const }];
    });
    for (const index of declutterTerrainContourLabels(shown)) shown[index]!.sprite.visible = true;
  });
  return <group ref={group} />;
}

function TerrainContourSprite({ id, segments, elevation, point: [x, y, z], lift }: { readonly id: string; readonly segments: readonly Segment[]; readonly elevation: number; readonly point: Point; readonly lift: number }) {
  const data = useMemo((): ContourLabelData => ({ id, length: segments.reduce((total, [a, b]) => total + Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]), 0), anchor: [x, y, z] }), [id, segments, x, y, z]);
  const text = terrainContourLabelText(elevation, document.documentElement.lang);
  const label = useMemo(() => {
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d");
    const font = "600 44px system-ui, sans-serif";
    if (context) context.font = font;
    canvas.width = Math.ceil(context?.measureText(text).width ?? 0) + 24;
    canvas.height = 64;
    if (context) {
      context.fillStyle = "rgba(12, 18, 24, 0.82)";
      context.fillRect(0, 0, canvas.width, canvas.height);
      context.font = font;
      context.fillStyle = "#ffffff";
      context.textAlign = "center";
      context.textBaseline = "middle";
      context.fillText(text, canvas.width / 2, canvas.height / 2);
    }
    const texture = new CanvasTexture(canvas);
    texture.colorSpace = SRGBColorSpace;
    return { texture, aspect: canvas.width / canvas.height };
  }, [text]);
  useEffect(() => () => label.texture.dispose(), [label]);
  return (
    <sprite name={text} userData={{ contourLabel: data }} position={[x, y, z + lift * 2]} scale={[CONTOUR_LABEL_SCREEN_HEIGHT * label.aspect, CONTOUR_LABEL_SCREEN_HEIGHT, 1]}>
      <spriteMaterial map={label.texture} sizeAttenuation={false} depthTest={false} depthWrite={false} toneMapped={false} />
    </sprite>
  );
}

function TerrainPathMesh({ path, color, halfWidth, lift, onEnter, onLeave }: { readonly path: TerrainPath; readonly color: string; readonly halfWidth: number; readonly lift: number; readonly onEnter: () => void; readonly onLeave: () => void }) {
  const vertices = useMemo(() => {
    const positions: number[] = [];
    for (const [a, b] of path.segments) {
      const length = Math.hypot(b[0] - a[0], b[1] - a[1]);
      if (length === 0) continue;
      const dx = ((a[1] - b[1]) / length) * halfWidth;
      const dy = ((b[0] - a[0]) / length) * halfWidth;
      const leftA = [a[0] + dx, a[1] + dy, a[2] + lift];
      const rightA = [a[0] - dx, a[1] - dy, a[2] + lift];
      const leftB = [b[0] + dx, b[1] + dy, b[2] + lift];
      const rightB = [b[0] - dx, b[1] - dy, b[2] + lift];
      positions.push(...leftA, ...rightA, ...leftB, ...leftB, ...rightA, ...rightB);
    }
    return new BufferAttribute(new Float32Array(positions), 3);
  }, [path, halfWidth, lift]);
  return (
    <mesh name={path.name} onPointerOver={onEnter} onPointerOut={onLeave}>
      <bufferGeometry attributes-position={vertices} />
      <meshBasicMaterial color={color} side={DoubleSide} toneMapped={false} />
    </mesh>
  );
}
