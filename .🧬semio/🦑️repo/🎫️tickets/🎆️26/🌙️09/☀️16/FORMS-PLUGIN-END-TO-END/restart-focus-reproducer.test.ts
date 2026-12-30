/** 🧪️ Demonstrates the existing recovery seam that a restart contract must close. */
import { expect, test } from "bun:test";
import fixture from "./restart-focus-fixture.json" with { type: "json" };
import { createPendingInputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️pending-inputs/🟦️.ts";

test("same document and window can offer a previous response draft after remount", () => {
  const data = new Map<string, string>();
  const storage = { getItem: (key: string) => data.get(key) ?? null, setItem: (key: string, value: string) => void data.set(key, value), removeItem: (key: string) => void data.delete(key) };
  const key = JSON.stringify([fixture.document, fixture.window, "", fixture.node]);
  const old = createPendingInputsV1(storage, null, () => 1);
  old.edit(key, fixture.oldDraft, fixture.emptyValue);
  old.handOver();
  const remounted = createPendingInputsV1(storage, null, () => 2);
  const recovered = remounted.take(key, fixture.emptyValue);
  expect(recovered).toBe(fixture.oldDraft);
  expect(recovered).not.toBe(fixture.expectedAfterAcceptedRestart);
});
