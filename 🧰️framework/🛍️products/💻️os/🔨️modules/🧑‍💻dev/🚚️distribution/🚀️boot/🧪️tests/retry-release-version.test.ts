import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import fixture from "./retry-release-version.json" with { type: "json" };

for (const scenario of fixture) test(`retries a first download after ${scenario.failure}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const download = script.slice(script.indexOf("const startupCache ="), script.indexOf("/** 🗄️ Whether this browser"));
  const reload = script.slice(script.indexOf("const prepareUpdate ="), script.indexOf("const boot ="));
  type Action = { label: string; run: () => void };
  type Notice = { text: string; action?: Action; alternate?: Action };
  const failed = Promise.withResolvers<Notice>(), saved = Promise.withResolvers<void>();
  let attempts = 0, reloads = 0, preparations = 0;
  const target = new EventTarget();
  target.addEventListener("semio:before-update", event => {
    preparations++;
    (event as CustomEvent<{waitUntil(pending: Promise<void>): void}>).detail.waitUntil(saved.promise);
  });
  const result = new Script(download + reload + "\ndownload({ version: 'a'.repeat(64), files: [] });").runInNewContext({
    AbortController, CustomEvent, setTimeout, clearTimeout, window: target, BASE: "https://draw.example/",
    location: { reload() { reloads++; } },
    caches: { open: async () => ({}) },
    fillReleaseV1: async () => { if (++attempts === 1) throw Error(scenario.failure); },
    show: (notice: Notice) => { if (notice.text === "failed") failed.resolve(notice); },
    console: { error() {}, warn() {} },
  }) as Promise<boolean>;
  const notice = await failed.promise;
  assert.equal(notice.action?.label, "retry");
  assert.equal(notice.alternate?.label, "online");
  try {
    notice.action!.run();
    await setImmediate();
    assert.equal(reloads, 0);
    assert.equal(preparations, Number(scenario.reload));
    assert.equal(attempts, scenario.reload ? 1 : 2);
    saved.resolve();
    await setImmediate();
    assert.equal(reloads, Number(scenario.reload));
    if (!scenario.reload) assert.equal(await result, true);
  } finally { notice.alternate!.run(); saved.resolve(); await result; }
});
