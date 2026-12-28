import type { IfcTriangleMesh } from "../🚪️io/geometry.ts";
import type { PreviewPickIndex } from "./pick-index.ts";
import { clipSectionTriangle, type SectionPlane } from "./section.ts";

export type Point = [number, number, number];
type Texel = [number, number];
type FacePaint = { fill: string; opacity: number };
type MeshColour = NonNullable<IfcTriangleMesh["rgba"]>;
export type ViewTexture = { image: HTMLCanvasElement; corners: Texel[] };
export type PreviewFace = { points: [Point, Point, Point]; paint: FacePaint; depth: number; target?: string; texture?: ViewTexture; cornerOffset: number; uv?: [Texel, Texel, Texel] };
export type Camera = { yaw: number; pitch: number; zoom: number; panX: number; panY: number };
export type MeshBounds = { min: Point; max: Point };

type Frame = {
  view: { meshes: IfcTriangleMesh[]; center: Point; radius: number; textures?: ReadonlyMap<IfcTriangleMesh, ViewTexture>; meshBounds?: ReadonlyMap<IfcTriangleMesh, MeshBounds> };
  camera: Camera;
  section?: SectionPlane;
  wireframe?: boolean;
  width: number;
  height: number;
  pixelRatio: number;
  selected: string;
  pickIndex?: PreviewPickIndex;
  identify: (mesh: IfcTriangleMesh) => string | undefined;
};

const defaultPaint: FacePaint = { fill: "#78b3c9", opacity: 1 };
const batch = 256;
const depthOrder = (left: PreviewFace, right: PreviewFace) => left.depth - right.depth;

function projectedBounds(bounds: MeshBounds, project: (point: Point) => Point) {
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  for (const x of [bounds.min[0], bounds.max[0]]) {
    for (const y of [bounds.min[1], bounds.max[1]]) {
      for (const z of [bounds.min[2], bounds.max[2]]) {
        const [screenX, screenY] = project([x, y, z]);
        left = Math.min(left, screenX); right = Math.max(right, screenX);
        top = Math.min(top, screenY); bottom = Math.max(bottom, screenY);
      }
    }
  }
  return { left, top, right, bottom };
}

/** 🪟 Test the orthographic screen extent of a mesh before projecting its vertices. */
export function projectedBoundsVisible(bounds: MeshBounds, project: (point: Point) => Point, width: number, height: number, margin: number): boolean {
  const { left, top, right, bottom } = projectedBounds(bounds, project);
  return !(right < -margin || bottom < -margin || left > width + margin || top > height + margin);
}

function paintColour(rgba: MeshColour, colors: Map<MeshColour, FacePaint>): FacePaint {
  const cached = colors.get(rgba);
  if (cached) return cached;
  if (rgba.length !== 4 || rgba.some(channel => !Number.isFinite(channel) || channel < 0 || channel > 1)) return defaultPaint;
  const [red, green, blue, opacity] = rgba;
  const paint = { fill: `rgb(${Math.round(red * 255)} ${Math.round(green * 255)} ${Math.round(blue * 255)})`, opacity };
  colors.set(rgba, paint);
  return paint;
}

/** 🖼️ Map the original texels exactly onto an orthographically projected triangle. */
function paintTexture(context: CanvasRenderingContext2D, points: [Point, Point, Point], texture: ViewTexture, offset: number, uv?: [Texel, Texel, Texel]): boolean {
  const [a, b, c] = points;
  const [u0, v0] = uv?.[0] ?? texture.corners[offset]!;
  const [u1, v1] = uv?.[1] ?? texture.corners[offset + 1]!;
  const [u2, v2] = uv?.[2] ?? texture.corners[offset + 2]!;
  const du1 = u1 - u0, dv1 = v1 - v0, du2 = u2 - u0, dv2 = v2 - v0;
  const determinant = du1 * dv2 - du2 * dv1;
  if (Math.abs(determinant) < 1e-10) return false;
  const dx1 = b[0] - a[0], dx2 = c[0] - a[0], dy1 = b[1] - a[1], dy2 = c[1] - a[1];
  const x = (dx1 * dv2 - dx2 * dv1) / determinant, y = (dy1 * dv2 - dy2 * dv1) / determinant;
  const s = (dx2 * du1 - dx1 * du2) / determinant, t = (dy2 * du1 - dy1 * du2) / determinant;
  context.save();
  context.clip();
  context.setTransform(x, y, s, t, a[0] - x * u0 - s * v0, a[1] - y * u0 - t * v0);
  context.imageSmoothingEnabled = false;
  context.drawImage(texture.image, 0, 0);
  context.restore();
  return true;
}

