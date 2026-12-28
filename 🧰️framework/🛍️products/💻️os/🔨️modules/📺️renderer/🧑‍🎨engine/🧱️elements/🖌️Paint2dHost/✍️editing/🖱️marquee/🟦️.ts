/** 🖱️ What releasing a rectangle or ellipse marquee asks for, and whether a refused selection only met a newer source. */
export const MARQUEE_CLICK_SLOP_PX_V1 = 3;

export function marqueeReleaseV1(start: readonly number[], end: readonly number[], zoom: number, mode: "replace" | "add" | "subtract" | "intersect", selected: boolean): "select" | "deselect" | "ignore" {
  if (Math.hypot(end[0]! - start[0]!, end[1]! - start[1]!) * zoom > MARQUEE_CLICK_SLOP_PX_V1) return "select";
  return mode === "replace" && selected ? "deselect" : "ignore";
}

export const staleSelectionSourceV1 = (result: unknown): boolean => (JSON.stringify(result) ?? "").includes("raster-selection-source-changed");
