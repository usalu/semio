import { expect, test } from "bun:test";
import equal from "fast-deep-equal";
import cases from "./head.json";
import { readAcknowledgedDocumentHeadV1 } from "../🟦️.ts";

test("acknowledged head requires a live quiescent document", () => {
  const frontier = { document_id: "document", head_edit_ordinal: 1, head_edit_id: "edit", last_commit_seq: 1, chain_hash: new Uint8Array(32) };
  for (const item of cases) {
    const state = { closed: item.closed, status: { remote: { kind: item.remote } }, frontier: item.frontier ? frontier : null, pendingBatches: new Map(Array.from({ length: item.batches }, (_, i) => [i, []])), outbox: Array(item.outbox).fill({}), pendingMutations: Array(item.mutations).fill({}) };
    const actual = readAcknowledgedDocumentHeadV1(state as never);
    expect(equal(actual, item.expected ? frontier : null)).toBe(true);
  }
});
