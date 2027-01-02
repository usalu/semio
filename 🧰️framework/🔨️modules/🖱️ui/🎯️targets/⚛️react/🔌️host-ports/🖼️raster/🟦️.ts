/** 🖍️ Raster half of the icon drawing: three.js surfaces at exact size below the vector drawing's own lines, composited on a canvas. */
import * as THREE from "three";
import type { IconRenderRequest } from "@semio-tech/ui-styling";
import { iconMaskFade } from "../🎨️material/mask-fade.ts";
import { ICON_SOURCE_LAYER } from "../🖋️drawing/🗂️layers/🟦️.ts";
import type { IconDrawingSection } from "../🖋️drawing/📤️svg/🟦️.ts";
import { Slices } from "../🖋️drawing/⏱️slices/🟦️.ts";
import { createRasterPngRows, rasterPngDensityChunk } from "./🧵️png-rows.ts";

/** 🗺️ How one raster request splits into surfaces, vector sections and a background. */
export interface IconRasterPlan {
  readonly surfaces: boolean;
  readonly surfaceOpacity: number;
  readonly layerOpacity: ReadonlyMap<string, number>;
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
  const mappings = new Map(drawing.layerMappings?.map((mapping) => [mapping.source, mapping]));
  const restyled = [...mappings.values()].some((mapping) => mapping.visible !== false && (mapping.fillColor !== undefined || (mapping.opacity !== undefined && mapping.opacity !== 1)));
  const layerOpacity = new Map<string, number>();
  for (const [source, mapping] of mappings) {
    if (mapping.visible !== false && mapping.opacity !== undefined && mapping.opacity !== 1) {
      layerOpacity.set(source, Math.min(1, Math.max(0, mapping.opacity)));
    }
  }
  const surfaces = drawing.fill !== false && opacity > 0 && (drawing.fillStyle ?? "shaded") === "shaded" && drawing.fillColor === undefined && !restyled;
  const background = request.background?.trim();
  const cut: readonly IconDrawingSection[] = request.section ? ["section-fills", "section-hatch", "section-lines"] : [];
  const lines: readonly IconDrawingSection[] = [...cut, "hidden-lines", "visible-lines", "outline-lines"];
  return {
    surfaces,
    surfaceOpacity: Math.min(Math.max(opacity, 0), 1),
    layerOpacity,
    background: drawing.background !== false && background && !["transparent", "none"].includes(background.toLowerCase()) ? background : null,
    ellipse: request.shape === "ellipse",
    sections: surfaces || drawing.fill === false ? lines : ["fills", ...lines],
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

function fitIconDirectionalShadow(light: THREE.DirectionalLight, shadow: THREE.LightShadow, bounds: THREE.Box3): void {
  const camera = shadow.camera;
  if (!(camera instanceof THREE.OrthographicCamera)) return;
  const radius = bounds.getSize(new THREE.Vector3()).length() / 2;
  if (!Number.isFinite(radius) || radius <= 0) return;
  const direction = light.getWorldPosition(new THREE.Vector3()).sub(light.target.getWorldPosition(new THREE.Vector3()));
  if (direction.lengthSq() === 0) return;
  const center = bounds.getCenter(new THREE.Vector3());
  const margin = Math.max(radius * 0.01, 1e-6);
  const fitted = new THREE.DirectionalLight();
  fitted.position.copy(center).addScaledVector(direction.normalize(), radius + margin);
  fitted.target.position.copy(center);
  fitted.updateMatrixWorld(true);
  fitted.target.updateMatrixWorld(true);

  camera.position.copy(fitted.position);
  camera.lookAt(center);
  camera.updateMatrixWorld(true);
  const view = bounds.clone().applyMatrix4(camera.matrixWorldInverse);
  camera.left = view.min.x - margin;
  camera.right = view.max.x + margin;
  camera.bottom = view.min.y - margin;
  camera.top = view.max.y + margin;
  camera.near = Math.max(margin / 2, -view.max.z - margin);
  camera.far = -view.min.z + margin;
  camera.updateProjectionMatrix();
  shadow.updateMatrices = shadow.updateMatrices.bind(shadow, fitted);
}

/** 💎️ The matte twin of a material; at equal depth the lower rank, first in document order, stays in front. */
function diffuseMaterial(source: THREE.Material, rank: number, planes: THREE.Plane[] | null): THREE.MeshLambertMaterial {
  const { color, map, vertexColors, emissive, emissiveIntensity, emissiveMap, opacity, transparent, alphaMap, alphaTest, depthTest, depthWrite, side, visible } = source as THREE.MeshStandardMaterial;
  const material = new THREE.MeshLambertMaterial({ map: map ?? null, vertexColors, emissiveMap: emissiveMap ?? null, opacity, transparent, alphaMap: alphaMap ?? null, alphaTest, depthTest, depthWrite, side, visible, flatShading: true, clippingPlanes: planes, clipShadows: true });
  const maskFade = iconMaskFade.get(source);
  if (maskFade !== undefined) material.onBeforeCompile = shader => {
    shader.uniforms.iconMaskFade = { value: maskFade };
    shader.fragmentShader = "uniform float iconMaskFade;\n" + shader.fragmentShader.replace(
      "#include <alphatest_fragment>", "#include <alphatest_fragment>\ndiffuseColor.a = iconMaskFade;",
    );
  };
  material.polygonOffset = true;
  material.polygonOffsetFactor = RANK_SLOPE * Math.min(rank, RANKS - 1);
  material.polygonOffsetUnits = RANK_UNITS * Math.min(rank, RANKS - 1);
  if (color) material.color.copy(color);
  if (emissive) material.emissive.copy(emissive);
  material.emissiveIntensity = emissiveIntensity ?? 1;
  return material;
}

/** 🪓️ The clipping plane that keeps what a section keeps, faces in the plane included. */
function sectionPlanes(section: NonNullable<IconRenderRequest["section"]>): THREE.Plane[] {
  const normal = new THREE.Vector3(...section.normal).normalize().negate();
  return [new THREE.Plane().setFromNormalAndCoplanarPoint(normal, new THREE.Vector3(...section.origin))];
}

const RASTER_IDLE_MS = 1000;
const RASTER_MAX_USES = 16;
type RasterRenderer = { renderer: THREE.WebGLRenderer; uses: number; busy: boolean; timer?: ReturnType<typeof setTimeout> };
let rasterRenderer: RasterRenderer | undefined;

function retireRasterRenderer(owner: RasterRenderer): void {
  if (owner.timer !== undefined) clearTimeout(owner.timer);
  if (rasterRenderer === owner) rasterRenderer = undefined;
  owner.renderer.dispose();
  owner.renderer.forceContextLoss();
}

function acquireRasterRenderer(): RasterRenderer {
  if (rasterRenderer && !rasterRenderer.busy && rasterRenderer.renderer.getContext().isContextLost()) retireRasterRenderer(rasterRenderer);
  if (rasterRenderer && !rasterRenderer.busy) {
    if (rasterRenderer.timer !== undefined) clearTimeout(rasterRenderer.timer);
    rasterRenderer.busy = true;
    return rasterRenderer;
  }
  const owner = { renderer: new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true }), uses: 0, busy: true };
  if (!rasterRenderer) rasterRenderer = owner;
  return owner;
}

