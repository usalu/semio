/** 🖱️ One pointer event as a viewport sends it, the drag threshold of press, drag and release, and how far a snap reaches. */
import type { Vec3 } from "@semio-tech/framework/3d";

/** 🖱️ The world point (none along a drag axis), how many metres one screen pixel covers there, and the held modifier keys. */
export interface Pointer {
  readonly point?: Vec3;
  readonly unitsPerPixel?: number;
  readonly shift?: boolean;
  readonly ctrl?: boolean;
  readonly alt?: boolean;
  readonly meta?: boolean;
}

/** 🤏️ The context field that holds where the pointer was pressed. */
export const POINTER_PRESS = "pointerPress";

const DRAG_PIXELS = 5;
const PLAIN_PIXEL = 0.01;
const SNAP_PIXELS = 12;
const SNAP_LIMIT = 8;
const MODIFIERS = ["shift", "ctrl", "alt", "meta"] as const;

const pixelSize = (unitsPerPixel: unknown): number | null => (typeof unitsPerPixel === "number" && Number.isFinite(unitsPerPixel) && unitsPerPixel > 0 ? unitsPerPixel : null);

/** 📨️ The event fields of a pointer: only a usable pixel size and the keys that are held. */
export function pointerPayload(pointer: Pointer): Record<string, unknown> {
  const size = pixelSize(pointer.unitsPerPixel);
  return { point: pointer.point ?? [], ...(size === null ? {} : { unitsPerPixel: size }), ...Object.fromEntries(MODIFIERS.filter((key) => pointer[key] === true).map((key) => [key, true])) };
}

/** 🤏️ Whether letting go at `point` ends a drag from `pressed`, more than five screen pixels away. */
export function isDrag(pressed: Vec3, point: Vec3, unitsPerPixel: unknown): boolean {
  return Math.hypot(point[0] - pressed[0], point[1] - pressed[1], point[2] - pressed[2]) > DRAG_PIXELS * (pixelSize(unitsPerPixel) ?? PLAIN_PIXEL);
}

/** 🧲️ How far a snap reaches: twelve screen pixels where the pixel size is known, else the tool's own tolerance. */
export function snapReach(unitsPerPixel: unknown, tolerance: number): number {
  return typeof unitsPerPixel === "number" && Number.isFinite(unitsPerPixel) ? Math.min(unitsPerPixel * SNAP_PIXELS, SNAP_LIMIT) : tolerance;
}
