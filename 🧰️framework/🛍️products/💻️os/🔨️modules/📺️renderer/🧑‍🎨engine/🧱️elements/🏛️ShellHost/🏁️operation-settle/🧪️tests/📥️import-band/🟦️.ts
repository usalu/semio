/** 📷️ Which operations the window reports as running imports, and that the band's control cancels them once. */
import { expect, test } from "vitest";
import { beginOperationTaskV1, cancelOperationTaskV1, importOperationTasksV1, operationTasksSnapshotV1 } from "../../🧵️tasks/🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("only file imports are reported, after the reveal delay, and cancel once", async () => {
  let cancels = 0;
  const tasks = law.cases.map((row) => beginOperationTaskV1({ scope: {}, title: row.name, ...(row.actionId === null ? {} : { actionId: row.actionId }), owner: "raster", current: () => true, cancel: async () => { cancels++; return { kind: "applied" }; }, revealMs: law.revealMs }));
  expect(importOperationTasksV1(operationTasksSnapshotV1())).toEqual([]);
  await new Promise((done) => setTimeout(done, law.revealMs * 20));
  const shown = importOperationTasksV1(operationTasksSnapshotV1());
  expect(shown.map((row) => row.title)).toEqual(law.cases.filter((row) => row.shown).map((row) => row.name));
  expect(cancelOperationTaskV1(shown[0]!.id)).toBe(true);
  expect(cancelOperationTaskV1(shown[0]!.id)).toBe(false);
  expect(cancels).toBe(1);
  for (const task of tasks) task.end();
  expect(operationTasksSnapshotV1()).toEqual([]);
});
