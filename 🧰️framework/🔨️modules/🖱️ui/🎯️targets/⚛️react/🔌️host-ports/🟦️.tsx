import { DecodedModelCache } from "./📦️model-cache/🟦️.ts";
import { estimateModelBytes } from "./📦️model-cache/🧊️estimate/🟦️.ts";
import { certifiedEdgeBounds } from "./🖋️drawing/🔭️view/🎞️fit/🟦️.ts";
import { isIconInstancedMesh, isIconLine, isIconMesh } from "./🧊️scene-objects/🟦️.ts";
import { ICON_CUTTER_SOURCE, prepareCutModels, type PlacedCutModel } from "./🔪️solid-cut/🧩️placed/🟦️.ts";
import { Slices } from "./🖋️drawing/⏱️slices/🟦️.ts";
import { drawIconSvg, sunPositionFromAzimuthElevation, ICON_SOURCE_LAYER, ICON_SOURCE_NODE, ICON_SOURCE_ROOT, type IconBrepLinework, type IconDrawingSection } from "./🖋️drawing/🟦️.ts";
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
const GLB_CACHE_MODELS = 64;
const GLB_CACHE_BYTES = 128 * 1024 * 1024;
const ASSEMBLY_CACHE_BYTES = 192 * 1024 * 1024;

type IconGlbLoad = {
  controller: AbortController;
  group: Promise<THREE.Group>;
  consumers: number;
};

const ICON_RENDER_GLB_LOADS = ephemeralMap<string, IconGlbLoad>("framework.modules.ui.packages.typescript.targets.react.index.tsx.ICON_RENDER_GLB_LOADS");
const ICON_RENDER_GLB_CACHE = new DecodedModelCache<THREE.Group>(GLB_CACHE_MODELS, GLB_CACHE_BYTES);
const ICON_RENDER_GLB_BYTES = new WeakMap<THREE.Group, number>();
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
    if (!(isIconMesh(object) || isIconLine(object))) return;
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
    root.userData[ICON_SOURCE_ROOT] = true;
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
    const authoredBytes = bytes.byteLength + url.length * 2;
    const decodedBytes = await estimateModelBytes([root], Math.max(ASSEMBLY_CACHE_BYTES - authoredBytes, 0), new Slices(signal));
    signal.throwIfAborted();
    ICON_RENDER_GLB_BYTES.set(root, authoredBytes + decodedBytes);
    return root;
  } catch (error) {
    if (!signal.aborted) loader.manager.itemError(url);
    throw error;
  } finally {
    loader.manager.itemEnd(url);
  }
}

function loadGlbGroup(url: string): IconGlbLoad {
  const loading = ICON_RENDER_GLB_LOADS.get(url);
  if (loading) return loading;
  const controller = new AbortController();
  const load: IconGlbLoad = { controller, group: Promise.resolve().then(() => fetchGlbGroup(url, controller.signal)), consumers: 0 };
  ICON_RENDER_GLB_LOADS.set(url, load);
  void load.group.then(group => {
    if (ICON_RENDER_GLB_LOADS.get(url) !== load) return;
    ICON_RENDER_GLB_CACHE.set(url, group, ICON_RENDER_GLB_BYTES.get(group)!);
    ICON_RENDER_GLB_LOADS.delete(url);
  }, () => {
    if (ICON_RENDER_GLB_LOADS.get(url) === load) ICON_RENDER_GLB_LOADS.delete(url);
  });
  return load;
}

