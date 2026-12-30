import { drawIconSvg, sunPositionFromAzimuthElevation, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, type IconBrepLinework, type IconDrawingSection } from "./🖋️drawing/🟦️.ts";
import { sourceLayer } from "./🏷️source-layer/🟦️.ts";
import { decodePayload, type Payload } from "../../../🎬️scene/📐️math/🧊️brep/🟦️.ts";
import {applyIconRenderTransform} from "./🧊️transform/🟦️.ts";
import { composeIconRaster, iconRasterPlan, iconRasterPreviewSize, renderIconSurfaces } from "./🖼️raster/🟦️.ts";
import { Canvas as ThreeCanvas } from "@react-three/fiber";
import { OrbitControls } from "@react-three/drei/core/OrbitControls.js";
import { Grid } from "@react-three/drei/core/Grid.js";
import { sceneHostPort, reactHostPort, flowHostPort, type ReactHostPort, type FlowHostPort, type SceneHostPort, setReactHostPort, setFlowHostPort, setSceneHostPort } from "@semio-tech/ui/elements/Ports";
import type { IconRenderPort, IconRenderRequest, IconRenderCamera, IconRenderResult, IconRenderShape } from "@semio-tech/ui-styling";
import { ICON_RENDER_DEFAULT_LIGHTS } from "@semio-tech/ui-styling";
import { ephemeralMap } from "@semio-tech/framework-transient";
import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { clone as cloneSkeleton } from "three/examples/jsm/utils/SkeletonUtils.js";
import * as React from "react";
import { cn } from "@semio-tech/ui/modules/class-name-composition";
import { SurfaceScope, surfaceLevelAbove, useLevel } from "@semio-tech/ui/elements/Surface";
import { glassClass } from "@semio-tech/ui/modules/surface-presentation";

/** 🧊️ Host surface for three.js / R3F (implemented by 🔌️Adapters). */
export interface ThreeHostPort {
  readonly canvas: typeof ThreeCanvas;
  readonly drei: { OrbitControls: typeof OrbitControls; Grid: typeof Grid };
}
// 🧱️core-extracted: reactHostPort's `let` binding + default value now live in
// 🧱️elements/🔌️Ports/🟦️.tsx (imported above, in the 🔌️Ports region) — reassignment below
// goes through the imported setReactHostPort() setter, since an ES import binding can't be assigned to
// directly.

/** 🔌️ Default R3F host port wired to fiber/drei adapters. */
export let threeHostPort: ThreeHostPort = {
  canvas: sceneHostPort.fiber.canvas,
  drei: { OrbitControls: sceneHostPort.drei.OrbitControls, Grid: sceneHostPort.drei.Grid },
};

const defaultReactHostPort = reactHostPort;
const defaultFlowHostPort = flowHostPort;
const defaultThreeHostPort = threeHostPort;
const defaultSceneHostPort = sceneHostPort;

/** 🖥️ Overrides for {@link configureHostPorts}; an omitted/`undefined` key is left untouched (whatever port is currently installed keeps running). */
export type HostPortOverrides = Partial<{
  readonly react: ReactHostPort;
  readonly flow: FlowHostPort;
  readonly three: ThreeHostPort;
  readonly scene: SceneHostPort;
  readonly iconRender: IconRenderPort;
}>;

/** ☁️ Swaps one or more host ports; ESM importers cannot assign `export let` bindings directly,
 * so this is the only way to inject a test double or alternate adapter (e.g. Storybook's `withRenderer`
 * decorator) before a story renders. Ports are page-global (one React per page), so a merge — only the
 * keys you pass are touched, everything else keeps whatever is currently installed — is required rather
 * than a full reset: with two shells configuring ports independently (or nested calls within one shell),
 * an unconditional reset-to-default on an unrelated key would clobber the other caller's still-active
 * override. Returns a restore function that puts back exactly what was installed before this call. */
