/** ⌨️ What has to be brought into view, as pure functions: a focused field the virtual keyboard hides, and the part of a
 * strip beyond its ends.
 *
 * @see https://developer.mozilla.org/en-US/docs/Web/API/VisualViewport
 * @see ../../../../../🧪️tests/🤏️touch-decisions/🔣️.json
 */

/** 📏️ The room kept between a focused field and the edge of what is visible. */
export const REVEAL_MARGIN_PX = 12;

/** 🙈️ Whether the box from `top` to `bottom` is not wholly inside the visual viewport that starts at `viewTop` and is
 * `viewHeight` high. */
export function needsReveal(top: number, bottom: number, viewTop: number, viewHeight: number): boolean {
  return top < viewTop + REVEAL_MARGIN_PX || bottom > viewTop + viewHeight - REVEAL_MARGIN_PX;
}

/** 🎞️ How far a strip must scroll to show the part from `start` to `end` within its view; its start where it is wider. */
export function revealDelta(start: number, end: number, viewStart: number, viewEnd: number): number {
  if (start < viewStart) return start - viewStart;
  return end > viewEnd ? Math.min(end - viewEnd, start - viewStart) : 0;
}
