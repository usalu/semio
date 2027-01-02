/** ☀️ Light rig, ground datum and shadow camera of a world scene, derived from its environment record and bounds.
 *
 * 🎨️ Intensities are calibrated for no tone mapping: a face lit straight on shows its authored colour, never more
 * ({@link https://threejs.org/docs/#api/en/constants/Renderer | three.js tone mapping}).
 */
import { sunPositionFromAzimuthElevation } from "@semio-tech/ui-react";
import type { WorldEnvironmentRecord, WorldInstanceRecord, WorldMeshRecord } from "../🔭️scene-schema/🟦️.ts";
import { worldFitBoundsV1, type WorldBoundsV1 } from "../🔍️view-fit/🟦️.ts";

type Vec3 = [number, number, number];

/** 🎨️ `THREE.NoToneMapping`. */
export const WORLD3D_TONE_MAPPING_NONE = 0;

export type World3dDirectionalV1 = { readonly direction: Vec3; readonly color: string; readonly intensity: number };
export type World3dLightRigV1 = {
  readonly ambient: { readonly color: string; readonly intensity: number };
  readonly hemisphere: { readonly sky: string; readonly ground: string; readonly intensity: number };
  readonly key: World3dDirectionalV1 | null;
  readonly fills: readonly World3dDirectionalV1[];
  readonly shadow: { readonly enabled: boolean; readonly opacity: number; readonly radius: number };
};

const DEFAULT_SUN = { azimuth: -35, elevation: 55, intensity: 0.85 };

const directionOf = (azimuth: number, elevation: number): Vec3 => sunPositionFromAzimuthElevation(azimuth, elevation, 1);

const fill = (azimuth: number, elevation: number, share: number): World3dDirectionalV1 => ({ direction: directionOf(azimuth, elevation), color: "#ffffff", intensity: share * Math.PI });

/** 💡️ The lights of a world: the scene's sun when enabled, else a soft default key; a sun below the horizon casts nothing. */
export function world3dLightRigV1(environment: WorldEnvironmentRecord | null | undefined): World3dLightRigV1 {
  const sun = environment?.sun;
  const sunny = sun?.enabled === true;
  const azimuth = sunny ? (sun.azimuth ?? 45) : DEFAULT_SUN.azimuth;
  const elevation = sunny ? (sun.elevation ?? 35) : DEFAULT_SUN.elevation;
  const up = elevation > 0;
  const strength = sunny ? Math.max(0, sun.intensity ?? DEFAULT_SUN.intensity) / DEFAULT_SUN.intensity : 1;
  const softness = Math.min(1, Math.max(0, environment?.shadow?.softness ?? (sunny ? 0.35 : 0.75)));
  const opacity = Math.min(1, Math.max(0, environment?.shadow?.opacity ?? (sunny ? 0.28 : 0.16)));
  return {
    ambient: { color: environment?.ambient?.color ?? "#ffffff", intensity: environment?.ambient?.intensity ?? 0.3 * Math.PI },
    hemisphere: { sky: "#ffffff", ground: "#9aa0ab", intensity: 0.2 * Math.PI },
    key: up ? { direction: directionOf(azimuth, elevation), color: (sunny && sun.color) || "#ffffff", intensity: (sunny ? 0.5 : 0.45) * strength * Math.PI } : null,
    fills: sunny ? [] : [fill(DEFAULT_SUN.azimuth + 180, 20, 0.15), fill(DEFAULT_SUN.azimuth + 90, 10, 0.08)],
    shadow: { enabled: up && environment?.shadow?.enabled !== false, opacity, radius: 1 + softness * 7 },
  };
}

const UNKNOWN_EXTENT = 10;

/** 📦️ The box around everything drawn; a mesh whose vertices the host does not hold widens it around its place. */
export function world3dSceneBoundsV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[]): WorldBoundsV1 | null {
  const bounds = worldFitBoundsV1(instances, meshes, null);
  const known = new Set(meshes.filter((mesh) => mesh.data?.positions.length).map((mesh) => mesh.id));
  if (!bounds || instances.every((instance) => instance.provisional || (instance.meshId !== undefined && known.has(instance.meshId)))) return bounds;
  return [bounds[0].map((value) => value - UNKNOWN_EXTENT) as Vec3, bounds[1].map((value) => value + UNKNOWN_EXTENT) as Vec3];
}

/** 🧱️ Whether anything drawn has a surface: points and wires cast no shadow and need no ground. */
export function world3dSceneCastsV1(instances: readonly WorldInstanceRecord[], meshes: readonly WorldMeshRecord[]): boolean {
  const solid = new Set(meshes.filter((mesh) => mesh.url || mesh.kind || mesh.data?.indices.length).map((mesh) => mesh.id));
  return instances.some((instance) => !instance.provisional && instance.meshId !== undefined && solid.has(instance.meshId));
}

/** 🌍️ Height of the grid and the shadow ground: the world origin when the scene crosses it, else the scene's lowest point. */
export function world3dGroundDatumV1(bounds: WorldBoundsV1 | null): number {
  if (!bounds) return 0;
  return bounds[0][2] <= 0 && bounds[1][2] >= 0 ? 0 : bounds[0][2];
}