export function configureHostPorts(overrides: HostPortOverrides): () => void {
  const previous: HostPortOverrides = { react: reactHostPort, flow: flowHostPort, three: threeHostPort, scene: sceneHostPort, iconRender: iconRenderPort };
  if (overrides.react !== undefined) setReactHostPort(overrides.react);
  if (overrides.flow !== undefined) setFlowHostPort(overrides.flow);
  if (overrides.three !== undefined) threeHostPort = overrides.three;
  if (overrides.scene !== undefined) setSceneHostPort(overrides.scene);
  if (overrides.iconRender !== undefined) iconRenderPort = overrides.iconRender;
  return () => {
    if (overrides.react !== undefined) setReactHostPort(previous.react ?? defaultReactHostPort);
    if (overrides.flow !== undefined) setFlowHostPort(previous.flow ?? defaultFlowHostPort);
    if (overrides.three !== undefined) threeHostPort = previous.three ?? defaultThreeHostPort;
    if (overrides.scene !== undefined) setSceneHostPort(previous.scene ?? defaultSceneHostPort);
    if (overrides.iconRender !== undefined) iconRenderPort = previous.iconRender ?? defaultIconRenderPort;
  };
}

const GLB_MESH_FRAME_ROTATION_X = Math.PI / 2;
const GLB_RETRY_DELAYS_MS = [200, 800] as const;

type IconGlbLoad = {
  controller: AbortController;
  group: Promise<THREE.Group>;
  consumers: number;
  settled: boolean;
};

const ICON_RENDER_GLB_CACHE = ephemeralMap<string, IconGlbLoad>("framework.modules.ui.packages.typescript.targets.react.index.tsx.ICON_RENDER_GLB_CACHE");
const ICON_RENDER_BREP = new WeakMap<THREE.Group, Payload>();

/** 🌫️ Empty/`transparent` lets the host surface show through — mirrors world-3d environment JSON. */
export function isTransparentIconBackground(background?: string): boolean {
  return !background || background === "transparent";
}

export function resolveIconRenderStroke(stroke?: string): string | null {
  if (!stroke) return "#000000";
  const normalized = stroke.trim().toLowerCase();
  return normalized === "transparent" || normalized === "none" ? null : stroke;
}

export { sunPositionFromAzimuthElevation };

class GlbTransportFailure extends Error {
  readonly retryable: boolean;
  constructor(message: string, retryable: boolean) {
    super(message);
    this.retryable = retryable;
  }
}

async function readGlbResponse(url: URL, signal: AbortSignal): Promise<ArrayBuffer> {
  try {
    const response = await fetch(url, { signal });
    if (!response.ok) {
      void response.body?.cancel().catch(() => {});
      const retryable = [408, 429, 500, 502, 503, 504].includes(response.status);
      throw new GlbTransportFailure(`GLB request returned HTTP ${response.status}`, retryable);
    }
    const bytes = await response.arrayBuffer();
    const length = response.headers.get("content-length");
    const encoding = response.headers.get("content-encoding");
    if (length !== null && (encoding === "identity" || response.type === "basic" && encoding === null) && bytes.byteLength < Number(length)) {
      throw new GlbTransportFailure("GLB response ended before its declared length", true);
    }
    return bytes;
  } catch (error) {
    signal.throwIfAborted();
    if (error instanceof TypeError) throw new GlbTransportFailure(error.message, true);
    throw error;
  }
}

function waitForGlbRetry(delayMs: number, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  return new Promise((resolve, reject) => {
    const abort = () => {
      clearTimeout(timer);
      reject(signal.reason);
    };
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", abort);
      resolve();
    }, delayMs);
    signal.addEventListener("abort", abort, { once: true });
  });
}

async function fetchGlbBytes(url: URL, signal: AbortSignal): Promise<ArrayBuffer> {
  const http = url.protocol === "https:" || url.protocol === "http:";
  for (let attempt = 0; ; attempt++) {
    try {
      return await readGlbResponse(url, signal);
    } catch (error) {
      const delay = GLB_RETRY_DELAYS_MS[attempt];
      if (!http || delay === undefined || !(error instanceof GlbTransportFailure) || !error.retryable) throw error;
      await waitForGlbRetry(delay, signal);
    }
  }
}

