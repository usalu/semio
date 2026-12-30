import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { test } from "node:test";
import { Script } from "node:vm";
import scenarios from "./release-manifest-timeout.json" with { type: "json" };

for (const scenario of scenarios) test(`a stalled release manifest ${scenario.phase} gives Draw a retry`, { timeout: 2000 }, async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const release = source.slice(source.indexOf("const release ="), source.indexOf("const startupCache ="));
  const boot = source.slice(source.indexOf("const watchStart ="))
    .replace("import(entry.href)", "importEntry()")
    .replace("boot().catch", "const finishing = boot().catch");
  let pageState: { text: string; action?: { label: string; run: () => void } } | undefined;
  let deadline = 0, expire: (() => void) | undefined, cleared = 0, reloads = 0;
  let signal: AbortSignal | undefined;
  let reached!: () => void, disconnected!: () => void;
  const waiting = new Promise<void>(resolve => { reached = resolve; });
  const closed = new Promise<void>(resolve => { disconnected = resolve; });
  const server = createServer((_, response) => {
    response.on("close", disconnected);
    if (scenario.phase === "response") reached();
    else {
      response.writeHead(200, { "content-type": "application/json" });
      response.write('{"entry":');
    }
  });
  await once(server.listen(0, "127.0.0.1"), "listening");
  const base = `http://127.0.0.1:${(server.address() as { port: number }).port}/`;
  const running = new Script(release + boot + "\nfinishing;").runInNewContext({
    AbortController, URL, BASE: base, window: {}, navigator: {},
    describe() {}, remember() {}, browserSupportV1: () => "full",
    show: (state: typeof pageState) => { pageState = state; },
    location: { reload() { reloads++; } },
    fetch: async (url: URL, init: RequestInit) => {
      signal = init.signal ?? undefined;
      const response = await fetch(url, init);
      return { ok: response.ok, status: response.status, json: () => { reached(); return response.json(); } };
    },
    setTimeout: (callback: () => void, milliseconds: number) => { expire = callback; deadline = milliseconds; return 42; },
    clearTimeout: (id: number) => { assert.equal(id, 42); cleared++; },
    importEntry: () => assert.fail("A failed manifest must not start the editor"),
    console: { error() {} },
  }) as Promise<void>;
  try {
    await Promise.race([waiting, running.then(() => assert.fail("The manifest request did not start"))]);
    assert.equal(pageState?.text, "starting");
    assert.equal(deadline, scenario.deadlineMs);
    assert.ok(expire);
    expire();
    await Promise.all([running, closed]);
    assert.ok(signal?.aborted);
    assert.equal(cleared, 1);
    assert.equal(pageState?.text, "failed");
    assert.equal(pageState?.action?.label, "retry");
    assert.equal(reloads, 0);
    pageState?.action?.run();
    assert.equal(reloads, 1);
  } finally { server.closeAllConnections(); server.close(); await running; }
});
