/** 🧶️ One authored material record as a three.js material, in glTF's conventions: `MeshBasicMaterial` for unlit,
 * `MeshPhysicalMaterial` only where an extension needs it, `MeshStandardMaterial` otherwise.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | mesh-render}; compared with three.js's own `GLTFLoader` in `🧪️tests/🧶️surface-material`.
 */
import { DoubleSide, FrontSide, LineBasicMaterial, MeshBasicMaterial, MeshPhysicalMaterial, MeshStandardMaterial, PointsMaterial, type Material, type Texture } from "@semio-tech/ui-react";

/** 🧶️ The texture members of the core material. */
export const WORLD_CORE_TEXTURE_SLOTS = ["baseColorTexture", "metallicRoughnessTexture", "normalTexture", "occlusionTexture", "emissiveTexture"] as const;
/** 💎️ The texture members of the material extensions; only the physical model draws them. */
export const WORLD_EXTENSION_TEXTURE_SLOTS = ["clearcoatTexture", "clearcoatRoughnessTexture", "clearcoatNormalTexture", "sheenColorTexture", "sheenRoughnessTexture", "transmissionTexture", "thicknessTexture", "specularTexture", "specularColorTexture", "iridescenceTexture", "iridescenceThicknessTexture", "anisotropyTexture"] as const;
/** 🧩️ Every texture member a material record may name. */
export const WORLD_TEXTURE_SLOTS = [...WORLD_CORE_TEXTURE_SLOTS, ...WORLD_EXTENSION_TEXTURE_SLOTS] as const;
export type WorldTextureSlot = (typeof WORLD_TEXTURE_SLOTS)[number];

/** 🎚️ The material members a slot's texture drives and whether it holds sRGB colour. */
export const WORLD_TEXTURE_ROLES: Readonly<Record<WorldTextureSlot, readonly [readonly string[], boolean]>> = {
  baseColorTexture: [["map"], true],
  metallicRoughnessTexture: [["metalnessMap", "roughnessMap"], false],
  normalTexture: [["normalMap"], false],
  occlusionTexture: [["aoMap"], false],
  emissiveTexture: [["emissiveMap"], true],
  clearcoatTexture: [["clearcoatMap"], false],
  clearcoatRoughnessTexture: [["clearcoatRoughnessMap"], false],
  clearcoatNormalTexture: [["clearcoatNormalMap"], false],
  sheenColorTexture: [["sheenColorMap"], true],
  sheenRoughnessTexture: [["sheenRoughnessMap"], false],
  transmissionTexture: [["transmissionMap"], false],
  thicknessTexture: [["thicknessMap"], false],
  specularTexture: [["specularIntensityMap"], false],
  specularColorTexture: [["specularColorMap"], true],
  iridescenceTexture: [["iridescenceMap"], false],
  iridescenceThicknessTexture: [["iridescenceThicknessMap"], false],
  anisotropyTexture: [["anisotropyMap"], false],
};

/** 🚧️ The most texture maps one material binds; the rest of the 16 units serves light, transmission and shadows. */
export const WORLD_MATERIAL_MAP_LIMIT = 13;

type Source = Record<string, unknown>;

const clamped = (value: unknown, fallback: number, maximum: number, minimum: number): number => (typeof value === "number" && !Number.isNaN(value) ? Math.min(Math.max(value, minimum), maximum) : fallback);

/** 🗜️ A coefficient brought into its domain: a material value never costs the geometry it is painted on. */
const number = (source: Source, name: string, fallback: number, maximum = 1, minimum = 0): number => clamped(source[name], fallback, maximum, minimum);

const tuple = (value: unknown, fallback: readonly number[], maximum: number, minimum: number): number[] => {
  const items = Array.isArray(value) && value.length === fallback.length ? value : fallback;
  return fallback.map((own, at) => clamped(items[at], own, maximum, minimum));
};

/** 🔭️ `KHR_materials_ior`: 0 means total reflectance, drawn as a very large index so refraction stays finite; other values
 * below 1 are read as 1. */
const indexOfRefraction = (source: Source): number => (source.ior === 0 ? 1000 : number(source, "ior", 1.5, LARGE, 1));

const LARGE = 3.4028234663852886e38;

const color = (source: Source, name: string, fallback: readonly [number, number, number]): number[] => tuple(source[name], fallback, LARGE, 0);

/** 🗺️ The UV set a slot reads; a selector that names none reads set 0. */
export function worldTextureSet(coordinates: unknown, slot: string): number {
  const set = (coordinates as Record<string, unknown> | null | undefined)?.[slot];
  return typeof set === "number" && Number.isInteger(set) && set >= 0 && set <= 63 ? set : 0;
}

