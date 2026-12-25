import { describe, expect, test } from "bun:test";
import { noteStartedOperationV1, STARTED_OPERATION_CAPACITY, TypedOperationRouter } from "./🟦️.ts";

describe("the first page of an operation an earlier command started", () => {
  const started = (operation: bigint) => ({ receiver: 7, operation, generation: 1n, sequence: 0, attempt: 1 });
  test("settles whoever awaits that operation and leaves the running command alone", () => {
    const settled: bigint[] = [];
    const router = new TypedOperationRouter(() => {}, () => {}, () => true, (_receiver, operation) => { settled.push(operation); return true; });
    noteStartedOperationV1(7, 900_001n);
    const running = router.open("photo import");
    expect(running.fault(started(900_001n), JSON.stringify({ code: "interactive-job.stale", message: "stale" }))).toBe(false);
    expect(settled).toEqual([900_001n]);
    expect(running.takeFault()).toBeNull();
  });
  test("still belongs to the running command when no earlier command answered with its handle", () => {
    const router = new TypedOperationRouter(() => {}, () => {}, () => true, () => true);
    expect(router.open("own").fault(started(900_002n), "own fault")).toBe(true);
  });
  test("is remembered for a bounded number of operations", () => {
    noteStartedOperationV1(8, 1n);
    for (let next = 0; next < STARTED_OPERATION_CAPACITY; next += 1) noteStartedOperationV1(8, BigInt(next + 2));
    const router = new TypedOperationRouter(() => {}, () => {}, () => true, () => true);
    expect(router.open("later").fault({ ...started(1n), receiver: 8 }, "forgotten")).toBe(true);
  });
});
