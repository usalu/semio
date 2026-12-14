/** 🎨️ The scalar a FEM results window paints as contour colours. */
export type ContourScalar = "vonMises" | "principal1" | "principal2" | "principal3" | "maxShear" | "principalAngle";

/** 🎨️ Every selectable contour scalar, in the order the results panel offers them. */
export const contourScalars: readonly ContourScalar[] = ["vonMises", "principal1", "principal2", "principal3", "maxShear", "principalAngle"];

/** 🧭️ Admit one contour scalar from an external value. */
export function parseContourScalar(value: unknown): ContourScalar {
  if (typeof value !== "string" || !(contourScalars as readonly string[]).includes(value)) throw new TypeError("Unknown FEM contour scalar");
  return value as ContourScalar;
}
