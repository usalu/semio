/** 🦵️ Extends Three's skin shader with all ordered glTF influence sets in a vertex texture. */
import { DataArrayTexture, DataTexture, FloatType, type Material } from "@semio-tech/ui-react";
import type { WorldSkinInfluences } from "../🦴️pose/🦵️influences/🟦️.ts";

/** 🚧️ The complete skin cannot fit into the device’s texture address space. */
export class WorldSkinTextureLimit extends RangeError {}

/** 🧬️ Packs four indices and four weights per vertex set, without consuming vertex attributes. */
export function createWorldSkinTexture(influences: WorldSkinInfluences, maxTextureSize: number, maxArrayLayers: number | (() => number) = 1) {
  const { stride, joints, weights } = influences;
  if (!Number.isInteger(stride) || stride < 4 || stride % 4 || joints.length !== weights.length || joints.length % stride || !Number.isInteger(maxTextureSize) || maxTextureSize < 1) throw new Error("invalid extended skin layout");
  const sets = stride / 4;
  const texels = joints.length / 2;
  const width = Math.min(maxTextureSize, Math.max(1, Math.ceil(Math.sqrt(texels))));
  const rows = Math.max(1, Math.ceil(texels / width));
  const layers = Math.ceil(rows / maxTextureSize);
  const availableLayers = layers === 1 ? 1 : typeof maxArrayLayers === "function" ? maxArrayLayers() : maxArrayLayers;
  if (!Number.isInteger(availableLayers) || layers > availableLayers || texels > 0x7fff_ffff) throw new WorldSkinTextureLimit("skin influence data exceeds the renderer texture limit");
  const height = Math.ceil(rows / layers);
  let data: Float32Array<ArrayBuffer>;
  try {
    data = new Float32Array(width * height * layers * 4);
  } catch (error) {
    if (!(error instanceof RangeError)) throw error;
    throw new WorldSkinTextureLimit("skin influence data could not be allocated", { cause: error });
  }
  for (let at = 0; at < joints.length; at += 4) {
    const offset = at * 2;
    for (let slot = 0; slot < 4; slot++) {
      data[offset + slot] = joints[at + slot]!;
      data[offset + 4 + slot] = weights[at + slot]!;
    }
  }
  const layered = layers > 1;
  const texture = layered ? new DataArrayTexture(data, width, height, layers) : new DataTexture(data, width, height);
  texture.type = FloatType;
  texture.needsUpdate = true;
  return { texture, sets, layered, dispose: () => texture.dispose() };
}

const SKIN_PARS = `#include <skinning_pars_vertex>
#ifdef USE_SKINNING
uniform highp sampler2D worldSkinTexture;
uniform int worldSkinSets;
vec4 worldSkinTexel(int index) {
  int width = textureSize(worldSkinTexture, 0).x;
  return texelFetch(worldSkinTexture, ivec2(index % width, index / width), 0);
}
#endif`;
const ARRAY_SKIN_PARS = `#include <skinning_pars_vertex>
#ifdef USE_SKINNING
uniform highp sampler2DArray worldSkinTexture;
uniform int worldSkinSets;
vec4 worldSkinTexel(int index) {
  ivec3 size = textureSize(worldSkinTexture, 0);
  int row = index / size.x;
  return texelFetch(worldSkinTexture, ivec3(index % size.x, row % size.y, row / size.y), 0);
}
#endif`;
const SKIN_BASE = `#ifdef USE_SKINNING
mat4 worldSkinMatrix = mat4(0.0);
for (int set = 0; set < worldSkinSets; set++) {
  int at = (gl_VertexID * worldSkinSets + set) * 2;
  vec4 joints = worldSkinTexel(at);
  vec4 weights = worldSkinTexel(at + 1);
  for (int slot = 0; slot < 4; slot++) {
    if (weights[slot] > 0.0) worldSkinMatrix += weights[slot] * getBoneMatrix(joints[slot]);
  }
}
#endif`;
const SKIN_NORMAL = `#ifdef USE_SKINNING
mat4 skinMatrix = bindMatrixInverse * worldSkinMatrix * bindMatrix;
objectNormal = vec4(skinMatrix * vec4(objectNormal, 0.0)).xyz;
#ifdef USE_TANGENT
objectTangent = vec4(skinMatrix * vec4(objectTangent, 0.0)).xyz;
#endif
#endif`;
const SKIN_VERTEX = `#ifdef USE_SKINNING
transformed = (bindMatrixInverse * worldSkinMatrix * bindMatrix * vec4(transformed, 1.0)).xyz;
#endif`;

const MATERIAL_OWN = new Set(["id", "uuid", "version", "_listeners", "onBeforeCompile", "customProgramCacheKey", "onBeforeRender", "onBuild"]);

/** 🎨️ Isolates per-geometry uniforms while sharing the same compiled program across equivalent materials. */
export function createWorldSkinMaterial(source: Material, skin: ReturnType<typeof createWorldSkinTexture>) {
  const material = source.clone();
  const skinPars = skin.layered ? ARRAY_SKIN_PARS : SKIN_PARS;
  let version = source.version;
  const from = source as unknown as Record<string, unknown>;
  const to = material as unknown as Record<string, unknown>;
  const properties = () => Object.keys(from).filter(key => !MATERIAL_OWN.has(key));
  let fields = properties();
  material.onBeforeCompile = (shader, renderer) => {
    source.onBeforeCompile.call(source, shader, renderer);
    shader.uniforms.worldSkinTexture = { value: skin.texture };
    shader.uniforms.worldSkinSets = { value: skin.sets };
    if (shader.vertexShader.includes("#include <skinning_pars_vertex>")) {
      shader.vertexShader = shader.vertexShader.replace("#include <skinning_pars_vertex>", skinPars).replace("#include <skinbase_vertex>", SKIN_BASE).replace("#include <skinnormal_vertex>", SKIN_NORMAL).replace("#include <skinning_vertex>", SKIN_VERTEX);
    } else {
      shader.vertexShader = shader.vertexShader.replace("#include <morphtarget_pars_vertex>", `#include <morphtarget_pars_vertex>\n${skinPars}`).replace("#include <morphtarget_vertex>", `#include <morphtarget_vertex>\n${SKIN_BASE}\n${SKIN_VERTEX}`);
    }
  };
  material.customProgramCacheKey = () => source.customProgramCacheKey.call(source) + (skin.layered ? "|world-skin-array-v1" : "|world-skin-texture-v1");
  material.onBeforeRender = (...args) => source.onBeforeRender.apply(source, args);
  const sync = () => {
    if (version !== source.version) {
      version = source.version;
      fields = properties();
      material.needsUpdate = true;
    }
    for (const key of fields) if (to[key] !== from[key]) to[key] = from[key];
  };
  sync();
  return { material, sync, dispose: () => material.dispose() };
}