/** 🔖️ Records on every drawn object its source layer and glTF node, which survive cloning. */
function markIconSources(parser: Parameters<typeof sourceLayer>[0], scene: THREE.Object3D): void {
  scene.traverse((object) => {
    if (!(object instanceof THREE.Mesh || object instanceof THREE.Line)) return;
    object.userData[ICON_SOURCE_LAYER] = sourceLayer(parser, object);
    for (let current: THREE.Object3D | null = object; current; current = current.parent) {
      const node = parser.associations.get(current as never)?.nodes;
      if (node === undefined) continue;
      object.userData[ICON_SOURCE_NODE] = node;
      break;
    }
  });
}

async function fetchGlbGroup(url: string, signal: AbortSignal): Promise<THREE.Group> {
  signal.throwIfAborted();
  const loader = new GLTFLoader();
  const resourcePath = THREE.LoaderUtils.extractUrlBase(url);
  const source = new URL(loader.manager.resolveURL(url), document.baseURI);
  loader.manager.itemStart(url);
  try {
    const bytes = await fetchGlbBytes(source, signal);
    signal.throwIfAborted();
    const gltf = await loader.parseAsync(bytes, resourcePath);
    signal.throwIfAborted();
    const root = new THREE.Group();
    const frame = new THREE.Group();
    frame.rotation.x = GLB_MESH_FRAME_ROTATION_X;
    frame.add(gltf.scene);
    root.add(frame);
    markIconSources(gltf.parser, gltf.scene);
    const extension = gltf.parser.json.extensions?.SEMIO_brep;
    if (extension !== undefined) {
      if (!extension || typeof extension !== "object" || Object.keys(extension).length !== 1 || !Number.isSafeInteger(extension.bufferView) || extension.bufferView < 0) {
        throw new Error("GLB BRep extension requires an embedded bufferView");
      }
      const view = gltf.parser.json.bufferViews?.[extension.bufferView];
      if (!view || view.buffer !== 0 || view.byteStride != null || !Number.isSafeInteger(view.byteLength) || view.byteLength <= 0 || view.byteLength > 256 * 1024) {
        throw new Error("GLB BRep source exceeded its unstrided byte credits");
      }
      const buffer: ArrayBuffer = await gltf.parser.getDependency("bufferView", extension.bufferView);
      signal.throwIfAborted();
      ICON_RENDER_BREP.set(root, decodePayload(new Uint8Array(buffer)));
    }
    return root;
  } catch (error) {
    if (!signal.aborted) loader.manager.itemError(url);
    throw error;
  } finally {
    loader.manager.itemEnd(url);
  }
}

function loadGlbGroup(url: string): IconGlbLoad {
  const cached = ICON_RENDER_GLB_CACHE.get(url);
  if (cached) return cached;
  const controller = new AbortController();
  const load: IconGlbLoad = { controller, group: Promise.resolve().then(() => fetchGlbGroup(url, controller.signal)), consumers: 0, settled: false };
  ICON_RENDER_GLB_CACHE.set(url, load);
  void load.group.then(
    () => { load.settled = true; },
    () => {
      load.settled = true;
      if (ICON_RENDER_GLB_CACHE.get(url) === load) ICON_RENDER_GLB_CACHE.delete(url);
    },
  );
  return load;
}

function waitForGlbGroup(url: string, signal?: AbortSignal): Promise<THREE.Group> {
  signal?.throwIfAborted();
  const load = loadGlbGroup(url);
  load.consumers++;
  return new Promise((resolve, reject) => {
    let released = false;
    const release = () => {
      if (released) return;
      released = true;
      signal?.removeEventListener("abort", abort);
      if (--load.consumers !== 0 || load.settled) return;
      if (ICON_RENDER_GLB_CACHE.get(url) === load) ICON_RENDER_GLB_CACHE.delete(url);
      load.controller.abort();
    };
    const abort = () => {
      release();
      reject(signal?.reason);
    };
    signal?.addEventListener("abort", abort, { once: true });
    void load.group.then(group => {
      release();
      resolve(group);
    }, error => {
      release();
      reject(error);
    });
  });
}

