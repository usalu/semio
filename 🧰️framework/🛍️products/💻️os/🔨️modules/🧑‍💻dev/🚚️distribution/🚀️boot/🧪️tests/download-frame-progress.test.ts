import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./download-frame-progress.json" with { type: "json" };

for (const scenario of fixture.scenarios) test(`startup download progress handles ${scenario}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const source = script.slice(script.indexOf("const startupCache ="), script.indexOf("/** 🗄️ Whether this browser"));
  type Progress = { done: number; total: number };
  type Notice = { text: string; done?: number; action: { run: () => void }; alternate: { run: () => void } };
  const notices: Notice[] = [], frames = new Map<number, () => void>();
  const transfer = Promise.withResolvers<void>(), complete = Promise.withResolvers<void>();
  let next = 0, progress!: (stats: Progress) => void, signal!: AbortSignal;
  const done = new Script(source + "\ndownload({files:[{path:'draw.wasm',bytes:" + fixture.total + "}]});").runInNewContext({
    AbortController, setTimeout, clearTimeout, BASE: "https://draw.example/",
    caches: { open: async () => ({}) }, show: (notice: Notice) => notices.push(notice),
    fillReleaseV1: (_: unknown, options: { progress: typeof progress; signal: AbortSignal }) => {
      ({ progress, signal } = options);
      transfer.resolve();
      return complete.promise;
    },
    requestAnimationFrame: (frame: () => void) => { frames.set(++next, frame); return next; },
    cancelAnimationFrame: (key: number) => frames.delete(key),
  }) as Promise<boolean>;
  const flush = () => {
    assert.equal(frames.size, 1);
    const [key, frame] = [...frames][0]!;
    frames.delete(key);
    frame();
  };
  try {
    await transfer.promise;
    for (const done of fixture.burst) progress({ done, total: fixture.total });
    assert.equal(notices.length, 1);
    flush();
    assert.equal(notices.length, 2);
    assert.equal(notices.at(-1)?.done, fixture.burst.at(-1));

    progress({ done: fixture.next, total: fixture.total });
    if (scenario !== "verification") {
      const stale = [...frames.values()][0]!;
      if (scenario === "finish pending paint") {
        complete.resolve();
        assert.equal(await done, true);
        assert.equal(signal.aborted, false);
      } else {
        notices.at(-1)!.action.run();
        assert.equal(notices.at(-1)?.text, "cancelled");
        notices.at(-1)!.alternate.run();
        assert.equal(await done, false);
        assert.equal(signal.aborted, true);
      }
      assert.equal(frames.size, 0);
      const rendered = notices.length;
      stale();
      assert.equal(notices.length, rendered);
      return;
    }
    progress({ done: fixture.total, total: fixture.total });
    flush();
    assert.equal(notices.at(-1)?.text, "verifyingDownload");
    assert.equal(notices.at(-1)?.done, fixture.total);
    assert.equal(signal.aborted, false);
    assert.equal(frames.size, 0);

    progress({ done: fixture.total, total: fixture.total });
    assert.equal(frames.size, 0);
    notices.at(-1)!.alternate.run();
    assert.equal(await done, false);
    assert.equal(signal.aborted, true);
    assert.equal(frames.size, 0);
  } finally { complete.resolve(); }
});
