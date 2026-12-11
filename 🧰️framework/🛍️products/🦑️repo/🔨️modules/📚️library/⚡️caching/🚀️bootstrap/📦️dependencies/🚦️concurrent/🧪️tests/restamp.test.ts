/** 🧪️ Checks a verified pointer re-affirmation against a neutral fixture and Node SHA-256. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fixture from "./restamp.json" with { type: "json" };
import { encodeConcurrentPointerV1, parseConcurrentPointerV1, restampConcurrentPointerV1, sealConcurrentPointerV1 } from "../🟦️.ts";

test("restamp retains identity and retirement, reseals, and rejects invalid clocks", () => {
  const first = sealConcurrentPointerV1(null, fixture.scope, fixture.first, fixture.firstAt, fixture.bytes);
  const previous = sealConcurrentPointerV1(first, fixture.scope, fixture.second, fixture.secondAt, fixture.bytes);
  const result = restampConcurrentPointerV1(previous, fixture.newAt);
  const { sha256, ...body } = result;
  const canonical = (value: any): string => Array.isArray(value) ? `[${value.map(canonical).join(",")}]` : value !== null && typeof value === "object" ? `{${Object.keys(value).sort().map(key => `${JSON.stringify(key)}:${canonical(value[key])}`).join(",")}}` : JSON.stringify(value);
  expect(sha256).toBe(createHash("sha256").update(canonical(body)).digest("hex"));
  expect({ ...result, publishedAtMs: previous.publishedAtMs, sha256: previous.sha256 }).toEqual(previous);
  expect(result.publishedAtMs).toBe(fixture.newAt);
  expect(parseConcurrentPointerV1(encodeConcurrentPointerV1(result))).toEqual(result);
  expect(restampConcurrentPointerV1(result, fixture.newAt)).toBe(result);
  expect(restampConcurrentPointerV1(result, fixture.secondAt)).toBe(result);
  for (const value of fixture.invalid) expect(() => restampConcurrentPointerV1(result, value)).toThrow();
});
