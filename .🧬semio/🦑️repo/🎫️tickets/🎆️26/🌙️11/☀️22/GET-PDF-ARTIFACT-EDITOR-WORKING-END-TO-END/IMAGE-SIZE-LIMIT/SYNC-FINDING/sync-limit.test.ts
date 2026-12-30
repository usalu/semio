import { describe, expect, test } from "bun:test";
import cases from "./cases.json";
import { encodeBackboneMessage, parseDocumentBackboneTransportMessage } from "../../../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { encodeDocumentBackboneEnvelopeBatchExact, decodeAtomicDocumentBackboneBatch } from "../../../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { commandAckOutcomeOfValueV1, hubCommandRejectionV1 } from "../../../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/🟦️.ts";
import { hubTransientApplyRefusalV1 } from "../../../../../../../../../🧰️framework/🔨️modules/📞️directory-client/🟦️.ts";

const tool = "s.stdio.pdf@1.7/*#editor#original-media";
const row = (ordinal: number, payload: Uint8Array) => ({
  mutation_id: `mutation-${ordinal}`, document_id: "document", actor: "author", dependencies: [], observed: null, target: [],
  diff: { schema: "s.stdio.pdf", payload }, inverse: { schema: "s.stdio.pdf", payload: new Uint8Array(64) },
  timestamp: { actor: 1n, physical_ms: 1n, logical: BigInt(ordinal) }, transaction: { id: "tx-0000000000000001", tool }, verb: "insert-image", line: null,
});

/** 🧫️ The causal message of one picked image: the image row (its payload at least the file, which cannot compress), the image resource and its paint. */
function message(fileBytes: number, partBytes: number): { batch: Uint8Array; wire: () => Uint8Array } {
  const file = new Uint8Array(fileBytes).map((_, at) => (at * 131 + 7) & 255);
  const parts = Array.from({ length: Math.ceil(fileBytes / partBytes) }, (_, index) => file.subarray(index * partBytes, (index + 1) * partBytes));
  const rows = [...parts, new Uint8Array(200), new Uint8Array(120)].map((payload, index) => row(index, payload));
  const batch = encodeDocumentBackboneEnvelopeBatchExact(rows);
  return { batch, wire: () => encodeBackboneMessage({ kind: "mutations", envelopes: batch }) };
}

const reason = (run: () => unknown): string => {
  try { run(); return "admitted"; } catch (error) { return (error as { reason?: string }).reason ?? (error as Error).message; }
};

describe("a picked JPEG on the document backbone", () => {
  test.each(cases.cases)("$kibibytes KiB in one row", ({ kibibytes, ordinary, atomic }) => {
    const { batch, wire } = message(kibibytes * 1024, kibibytes * 1024);
    expect(reason(() => parseDocumentBackboneTransportMessage(wire())) === "admitted" ? "admitted" : "refused").toBe(ordinary);
    expect(reason(() => decodeAtomicDocumentBackboneBatch(batch)) === "admitted" ? "admitted" : "refused").toBe(atomic);
    if (ordinary === "admitted") {
      const parsed = parseDocumentBackboneTransportMessage(wire());
      expect(parsed.kind).toBe("batch");
      if (parsed.kind === "batch") expect(parsed.envelopes.every((envelope) => envelope.transaction!.tool.endsWith("#original-media"))).toBe(true);
    }
  });

  test.each(cases.cases)("$kibibytes KiB in 32 KiB rows", ({ kibibytes, ordinary }) => {
    const { batch, wire } = message(kibibytes * 1024, 32 * 1024);
    expect(reason(() => parseDocumentBackboneTransportMessage(wire())) === "admitted" ? "admitted" : "refused").toBe(ordinary);
    expect(reason(() => decodeAtomicDocumentBackboneBatch(batch))).toBe("admitted");
  });

  test("the hub's refusal of an ordinary media batch is final and reaches the author", () => {
    const rejected = { reason: "invalid argument: original media rows require authenticated atomic admission", messages: [] as number[] };
    expect(hubTransientApplyRefusalV1(rejected.messages)).toBe(false);
    const outcome = hubCommandRejectionV1(rejected);
    expect(outcome.kind).toBe("rejected");
    expect(commandAckOutcomeOfValueV1(outcome)).not.toBeNull();
    expect(outcome.kind === "rejected" && outcome.code).toBe("hub.refused");
  });
});
