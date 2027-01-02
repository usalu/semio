import { world3dOpaqueDataTexture, world3dSectionTextureProofPending } from "./section-texture-alpha.ts";
import { worldHasUniformOpaqueFade } from "../🎨️mesh-render/🌫️instance-opacity/opaque-alpha.ts";
import { Material, NormalBlending, type InstancedMesh, type Mesh, type MeshStandardMaterial, type MeshBasicMaterial, type SkinnedMesh } from "three";

function scalarOpacity(source: Mesh, onPending?: () => void): number | null {
  if (!source || !source.visible || (source as SkinnedMesh).isSkinnedMesh || source.morphTargetInfluences?.length || Array.isArray(source.material)) return null;
  const material = source.material as MeshStandardMaterial | MeshBasicMaterial;
  const geometry = source.geometry;
  const count = geometry.index?.count ?? geometry.getAttribute("position")?.count;
  if (count === undefined || count === 0 || geometry.drawRange.start !== 0 || geometry.drawRange.count < count) return null;
  if ((material.type !== "MeshStandardMaterial" && material.type !== "MeshBasicMaterial") || !material.visible || !material.colorWrite || !material.depthTest || material.stencilWrite || material.blending !== NormalBlending || material.alphaTest !== 0 || material.alphaHash || material.alphaToCoverage || material.premultipliedAlpha) return null;
  if (!Number.isFinite(material.opacity) || material.opacity < 0 || material.opacity > 1 || (!material.transparent && material.opacity !== 1)) return null;
  if (!worldHasUniformOpaqueFade(material)) {
    if (material.vertexColors || geometry.getAttribute("color") || material.alphaMap || material.onBeforeCompile !== Material.prototype.onBeforeCompile) return null;
    if (material.map && !world3dOpaqueDataTexture(material.map)) {
      if (world3dSectionTextureProofPending(material.map)) onPending?.();
      return null;
    }
  }
  return material.transparent ? material.opacity : 1;
}


/** ✂️ Identifies scalar opacity for one non-instanced undeformed source. */
export function world3dSectionSourceOpacity(source: Mesh, onPending?: () => void): number | null {
  return (source as InstancedMesh).isInstancedMesh ? null : scalarOpacity(source, onPending);
}

/** ✂️ Identifies scalar opacity for an instanced source with finite, non-reflected, well-conditioned affine transforms. */
export function world3dSectionInstancedOpacity(source: InstancedMesh, onPending?: () => void): number | null {
  if (!source.isInstancedMesh || source.morphTexture || !Number.isSafeInteger(source.count) || source.count <= 0) return null;
  const attribute = source.instanceMatrix;
  if (!(attribute.array instanceof Float32Array) || attribute.itemSize !== 16 || attribute.normalized || attribute.meshPerAttribute !== 1 || source.count > attribute.count || source.count * 16 > attribute.array.length) return null;
  const alpha = scalarOpacity(source, onPending);
  if (alpha === null) return null;
  const values = attribute.array;
  for (let instance = 0; instance < source.count; instance++) {
    const offset = instance * 16;
    for (let i = 0; i < 16; i++) if (!Number.isFinite(values[offset + i])) return null;
    if (values[offset + 3] !== 0 || values[offset + 7] !== 0 || values[offset + 11] !== 0 || values[offset + 15] !== 1) return null;
    const [a, b, c, d, e, f, g, h, i] = [values[offset], values[offset + 1], values[offset + 2], values[offset + 4], values[offset + 5], values[offset + 6], values[offset + 8], values[offset + 9], values[offset + 10]];
    const determinant = a * (e * i - f * h) - d * (b * i - c * h) + g * (b * f - c * e);
    const scale = Math.max(Math.hypot(a, b, c), Math.hypot(d, e, f), Math.hypot(g, h, i));
    if (!Number.isFinite(determinant) || scale < 1e-12 || scale > 1e12 || determinant <= 1e-8 * scale ** 3) return null;
  }
  return alpha;
}
