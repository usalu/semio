import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { encodeSignedLayoutFixtureFrameV1, readSignedLayoutFixtureFrameV1, type SignedLayoutFixtureFrameV1 } from "../🟦️.ts";
import schema from "../🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("the signed fixture has one exact process and cut, with no credential field", () => {
  const pid = 123, nonce = "a".repeat(64), sourceDigest = "b".repeat(64);
  const frame: SignedLayoutFixtureFrameV1 = { version: 1, kind: "layout-ready", pid, nonce, sourceDigest, profile: "release", port: 6182, hubOrigin: "http://127.0.0.1:6217", activationSha256: "c".repeat(64) };
  const expected = { pid, nonce, sourceDigest };
  const prefix = schema.definitions.Protocol.const.prefix;
  const ajv = new Ajv({ strict: true }).compile(schema.definitions["layout-ready"]);
  const db = new Database(":memory:");
  try {
    expect(fixture.version).toBe(1);
    expect(readSignedLayoutFixtureFrameV1("ordinary process output", "layout-ready", expected)).toBeUndefined();
    expect(readSignedLayoutFixtureFrameV1(encodeSignedLayoutFixtureFrameV1(frame), "layout-ready", expected)).toEqual(frame);
    for (const { mutation, accepted } of fixture.cases) {
      const row = { ...frame, ...(mutation === "pid" && { pid: pid + 1 }), ...(mutation === "nonce" && { nonce: "d".repeat(64) }),
        ...(mutation === "cut" && { sourceDigest: "e".repeat(64) }), ...(mutation === "origin" && { hubOrigin: "http://127.0.0.1:65536" }),
        ...(mutation === "profile" && { profile: "debug" }), ...(mutation === "token" && { token: "foreign" }), ...(mutation === "foreign-kind" && { kind: "hub-ready" }) };
      const bytes = mutation === "oversize" ? " ".repeat(1025) : JSON.stringify(row);
      const source = prefix + bytes;
      const canonical = row.hubOrigin === frame.hubOrigin;
      const result = () => readSignedLayoutFixtureFrameV1(source, "layout-ready", expected);
      const oracle = db.query("SELECT ?1 AND ?2 AND ?3 AND ?4 AND ?5 AND ?6 AS allowed").get(Number(ajv(row)), Number(row.pid === pid), Number(row.nonce === nonce), Number(row.sourceDigest === sourceDigest), Number(canonical), Number(Buffer.byteLength(source) <= 1024)) as { allowed: number };
      expect(Boolean(oracle.allowed), mutation).toBe(accepted);
      if (accepted) expect(result(), mutation).toEqual(frame);
      else expect(result, mutation).toThrow();
    }
    const complete = { version: 1, kind: "complete", pid, nonce, sourceDigest } as const;
    const validateComplete = new Ajv({ strict: true }).compile(schema.definitions.complete);
    for (const candidate of [complete, { ...complete, pid: pid + 1 }, { ...complete, nonce: "d".repeat(64) }, { ...complete, sourceDigest: "e".repeat(64) }, { ...complete, token: "foreign" }]) {
      const oracle = Boolean(validateComplete(candidate)) && candidate.pid === pid && candidate.nonce === nonce && candidate.sourceDigest === sourceDigest;
      if (oracle) expect(readSignedLayoutFixtureFrameV1(prefix + JSON.stringify(candidate), "complete", expected)).toEqual(candidate);
      else expect(() => readSignedLayoutFixtureFrameV1(prefix + JSON.stringify(candidate), "complete", expected)).toThrow();
    }
    const hubReady = { version: 1, kind: "hub-ready", pid, nonce, sourceDigest, hubOrigin: frame.hubOrigin } as const;
    expect(readSignedLayoutFixtureFrameV1(encodeSignedLayoutFixtureFrameV1(hubReady), "hub-ready", expected)?.hubOrigin).toBe(frame.hubOrigin);
  } finally {
    db.close();
  }
});
