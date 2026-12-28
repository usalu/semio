import { expect, test } from "bun:test";
import { Texture, Vector2 } from "three";
import { worldDrawingAlphaHitV1 } from "../../✏️drawing-planes/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("drawing-plane pointer hits follow the canvas texture orientation and alpha", () => {
  const { rows, cases } = fixture.alphaPick;
  const height = rows.length;
  const width = rows[0]!.length;
  const context = {
    getImageData: (x: number, y: number) => ({ data: [0, 0, 0, rows[y]?.[x] ?? 0] }),
  };
  const texture = new Texture();
  texture.flipY = true;
  try {
    for (const { uv: [u, v], hit } of cases) {
      const expected = new Vector2(u, v);
      texture.transformUv(expected);
      const alpha = rows[Math.min(height - 1, Math.floor(expected.y * height))]?.[Math.min(width - 1, Math.floor(expected.x * width))];
      expect((u! >= 0 && u! <= 1 && v! >= 0 && v! <= 1) && Boolean(alpha)).toBe(hit);
      expect(worldDrawingAlphaHitV1(context, width, height, u!, v!)).toBe(hit);
    }
    expect(worldDrawingAlphaHitV1(context, width, height, Number.NaN, 0)).toBe(false);
  } finally {
    texture.dispose();
  }
});
