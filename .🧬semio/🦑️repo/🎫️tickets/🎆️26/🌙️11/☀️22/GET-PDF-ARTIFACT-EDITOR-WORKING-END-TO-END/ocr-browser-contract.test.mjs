import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRecognizer } from "./ocr-browser-adapter.mjs";
const cases = JSON.parse(await readFile(new URL("./ocr-browser-contract.json", import.meta.url)));
class FakeWorker {
  static made = [];
  constructor(url) { this.url = url; this.dead = false; this.sent = []; FakeWorker.made.push(this); }
  postMessage(packet) { this.sent.push(packet); }
  terminate() { this.dead = true; }
  reply(status, data = {}) { const p = this.sent.at(-1); this.onmessage({ data: { workerId: p.workerId, jobId: p.jobId, action: p.action, status, data } }); }
}
const make = () => createRecognizer({ baseUrl: "http://127.0.0.1:99/assets/", origin: "http://127.0.0.1:99", createWorker: url => new FakeWorker(url) });
const input = meta => ({ ...meta, bytes: new Uint8Array([137,80,78,71]) });
test("lazy, bounded, and single-owner", () => {
  const before = FakeWorker.made.length, adapter = make();
  assert.equal(FakeWorker.made.length, before);
  for (const invalid of cases.invalid) assert.throws(() => adapter.start(input(invalid)));
  const active = adapter.start(input(cases.valid));
  assert.throws(() => adapter.start(input(cases.valid)));
  assert.equal(active.cancel(), true);
  return assert.rejects(active.result, { name: "AbortError" });
});
test("stale completion cannot publish and close terminates", async () => {
  const adapter = make(), active = adapter.start(input(cases.valid)), worker = FakeWorker.made.at(-1);
  assert.equal(worker.sent[0].action, "load");
  active.cancel();
  assert.ok(worker.dead);
  worker.reply("resolve");
  await assert.rejects(active.result, { name: "AbortError" });
  assert.equal(active.cancel(), false);
});
test("foreign asset origin is refused", () => assert.throws(() => createRecognizer({ baseUrl: "https://bad.example/x/", origin: "http://127.0.0.1:99" })));
test("full worker exchange returns only the neutral word shape", async () => {
  const adapter = make(), updates = [], active = adapter.start(input(cases.valid), { onProgress: update => updates.push(update) }), worker = FakeWorker.made.at(-1);
  worker.reply("progress", { progress: 0.5 });
  worker.reply("resolve"); await Promise.resolve();
  assert.equal(worker.sent.at(-1).action, "loadLanguage"); worker.reply("resolve"); await Promise.resolve();
  assert.equal(worker.sent.at(-1).action, "initialize"); worker.reply("resolve"); await Promise.resolve();
  assert.equal(worker.sent.at(-1).action, "recognize");
  worker.reply("resolve", { blocks: [{ paragraphs: [{ lines: [{ words: [{ text: cases.word.text, confidence: cases.word.confidence, bbox: { x0: 20, y0: 20, x1: 90, y1: 60 } }] }] }] }] });
  assert.deepEqual((await active.result).words, [cases.word]);
  assert.equal(updates[0].fraction, 0.5);
  assert.ok(worker.dead);
});
test("cancel during recognition terminates the owned worker", async () => {
  const adapter = make(), active = adapter.start(input(cases.valid)), worker = FakeWorker.made.at(-1);
  for (const action of ["load", "loadLanguage", "initialize"]) { assert.equal(worker.sent.at(-1).action, action); worker.reply("resolve"); await Promise.resolve(); }
  assert.equal(worker.sent.at(-1).action, "recognize");
  active.cancel(); worker.reply("resolve", { blocks: [] });
  await assert.rejects(active.result, { name: "AbortError" }); assert.ok(worker.dead);
});
test("request bytes are bound at start", async () => {
  const adapter = make(), source = input(cases.valid), active = adapter.start(source), worker = FakeWorker.made.at(-1);
  source.bytes[0] = 0;
  for (const action of ["load", "loadLanguage", "initialize"]) { assert.equal(worker.sent.at(-1).action, action); worker.reply("resolve"); await Promise.resolve(); }
  assert.equal(worker.sent.at(-1).payload.image[0], 137);
  active.cancel(); await assert.rejects(active.result, { name: "AbortError" });
});
