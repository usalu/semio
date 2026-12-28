/** 🎯️ The selection guard reads which layer the inspector shows from any control of the panel, not only from its rows. */
import { describe, expect, it } from "vitest";
import { inspectorTargetV1 } from "../../🟦️.tsx";
import rows from "./🧫️fixtures/🔣️.json";

describe("inspector target", () => {
  it.each(rows)("$name", (row) => {
    const nodes = new Map(row.bindings.map((binding, index) => [index, { component: { type: "input" }, bindings: [binding] }]));
    expect(inspectorTargetV1({ getState: () => ({ nodes }) } as never)).toBe(row.target);
  });
});
