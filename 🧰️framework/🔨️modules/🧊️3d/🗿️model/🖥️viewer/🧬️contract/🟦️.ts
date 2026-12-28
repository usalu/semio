/** 🧬️ The owned contract of the model viewer: GPU-ready scene buffers, the per-frame draw list and the render backend interface that WebGL2, a software rasteriser and any later backend (WebGPU) implement. Domain-neutral, engine-neutral, no runtime dependency.
 * @see ../../🧬️schema/🟦️.ts */
import type { Issue, ModelDocument, Operation, PrimitiveSolid, Slug, Text } from "../../🧬️schema/🟦️.ts";
import type { PoseSelector } from "../../🦴️mechanism/🟦️.ts";
import type { V3 } from "../../🧮️math/🟦️.ts";

/** 📦️ Axis-aligned bounds. */
export type Bounds = { min: V3; max: V3 };
/** 🧊️ Floats per interleaved vertex: position(3), normal(3), colour rgba(4). */
export const VERTEX_STRIDE = 10;
/** 🦴️ Floats per skinning vertex: four joint indices, four weights. */
export const SKIN_STRIDE = 8;
/** 🎨️ Floats per material slot: base rgba(4), emissive rgb(3), unlit, metallic, roughness, doubleSided, blend. */
export const MATERIAL_STRIDE = 12;

/** 🔺️ One drawable range of the shared buffers, instanced once per node that references its mesh. */
export type ScenePrimitive = {
  readonly index: number;
  readonly node: Slug;
  readonly nodeIndex: number;
  readonly mesh: Slug;
  readonly primitive: number;
  readonly mode: "triangles" | "lines";
  readonly material: Slug;
  readonly materialIndex: number;
  readonly skin: number;
  readonly vertexStart: number;
  readonly vertexCount: number;
  readonly indexStart: number;
  readonly indexCount: number;
  readonly bounds: Bounds;
  readonly tags: readonly Slug[];
  readonly solids: readonly PrimitiveSolid[];
  readonly scenes: readonly number[];
};
/** 🎞️ One model scene of the prepared document: its mesh-carrying nodes as indices into `Scene.nodeIds` (an implicit scene holds every node that carries a mesh). */
export type SceneSet = { readonly id: Slug; readonly title: Text; readonly nodes: ReadonlySet<number> };
/** 👁️ Whether a primitive belongs to the scene `sceneIndex` (`-1`: every scene). */
export const inScene = (primitive: Pick<ScenePrimitive, "scenes">, sceneIndex: number): boolean => sceneIndex < 0 || primitive.scenes.includes(sceneIndex);
/** 🪢️ A skin: joint node indices and inverse bind matrices; `paletteOffset` is its first row in the joint palette. */
export type SceneSkin = { readonly id: Slug; readonly jointNodes: Int32Array; readonly inverseBind: Float32Array; readonly paletteOffset: number };
/** 🌈️ A material of the document with its source values. */
export type SceneMaterial = { readonly id: Slug; readonly baseColor: V4; readonly emissive: readonly [number, number, number]; readonly metallic: number; readonly roughness: number; readonly unlit: boolean; readonly doubleSided: boolean; readonly blend: boolean };
/** 📐️ Four numbers. */
export type V4 = readonly [number, number, number, number];

/** 🧱️ A resolved document prepared for drawing: shared interleaved vertices, global indices, primitives, skins, variants. Immutable after creation. */
export type Scene = {
  readonly document: ModelDocument;
  readonly nodeIds: readonly Slug[];
  readonly nodeIndex: ReadonlyMap<Slug, number>;
  readonly materials: readonly SceneMaterial[];
  readonly materialIndex: ReadonlyMap<Slug, number>;
  readonly variants: ReadonlyMap<Slug, Int32Array>;
  readonly vertices: Float32Array;
  readonly skinning: Float32Array | null;
  readonly indices: Uint32Array;
  readonly primitives: readonly ScenePrimitive[];
  readonly skins: readonly SceneSkin[];
  readonly jointCount: number;
  readonly scenes: readonly SceneSet[];
};

/** 🎬️ One entry of the draw list. `pass`: 0 opaque triangles, 1 blended triangles back to front, 2 lines. `matrixOffset` indexes `Frame.matrices`; skinned draws point at the trailing identity. `paletteOffset` is the first palette row of the skin, `-1` when rigid. `indexCount` (optional) draws only the first indices of the primitive, so a dynamic primitive reserved at capacity can be drawn at its current length. */
export type Draw = { primitive: number; matrixOffset: number; material: number; paletteOffset: number; pass: 0 | 1 | 2; depth: number; indexCount?: number };
/** 💡️ Light in world space: direction towards the light, colour, hemisphere ambient. With `shadows` the sun casts shadows through the depth map of `sun` and the sky is dimmed where the depth map of `overhead` finds something above (both world to clip space, column-major, see {@link SHADOW}). */
export type Light = { direction: Float32Array; color: Float32Array; sky: Float32Array; ground: Float32Array; shadows: boolean; sun: Float32Array; overhead: Float32Array };
/** 🌒️ The shadow rule every backend follows. The sun map is looked up `sunOffsetTexels` texels off the surface along its normal with `bias` of depth, filtered over 3×3 texels. The sky is looked up `skyOffsetM` metres off the surface, `skyRadiusM` around it (`skyTaps`, units of that radius); where all of it is covered the hemisphere light falls to `skyFloor`, so soffits, the ground under a cantilever and the foot of an eave darken. */
export const SHADOW = {
  bias: 0.0006,
  sunOffsetTexels: 1.6,
  skyOffsetM: 0.25,
  skyRadiusM: 0.7,
  skyFloor: 0.5,
  skyTaps: [[0, 0], [0.5, 0], [-0.5, 0], [0, 0.5], [0, -0.5], [0.7, 0.7], [-0.7, 0.7], [0.7, -0.7], [-0.7, -0.7], [1, 0], [-1, 0], [0, 1], [0, -1]],
} as const;
/** 🎞️ Everything a backend needs to draw one picture; reused across frames. */
export type Frame = {
  view: Float32Array;
  projection: Float32Array;
  viewProjection: Float32Array;
  eye: Float32Array;
  matrices: Float32Array;
  palette: Float32Array;
  materials: Float32Array;
  materialMap: Int32Array;
  draws: Draw[];
  drawCount: number;
  light: Light;
  issues: Issue[];
  sceneIndex: number;
};

/** 🖌️ Appearance of one render: straight (non-premultiplied) sRGB background rgba. */
export type RenderStyle = { readonly background: V4 };
/** 🔌️ Backend state changes the controller reports. */
export type BackendStatus = "ready" | "lost" | "restored";

/** 🖥️ A render backend: upload a scene once, render frames, read pixels back. `readPixels` returns RGBA bytes, top row first, in device pixels. */
export interface RenderBackend {
  readonly kind: string;
  load(scene: Scene): void;
  resize(cssWidth: number, cssHeight: number, pixelRatio: number): void;
  render(frame: Frame, style: RenderStyle, operation?: Operation): void;
  /** 🔁️ Re-uploads `vertexCount` vertices from `vertexStart` of the loaded scene's (mutated) `vertices` and `skinning`; backends that read the scene directly may ignore it. */
  updateVertices?(vertexStart: number, vertexCount: number): void;
  readPixels(): Uint8ClampedArray;
  dispose(): void;
}

/** 🎛️ The pose half of a frame request: a pose id, a clip at a time, or the rest pose. */
export type FramePose = PoseSelector;
