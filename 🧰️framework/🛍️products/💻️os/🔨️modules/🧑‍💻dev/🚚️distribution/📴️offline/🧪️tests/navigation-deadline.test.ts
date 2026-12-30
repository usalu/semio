import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./navigation-fallback.json" with { type: "json" };

test("a slow navigation preserves the original request and discards a late response", async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const base = "https://draw.example/";
  const request = new Request(base + fixture.stalled.path, { redirect: "manual" });
  const network = Promise.withResolvers<Response>();
  const discarded = Promise.withResolvers<void>();
  let deadline = () => {}, cleared = false;
  const reply = new Script(script + "\nnavigationReply;").runInNewContext({
    RELEASE: { files: [] }, AbortController, URL,
    self: { location: { href: base + "semio-offline.js" }, addEventListener() {} },
    fetch: (received: Request, init?: RequestInit) => {
      assert.equal(received, request);
      assert.equal(init, undefined);
      return network.promise;
    },
    setTimeout: (callback: () => void, delay: number) => {
      assert.equal(delay, fixture.stalled.originDeadline);
      deadline = callback;
      return 1;
    },
    clearTimeout: () => { cleared = true; },
  });
  const expected = new Response("Pinned release", { status: fixture.stalled.workerStatus });
  const answering = reply(request, () => expected) as Promise<Response>;
  deadline();
  assert.equal(await answering, expected);
  assert.equal(cleared, true);
  network.resolve(new Response(new ReadableStream({ cancel: () => discarded.resolve() })));
  await discarded.promise;
});
