import { expect, test } from "bun:test";
import protobuf from "protobufjs/minimal";
import law from "./load-preflight.json";
import { ArchiveTransfer } from "../../🧳️archive-transfer/🟦️.ts";
import { decodeAppCommand, encodeAppCommand } from "../../🎛️command-codec/🟦️.ts";
import type { AppCommandValue, DocumentArchivePack } from "../../../🪢️wire-contracts/🟦️.ts";

test("obviously oversized parent is refused before a cache snapshot", async () => {
  let reads = 0, commands = 0;
  const pack = { length: law.impossiblePackBytes, [Symbol.iterator]() { reads++; throw new Error("payload read"); } } as unknown as Uint8Array;
  const archive: DocumentArchivePack = { parent_pack: pack, parent_spr: new Uint8Array(law.emptySprBytes), members: [] };
  const ledger = { nextSeq: () => { commands++; return 1; }, send: () => { commands++; throw new Error("unexpected command"); } };
  const transfer = new ArchiveTransfer(ledger as never, {} as never, "test");
  const exact = 1 + protobuf.Writer.create().uint64(1).finish().length + protobuf.Writer.create().uint32(law.impossiblePackBytes).finish().length + law.impossiblePackBytes + 1 + 1;
  expect(exact).toBeGreaterThan(law.archiveCommandCeilingBytes);
  expect(law.impossiblePackBytes + law.emptySprBytes + law.minimumFramingBytes).toBeGreaterThan(law.archiveCommandCeilingBytes);
  await expect(transfer.load(archive)).rejects.toThrow(`command ingress exceeds ${law.maximumPages} pages`);
  expect(reads).toBe(0);
  expect(commands).toBe(0);
});

test("minimum boundary still reaches the existing cache snapshot", async () => {
  let reads = 0;
  const pack = { length: law.boundaryPackBytes, [Symbol.iterator]() { reads++; throw new Error("snapshot reached"); } } as unknown as Uint8Array;
  const transfer = new ArchiveTransfer({} as never, {} as never, "test");
  expect(law.boundaryPackBytes + law.minimumFramingBytes).toBe(law.archiveCommandCeilingBytes);
  await expect(transfer.load({ parent_pack: pack, parent_spr: [], members: [] })).rejects.toThrow("snapshot reached");
  expect(reads).toBe(1);
});

test("oversize preflight preserves the member-count refusal", async () => {
  let reads = 0;
  const pack = { length: law.impossiblePackBytes, [Symbol.iterator]() { reads++; throw new Error("payload read"); } } as unknown as Uint8Array;
  const archive = { parent_pack: pack, parent_spr: [], members: Array(1025).fill(null) } as unknown as DocumentArchivePack;
  await expect(new ArchiveTransfer({} as never, {} as never, "test").load(archive)).rejects.toThrow("fixed 1024-member authority");
  expect(reads).toBe(0);
});

test("source mutation after admission cannot change cached or encoded root", async () => {
  const archive = { parent_pack: Uint8Array.of(1, 2, 3), parent_spr: Uint8Array.of(4, 5), members: [] };
  let seq = 0, encoded: Uint8Array | undefined, remembered: readonly [Uint8Array, Uint8Array] | undefined;
  let admit!: () => void; const admission = new Promise<void>(resolve => { admit = resolve; });
  const ledger = { nextSeq: () => ++seq, send: async (command: AppCommandValue) => {
    if ("LoadDocumentArchive" in command) { encoded = encodeAppCommand(command); await admission; return [{ Done: { in_reply_to: command.LoadDocumentArchive.seq } }]; }
    if ("PollDocumentArchiveLoad" in command) return [{ DocumentArchiveLoad: { in_reply_to: command.PollDocumentArchiveLoad.seq, status: { operation: 1n, state: "ready", completed: 1, total: 1, ahead: 0, fault: [] } } }];
    if ("AcknowledgeDocumentArchiveLoad" in command) return [{ Done: { in_reply_to: command.AcknowledgeDocumentArchiveLoad.seq } }];
    throw new Error("unexpected command");
  } };
  const cache = { remember: (pack: Uint8Array, spr: Uint8Array) => { remembered = [pack, spr]; } };
  const pending = new ArchiveTransfer(ledger as never, cache as never, "test").load(archive);
  archive.parent_pack.fill(9); archive.parent_spr.fill(9); admit(); await pending;
  const decoded = decodeAppCommand(encoded!);
  expect("LoadDocumentArchive" in decoded).toBe(true);
  if (!("LoadDocumentArchive" in decoded)) throw new Error("missing load");
  expect(decoded.LoadDocumentArchive.archive.parent_pack).toEqual(Uint8Array.of(1, 2, 3));
  expect(decoded.LoadDocumentArchive.archive.parent_spr).toEqual(Uint8Array.of(4, 5));
  expect(remembered).toEqual([Uint8Array.of(1, 2, 3), Uint8Array.of(4, 5)]);
});
