/** 📐️ The live annotation items of a display model: dimension, angle, polyline, parts preview and snap marker. Numbers come formatted by quantity and language. */
import { reactHostPort, type ReactNode } from "@semio-tech/ui-react";
import type { Vec3 } from "@semio-tech/cad-engine-ts/registry";
import { type BoxPart, type DisplayItem, boxPartCorners, roundPartAxis, dimensionOffset, formatMarker, formatQuantity, formatToned, triangulateOutline } from "../../../🎬️actions/🖼️display-model/🟦️.ts";
import type { DisplayQuantity, DisplayTone } from "@semio-tech/s-spatial-kernel-ts/geometry/interaction-spec";
import { useCadLabelAxes } from "../../🗣️labels/🟦️.ts";
import { Line, Text, THREE } from "../../🔌️ports/🟦️.ts";
import { spatialSceneColors } from "../../🎨️style/🟦️.ts";
import { raycastNone } from "../../🧲️geometry-targets/📐️preview-layout/🟦️.ts";

const FONT_SIZE = 0.22;

const add = (a: Vec3, b: Vec3): Vec3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const scale = (a: Vec3, s: number): Vec3 => [a[0] * s, a[1] * s, a[2] * s];
const sub = (a: Vec3, b: Vec3): Vec3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const points = (rows: readonly Vec3[]): [number, number, number][] => rows.map((p) => [p[0], p[1], p[2]]);
const dashes = (tone: DisplayTone | undefined) => (tone === "warning" || tone === "error" ? { dashed: true, dashSize: tone === "error" ? 0.08 : 0.2, gapSize: 0.08 } : { dashed: false });

function SceneText({ position, children }: { readonly position: Vec3; readonly children: string }): ReactNode {
  return (
    <reactHostPort.Suspense fallback={null}>
      <Text position={[position[0], position[1], position[2]]} fontSize={FONT_SIZE} color={spatialSceneColors().foreground} anchorX="center" anchorY="bottom" raycast={raycastNone}>
        {children}
      </Text>
    </reactHostPort.Suspense>
  );
}

export function DimensionItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const { terminology, locale } = useCadLabelAxes();
  const p = item.params as { readonly from: Vec3; readonly to: Vec3; readonly offset: number | Vec3; readonly value: number; readonly quantity: DisplayQuantity; readonly precision?: number; readonly tone?: DisplayTone } | undefined;
  if (!p) return null;
  const offset = dimensionOffset(p.offset, p.from, p.to);
  const a = add(p.from, offset);
  const b = add(p.to, offset);
  const color = spatialSceneColors().dimension;
  return (
    <group>
      <Line raycast={raycastNone} points={points([p.from, a, b, p.to])} color={color} lineWidth={1.5} />
      <SceneText position={scale(add(a, b), 0.5)}>{formatToned(formatQuantity(p.value, p.quantity, locale, p.precision), p.tone, terminology, locale)}</SceneText>
    </group>
  );
}

/** 🌙️ Points of the arc from the ray `center`-`from` to the ray `center`-`to`. */
export function angleArcPoints(center: Vec3, from: Vec3, to: Vec3, value: number, sweep?: number, segments = 24): readonly Vec3[] {
  const u = new THREE.Vector3(...sub(from, center));
  const v = new THREE.Vector3(...sub(to, center));
  const radius = 0.4 * Math.min(u.length(), v.length());
  const axis = sweep === undefined ? u.clone().cross(v) : new THREE.Vector3(0, 0, 1);
  if (axis.lengthSq() === 0) axis.set(0, 0, 1);
  axis.normalize();
  u.setLength(radius);
  return Array.from({ length: segments + 1 }, (_, i) => {
    const at = u.clone().applyAxisAngle(axis, ((sweep ?? value) * i) / segments);
    return add(center, [at.x, at.y, at.z]);
  });
}

