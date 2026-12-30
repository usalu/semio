/** 🌫️ Normalizes authored per-instance alpha. */
export function worldInstanceOpacityV1(value: unknown): number {
  return typeof value === "number" && Number.isFinite(value) ? Math.min(1, Math.max(0, value)) : 1;
}

/** 🧱️ Keeps translucent instances separately sortable and pickable. */
export function worldInstanceOpacityRequiresNodeV1(value: unknown): boolean {
  return worldInstanceOpacityV1(value) < 1;
}

/** 🎨️ Applies instance alpha to an owned material without changing the source. */
export function applyWorldMaterialOpacityV1<T extends { opacity: number; transparent: boolean; depthWrite: boolean; needsUpdate: boolean }>(material: T, opacity: number): T {
  if (opacity === 1) return material;
  material.opacity *= opacity;
  if (material.opacity < 1) { material.transparent = true; material.depthWrite = false; }
  material.needsUpdate = true;
  return material;
}
