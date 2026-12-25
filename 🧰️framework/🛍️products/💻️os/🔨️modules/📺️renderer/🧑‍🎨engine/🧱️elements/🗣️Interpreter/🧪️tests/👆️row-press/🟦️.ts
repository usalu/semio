/** 👆️ Row presses follow the shared fixture. */
import { expect, test } from "bun:test";
import { treeRowPressV1 } from "../../👆️row-press/🟦️.ts";
import cases from "./🔣️.json";

for (const row of cases) {
  test(row.name, () => {
    expect(treeRowPressV1(Object.fromEntries(row.modifiers.map((key) => [key, true])), row.pickable, row.togglable) as string).toBe(row.press);
  });
}