function applyIconMaterial(group: THREE.Object3D, material: IconRenderRequest["material"]): void {
  if (material) {
    group.traverse((obj) => {
      if (!(obj instanceof THREE.Mesh)) return;
      const mat = new THREE.MeshStandardMaterial({
        color: material.color ?? "#9aa0ab",
        metalness: material.metalness ?? 0,
        roughness: material.roughness ?? 1,
      });
      if (material.emissive) {
        mat.emissive.set(material.emissive);
        mat.emissiveIntensity = material.emissiveIntensity ?? 1;
      }
      obj.material = mat;
      obj.castShadow = true;
      obj.receiveShadow = true;
    });
  }
}

function buildIconScene(request: IconRenderRequest, model: THREE.Group): THREE.Scene {
  const scene = new THREE.Scene();
  scene.add(model);
  applyIconMaterial(scene, request.material);
  const lights = request.lights ?? ICON_RENDER_DEFAULT_LIGHTS;
  const ambient = new THREE.AmbientLight(lights.ambientColor, lights.ambientIntensity);
  const sunPos = sunPositionFromAzimuthElevation(lights.sunAzimuth, lights.sunElevation);
  const sun = new THREE.DirectionalLight(lights.sunColor, lights.sunIntensity);
  sun.position.set(sunPos[0], sunPos[1], sunPos[2]);
  if (request.shadowEnabled) {
    sun.castShadow = true;
    sun.shadow.mapSize.set(1024, 1024);
  }
  scene.add(ambient, sun);
  return scene;
}

/** 📷️ Whether an icon shot uses parallel projection — mirrors world-3d `camera.projection`. */
export function iconRenderCameraIsOrthographic(camera: IconRenderCamera): boolean {
  return camera.projection === "orthographic";
}

/** 📏️ Orthographic zoom for a drei/R3F pixel frustum (`left = -width/2`, …) — twin of `worldProjectionOrthoZoom`. */
export function iconRenderOrthoZoomForRadius(radius: number, width: number, height: number, padding = 1.25): number {
  const padded = Math.max(radius * Math.max(padding, 1), 0.5);
  const zoomX = width * 0.5 / padded;
  const zoomY = height * 0.5 / padded;
  return Math.max(Math.min(zoomX, zoomY), 1e-3);
}

/** 👁️ Perspective eye distance so a bounding sphere fits the shot frustum — twin of `world3dFrameDistanceForRadius`. */
export function iconRenderPerspectiveDistanceForRadius(radius: number, fovDeg: number, aspect: number, padding = 1.25): number {
  const vertical = (fovDeg * Math.PI) / 360;
  const horizontal = Math.atan(Math.tan(vertical) * aspect);
  const half = Math.min(vertical, horizontal);
  return Math.max((Math.max(radius, 1e-4) / Math.sin(half)) * Math.max(padding, 1), radius + 0.1);
}

/** 🎥️ The camera a request shows: {@link iconRenderFramedPose}, at the drawing scale 1:n of a parallel projection. */
export function iconRenderCameraPose(request: IconRenderRequest, model: THREE.Object3D, source: object = model): IconRenderCamera {
  const pose = iconRenderFramedPose(request, model, source);
  if (request.scale === undefined || !iconRenderCameraIsOrthographic(pose)) return pose;
  return { ...pose, zoom: (1000 / request.scale / 25.4) * (request.resolution ?? 96) };
}

const ICON_MODEL_BOUNDS = new WeakMap<object, Map<string, THREE.Box3>>();

