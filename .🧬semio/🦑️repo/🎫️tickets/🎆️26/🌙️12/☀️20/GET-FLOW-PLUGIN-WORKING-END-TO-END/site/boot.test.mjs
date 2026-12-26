import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

const source = readFileSync(new URL("./boot.js", import.meta.url), "utf8");
const fixture = readFileSync(new URL("./boot-cases.json", import.meta.url), "utf8");
const paths = ["/first", "/shared", "/second"];

function harness(overrides) {
  const download = runInNewContext(
    source.replace("/*SITE*/null", () => fixture).replace(/start\(\);\s*$/u, "download;"),
    { navigator: { languages: ["en"] }, AbortController, Blob, Response, URL, performance, ...overrides },
  );
  const view = { bar: {}, say() {} };
  return { run: () => download(view), bar: view.bar };
}

test("downloads unique program parts concurrently and reports their combined size", async () => {
  const calls = [];
  let release;
  const ready = new Promise((resolve) => { release = resolve; });
  const { run, bar } = harness({
    fetch: async (path) => {
      calls.push(path);
      await ready;
      return new Response("OK");
    },
  });
  const loading = run();
  await new Promise((resolve) => setTimeout(resolve, 0));
  const started = calls.length;
  release();
  await loading;
  assert.equal(started, paths.length);
  assert.deepEqual(calls, paths);
  assert.deepEqual(bar, { max: 6, value: 6 });
});

test("loads from the network when a cache read fails", async () => {
  const calls = [];
  const { run } = harness({
    caches: { open: async () => ({
      keys: async () => [],
      match: async () => { throw new Error("cache unavailable"); },
      put: async () => {},
    }) },
    fetch: async (path) => { calls.push(path); return new Response("OK"); },
  });
  await run();
  assert.deepEqual(calls, paths);
});

test("stops sibling downloads after an incomplete program part", async () => {
  const cancelled = [];
  const { run } = harness({
    fetch: async (path, { signal } = {}) => {
      if (path === "/first") return new Response("x");
      return new Promise((_, reject) => {
        signal.addEventListener("abort", () => { cancelled.push(path); reject(signal.reason); }, { once: true });
      });
    },
  });
  await assert.rejects(run(), /incomplete \/first/u);
  assert.deepEqual(cancelled, paths.slice(1));
});
