import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/admitted-uncertain.json";
import fixture from "../🧫️fixtures/admitted-uncertain.json";
import { ArchiveTransfer, DocumentArchiveCustodyUncertainError } from "../🟦️.ts";

test("unsettled admitted failures retain the exact operation and cause", async () => {
  expect(new Ajv().compile(schema)(fixture)).toBe(true);
  for (const row of fixture) {
    const operation = BigInt(row.operation), original = new Error(row.failure);
    let seq = 0, cleared = false;
    const ledger = { nextSeq: () => ++seq, send: async (command: Record<string, { seq: number; operation: bigint }>) => {
      const [kind, request] = Object.entries(command)[0]!;
      expect(request.operation).toBe(operation);
      if (row.failure === "send" || (row.failure === "ack" && kind === "AcknowledgeDocumentArchiveLoad")) throw original;
      if (row.failure === "unmatched") return [];
      if (row.failure === "refused") return [{ Error: { in_reply_to: request.seq, fault: [] } }];
      return [{ DocumentArchiveLoad: { in_reply_to: request.seq, status: { operation, state: row.failure === "ack" ? "ready" : "running", completed: 1, total: 1, ahead: 0, fault: [] } } }];
    } };
    const transfer = new ArchiveTransfer(ledger as never, { forget: () => { cleared = true; } } as never, "test");
    const error = await transfer.finishAdmitted(operation, undefined, () => { if (row.failure === "observer") throw original; }).catch(error => error);
    expect(error).toBeInstanceOf(DocumentArchiveCustodyUncertainError);
    expect(error.operation).toBe(operation);
    expect(error.custodyUnresolved).toBe(true);
    if (row.failure !== "unmatched" && row.failure !== "refused") expect(error.cause).toBe(original);
    else expect(error.cause).toBeInstanceOf(Error);
    expect(cleared).toBe(false);
  }
});


test("an acknowledged guest fault remains the original terminal fault", async () => {
  const operation = 9007199254740997n;
  let seq = 0;
  const ledger = { nextSeq: () => ++seq, send: async (command: Record<string, { seq: number; operation: bigint }>) => {
    const [kind, request] = Object.entries(command)[0]!;
    if (kind === "PollDocumentArchiveLoad") return [{ DocumentArchiveLoad: { in_reply_to: request.seq, status: { operation, state: "fault", completed: 0, total: 0, ahead: 0, fault: [] } } }];
    return [{ Done: { in_reply_to: request.seq } }];
  } };
  const transfer = new ArchiveTransfer(ledger as never, { forget: () => { throw Error("unexpected cache clear"); } } as never, "test");
  const error = await transfer.finishAdmitted(operation).catch(error => error);
  expect(error.name).toBe("DocumentArchiveFaultError");
  expect(error).not.toBeInstanceOf(DocumentArchiveCustodyUncertainError);
});


test("watchdog expiry while the admitted reply is outstanding preserves uncertain custody", async () => {
  const operation = 9007199254740997n, oldSet = globalThis.setTimeout, oldClear = globalThis.clearTimeout;
  let expire: (() => void) | undefined, reply!: (value: never[]) => void;
  const held = new Promise<never[]>(resolve => { reply = resolve; });
  globalThis.setTimeout = ((run: () => void) => { expire = run; return 1; }) as typeof setTimeout;
  globalThis.clearTimeout = (() => {}) as typeof clearTimeout;
  try {
    const transfer = new ArchiveTransfer({ nextSeq: () => 1, send: () => held } as never, { forget: () => {} } as never, "test");
    const result = transfer.finishAdmitted(operation).catch(error => error);
    expect(expire).toBeDefined(); expire!();
    const error = await result;
    expect(error).toBeInstanceOf(DocumentArchiveCustodyUncertainError);
    expect(error.operation).toBe(operation);
    expect(error.cause.name).toBe("DocumentArchiveStalledError");
    reply([]);
  } finally { globalThis.setTimeout = oldSet; globalThis.clearTimeout = oldClear; }
});
