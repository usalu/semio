/** 🌊️ The water is painted by the terrain's own material: a fragment of the ground at or below the level takes the water colour. No second surface exists, so nothing has to be told apart in the depth buffer, and moving the level only writes one number. */

export const TERRAIN_DRY = -1e30;

const COLOUR = "#1f7fd6";
const OPACITY = 0.7;

const linear = (channel: number): number => channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
const [red, green, blue] = [1, 3, 5].map((start) => linear(Number.parseInt(COLOUR.slice(start, start + 2), 16) / 255).toFixed(4));

export type TerrainWaterShader = { uniforms: Record<string, { value: unknown }>; vertexShader: string; fragmentShader: string };

/** 🧪️ Adds the level test to a three.js mesh shader; the height is the vertex z of the drawn triangles, exaggeration included. */
export function floodTerrainShader(shader: TerrainWaterShader, level: { value: number }): void {
  shader.uniforms.terrainWater = level;
  shader.vertexShader = `varying float vTerrainHeight;\n${shader.vertexShader.replace("#include <begin_vertex>", "#include <begin_vertex>\nvTerrainHeight = position.z;")}`;
  shader.fragmentShader = `uniform float terrainWater;\nvarying float vTerrainHeight;\n${shader.fragmentShader.replace("#include <opaque_fragment>", `#include <opaque_fragment>\nif (vTerrainHeight <= terrainWater) gl_FragColor.rgb = mix(gl_FragColor.rgb, vec3(${red}, ${green}, ${blue}), ${OPACITY});`)}`;
}

export function floodTerrainMaterial(material: { onBeforeCompile: unknown; customProgramCacheKey: () => string }, level: { value: number }): void {
  material.onBeforeCompile = (shader: TerrainWaterShader) => floodTerrainShader(shader, level);
  material.customProgramCacheKey = () => "terrain-water";
}
