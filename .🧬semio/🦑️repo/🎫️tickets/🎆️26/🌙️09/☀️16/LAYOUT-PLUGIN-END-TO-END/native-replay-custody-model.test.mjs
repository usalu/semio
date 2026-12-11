import { readFileSync } from "node:fs";
import { test } from "node:test";
import assert from "node:assert/strict";

const fixture = JSON.parse(readFileSync(new URL("./native-replay-custody-vectors.json", import.meta.url), "utf8"));
const key = ({ instance, actor, job }) => [instance, actor, job].join("/");

test("original outcomes retain exact one-shot custody under capacity", () => {
  const held = new Map();
  const reserve = owner => {
    if (held.size === fixture.capacity || [...held.values()].some(entry => entry.owner.instance === owner.instance)) return false;
    held.set(key(owner), { owner, state: "reserved" });
    return true;
  };
  const publish = (owner, outcome) => {
    const entry = held.get(key(owner));
    assert.equal(entry?.state, "reserved");
    entry.state = "ready";
    entry.outcome = outcome;
  };
  const take = owner => {
    const id = key(owner), entry = held.get(id);
    if (entry?.state !== "ready") return undefined;
    held.delete(id);
    return entry.outcome;
  };
  assert.equal(reserve(fixture.owner), true);
  assert.equal(reserve(fixture.replacement), false);
  assert.equal(reserve(fixture.other), true);
  const outcome = { effect: fixture.effect, page: fixture.page, terminal: true };
  publish(fixture.owner, outcome);
  assert.equal(take(fixture.replacement), undefined);
  assert.deepEqual(take(fixture.owner), outcome);
  assert.equal(take(fixture.owner), undefined);
  assert.equal(held.size, 1);
});
