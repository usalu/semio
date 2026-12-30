/** 🖍️ Raster half of the icon drawing: three.js surfaces at exact size below the vector drawing's own lines, composited on a canvas. */
import * as THREE from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import type { IconDrawingSection } from "../🖋️drawing/📤️svg/🟦️.ts";

/** 🗺️ How one raster request splits into surfaces, vector sections and a background. */
export interface IconRasterPlan {
  readonly surfaces: boolean;
  readonly surfaceOpacity: number;
  readonly background: string | null;
  readonly ellipse: boolean;
  readonly sections: readonly IconDrawingSection[];
}

/** 🪟️ Caps interactive raster work while preserving the original drawing's aspect ratio. */
export function iconRasterPreviewSize(width: number, height: number): readonly [number, number] {
  const scale = Math.min(1, 2048 / Math.max(width, height));
  return [Math.max(1, Math.round(width * scale)), Math.max(1, Math.round(height * scale))];
}

/** 🧮️ Surfaces are lit by the GPU unless the drawing restyles fills, which only the vector drawing can show. */
export function iconRasterPlan(request: Pick<IconRenderRequest, "background" | "drawing" | "shape" | "section">): IconRasterPlan {
  const drawing = request.drawing ?? {};
  const opacity = drawing.fillOpacity ?? 1;
  const restyled = drawing.layerMappings?.some((mapping) => mapping.fillColor !== undefined || mapping.opacity !== undefined || mapping.visible === false) === true;
  const surfaces = drawing.fill !== false && opacity > 0 && (drawing.fillStyle ?? "shaded") === "shaded" && drawing.fillColor === undefined && !restyled;
  const background = request.background?.trim();
  const cut: readonly IconDrawingSection[] = request.section ? ["section-fills", "section-hatch", "section-lines"] : [];
  const lines: readonly IconDrawingSection[] = [...cut, "hidden-lines", "visible-lines", "outline-lines"];
  return {
    surfaces,
    surfaceOpacity: Math.min(Math.max(opacity, 0), 1),
    background: drawing.background !== false && background && !["transparent", "none"].includes(background.toLowerCase()) ? background : null,
    ellipse: request.shape === "ellipse",
    sections: surfaces ? lines : ["fills", ...lines],
  };
}

/**
 * 🥇️ Depth offset between two surfaces neighbouring in document order, in depth-buffer units and in depth slope per pixel
 * (rasterizers snap vertices to a fraction of a pixel, so coplanar depths differ with the slope), and the rank cap.
 */
const RANK_UNITS = 4;
const RANK_SLOPE = 1 / 16;
const RANKS = 1024;

/**
 * 📏️ The camera with near and far fitted to what it looks at, so that depth resolves thin layers. A parallel camera
 * also moves up to the model, which changes no pixel and keeps float depth noise below one rank step.
 */
export function fitIconDepth(scene: THREE.Object3D, camera: THREE.Camera, box = new THREE.Box3().setFromObject(scene, true)): THREE.Camera {
  const fitted = camera.clone() as THREE.OrthographicCamera | THREE.PerspectiveCamera;
  camera.updateMatrixWorld(true);
  if (box.isEmpty()) return fitted;
  const forward = camera.getWorldDirection(new THREE.Vector3());
  const eye = camera.getWorldPosition(new THREE.Vector3());
  const depths = [0, 1, 2, 3, 4, 5, 6, 7].map((corner) => new THREE.Vector3(corner & 1 ? box.max.x : box.min.x, corner & 2 ? box.max.y : box.min.y, corner & 4 ? box.max.z : box.min.z).sub(eye).dot(forward));
  const margin = (Math.max(...depths) - Math.min(...depths)) * 1e-3 + 1e-6;
  const advance = fitted instanceof THREE.OrthographicCamera ? Math.max(0, Math.min(...depths) - margin - fitted.near) : 0;
  const near = Math.max(fitted.near, Math.min(...depths) - margin - advance);
  const far = Math.max(...depths) + margin - advance;
  if (far <= near) return fitted;
  fitted.position.addScaledVector(forward, advance);
  fitted.near = near;
  fitted.far = far;
  fitted.updateProjectionMatrix();
  return fitted;
}

/** 💎️ The matte twin of a material; at equal depth the lower rank, first in document order, stays in front. */
function diffuseMaterial(source: THREE.Material, rank: number, planes: THREE.Plane[] | null): THREE.MeshLambertMaterial {
  const { color, map, vertexColors, emissive, emissiveIntensity, emissiveMap, opacity, transparent, alphaMap, alphaTest, depthTest, depthWrite, side, visible } = source as THREE.MeshStandardMaterial;
  const material = new THREE.MeshLambertMaterial({ map: map ?? null, vertexColors, emissiveMap: emissiveMap ?? null, opacity, transparent, alphaMap: alphaMap ?? null, alphaTest, depthTest, depthWrite, side, visible, flatShading: true, clippingPlanes: planes, clipShadows: true });
  material.polygonOffset = true;
  material.polygonOffsetFactor = RANK_SLOPE * Math.min(rank, RANKS - 1);
  material.polygonOffsetUnits = RANK_UNITS * Math.min(rank, RANKS - 1);
  if (color) material.color.copy(color);
  if (emissive) material.emissive.copy(emissive);
  material.emissiveIntensity = emissiveIntensity ?? 1;
  return material;
}

