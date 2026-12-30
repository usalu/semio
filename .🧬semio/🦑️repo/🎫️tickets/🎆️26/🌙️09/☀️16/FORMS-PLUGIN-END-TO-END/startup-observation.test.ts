/** 🧪️ CDP request custody and manifest checks without a browser. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import fixture from "./startup-observation-fixture.json" with { type: "json" };
import schema from "./startup-observation-fixture.schema.json" with { type: "json" };
import { stagedManifest, startupRequests, type StartupEvent } from "./startup-observation.ts";

test("manifest identity and request accounting match the neutral fixture", () => {
  const ajv = new Ajv2020();
  expect(ajv.compile(schema)(fixture)).toBe(true);
  expect(stagedManifest(fixture.manifest, fixture.release).parts.map(part => part.bytes)).toEqual([5, 3]);
  expect(() => stagedManifest(fixture.manifest, "other")).toThrow();
  const wrong = structuredClone(fixture.manifest); wrong.files[0]!.parts[0]!.bytes = 4;
  expect(() => stagedManifest(wrong, fixture.release)).toThrow();
  const owner = startupRequests();
  for (const event of fixture.events) owner.record(event as StartupEvent);
  const actual = owner.snapshot();
  const summary = { counts: actual.counts, encodedBytesCompleted: actual.encodedBytesCompleted, states: actual.requests.map(row => row.state), sources: actual.requests.map(row => row.source) };
  expect(summary).toEqual(fixture.expected);
  expect(ajv.validate({ const: fixture.expected }, summary)).toBe(true);
  expect(actual.requests[3]!.failure).toBe("aborted");
  expect([actual.requests[1]!.contentEncoding, actual.requests[1]!.contentLength, actual.requests[1]!.protocol]).toEqual(["gzip", "42", "h2"]);
});
