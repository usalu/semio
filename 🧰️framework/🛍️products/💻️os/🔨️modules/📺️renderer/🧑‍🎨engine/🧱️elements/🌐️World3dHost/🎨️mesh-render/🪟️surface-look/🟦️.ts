/** 🪟️ How a shaded element surface looks: the depth offset that keeps its edges in front, the blended draw group of translucent vertex colours, its shadow flags and the hover and selection tint mixed over its material colour.
 *
 * 🧫️ Pinned by `🧪️tests/🧫️fixtures/🪟️surface-look.json`.
 */
import { BufferAttribute, BufferGeometry, Color, MeshStandardMaterial } from "@semio-tech/ui-react";
import { type MeshStyleKind, type MeshStylePalette } from "../🖌️mesh-style-palette/🟦️.ts";
import { WORLD_HEATMAP_TINT_SHARE } from "../🪟️glb-bounds-and-styling/🟦️.ts";

//#region 🔖️World3dHost
//#region 🕳️Depth
/** 🕳️ Material settings that push a surface back in depth, so its own edges win the depth test while every other surface still hides them.
 * @see https://threejs.org/docs/#api/en/materials/Material.polygonOffset */
export const WORLD_SURFACE_DEPTH_OFFSET = { polygonOffset: true, polygonOffsetFactor: 1, polygonOffsetUnits: 1 } as const;
//#endregion 🕳️Depth

//#region 🫧️Blending
/** 🫧️ Draw group of the triangles whose three corners are opaque. */
export const WORLD_OPAQUE_GROUP = 0;
/** 🫧️ Draw group of the triangles with a translucent corner. */
export const WORLD_BLENDED_GROUP = 1;

function triangleCount(geometry: BufferGeometry): number {
  return (geometry.index?.count ?? geometry.getAttribute("position").count) / 3;
}

/** 🫧️ Splits a surface with translucent vertex colours into runs of opaque and blended triangles, in place and in triangle order so picked face indexes keep their meaning; an opaque surface gets no groups. */
export function splitWorldBlendedGroups(geometry: BufferGeometry): void {
  const color = geometry.getAttribute("color") as BufferAttribute | undefined;
  if (!color || color.itemSize < 4) return;
  const index = geometry.index;
  const groups: { start: number; count: number; materialIndex: number }[] = [];
  let translucent = false;
  for (let corner = 0; corner < triangleCount(geometry) * 3; corner += 3) {
    let materialIndex = WORLD_OPAQUE_GROUP;
    for (let step = 0; step < 3; step += 1) {
      if (color.getW(index ? index.getX(corner + step) : corner + step) < 1) materialIndex = WORLD_BLENDED_GROUP;
    }
    translucent ||= materialIndex === WORLD_BLENDED_GROUP;
    const previous = groups.at(-1);
    if (previous?.materialIndex === materialIndex) previous.count += 3;
    else groups.push({ start: corner, count: 3, materialIndex });
  }
  if (!translucent) return;
  for (const group of groups) geometry.addGroup(group.start, group.count, group.materialIndex);
  geometry.userData.world3dBlended = true;
}

/** 🧬️ A copy of a material that compiles the same program: three's `clone` leaves the compile hooks behind. */
export function worldSurfaceCopy(material: MeshStandardMaterial): MeshStandardMaterial {
  const copy = material.clone();
  copy.onBeforeCompile = material.onBeforeCompile;
  copy.customProgramCacheKey = material.customProgramCacheKey;
  return copy;
}

/** 🫧️ The materials of a surface in draw group order: the one material, joined by its blended twin when the surface was split. */
export function worldGroupMaterials(geometry: BufferGeometry, material: MeshStandardMaterial): MeshStandardMaterial | MeshStandardMaterial[] {
  if (geometry.userData.world3dBlended !== true) return material;
  const blended = worldSurfaceCopy(material);
  blended.userData = material.userData;
  blended.transparent = true;
  blended.depthWrite = false;
  return [material, blended];
}
//#endregion 🫧️Blending

//#region 🌑️Shadows
/** 🌑️ Whether a surface blocks light: it does unless every triangle is blended. */
export function worldShadowCastsV1(geometry: BufferGeometry): boolean {
  return geometry.userData.world3dBlended !== true || geometry.groups.some((group) => group.materialIndex === WORLD_OPAQUE_GROUP);
}

type ShadowHook = (renderer: unknown, object: unknown, camera: unknown, shadowCamera: unknown, geometry: unknown, depthMaterial: { depthWrite: boolean }, group: unknown) => void;

