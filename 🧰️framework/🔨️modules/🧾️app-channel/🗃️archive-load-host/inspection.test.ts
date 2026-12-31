import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import type { AppCommandValue, AppFrameValue } from "../../🪢️wire-contracts/🟦️.ts";
import { ArchiveTransfer } from "../🧳️archive-transfer/🟦️.ts";
import { DocumentPackCache } from "../📦️document-pack-cache/🟦️.ts";
import { ChannelLifecycle } from "../🔌️channel-lifecycle/🟦️.ts";
import type { ReplyLedger } from "../📮️reply-ledger/🟦️.ts";
import fixture from "./inspection.json";
import { encodeAppCommand, decodeAppCommand } from "../🎛️command-codec/🟦️.ts";
import { DocumentArchiveLoadHost } from "./🟦️.ts";

test("inspection uses its own archive command and retains the ordinary load tag", () => {
  const archive = { parent_pack: Uint8Array.from(fixture.parentPack), parent_spr: Uint8Array.from(fixture.parentSpr), members: fixture.members };
  const inspect = { InspectDocumentArchive: { seq: fixture.seq, archive } } as const;
  const load = { LoadDocumentArchive: { seq: fixture.seq, archive } } as const;
  const hex = (bytes: Uint8Array) => Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
  expect(hex(encodeAppCommand(inspect))).toBe(fixture.inspectHex);
  expect(hex(encodeAppCommand(load))).toBe(fixture.loadHex);
  expect(decodeAppCommand(encodeAppCommand(inspect))).toEqual(inspect);
  expect(DocumentArchiveLoadHost.inspecting(archive).step(() => fixture.seq)).toEqual({ kind: "send", seq: fixture.seq, command: inspect });
});

test("the archive transfer returns the inspection operation after the matching Ready acknowledgement", async () => {
  using oracle = new Database(":memory:");
  oracle.run("CREATE TABLE exchanges(step TEXT, seq INT, operation INT)");
  const archive = { parent_pack: Uint8Array.from(fixture.parentPack), parent_spr: Uint8Array.from(fixture.parentSpr), members: fixture.members };
  for (const acknowledged of [false, true]) {
    oracle.run("DELETE FROM exchanges");
    let next = fixture.seq;
    const record = (step: string, seq: number, operation: number | bigint) => oracle.query("INSERT INTO exchanges VALUES (?,?,?)").run(step, seq, operation);
    const ledger = {
      nextSeq: () => next++,
      send: async (command: AppCommandValue): Promise<readonly AppFrameValue[]> => {
        if ("InspectDocumentArchive" in command) {
          const { seq } = command.InspectDocumentArchive;
          record("inspect", seq, seq);
          return [{ Done: { in_reply_to: seq } }];
        }
        if ("PollDocumentArchiveLoad" in command) {
          const { seq, operation } = command.PollDocumentArchiveLoad;
          record("poll", seq, operation);
          return [{ DocumentArchiveLoad: { in_reply_to: seq, status: { operation, state: "ready", completed: 0, total: 0, ahead: 0, fault: [] } } }];
        }
        if ("AcknowledgeDocumentArchiveLoad" in command) {
          const { seq, operation } = command.AcknowledgeDocumentArchiveLoad;
          record("acknowledge", seq, operation);
          return [{ Done: { in_reply_to: acknowledged ? seq : seq + 1 } }];
        }
        throw new Error("unexpected command");
      },
    } as unknown as ReplyLedger;
    const result = new ArchiveTransfer(ledger, new DocumentPackCache(new ChannelLifecycle()), "test").inspect(archive);
    if (acknowledged) {
      const actual = await result;
      const expected = oracle.query("SELECT operation FROM exchanges WHERE step = 'inspect'").get() as { operation: number };
      expect(actual).toBe(expected.operation);
    } else await expect(result).rejects.toThrow("no answer");
    const steps = oracle.query("SELECT step FROM exchanges ORDER BY seq").values();
    expect(steps).toEqual(fixture.inspectionSteps.map(step => [step]));
  }
});
