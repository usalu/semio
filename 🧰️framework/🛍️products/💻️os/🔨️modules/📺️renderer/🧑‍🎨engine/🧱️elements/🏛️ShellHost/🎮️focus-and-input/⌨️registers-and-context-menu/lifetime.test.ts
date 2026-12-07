/** 🧪 Retained shell resources survive effect replay and retire on unmount. */
import { expect, test } from "bun:test";
import { Subject, asapScheduler, scheduled, switchMap } from "rxjs";
import { createRetainedLifetimeV1 } from "./lifetime.ts";
import cases from "./lifetime-cases.json" with { type: "json" };

test("effect replay and unmount follow the cancellation oracle", async () => {
  for (const row of cases) {
    const actual: string[] = [], oracle: string[] = [];
    const lifetime = createRetainedLifetimeV1(() => actual.push("retired"));
    const source = new Subject<string>();
    const subscription = source.pipe(switchMap(value => scheduled([value], asapScheduler))).subscribe(value => { if (value === "release") oracle.push("retired"); });
    for (const action of row.actions) {
      if (action === "acquire") lifetime.acquire(); else lifetime.release();
      source.next(action);
    }
    await Promise.resolve();
    expect(actual, row.id).toEqual(row.expected);
    expect(actual, row.id).toEqual(oracle);
    subscription.unsubscribe();
  }
});