/** 🔬️ Whether a record uses anything only the physical model draws. */
export function worldMaterialNeedsPhysical(source: Source): boolean {
  const above = (name: string) => typeof source[name] === "number" && (source[name] as number) > 0;
  const off = (name: string, neutral: number) => typeof source[name] === "number" && source[name] !== neutral;
  const tinted = (name: string, neutral: number) => Array.isArray(source[name]) && (source[name] as unknown[]).some((channel) => channel !== neutral);
  return WORLD_EXTENSION_TEXTURE_SLOTS.some((slot) => typeof source[slot] === "string") || ["clearcoat", "transmission", "thickness", "iridescence", "anisotropy", "dispersion"].some(above) || off("ior", 1.5) || off("specular", 1) || tinted("specularColor", 1) || tinted("sheenColor", 0);
}

/** 🖍️ The triangle material of one record. */
export function worldSurfaceMaterial(name: string, source: Source, vertexColors: boolean): MeshStandardMaterial {
  const base = tuple(source.baseColor, [1, 1, 1, 1], 1, 0);
  const alpha = source.alphaMode === "MASK" || source.alphaMode === "BLEND" ? source.alphaMode : "OPAQUE";
  const shared = { name, vertexColors, opacity: alpha === "OPAQUE" ? 1 : base[3]!, transparent: alpha === "BLEND", alphaTest: alpha === "MASK" ? number(source, "alphaCutoff", 0.5, LARGE) : 0, depthWrite: alpha !== "BLEND", side: source.doubleSided === true ? DoubleSide : FrontSide };
  const coordinates = source.textureCoordinates as Record<string, unknown> | null | undefined;
  let material: MeshStandardMaterial | MeshPhysicalMaterial;
  if (source.unlit === true) {
    material = new MeshBasicMaterial(shared) as unknown as MeshStandardMaterial;
  } else {
    const physical = worldMaterialNeedsPhysical(source);
    const emissive = color(source, "emissive", [0, 0, 0]);
    const normalScale = tuple(Array.isArray(source.normalScale) ? source.normalScale : [source.normalScale, source.normalScale], [1, 1], LARGE, -LARGE);
    material = new (physical ? MeshPhysicalMaterial : MeshStandardMaterial)({ ...shared, metalness: number(source, "metallic", 1), roughness: number(source, "roughness", 1) });
    material.emissive.setRGB(emissive[0]!, emissive[1]!, emissive[2]!);
    material.emissiveIntensity = number(source, "emissiveStrength", 1, LARGE);
    material.normalScale.set(normalScale[0]!, normalScale[1]!);
    material.aoMapIntensity = number(source, "occlusionStrength", 1);
    if (physical) applyPhysical(material as MeshPhysicalMaterial, source);
  }
  material.color.setRGB(base[0]!, base[1]!, base[2]!);
  const extra = [...new Set(WORLD_TEXTURE_SLOTS.map((slot) => worldTextureSet(coordinates, slot)).filter((set) => set > 3))].sort((a, b) => a - b);
  if (extra.length) {
    material.onBeforeCompile = (shader) => {
      shader.vertexShader = extra.map((set) => `attribute vec2 uv${set};`).join("\n") + "\n" + shader.vertexShader;
    };
    material.customProgramCacheKey = () => `surface-uv:${extra.join(",")}`;
  }
  return material;
}

function applyPhysical(material: MeshPhysicalMaterial, source: Source): void {
  material.ior = indexOfRefraction(source);
  material.clearcoat = number(source, "clearcoat", 0);
  material.clearcoatRoughness = number(source, "clearcoatRoughness", 0);
  material.transmission = number(source, "transmission", 0);
  material.thickness = number(source, "thickness", 0, LARGE);
  material.attenuationDistance = source.attenuationDistance === undefined || source.attenuationDistance === null ? Infinity : number(source, "attenuationDistance", 1, LARGE);
  const attenuation = color(source, "attenuationColor", [1, 1, 1]);
  material.attenuationColor.setRGB(attenuation[0]!, attenuation[1]!, attenuation[2]!);
  material.specularIntensity = number(source, "specular", 1);
  const specular = color(source, "specularColor", [1, 1, 1]);
  material.specularColor.setRGB(specular[0]!, specular[1]!, specular[2]!);
  const sheen = color(source, "sheenColor", [0, 0, 0]);
  if (sheen.some((channel) => channel > 0)) {
    material.sheen = 1;
    material.sheenColor.setRGB(sheen[0]!, sheen[1]!, sheen[2]!);
    material.sheenRoughness = number(source, "sheenRoughness", 0);
  }
  material.iridescence = number(source, "iridescence", 0);
  material.iridescenceIOR = number(source, "iridescenceIor", 1.3, LARGE, 1);
  material.anisotropy = number(source, "anisotropy", 0);
  material.anisotropyRotation = number(source, "anisotropyRotation", 0, LARGE, -LARGE);
  material.dispersion = number(source, "dispersion", 0, LARGE);
  const clearcoatNormal = number(source, "clearcoatNormalScale", 1, LARGE, -LARGE);
  material.clearcoatNormalScale.set(clearcoatNormal, clearcoatNormal);
  material.iridescenceThicknessRange = [number(source, "iridescenceThicknessMinimum", 100, LARGE), number(source, "iridescenceThicknessMaximum", 400, LARGE)];
}

