/** 🏁️ An operation that ends with a fault page and then its completion witness stays faulted for whoever waits, early or late. */
import { expect, test } from "bun:test";
import { createOperationSettleV1 } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts";

test("the fault of an operation is not replaced by the witness that follows it", async () => {
  const settle = createOperationSettleV1(), handle = {} as never;
  const witness = { instanceId: 1, operation: 9n, revision: 0n, uiScope: undefined, historyPatch: undefined, requestedEffects: [], terminalOutput: undefined };
  const faulted = { ...witness, fault: { fault: { code: "document.replaced" } } as never };
  settle.settle(handle, faulted);
  settle.settle(handle, witness);
  expect((await settle.wait(handle, 1, 9n))?.fault?.fault.code).toBe("document.replaced");
  const waiting = settle.wait(handle, 1, 9n);
  settle.settle(handle, faulted);
  settle.settle(handle, witness);
  expect((await waiting)?.fault?.fault.code).toBe("document.replaced");
});
