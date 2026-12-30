import assert from "node:assert/strict";
import { test } from "node:test";
import { browserDraftStorageV1, discardPublishedCheckpointV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/💾️draft-checkpoint/🟦️.ts";

test("draft checkpoints tolerate a browser denying access to session storage", () => {
  const original = Object.getOwnPropertyDescriptor(globalThis, "sessionStorage");
  const storage = {};
  try {
    Object.defineProperty(globalThis, "sessionStorage", { configurable: true, get: () => storage });
    assert.equal(browserDraftStorageV1(), storage);
    Object.defineProperty(globalThis, "sessionStorage", {
      configurable: true,
      get() { throw new DOMException("Storage access denied", "SecurityError"); },
    });
    assert.equal(browserDraftStorageV1(), null);
  } finally {
    if (original) Object.defineProperty(globalThis, "sessionStorage", original);
    else Reflect.deleteProperty(globalThis, "sessionStorage");
  }
});

test("a published draft is cleared before a later undo can replay it", () => {
  const values = new Map();
  const storage = {
    getItem: (key) => values.get(key) ?? null,
    removeItem: (key) => values.delete(key),
  };
  const key = "same-document-and-field";
  const saved = { base: "Old title", draft: "Published title" };
  values.set(key, JSON.stringify(saved));
  discardPublishedCheckpointV1(storage, key, saved.draft);
  assert.equal(values.has(key), false);

  const newer = { base: "Published title", draft: "Still typing" };
  values.set(key, JSON.stringify(newer));
  discardPublishedCheckpointV1(storage, key, saved.draft);
  assert.deepEqual(JSON.parse(values.get(key)), newer);
});
