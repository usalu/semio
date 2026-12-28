import { expect, test } from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import shortcuts from "../🧫️fixtures/⌨️shortcuts.json";
import { argumentShortcutKeysV1, contextPickV1 } from "../../🟦️.ts";

test("a right-click selects an unselected hit and keeps a multi-selection that holds it", () => {
  for (const row of fixture.cases) {
    const pick = contextPickV1(row.pick ? fixture.pick : null, row.hit, row.selected);
    expect(pick === null ? null : JSON.parse(pick.args.targets)).toEqual(row.selects === null ? null : [{ granularity: fixture.pick.granularity, id: row.selects }]);
  }
});

test("a row with arguments shows the chord of the binding that passes them, else none", () => {
  for (const row of shortcuts.cases) expect(argumentShortcutKeysV1(shortcuts.bindings, row.action, row.args) ?? null).toBe(row.keys);
});
