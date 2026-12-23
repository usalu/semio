/** 🧪️ Which tool use is refused and why, as the React host decides it; the codes are the notices the editor raises. */
import { expect, test } from "bun:test";
import fixture from "./🔣️.json";
import { toolRefusal, type Tool } from "../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🖌️tools/🟦️.ts";

test("every case is refused for its reason, and every reason has a notice code", () => {
  for (const row of fixture.cases) {
    const source = row.source ? { layerId: "a", point: [1, 1] as const, offset: null } : null;
    const refusal = toolRefusal(row.tool as Tool, { id: "a", locked: row.locked, content: row.content }, row.target as "pixels" | "mask", source);
    expect([row, refusal]).toEqual([row, row.refusal as typeof refusal]);
    if (refusal) expect(Object.keys(fixture.notices)).toContain(refusal);
  }
});
