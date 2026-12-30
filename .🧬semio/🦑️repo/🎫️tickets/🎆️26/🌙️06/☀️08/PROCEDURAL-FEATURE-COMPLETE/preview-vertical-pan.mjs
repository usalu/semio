/** 🖐️ An upward vertical gesture entirely within the visible image, or no safe gesture. */
export function verticalPanGesture(bounds, viewport) {
 const x = Math.round(bounds.x + bounds.width / 2), startY = Math.round(bounds.y + bounds.height * .75), endY = startY - 70;
 return bounds.y >= 0 && bounds.width >= 120 && bounds.height >= 100 && x >= 0 && x < viewport.width && endY >= Math.max(0, bounds.y) && startY < Math.min(viewport.height, bounds.y + bounds.height) ? { x, startY, endY } : null;
}
