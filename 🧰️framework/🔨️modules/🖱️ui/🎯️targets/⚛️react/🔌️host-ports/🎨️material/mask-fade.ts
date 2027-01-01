import type { Material } from "three";

/** 🎭️ Post-cutout opacity applied after an opaque mask has classified the surface. */
export const iconMaskFade = new WeakMap<Material, number>();