/** 🪓️ The clipping plane that keeps what a section keeps, faces in the plane included. */
function sectionPlanes(scene: THREE.Object3D, section: NonNullable<IconRenderRequest["section"]>): THREE.Plane[] {
  const size = new THREE.Box3().setFromObject(scene).getSize(new THREE.Vector3());
  const normal = new THREE.Vector3(...section.normal).normalize();
  return [new THREE.Plane(normal.clone().negate(), normal.dot(new THREE.Vector3(...section.origin)) + size.length() * 1e-5)];
}

/**
 * 💡️ The anti-aliased surfaces of a shot, one image pixel per requested pixel:
 * `(ambient + sun · max(n·l, 0)) · diffuse + emissive`, linear, without tone mapping.
 */
export function renderIconSurfaces(scene: THREE.Scene, camera: THREE.Camera, width: number, height: number, shadowEnabled: boolean, section?: IconRenderRequest["section"], bounds?: THREE.Box3): HTMLCanvasElement {
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true });
  const restores: (() => void)[] = [];
  let rank = 0;
  try {
    renderer.setPixelRatio(1);
    renderer.setSize(width, height);
    renderer.localClippingEnabled = section !== undefined;
    const planes = section ? sectionPlanes(scene, section) : null;
    renderer.shadowMap.enabled = shadowEnabled;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    scene.traverse((object) => {
      if (object instanceof THREE.Mesh) {
        const original: THREE.Material | THREE.Material[] = object.material;
        const replaced = Array.isArray(original) ? original.map((material) => diffuseMaterial(material, rank++, planes)) : diffuseMaterial(original, rank++, planes);
        object.material = replaced;
        restores.push(() => {
          object.material = original;
          for (const material of [replaced].flat()) material.dispose();
        });
      } else if (object instanceof THREE.Light) {
        const { intensity } = object;
        object.intensity = intensity * Math.PI;
        restores.push(() => void (object.intensity = intensity));
      } else if (object instanceof THREE.Line || object instanceof THREE.Points || object instanceof THREE.Sprite) {
        const { visible } = object;
        object.visible = false;
        restores.push(() => void (object.visible = visible));
      }
    });
    renderer.render(scene, fitIconDepth(scene, camera, bounds));
    const surfaces = document.createElement("canvas");
    surfaces.width = width;
    surfaces.height = height;
    iconRasterContext(surfaces).drawImage(renderer.domElement, 0, 0);
    return surfaces;
  } finally {
    for (const restore of restores) restore();
    renderer.dispose();
    renderer.forceContextLoss();
  }
}

function iconRasterContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const context = canvas.getContext("2d");
  if (!context) throw new Error("2d canvas unavailable");
  return context;
}

/** 🧅️ Composites the background, surfaces and vector drawing, then encodes a straight-alpha PNG at the requested density. */
export async function composeIconRaster(plan: IconRasterPlan, surfaces: CanvasImageSource | null, vectorMarkup: string, width: number, height: number, resolution = 96, signal?: AbortSignal): Promise<string> {
  signal?.throwIfAborted();
  const vector = new Image();
  vector.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(vectorMarkup)}`;
  await vector.decode();
  signal?.throwIfAborted();
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = iconRasterContext(canvas);
  if (plan.background) {
    context.fillStyle = plan.background;
    context.fillRect(0, 0, width, height);
  }
  if (surfaces) {
    context.globalAlpha = plan.surfaceOpacity;
    context.drawImage(surfaces, 0, 0);
    context.globalAlpha = 1;
  }
  context.drawImage(vector, 0, 0, width, height);
  if (plan.ellipse) {
    context.globalCompositeOperation = "destination-in";
    context.beginPath();
    context.ellipse(width / 2, height / 2, width / 2, height / 2, 0, 0, Math.PI * 2);
    context.fill();
  }
  const blob = await new Promise<Blob>((resolve, reject) => {
    canvas.toBlob((encoded) => {
      if (encoded) resolve(encoded);
      else reject(new Error("PNG encoding failed"));
    }, "image/png");
  });
  signal?.throwIfAborted();
  const bytes = await blob.arrayBuffer();
  signal?.throwIfAborted();
  const png = new Blob(declareIconPngDensity(new Uint8Array(bytes), resolution), { type: "image/png" });
  return new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    const abort = () => reader.abort();
    reader.onload = () => resolve(reader.result as string);
    reader.onerror = () => reject(reader.error);
    reader.onabort = () => reject(signal?.reason);
    reader.onloadend = () => signal?.removeEventListener("abort", abort);
    signal?.addEventListener("abort", abort, { once: true });
    reader.readAsDataURL(png);
  });
}

function crc32(bytes: Uint8Array): number {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
  }
  return (crc ^ 0xffffffff) >>> 0;
}

/** 📏️ Inserts one PNG density chunk after the header, reusing the original bytes for other chunks. */
export function declareIconPngDensity(source: Uint8Array<ArrayBuffer>, resolution: number): BlobPart[] {
  const view = new DataView(source.buffer, source.byteOffset, source.byteLength);
  const density = new Uint8Array(21);
  const chunk = new DataView(density.buffer);
  chunk.setUint32(0, 9);
  density.set([0x70, 0x48, 0x59, 0x73], 4);
  chunk.setUint32(8, Math.round(resolution / 0.0254));
  chunk.setUint32(12, Math.round(resolution / 0.0254));
  density[16] = 1;
  chunk.setUint32(17, crc32(density.subarray(4, 17)));
  const parts = [source.subarray(0, 8)];
  for (let at = 8; at < source.length; ) {
    const end = at + 12 + view.getUint32(at);
    const type = String.fromCharCode(...source.subarray(at + 4, at + 8));
    if (type !== "pHYs") parts.push(source.subarray(at, end));
    if (type === "IHDR") parts.push(density);
    at = end;
  }
  return parts;
}
