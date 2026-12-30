/** 📐️ A scrolled action must fit the viewport and each ancestor that clips it. */
export function actionVisibility(element: Element): {ok: boolean; reason: string} {
  const view = element.ownerDocument.defaultView;
  if (!view) return {ok:false, reason:"no window"};
  const rect = element.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) return {ok:false, reason:"empty action"};
  let left = 0, top = 0, right = view.innerWidth, bottom = view.innerHeight;
  for (let parent = element.parentElement; parent; parent = parent.parentElement) {
    const style = view.getComputedStyle(parent), box = parent.getBoundingClientRect();
    const clipsX = /^(auto|scroll|hidden|clip)$/u.test(style.overflowX || style.overflow);
    const clipsY = /^(auto|scroll|hidden|clip)$/u.test(style.overflowY || style.overflow);
    if (clipsX) {left = Math.max(left, box.left + parent.clientLeft); right = Math.min(right, box.left + parent.clientLeft + parent.clientWidth);}
    if (clipsY) {top = Math.max(top, box.top + parent.clientTop); bottom = Math.min(bottom, box.top + parent.clientTop + parent.clientHeight);}
  }
  for (const node of [element, ...element.querySelectorAll("*")]) {
    const child = node as HTMLElement, style = view.getComputedStyle(child);
    if (/^(hidden|clip)$/u.test(style.overflowX || style.overflow) && child.scrollWidth > child.clientWidth + 1) return {ok:false, reason:"action content clipped horizontally"};
    if (/^(hidden|clip)$/u.test(style.overflowY || style.overflow) && child.scrollHeight > child.clientHeight + 1) return {ok:false, reason:"action content clipped vertically"};
  }
  const tolerance = 0.75;
  const ok = rect.left >= left - tolerance && rect.right <= right + tolerance && rect.top >= top - tolerance && rect.bottom <= bottom + tolerance;
  return {ok, reason: ok ? "" : `action [${rect.left},${rect.top},${rect.right},${rect.bottom}] outside [${left},${top},${right},${bottom}]`};
}
