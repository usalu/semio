import assert from "node:assert/strict";
import { test } from "node:test";
import { prepareInkImport } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost/🧺️ink-import-prepare/🟦️.ts";
import fixture from "./🧫️import-cancellation.json";

test("cancelling while the browser reads a picked file prevents its publication", async () => {
  const controller = new AbortController();
  const reason = new Error(fixture.cancellation);
  let stopped = false;
  class BrowserFileReader {
    result = fixture.content;
    onload?: () => void;
    onabort?: () => void;

    readAsText() {
      queueMicrotask(() => controller.abort(reason));
      queueMicrotask(() => {
        if (!stopped) this.onload?.();
      });
    }

    abort() {
      stopped = true;
      this.onabort?.();
    }
  }

  const browser = Object.getOwnPropertyDescriptor(globalThis, "FileReader");
  Object.defineProperty(globalThis, "FileReader", { value: BrowserFileReader, configurable: true });
  try {
    await assert.rejects(prepareInkImport(new File([fixture.content], fixture.name, { type: fixture.mediaType }), { signal: controller.signal }), (error) => error === reason);
    assert.equal(stopped, fixture.stopReading);
  } finally {
    if (browser) Object.defineProperty(globalThis, "FileReader", browser);
    else Reflect.deleteProperty(globalThis, "FileReader");
  }
});
