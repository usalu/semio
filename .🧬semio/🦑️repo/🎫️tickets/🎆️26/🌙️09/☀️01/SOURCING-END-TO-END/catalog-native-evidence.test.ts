import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./catalog-native-evidence.schema.json" with { type: "json" };
import roster from "./journey-step-roster.json" with { type: "json" };
import { admitNativeHistoryV1 } from "./catalog-native-evidence.ts";

test("owned History completion binds the report and exact source cut", () => {
  const digest = (x: Uint8Array) => createHash("sha256").update(x).digest("hex");
  const cut = "a".repeat(64), ready = Buffer.from(JSON.stringify({ sourceCutDigest: cut }));
  const rows = ["en", "de"].flatMap(language => roster.history.map(step => ({ step: `${language}: ${step}`, pass: true, evidence: {} })));
  const history = Buffer.from(JSON.stringify(rows));
  const receipt = { version: 1, sourceCutDigest: cut, launcher: 17, launcherStarted: "birth", readySha256: digest(ready), historySha256: digest(history), archiveSha256: "b".repeat(64), archiveFile: "archive", uiCounts: [{ id: "beam-kvh-c24", count: 2 }, { id: "beam-steel-ipe200", count: 3 }] };
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(receipt)).toBe(true);
  expect(validate({ ...receipt, extra: true })).toBe(false);
  const success = { result: 0, acceptance: { kind: "exited", code: 0 } };
  const db = new Database(":memory:");
  for (const [pid, result, allowed] of [[17, success, true], [18, success, false], [17, { result: 1, acceptance: { kind: "exited", code: 0 } }, false], [17, { result: 0, acceptance: { kind: "exited", code: 1 } }, false]] as const) {
    const oracle = Boolean(db.query("select ? = 17 and ? = 0 and ? = 0").values(pid, result.result, result.acceptance.code)[0]?.[0]);
    expect(oracle).toBe(allowed);
    const run = () => admitNativeHistoryV1(receipt, ready, history, pid, result);
    if (oracle) expect(run().cut).toBe(cut); else expect(run).toThrow();
  }
  expect(() => admitNativeHistoryV1(receipt, ready, Buffer.from("[]"), 17, success)).toThrow();
  expect(() => admitNativeHistoryV1({ ...receipt, sourceCutDigest: "c".repeat(64) }, ready, history, 17, success)).toThrow();
  expect(() => admitNativeHistoryV1({ ...receipt, extra: true }, ready, history, 17, success)).toThrow();
  db.close();
});