export const WORLD_STROKE_TEXTURE_SLOTS = ["baseColorTexture", "emissiveTexture"] as const;
type WorldStrokeTextureSlot = (typeof WORLD_STROKE_TEXTURE_SLOTS)[number];
const strokeTextures = new WeakMap<Material, Partial<Record<WorldStrokeTextureSlot, Texture>>>();

/** 🖼️ Binds a decoded stroke texture whose lifetime is held by the mesh appearance. */
export function bindWorldStrokeTexture(material: Material, slot: WorldTextureSlot, texture: Texture): void {
  if (slot !== "baseColorTexture" && slot !== "emissiveTexture") return;
  const textures = strokeTextures.get(material) ?? {};
  textures[slot] = texture;
  strokeTextures.set(material, textures);
  material.needsUpdate = true;
}

/** 〰️ The material of a `lines` or `points` body: authored base colour, alpha and emission. */
export function worldStrokeMaterial(name: string, source: Source, mode: "lines" | "points", vertexColors: boolean): Material {
  const base = tuple(source.baseColor, [1, 1, 1, 1], 1, 0);
  const alpha = source.alphaMode === "MASK" || source.alphaMode === "BLEND" ? source.alphaMode : "OPAQUE";
  const shared = { name, vertexColors, opacity: alpha === "OPAQUE" ? 1 : base[3]!, transparent: alpha === "BLEND", alphaTest: alpha === "MASK" ? number(source, "alphaCutoff", 0.5, LARGE) : 0, depthWrite: alpha !== "BLEND" };
  const material = mode === "lines" ? new LineBasicMaterial(shared) : new PointsMaterial({ ...shared, size: 4, sizeAttenuation: false });
  material.color.setRGB(base[0]!, base[1]!, base[2]!);
  const emissive = color(source, "emissive", [0, 0, 0]);
  const strength = number(source, "emissiveStrength", 1, LARGE);
  const emission = source.unlit !== true && strength > 0 && emissive.some(channel => channel > 0)
    ? material.color.clone().setRGB(emissive[0]!, emissive[1]!, emissive[2]!).multiplyScalar(strength)
    : null;
  material.onBeforeCompile = shader => {
    if (mode === "lines" && material.alphaTest > 0) shader.uniforms.alphaTest = { value: material.alphaTest };
    const textures = strokeTextures.get(material);
    const base = textures?.baseColorTexture;
    const glow = emission ? textures?.emissiveTexture : undefined;
    const applyEmission = emission !== null && (glow || source.emissiveTexture === undefined);
    const channels = new Set<number>();
    let vertexHead = "";
    let vertexBody = "";
    let fragmentHead = "";
    let fragmentBody = "";
    const sample = (texture: Texture, name: string) => {
      const channel = texture.channel;
      if (channel > 0 && !channels.has(channel)) {
        vertexHead += `#ifndef USE_UV${channel}\nattribute vec2 uv${channel};\n#endif\n`;
        channels.add(channel);
      }
      const coordinates = channel ? `uv${channel}` : "uv";
      const varying = `${name}Uv`;
      shader.uniforms[name] = { value: texture };
      if (texture.matrixAutoUpdate) texture.updateMatrix();
      shader.uniforms[`${name}Transform`] = { value: texture.matrix };
      vertexHead += `uniform mat3 ${name}Transform;\nvarying vec2 ${varying};\n`;
      vertexBody += `\n  ${varying} = (${name}Transform * vec3(${coordinates}, 1.0)).xy;`;
      fragmentHead += `uniform sampler2D ${name};\nvarying vec2 ${varying};\n`;
      return `texture2D(${name}, ${varying})`;
    };
    if (base) fragmentBody += `\n  diffuseColor *= ${sample(base, "worldStrokeBaseMap")};`;
    if (applyEmission) {
      shader.uniforms.worldStrokeEmissive = { value: emission };
      fragmentHead += "uniform vec3 worldStrokeEmissive;\n";
      const intensity = glow ? ` * ${sample(glow, "worldStrokeEmissiveMap")}.rgb` : "";
      fragmentBody += `\n  diffuseColor.rgb += worldStrokeEmissive${intensity};`;
    }
    if (vertexBody) shader.vertexShader = vertexHead + shader.vertexShader.replace("#include <color_vertex>", "#include <color_vertex>" + vertexBody);
    if (fragmentBody) shader.fragmentShader = fragmentHead + shader.fragmentShader.replace("#include <color_fragment>", "#include <color_fragment>" + fragmentBody);
  };
  material.customProgramCacheKey = () => {
    const textures = strokeTextures.get(material);
    const glow = emission ? textures?.emissiveTexture : undefined;
    const emissive = glow?.channel ?? (emission && source.emissiveTexture === undefined ? "factor" : "none");
    return `stroke:${textures?.baseColorTexture?.channel ?? "none"}:${emissive}`;
  };
  return material;
}
