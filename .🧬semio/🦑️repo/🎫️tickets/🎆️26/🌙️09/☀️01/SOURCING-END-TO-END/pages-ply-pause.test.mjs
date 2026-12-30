import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { installPlyTransferPause } from "./pages-ply-pause.mjs";
import { pointCloudPlacementFixture } from "./pages-point-cloud-sample.mjs";

const law = JSON.parse(readFileSync(new URL("./pages-ply-pause.json", import.meta.url), "utf8"));

test("the browser delay holds only the exact owned fixture transfer once and observes its retirement", () => {
  const previous = globalThis.Worker, previousLocation = globalThis.location;
  globalThis.location = { href: "https://example.test/" };
  class Worker { postMessage(message) { this.messages = (this.messages ?? 0) + 1; } terminate() { this.closed = true; } }
  globalThis.Worker = Worker;
  try {
    const bytes = Uint8Array.from(pointCloudPlacementFixture().bytes);
    installPlyTransferPause(Array.from(bytes));
    const other = new globalThis.Worker("/other.js"), first = new globalThis.Worker("/ply.js"), resumed = new globalThis.Worker("/ply.js");
    const unrelated = bytes.slice(); unrelated[0] ^= 1;
    other.postMessage(unrelated.buffer, [unrelated.buffer]);
    assert.equal(other.messages, law.unrelatedForwarded);
    const original = bytes.slice().buffer;
    first.postMessage(original, [original]);
    assert.deepEqual(globalThis.__pagesPlyPause(), law.initial);
    other.terminate();
    assert.equal(globalThis.__pagesPlyPause().retired, false);
    first.terminate();
    assert.equal(first.closed, true);
    assert.equal(globalThis.__pagesPlyPause().retired, true);
    const retry = bytes.slice().buffer;
    resumed.postMessage(retry, [retry]);
    assert.equal(resumed.messages, law.resumedForwarded);
  } finally { globalThis.Worker = previous; globalThis.location = previousLocation; delete globalThis.__pagesPlyPause; }
});
