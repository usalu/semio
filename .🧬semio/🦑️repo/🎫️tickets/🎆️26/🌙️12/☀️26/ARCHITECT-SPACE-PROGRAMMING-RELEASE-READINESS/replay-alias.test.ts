import { GuestUnwrittenEditsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚑️guest-recovery/🟦️.ts";
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { ReplayCoverageClient } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🧮️replay-coverage/client.ts";
import { encodeBackboneMessage } from "../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import fixture from "./replay-alias.json" with { type: "json" };

for (const scenario of fixture.cases) test(scenario.name, async () => {
  using db = new Database(":memory:");
  const frame = encodeBackboneMessage({ kind: "mutations", envelopes: Uint8Array.from(fixture.payload) });
  db.run("create table exact_frame(bytes blob)");
  db.run("insert into exact_frame values(?)", [frame.slice()]);
  let sequence = 0, operation = 0n;
  const accepted: number[] = [];
  const ledger = {
    nextSeq: () => ++sequence,
    send: async ({ ReplayCoverage: { seq, action } }: any) => {
      if (action.kind === "begin") operation = seq;
      if (action.kind === "append") accepted.push(...action.chunk);
      const base = { operation, generation: 1n };
      const reply = action.kind === "append" ? { kind: "append", ...base, acceptedBytes: action.chunk.length }
        : action.kind === "poll" ? { kind: "poll", ...base, state: "ready", completed: 1n, total: 1n }
        : action.kind === "read" ? { kind: "read", ...base, offset: 0, indices: [0], done: true }
        : { kind: action.kind, ...base };
      return [{ ReplayCoverage: { in_reply_to: seq, reply } }];
    },
  };
  const client = new ReplayCoverageClient(ledger as any, 9, "test");
  const result = await client.read("doc", 2, [frame], undefined, (completed) => {
    if (scenario.mutate && completed === 0) frame[frame.length - 1] = fixture.changedLastByte;
  });
  const expected = (db.query("select hex(bytes) as value from exact_frame").get() as { value: string }).value;
  expect(result).toEqual([0]);
  expect(Buffer.from(accepted).toString("hex").toUpperCase()).toBe(expected);
});

test("an awaited coverage callback cannot detach retained local edits", async () => {
  const frame = encodeBackboneMessage({ kind: "mutations", envelopes: Uint8Array.from(fixture.payload) });
  const held = new GuestUnwrittenEditsV1();
  held.sent(frame, ["id"]);
  const length = frame.length;
  await held.covered(async (frames) => {
    await Promise.resolve();
    structuredClone(frames[0]!, { transfer: [frames[0]!.buffer as ArrayBuffer] });
    return [];
  }, () => true);
  expect(held.messages()[0]!.byteLength).toBe(length);
});
