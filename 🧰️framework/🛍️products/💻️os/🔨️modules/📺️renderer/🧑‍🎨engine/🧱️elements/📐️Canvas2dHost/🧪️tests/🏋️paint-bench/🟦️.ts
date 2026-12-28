/** 🏋️ Script time of one frame that paints a whole drawing: the canvas is a stub, so raster time is not in it. Runs only with DRAW_BENCH=1. */
import { afterAll, it, vi } from "vitest";
import { drawSceneNode } from "../../🎨️paint/🟦️.ts";

const segments = (at: number) => Array.from({ length: 20 }, (_, index) => index === 0 ? { kind: "move" as const, to: [0, at] } : { kind: "line" as const, to: [index, at] });
const layers = (count: number) => Array.from({ length: count }, (_, at) => ({ id: `l${at}`, segments: segments(at), fill: { kind: "solid", color: [0, 0, 0, 1] }, transform: [1, 0, 0, 1, 0, 0] }));
const context = () => ({ save() {}, restore() {}, transform() {}, fill() {}, stroke() {}, clip() {}, setLineDash() {}, lineWidth: 0 }) as unknown as CanvasRenderingContext2D;

afterAll(() => vi.unstubAllGlobals());

for (const count of [1_000, 10_000]) it.skipIf(!process.env.DRAW_BENCH)(`paints ${count} layers`, () => {
  vi.stubGlobal("Path2D", class { constructor(readonly d?: string) {} });
  const scene = layers(count), ctx = context(), images = new Map(), times: number[] = [];
  for (let frame = 0; frame < 30; frame++) {
    const started = performance.now();
    for (const layer of scene) drawSceneNode(ctx, layer as Parameters<typeof drawSceneNode>[1], images);
    times.push(performance.now() - started);
  }
  times.sort((a, b) => a - b);
  console.log(`layers=${count} frame script time: median ${times[15]!.toFixed(2)} ms, worst ${times[29]!.toFixed(2)} ms (budget 16 ms)`);
});
