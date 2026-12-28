/** 📐️ How an open floating panel fits a viewport: it never takes more than a viewport fraction, and it folds when the column left for the editor would be too narrow to work in. */

/** 🔲️ The largest fraction of the viewport width one floating panel may take. */
export const PANEL_MAX_VIEWPORT_FRACTION = 0.45;

/** 📏️ The narrowest editor column, in CSS pixels, a floating panel may leave visible beside it. */
export const PANEL_MIN_EDITOR_WIDTH_PX = 420;

/** 🧮️ The width an open panel renders at and whether it must fold, for one viewport width and the width its caller asks for. */
export function panelFitV1(viewportWidthPx: number, requestedPx: number): Readonly<{ widthPx: number; collapsed: boolean }> {
  const widthPx = Math.max(0, Math.min(requestedPx, Math.floor(viewportWidthPx * PANEL_MAX_VIEWPORT_FRACTION)));
  return { widthPx, collapsed: viewportWidthPx - widthPx < PANEL_MIN_EDITOR_WIDTH_PX };
}

/** 🔭️ The largest fraction of the viewport width an open panel may grow to when its content is wider than its requested width. */
export const PANEL_CONTENT_MAX_VIEWPORT_FRACTION = 0.9;

/** 📏️ The inline-size style of an open panel: it sizes to its widest row, never below the requested width (itself capped to {@link PANEL_MAX_VIEWPORT_FRACTION}) and never past {@link PANEL_CONTENT_MAX_VIEWPORT_FRACTION}, so a tab strip or a narrow request cannot clamp labels. */
export function panelWidthStyleV1(requestedPx: number, availableWidth?: string | number): Readonly<{ width: string; minWidth: string; maxWidth: string }> {
  const containingWidth = typeof availableWidth === "number" ? `${availableWidth}px` : availableWidth ?? "100%";
  return {
    width: "fit-content",
    minWidth: `min(${requestedPx}px, ${PANEL_MAX_VIEWPORT_FRACTION * 100}vw, ${containingWidth})`,
    maxWidth: `min(${PANEL_CONTENT_MAX_VIEWPORT_FRACTION * 100}vw, ${containingWidth})`,
  };
}
