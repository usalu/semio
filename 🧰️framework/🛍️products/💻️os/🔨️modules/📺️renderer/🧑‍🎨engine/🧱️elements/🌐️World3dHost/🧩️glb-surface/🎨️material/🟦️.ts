/** 🎨️ Readable glTF surfaces: which materials carry no authored appearance and take the theme's neutral surface, and the
 * image-based light a metal needs to show anything in a world that has no environment of its own.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | GLB surface}.
 */
import { Color, Mesh, MeshStandardMaterial, PMREMGenerator, type Object3D, type Texture, type WebGLRenderer } from "@semio-tech/ui-react";
import { worldLightingScene } from "../../🌤️view-environment/🏞️lighting-scenes/🟦️.ts";

const MAP_ROLES = ["map", "metalnessMap", "roughnessMap", "normalMap", "aoMap", "emissiveMap", "alphaMap"] as const;

const METAL_THRESHOLD = 0.5;

/** 🕳️ Whether a glTF material carries no authored appearance: the
 * {@link https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#default-material | specification's default factors},
 * opaque, untextured, unlit by itself and without vertex colours, in the default white or in the pure black that CAD
 * tools export for surfaces nobody painted. Any other colour, metalness, roughness, glow, blending or texture stays. */
export function worldGltfMaterialUnauthoredV1(material: MeshStandardMaterial): boolean {
  if (material.metalness !== 1 || material.roughness !== 1 || material.vertexColors) return false;
  if (material.transparent || material.opacity < 1 || material.alphaTest > 0) return false;
  if (MAP_ROLES.some((role) => material[role])) return false;
  if (material.emissive.r > 0 || material.emissive.g > 0 || material.emissive.b > 0) return false;
  if ((material as { transmission?: number }).transmission) return false;
  const { r, g, b } = material.color;
  return r === g && g === b && (r === 0 || r === 1);
}

/** 🩶️ The matte theme surface that stands in for an unauthored material, keeping its sidedness and shading. */
export function worldNeutralGltfMaterialV1(
  source: MeshStandardMaterial,
  style: { readonly meshColor: string; readonly emissive: string; readonly emissiveIntensity: number; readonly opacity: number },
): MeshStandardMaterial {
  return new MeshStandardMaterial({
    name: source.name,
    side: source.side,
    flatShading: source.flatShading,
    color: new Color(style.meshColor),
    emissive: new Color(style.emissive),
    emissiveIntensity: style.emissiveIntensity,
    metalness: 0,
    roughness: 1,
    transparent: style.opacity < 1,
    opacity: style.opacity,
    polygonOffset: true,
    polygonOffsetFactor: 1,
    polygonOffsetUnits: 1,
  });
}

/** 🥈️ The materials of a drawn GLB that are mostly metal and bring no environment map. */
export function worldMetalMaterialsV1(scene: Object3D): readonly MeshStandardMaterial[] {
  const metals = new Set<MeshStandardMaterial>();
  scene.traverse((child) => {
    if (!(child instanceof Mesh)) return;
    for (const material of Array.isArray(child.material) ? child.material : [child.material]) {
      if (material instanceof MeshStandardMaterial && material.metalness >= METAL_THRESHOLD && !material.envMap) metals.add(material);
    }
  });
  return [...metals];
}

const metalLights = new WeakMap<WebGLRenderer, Texture>();
const lentLights = new WeakSet<Texture>();

function worldMetalLight(gl: WebGLRenderer): Texture {
  let light = metalLights.get(gl);
  if (!light) {
    const generator = new PMREMGenerator(gl);
    const source = worldLightingScene("neutral");
    light = generator.fromScene(source.scene, 0.04).texture;
    source.dispose();
    generator.dispose();
    metalLights.set(gl, light);
    lentLights.add(light);
  }
  return light;
}

/** 💡️ Lends metals a neutral surrounding while the world has no environment, and withdraws it once the world has one. */
export function lightWorldMetalsV1(metals: readonly MeshStandardMaterial[], environment: Texture | null, gl: WebGLRenderer): void {
  for (const material of metals) {
    if (material.envMap && !lentLights.has(material.envMap)) continue;
    const light = environment ? null : worldMetalLight(gl);
    if (material.envMap === light) continue;
    material.envMap = light;
    material.needsUpdate = true;
  }
}
