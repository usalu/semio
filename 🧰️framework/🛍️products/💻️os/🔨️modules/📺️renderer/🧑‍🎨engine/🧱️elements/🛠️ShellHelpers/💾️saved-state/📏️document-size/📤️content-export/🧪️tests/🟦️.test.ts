import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { documentContentExportV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$locale content export only runs for the currently owned document", ({ locale, active, label, count }) => {
  let focused = true;
  let calls = 0;
  const action = documentContentExportV1(locale, () => focused, () => { calls++; });
  expect(action.label).toBe(label);
  expect(action.available()).toBe(true);
  focused = active;
  action.run();
  const db = new Database(":memory:");
  try {
    expect(db.query("select case when ? then 1 else 0 end as calls").get(Number(focused))).toEqual({ calls: count });
  } finally {
    db.close();
  }
  expect(action.available()).toBe(active);
  expect(calls).toBe(count);
});