function releaseRasterRenderer(owner: RasterRenderer, failed: boolean): void {
  owner.busy = false;
  if (failed || owner !== rasterRenderer || ++owner.uses >= RASTER_MAX_USES || owner.renderer.getContext().isContextLost()) {
    retireRasterRenderer(owner);
    return;
  }
  owner.timer = setTimeout(() => retireRasterRenderer(owner), RASTER_IDLE_MS);
}

const RASTER_TILE_EDGE = 4096;
export type PaintRasterTile = (surface: HTMLCanvasElement, x: number, y: number) => void;
export type RasterTileRows = Readonly<{ maximumHeight: number; complete(y: number, height: number): Promise<void> }>;
type RasterTilePainter = (paint: PaintRasterTile, rows: RasterTileRows) => Promise<void>;
type PaintedTile = Readonly<{ x: number; y: number; width: number; height: number }>;
const RASTER_STRIP_HEIGHT = 512;
const RASTER_SINGLE_CANVAS_PIXELS = 16 * 1024 * 1024;

/** 🖼️ Keeps large sheets below the full-canvas allocation budget. */
export function shouldStreamIconRaster(width: number, height: number): boolean {
  return width * height > RASTER_SINGLE_CANVAS_PIXELS;
}


function rasterTileExtent(requested: number, limit: number): number {
  const maximum = Math.min(RASTER_TILE_EDGE, limit);
  return requested <= maximum ? requested : Math.max(1, maximum - maximum % 2);
}

