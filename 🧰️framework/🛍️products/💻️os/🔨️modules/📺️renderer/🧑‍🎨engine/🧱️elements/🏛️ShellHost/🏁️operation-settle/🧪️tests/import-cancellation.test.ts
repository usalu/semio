/** 🛑️ A file import owns its abort listener until its admitted operation settles or retires. */
import { getEventListeners } from "node:events";
import { expect, test } from "bun:test";
import { beginDispatchedOperationTaskV1 } from "../🧵️tasks/🟦️.ts";
import cases from "./import-cancellation.json" with { type: "json" };

for (const row of cases) test(row.name, () => {
  const abort = new AbortController();
  if (row.abort === "before-registration") abort.abort();
  let cancels = 0;
  let completion: ((event: { instanceId: number; operation: bigint }) => void) | undefined;
  const task = beginDispatchedOperationTaskV1({ scope: {}, title: row.name, owner: "raster", instanceId: 7, current: () => true, signal: abort.signal, subscribe: listener => { completion = listener; return () => { completion = undefined; }; } });
  if (row.abort === "before-admission") abort.abort();
  task.admit(9n, async () => { cancels++; return { kind: "applied" }; });
  if (row.abort === "after-admission") abort.abort();
  expect(cancels).toBe(1);
  completion?.({ instanceId: 7, operation: 9n });
  expect(getEventListeners(abort.signal, "abort")).toHaveLength(0);
  expect(completion).toBeUndefined();
});

for (const end of ["completion", "terminal", "explicit", "retirement"] as const) test(`listener ends on ${end}`, async () => {
  const abort = new AbortController();
  let current = true, cancels = 0;
  let completion: ((event: { instanceId: number; operation: bigint }) => void) | undefined;
  let terminal: ((event: { receiver: number; operation: bigint; generation: bigint }) => void) | undefined;
  const task = beginDispatchedOperationTaskV1({ scope: {}, title: end, owner: "raster", instanceId: 7, current: () => current, signal: abort.signal, revealMs: 1, subscribe: listener => { completion = listener; return () => { completion = undefined; }; }, subscribeTerminal: listener => { terminal = listener; return () => { terminal = undefined; }; } });
  task.admit(9n, async () => { cancels++; return { kind: "applied" }; }, 2n);
  expect(getEventListeners(abort.signal, "abort")).toHaveLength(1);
  if (end === "completion") completion?.({ instanceId: 7, operation: 9n });
  if (end === "terminal") terminal?.({ receiver: 7, operation: 9n, generation: 2n });
  if (end === "explicit") task.end();
  if (end === "retirement") { current = false; await new Promise(resolve => setTimeout(resolve, 20)); }
  expect(getEventListeners(abort.signal, "abort")).toHaveLength(0);
  abort.abort();
  expect(cancels).toBe(0);
  expect(completion).toBeUndefined();
  expect(terminal).toBeUndefined();
});

test("an operation that settled before admission leaves no listener", () => {
  const abort = new AbortController();
  let completion: ((event: { instanceId: number; operation: bigint }) => void) | undefined, cancels = 0;
  const task = beginDispatchedOperationTaskV1({ scope: {}, title: "early", owner: "raster", instanceId: 7, current: () => true, signal: abort.signal, subscribe: listener => { completion = listener; return () => { completion = undefined; }; } });
  completion?.({ instanceId: 7, operation: 9n });
  task.admit(9n, async () => { cancels++; return { kind: "applied" }; });
  expect(getEventListeners(abort.signal, "abort")).toHaveLength(0);
  abort.abort();
  expect(cancels).toBe(0);
});

test("a failed terminal subscription disposes the completion subscription", () => {
  const abort = new AbortController();
  let disposed = false;
  expect(() => beginDispatchedOperationTaskV1({ scope: {}, title: "failed", owner: "raster", instanceId: 7, current: () => true, signal: abort.signal, subscribe: () => () => { disposed = true; }, subscribeTerminal: () => { throw new Error("closed"); } })).toThrow("closed");
  expect(disposed).toBe(true);
  expect(getEventListeners(abort.signal, "abort")).toHaveLength(0);
});
