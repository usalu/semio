import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { expect, test } from "vitest";
import { createPendingInputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️pending-inputs/🟦️.ts";

const root = "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✍️answering";
const schema = JSON.parse(readFileSync(root + "/🧬️single-draft/🔣️.json", "utf8"));
const fixture = JSON.parse(readFileSync(root + "/🧪️tests/🧫️fixtures/🔣️single-draft.json", "utf8"));
const validate = new Ajv().compile(schema);
const current = "1." + "a".repeat(64);
const encoded = (v: unknown) => JSON.stringify(v);
const memory = () => { const held = new Map<string, string>(); return { getItem: (key: string) => held.get(key) ?? null, setItem: (key: string, value: string) => void held.set(key, value), removeItem: (key: string) => void held.delete(key) }; };

test.each([3, 4])("one opaque semantic draft survives two reloads after %s edits", count => {
  const storage = memory(), scope = { key: "pet", windowId: "window", windowKindId: "forms-try" }, key = encoded(["document-a", "window", "field"]), otherKey = encoded(["document-b", "window", "field"]);
  let serial = 0; const owner = () => createPendingInputsV1(storage, null, () => 1_000, () => String(++serial));
  const published = encoded({ choiceRef: current });
  const edits = fixture.cases.slice(0, count).map((row: { input: unknown }) => encoded(JSON.parse(encoded(row.input).replace("$current", current))));
  const before = owner();
  const generations = edits.map((value: string) => { expect(validate(JSON.parse(value))).toBe(true); before.edit(key, value, published); return before.generationForCommit(key, value, scope)!; });
  const second = owner(); second.edit(otherKey, edits[2], published); second.generationForCommit(otherKey, edits[2], scope); second.handOver();
  before.handOver(); before.acknowledgeWindow("document-a", "window", "forms-try", [{ key: "pet", generation: generations[1] }]);
  for (let reload = 0; reload < 2; reload++) {
    const next = owner(), recovered = next.take(key, published);
    expect(recovered).toBe(edits.at(-1)); expect(validate(JSON.parse(recovered!))).toBe(true);
    next.edit(key, recovered!, published); expect(next.generationForCommit(key, recovered!, scope)).toBe(generations.at(-1)); next.handOver();
  }
  const kept = owner(); kept.acknowledgeWindow("document-a", "window", "forms-try", [{ key: "pet", generation: generations.at(-1)! }]);
  expect(owner().take(key, published)).toBeNull(); expect(owner().take(otherKey, published)).toBe(edits[2]);
});

test("the final JSON answer has an exact UTF-8 byte limit", () => {
  const max = 900_000, overhead = Buffer.byteLength(encoded({ other: "" }), "utf8");
  const at = encoded({ other: "a".repeat(max - overhead) }), over = encoded({ other: "a".repeat(max - overhead + 1) });
  for (const [value, expected] of [[at, max], [over, max + 1], [encoded({ other: "🐈‍⬛\n\"" }), 0]] as const) {
    const bytes = new TextEncoder().encode(value).length;
    expect(bytes).toBe(Buffer.byteLength(value, "utf8")); if (expected) expect(bytes).toBe(expected);
    expect(validate(JSON.parse(value))).toBe(true);
  }
  expect(Buffer.byteLength(at, "utf8") <= max).toBe(true); expect(Buffer.byteLength(over, "utf8") <= max).toBe(false);
});
