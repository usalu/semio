import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { guestEditReplaysV1, GuestUnwrittenEditsV1 } from "../../🟦️.ts";
import { cancelGuestArchiveProofV1, inspectGuestRecoveryArchiveV1 } from "../🟦️.ts";
import cases from "./ownership.json" with { type: "json" };

for (const row of cases) test(row.case, async () => {
  using db = new Database(":memory:");
  db.run("create table saved (frame integer primary key)");
  db.run("insert into saved values(1)");
  const frames = [Uint8Array.of(1), Uint8Array.of(2)];
  const key = "test/" + row.case;
  guestEditReplaysV1.keep(key, frames);
  guestEditReplaysV1.deliver(key, () => {});
  const unwritten = new GuestUnwrittenEditsV1();
  unwritten.sent(frames[0]!, ["one"]);
  unwritten.sent(frames[1]!, ["two"]);
  const archive = encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [], members: [] });
  const control = new AbortController();
  let current = true, finished = 0;
  const destroyed: number[] = [];
  const calls: number[] = [];
  const progress: number[] = [];
  const callbacks: ((completed: number, total: number) => void)[] = [];
  const plugin = {
    createApp: async () => 42,
    destroyApp: async (id: number) => { destroyed.push(id); if (row.case === "switch-during-disposal") current = false; },
    readAppDocumentIdentity: async (instance: number) => ({
      app_instance_id: row.case === "foreign-instance" ? 7 : instance,
      parent_document_id: row.case === "foreign-document" ? "other" : key,
      base_revision: 0n,
    }),
    inspectAppDocumentArchive: async () => row.operation,
    readAppDocumentReplayCoverage: async (instance: number, owner: string, operation: number, edits: readonly Uint8Array[], signal: AbortSignal, report?: (completed: number, total: number) => void) => {
      if (report) callbacks.push(report);
      report?.(1, edits.length);
      if (signal === control.signal) calls.push(operation);
      if (row.case === "switched") current = false;
      if (row.case === "replaced") entry.heldArchive = archive.slice();
      if (row.case === "cancelled") cancelGuestArchiveProofV1(entry);
      if (row.case === "failed") throw new Error("inspection failed");
      return instance === 42 && owner === key ? edits.flatMap((edit, index) => db.query("select frame from saved where frame=?").get(edit[0]!) ? [index] : []) : [];
    },
  };
  const entry = { documentId: key, plugin, heldArchive: archive, unwritten, session: { app: { id: "draw" }, instanceId: 7 } };
  const task = { signal: control.signal, cancel: () => control.abort(), progress: (completed: number) => { progress.push(completed); }, finish: () => { finished++; } };
  const ids = await inspectGuestRecoveryArchiveV1(entry, key, archive, row.proof, () => current, () => task);
  for (const report of callbacks) report(2, 2);
  expect(progress).toEqual(Array(row.reads).fill(1));
  expect(calls).toEqual(Array(row.reads).fill(row.operation));
  expect(ids).toEqual(row.ids);
  expect(guestEditReplaysV1.edits(key).map(frame => frame[0])).toEqual(row.remaining);
  expect(destroyed).toEqual([42]);
  expect(finished).toBe(1);
  expect(control.signal.aborted).toBe(row.case === "cancelled");
  await guestEditReplaysV1.confirm(key, async edits => edits.map((_, index) => index), () => true);
});
