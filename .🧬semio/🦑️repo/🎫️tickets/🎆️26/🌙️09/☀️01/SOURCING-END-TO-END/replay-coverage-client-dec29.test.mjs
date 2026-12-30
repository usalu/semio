import assert from "node:assert/strict";
import test from "node:test";
import { DatabaseSync } from "node:sqlite";
import { ReplayCoverageClient } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage/client.ts";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import fixture from "./replay-coverage-client-dec29.json" with { type: "json" };

const make = ordinal => encodeBackboneMessage({ kind: "mutations", envelopes: Uint8Array.of(ordinal + 1) });

for (const row of fixture) test(row.name, async () => {
  const oracle = new DatabaseSync(":memory:");
  oracle.exec("create table coverage (i integer primary key); insert into coverage values (0), (2)");
  const expected = oracle.prepare("select i from coverage order by i").all().map(row => row.i);
  const known = oracle.prepare("select 1 from coverage where i=?");
  const cancel = new AbortController();
  const commands = [];
  let seq = 0, polls = 0, ordinal = -1, cancelled = false, didCancel = false;
  let operation = 0n;
  const frames = Array.from({ length: 3 }, (_, index) => make(index));
  const ledger = {
    nextSeq: () => ++seq,
    async send({ ReplayCoverage: { seq, action } }) {
      commands.push(action.kind);
      if (action.kind === "begin") {
        operation = seq;
        ordinal++;
        assert.deepEqual(action, { kind: "begin", document: "held-drawing", inspection: 7n, frameCount: 1, totalBytes: BigInt(frames[ordinal].length) });
        if (row.fault === "abort") cancel.abort(new DOMException("cancelled by fixture", "AbortError"));
      } else {
        assert.equal(action.operation, operation);
        assert.equal(action.generation, 9n);
      }
      const reply = { operation, generation: 9n, kind: action.kind };
      if (action.kind === "append") {
        assert.deepEqual(action.chunk, frames[ordinal]);
        reply.acceptedBytes = action.chunk.length;
        if (row.fault === "scope") reply.generation++;
      }
      if (action.kind === "poll") {
        polls++;
        const state = didCancel ? (polls === 1 ? "fault" : "cancelled") : "ready";
        if (state === "cancelled") cancelled = true;
        Object.assign(reply, { state, completed: 0n, total: 1n });
      }
      if (action.kind === "read") Object.assign(reply, { offset: action.offset, indices: row.fault === "duplicate" ? [0, 0] : known.get(ordinal) ? [0] : [], done: true });
      if (action.kind === "cancel") { didCancel = true; polls = 0; }
      if (action.kind === "acknowledge") assert.ok(!didCancel || cancelled, "cannot acknowledge while retirement still reports fault");
      return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
    },
  };
  try {
    const client = new ReplayCoverageClient(ledger, 15, "sourcing");
    const result = client.read("held-drawing", 7, frames, cancel.signal);
    if (row.fault) {
      await assert.rejects(result, error => !(error instanceof AggregateError));
      assert.ok(cancelled, "the admitted operation must retire after refusal");
    } else {
      assert.deepEqual(row.indices, expected);
      assert.deepEqual(await result, expected);
    }
    assert.deepEqual(commands, row.commands);
  } finally { oracle.close(); }
});

test("frame count outside the wire authority", async () => {
  const oracle = new DatabaseSync(":memory:");
  const frames = Array(4097).fill(make(0));
  const allowed = oracle.prepare("select ? between 0 and 4096 as permitted").get(frames.length).permitted;
  oracle.close();
  let emitted = 0;
  const client = new ReplayCoverageClient({
    nextSeq: () => 1,
    async send() { emitted++; throw new Error("transport should remain idle"); },
  }, 15, "sourcing");
  assert.equal(allowed, 0);
  await assert.rejects(client.read("held-drawing", 7, frames), /invalid inspection or frame count/u);
  assert.equal(emitted, 0);
});