/**
 * 💡️ The anti-aliased surfaces of a shot, one image pixel per requested pixel:
 * `(ambient + sun · max(n·l, 0)) · diffuse + emissive`, linear, without tone mapping.
 * Paint synchronously while the renderer owns the borrowed surface.
 */
function* paintIconSurfaceTiles(scene: THREE.Scene, camera: THREE.Camera, width: number, height: number, shadowEnabled: boolean, paint: PaintRasterTile, section?: IconRenderRequest["section"], bounds?: THREE.Box3, excluded?: ReadonlySet<string>, maximumHeight = RASTER_TILE_EDGE): Generator<PaintedTile> {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0) {
    throw new RangeError("Raster dimensions must be positive integers");
  }
  const owner = acquireRasterRenderer();
  const renderer = owner.renderer;
  const gl = renderer.getContext();
  const rasterSizeError = () => new Error(`WebGL could not render the requested ${width}×${height} raster`);
  const requireExactSize = (tileWidth: number, tileHeight: number) => {
    if (gl.isContextLost() || renderer.domElement.width !== tileWidth || renderer.domElement.height !== tileHeight
      || gl.drawingBufferWidth !== tileWidth || gl.drawingBufferHeight !== tileHeight) {
      throw rasterSizeError();
    }
  };
  const materials: THREE.Material[] = [];
  let failed = true;
  const restores: (() => void)[] = [];
  let rank = 0;
  try {
    if (renderer.getPixelRatio() !== 1) renderer.setPixelRatio(1);
    const viewport = gl.getParameter(gl.MAX_VIEWPORT_DIMS) as Int32Array | null;
    const renderbuffer = gl.getParameter(gl.MAX_RENDERBUFFER_SIZE) as number;
    const limitX = Math.min(viewport?.[0] ?? 0, renderbuffer), limitY = Math.min(viewport?.[1] ?? 0, renderbuffer);
    if (gl.isContextLost() || !Number.isSafeInteger(limitX) || !Number.isSafeInteger(limitY) || limitX < 1 || limitY < 1) throw rasterSizeError();
    const stepX = rasterTileExtent(width, limitX), stepY = rasterTileExtent(height, Math.min(limitY, maximumHeight));
    const tiled = stepX !== width || stepY !== height;
    renderer.localClippingEnabled = section !== undefined;
    const planes = section ? sectionPlanes(section) : null;
    renderer.shadowMap.enabled = shadowEnabled;
    renderer.shadowMap.type = THREE.PCFShadowMap;
    renderer.shadowMap.autoUpdate = !tiled;
    renderer.shadowMap.needsUpdate = shadowEnabled;
    const fitBounds = bounds ?? new THREE.Box3().setFromObject(scene, true);
    scene.traverse((object) => {
      if (object instanceof THREE.Mesh) {
        const original: THREE.Material | THREE.Material[] = object.material;
        const hidden = excluded?.has(object.userData[ICON_SOURCE_LAYER] ?? "");
        const replace = (material: THREE.Material) => {
          const twin = diffuseMaterial(material, rank, planes);
          if (hidden) twin.visible = false;
          else rank++;
          materials.push(twin);
          return twin;
        };
        const replaced = Array.isArray(original) ? original.map(replace) : replace(original);
        object.material = replaced;
        restores.push(() => {
          object.material = original;
        });
      } else if (object instanceof THREE.Light) {
        const { intensity } = object;
        const light = object as THREE.Light & { shadow?: THREE.LightShadow };
        const originalShadow = light.shadow;
        const renderShadow = shadowEnabled && light.castShadow ? originalShadow?.clone() : undefined;
        if (renderShadow) {
          renderShadow.needsUpdate = true;
          if (light instanceof THREE.DirectionalLight) fitIconDirectionalShadow(light, renderShadow, fitBounds);
          light.shadow = renderShadow;
        }
        light.intensity = intensity * Math.PI;
        restores.push(() => {
          light.intensity = intensity;
          if (renderShadow) {
            light.shadow = originalShadow;
            renderShadow.dispose();
          }
        });
      } else if (object instanceof THREE.Line || object instanceof THREE.Points || object instanceof THREE.Sprite) {
        const { visible } = object;
        object.visible = false;
        restores.push(() => void (object.visible = visible));
      }
    });
    const fitted = fitIconDepth(scene, camera, fitBounds);
    const fullProjection = fitted.projectionMatrix.clone(), crop = new THREE.Matrix4();
    for (let y = 0; y < height; y += stepY) for (let x = 0; x < width; x += stepX) {
      const tileWidth = Math.min(stepX, width - x), tileHeight = Math.min(stepY, height - y);
      if (renderer.domElement.width !== tileWidth || renderer.domElement.height !== tileHeight) renderer.setSize(tileWidth, tileHeight, false);
      requireExactSize(tileWidth, tileHeight);
      if (tiled) {
        crop.set(width / tileWidth, 0, 0, (width - 2 * x - tileWidth) / tileWidth,
          0, height / tileHeight, 0, (2 * y + tileHeight - height) / tileHeight,
          0, 0, 1, 0, 0, 0, 0, 1);
        fitted.projectionMatrix.multiplyMatrices(crop, fullProjection);
        fitted.projectionMatrixInverse.copy(fitted.projectionMatrix).invert();
      }
      renderer.render(scene, fitted);
      requireExactSize(tileWidth, tileHeight);
      paint(renderer.domElement, x, y);
      yield { x, y, width: tileWidth, height: tileHeight };
    }
    failed = false;
  } finally {
    for (const restore of restores) restore();
    for (const material of materials) material.dispose();
    releaseRasterRenderer(owner, failed);
  }
}

