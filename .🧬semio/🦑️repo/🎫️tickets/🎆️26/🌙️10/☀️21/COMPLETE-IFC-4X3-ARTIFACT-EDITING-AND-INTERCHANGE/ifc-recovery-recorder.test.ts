import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { test } from "bun:test";
import { RecoveryRecorder, type RecoveryReceipt, type RecoveryState, type RecoveryWriter } from "./ifc-recovery-recorder.ts";
import fixture from "./ifc-recovery-recorder-cases.json";

type Write = {
  id: string;
  publish: () => RecoveryReceipt;
  resolve: (value: RecoveryReceipt) => void;
  reject: (error: Error) => void;
};
const turn = () => new Promise<void>(resolve => setImmediate(resolve));

for (const scenario of fixture.scenarios) test(scenario.name, async () => {
  const oracle = new Database(":memory:");
  oracle.exec("CREATE TABLE state(head INTEGER, discarded INTEGER DEFAULT 0); INSERT INTO state(head) VALUES (NULL); CREATE TABLE entries(ord INTEGER PRIMARY KEY, label TEXT); CREATE TABLE receipts(id TEXT PRIMARY KEY, head INTEGER)");
  const states: RecoveryState[] = [];
  const writes: Write[] = [];
  const lookups: string[] = [];
  let discardExpected: number | undefined;
  let aborted = false;
  const awaitingAcknowledgement = new Map<string, RecoveryReceipt>();
  let retirement: Promise<void> | undefined;
  let n = 0;
  const head = () => (oracle.query("SELECT head FROM state").get() as { head: number | null }).head;
  const writer: RecoveryWriter = {
    appendRecovery(_ref, expected, batch, seed, signal) {
      return new Promise((resolve, reject) => {
        const { id, commands } = batch;
        const publish = oracle.transaction(() => {
          assert.equal(head(), expected);
          assert.equal(Boolean(seed), expected === null);
          let next = expected ?? seed!.commands.length;
          for (const command of commands) oracle.query("INSERT INTO entries VALUES (?, ?)").run(++next, String(typeof command === "object" && command && "label" in command ? command.label : command));
          oracle.query("INSERT INTO receipts VALUES (?, ?)").run(id, next);
          oracle.query("UPDATE state SET head = ?").run(next);
          return { head: next, batchId: id };
        });
        signal.addEventListener("abort", () => {
          if (awaitingAcknowledgement.has(id)) return;
          aborted = true;
          reject(Error("cancelled before commit"));
        }, { once: true });
        writes.push({ id, publish, resolve, reject });
      });
    },
    async readRecoveryBatch(_ref, id) {
      lookups.push(id);
      const data = oracle.query("SELECT head FROM receipts WHERE id = ?").get(id) as { head: number } | null;
      return data ? { head: data.head, batchId: id } : undefined;
    },
    async discardRecovery(_ref, expected) {
      assert.equal(head(), expected);
      assert.equal((oracle.query("SELECT discarded FROM state").get() as { discarded: number }).discarded, 0);
      oracle.query("UPDATE state SET discarded = 1").run();
      discardExpected = expected;
    },
  };
  const recorder = new RecoveryRecorder({
    writer, ref: { sessionId: "session", sourceId: "source", generation: "generation" },
    seed: { version: 1, source: new Blob(["source"]), filename: "model.ifc", edition: "IFC4", commands: Array.from({ length: scenario.seedLength }, () => "seed") },
    maxCommands: fixture.maxCommands, maxBatch: fixture.maxBatch,
    nextId: () => String(n++), announce: state => states.push(state),
  });
  try {
    for (const action of scenario.actions) {
      const [kind, value] = action.split(":");
      if (kind === "accept") { recorder.record(value); continue; }
      if (kind === "capture") {
        const accepted = { label: value };
        recorder.record(accepted);
        accepted.label = "changed";
        continue;
      }
      if (kind === "uncapturable") { recorder.record(() => value); continue; }
      await turn();
      if (kind === "retire") { retirement = recorder.retire(); continue; }
      if (kind === "retry") { recorder.retry(); continue; }
      const write = writes.findLast(row => row.id === value);
      assert.ok(write, action);
      if (kind === "lookup") assert.ok(lookups.includes(write.id), action);
      if (kind === "ack") write.resolve(awaitingAcknowledgement.get(write.id) ?? write.publish());
      if (kind === "commit-hold") awaitingAcknowledgement.set(write.id, write.publish());
      if (kind === "commit-error") { write.publish(); write.reject(Error("commit completed before acknowledgement")); }
      if (kind === "fail") write.reject(Error("quota"));
    }
    await turn();
    if (retirement) await retirement;
    const committed = (oracle.query("SELECT label FROM entries ORDER BY ord").all() as { label: string }[]).map(row => row.label);
    assert.deepEqual({ head: head(), committed, states }, { head: scenario.expected.head, committed: scenario.expected.committed, states: scenario.expected.states });
    if ("sameBatch" in scenario.expected) assert.equal(writes[0]!.id, writes[1]!.id);
    if ("attempts" in scenario.expected) assert.equal(writes.length, scenario.expected.attempts);
    if ("discardExpected" in scenario.expected) assert.equal(discardExpected, scenario.expected.discardExpected);
    if ("aborted" in scenario.expected) assert.equal(aborted, scenario.expected.aborted);
  } finally {
    oracle.close();
  }
});
