import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {produce} from "immer";
import fixture from "./row-carry-handback.json";

const root = resolve(import.meta.dirname, "../../../../../../..");
const source = readFileSync(resolve(root, "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native/🧱️row/📋️carry/🦀️.rs"), "utf8");
const sourceAuthority = readFileSync(resolve(root, "🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🦀️.rs"), "utf8");

test("row carry keeps the original source until its handback header is cleared", () => {
  let state = {held: false, transferred: false};
  for (const turn of fixture.turns) {
    state = produce(state, draft => {
      draft.held ||= turn.output;
      if (draft.held && turn.empty) { draft.held = false; draft.transferred = true; }
    });
    expect(state.transferred).toBe(turn.empty);
    if (turn.output && !turn.empty) expect(state.held).toBe(true);
  }
  const handback = source.slice(source.indexOf("pub fn take(&mut self"));
  expect(handback).toContain("self.source.get().is_some_and(|source|source.terminal_is_empty())");
  expect(handback.indexOf("source.terminal_is_empty()") < handback.indexOf("self.next.take()")).toBe(true);
  expect(source.slice(source.indexOf("pub fn take_quote"), source.indexOf("pub fn take(&mut self"))).toContain("source.next_take_work_demand(body)?");
  const native = sourceAuthority.slice(sourceAuthority.indexOf("fn take_authority_native"), sourceAuthority.indexOf("pub fn requires_take_original_birth"));
  expect(native.indexOf("return self.clear_return_owner(effect)")).toBeLessThan(native.indexOf("if output.is_some()"));
  expect(native).toContain("owner.take_value_step(output,effect)");
});
