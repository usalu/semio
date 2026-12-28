import { expect, test } from "bun:test";
import { presentWindowIdV1 } from "../🧭️input-funnel/🎯️program-of-window/🟦️.ts";
import { windowlessInputV1 } from "../🧭️input-funnel/🎯️dispatch-target-and-view-state/🟦️.ts";
import corpus from "./🧫️fixtures/🔣️.json";
import present from "./🧫️fixtures/🪟️present/🔣️.json";

test("🪟️ with no window open nothing that needs one reaches the program", () => {
  for (const row of corpus) expect([row.id, windowlessInputV1({ commandAddressed: false, contributor: false, ...row })]).toEqual([row.id, row.outcome]);
});

test("🎯️ an input never names a window that is not open", () => {
  for (const row of present) expect([row.id, presentWindowIdV1(row.named ?? undefined, row.open.map((id) => ({ id })), row.focused ?? undefined) ?? null]).toEqual([row.id, row.window]);
});