/** 🖼️ Paints borrowed GPU tiles into their full-sheet coordinates. */
export function paintIconSurfaces(scene: THREE.Scene, camera: THREE.Camera, width: number, height: number, shadowEnabled: boolean, paint: PaintRasterTile, section?: IconRenderRequest["section"], bounds?: THREE.Box3, excluded?: ReadonlySet<string>): void {
  const tiles = paintIconSurfaceTiles(scene, camera, width, height, shadowEnabled, paint, section, bounds, excluded);
  while (!tiles.next().done) { }
}

/** ⏳️ Paints a raster shot with cancellation between GPU tiles. */
export async function paintIconSurfacesInSlices(scene: THREE.Scene, camera: THREE.Camera, width: number, height: number, shadowEnabled: boolean, paint: PaintRasterTile, section?: IconRenderRequest["section"], bounds?: THREE.Box3, excluded?: ReadonlySet<string>, signal?: AbortSignal, rows?: RasterTileRows): Promise<void> {
  const slices = new Slices(signal);
  for (const tile of paintIconSurfaceTiles(scene, camera, width, height, shadowEnabled, paint, section, bounds, excluded, rows?.maximumHeight)) {
    const endOfRow = tile.x + tile.width === width;
    if (rows && endOfRow) {
      signal?.throwIfAborted();
      await rows.complete(tile.y, tile.height);
    }
    if (!endOfRow || tile.y + tile.height < height) await slices.pause();
  }
}

/** 📸️ Copies a rendered surface when the caller needs a standalone canvas. */
export function renderIconSurfaces(scene: THREE.Scene, camera: THREE.Camera, width: number, height: number, shadowEnabled: boolean, section?: IconRenderRequest["section"], bounds?: THREE.Box3, excluded?: ReadonlySet<string>): HTMLCanvasElement {
  const surfaces = document.createElement("canvas");
  surfaces.width = width;
  surfaces.height = height;
  paintIconSurfaces(scene, camera, width, height, shadowEnabled, (surface, x, y) => iconRasterContext(surfaces).drawImage(surface, x, y), section, bounds, excluded);
  return surfaces;
}

function iconRasterContext(canvas: HTMLCanvasElement): CanvasRenderingContext2D {
  const context = canvas.getContext("2d");
  if (!context) throw new Error("2d canvas unavailable");
  return context;
}