/** 📦️ Exact vertex bounds of the placed model, cached per loaded source and request transform; the WGPU renderer frames the same box. */
function iconModelBounds(request: IconRenderRequest, model: THREE.Object3D, source: object): THREE.Box3 {
  const cached = ICON_MODEL_BOUNDS.get(source) ?? new Map<string, THREE.Box3>();
  ICON_MODEL_BOUNDS.set(source, cached);
  const key = JSON.stringify(request.transform ?? null);
  const bounds = cached.get(key) ?? new THREE.Box3().setFromObject(model, true);
  cached.set(key, bounds);
  return bounds;
}

/** 🎯️ `request.camera`, or — with `request.fit` enabled — the same viewing direction re-targeted at
 * the model's bounding-sphere centre and backed off so the sphere fills the frame (`padding` ≥ 1). */
function iconRenderFramedPose(request: IconRenderRequest, model: THREE.Object3D, source: object): IconRenderCamera {
  const camera = request.camera;
  if (!request.fit?.enabled) return camera;
  const sphere = iconModelBounds(request, model, source).getBoundingSphere(new THREE.Sphere());
  if (!Number.isFinite(sphere.radius) || sphere.radius <= 0) return camera;
  const padding = request.fit.padding ?? 1.25;
  const direction = new THREE.Vector3(camera.position[0] - camera.target[0], camera.position[1] - camera.target[1], camera.position[2] - camera.target[2]);
  const length = direction.length();
  if (length <= 1e-6) direction.set(1, -1, 0.85);
  direction.normalize();
  const target: [number, number, number] = [sphere.center.x, sphere.center.y, sphere.center.z];
  if (iconRenderCameraIsOrthographic(camera)) {
    const distance = Math.max(length, sphere.radius + 0.1);
    return {
      ...camera,
      position: [target[0] + direction.x * distance, target[1] + direction.y * distance, target[2] + direction.z * distance],
      target,
      zoom: iconRenderOrthoZoomForRadius(sphere.radius, request.width, request.height, padding),
    };
  }
  const halfFov = ((camera.fov ?? 50) * Math.PI) / 360;
  const effectiveFov = (360 / Math.PI) * Math.atan(Math.tan(halfFov) / camera.zoom);
  const distance = iconRenderPerspectiveDistanceForRadius(sphere.radius, effectiveFov, request.width / request.height, padding);
  return { ...camera, position: [target[0] + direction.x * distance, target[1] + direction.y * distance, target[2] + direction.z * distance], target, zoom: camera.zoom };
}