export type World3dShadowFrustumV1 = {
  readonly position: Vec3;
  readonly target: Vec3;
  readonly up: Vec3;
  readonly left: number;
  readonly right: number;
  readonly bottom: number;
  readonly top: number;
  readonly near: number;
  readonly far: number;
  readonly ground: { readonly center: Vec3; readonly size: [number, number] };
};

const dot = (a: Vec3, b: Vec3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: Vec3, b: Vec3): Vec3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: Vec3): Vec3 => {
  const length = Math.hypot(...a) || 1;
  return [a[0] / length, a[1] / length, a[2] / length];
};
const LOWEST_SLOPE = Math.sin((5 * Math.PI) / 180);

/** 🔦️ The tightest orthographic light camera that holds every caster of `bounds` and its shadow on the ground at `datum`, for a unit vector towards the light. */
export function world3dShadowFrustumV1(bounds: WorldBoundsV1, direction: Vec3, datum: number): World3dShadowFrustumV1 {
  const [low, high] = bounds;
  const target: Vec3 = [(low[0] + high[0]) / 2, (low[1] + high[1]) / 2, (low[2] + high[2]) / 2];
  const radius = Math.max(1, Math.hypot(high[0] - low[0], high[1] - low[1], high[2] - low[2]) / 2);
  const distance = 2 * radius + 1;
  const up: Vec3 = Math.abs(direction[2]) > 0.99 ? [0, 1, 0] : [0, 0, 1];
  const right = unit(cross(up, direction));
  const above = cross(direction, right);
  const margin = 0.02 * radius;
  const extent = [Infinity, -Infinity, Infinity, -Infinity, Infinity, -Infinity];
  const floor = [low[0], high[0], low[1], high[1]];
  const take = (at: number, value: number) => {
    extent[at] = Math.min(extent[at]!, value);
    extent[at + 1] = Math.max(extent[at + 1]!, value);
  };
  for (let bit = 0; bit < 8; bit += 1) {
    const corner: Vec3 = [bit & 1 ? high[0] : low[0], bit & 2 ? high[1] : low[1], bit & 4 ? high[2] : low[2]];
    const offset: Vec3 = [corner[0] - target[0], corner[1] - target[1], corner[2] - target[2]];
    take(0, dot(offset, right));
    take(2, dot(offset, above));
    const depth = distance - dot(offset, direction);
    take(4, depth);
    const travel = Math.max(0, corner[2] - datum) / Math.max(direction[2], LOWEST_SLOPE);
    take(4, depth + travel);
    const x = corner[0] - direction[0] * travel;
    const y = corner[1] - direction[1] * travel;
    floor[0] = Math.min(floor[0]!, x);
    floor[1] = Math.max(floor[1]!, x);
    floor[2] = Math.min(floor[2]!, y);
    floor[3] = Math.max(floor[3]!, y);
  }
  return {
    position: [target[0] + direction[0] * distance, target[1] + direction[1] * distance, target[2] + direction[2] * distance],
    target,
    up,
    left: extent[0]! - margin,
    right: extent[1]! + margin,
    bottom: extent[2]! - margin,
    top: extent[3]! + margin,
    near: Math.max(0.1, extent[4]! - margin),
    far: extent[5]! + margin,
    ground: {
      center: [(floor[0]! + floor[1]!) / 2, (floor[2]! + floor[3]!) / 2, datum - radius * 1e-3],
      size: [floor[1]! - floor[0]! + radius / 2, floor[3]! - floor[2]! + radius / 2],
    },
  };
}

type Placed = { readonly position: { set(x: number, y: number, z: number): unknown }; updateMatrixWorld(force?: boolean): void };
/** 🔦️ What a three.js directional light offers to a fit. */
export type World3dShadowLightV1 = Placed & {
  readonly target: Placed;
  readonly shadow: {
    readonly camera: { readonly up: { set(x: number, y: number, z: number): unknown }; left: number; right: number; bottom: number; top: number; near: number; far: number; updateProjectionMatrix(): void };
    readonly mapSize: { x: number; set(x: number, y: number): unknown };
    map: { dispose(): void } | null;
    radius: number;
    intensity: number;
    bias: number;
    normalBias: number;
    needsUpdate: boolean;
  };
};

/** 🎬️ Writes a frustum onto a three.js directional light, dropping a shadow map of another size. */
export function applyWorld3dShadowFrustumV1(light: World3dShadowLightV1, frustum: World3dShadowFrustumV1, shadow: { readonly mapSize: number; readonly radius: number; readonly opacity: number }): void {
  light.position.set(...frustum.position);
  light.target.position.set(...frustum.target);
  light.target.updateMatrixWorld(true);
  light.updateMatrixWorld(true);
  const { camera, mapSize } = light.shadow;
  camera.up.set(...frustum.up);
  Object.assign(camera, { left: frustum.left, right: frustum.right, bottom: frustum.bottom, top: frustum.top, near: frustum.near, far: frustum.far });
  camera.updateProjectionMatrix();
  if (mapSize.x !== shadow.mapSize) {
    mapSize.set(shadow.mapSize, shadow.mapSize);
    light.shadow.map?.dispose();
    light.shadow.map = null;
  }
  light.shadow.radius = shadow.radius;
  light.shadow.intensity = shadow.opacity;
  light.shadow.bias = -0.0005;
  light.shadow.normalBias = (2 * (frustum.right - frustum.left)) / shadow.mapSize;
  light.shadow.needsUpdate = true;
}
