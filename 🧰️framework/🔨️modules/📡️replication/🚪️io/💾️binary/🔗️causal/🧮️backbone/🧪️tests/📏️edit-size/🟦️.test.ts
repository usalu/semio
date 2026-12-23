/** 📏️ LAW: an edit the store admits decodes on the receiving port; only one operation and one batch are bounded. Corpus `🔣️.json`.
 * @see ../../🟦️.ts */
import { describe, expect, it } from "bun:test";
import { decodeDocumentBackboneEnvelopeBatchExact, encodeDocumentBackboneEnvelopeBatchExact } from "../../🟦️.ts";
import corpus from "./🔣️.json" with { type: "json" };

describe("the size of one edit on the document backbone", () => {
  for (const row of corpus.cases) {
    it(row.name, () => {
      const wire = encodeDocumentBackboneEnvelopeBatchExact(Array.from({ length: row.operations }, (_, index) => ({ mutation_id: `edit#${index}`, document_id: "document", actor: "actor", dependencies: [], observed: null, target: [], diff: { schema: "demo/v1", payload: new Uint8Array(Math.ceil(row.payloadBytes / row.operations / 2)) }, inverse: { schema: "demo/v1", payload: new Uint8Array(Math.floor(row.payloadBytes / row.operations / 2) + (index === 0 ? row.payloadBytes % row.operations : 0)) }, timestamp: { actor: 1n, physical_ms: 1n, logical: BigInt(index) }, transaction: { id: "edit", tool: "demo#edit" }, verb: null, line: null })));
      if (row.accepted) expect(decodeDocumentBackboneEnvelopeBatchExact(wire).length).toBe(row.operations);
      else expect(() => decodeDocumentBackboneEnvelopeBatchExact(wire)).toThrow();
    });
  }
});
