import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./update-activation-deadline.json" with { type: "json" };

test("a waiting worker can retry after the browser loses its activation acknowledgement", async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const pending = new Map<number, { run: () => void; delay: number }>();
  const firstEntered = Promise.withResolvers<void>(), firstBrowser = Promise.withResolvers<void>();
  const replies: object[] = [];
  let next = 0, attempts = 0, scans = 0;
  let onMessage!: (event: unknown) => void;
  new Script(script).runInNewContext({
    RELEASE: { files: [] }, AbortController, URL,
    self: {
      location: { href: "https://draw.example/semio-offline.js" },
      clients: { matchAll: async () => { scans++; return []; } },
      skipWaiting: () => {
        if (++attempts === 1) { firstEntered.resolve(); return firstBrowser.promise; }
        return Promise.resolve();
      },
      addEventListener(type: string, handler: typeof onMessage) { if (type === "message") onMessage = handler; },
    },
    setTimeout: (run: () => void, delay: number) => { pending.set(++next, { run, delay }); return next; },
    clearTimeout: (id: number) => pending.delete(id),
  });
  const click = (requestId: number) => {
    let result!: Promise<unknown>;
    onMessage({
      data: { type: "semio.update", requestId },
      source: { postMessage: (message: object) => replies.push({ ...message }) },
      waitUntil: (work: typeof result) => { result = work; },
    });
    return result;
  };
  const initial = click(fixture.requestIds[0]!);
  try {
    assert.deepEqual([...pending.values()].map(timer => timer.delay), [fixture.tabDeadline]);
    await firstEntered.promise;
    const timers = [...pending.values()];
    assert.deepEqual(timers.map(timer => timer.delay), [fixture.activationDeadline]);
    timers[0]!.run();
    await initial;
    assert.deepEqual(replies, [fixture.firstRefusal]);

    await click(fixture.requestIds[1]!);
    assert.equal(scans, 2);
    assert.equal(attempts, 2);
    assert.deepEqual(replies, [fixture.firstRefusal]);
    assert.equal(pending.size, 0);
  } finally { firstBrowser.resolve(); }
});
