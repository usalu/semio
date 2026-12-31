import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/poll-progress.json";
import { ArchiveTransfer } from "../🟦️.ts";

test("a refused cancel does not reuse progress from the previous status", async () => {
  const originalImmediate = globalThis.setImmediate;
  const originalTimeout = globalThis.setTimeout;
  const originalClearTimeout = globalThis.clearTimeout;
  const queued: { kind: string; delay: number | null; run: () => void }[] = [];
  globalThis.setTimeout = ((run: () => void, delay: number) => { if (delay !== 120_000) queued.push({ kind: "timer", delay, run }); return 1; }) as typeof setTimeout;
  globalThis.clearTimeout = (() => {}) as typeof clearTimeout;
  try {
    const controller = new AbortController();
    const commands: string[] = [];
    let seq = 0;
    const ledger = { nextSeq: () => ++seq, send: async (command: Record<string, { seq: number; operation?: bigint }>) => {
      const kind = Object.keys(command)[0]!;
      const value = command[kind]!;
      commands.push(kind);
      if (kind === "PollDocumentArchiveLoad") {
        const running = commands.filter((name) => name === kind).length === 1;
        return [{ DocumentArchiveLoad: { in_reply_to: value.seq, status: { operation: value.operation, state: running ? "running" : "ready", completed: running ? fixture.advancedCompleted : fixture.total, total: fixture.total, ahead: 0, fault: [] } } }];
      }
      if (kind === "CancelDocumentArchiveLoad") return [{ Error: { in_reply_to: value.seq, fault: [] } }];
      return [{ Done: { in_reply_to: value.seq } }];
    } };
    const transfer = new ArchiveTransfer(ledger as never, { remember: () => {} } as never, "test");
    const result = transfer.load({ parent_pack: [], parent_spr: [], members: [] }, controller.signal, () => controller.abort());
    const waitForQueue = async () => {
      for (let i = 0; i < 100 && queued.length === 0; i++) await new Promise<void>((resolve) => originalImmediate(resolve));
      expect(queued.length).toBe(1);
      return queued.shift()!;
    };
    expect(fixture.initialCompleted).toBe(0);
    const second = await waitForQueue();
    expect(commands).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad"]);
    expect({ kind: second.kind, delay: second.delay }).toEqual({ kind: "timer", delay: fixture.refusalDelayMs });
    second.run();
    await result;
    expect(commands).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
  } finally {
    globalThis.setTimeout = originalTimeout;
    globalThis.clearTimeout = originalClearTimeout;
  }
});
