/** ✂️ The text editor's own change ranges rebuild every edited source of the shared fixture, as `String.prototype.replace` does. */
import { expect, test } from "bun:test";
import { composeDraftStepV1 } from "../../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎬️scene/✂️text-splice/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const applied = (source: string, changes: readonly { offset: number; delete: number; insert: string }[]) => {
  const scalars = [...source];
  for (const change of [...changes].reverse()) scalars.splice(change.offset, change.delete, ...change.insert);
  return scalars.join("");
};

test.each(fixture.cases)("$name", ({ repeat, source, from, to }) => {
  const before = `${" ".repeat(repeat * 4)}${source}`;
  const after = before.replace(from, to);
  const changes = composeDraftStepV1([], before, after);
  expect(applied(before, changes)).toBe(after);
  expect(JSON.stringify(changes).length).toBeLessThan(128);
});
