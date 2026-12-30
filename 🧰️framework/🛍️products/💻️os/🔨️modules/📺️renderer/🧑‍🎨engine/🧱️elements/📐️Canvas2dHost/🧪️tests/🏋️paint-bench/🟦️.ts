/** 🏋️ Script time of one frame that paints a whole drawing: the canvas is a stub, so raster time is not in it. Runs only with DRAW_BENCH=1. */
import { afterAll, it, vi } from "vitest";
import { drawSceneNode, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";

const segments = (at: number): CanvasSceneNode["segments"] => Array.from({ length: 20 }, (_, index) => ({ kind: index === 0 ? "move" : "line", to: [index, at] as const }));
const layers = (count: number): CanvasSceneNode[] => Array.from({ length: count }, (_, at) => ({ segments: segments(at), fill: { kind: "solid", color: [0, 0, 0, 1] }, transform: [1, 0, 0, 1, 0, 0] }));
const context = () => ({ save() {}, restore() {}, transform() {}, fill() {}, stroke() {}, clip() {}, setLineDash() {}, lineWidth: 0 }) as unknown as CanvasRenderingContext2D;

afterAll(() => vi.unstubAllGlobals());

for (const count of [1_000, 10_000]) it.skipIf(!process.env.DRAW_BENCH)(`paints ${count} layers`, () => {
  vi.stubGlobal("Path2D", class { readonly d?: string; constructor(d?: string) { this.d = d; } });
  const scene = layers(count), ctx = context(), images = new Map(), times: number[] = [];
  for (let frame = 0; frame < 30; frame++) {
    const started = performance.now();
    for (const layer of scene) drawSceneNode(ctx, layer, images);
    times.push(performance.now() - started);
  }
  const first = times.shift()!;
  times.sort((a, b) => a - b);
  console.log(`layers=${count} frame script time: first ${first.toFixed(2)} ms, redraw median ${times[14]!.toFixed(2)} ms, worst redraw ${times[28]!.toFixed(2)} ms (budget 16 ms)`);
});
