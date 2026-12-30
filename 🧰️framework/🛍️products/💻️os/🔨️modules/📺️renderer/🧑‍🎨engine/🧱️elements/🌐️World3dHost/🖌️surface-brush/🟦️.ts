/** 🖌️ The surface brush of a World3d pane: the utility it answers to, the actions it sends and what it says when it cannot place. */
import type { WorldMarkerSurfaceHitV1 } from "../🧱️instance-layers/🌪️vortex-markers/🧲️surface-drag/🟦️.ts";

export const WORLD_SURFACE_BRUSH_UTILITY_V1 = "surfaceBrush";

export const WORLD_SURFACE_BRUSH_LABELS_V1 = {
  noSurface: { en: "No surface under the pointer. Point at a part to place.", de: "Unter dem Zeiger liegt keine Fläche. Zum Platzieren auf ein Bauteil zeigen." },
  notReady: { en: "The view is not ready yet. Try again in a moment.", de: "Die Ansicht ist noch nicht bereit. Bitte gleich erneut versuchen." },
  failed: { en: "Could not place on the surface", de: "Platzieren auf der Fläche nicht möglich" },
  cancelled: { en: "Placing was cancelled.", de: "Das Platzieren wurde abgebrochen." },
} as const;

/** 📤️ The arguments of a surface hover or placement. */
export function worldSurfaceBrushArgsV1(hit: WorldMarkerSurfaceHitV1): Record<string, unknown> {
  return { objectId: hit.objectId, position: [...hit.position], normal: [...hit.normal] };
}
