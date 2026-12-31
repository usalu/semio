import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../🧫️fixtures/admitted-folder.json";
import schema from "../🧬️schema/admitted-folder.json";
import { ArchiveTransfer } from "../🟦️.ts";

test("settles only the admitted folder operation and clears the root cache after a ready ACK", async () => {
  const valid = new Ajv().compile(schema);
  expect(valid(fixture)).toBe(true);
  for (const row of fixture) {
    const operation = BigInt(row.operation);
    const signal = new AbortController();
    const cancelled = new Error("folder cancelled");
    if (row.cancel) signal.abort(cancelled);
    const commands: string[] = [];
    let seq = 0;
    let cleared = false;
    const cache = { forget() { expect(commands.at(-1)).toBe("ack"); cleared = true; } };
    const ledger = {
      nextSeq: () => ++seq,
      send: async (command: Record<string, { seq: number; operation: bigint }>) => {
        const [kind, request] = Object.entries(command)[0]!;
        expect(request.operation).toBe(operation);
        expect(cleared).toBe(false);
        switch (kind) {
          case "PollDocumentArchiveLoad":
            commands.push("poll");
            return [{ DocumentArchiveLoad: { in_reply_to: request.seq, status: { operation, state: row.terminal, completed: 3, total: 3, ahead: 0, fault: [] } } }];
          case "CancelDocumentArchiveLoad": commands.push("cancel"); break;
          case "AcknowledgeDocumentArchiveLoad": commands.push("ack"); break;
          default: throw new Error("unexpected command " + kind);
        }
        return [{ Done: { in_reply_to: request.seq } }];
      },
    };
    const transfer = new ArchiveTransfer(ledger as never, cache as never, "test");
    const result = transfer.finishAdmitted(operation, signal.signal);
    if (row.clearCache) await expect(result).resolves.toBeUndefined();
    else await expect(result).rejects.toBe(cancelled);
    expect(commands).toEqual(row.commands);
    expect(cleared).toBe(row.clearCache);
  }
});
