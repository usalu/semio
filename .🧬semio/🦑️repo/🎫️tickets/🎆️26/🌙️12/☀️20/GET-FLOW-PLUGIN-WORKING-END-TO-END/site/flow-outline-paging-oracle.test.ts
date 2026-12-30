import { expect, test } from "bun:test";
import Ajv from "ajv";
import lodash from "lodash";
import fixture from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🌳️outline/📄️paging.json" with { type: "json" };
import schema from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🌳️outline/📄️paging.schema.json" with { type: "json" };

test("page cases match independent lodash window operations", () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const nodes = lodash.range(fixture.total).map((i: number) => `node${i}`);
  for (const row of fixture.cases) {
    const anchor = Math.max(0, lodash.findIndex(nodes, (id: string) => row.selection.includes(id)));
    const requested = row.page?.anchor === (row.selection[0] ?? "") ? row.page.offset : Math.max(0, anchor - fixture.step);
    const offset = lodash.clamp(requested, 0, Math.max(0, fixture.total - fixture.limit));
    expect(offset).toBe(row.offset);
    expect(lodash.slice(nodes, offset, offset + fixture.limit)).toHaveLength(fixture.limit);
  }
});
