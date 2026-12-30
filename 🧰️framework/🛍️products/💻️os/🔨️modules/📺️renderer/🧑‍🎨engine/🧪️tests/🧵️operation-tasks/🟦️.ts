import { expect, test } from "bun:test";
import { beginOperationTaskV1, cancelOperationTaskV1, operationTasksSnapshotV1 } from "../../🧱️elements/🏛️ShellHost/🏁️operation-settle/🧵️tasks/🟦️.ts";

test("operation tasks reveal only live owners and cancel once until terminal", async () => {
  const vectors = (await import("./vectors.json", { with: { type: "json" } })).default;
  for (const vector of vectors) {
    let live = true, calls = 0;
    const task = beginOperationTaskV1({ scope: {}, title: vector.name, owner: "plugin", current: () => live, cancel: async () => { calls++; return { kind: "applied" }; }, revealMs: 1 });
    if (vector.name === "short") task.end();
    if (vector.name === "retired") live = false;
    await new Promise(resolve => setTimeout(resolve, 10));
    const row = operationTasksSnapshotV1().find(row => row.id === task.id);
    expect(!!row).toBe(vector.reveal);
    if (row) { expect(cancelOperationTaskV1(row.id)).toBe(true); expect(cancelOperationTaskV1(row.id)).toBe(false); }
    expect(calls).toBe(vector.cancelCalls);
    task.end();
    expect(operationTasksSnapshotV1().find(row => row.id === task.id)).toBeUndefined();
  }
});