/** 🔨️ Builds the three.js camera for an icon shot — perspective or orthographic to match the scene lane. */
export function buildIconCamera(request: IconRenderRequest, pose: IconRenderCamera = request.camera): THREE.Camera {
  const camera = iconRenderCameraIsOrthographic(pose)
    ? new THREE.OrthographicCamera(request.width / -2, request.width / 2, request.height / 2, request.height / -2, 0.1, 10_000)
    : new THREE.PerspectiveCamera(pose.fov ?? 50, request.width / request.height, 0.1, 10_000);
  camera.up.fromArray(pose.up ?? [0, 0, 1]);
  if (camera.up.lengthSq() === 0) camera.up.set(0, 1, 0);
  else camera.up.normalize();
  camera.position.set(...pose.position);
  const right = new THREE.Vector3(...pose.target).sub(camera.position).normalize().cross(camera.up);
  if (right.lengthSq() <= 1e-8) {
    if (Math.abs(camera.up.z) > 0.5) camera.up.set(0, 1, 0);
    else camera.up.set(0, 0, 1);
  }
  camera.lookAt(...pose.target);
  camera.zoom = pose.zoom;
  camera.updateProjectionMatrix();
  return camera;
}
async function renderIconSvg(scene: THREE.Scene, camera: THREE.Camera, request: IconRenderRequest, model: object, signal?: AbortSignal, brep?: IconBrepLinework, progress?: (completed: number) => void, sections?: readonly IconDrawingSection[]): Promise<IconRenderResult> {
  const svgMarkup = await drawIconSvg(scene, camera, request, {
    stroke: resolveIconRenderStroke(request.material?.stroke),
    signal,
    brep,
    sections,
    cache: { model, pose: JSON.stringify(request.transform ?? null) },
    progress: (stage) => progress?.(stage === "model" ? 2 : 3),
  });
  return { dataUrl: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svgMarkup)}`, svgMarkup };
}

async function renderIconPng(scene: THREE.Scene, camera: THREE.Camera, request: IconRenderRequest, model: object, rasterPreview: boolean, signal?: AbortSignal, brep?: IconBrepLinework, progress?: (completed: number) => void): Promise<IconRenderResult> {
  const plan = iconRasterPlan(request);
  const [width, height] = rasterPreview ? iconRasterPreviewSize(request.width, request.height) : [request.width, request.height];
  const surfaces = plan.surfaces ? renderIconSurfaces(scene, camera, width, height, request.shadowEnabled === true, request.section) : null;
  const vector = await renderIconSvg(scene, camera, request, model, signal, brep, progress, plan.sections);
  signal?.throwIfAborted();
  return { dataUrl: await composeIconRaster(plan, surfaces, vector.svgMarkup!, width, height, request.resolution ?? 96, signal) };
}

/** ⭕️ Clips rendered SVG markup to an axis-aligned ellipse inscribed in the shot bounds. */
export function clipIconSvgMarkupToEllipse(svgMarkup: string, width: number, height: number): string {
  const clipId = "semio-icon-ellipse-clip";
  if (svgMarkup.includes(`id="${clipId}"`)) return svgMarkup;
  const openMatch = svgMarkup.match(/^<svg\b([^>]*?)(\/?)>/i);
  const closeIdx = svgMarkup.lastIndexOf("</svg>");
  if (!openMatch || (closeIdx < 0 && openMatch[2] !== "/")) return svgMarkup;
  const openingAttributes=openMatch[1];if(openingAttributes===undefined)return svgMarkup;
  const parsed=openingAttributes.match(/\bviewBox\s*=\s*["']([^"']+)["']/i)?.[1]?.trim().split(/[\s,]+/).map(Number);
  let bounds:readonly[number,number,number,number]=[0,0,width,height];
  if(parsed?.length===4){const[x,y,w,h]=parsed;if(x!==undefined&&y!==undefined&&w!==undefined&&h!==undefined&&[x,y,w,h].every(Number.isFinite)&&w>0&&h>0)bounds=[x,y,w,h];}
  const[x,y,boxWidth,boxHeight]=bounds;
  const clipDef = `<clipPath id="${clipId}"><ellipse cx="${x + boxWidth / 2}" cy="${y + boxHeight / 2}" rx="${boxWidth / 2}" ry="${boxHeight / 2}"/></clipPath>`;
  let body = openMatch[2] === "/" ? "" : svgMarkup.slice(openMatch[0].length, closeIdx);
  let defs = "";
  const defsMatch = body.match(/^<defs[^>]*>[\s\S]*?<\/defs>/i);
  if (defsMatch) {
    defs = defsMatch[0].replace(/<defs([^>]*)>/i, `<defs$1>${clipDef}`);
    body = body.slice(defsMatch[0].length);
  } else {
    defs = `<defs>${clipDef}</defs>`;
  }
  return `<svg${openingAttributes}>${defs}<g clip-path="url(#${clipId})">${body}</g></svg>`;
}

function applyIconRenderShape(result: IconRenderResult, shape: IconRenderShape | undefined, width: number, height: number): IconRenderResult {
  if (shape !== "ellipse" || !result.svgMarkup) return result;
  const svgMarkup = clipIconSvgMarkupToEllipse(result.svgMarkup, width, height);
  return { dataUrl: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svgMarkup)}`, svgMarkup };
}

