/** 📍️ Where a popover stands: the measured fixed placement against its anchor, flipped on the main axis and clamped to the viewport. A module of its own, so that whoever only computes a placement does not carry the popover and its dialog layer.
 *
 * @see ../🟦️.tsx — the popover
 */

export type PopoverSide = "top" | "right" | "bottom" | "left";
export type PopoverAlign = "start" | "center" | "end";

export interface PopoverPlacement {
  side: PopoverSide;
  left: number;
  top: number;
  transformOrigin: string;
}

/** 📍️ Resolves measured fixed placement, flipping the main axis and clamping to the viewport. */
export function resolvePopoverPlacement(
  anchor: Pick<DOMRect, "top" | "right" | "bottom" | "left" | "width" | "height">,
  content: Pick<DOMRect, "width" | "height">,
  viewport: { width: number; height: number },
  side: PopoverSide,
  align: PopoverAlign,
  sideOffset: number,
  alignOffset: number,
  collisionPadding: number,
  rtl: boolean,
  avoidCollisions: boolean,
): PopoverPlacement {
  const alignedLeft = align === "center" ? anchor.left + (anchor.width - content.width) / 2 + alignOffset : align === (rtl ? "end" : "start") ? anchor.left + alignOffset : anchor.right - content.width + alignOffset;
  const alignedTop = align === "center" ? anchor.top + (anchor.height - content.height) / 2 + alignOffset : align === "start" ? anchor.top + alignOffset : anchor.bottom - content.height + alignOffset;
  const position = (candidate: PopoverSide): { left: number; top: number } => {
    if (candidate === "top") return { left: alignedLeft, top: anchor.top - content.height - sideOffset };
    if (candidate === "bottom") return { left: alignedLeft, top: anchor.bottom + sideOffset };
    if (candidate === "left") return { left: anchor.left - content.width - sideOffset, top: alignedTop };
    return { left: anchor.right + sideOffset, top: alignedTop };
  };
  const opposite: Record<PopoverSide, PopoverSide> = { top: "bottom", right: "left", bottom: "top", left: "right" };
  const overflowsMainAxis = (candidate: PopoverSide, point: { left: number; top: number }): boolean => {
    if (candidate === "top") return point.top < collisionPadding;
    if (candidate === "bottom") return point.top + content.height > viewport.height - collisionPadding;
    if (candidate === "left") return point.left < collisionPadding;
    return point.left + content.width > viewport.width - collisionPadding;
  };
  let resolvedSide = side;
  let point = position(side);
  if (avoidCollisions && overflowsMainAxis(side, point)) {
    const flipped = opposite[side];
    const flippedPoint = position(flipped);
    if (!overflowsMainAxis(flipped, flippedPoint)) {
      resolvedSide = flipped;
      point = flippedPoint;
    }
  }
  if (avoidCollisions) {
    point.left = Math.min(Math.max(point.left, collisionPadding), Math.max(collisionPadding, viewport.width - collisionPadding - content.width));
    point.top = Math.min(Math.max(point.top, collisionPadding), Math.max(collisionPadding, viewport.height - collisionPadding - content.height));
  }
  const transformOrigin = resolvedSide === "top" ? "center bottom" : resolvedSide === "bottom" ? "center top" : resolvedSide === "left" ? "right center" : "left center";
  return { side: resolvedSide, left: point.left, top: point.top, transformOrigin };
}
