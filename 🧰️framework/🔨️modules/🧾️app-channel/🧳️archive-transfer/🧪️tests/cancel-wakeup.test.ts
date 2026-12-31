import { expect, test } from "bun:test";
import { ArchiveTransfer } from "../🟦️.ts";

test("cancel wakes a pending pause once and then waits for guest retirement", async () => {
  const originalSet = globalThis.setTimeout, originalClear = globalThis.clearTimeout;
  let id = 0;
  const timers = new Map<number, { delay: number; run: () => void }>();
  globalThis.setTimeout = ((run: () => void, delay: number) => { const key = ++id; timers.set(key, { delay, run }); return key; }) as typeof setTimeout;
  globalThis.clearTimeout = ((key: number) => { timers.delete(key); }) as typeof clearTimeout;
  try {
    let seq = 0, polls = 0;
    const commands: string[] = [];
    const ledger = { nextSeq: () => ++seq, send: async (command: Record<string, { seq: number; operation?: number }>) => {
      const kind = Object.keys(command)[0]!, value = command[kind]!;
      commands.push(kind);
      if (kind === "PollDocumentArchiveLoad") {
        polls++;
        return [{ DocumentArchiveLoad: { in_reply_to: value.seq, status: { operation: value.operation, state: polls === 3 ? "cancelled" : "running", completed: 0, total: 3, ahead: 0, fault: [] } } }];
      }
      return [{ Done: { in_reply_to: value.seq } }];
    } };
    const controller = new AbortController(), reason = new Error("cancel requested");
    const transfer = new ArchiveTransfer(ledger as never, { remember: () => { throw Error("cancelled load must not cache"); } } as never, "test");
    const outcome = transfer.load({ parent_pack: [], parent_spr: [], members: [] }, controller.signal).then(() => null, (error) => error);
    const waitFor = async (condition: () => boolean) => {
      for (let i = 0; i < 200 && !condition(); i++) await Promise.resolve();
      expect(condition()).toBe(true);
    };
    const pause = () => [...timers.entries()].find(([, timer]) => timer.delay === 32);
    await waitFor(() => polls === 1 && pause() !== undefined);
    controller.abort(reason);
    await waitFor(() => polls === 2 && pause() !== undefined);
    expect(commands).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad"]);
    const [key, timer] = pause()!;
    timers.delete(key);
    timer.run();
    expect(await outcome).toBe(reason);
    expect(commands).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
    await Promise.resolve();
    expect(timers.size).toBe(0);
  } finally {
    globalThis.setTimeout = originalSet;
    globalThis.clearTimeout = originalClear;
  }
});

test("an abort during an outstanding reply sends cancel without adding a pause", async () => {
  const originalSet = globalThis.setTimeout, originalClear = globalThis.clearTimeout;
  let id = 0;
  const timers = new Map<number, number>();
  const delays: number[] = [];
  globalThis.setTimeout = ((_run: () => void, delay: number) => { const key = ++id; timers.set(key, delay); delays.push(delay); return key; }) as typeof setTimeout;
  globalThis.clearTimeout = ((key: number) => { timers.delete(key); }) as typeof clearTimeout;
  try {
    let seq = 0, polls = 0;
    let deliver!: () => void;
    const held = new Promise<void>((resolve) => { deliver = resolve; });
    const commands: string[] = [];
    const ledger = { nextSeq: () => ++seq, send: async (command: Record<string, { seq: number; operation?: number }>) => {
      const kind = Object.keys(command)[0]!, value = command[kind]!;
      commands.push(kind);
      if (kind === "PollDocumentArchiveLoad") {
        polls++;
        if (polls === 1) await held;
        return [{ DocumentArchiveLoad: { in_reply_to: value.seq, status: { operation: value.operation, state: polls === 1 ? "running" : "cancelled", completed: 0, total: 3, ahead: 0, fault: [] } } }];
      }
      return [{ Done: { in_reply_to: value.seq } }];
    } };
    const controller = new AbortController(), reason = new Error("cancel during reply");
    const transfer = new ArchiveTransfer(ledger as never, { remember: () => { throw Error("cancelled load must not cache"); } } as never, "test");
    const outcome = transfer.load({ parent_pack: [], parent_spr: [], members: [] }, controller.signal).then(() => null, (error) => error);
    for (let i = 0; i < 200 && polls === 0; i++) await Promise.resolve();
    expect(polls).toBe(1);
    controller.abort(reason);
    deliver();
    expect(await outcome).toBe(reason);
    expect(commands).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
    expect(delays.includes(32)).toBe(false);
    await Promise.resolve();
    expect(timers.size).toBe(0);
  } finally {
    globalThis.setTimeout = originalSet;
    globalThis.clearTimeout = originalClear;
  }
});