/** 🖌️ Default three.js-backed icon render port (layered SVG drawing, PNG as WebGL surfaces below the same drawing), reassignable via {@link configureHostPorts}. */
export let iconRenderPort: IconRenderPort = {
  async render(request, signal, progress, options): Promise<IconRenderResult> {
    const total = 4;
    const publish = (completed: number) => {
      signal?.throwIfAborted();
      progress?.(completed, total);
    };
    publish(0);
    const loaded = await waitForGlbGroup(request.assetUrl, signal);
    publish(1);
    const model = cloneSkeleton(loaded) as THREE.Group;
    applyIconRenderTransform(model,request.transform);
    const scene = buildIconScene(request, model);
    const camera = buildIconCamera(request, iconRenderCameraPose(request, model, loaded));
    const payload = ICON_RENDER_BREP.get(loaded);
    const brep = payload ? { payload, matrixWorld: () => model.children[0]!.matrixWorld.elements } : undefined;
    const result = request.format === "svg" ? await renderIconSvg(scene, camera, request, loaded, signal, brep, publish) : await renderIconPng(scene, camera, request, loaded, options?.rasterPreview === true, signal, brep, publish);
    signal?.throwIfAborted();
    const shaped = applyIconRenderShape(result, request.shape, request.width, request.height);
    publish(total);
    return shaped;
  },
};

const defaultIconRenderPort = iconRenderPort;

/** 🖼️ Style of the largest W×H frame inside a size container, in its container units, so that the guide keeps its aspect in any viewport. */
export function iconShotFrameStyle(width: number, height: number): React.CSSProperties {
  return {
    aspectRatio: `${width} / ${height}`,
    width: `min(100cqw, ${(100 * width) / height}cqh)`,
    height: "auto",
  };
}

/** 🎞️ Frame mask class for an icon shot shape. */
export function iconShotFrameClass(shape: IconRenderShape): string {
  return shape === "ellipse" ? "rounded-[50%]" : "rounded-none";
}

/** 🎭️ Centered shot guide with a shape mask and inset dimensions. */
export function IconShotFrame({
  width,
  height,
  shape = "rectangle",
  className,
  background,
  badge = true,
  placement,
  children,
}: {
  readonly width: number;
  readonly height: number;
  readonly shape?: IconRenderShape;
  readonly className?: string;
  readonly background?: string;
  readonly badge?: boolean;
  /** 📍️ Where a zoomable surface draws the frame; centred and fitted when absent. */
  readonly placement?: Readonly<{ left: number; top: number; width: number; height: number }>;
  readonly children?: React.ReactNode;
}): React.ReactNode {
  const chipLevel = surfaceLevelAbove(useLevel());
  const ellipse = shape === "ellipse";
  return (
    <div className={cn("pointer-events-none absolute inset-0 flex items-center justify-center", className)} style={{ containerType: "size" }}>
      <div
        className={cn("relative box-border overflow-hidden border-solid border-[color:var(--border-emphasized-color)]", iconShotFrameClass(shape))}
        data-icon-shot-frame
        data-icon-shot-shape={shape}
        style={{
          ...iconShotFrameStyle(width, height),
          ...(placement ? { position: "absolute" as const, maxWidth: "none", maxHeight: "none", ...placement } : {}),
          ...(background ? { background } : {}),
          borderWidth: "var(--stroke-hairline)",
        }}
      >
        {children}
        {badge ? (
          <span
            data-glass-chip=""
            data-level={chipLevel}
            className={cn("pointer-events-none absolute bottom-0 max-w-full border-solid border-[color:var(--border-normal-color)] px-single font-mono text-tiny text-foreground", glassClass, ellipse ? "inset-x-0 flex justify-center pb-single" : "end-0")}
            style={{ borderBlockStartWidth: "var(--stroke-hairline)", borderInlineStartWidth: ellipse ? undefined : "var(--stroke-hairline)" }}
          >
            <SurfaceScope level={chipLevel} fill="glass"><span dir="ltr" className={cn("block truncate", ellipse && "max-w-[60%]")}>{width}×{height}</span></SurfaceScope>
          </span>
        ) : null}
      </div>
    </div>
  );
}
