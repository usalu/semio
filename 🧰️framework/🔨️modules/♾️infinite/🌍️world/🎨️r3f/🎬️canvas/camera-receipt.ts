import type { Camera } from "three";

/** 📷️ Captures the live orthographic zoom when navigation ends. */
export function worldCameraReceiptZoomV1(camera: Camera, previousZoom?: number): number {
  const live = camera as Camera & { readonly isOrthographicCamera?: boolean; readonly zoom?: number };
  return live.isOrthographicCamera === true && typeof live.zoom === "number" ? live.zoom : previousZoom ?? 1;
}
