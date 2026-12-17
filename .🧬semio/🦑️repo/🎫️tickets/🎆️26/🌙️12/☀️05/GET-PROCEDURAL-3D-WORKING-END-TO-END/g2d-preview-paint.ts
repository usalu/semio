/** 🖼️ Records closed straight-line paths actually painted into the Generation 2D preview. */
export function captureGeneration2dPreviewPaint() {
  type Point = readonly [number, number];
  type Paint = { sequence: number; points: Point[]; transform: number[] };
  const traces = new WeakMap<Path2D, Point[]>();
  const paints: Paint[] = [];
  Object.defineProperty(globalThis, "generation2dPreviewPaints", { value: paints });
  let sequence = 0;
  globalThis.Path2D = new Proxy(globalThis.Path2D, {
    construct(target, args, newTarget) {
      const shape = Reflect.construct(target, args, newTarget) as Path2D;
      if (typeof args[0] !== "string") return shape;
      const tokens = args[0].trim().split(/\s+/);
      if (tokens.length !== 13 || [0, 3, 6, 9, 12].map(i => tokens[i]).join("") !== "MLLLZ") return shape;
      const points = [1, 4, 7, 10].map(i => [Number(tokens[i]), Number(tokens[i + 1])] as const);
      if (points.every(point => point.every(Number.isFinite))) traces.set(shape, points);
      return shape;
    },
  });
  const context = CanvasRenderingContext2D.prototype;
  for (const name of ["fill", "stroke"] as const) {
    const method = context[name];
    Object.defineProperty(context, name, { ...Object.getOwnPropertyDescriptor(context, name), value: new Proxy(method, {
      apply(target, renderer: CanvasRenderingContext2D, args) {
        const result = Reflect.apply(target, renderer, args);
        const points = traces.get(args[0]);
        if (!points
          || !renderer.canvas.closest('[data-surface-id="generation2d.play.preview"]')) return result;
        const { a, b, c, d, e, f } = renderer.getTransform();
        if (![a, b, c, d, e, f].every(Number.isFinite) || a * d - b * c === 0) return result;
        paints.push({ sequence: ++sequence, points, transform: [a, b, c, d, e, f] });
        if (paints.length > 64) paints.shift();
        return result;
      },
    }) });
  }
}
