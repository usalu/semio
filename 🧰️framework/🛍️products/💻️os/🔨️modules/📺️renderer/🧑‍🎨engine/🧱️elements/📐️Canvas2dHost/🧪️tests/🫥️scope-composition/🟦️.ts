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

import inactiveMatte from "./🔣️inactive-matte.json";

for (const mode of ["maskAlpha", "maskLuminance"] as const) for (const example of inactiveMatte.cases) {
  it(`composites ${example.name} with ${mode}`, () => {
    const source = fixture.cases.find(row => row.name === (mode === "maskAlpha" ? "an alpha mask keeps the content by the matte opacity" : "a luminance mask keeps the content by the matte luminance"))!;
    const [back, content, matte] = source.layers as unknown as Scoped[];
    const inactive = {...matte!, id: "inactive", visible: !example.hidden, opacity: example.opacity};
    const layers = [back!, content!, inactive, ...(example.mixed ? [matte!] : [])];
    const root = context(), surfaces: CanvasRenderingContext2D[] = [];
    paintCompositedLayers(root, layers, (ctx, layer) => drawSceneNode(ctx, layer, new Map()), depth => (surfaces[depth] ??= context()));
    for (const [at, expected] of [[[8, 16], example.inside], [[24, 16], example.outside]] as const) {
      const pixel = root.getImageData(at[0]!, at[1]!, 1, 1).data;
      expected.forEach((value, index) => expect(Math.abs(pixel[index]! - value)).toBeLessThanOrEqual(fixture.tolerance));
    }
  });
}