/** 🧰 Stably merge projected-face runs without an uninterruptible full-scene sort. */
function* sortFaces(faces: PreviewFace[]): Generator<number, PreviewFace[]> {
  let source = faces;
  let destination = new Array<PreviewFace>(faces.length);
  for (let start = 0; start < faces.length; start += batch) {
    const ordered = source.slice(start, start + batch).sort(depthOrder);
    for (let index = 0; index < ordered.length; index++) source[start + index] = ordered[index]!;
    yield 1 / 3;
  }
  const passes = Math.ceil(Math.log2(faces.length / batch));
  for (let pass = 0, stride = batch; stride < faces.length; pass++, stride *= 2) {
    for (let start = 0; start < faces.length; start += stride * 2) {
      const middle = Math.min(start + stride, faces.length);
      const end = Math.min(middle + stride, faces.length);
      let left = start, right = middle;
      for (let index = start; index < end; index++) {
        const takeLeft = right === end || (left < middle && depthOrder(source[left]!, source[right]!) <= 0);
        destination[index] = source[takeLeft ? left++ : right++]!;
        if (index % batch === batch - 1) yield (1 + (pass + (index + 1) / faces.length) / passes) / 3;
      }
    }
    [source, destination] = [destination, source];
  }
  return source;
}

/** 🧭 Invert the viewport's orthographic projection at a surface's interpolated depth. */
export function previewProjection(frame: Pick<Frame, "camera" | "width" | "height"> & { view: Pick<Frame["view"], "center" | "radius"> }) {
  const { camera, width, height, view: { center, radius } } = frame;
  const shortSide = Math.min(width, height);
  const scale = shortSide * 0.35 * camera.zoom;
  const originX = width / 2 + camera.panX * shortSide;
  const originY = height / 2 + camera.panY * shortSide;
  const cosYaw = Math.cos(camera.yaw), sinYaw = Math.sin(camera.yaw);
  const cosPitch = Math.cos(camera.pitch), sinPitch = Math.sin(camera.pitch);
  const project = ([worldX, worldY, worldZ]: Point): Point => {
    const x = (worldX - center[0]) / radius;
    const y = (worldY - center[1]) / radius;
    const z = (worldZ - center[2]) / radius;
    const horizontal = cosYaw * x - sinYaw * y;
    const depth = sinYaw * x + cosYaw * y;
    return [originX + horizontal * scale, originY - (cosPitch * z - sinPitch * depth) * scale, sinPitch * z + cosPitch * depth];
  };
  const unproject = (x: number, y: number, depth: number): Point => {
    const horizontal = (x - originX) / scale;
    const vertical = (originY - y) / scale;
    const rotated = cosPitch * depth - sinPitch * vertical;
    return [
      center[0] + (cosYaw * horizontal + sinYaw * rotated) * radius,
      center[1] + (cosYaw * rotated - sinYaw * horizontal) * radius,
      center[2] + (cosPitch * vertical + sinPitch * depth) * radius,
    ];
  };
  return { project, unproject };
}

/** 🔎 Bound wheel and fitted view zoom to the same usable range. */
export function clampPreviewZoom(zoom: number): number {
  return Math.max(0.1, Math.min(20, zoom));
}

/** 🎯 Center fitted world bounds while preserving the camera orientation and visible scene. */
export function focusPreviewBounds(
  view: Pick<Frame["view"], "center" | "radius">, camera: Camera, bounds: MeshBounds, width: number, height: number,
): Camera | undefined {
  const shortSide = Math.min(width, height);
  if (!(shortSide > 0) || !Number.isFinite(shortSide)) return;
  const base = { ...camera, zoom: 1, panX: 0, panY: 0 };
  const { project } = previewProjection({ view, camera: base, width, height });
  const { left, top, right, bottom } = projectedBounds(bounds, project);
  if (![left, top, right, bottom].every(Number.isFinite)) return;
  const zoom = clampPreviewZoom(Math.min(width * 0.8 / (right - left), height * 0.8 / (bottom - top)));
  const panX = (width / 2 - (left / 2 + right / 2)) * zoom / shortSide;
  const panY = (height / 2 - (top / 2 + bottom / 2)) * zoom / shortSide;
  return { ...camera, zoom, panX, panY };
}

/** 📐 Draw world-space measurement points and a screen-space keyboard reticle. */
export function drawMeasurement(context: CanvasRenderingContext2D, frame: Frame, project: (point: Point) => Point, points: readonly Point[]): void {
  const { width, height, pixelRatio } = frame;
  const x = width / 2, y = height / 2, arm = 6 * pixelRatio;
  context.save();
  context.lineWidth = 2 * pixelRatio;
  context.strokeStyle = "#13243a";
  const reticle = () => {
    context.beginPath();
    context.moveTo(x - arm, y);
    context.lineTo(x + arm, y);
    context.moveTo(x, y - arm);
    context.lineTo(x, y + arm);
    context.stroke();
  };
  reticle();
  context.lineWidth = pixelRatio;
  context.strokeStyle = "#f4f9ff";
  reticle();
  const projected = points.map(project);
  if (projected.length === 2) {
    const [first, second] = projected;
    context.beginPath();
    context.moveTo(first![0], first![1]);
    context.lineTo(second![0], second![1]);
    context.lineWidth = 2 * pixelRatio;
    context.strokeStyle = "#ffd784";
    context.stroke();
  }
  for (const point of projected) {
    context.beginPath();
    context.arc(point[0], point[1], 4 * pixelRatio, 0, Math.PI * 2);
    context.fillStyle = "#ffd784";
    context.strokeStyle = "#13243a";
    context.fill();
    context.stroke();
  }
  context.restore();
}

