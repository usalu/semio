import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/";
const source = readFileSync(root + "🖼️thumbnail/🌐️browser/🟦️.ts", "utf8");
const cases = JSON.parse(readFileSync(root + "🧪️tests/🧫️fixtures/🖼️thumbnail/🔣️.json", "utf8")).visibility;
const text = source.slice(source.indexOf("const whenIdle ="), source.indexOf("/** 🙅️"));
assert(text.startsWith("const whenIdle ="));
const js = new Bun.Transpiler({ loader: "ts" }).transformSync(text + "\nreturn whenIdle;");
for (const row of cases) {
  const listeners = new Set(), idle = new Map(), timers = new Map();
  let hidden = row.hidden, id = 0, calls = 0;
  const document = { get visibilityState() { return hidden ? "hidden" : "visible"; }, addEventListener: (_, fn) => listeners.add(fn), removeEventListener: (_, fn) => listeners.delete(fn) };
  const window = { setTimeout: fn => (timers.set(++id, fn), id), clearTimeout: n => timers.delete(n), requestIdleCallback: fn => (idle.set(++id, fn), id), cancelIdleCallback: n => idle.delete(n) };
  const whenIdle = new Function("window", "document", "THUMBNAIL_POLICY_V1", js)(window, document, {settleMilliseconds:1,idleTimeoutMilliseconds:1});
  const cancel = whenIdle(() => calls++);
  for (const fn of timers.values()) fn(); timers.clear();
  for (const [key, fn] of [...idle]) { idle.delete(key); fn(); }
  assert.equal(calls, row.before, row.name);
  if (row.cancel) cancel();
  hidden = false; for (const fn of [...listeners]) fn();
  for (const [key, fn] of [...idle]) { idle.delete(key); fn(); }
  assert.equal(calls, row.after, row.name);
  cancel(); assert.equal(listeners.size, 0); assert.equal(idle.size, 0);
}
{
  const listeners = new Set(), idle = new Map(); let hidden = false, callback, calls = 0, id = 0;
  const document = { get visibilityState() { return hidden ? "hidden" : "visible"; }, addEventListener: (_, fn) => listeners.add(fn), removeEventListener: (_, fn) => listeners.delete(fn) };
  const window = { setTimeout: fn => (callback = fn, 1), clearTimeout: () => {}, requestIdleCallback: fn => (idle.set(++id, fn), id), cancelIdleCallback: n => idle.delete(n) };
  const whenIdle = new Function("window", "document", "THUMBNAIL_POLICY_V1", js)(window, document, {settleMilliseconds:1,idleTimeoutMilliseconds:1});
  const cancel = whenIdle(() => calls++); callback(); hidden = true;
  for (const [key, fn] of [...idle]) { idle.delete(key); fn(); }
  assert.equal(calls, 0); hidden = false; for (const fn of [...listeners]) fn();
  for (const [key, fn] of [...idle]) { idle.delete(key); fn(); }
  assert.equal(calls, 1); cancel(); assert.equal(listeners.size, 0);
}
console.log(`Passed ${cases.length + 1} source-backed visibility cases`);
