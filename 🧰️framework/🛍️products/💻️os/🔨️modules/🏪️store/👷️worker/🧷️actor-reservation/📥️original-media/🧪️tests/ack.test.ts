import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import fixture from "../🧬️schema/ack.fixture.json";
import schema from "../🧬️schema/ack.schema.json";
import { readSignedOriginalMediaAck } from "../ack.ts";

const ack = { ...fixture, owner: BigInt(fixture.owner), seq: BigInt(fixture.seq) };
const expected = { ...ack, phase: "page" as const };
const ingress = (originalMediaAck: unknown) => ({ kind: 1, originalMediaAck });

describe("signed guest original media acknowledgement", () => {
  it("agrees with an independent schema and accepts WIT options", () => {
    const validate = new Ajv().compile(schema);
    expect(validate(fixture)).toBe(true);
    expect(validate({ ...fixture, phase: "original-media-ack" })).toBe(false);
    expect(readSignedOriginalMediaAck(ingress(ack), expected)).toEqual({ result: "accepted" });
    expect(readSignedOriginalMediaAck(ingress({ tag: "some", val: { ...ack, pageIndex: { tag: "some", val: 1 } } }), expected)).toEqual({ result: "accepted" });
    for (const none of [null, undefined, { tag: "none" }]) expect(readSignedOriginalMediaAck(ingress(none), expected)).toBeUndefined();
    const control = { ...ack, phase: "cancel" as const, pageIndex: null, extent: 0 };
    expect(readSignedOriginalMediaAck(ingress(control), { ...expected, phase: "cancel", pageIndex: undefined, extent: 0 })).toEqual({ result: "accepted" });
  });
  it("rejects every changed authority and malformed WIT value", () => {
    for (const changed of [
      { loan: { ...ack.loan, operationId: "f".repeat(16) } }, { loan: { ...ack.loan, generation: "0".repeat(16) } },
      { loan: { ...ack.loan, instanceId: 1 } }, { loan: { ...ack.loan, documentId: "other" } },
      { loan: { ...ack.loan, baseRevision: "b".repeat(64) } }, { owner: 18n }, { seq: 43n }, { kind: 4 },
      { extent: 65536 }, { phase: "complete" }, { pageIndex: 0 }, { result: "unknown" },
      { pageIndex: { tag: "none", val: 1 } }, { result: { tag: "accepted" } },
    ]) expect(() => readSignedOriginalMediaAck(ingress({ ...ack, ...changed }), expected)).toThrow();
    expect(() => readSignedOriginalMediaAck({ kind: 6, originalMediaAck: ack }, expected)).toThrow();
    expect(() => readSignedOriginalMediaAck(ingress({ tag: "some" }), expected)).toThrow();
    expect(() => readSignedOriginalMediaAck({ tag: "original-media-ack", val: ack }, expected)).toThrow();
    const commit = { operation: 8n, revision: 9n };
    expect(() => readSignedOriginalMediaAck(ingress({ ...ack, commit }), expected)).toThrow();
    const completion = { ...ack, phase: "complete", pageIndex: null };
    const exactCompletion = { ...expected, phase: "complete", pageIndex: undefined } as const;
    expect(() => readSignedOriginalMediaAck(ingress({ ...completion, result: "pending", commit }), exactCompletion)).toThrow();
    expect(() => readSignedOriginalMediaAck(ingress({ ...completion, commit: { operation: 8n } }), exactCompletion)).toThrow();
    expect(readSignedOriginalMediaAck(ingress({ ...completion, commit }), exactCompletion)).toEqual({ result: "accepted", commit: { operation: "8", revision: "9" } });

  });
});
