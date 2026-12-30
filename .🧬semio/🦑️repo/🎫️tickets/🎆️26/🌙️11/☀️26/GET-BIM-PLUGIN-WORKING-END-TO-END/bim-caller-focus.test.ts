import { expect, test } from "bun:test";
import { ownedCallerViewContextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📨️program-invocation/🟦️.ts";
import vectors from "./bim-caller-focus.vectors.json" with { type: "json" };

test("caller context cannot replace the retained host focus history", () => {
  const base = { locale: "en", terminology: "native", windowId: "sheet", activeWindowKindId: "sheet", windowInstances: [{ id: "plan-a", windowKindId: "plan" }, { id: "plan-b", windowKindId: "plan" }, { id: "sheet", windowKindId: "sheet" }] };
  for (const row of vectors) {
    const actual = { ...base, ...(row.actual === null ? {} : { recentWindowIds: row.actual }) };
    const caller = { locale: "en", terminology: "native", recentWindowIds: row.caller };
    const result = ownedCallerViewContextV1(caller as never, actual as never, null, ["other"]);
    expect(result, row.name).not.toBeNull();
    expect(result?.recentWindowIds ?? null, row.name).toEqual(row.expected);
    expect(result?.windowInstances, row.name).toEqual(base.windowInstances);
    if (row.actual === null) expect(Object.hasOwn(result!, "recentWindowIds"), row.name).toBe(false);
  }
});
