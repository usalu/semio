import { expect, test } from "bun:test";
import { createSignedOriginalMediaExchange } from "./signed-original-media-exchange.ts";
import { startSignedOriginalTextTransfer } from "./signed-original-text-transfer.ts";
import cases from "./signed-original-text-cancellation-cases.json";

const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 1, documentId: "doc", baseRevision: "0".repeat(64) };
const source = { kind: "text" as const, name: "draft.json", type: "application/json", text: "é".repeat(3000) };

for (const { held, outcome, settled: expectedSettlement, cancellations } of cases) test(`signed text cancellation serializes after in-flight ${held}`, async () => {
  let release!: () => void, entered!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const ready = new Promise<void>(resolve => { entered = resolve; });
  const phases: string[] = [];
  let commit = false;
  const exchange = createSignedOriginalMediaExchange({ loan } as never, {
    current: () => true, active: () => true,
    dispatch: async payload => {
      const phase = payload.frame.phase;
      phases.push(phase);
      if (phase === held) { entered(); await gate; }
      if (phase === "complete") commit = true;
      return { originalMediaReceipt: { operationId: loan.operationId, phase, pageIndex: payload.frame.phase === "page" ? payload.frame.index : undefined, result: "accepted" }, commit: commit ? {} : null } as never;
    },
    publish: async () => "applied" as const,
  });
  const transfer = startSignedOriginalTextTransfer(loan, source, 10000, exchange, new AbortController().signal, () => true, () => {});
  const settled = transfer.done.then(() => "complete", () => "failed");
  await ready;
  const cancelled = transfer.cancel();
  expect(phases.at(-1)).toBe(held);
  release();
  expect(await cancelled).toEqual({ kind: outcome });
  expect(await settled).toBe(expectedSettlement);
  expect(phases.filter(phase => phase === "cancel").length).toBe(cancellations);
});
