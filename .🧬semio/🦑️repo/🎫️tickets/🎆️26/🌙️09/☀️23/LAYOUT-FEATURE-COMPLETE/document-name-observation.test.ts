import test from "node:test";
import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import { observeBrowserDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/📛️name/🟦️.ts";
import fixture from "./document-name-observation-fixture.json" with { type: "json" };

test("the shell document title follows current metadata and stops when closed", async () => {
  const { window } = new JSDOM();
  const changes = new window.EventTarget();
  type Rows = readonly { id: string; name: string }[];
  const reads: Array<{ resolve: (rows: Rows) => void; reject: (error: Error) => void }> = [];
  const received: Array<string | null> = [];
  const library = {
    list: () => new Promise<Rows>((resolve, reject) => reads.push({ resolve, reject })),
    subscribe(listener: () => void) {
      changes.addEventListener("change", listener);
      return () => changes.removeEventListener("change", listener);
    },
  };
  let stop = () => {};
  try {
    for (const step of fixture.steps) {
      if (step.watch) stop = observeBrowserDocumentNameV1(library, fixture.key, name => received.push(name));
      if (step.notify) changes.dispatchEvent(new window.Event("change"));
      if (step.read !== undefined) {
        const request = reads[step.read];
        assert.ok(request);
        if (step.error) request.reject(new Error(step.error));
        else request.resolve(step.rows ?? []);
      }
      if (step.unwatch) stop();
      await Promise.resolve();
    }
    assert.deepEqual(received, fixture.expected);
    assert.equal(reads.length, 5);
  } finally {
    window.close();
  }
});