/** 🎨 Prepare all faces and paint in stable depth order, with bounded work between yields. */
export function* drawPreview(context: CanvasRenderingContext2D, frame: Frame, interruptible: boolean, project = previewProjection(frame).project): Generator<number, PreviewFace[]> {
  const { pixelRatio, identify, pickIndex, section, width, height, wireframe, view: { meshes, textures, meshBounds } } = frame;
  const units = meshes.reduce((count, mesh) => count + mesh.positions.length + mesh.indices.length / 3, 0);
  const colors = new Map<MeshColour, FacePaint>();
  let projected = 0;
  let faces: PreviewFace[] = [];
  const margin = Math.max(1, context.miterLimit) * pixelRatio;
  for (const mesh of meshes) {
    const bounds = meshBounds?.get(mesh);
    if (bounds && !projectedBoundsVisible(bounds, project, width, height, margin)) {
      const prior = projected;
      projected += mesh.positions.length + mesh.indices.length / 3;
      if (Math.floor(prior / batch) < Math.floor(projected / batch)) yield projected / units / 3;
      continue;
    }
    const vertices: Point[] = [];
    for (const point of mesh.positions) {
      vertices.push(project(point));
      if (++projected % batch === 0) yield projected / units / 3;
    }
    const target = identify(mesh);
    const texture = wireframe ? undefined : textures?.get(mesh);
    const paint = mesh.rgba ? paintColour(mesh.rgba, colors) : defaultPaint;
    const faceColours = mesh.faceRgba?.length === mesh.indices.length / 3 ? mesh.faceRgba : undefined;
    for (let index = 0; index < mesh.indices.length; index += 3) {
      const a = vertices[mesh.indices[index]!]!, b = vertices[mesh.indices[index + 1]!]!, c = vertices[mesh.indices[index + 2]!]!;
      const rgba = faceColours?.[index / 3];
      const facePaint = rgba ? paintColour(rgba, colors) : paint;
      if (!section) faces.push({ points: [a, b, c], paint: facePaint, target, depth: a[2] + b[2] + c[2], texture, cornerOffset: index });
      else {
        const source = [mesh.positions[mesh.indices[index]!]!, mesh.positions[mesh.indices[index + 1]!]!, mesh.positions[mesh.indices[index + 2]!]!] as [Point, Point, Point];
        for (const clipped of clipSectionTriangle(source, section)) {
          const points = clipped.map(vertex => project(vertex.position)) as [Point, Point, Point];
          const uv = texture ? clipped.map(vertex => [0, 1].map(axis => vertex.barycentric.reduce((sum, weight, corner) => sum + weight * texture.corners[index + corner]![axis]!, 0)) as Texel) as [Texel, Texel, Texel] : undefined;
          faces.push({ points, paint: facePaint, target, depth: points[0][2] + points[1][2] + points[2][2], texture, cornerOffset: index, uv });
        }
      }
      if (++projected % batch === 0) yield projected / units / 3;
    }
  }
  if (interruptible) faces = yield* sortFaces(faces);
  else faces.sort(depthOrder);
  return yield* paintPreviewFaces(context, faces, frame, pickIndex);
}

/** 🎨 Repaint an unchanged projection and depth order for selection and view overlays. */
export function* paintPreviewFaces(
  context: CanvasRenderingContext2D,
  faces: PreviewFace[],
  { pixelRatio, selected, wireframe }: Pick<Frame, "pixelRatio" | "selected" | "wireframe">,
  pickIndex?: PreviewPickIndex,
): Generator<number, PreviewFace[]> {
  const stroke = wireframe ? "#8eaebd" : "#213b4d";
  context.strokeStyle = stroke;
  context.lineWidth = pixelRatio;
  let active: FacePaint | undefined;
  let outlined = false;
  let painted = 0;
  for (const { points, paint, target, texture, cornerOffset, uv } of faces) {
    const [a, b, c] = points;
    if (active !== paint) {
      context.fillStyle = paint.fill;
      context.globalAlpha = paint.opacity;
      active = paint;
    }
    const highlight = target === selected;
    if (highlight !== outlined) {
      context.strokeStyle = highlight ? "#ffd784" : stroke;
      context.lineWidth = pixelRatio * (highlight ? 2 : 1);
      outlined = highlight;
    }
    context.beginPath();
    context.moveTo(a[0], a[1]);
    context.lineTo(b[0], b[1]);
    context.lineTo(c[0], c[1]);
    context.closePath();
    if (!wireframe && (!texture || !paintTexture(context, points, texture, cornerOffset, uv))) context.fill();
    context.stroke();
    if (paint.opacity > 0) pickIndex?.add(painted, points);
    if (++painted % batch === 0) yield (2 + painted / faces.length) / 3;
  }
  context.globalAlpha = 1;
  return faces;
}
