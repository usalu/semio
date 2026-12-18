import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { coerceTurnResult } from "./🟦️.ts";

test("retains the exact validated surface receipt page", () => {
  const fixture = JSON.parse(readFileSync(resolve("🧰️framework/🔨️modules/🎭️actor/🚪️lifetime/🎯️surface-view/🔣️.json"), "utf8"));
  const bytes = Uint8Array.from(fixture.bytes);
  expect(coerceTurnResult({ surfaceViewReceipt: bytes }).surfaceViewReceipt).toBe(bytes);
  expect(coerceTurnResult({ surfaceViewReceipt: null }).surfaceViewReceipt).toBeUndefined();
  expect(() => coerceTurnResult({ surfaceViewReceipt: bytes.slice(0, -1) })).toThrow();
  expect(() => coerceTurnResult({ surfaceViewReceipt: [...bytes] })).toThrow();
});