function awaitRasterWork<T>(start: () => Promise<T>, signal?: AbortSignal): Promise<T> {
  if (!signal) return start();
  return new Promise<T>((resolve, reject) => {
    const clear = () => signal.removeEventListener("abort", abort);
    const abort = () => { clear(); reject(signal.reason); };
    if (signal.aborted) { abort(); return; }
    signal.addEventListener("abort", abort, { once: true });
    Promise.resolve().then(() => {
      signal.throwIfAborted();
      return start();
    }).then(
      (value) => { clear(); resolve(value); },
      (error) => { clear(); reject(error); },
    );
  });
}

type RasterSurfaces = CanvasImageSource | ((destination: CanvasRenderingContext2D) => void | Promise<void>);

async function composeRasterBlob(plan: IconRasterPlan, surfaces: RasterSurfaces | null, vectorMarkup: string, width: number, height: number, signal?: AbortSignal): Promise<Blob> {
  let canvas: HTMLCanvasElement | undefined;
  try {
    let image: HTMLImageElement | undefined, url: string | undefined;
    try {
      const vector = await awaitRasterWork(async () => {
        const loading = new Image();
        image = loading;
        url = URL.createObjectURL(new Blob([vectorMarkup], { type: "image/svg+xml;charset=utf-8" }));
        loading.src = url;
        await loading.decode();
        return loading;
      }, signal);
      signal?.throwIfAborted();
      canvas = document.createElement("canvas");
      canvas.width = width;
      canvas.height = height;
      const context = iconRasterContext(canvas);
      if (plan.background) {
        context.fillStyle = plan.background;
        context.fillRect(0, 0, width, height);
      }
      if (surfaces) {
        context.globalAlpha = plan.surfaceOpacity;
        if (typeof surfaces === "function") await surfaces(context);
        else context.drawImage(surfaces, 0, 0, width, height);
        signal?.throwIfAborted();
        context.globalAlpha = 1;
      }
      context.drawImage(vector, 0, 0, width, height);
      if (plan.ellipse) {
        context.globalCompositeOperation = "destination-in";
        context.beginPath();
        context.ellipse(width / 2, height / 2, width / 2, height / 2, 0, 0, Math.PI * 2);
        context.fill();
      }
    } finally {
      image?.removeAttribute("src");
      if (url !== undefined) URL.revokeObjectURL(url);
    }
    const composed = canvas;
    return await awaitRasterWork(() => new Promise<Blob>((resolve, reject) => {
      composed.toBlob((encoded) => {
        if (encoded) resolve(encoded);
        else reject(new Error("PNG encoding failed"));
      }, "image/png");
    }), signal);
  } finally {
    if (canvas) {
      canvas.width = 0;
      canvas.height = 0;
    }
  }
}

/** 🧅️ Composites the background, surfaces and vector drawing, then encodes a straight-alpha PNG at the requested density. */
export async function composeIconRaster(plan: IconRasterPlan, surfaces: RasterSurfaces | null, vectorMarkup: string, width: number, height: number, resolution = 96, signal?: AbortSignal): Promise<string> {
  signal?.throwIfAborted();
  const blob = await composeRasterBlob(plan, surfaces, vectorMarkup, width, height, signal);
  signal?.throwIfAborted();
  const png = await declareIconPngDensity(blob, resolution, signal);
  signal?.throwIfAborted();
  return rasterDataUrl(png, signal);
}

