import { expect, test } from "bun:test";
import { Texture, Vector2 } from "three";
import { worldDrawingAlphaHitV1 } from "../🟦️.ts";
import vectors from "./🔣️.json";

test("alpha picking follows flipped canvas texture coordinates", () => {
 const alpha = new Uint8ClampedArray([0,0,0,255, 0,0,0,0, 0,0,0,0, 0,0,0,1]);
 const texture = new Texture();
 for (const row of vectors) {
  expect(worldDrawingAlphaHitV1(alpha,2,2,row.u,row.v)).toBe(row.hit);
  if (row.u < 0 || row.u > 1 || row.v < 0 || row.v > 1) continue;
  const uv = texture.transformUv(new Vector2(row.u,row.v));
  const x = Math.min(1,Math.floor(uv.x*2)), y = Math.min(1,Math.floor(uv.y*2));
  expect(alpha[(y*2+x)*4+3]! > 0).toBe(row.hit);
 }
 expect(worldDrawingAlphaHitV1(alpha,2,2,NaN,0)).toBe(false);
 expect(worldDrawingAlphaHitV1(alpha,0,2,0,0)).toBe(false);
 expect(worldDrawingAlphaHitV1(alpha.subarray(0,2),2,2,0,1)).toBe(false);
});
