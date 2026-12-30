/** 🎯️ Checks the observed focused editor's inset outline and viewport bounds. */
export function validEditorFocus({ style, width, offset, color, rect, viewport }) {
 return style === "solid" && width === 2 && offset === -2 && typeof color === "string" && color !== "transparent" && color !== "rgba(0, 0, 0, 0)" && rect.left >= 0 && rect.top >= 0 && rect.right <= viewport.width && rect.bottom <= viewport.height && rect.right > rect.left && rect.bottom > rect.top;
}
