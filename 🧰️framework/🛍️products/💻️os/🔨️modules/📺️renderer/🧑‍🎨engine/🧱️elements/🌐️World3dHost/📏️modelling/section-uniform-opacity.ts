import type { Mesh } from "@semio-tech/ui-react";

/** 🌫️ Reports a common scalar opacity only for visible sections with spatially uniform coverage. */
export function world3dUniformSectionOpacity(solids: readonly Mesh[]): number | null {
  let opacity: number | null = null;
  for (const solid of solids) {
    const materials = Array.isArray(solid.material) ? solid.material : [solid.material];
    for (const material of materials) {
      if (!material.visible) continue;
      if (material.alphaTest > 0 || material.alphaHash || ("transmission" in material && typeof material.transmission === "number" && material.transmission > 0)) return null;
      if (material.transparent && (("map" in material && material.map) || ("alphaMap" in material && material.alphaMap) || (material.vertexColors && solid.geometry.getAttribute("color")?.itemSize === 4))) return null;
      const value = material.transparent ? material.opacity : 1;
      if (!Number.isFinite(value) || value < 0 || value > 1 || (opacity !== null && opacity !== value)) return null;
      opacity = value;
    }
  }
  return opacity;
}
