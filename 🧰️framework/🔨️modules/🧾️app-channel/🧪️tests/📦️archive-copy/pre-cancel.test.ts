import { expect, test } from "bun:test";
import fixture from "./pre-cancel.json";
import { ArchiveTransfer } from "../../🧳️archive-transfer/🟦️.ts";
import type { DocumentArchivePack } from "../../../🪢️wire-contracts/🟦️.ts";

test("pre-cancelled restore and copy never read the archive or submit", async () => {
  for (const kind of ["load", "copy"] as const) {
    let reads = 0, commands = 0, mutations = 0;
    const archive = {
      get parent_pack() { reads++; return Uint8Array.from(fixture.pack); },
      get parent_spr() { reads++; return Uint8Array.from(fixture.spr); },
      get members() { reads++; return []; },
    } satisfies DocumentArchivePack;
    const ledger = { nextSeq: () => { commands++; return 1; }, send: () => { commands++; throw new Error("unexpected command"); } };
    const cache = { remember: () => { mutations++; }, forget: () => { mutations++; } };
    const transfer = new ArchiveTransfer(ledger as never, cache as never, "test");
    const controller = new AbortController();
    const reason = new Error(fixture.cancelReason);
    controller.abort(reason);
    await expect(transfer[kind](archive, controller.signal)).rejects.toBe(reason);
    expect(reads).toBe(fixture.expectedPayloadReads);
    expect(commands).toBe(fixture.expectedCommands);
    expect(mutations).toBe(fixture.expectedCacheMutations);
  }
});

test("successful restore retains independent root bytes after acknowledgement", async () => {
  const archive = { parent_pack: Uint8Array.from(fixture.pack), parent_spr: Uint8Array.from(fixture.spr), members: [] };
  const sent: string[] = []; let sequence = 0; let remembered: readonly [Uint8Array, Uint8Array] | undefined;
  const ledger = { nextSeq: () => ++sequence, send: async (command: Record<string, { seq: number }>) => {
    const [kind, value] = Object.entries(command)[0]!; sent.push(kind);
    return kind === "PollDocumentArchiveLoad"
      ? [{ DocumentArchiveLoad: { in_reply_to: value.seq, status: { operation: 1n, state: "ready", completed: 1, total: 1, ahead: 0, fault: [] } } }]
      : [{ Done: { in_reply_to: value.seq } }];
  } };
  const cache = { remember: (pack: Uint8Array, spr: Uint8Array) => { remembered = [pack, spr]; } };
  await new ArchiveTransfer(ledger as never, cache as never, "test").load(archive, new AbortController().signal);
  expect(sent).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
  expect(remembered).toEqual([archive.parent_pack, archive.parent_spr]);
  expect(remembered?.[0]).not.toBe(archive.parent_pack);
  expect(remembered?.[1]).not.toBe(archive.parent_spr);
});
