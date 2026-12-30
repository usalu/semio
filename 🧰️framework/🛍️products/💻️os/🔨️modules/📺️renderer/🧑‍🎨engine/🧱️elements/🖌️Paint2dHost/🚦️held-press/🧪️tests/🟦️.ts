/** 🚦️ A press on a tool that is not on screen yet is delivered later and in order, however long the wait. */
import { expect, test, vi } from "vitest";
import { createHeldPressV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

for (const row of law.cases) test(row.name, () => {
  vi.useFakeTimers();
  let blocked = false, overdue = 0;
  const delivered: string[] = [], passed: string[] = [];
  const held = createHeldPressV1({ blocked: () => blocked, overdue: () => { overdue += 1; if ("resync" in row) blocked = false; }, overflowed: () => {}, limitMs: law.limitMs });
  for (const [step, value] of row.steps as [string, string | number | undefined][]) {
    if (step === "block") blocked = true;
    else if (step === "unblock") blocked = false;
    else if (step === "wait") vi.advanceTimersByTime(value as number);
    else if (!held.offer(() => {
      if (step === "reentrant" && !held.offer(() => { delivered.push("twice"); }, true)) passed.push(`${value} again`);
      delivered.push(value as string);
    }, step === "press" || step === "reentrant")) passed.push(value as string);
  }
  expect({ delivered, passed, overdue }).toEqual({ delivered: row.delivered, passed: row.passed, overdue: row.overdue });
  held.dispose();
  vi.useRealTimers();
});
