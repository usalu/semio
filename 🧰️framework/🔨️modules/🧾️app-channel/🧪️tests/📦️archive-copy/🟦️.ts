import protobuf from "protobufjs/minimal";
import { APP_COMMAND_TAGS } from "../../🏷️codec-primitives/🟦️.ts";
import { writeDocumentArchive } from "../../../🪢️wire-contracts/🟦️.ts";
import { writeVarintU64 } from "../../../📡️replication/🚪️io/💾️binary/🟦️.ts";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { encodeAppCommand, decodeAppCommand } from "../../🎛️command-codec/🟦️.ts";
import { DocumentArchiveLoadHost } from "../../🗃️archive-load-host/🟦️.ts";
import { ArchiveTransfer } from "../../🧳️archive-transfer/🟦️.ts";

const archive = { parent_pack: [1, 2], parent_spr: [3], members: [] };

test("copy admits its own command, polls, acknowledges and invalidates the root cache", async () => {
  const commands: unknown[] = []; let seq = 0, forgotten = 0;
  const ledger = { nextSeq: () => ++seq, send: async (command: any) => {
    commands.push(command); const value = Object.values(command)[0] as { seq: number; operation?: number };
    return "PollDocumentArchiveLoad" in command ? [{ DocumentArchiveLoad: { in_reply_to: value.seq, status: { operation: value.operation, state: "ready", completed: 3, total: 3, ahead: 0, fault: [] } } }] : [{ Done: { in_reply_to: value.seq } }];
  } };
  const transfer = new ArchiveTransfer(ledger as never, { forget: () => { forgotten++; } } as never, "test");
  await transfer.copy(archive);
  expect(commands).toEqual([{ CopyDocumentArchive: { seq: 1, archive } }, { PollDocumentArchiveLoad: { seq: 2, operation: 1 } }, { AcknowledgeDocumentArchiveLoad: { seq: 3, operation: 1 } }]);
  expect(forgotten).toBe(1);
});

test("copy cancellation before admission sends nothing", () => {
  const host = DocumentArchiveLoadHost.copying(archive);
  host.requestCancel();
  expect(host.step(() => { throw new Error("must not mint a sequence"); })).toEqual({ kind: "finished", outcome: { kind: "cancelled" } });
});

test("copy command matches the shared golden wire vector", () => {
  const vectors = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📡️channel/🧲️document-archive-merge.json", "utf8"));
  const command = { CopyDocumentArchive: { seq: vectors.seq, archive: { parent_pack: Uint8Array.from(vectors.archive.parent_pack), parent_spr: Uint8Array.from(vectors.archive.parent_spr), members: [] } } };
  expect(Buffer.from(encodeAppCommand(command)).toString("hex")).toBe(vectors.CopyDocumentArchive);
  expect(decodeAppCommand(Uint8Array.from(Buffer.from(vectors.CopyDocumentArchive, "hex")))).toEqual(command);
});

test("an admitted copy is cancelled, polled and acknowledged", () => {
  const host = DocumentArchiveLoadHost.copying(archive); let seq = 0; const next = () => ++seq;
  expect(host.step(next)).toEqual({ kind: "send", seq: 1, command: { CopyDocumentArchive: { seq: 1, archive } } });
  host.answer(1, { Done: { in_reply_to: 1 } });
  host.requestCancel();
  expect(host.step(next)).toEqual({ kind: "send", seq: 2, command: { CancelDocumentArchiveLoad: { seq: 2, operation: 1 } } });
  host.answer(2, { Done: { in_reply_to: 2 } });
  expect(host.step(next)).toEqual({ kind: "send", seq: 3, command: { PollDocumentArchiveLoad: { seq: 3, operation: 1 } } });
  host.answer(3, { DocumentArchiveLoad: { in_reply_to: 3, status: { operation: 1, state: "cancelled", completed: 0, total: 3, ahead: 0, fault: [] } } });
  expect(host.step(next)).toEqual({ kind: "send", seq: 4, command: { AcknowledgeDocumentArchiveLoad: { seq: 4, operation: 1 } } });
  host.answer(4, { Done: { in_reply_to: 4 } });
  expect(host.step(next)).toEqual({ kind: "finished", outcome: { kind: "cancelled" } });
});

test("archive commands match the original wire writer across boundaries and members", () => {
  const rows = JSON.parse(readFileSync(new URL("./typed-archive.json", import.meta.url), "utf8"));
  for (const row of rows) for (const [name, tag] of [["LoadDocumentArchive", APP_COMMAND_TAGS.LoadDocumentArchive], ["CopyDocumentArchive", APP_COMMAND_TAGS.CopyDocumentArchive], ["MergeDocumentArchive", APP_COMMAND_TAGS.MergeDocumentArchive]] as const) {
    const archive = {parent_pack: row.pack, parent_spr: row.spr, members: row.members};
    const expected: number[] = [tag]; writeVarintU64(expected, row.seq); writeDocumentArchive(expected, archive);
    const actual = Buffer.from(encodeAppCommand({[name]: {seq: row.seq, archive}} as any));
    expect(actual).toEqual(Buffer.from(expected));
    const oracle = protobuf.Writer.create().uint32(tag).uint64(row.seq).bytes(Uint8Array.from(row.pack)).bytes(Uint8Array.from(row.spr)).uint32(row.members.length);
    for (const member of row.members) {
      oracle.uint64(member.ordinal);
      for (const field of [member.reference.artifact_id, member.reference.artifact_kind, member.reference.standard, member.reference.subset, member.owner.parent.artifact_id, member.owner.parent.artifact_kind, member.owner.parent.standard, member.owner.parent.subset, member.owner.slot, member.owner.child_id]) oracle.string(field);
      oracle.bytes(Uint8Array.from(member.envelope_pack));
    }
    expect(actual).toEqual(Buffer.from(oracle.finish()));
  }
  const tooMany = {parent_pack: [], parent_spr: [], members: Array(1025).fill(rows[2].members[0])};
  expect(() => encodeAppCommand({LoadDocumentArchive: {seq: 1, archive: tooMany}})).toThrow();
});
