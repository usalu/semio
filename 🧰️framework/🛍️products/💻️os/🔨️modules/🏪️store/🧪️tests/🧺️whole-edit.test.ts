/** 🧺️ The whole-edit corpus against the browser actor's batch cut and `node:crypto`: an edit is never split across
 * `Commands` batches, so a refused operation takes its whole edit and both replicas hold one content. */
import { createHash } from "node:crypto";
import { expect, test } from "bun:test";
import corpus from "./🧫️fixtures/🧺️whole-edit/🔣️.json" with { type: "json" };
import { nextHubBatch, type HubBatchLimits, type HubBatchRow } from "../👷️worker/📮️hub-outbox/✂️batch-cut/🟦️.ts";

type Operation = { set?: number; add?: number };
type Row = HubBatchRow & { id: string };

const drain = <Sent extends HubBatchRow>(rows: readonly Sent[], limits: HubBatchLimits): Sent[][] => {
  const batches: Sent[][] = [];
  for (let sent = 0; sent < rows.length; sent += batches.at(-1)!.length) batches.push(nextHubBatch(rows.slice(sent), limits));
  return batches;
};

const fold = (operations: readonly Operation[]): number => operations.reduce((n, operation) => operation.set ?? n + (operation.add ?? 0), 0);

const contentSha256 = (n: number): string => {
  const length = (value: number) => {
    const bytes = Buffer.alloc(8);
    bytes.writeBigUInt64BE(BigInt(value));
    return bytes;
  };
  const parts = [Buffer.from(corpus.digestDomain), Buffer.from(JSON.stringify({ n }))];
  return createHash("sha256").update(Buffer.concat([Buffer.from("semio.artifact.cursor.v2"), ...parts.flatMap((part) => [length(part.length), part])])).digest("hex");
};

test("every batch holds whole edits", () => {
  for (const row of corpus.cuts) {
    const batches = drain(row.rows as Row[], row.limits);
    expect(batches.map((batch) => batch.map((sent) => sent.id)), row.name).toEqual(row.batches);
  }
});

test("a held edit keeps itself and everything behind it, an edit sent alone shares no batch", () => {
  const limits = { envelopes: 16, bytes: 1000 };
  const rows: Row[] = [{ id: "a", edit: null, bytes: 1 }, { id: "b1", edit: "b", bytes: 1 }, { id: "b2", edit: "b", bytes: 1, held: true }];
  expect(nextHubBatch(rows, limits).map((row) => row.id)).toEqual(["a"]);
  expect(nextHubBatch(rows.slice(1), limits)).toEqual([]);
  const restored: Row[] = [{ id: "r1", edit: "r", bytes: 1, alone: true }, { id: "r2", edit: "r", bytes: 1 }, { id: "c", edit: null, bytes: 1 }];
  expect(drain(restored, limits).map((batch) => batch.map((row) => row.id))).toEqual([["r1", "r2"], ["c"]]);
});

test("a refused operation withdraws its whole edit and both replicas hold one content", () => {
  const { edits, refusedOperation, expectedN, contentSha256: expected } = corpus.replicas;
  let position = 0;
  const rows = (edits as Operation[][]).flatMap((edit, at) => edit.map((operation) => ({ operation, position: position++, edit: edit.length > 1 ? `edit-${at}` : null, bytes: 1 })));
  const hub: Operation[] = [];
  const author: Operation[] = rows.map((row) => row.operation);
  for (const batch of drain(rows, { envelopes: 1, bytes: 1 })) {
    if (batch.some((row) => row.position === refusedOperation)) for (const row of batch) author.splice(author.indexOf(row.operation), 1);
    else hub.push(...batch.map((row) => row.operation));
  }
  expect([fold(author), fold(hub)]).toEqual([expectedN, expectedN]);
  expect([contentSha256(fold(author)), contentSha256(fold(hub))]).toEqual([expected, expected]);
});
