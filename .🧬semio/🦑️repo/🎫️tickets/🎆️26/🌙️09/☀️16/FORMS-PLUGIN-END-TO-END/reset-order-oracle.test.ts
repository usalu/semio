/** 🧪️ Ticket-only proposed incarnation model and current shelf ordering reproducer. */
import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import { assign, createActor, setup } from "xstate";
import fixture from "./reset-order-fixture.json" with { type: "json" };
import schema from "./reset-order-fixture.schema.json" with { type: "json" };
import { createKeptWindowConfigsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🟦️.ts";

const ajv = new Ajv2020();
test("neutral fixture satisfies its schema", () => {
  const valid = ajv.compile(schema);
  expect(valid(fixture)).toBe(true);
});

for (const scenario of fixture.cases) test(`proposed incarnation: ${scenario.name}`, () => {
  let epoch = fixture.initial;
  const writes = new Map<string, { expected: string; next: string }>();
  const journal = new Map<string, string>();
  for (const step of scenario.steps) {
    let status: string;
    let value: string | null | undefined;
    switch (step.op) {
      case "edit": if (step.epoch !== epoch) status = "stale"; else { journal.set(step.epoch!, step.value!); status = "edited"; } break;
      case "stage": writes.set(step.id!, { expected: step.expected!, next: step.next! }); status = "staged"; break;
      case "read": status = "read"; value = journal.get(epoch) ?? null; break;
      case "cleanup": journal.delete(step.epoch!); status = "cleaned"; break;
      case "commit": {
        const candidate = writes.get(step.id!)!;
        writes.delete(step.id!);
        if (step.outcome === "fail") status = "failed";
        else if (candidate.expected !== epoch) status = "stale";
        else { epoch = candidate.next; status = "accepted"; }
        break;
      }
      default: throw Error(`unknown operation ${step.op}`);
    }
    const result = value === undefined ? { epoch, status } : { epoch, status, value };
    expect(result).toEqual(step.expect);
    expect(ajv.validate({ const: step.expect }, result)).toBe(true);
  }
});

test("current independent shelf owners allow a stale last writer", async () => {
  const row = fixture.actualShelf, values = new Map<string, unknown>();
  const documentKey = `local-profile/document/${row.document}`;
  let release!: () => void, entered!: () => void, oldCommitted!: () => void, newCommitted!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const oldStarted = new Promise<void>(resolve => { entered = resolve; });
  const oldDone = new Promise<void>(resolve => { oldCommitted = resolve; });
  const newDone = new Promise<void>(resolve => { newCommitted = resolve; });
  const shelf = {
    get: async (key: string) => structuredClone(values.get(key)),
    put: async (key: string, value: unknown) => {
      const entries = value as { envelope_pack: Uint8Array }[];
      if (key === documentKey && new TextDecoder().decode(entries[0]!.envelope_pack) === row.old) { entered(); await held; }
      values.set(key, structuredClone(value));
    },
    delete: async (key: string) => { values.delete(key); },
  };
  const program = (value: string) => ({ readWindowConfigPacks: async () => [{ window_id: row.window, window_kind_id: row.kind, envelope_pack: Array.from(new TextEncoder().encode(value)), input_generations: [] }], loadWindowConfigPack: async () => {} });
  const old = createKeptWindowConfigsV1(shelf, { get: () => null });
  const newer = createKeptWindowConfigsV1(shelf, { get: () => null });
  old.touch(program(row.old), 1, () => row.document, "capture", () => oldCommitted());
  await oldStarted;
  newer.touch(program(row.new), 2, () => row.document, "capture", () => newCommitted());
  await newDone;
  release();
  await oldDone;
  const entries = values.get(documentKey) as { envelope_pack: Uint8Array }[];
  const stored = new TextDecoder().decode(entries[0]!.envelope_pack);
  expect(stored).toBe(row.expectedLastWriter);
  expect(ajv.validate({ const: row.expectedLastWriter }, stored)).toBe(true);
});

type ResetEvent =
  | { type: "edit"; epoch: string; value: string }
  | { type: "stage"; id: string; expected: string; next: string }
  | { type: "read" }
  | { type: "cleanup"; epoch: string }
  | { type: "commit"; id: string; outcome: "ok" | "fail" };
type ResetContext = { epoch: string; writes: Record<string, { expected: string; next: string }>; journal: Record<string, string>; result: Record<string, unknown> };

for (const scenario of fixture.cases) test(`XState oracle: ${scenario.name}`, () => {
  const machine = setup({ types: {} as { context: ResetContext; events: ResetEvent } }).createMachine({
    context: { epoch: fixture.initial, writes: {} as Record<string, { expected: string; next: string }>, journal: {} as Record<string, string>, result: {} as Record<string, unknown> },
    on: {
      edit: [
        { guard: ({ context, event }) => event.epoch !== context.epoch, actions: assign(({ context }) => ({ result: { epoch: context.epoch, status: "stale" } })) },
        { actions: assign(({ context, event }) => ({ journal: { ...context.journal, [event.epoch]: event.value }, result: { epoch: context.epoch, status: "edited" } })) },
      ],
      stage: { actions: assign(({ context, event }) => ({ writes: { ...context.writes, [event.id]: { expected: event.expected, next: event.next } }, result: { epoch: context.epoch, status: "staged" } })) },
      read: { actions: assign(({ context }) => ({ result: { epoch: context.epoch, status: "read", value: context.journal[context.epoch] ?? null } })) },
      cleanup: { actions: assign(({ context, event }) => { const journal = { ...context.journal }; delete journal[event.epoch]; return { journal, result: { epoch: context.epoch, status: "cleaned" } }; }) },
      commit: [
        { guard: ({ event }) => event.outcome === "fail", actions: assign(({ context, event }) => { const writes = { ...context.writes }; delete writes[event.id]; return { writes, result: { epoch: context.epoch, status: "failed" } }; }) },
        { guard: ({ context, event }) => context.writes[event.id]!.expected !== context.epoch, actions: assign(({ context, event }) => { const writes = { ...context.writes }; delete writes[event.id]; return { writes, result: { epoch: context.epoch, status: "stale" } }; }) },
        { actions: assign(({ context, event }) => { const epoch = context.writes[event.id]!.next, writes = { ...context.writes }; delete writes[event.id]; return { epoch, writes, result: { epoch, status: "accepted" } }; }) },
      ],
    },
  });
  const actor = createActor(machine).start();
  for (const step of scenario.steps) {
    actor.send({ ...step, type: step.op } as ResetEvent);
    expect(actor.getSnapshot().context.result).toEqual(step.expect);
  }
  actor.stop();
});
