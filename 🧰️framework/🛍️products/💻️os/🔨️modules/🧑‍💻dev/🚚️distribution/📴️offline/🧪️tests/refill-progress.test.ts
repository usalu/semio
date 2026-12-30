import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./refill-progress.json" with { type: "json" };

for (const row of fixture.scenarios) test(
  row.cancel ? "cancelling refill discards progress queued behind tab discovery" : "rapid refill progress coalesces tab discovery",
  async () => {
    const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
    const release = Promise.withResolvers<void>(), visited = Promise.withResolvers<void>();
    const messages: { type: string; done?: number; total?: number }[] = [];
    let discoveries = 0;
    let handleMessage!: (event: unknown) => void;
    const total = fixture.step * fixture.ticks;
    new Script(script).runInNewContext({
      RELEASE: { files: [] }, AbortController, URL, setTimeout, clearTimeout,
      self: {
        location: { href: "https://draw.example/semio-offline.js" },
        addEventListener(type: string, handler: typeof handleMessage) {
          if (type === "message") handleMessage = handler;
        },
        clients: { matchAll: async () => {
          if (++discoveries === 1) {
            visited.resolve();
            await release.promise;
          }
          return [{
            url: "https://draw.example/",
            postMessage: (message: typeof messages[number]) => messages.push({ ...message }),
          }];
        } },
      },
      caches: { open: async () => ({}) },
      fetch: async () => new Response(),
      fillReleaseV1: async (_: unknown, options: {
        fetchFile: () => Promise<Response>;
        progress: (value: { done: number; total: number }) => void;
      }) => {
        await options.fetchFile();
        for (let tick = 1; tick <= fixture.ticks; tick++) options.progress({ done: fixture.step * tick, total });
      },
      console: { warn() {} },
    });
    const dispatch = (type: string) => {
      let task!: Promise<void>;
      handleMessage({ data: { type }, waitUntil: (work: Promise<void>) => { task = work; } });
      return task;
    };
    const task = dispatch("semio.rest");
    await visited.promise;
    assert.deepEqual(messages, []);
    const cancelled = row.cancel ? dispatch("semio.rest-cancel") : undefined;
    release.resolve();
    await Promise.all([task, cancelled]);
    assert.equal(discoveries, row.discoveries);
    assert.deepEqual(messages.map(message => message.type), row.notices);
    if (!row.cancel) assert.deepEqual(messages[1], { type: "semio.rest-progress", done: total, total });
  },
);
