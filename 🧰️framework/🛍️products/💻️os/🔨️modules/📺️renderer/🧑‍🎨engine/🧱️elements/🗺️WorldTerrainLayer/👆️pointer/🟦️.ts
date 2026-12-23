/** 👆️ What mouse, pen and finger gestures on the terrain have in common: how far a press may wander and which second pointer ends it. */

/** 📐️ Pixels a press may travel and still count as a click; a finger or a pen tip wanders further than `mouseSlop`. */
export function terrainPointerSlop(pointerType: string, mouseSlop: number): number {
  return pointerType === "touch" ? 10 : pointerType === "pen" ? 6 : mouseSlop;
}

/** ✋️ Whether another pointer ends a press: a pen ignores the touches of the resting palm. */
export function terrainPointerInterrupts(pressType: string, otherType: string): boolean {
  return !(pressType === "pen" && otherType === "touch");
}

/** 👁️ Whether a move shows the brush ring: mouse and pen hover, a finger only while it paints. */
export function terrainPointerHovers(pointerType: string, drawing: boolean): boolean {
  return drawing || pointerType !== "touch";
}