export function AngleItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const { terminology, locale } = useCadLabelAxes();
  const p = item.params as { readonly center: Vec3; readonly from: Vec3; readonly to: Vec3; readonly value: number; readonly sweep?: number; readonly tone?: DisplayTone } | undefined;
  if (!p) return null;
  const arc = angleArcPoints(p.center, p.from, p.to, p.value, p.sweep);
  return (
    <group>
      <Line raycast={raycastNone} points={points(arc)} color={spatialSceneColors().dimension} lineWidth={1.5} />
      <SceneText position={arc[Math.floor(arc.length / 2)]!}>{formatToned(formatQuantity(Math.abs(p.value), "angle", locale), p.tone, terminology, locale)}</SceneText>
    </group>
  );
}

function FilledArea({ outline }: { readonly outline: readonly Vec3[] }): ReactNode {
  const geometry = reactHostPort.useMemo(() => {
    const out = new THREE.BufferGeometry();
    out.setAttribute("position", new THREE.Float32BufferAttribute(outline.flatMap((p) => [p[0], p[1], p[2]]), 3));
    out.setIndex(triangulateOutline(outline));
    return out;
  }, [outline]);
  reactHostPort.useEffect(() => () => geometry.dispose(), [geometry]);
  return (
    <mesh geometry={geometry} raycast={raycastNone}>
      <meshBasicMaterial color={spatialSceneColors().construction} transparent opacity={0.2} depthWrite={false} side={THREE.DoubleSide} />
    </mesh>
  );
}

export function PolylineItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const p = item.params as { readonly points: readonly Vec3[]; readonly closed: boolean; readonly filled: boolean; readonly tone?: DisplayTone } | undefined;
  if (!p) return null;
  const outline = p.closed ? [...p.points, p.points[0]!] : p.points;
  return (
    <group>
      <Line raycast={raycastNone} points={points(outline)} color={spatialSceneColors().accent} lineWidth={2} {...dashes(p.tone)} />
      {p.filled && p.points.length >= 3 ? <FilledArea outline={p.points} /> : null}
    </group>
  );
}

const PART_FACES: readonly (readonly [number, number, number, number])[] = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];

const PART_ROUND_SEGMENTS = 64;
const PART_EDGE_DEGREES = 30;

function triangleGeometry(corners: readonly Vec3[]) {
  const solid = new THREE.BufferGeometry();
  solid.setAttribute("position", new THREE.Float32BufferAttribute(corners.flatMap((corner) => [...corner]), 3));
  solid.computeVertexNormals();
  return solid;
}

function prismTriangles(part: BoxPart): readonly Vec3[] {
  const corners = boxPartCorners(part);
  return PART_FACES.flatMap(([a, b, c, d]) => [a, b, c, a, c, d].map((i) => corners[i]!));
}

function cylinderTriangles(part: BoxPart): readonly Vec3[] {
  const { base, radius, height } = roundPartAxis(part);
  const rim = (i: number, w: number): Vec3 => {
    const angle = ((i % PART_ROUND_SEGMENTS) / PART_ROUND_SEGMENTS) * Math.PI * 2;
    return [base[0] + radius * Math.cos(angle), base[1] + radius * Math.sin(angle), base[2] + w];
  };
  const [bottom, top]: readonly Vec3[] = [base, [base[0], base[1], base[2] + height]];
  return Array.from({ length: PART_ROUND_SEGMENTS }, (_, i): Vec3[] => [bottom!, rim(i + 1, 0), rim(i, 0), top!, rim(i, height), rim(i + 1, height), rim(i, 0), rim(i + 1, 0), rim(i + 1, height), rim(i, 0), rim(i + 1, height), rim(i, height)]).flat();
}

/** 🧊️ The preview surface of one part, faces outward: the eight cornered prism, or the cylinder of a round one. */
export function partGeometry(part: BoxPart) {
  return triangleGeometry(part.shape === "cylinder" ? cylinderTriangles(part) : prismTriangles(part));
}

