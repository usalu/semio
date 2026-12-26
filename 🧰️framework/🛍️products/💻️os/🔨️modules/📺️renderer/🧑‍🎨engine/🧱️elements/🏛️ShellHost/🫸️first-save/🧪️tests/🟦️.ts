import { expect, test } from "vitest";
import cases from "./🔣️.json" with { type: "json" };
import { attachmentHoldingV1, attachWhileChangesWaitV1 } from "../🟦️.ts";

test("changes wait while a document is attached, everything else passes", async () => {
  const attached = Promise.withResolvers<void>();
  const attaching = attachWhileChangesWaitV1("gis", 7, async () => {}, () => attached.promise);
  for (const { name, kind, file, waits } of cases.inputs) {
    expect([name, attachmentHoldingV1("gis", 7, kind ?? undefined, file) !== undefined]).toEqual([name, waits]);
    expect(attachmentHoldingV1("gis", 8, kind ?? undefined, file)).toBeUndefined();
  }
  attached.resolve();
  await attaching;
  expect(attachmentHoldingV1("gis", 7, "mutation", false)).toBeUndefined();
});

test("running work ends, then the document is attached, then a held change runs", async () => {
  const order: string[] = [], [ended, attached, ran] = cases.order as [string, string, string];
  const running = Promise.withResolvers<void>();
  const attaching = attachWhileChangesWaitV1("gis", 9, async () => { await running.promise; order.push(ended); }, async () => { order.push(attached); });
  const change = attachmentHoldingV1("gis", 9, "mutation", false)!.then(() => order.push(ran));
  running.resolve();
  await Promise.all([attaching, change]);
  expect(order).toEqual(cases.order);
});

test("a failed attachment lets the changes go", async () => {
  const attaching = attachWhileChangesWaitV1("gis", 10, async () => {}, async () => { throw new Error("refused"); });
  const held = attachmentHoldingV1("gis", 10, "mutation", false);
  await expect(attaching).rejects.toThrow("refused");
  await expect(held).resolves.toBeUndefined();
});

test("view changes pass while work is ending and wait while the document moves", async () => {
  const running = Promise.withResolvers<void>(), attached = Promise.withResolvers<void>(), started = Promise.withResolvers<void>();
  const holds = () => attachmentHoldingV1("gis", 11, "view", false) !== undefined;
  const attaching = attachWhileChangesWaitV1("gis", 11, () => running.promise, () => { started.resolve(); return attached.promise; });
  const seen = [holds()];
  running.resolve();
  await started.promise;
  seen.push(holds());
  attached.resolve();
  await attaching;
  expect([...seen, holds()]).toEqual(cases.viewWaits);
});
