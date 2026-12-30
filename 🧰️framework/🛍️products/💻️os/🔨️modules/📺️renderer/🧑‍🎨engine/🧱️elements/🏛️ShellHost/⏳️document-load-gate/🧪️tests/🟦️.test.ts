import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./cases.json";
import { createDocumentLoadGateV1, documentLoadWaitPolicyV1 } from "../🟦️.ts";

describe("camera reports and document load ownership", () => {
  test("a deferred camera cannot retain authority over a settled or replaced load", async () => {
    const valid = new Ajv().compile({ type: "object", required: ["stage", "current"], properties: { stage: { type: "string" }, current: { type: "boolean" } }, additionalProperties: false, oneOf: [
      { properties: { stage: { const: "active" }, current: { const: true } } },
      { properties: { stage: { enum: ["overlap", "settled", "replacement"] }, current: { const: false } } },
    ] });
    const gate = createDocumentLoadGateV1();
    const release = gate.begin("plugin", 7);
    const captured = gate.captureActive("plugin", 7)!;
    const results: Record<string, boolean> = { active: captured() };
    const other = gate.begin("plugin", 7);
    results.overlap = captured();
    other();
    expect(documentLoadWaitPolicyV1("setCamera", "view", "noteShellCommand", "tick")).toBe("defer");
    let admitted = false;
    const deferred = gate.settled("plugin", 7).then(() => { admitted = true; });
    await Promise.resolve();
    expect(admitted).toBe(false);
    release();
    await deferred;
    results.settled = captured();
    const replacement = gate.begin("plugin", 7);
    results.replacement = captured();
    replacement();
    for (const row of cases) { expect(valid(row)).toBe(true); expect(results[row.stage]).toBe(row.current); }
  });
});