function waitForGlbGroup(url: string, signal?: AbortSignal): Promise<THREE.Group> {
  signal?.throwIfAborted();
  const cached = ICON_RENDER_GLB_CACHE.get(url);
  if (cached) return Promise.resolve(cached);
  const load = loadGlbGroup(url);
  load.consumers++;
  return new Promise((resolve, reject) => {
    let released = false;
    const release = () => {
      if (released) return;
      released = true;
      signal?.removeEventListener("abort", abort);
      if (--load.consumers !== 0 || ICON_RENDER_GLB_LOADS.get(url) !== load) return;
      ICON_RENDER_GLB_LOADS.delete(url);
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

/** 🎨️ Applies a shot's finish while preserving each source material's geometry groups and alpha. */
export function applyIconMaterial(group: THREE.Object3D, material: IconRenderRequest["material"], opacity: number | ((mesh: THREE.Mesh) => number) = 1): () => void {
  const finishes = new Map<number, Map<THREE.Material, THREE.Material>>();
  const restore: (() => void)[] = [];
  if (!material && opacity === 1) return () => {};
  const { color, metalness, roughness, emissive, emissiveIntensity } = material ?? {};

  function finish(source: THREE.Material, alpha: number): THREE.Material {
    let byMaterial = finishes.get(alpha);
    if (!byMaterial) finishes.set(alpha, (byMaterial = new Map()));
    const existing = byMaterial.get(source);
    if (existing) return existing;
    const shaded = source.clone() as THREE.MeshStandardMaterial;
    if (alpha < 1) {
      shaded.opacity *= alpha;
      shaded.transparent = true;
      shaded.depthWrite = false;
    }
    if (color !== undefined) shaded.color?.set(color);
    if (metalness !== undefined && "metalness" in shaded) shaded.metalness = metalness;
    if (roughness !== undefined && "roughness" in shaded) shaded.roughness = roughness;
    if (emissive !== undefined) shaded.emissive?.set(emissive);
    if (emissiveIntensity !== undefined && "emissiveIntensity" in shaded) shaded.emissiveIntensity = emissiveIntensity;
    byMaterial.set(source, shaded);
    return shaded;
  }

  group.traverse((object) => {
    if (!isIconMesh(object)) return;
    const alpha = typeof opacity === "number" ? opacity : opacity(object);
    if (!material && alpha === 1) return;
    const original = object.material;
    const { castShadow, receiveShadow } = object;
    object.material = Array.isArray(original) ? original.map(source => finish(source, alpha)) : finish(original, alpha);
    object.castShadow = true;
    object.receiveShadow = true;
    restore.push(() => {
      object.material = original;
      object.castShadow = castShadow;
      object.receiveShadow = receiveShadow;
    });
  });
  return () => {
    for (const reset of restore) reset();
    for (const byMaterial of finishes.values()) for (const shaded of byMaterial.values()) shaded.dispose();
  };
}

function buildIconScene(request: IconRenderRequest, model: THREE.Group): THREE.Scene {
  const scene = new THREE.Scene();
  scene.add(model);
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
export function iconRenderCameraPose(request: IconRenderRequest, model: THREE.Object3D, source: object = model, certified?: THREE.Box3): IconRenderCamera {
  const pose = iconRenderFramedPose(request, model, source, certified);
  if (request.scale === undefined || !iconRenderCameraIsOrthographic(pose)) return pose;
  return { ...pose, zoom: (1000 / request.scale / 25.4) * (request.resolution ?? 96) };
}

const ICON_MODEL_BOUNDS = new WeakMap<object, { key: string; bounds: THREE.Box3 }>();
const ICON_CERTIFIED_BOUNDS = new WeakMap<object, { key: string; bounds: THREE.Box3 }>();

function* scanBounds(model: THREE.Object3D, excluded: ReadonlySet<string>): Generator<void, THREE.Box3> {
  const bounds = new THREE.Box3(), vertex = new THREE.Vector3(), placed = new THREE.Box3();
  const instance = new THREE.Matrix4(), localBox = new THREE.Box3();
  const selection = excluded.size !== 0;
  const pending: [THREE.Object3D, boolean][] = [[model, true]];
  const drawable: { object: THREE.Object3D; geometry: THREE.BufferGeometry }[] = [];
  let scanned = 0;
  while (pending.length) {
    yield;
    const [object, parentVisible] = pending.pop()!;
    object.updateWorldMatrix(object === model, false);
    const visible = parentVisible && object.visible;
    for (let index = object.children.length - 1; index >= 0; index--) {
      if (++scanned % 64 === 0) yield;
      pending.push([object.children[index]!, visible]);
    }
    if (selection && (!visible || (!isIconMesh(object) && !isIconLine(object)) || excluded.has(object.userData[ICON_SOURCE_LAYER] ?? ""))) continue;
    const geometry = (object as THREE.Mesh).geometry;
    if (geometry) drawable.push({ object, geometry });
  }
  for (const { object, geometry } of drawable) {
    yield;
    if (isIconInstancedMesh(object)) {
      if (!object.boundingBox) {
        if (!geometry.boundingBox) geometry.computeBoundingBox();
        if (!geometry.boundingBox || geometry.boundingBox.isEmpty()) continue;
        localBox.makeEmpty();
        for (let index = 0; index < object.count; index++) {
          if (++scanned % 64 === 0) yield;
          object.getMatrixAt(index, instance);
          localBox.union(placed.copy(geometry.boundingBox).applyMatrix4(instance));
        }
        object.boundingBox = localBox.clone();
      }
      bounds.union(placed.copy(object.boundingBox).applyMatrix4(object.matrixWorld));
      continue;
    }
    const positions = geometry.getAttribute("position");
    if (!positions) {
      if (!selection) {
        if (!geometry.boundingBox) geometry.computeBoundingBox();
        if (geometry.boundingBox) bounds.union(placed.copy(geometry.boundingBox).applyMatrix4(object.matrixWorld));
      }
      continue;
    }
    for (let index = 0; index < positions.count; index++) {
      if (++scanned % 64 === 0) yield;
      if (isIconMesh(object)) object.getVertexPosition(index, vertex);
      else vertex.fromBufferAttribute(positions, index);
      bounds.expandByPoint(vertex.applyMatrix4(object.matrixWorld));
    }
  }
  return bounds;
}

function excludedIconLayers(request: IconRenderRequest): string[] {
  const mappings = new Map(request.drawing?.layerMappings?.map(({ source, visible }) => [source, visible]));
  return [...mappings].filter(([, visible]) => visible === false).map(([layer]) => layer).sort();
}

/** 📦️ The vertex bounds of the placed drawing, cached for its latest transform and layer selection. */
function* scanIconModelBounds(request: IconRenderRequest, model: THREE.Object3D, source: object): Generator<void, THREE.Box3> {
  const excluded = excludedIconLayers(request);
  const key = JSON.stringify([request.transform ?? null, excluded]);
  const cached = ICON_MODEL_BOUNDS.get(source);
  if (cached?.key === key) return cached.bounds;
  const bounds = yield* scanBounds(model, new Set(excluded));
  ICON_MODEL_BOUNDS.set(source, { key, bounds });
  return bounds;
}

function iconModelBounds(request: IconRenderRequest, model: THREE.Object3D, source: object): THREE.Box3 {
  const scan = scanIconModelBounds(request, model, source);
  let step = scan.next();
  while (!step.done) step = scan.next();
  return step.value;
}

/** 🎯️ `request.camera`, or — with `request.fit` enabled — the same viewing direction re-targeted at
 * the model's bounding-sphere centre and backed off so the sphere fills the frame (`padding` ≥ 1). */
function iconRenderFramedPose(request: IconRenderRequest, model: THREE.Object3D, source: object, certified?: THREE.Box3): IconRenderCamera {
  const camera = request.camera;
  if (!request.fit?.enabled) return camera;
  const bounds = iconModelBounds(request, model, source);
  const sphere = (certified ? bounds.clone().union(certified) : bounds).getBoundingSphere(new THREE.Sphere());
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
  const distance = Math.hypot(...pose.position.map((value, axis) => value - pose.target[axis]!));
  const far = request.fit?.enabled ? Math.max(10_000, 2 * distance) : 10_000;
  const camera = iconRenderCameraIsOrthographic(pose)
    ? new THREE.OrthographicCamera(request.width / -2, request.width / 2, request.height / 2, request.height / -2, 0.1, far)
    : new THREE.PerspectiveCamera(pose.fov ?? 50, request.width / request.height, 0.1, far);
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
async function renderIconSvg(scene: THREE.Scene, camera: THREE.Camera, request: IconRenderRequest, model: object, signal?: AbortSignal, breps?: readonly IconBrepLinework[], progress?: (completed: number) => void, sections?: readonly IconDrawingSection[]): Promise<IconRenderResult> {
  const svgMarkup = await drawIconSvg(scene, camera, request, {
    stroke: resolveIconRenderStroke(request.material?.stroke),
    signal,
    breps,
    sections,
    cache: { model, pose: JSON.stringify(request.transform ?? null) },
    progress: (stage) => progress?.(stage === "model" ? 2 : 3),
  });
  return { dataUrl: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svgMarkup)}`, svgMarkup };
}

async function renderIconPng(scene: THREE.Scene, camera: THREE.Camera, request: IconRenderRequest, model: object, rasterPreview: boolean, signal?: AbortSignal, breps?: readonly IconBrepLinework[], progress?: (completed: number) => void): Promise<IconRenderResult> {
  const plan = iconRasterPlan(request);
  const [width, height] = rasterPreview ? iconRasterPreviewSize(request.width, request.height) : [request.width, request.height];
  let surfaces: HTMLCanvasElement | null = null;
  if (plan.surfaces) {
    const bounds = await new Slices(signal).drain(scanIconModelBounds(request, scene, model));
    surfaces = renderIconSurfaces(scene, camera, width, height, request.shadowEnabled === true, request.section, bounds);
  }
  const vector = await renderIconSvg(scene, camera, request, model, signal, breps, progress, plan.sections);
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

const ICON_ASSET_LOAD_WIDTH = 4;

interface PlacedIconModel extends PlacedCutModel {
  readonly sourceIndex: number;
  readonly payload?: Payload;
}

interface CachedCuts {
  readonly templates: readonly PlacedIconModel[];
  users: number;
  retired: boolean;
}

let lastAssembly: {
  readonly inputs: readonly THREE.Group[];
  readonly assets: ReadonlyMap<string, THREE.Group>;
  readonly bytes: number;
  readonly pose: string;
  readonly key: object;
  cuts?: CachedCuts;
} | undefined;

function retireIconCuts(cuts: CachedCuts) {
  cuts.retired = true;
  if (cuts.users === 0) for (const model of cuts.templates) model.dispose?.();
}

function iconAssemblyKey(loaded: readonly THREE.Group[], request: IconRenderRequest): object {
  if (!request.sources) {
    if (lastAssembly?.cuts) retireIconCuts(lastAssembly.cuts);
    lastAssembly = undefined;
    return loaded[0]!;
  }
  const pose = JSON.stringify(request.sources.map(({ id, role, transform }) => [id, role ?? "subject", transform ?? null]));
  const cached = lastAssembly;
  if (cached?.pose === pose && loaded.length === cached.inputs.length && loaded.every((model, index) => model === cached.inputs[index])) return cached.key;
  if (cached?.cuts) retireIconCuts(cached.cuts);
  const key = {};
  const assets = new Map(request.sources.map(({ assetUrl }, index) => [assetUrl, loaded[index]!]));
  const bytes = [...assets.values()].reduce((total, model) => total + (ICON_RENDER_GLB_BYTES.get(model) ?? Infinity), 0);
  lastAssembly = bytes <= ASSEMBLY_CACHE_BYTES ? { inputs: loaded, assets, bytes, pose, key } : undefined;
  return key;
}

async function acquireIconCuts(key: object, place: () => readonly PlacedIconModel[], signal: AbortSignal | undefined, progress: (completed: number) => void): Promise<CachedCuts> {
  let cuts = lastAssembly?.key === key ? lastAssembly.cuts : undefined;
  if (cuts) progress(cuts.templates.length);
  else {
    const templates = await prepareCutModels(place(), new Slices(signal), progress);
    let keep = false;
    try {
      const current = lastAssembly;
      if (current?.key === key && !current.cuts) {
        const generated = templates.flatMap((model) => model.dispose ? [model.model] : []);
        const remaining = ASSEMBLY_CACHE_BYTES - current.bytes;
        keep = (await estimateModelBytes(generated, remaining, new Slices(signal))) <= remaining;
      }
    } catch (error) {
      for (const model of templates) model.dispose?.();
      throw error;
    }
    const current = lastAssembly;
    if (current?.key === key && current.cuts) {
      for (const model of templates) model.dispose?.();
      cuts = current.cuts;
    } else {
      const retain = keep && current?.key === key;
      cuts = { templates, users: 0, retired: !retain };
      if (retain) current.cuts = cuts;
    }
  }
  cuts.users++;
  return cuts;
}

/** 🖌️ Default three.js-backed icon render port, with SVG linework shared by PNG. */
export let iconRenderPort: IconRenderPort = {
  async render(request, signal, progress, options): Promise<IconRenderResult> {
    const sources = request.sources ?? [{ assetUrl: request.assetUrl, transform: request.transform, opacity: undefined, role: undefined }];
    const cutting = sources.some(({ role }) => role === "cutter");
    const preparation = sources.length + (cutting ? sources.filter(({ role }) => role !== "cutter").length : 0);
    const total = preparation + 3;
    const publish = (completed: number) => {
      signal?.throwIfAborted();
      progress?.(completed, total);
    };
    publish(0);
    const previous = request.sources ? lastAssembly?.assets : undefined;
    const loaded: THREE.Group[] = [];
    const acquisition = new AbortController();
    const abortAcquisition = () => acquisition.abort(signal?.reason);
    signal?.addEventListener("abort", abortAcquisition, { once: true });
    try {
      signal?.throwIfAborted();
      for (let first = 0; first < sources.length; first += ICON_ASSET_LOAD_WIDTH) {
        const batch = sources.slice(first, first + ICON_ASSET_LOAD_WIDTH);
        loaded.push(...await Promise.all(batch.map(({ assetUrl }) => previous?.get(assetUrl) ?? waitForGlbGroup(assetUrl, acquisition.signal))));
        publish(loaded.length);
      }
    } finally {
      signal?.removeEventListener("abort", abortAcquisition);
      acquisition.abort();
    }
    const key = iconAssemblyKey(loaded, request);
    const assembly = new THREE.Group();
    const breps: IconBrepLinework[] = [];
    const restores: (() => void)[] = [];
    try {
      const place = () => sources.map((source, index): PlacedIconModel => {
        const original = loaded[index]!;
        const model = cloneSkeleton(original) as THREE.Group;
        applyIconRenderTransform(model, source.transform);
        const payload = ICON_RENDER_BREP.get(original);
        const exactBox = payload?.box ? { size: payload.box, frame: model.children[0]! } : undefined;
        const polyhedron = payload?.polyhedron ? { band: payload.polyhedron, frame: model.children[0]! } : undefined;
        const cylinder = payload?.cylinder ? { band: payload.cylinder, frame: model.children[0]! } : undefined;
        const cone = payload?.cone ? { band: payload.cone, frame: model.children[0]! } : undefined;
        const torus = payload?.torus ? { band: payload.torus, frame: model.children[0]! } : undefined;
        const sphere = payload?.sphere ? { band: payload.sphere, frame: model.children[0]! } : undefined;
        return { model, payload, hasBrep: !!payload, exactBox, polyhedron, cylinder, cone, torus, sphere, role: source.role, sourceIndex: index };
      });
      const cuts = cutting ? await acquireIconCuts(key, place, signal, (completed) => publish(sources.length + completed)) : undefined;
      if (cuts) restores.push(() => {
        cuts.users--;
        if (cuts.retired && cuts.users === 0) retireIconCuts(cuts);
      });
      const models = cuts ? cuts.templates.map((entry) => ({ ...entry, model: cloneSkeleton(entry.model) as THREE.Group })) : place();
      for (const { model, payload, hasBrep, cutLinework, sourceIndex, dispose } of models) {
        assembly.add(model);
        if (cutLinework) breps.push({ source: model, payload: cutLinework, matrixWorld: () => model.matrixWorld.elements });
        else if (hasBrep && payload) breps.push({ source: model, payload, matrixWorld: () => model.children[0]!.matrixWorld.elements });
        const opacity = sources[sourceIndex]!.opacity ?? 1;
        restores.push(applyIconMaterial(model, request.material, dispose ? (mesh) => {
          const cutter = mesh.userData[ICON_CUTTER_SOURCE] as number | undefined;
          return opacity * (cutter === undefined ? 1 : sources[cutter]!.opacity ?? 1);
        } : opacity));
      }
      const scene = buildIconScene(request, assembly);
      let certified: THREE.Box3 | undefined;
      const drawing = request.drawing;
      if (request.fit?.enabled && breps.length && (drawing?.visibleLines !== false || drawing.hiddenLines || drawing.outlineLines)) {
        const excluded = excludedIconLayers(request);
        const boundsKey = JSON.stringify([request.transform ?? null, excluded]);
        const cached = ICON_CERTIFIED_BOUNDS.get(key);
        if (cached?.key === boundsKey) certified = cached.bounds;
        else {
          assembly.updateWorldMatrix(true, true);
          certified = await certifiedEdgeBounds(breps, new Set(excluded), new Slices(signal));
          ICON_CERTIFIED_BOUNDS.set(key, { key: boundsKey, bounds: certified });
        }
      }
      if (request.fit?.enabled) await new Slices(signal).drain(scanIconModelBounds(request, assembly, key));
      const camera = buildIconCamera(request, iconRenderCameraPose(request, assembly, key, certified));
      const report = (stage: number) => publish(preparation + stage - 1);
      const result = request.format === "svg" ? await renderIconSvg(scene, camera, request, key, signal, breps, report) : await renderIconPng(scene, camera, request, key, options?.rasterPreview === true, signal, breps, report);
      signal?.throwIfAborted();
      const shaped = applyIconRenderShape(result, request.shape, request.width, request.height);
      publish(total);
      return shaped;
    } finally {
      for (const restore of restores.reverse()) restore();
    }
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
