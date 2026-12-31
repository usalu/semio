/** 📏️ Bounds a value label around the real plotted point without moving its marker. */
export function chartLabelPlacementV1(x: number, y: number, width: number, height: number) {
  const w = Math.max(0, width), h = Math.max(0, height);
  const ax = Math.min(w, Math.max(0, x)), ay = Math.min(h, Math.max(0, y));
  const right = w - ax >= ax, below = h - ay >= ay;
  const horizontal = right ? w - ax : ax, vertical = below ? h - ay : ay;
  const gx = Math.min(8, horizontal / 2), gy = Math.min(8, vertical / 2);
  return { ...(right ? { left: ax - x + gx } : { right: x - ax + gx }), ...(below ? { top: ay - y + gy } : { bottom: y - ay + gy }), maxWidth: Math.min(256, horizontal - gx), maxHeight: vertical - gy };
}