const skipBlendedShadow: ShadowHook = (_renderer, _object, _camera, _shadowCamera, _geometry, depthMaterial, group) => {
  if ((group as { readonly materialIndex?: number } | null)?.materialIndex === WORLD_BLENDED_GROUP) depthMaterial.depthWrite = false;
};
const restoreShadowDepth: ShadowHook = (_renderer, _object, _camera, _shadowCamera, _geometry, depthMaterial) => {
  depthMaterial.depthWrite = true;
};

/** 🌑️ Hooks that leave the blended draw group out of the shadow map, so light passes through panes that share a mesh with opaque parts. */
export const WORLD_BLENDED_SHADOW_HOOKS = { onBeforeShadow: skipBlendedShadow, onAfterShadow: restoreShadowDepth };
//#endregion 🌑️Shadows

//#region 🎯️Tint
/** 🎯️ A linear RGB colour and the share of it mixed over the surface's own colour. */
export type WorldSurfaceTint = [number, number, number, number];

const TINTS: Partial<Record<MeshStyleKind, { readonly from: MeshStyleKind; readonly share: number }>> = {
  hovered: { from: "highlighted", share: 0.35 },
  highlighted: { from: "highlighted", share: 0.5 },
  selected: { from: "selected", share: 0.65 },
  celebrated: { from: "celebrated", share: 0.65 },
};

/** 🧑‍🎨️ How much of a state tint reaches a surface that shows its own authored material: enough to find it, little enough to judge the material. */
const AUTHORED_TINT_SHARE = 0.3;

/** 🖍️ How much of a guest tint covers the surface colour; the rest keeps the shading readable. */
const INSTANCE_TINT_SHARE = 0.85;

/** 🖍️ [`worldSurfaceTintV1`] of one instance: its guest tint while no chrome state styles it. */
export function worldInstanceTintV1(kind: MeshStyleKind, palette: MeshStylePalette, heatmap: boolean, tint: string | undefined, authored = false): WorldSurfaceTint {
  if (tint === undefined || kind !== "neutral") return worldSurfaceTintV1(kind, palette, heatmap, authored);
  const color = new Color(tint);
  return [color.r, color.g, color.b, INSTANCE_TINT_SHARE];
}

/** 🎯️ The tint of a style kind: hover, highlight and selection mix a theme colour over the material colour; a heatmap takes half as much so its values
 * stay readable, and an authored material takes [`AUTHORED_TINT_SHARE`] of it beside the selection outline. */
export function worldSurfaceTintV1(kind: MeshStyleKind, palette: MeshStylePalette, heatmap: boolean, authored = false): WorldSurfaceTint {
  const tint = TINTS[kind];
  if (!tint) return [0, 0, 0, 0];
  const color = new Color(palette[tint.from].meshColor);
  return [color.r, color.g, color.b, tint.share * (heatmap ? WORLD_HEATMAP_TINT_SHARE : 1) * (authored ? AUTHORED_TINT_SHARE : 1)];
}

const COLOR_FRAGMENT = "#include <color_fragment>";

/** 🎯️ Mixes `world3dTint` over a standard material's colour: one uniform per material, or one instanced attribute per drawn instance.
 * The uniform's value is `material.userData.world3dTint.value`, written in place. */
export function applyWorldSurfaceTint(material: MeshStandardMaterial, source: "uniform" | "instance"): MeshStandardMaterial {
  const compile = material.onBeforeCompile, cacheKey = material.customProgramCacheKey();
  const uniform = { value: [0, 0, 0, 0] as WorldSurfaceTint };
  const name = source === "uniform" ? "world3dTint" : "vWorld3dTint";
  material.userData.world3dTint = uniform;
  material.onBeforeCompile = (shader, renderer) => {
    compile.call(material, shader, renderer);
    if (source === "uniform") shader.uniforms.world3dTint = uniform;
    else shader.vertexShader = `attribute vec4 world3dTint;\nvarying vec4 vWorld3dTint;\n${shader.vertexShader.replace("#include <begin_vertex>", "#include <begin_vertex>\nvWorld3dTint = world3dTint;")}`;
    const declaration = source === "uniform" ? `uniform vec4 ${name};` : `varying vec4 ${name};`;
    shader.fragmentShader = `${declaration}\n${shader.fragmentShader.replace(COLOR_FRAGMENT, `${COLOR_FRAGMENT}\ndiffuseColor.rgb = mix( diffuseColor.rgb, ${name}.rgb, ${name}.a );`)}`;
  };
  material.customProgramCacheKey = () => `world-tint-${source}:${cacheKey}`;
  return material;
}
//#endregion 🎯️Tint
//#endregion 🔖️World3dHost