function rasterDataUrl(png: Blob, signal?: AbortSignal): Promise<string> {
  signal?.throwIfAborted();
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

/** 📐️ Composites and encodes a large sheet one horizontal strip at a time. */
export async function composeIconRasterStrips(plan: IconRasterPlan, surfaces: RasterTilePainter | null, vectorMarkup: string, width: number, height: number, resolution = 96, signal?: AbortSignal, progress?: (completedRows: number) => void): Promise<string> {
  signal?.throwIfAborted();
  const namespace = "http://www.w3.org/2000/svg";
  const root = new DOMParser().parseFromString(vectorMarkup, "image/svg+xml").documentElement;
  if (root.namespaceURI !== namespace || root.localName !== "svg") throw new Error("Invalid raster vector markup");
  root.setAttribute("x", "0");
  root.setAttribute("y", "0");
  root.setAttribute("width", String(width));
  root.setAttribute("height", String(height));
  const vector = new Blob([new XMLSerializer().serializeToString(root)]);
  const canvas = document.createElement("canvas");
  const maximumHeight = Math.min(height, RASTER_STRIP_HEIGHT);
  const encoder = createRasterPngRows(width, height, resolution, signal);
  const slices = new Slices(signal);
  let context: CanvasRenderingContext2D | undefined, top = 0;
  const begin = (y: number, rows: number) => {
    if (canvas.width !== width) canvas.width = width;
    if (canvas.height !== rows) canvas.height = rows;
    const drawing = canvas.getContext("2d", { willReadFrequently: true });
    if (!drawing) throw new Error("2d canvas unavailable");
    drawing.globalCompositeOperation = "source-over";
    drawing.globalAlpha = 1;
    drawing.clearRect(0, 0, width, rows);
    if (plan.background) {
      drawing.fillStyle = plan.background;
      drawing.fillRect(0, 0, width, rows);
    }
    drawing.globalAlpha = plan.surfaceOpacity;
    top = y;
    return drawing;
  };
  const complete = async (y: number, rows: number) => {
    signal?.throwIfAborted();
    const drawing = context;
    if (!drawing || top !== y || canvas.height !== rows) throw new Error("Raster strip was not initialized");
    const viewport = `<svg xmlns="${namespace}" width="${width}" height="${rows}"><g transform="translate(0 ${-y})">`;
    const url = URL.createObjectURL(new Blob([viewport, vector, "</g></svg>"], { type: "image/svg+xml;charset=utf-8" }));
    const image = new Image();
    try {
      image.src = url;
      await awaitRasterWork(() => image.decode(), signal);
      signal?.throwIfAborted();
      drawing.globalAlpha = 1;
      drawing.drawImage(image, 0, 0);
      if (plan.ellipse) {
        drawing.globalCompositeOperation = "destination-in";
        drawing.beginPath();
        drawing.ellipse(width / 2, height / 2 - y, width / 2, height / 2, 0, 0, Math.PI * 2);
        drawing.fill();
      }
    } finally {
      image.removeAttribute("src");
      URL.revokeObjectURL(url);
    }
    const chunkRows = Math.max(1, Math.floor(1024 * 1024 / (width * 4)));
    for (let start = 0; start < rows; start += chunkRows) {
      signal?.throwIfAborted();
      const count = Math.min(chunkRows, rows - start);
      await encoder.write(drawing.getImageData(0, start, width, count).data, count);
      if (slices.spent()) await slices.pause();
    }
    context = undefined;
    progress?.(y + rows);
  };
  try {
    if (surfaces) {
      await surfaces((surface, x, y) => {
        if (x === 0) context = begin(y, surface.height);
        if (!context || top !== y || canvas.height !== surface.height) throw new Error("Raster tiles changed strip geometry");
        context.drawImage(surface, x, 0);
      }, { maximumHeight, complete });
    } else {
      for (let y = 0; y < height; y += maximumHeight) {
        const rows = Math.min(maximumHeight, height - y);
        context = begin(y, rows);
        await complete(y, rows);
      }
    }
    return await rasterDataUrl(await encoder.finish(), signal);
  } catch (error) {
    await encoder.cancel(error).catch(() => undefined);
    throw error;
  } finally {
    canvas.width = canvas.height = 0;
  }
}

/** 📏️ Inserts one PNG density chunk after the header, reusing the original bytes for other chunks. */
export async function declareIconPngDensity(source: Blob, resolution: number, signal?: AbortSignal): Promise<Blob> {
  const density = rasterPngDensityChunk(resolution);
  const parts: BlobPart[] = [];
  let start = 0;
  for (let at = 8; at < source.size;) {
    if (source.size - at < 12) throw new Error("Truncated PNG chunk");
    const header = new DataView(await awaitRasterWork(() => source.slice(at, at + 8).arrayBuffer(), signal));
    signal?.throwIfAborted();
    const end = at + 12 + header.getUint32(0);
    if (end > source.size) throw new Error("Truncated PNG chunk");
    const type = header.getUint32(4);
    if (type === 0x70485973) {
      parts.push(source.slice(start, at));
      start = end;
    } else if (type === 0x49484452) {
      parts.push(source.slice(start, end), density);
      start = end;
    }
    at = end;
  }
  parts.push(source.slice(start));
  return new Blob(parts, { type: "image/png" });
}
