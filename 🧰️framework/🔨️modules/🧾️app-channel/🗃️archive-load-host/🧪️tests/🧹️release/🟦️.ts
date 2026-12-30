import { afterEach, describe, expect, it, setSystemTime } from "bun:test";
import type { AppCommandValue, AppFrameValue } from "../../../../🪢️wire-contracts/🟦️.ts";
import { ArchiveTransfer } from "../../../🧳️archive-transfer/🟦️.ts";
import { DocumentArchiveStalledError } from "../../🟦️.ts";
import corpus from "../../🧫️fixtures/release-after-stall.json";

afterEach(() => void setSystemTime());

describe("a load the host gives up on", () => {
  it("is cancelled, polled to its end and acknowledged, so the program releases its slot", async () => {
    let seq = 0;
    let at = Date.parse("2026-01-01T00:00:00Z");
    let cancelled = false;
    let operation = 0;
    const sent: string[] = [];
    let acknowledged = (): void => {};
    const released = new Promise<void>((resolve) => (acknowledged = resolve));
    setSystemTime(at);
    const ledger = {
      nextSeq: () => ++seq,
      send: (command: AppCommandValue): Promise<readonly AppFrameValue[]> => {
        const [name, body] = Object.entries(command)[0] as [string, { seq: number }];
        sent.push(name);
        if (name === "LoadDocumentArchive") operation = body.seq;
        if (name === "CancelDocumentArchiveLoad") cancelled = true;
        if (name === "AcknowledgeDocumentArchiveLoad") acknowledged();
        if (name !== "PollDocumentArchiveLoad") return Promise.resolve([{ Done: { in_reply_to: body.seq } }]);
        if (!cancelled) setSystemTime((at += corpus.replies.advanceMs));
        const status = { operation, state: cancelled ? "cancelled" : "running", completed: corpus.replies.completed, total: corpus.replies.total, ahead: 0, fault: [] } as const;
        return Promise.resolve([{ DocumentArchiveLoad: { in_reply_to: body.seq, status } }]);
      },
    };
    const transfer = new ArchiveTransfer(ledger as never, {} as never, "law");
    await expect(transfer.load({ parent_pack: [], parent_spr: [], members: [] } as never)).rejects.toBeInstanceOf(DocumentArchiveStalledError);
    await released;
    expect(sent).toEqual(corpus.commands);
  });
});
