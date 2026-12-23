/** 🫥️ The web canvas composes the scope cases shared with the native canvas to the same pixels. */
import { createCanvas, Path2D as NativePath2D } from "@napi-rs/canvas";
import { afterAll, beforeAll, expect, it, vi } from "vitest";
import { drawSceneNode, paintCompositedLayers, type CanvasSceneNode } from "../../🎨️paint/🟦️.ts";
import fixture from "../🧫️fixtures/🫥️scope-composition/🔣️.json";

beforeAll(() => vi.stubGlobal("Path2D", NativePath2D));
afterAll(() => vi.unstubAllGlobals());

type Scoped = CanvasSceneNode & { readonly id: string; readonly matte?: boolean };

const context = (): CanvasRenderingContext2D => createCanvas(fixture.width, fixture.height).getContext("2d") as unknown as CanvasRenderingContext2D;

for (const example of fixture.cases.filter((row) => row.probes.length > 0)) {
  it(example.name, () => {
    const root = context(), surfaces: CanvasRenderingContext2D[] = [];
    paintCompositedLayers(
      root,
      example.layers as unknown as Scoped[],
      (ctx, layer) => drawSceneNode(ctx, layer, new Map()),
      (depth) => (surfaces[depth] ??= context()),
    );
    for (const probe of example.probes) {
      const pixel = root.getImageData(probe.at[0]!, probe.at[1]!, 1, 1).data;
      probe.rgb.forEach((channel, index) => expect(Math.abs(pixel[index]! - channel), `${example.name} at ${probe.at} channel ${index}: ${pixel[index]}`).toBeLessThanOrEqual(fixture.tolerance));
    }
  });
}
