/** 🧮️ The decisions of a pointer drag as pure functions of numbers: when a still press becomes a drag, which drop zone
 * the carried copy means, when it lets a zone go again, on which edge of a row an item lands, where the lifted copy of a
 * finger drag stands and how fast the page scrolls under a held pointer. The vectors are shared JSON, so another
 * implementation of the client proves itself against the same cases.
 *
 * @see ../../../../../🧪️tests/🤏️touch-decisions/🔣️.json
 */

/** 📏️ Pointer travel in CSS pixels a mouse may wobble and still click. */
export const DRAG_THRESHOLD_PX = 4;
/** ⏱️ How long a finger rests on an item before it is picked up. */
export const PRESS_DELAY_MS = 200;
/** 🤚️ How far a resting finger may wobble: further is a scroll during a press and a drag from a grip. */
export const PRESS_SLOP_PX = 8;
/** 🧲️ How far outside a zone the carried copy may be and still mean it. */
export const DROP_REACH_PX = 56;
/** 🪢️ How much nearer another zone must be before the marked one is let go. */
export const DROP_HYSTERESIS_PX = 10;
/** 🕊️ The room between a finger and the lower edge of the copy it carries. */
export const LIFT_GAP_PX = 20;
/** 🛗️ The band at each end of the visible page in which a held pointer scrolls it. */
export const SCROLL_EDGE_PX = 72;
/** 🚀️ The fastest the page scrolls under a held pointer, in CSS pixels per millisecond. */
export const SCROLL_SPEED_PX_PER_MS = 0.9;

/** 🪟️ The least height of the band a carried item always has to be aimed and scrolled in. */
export const MIN_BAND_PX = 96;

const SCROLL_FLOOR = 0.15;

/** 🐾️ Whether a pointer of `pointerType` that travelled `travel` pixels is moving what it holds; less is a tap. */
export function movedEnough(travel: number, pointerType: string | undefined): boolean {
  return travel > (pointerType === "touch" || pointerType === "pen" ? PRESS_SLOP_PX : DRAG_THRESHOLD_PX);
}

/** 🎯️ Where a finger aims: with the copy it carries, but with itself while it is over the `dock`. */
export function aimPoint(pointer: { readonly x: number; readonly y: number }, carried: { readonly x: number; readonly y: number }, dock?: Omit<ZoneBox, "id">): { readonly x: number; readonly y: number } {
  return dock !== undefined && distanceToBox(pointer.x, pointer.y, dock) === 0 ? pointer : carried;
}

/** 🪟️ The band of the viewport a carried item is aimed and scrolled in: the port inside the page chrome, below a sticky
 * `head`, above a sticky `foot` and the `dock` (their near edges). Where those would leave less than {@link MIN_BAND_PX},
 * the head gives way first, then the bars, so that there is always a band. */
export function usableBand(room: { readonly viewport: number; readonly portTop: number; readonly portBottom: number; readonly clearTop: number; readonly clearBottom: number; readonly head?: number; readonly foot?: number; readonly dock?: number }): { readonly top: number; readonly bottom: number } {
  const roofed = Math.max(room.clearTop, room.portTop);
  const floored = Math.min(room.viewport - room.clearBottom, room.portBottom);
  const bottom = Math.min(floored, room.foot ?? floored, room.dock ?? floored);
  const top = Math.max(roofed, room.head ?? roofed);
  if (bottom - top >= MIN_BAND_PX) return { top, bottom };
  const given = Math.max(0, Math.min(roofed, bottom - MIN_BAND_PX));
  const raised = Math.max(given, bottom - MIN_BAND_PX);
  return { top: raised, bottom: Math.max(bottom, Math.min(room.viewport, raised + MIN_BAND_PX)) };
}

/** ⏳️ What a press is after the pointer travelled `travel` pixels within `elapsed` milliseconds. */
export function pressOutcome(travel: number, elapsed: number): "waiting" | "drag" | "scroll" {
  if (elapsed >= PRESS_DELAY_MS) return "drag";
  return travel > PRESS_SLOP_PX ? "scroll" : "waiting";
}

/** ▭️ A drop zone as it can be reached: its identity and its visible box in viewport pixels. */
export interface ZoneBox {
  readonly id: string;
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

/** 📐️ The distance from a point to a box, zero inside it (the lower and right edges belong to the neighbour). */
export function distanceToBox(x: number, y: number, box: Omit<ZoneBox, "id">): number {
  const dx = x < box.left ? box.left - x : x >= box.right ? x - box.right : 0;
  const dy = y < box.top ? box.top - y : y >= box.bottom ? y - box.bottom : 0;
  return Math.hypot(dx, dy);
}

/** 🎯️ The zone meant at `(x, y)`: the nearest within {@link DROP_REACH_PX}, the smaller of two equally near ones; the
 * `current` zone is kept until another is nearer by more than {@link DROP_HYSTERESIS_PX}. */
export function chooseZone(x: number, y: number, zones: readonly ZoneBox[], current?: string): string | undefined {
  const area = (zone: ZoneBox): number => (zone.right - zone.left) * (zone.bottom - zone.top);
  let best: ZoneBox | undefined;
  let bestDistance = Number.POSITIVE_INFINITY;
  let held: number | undefined;
  for (const zone of zones) {
    if (area(zone) <= 0) continue;
    const distance = distanceToBox(x, y, zone);
    if (zone.id === current) held = Math.min(held ?? distance, distance);
    if (distance > DROP_REACH_PX || distance > bestDistance || (distance === bestDistance && best !== undefined && area(zone) >= area(best))) continue;
    best = zone;
    bestDistance = distance;
  }
  if (held !== undefined && held <= DROP_REACH_PX && held - bestDistance <= DROP_HYSTERESIS_PX && (best === undefined || best.id !== current) && !(held === 0 && bestDistance === 0)) return current;
  return best?.id;
}

/** 📍️ The edge of the row at place `to` on which the item from place `from` lands; none on its own place. */
export function insertionEdge(from: number, to: number): "before" | "after" | undefined {
  if (from === to) return undefined;
  return from < to ? "after" : "before";
}

/** 🕊️ The top of the copy a finger carries: clear above the finger, never above `ceiling`, however the item was held. */
export function liftedTop(pointerY: number, grabbedAt: number, height: number, ceiling: number): number {
  return Math.max(ceiling, Math.min(pointerY - grabbedAt, pointerY - LIFT_GAP_PX - height));
}

/** 🛗️ The scroll speed for a pointer held at `y` over the visible band `top`–`bottom` of a page that can still scroll
 * `above` pixels up and `below` pixels down: none in the middle, faster the nearer the end. */
export function edgeSpeed(y: number, top: number, bottom: number, above: number, below: number): number {
  const edge = Math.min(SCROLL_EDGE_PX, (bottom - top) / 4);
  if (edge <= 0) return 0;
  const speed = (depth: number): number => SCROLL_SPEED_PX_PER_MS * (SCROLL_FLOOR + (1 - SCROLL_FLOOR) * Math.min(1, depth / edge));
  if (y < top + edge && above >= 1) return -speed(top + edge - y);
  if (y > bottom - edge && below >= 1) return speed(y - bottom + edge);
  return 0;
}
