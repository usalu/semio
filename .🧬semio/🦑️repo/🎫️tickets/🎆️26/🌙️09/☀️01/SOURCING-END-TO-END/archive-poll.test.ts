import { afterEach, expect, test, vi } from "vitest";
import { nextArchivePollTurnV1 } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🟦️.ts";
import { ArchiveTransfer } from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🧳️archive-transfer/🟦️.ts";
import cases from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🗃️archive-load-host/🧫️fixtures/poll-wakeup.json";
afterEach(() => vi.useRealTimers());
test.each(cases)("poll wakeup: $name", async ({ observed, abortAt, settledAt }) => {
  vi.useFakeTimers();
  const signal = new AbortController();
  if (abortAt === 0) signal.abort();
  let settled = false;
  const pending = nextArchivePollTurnV1(observed ? undefined : signal.signal).then(() => { settled = true; });
  await Promise.resolve();
  if (abortAt !== null && abortAt > 0) { await vi.advanceTimersByTimeAsync(abortAt); expect(settled).toBe(false); signal.abort(); await Promise.resolve(); }
  if (settledAt > (abortAt ?? 0)) { const elapsed = abortAt ?? 0; await vi.advanceTimersByTimeAsync(settledAt - elapsed - 1); expect(settled).toBe(false); await vi.advanceTimersByTimeAsync(1); }
  expect(settled).toBe(true);
  await pending;
  expect(vi.getTimerCount()).toBe(0);
});
test("new abort sends cancel before the next poll; refused cancellation keeps pacing and ready wins", async () => {
  vi.useFakeTimers();
  const controller = new AbortController();
  let seq = 0;
  const sent: string[] = [];
  const ledger = { nextSeq: () => ++seq, send: async (command: any) => {
    const kind = Object.keys(command)[0]; sent.push(kind); const n = command[kind].seq;
    if (kind === "LoadDocumentArchive" || kind === "AcknowledgeDocumentArchiveLoad") return [{ Done: { in_reply_to: n } }];
    if (kind === "CancelDocumentArchiveLoad") return [{ Error: { in_reply_to: n, fault: {} } }];
    return [{ DocumentArchiveLoad: { in_reply_to: n, status: { operation: 1, state: sent.filter((name) => name === kind).length === 1 ? "running" : "ready", completed: 1, ahead: 0 } } }];
  } };
  const transfer = new ArchiveTransfer(ledger as never, { remember() {} } as never, "fixture");
  const done = transfer.load({ parent_pack: [], parent_spr: [], members: [] }, controller.signal, () => controller.abort());
  await vi.advanceTimersByTimeAsync(0);
  expect(sent).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad"]);
  await vi.advanceTimersByTimeAsync(31); expect(sent).toHaveLength(3);
  await vi.advanceTimersByTimeAsync(1); await done;
  expect(sent).toEqual(["LoadDocumentArchive", "PollDocumentArchiveLoad", "CancelDocumentArchiveLoad", "PollDocumentArchiveLoad", "AcknowledgeDocumentArchiveLoad"]);
});
