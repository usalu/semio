import {test, expect} from "bun:test";
import {produce} from "immer";
import Ajv from "ajv";
import fixture from "./row-carry-repeat.fixture.json" with {type:"json"};
import schema from "./row-carry-repeat.schema.json" with {type:"json"};

test("private replacements accumulate and exact inverses replay in reverse", () => {
 expect(new Ajv().validate(schema, fixture)).toBe(true);
 const roots = [fixture.before];
 const inverse: typeof fixture.edits = [];
 for (const edit of fixture.edits) {
  const previous = roots.at(-1)!;
  inverse.push({rank: edit.rank, value: previous[edit.rank]!.value});
  roots.push(produce(previous, draft => { draft[edit.rank]!.value = edit.value; }));
 }
 expect(roots.at(-1)).toEqual(fixture.after);
 expect(roots[0]).toEqual(fixture.before);
 expect(roots.every(root => root[1] === fixture.before[1])).toBe(true);
 const restored = inverse.reverse().reduce((root, edit) => produce(root, draft => { draft[edit.rank]!.value = edit.value; }), roots.at(-1)!);
 expect(restored).toEqual(fixture.before);
 expect(inverse.at(-1)!.value).toBe(0.1);
});
