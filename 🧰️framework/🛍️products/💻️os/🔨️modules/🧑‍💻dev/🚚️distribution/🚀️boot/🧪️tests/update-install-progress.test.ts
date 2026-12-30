import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import scenarios from "./update-install-progress.json" with { type: "json" };

type Notice = { text: string; busy?: boolean; done?: number; action?: { label: string; run: () => void } };

for (const row of scenarios) test(`early update installation: ${row.name}`, async () => {
  const page = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = page.slice(page.indexOf("let themeTimer;"), page.indexOf("const release ="))
    + page.slice(page.indexOf("const offer ="), page.indexOf("const keepTheRest ="));
  const { window } = new JSDOM();
  const posts: string[] = [];
  let refuse = row.refuseOnce;
  const worker = Object.assign(new window.EventTarget(), {
    state: "installing",
    postMessage({ type }: { type: string }) {
      if (refuse) { refuse = false; throw new window.DOMException("Worker message unavailable", "InvalidStateError"); }
      posts.push(type);
    },
  });
  const workers = Object.assign(new window.EventTarget(), {
    controller: row.controlled ? {} : null, startMessages() {},
  });
  const registration = Object.assign(new window.EventTarget(), {
    waiting: null as typeof worker | null, installing: row.existing ? worker : null as typeof worker | null,
  });
  const context = {
    registration, navigator: { serviceWorker: workers }, view: row.foreground ? { text: "savingBeforeReload" } as Notice : null,
    render() {}, setInterval: () => 1, clearInterval() {}, console: { warn() {} },
  };
  const emitProgress = (done: number) => {
    const event = new window.Event("message");
    Object.assign(event, { data: { type: "semio.progress", done, total: 10 }, source: worker });
    workers.dispatchEvent(event);
  };
  try {
    const dismiss = new Script(boot + "\noffer(registration); () => show(null);").runInNewContext(context) as () => void;
    if (!row.existing) {
      registration.installing = worker;
      registration.dispatchEvent(new window.Event("updatefound"));
    }
    const current = () => context.view;
    assert.equal(current()?.text ?? null, row.before);
    if (!row.controlled) {
      emitProgress(4);
      assert.equal(current(), null);
      return;
    }
    if (row.foreground) {
      emitProgress(4);
      assert.equal(current()?.text, "savingBeforeReload");
      if (row.finishWhileSaving) {
        registration.waiting = worker;
        registration.installing = null;
        worker.state = "installed";
        worker.dispatchEvent(new window.Event("statechange"));
        assert.equal(current()?.text, "savingBeforeReload");
        dismiss();
        assert.equal(current()?.text, "update");
        return;
      }
      dismiss();
      assert.equal(current()?.done, 4);
    } else assert.equal(current()?.busy, true);
    assert.equal(current()?.text, "updating");
    const cancel = current()?.action;
    assert.equal(cancel?.label, "cancel");
    assert.ok(cancel);
    if (row.retire) {
      workers.controller = {};
      dismiss();
      cancel.run();
      emitProgress(8);
      assert.deepEqual(posts, []);
      assert.equal(current(), null);
      return;
    }
    assert.doesNotThrow(() => cancel.run());
    if (row.refuseOnce) {
      assert.equal(current()?.text, "updating");
      assert.deepEqual(posts, []);
      cancel.run();
    }
    assert.deepEqual(posts, ["semio.cancel"]);
    assert.equal(current(), null);
    emitProgress(8);
    assert.equal(current(), null);
    if (row.foreground) {
      registration.waiting = worker;
      registration.installing = null;
      worker.state = "installed";
      worker.dispatchEvent(new window.Event("statechange"));
      assert.equal(current()?.text, "update");
    }
  } finally { window.close(); }
});
