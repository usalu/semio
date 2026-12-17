/** 🔤️ Observes real preview paint and its selected dock window without changing the renderer. */
export function captureGeneration2dTextPaint() {
  const paints: unknown[] = [];
  const surfaces = new WeakMap<Element, number>();
  let sequence = 0, nextSurface = 0;
  Object.defineProperty(globalThis, "generation2dTextPaints", { value: paints });
  Object.defineProperty(globalThis, "generation2dTextSurfaceTokens", { value: surfaces });
  Object.defineProperty(globalThis, "generation2dTextPaintSequence", { get: () => sequence });
  const method = CanvasRenderingContext2D.prototype.fillText;
  CanvasRenderingContext2D.prototype.fillText = function(text, x, y, maxWidth) {
    if (maxWidth === undefined) method.call(this, text, x, y);
    else method.call(this, text, x, y, maxWidth);
    const surface = this.canvas.closest('[data-surface-id="generation2d.play.preview"]');
    const panel = surface?.closest<HTMLElement>('[role="tabpanel"]');
    const tabId = panel?.getAttribute("aria-labelledby");
    const tab = tabId ? document.getElementById(tabId) : null;
    const windowId = tab?.closest('[data-slot="mode-dock-tab"][data-window-id]')?.getAttribute("data-window-id");
    if (!surface || !panel || !tab || tab.getAttribute("aria-selected") !== "true" || !windowId) return;
    let token = surfaces.get(surface);
    if (token === undefined) { token = ++nextSurface; surfaces.set(surface, token); }
    const matrix = this.getTransform();
    paints.push({ sequence: ++sequence, token, text, x, y, font: this.font, baseline: this.textBaseline,
      surface: surface.getAttribute("data-surface-id"), panelId: panel.id, tabId, windowId,
      transform: [matrix.a, matrix.b, matrix.c, matrix.d, matrix.e, matrix.f] });
    if (paints.length > 128) paints.shift();
  };
}
