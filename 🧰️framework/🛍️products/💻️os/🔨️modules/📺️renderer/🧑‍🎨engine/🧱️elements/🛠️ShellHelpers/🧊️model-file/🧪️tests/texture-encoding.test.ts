import { expect, test } from "vitest";
import fixture from "./texture-encoding.json";
import { TEXTURE_SIGNATURE_BYTES, textureEncodingV1 } from "../🔄️conversion/🖼️texture-encoding.ts";

test("recognizes bounded texture signatures", () => {
  expect(TEXTURE_SIGNATURE_BYTES).toBe(8);
  for (const row of fixture) expect(textureEncodingV1(Uint8Array.from(row.bytes)) ?? null).toBe(row.encoding);
});