function PartSolid({ part, tone }: { readonly part: BoxPart; readonly tone: DisplayTone | undefined }): ReactNode {
  const { solid, edges } = reactHostPort.useMemo(() => {
    const solid = partGeometry(part);
    return { solid, edges: new THREE.EdgesGeometry(solid, PART_EDGE_DEGREES) };
  }, [part]);
  reactHostPort.useEffect(
    () => () => {
      solid.dispose();
      edges.dispose();
    },
    [solid, edges],
  );
  const palette = spatialSceneColors();
  return (
    <group>
      <mesh geometry={solid} raycast={raycastNone}>
        <meshStandardMaterial color={palette.committed} transparent opacity={tone === "error" ? 0.2 : 0.45} depthWrite={false} />
      </mesh>
      <lineSegments geometry={edges} raycast={raycastNone}>
        <lineBasicMaterial color={palette.committedWire} />
      </lineSegments>
    </group>
  );
}

export function PartsItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const p = item.params as { readonly parts: readonly BoxPart[]; readonly tone?: DisplayTone } | undefined;
  return p ? (
    <group>
      {p.parts.map((part, i) => (
        <PartSolid key={i} part={part} tone={p.tone} />
      ))}
    </group>
  ) : null;
}

const SNAP_OUTLINES: Readonly<Record<string, readonly (readonly [number, number])[]>> = {
  endpoint: [[-1, -1], [1, -1], [1, 1], [-1, 1], [-1, -1]],
  midpoint: [[-1, -1], [1, -1], [0, 1], [-1, -1]],
  center: [[1, 0], [0.7, 0.7], [0, 1], [-0.7, 0.7], [-1, 0], [-0.7, -0.7], [0, -1], [0.7, -0.7], [1, 0]],
  edge: [[-1, 1], [1, 1], [-1, -1], [1, -1], [-1, 1]],
  grid: [[-1, 0], [1, 0], [0, 0], [0, 1], [0, -1]],
};

/** 🧲️ The snap marker: each snap kind has its own outline, so the kind reads without colour. */
export function SnapItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const p = item.params as { readonly position: Vec3; readonly snapKind: string } | undefined;
  const outline = p ? SNAP_OUTLINES[p.snapKind] : undefined;
  if (!p || !outline) return null;
  const half = 0.09;
  return <Line raycast={raycastNone} points={outline.map(([x, y]) => [p.position[0] + x * half, p.position[1] + y * half, p.position[2]])} color={spatialSceneColors().construction} lineWidth={2.5} />;
}

/** 🎨️ The new edges a fillet or chamfer creates, dashed by tone. */
export function BlendOutlineItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const p = item.params as { readonly lines: readonly (readonly Vec3[])[]; readonly tone?: DisplayTone } | undefined;
  return p ? (
    <group>
      {p.lines.map((line, i) => (
        <Line key={i} raycast={raycastNone} points={points(line)} color={spatialSceneColors().accent} lineWidth={2} {...dashes(p.tone)} />
      ))}
    </group>
  ) : null;
}

/** 🔖️ Numbered tags for the order of sections, picks or copies. */
export function MarkersItem({ item }: { readonly item: DisplayItem }): ReactNode {
  const { locale } = useCadLabelAxes();
  const p = item.params as { readonly items: readonly { readonly position: Vec3; readonly value: number }[] } | undefined;
  return p ? <group>{p.items.map((row, i) => <SceneText key={i} position={row.position}>{formatMarker(row.value, locale)}</SceneText>)}</group> : null;
}

export function AnnotationLabel({ text, tone, position }: { readonly text: string; readonly tone: DisplayTone | undefined; readonly position: Vec3 }): ReactNode {
  const { terminology, locale } = useCadLabelAxes();
  return <SceneText position={position}>{formatToned(text, tone, terminology, locale)}</SceneText>;
}
