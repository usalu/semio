import { expect, test } from "bun:test";
import cases from "./drawing-alpha.json";
import { worldDrawingAlphaHitV1 } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/✏️drawing-planes/🟦️.ts";

test("drawing texture alpha uses the authored UV orientation and bounds", () => {
  const alpha = [[0, 1], [255, 0]];
  const ctx = { getImageData: (x: number, y: number) => ({ data: [0, 0, 0, alpha[y]![x]!] }) } as unknown as CanvasRenderingContext2D;
  for (const row of cases) expect(worldDrawingAlphaHitV1(ctx, 2, 2, row.u, row.v)).toBe(row.hit);
});
