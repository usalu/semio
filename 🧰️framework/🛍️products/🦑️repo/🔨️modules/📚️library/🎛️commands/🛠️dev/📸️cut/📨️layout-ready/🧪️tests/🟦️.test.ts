import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { encodePreparedLayoutReadyV1, preparedLayoutActivationDigestV1, readPreparedLayoutReadyV1, readPreparedLayoutHubOriginV1, type PreparedLayoutReadyV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const cases = {
  type: "object",
  additionalProperties: false,
  required: ["version", "cases"],
  properties: {
    version: { const: 1 },
    cases: {
      type: "array",
      items: {
        type: "object",
        additionalProperties: false,
        required: ["mutation", "outcome"],
        properties: { mutation: { enum: ["ready","log","foreign-pid","foreign-nonce","foreign-cut","foreign-profile","foreign-activation","port","extra-field","oversize","malformed"] }, outcome: { enum: ["ready", "ignored", "refused"] } },
      },
    },
  },
};

test("a Layout readiness line belongs to one exact child and activation", () => {
  expect(new Ajv({ strict: true }).validate(cases, fixture)).toBe(true);
  const database = new Database(":memory:");
  try {
    const expected = {
      pid: 123,
      nonce: "a".repeat(64),
      sourceDigest: "b".repeat(64),
      profile: "release" as const,
      activationSha256: preparedLayoutActivationDigestV1({ variant: "layout", profile: "release" }),
    };
    const ready: PreparedLayoutReadyV1 = { ...expected, version: 1, kind: "layout-ready", port: 6182 };
    const encoded = encodePreparedLayoutReadyV1(ready);
    const prefix = encoded.slice(0, encoded.indexOf("{"));
    for (const { mutation, outcome } of fixture.cases) {
      const row = {
        ...ready,
        ...(mutation === "foreign-pid" ? { pid: 124 } : {}),
        ...(mutation === "foreign-nonce" ? { nonce: "c".repeat(64) } : {}),
        ...(mutation === "foreign-cut" ? { sourceDigest: "c".repeat(64) } : {}),
        ...(mutation === "foreign-profile" ? { profile: "prototype" } : {}),
        ...(mutation === "foreign-activation" ? { activationSha256: "c".repeat(64) } : {}),
        ...(mutation === "port" ? { port: 65536 } : {}),
        ...(mutation === "extra-field" ? { userId: "unexpected" } : {}),
      };
      const line = mutation === "log" ? "ordinary startup log" :
        mutation === "oversize" ? prefix + " ".repeat(1025) :
        mutation === "malformed" ? prefix + "{" :
        mutation === "ready" ? encoded : prefix + JSON.stringify(row);
      let result: "ready" | "ignored" | "refused";
      try {
        const listener = readPreparedLayoutReadyV1(line, expected);
        if (listener) {
          expect(listener).toEqual({ pid: expected.pid, sourceDigest: expected.sourceDigest, profile: "release", activationSha256: expected.activationSha256, origin: "http://127.0.0.1:6182", port: 6182 });
        }
        result = listener ? "ready" : "ignored";
      } catch {
        result = "refused";
      }
      const oracle = database.query("select case ?1 when 'ready' then 'ready' when 'log' then 'ignored' else 'refused' end").values(mutation)[0]![0];
      expect(oracle, mutation).toBe(outcome);
      expect(result, mutation).toBe(oracle);
    }
  } finally {
    database.close();
  }
});

test("the prepared Hub origin is an explicit canonical IPv4 loopback endpoint", () => {
  const valid = "http://127.0.0.1:6217";
  expect(readPreparedLayoutHubOriginV1(valid)).toBe(valid);
  for (const candidate of [null, "http://127.0.0.1", "http://127.0.0.1:80", "http://127.0.0.1:65536", "http://127.0.0.1:06217", "https://127.0.0.1:6217", "http://localhost:6217", "http://127.0.0.1:6217/", "http://127.0.0.1:6217?a=b", "http://user@127.0.0.1:6217"]) {
    expect(() => readPreparedLayoutHubOriginV1(candidate)).toThrow("Canonical loopback Layout Hub origin required");
  }
  const link = { pid: 123, nonce: "a".repeat(64), sourceDigest: "b".repeat(64), profile: "release" as const, activationSha256: "c".repeat(64), hubOrigin: valid };
  const row: PreparedLayoutReadyV1 = { ...link, version: 1, kind: "layout-ready", port: 6182 };
  expect(readPreparedLayoutReadyV1(encodePreparedLayoutReadyV1(row), link)?.hubOrigin).toBe(valid);
  expect(() => readPreparedLayoutReadyV1(encodePreparedLayoutReadyV1({ ...row, hubOrigin: "http://127.0.0.1:6218" }), link)).toThrow("Layout readiness differs");
});
