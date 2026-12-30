import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "./update-owner.json" with { type: "json" };

test("only the current installing or waiting worker owns update notices and save requests", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const offer ="), source.indexOf("const keepTheRest ="));
  const { window } = new JSDOM();
  class Worker extends window.EventTarget {
    state = "installing";
    readonly name: string;
    constructor(name: string) {
      super();
      this.name = name;
    }
    postMessage(message: { requestId?: number }) { posts++; this.requestId = message.requestId; }
    requestId?: number;
    setState(state: string) { this.state = state; this.dispatchEvent(new window.Event("statechange")); }
  }
  let posts = 0, saves = 0, nextTimer = 0;
  const timers = new Map<number, { callback: () => void; delay: number }>();
  let notice: { text: string; done?: number; worker?: Worker; action?: {run(): void; disabled?: boolean} } | null = null;
  let previousInstallAction: (() => void) | undefined;
  const workers = { old: new Worker("old"), new: new Worker("new") };
  const registration = Object.assign(new window.EventTarget(), { installing: workers.old as Worker | null, waiting: null as Worker | null });
  const serviceWorker = Object.assign(new window.EventTarget(), { controller: {}, startMessages() {} });
  const replies: boolean[] = [];
  const show = (next: typeof notice) => { notice = next; };
  const context = {
    registration, navigator: { serviceWorker }, show,
    get view() { return notice; },
    prepareUpdate: async () => { saves++; },
    setTimeout: (callback: () => void, delay: number) => { timers.set(++nextTimer, { callback, delay }); return nextTimer; },
    clearTimeout: (id: number) => timers.delete(id),
  };
  const message = (type: string, worker: Worker, fields: object = {}) => {
    const event = new window.Event("message");
    Object.assign(event, { data: { type, ...fields }, source: worker, ports: [{ postMessage: (value: boolean) => replies.push(value) }] });
    serviceWorker.dispatchEvent(event);
  };
  try {
    new Script(boot + "\noffer(registration);").runInNewContext(context);
    for (const [index, step] of fixture.entries()) {
      const worker = workers[step.worker as keyof typeof workers];
      switch (step.action) {
        case "progress": message("semio.progress", worker, { done: worker === workers.new ? 1 : 7, total: 10 }); break;
        case "install":
          previousInstallAction = (notice as Parameters<typeof show>[0])?.action?.run;
          registration.installing = worker;
          registration.dispatchEvent(new window.Event("updatefound"));
          break;
        case "redundant": worker.setState("redundant"); break;
        case "installed":
          registration.installing = null;
          registration.waiting = worker;
          worker.setState("installed");
          break;
        case "refused": message("semio.update-refused", worker, { requestId: step.requestId ?? worker.requestId }); break;
        case "unavailable": message("semio.update-refused", worker, { unavailable: true, requestId: worker.requestId }); break;
        case "activation-failed": message("semio.update-refused", worker, { activation: true, requestId: worker.requestId }); break;
        case "timeout": {
          const timer = [...timers.values()][0];
          assert.equal(timer?.delay, step.delay);
          timer.callback();
          break;
        }
        case "prepare": message("semio.prepare", worker); await Promise.resolve(); break;
        case "replace": registration.waiting = worker; break;
        case "cancel": previousInstallAction?.(); break;
        case "retry": (notice as Parameters<typeof show>[0])?.action?.run(); break;
        case "foreground": show({ text: "stale" }); break;
      }
      const current = notice as Parameters<typeof show>[0];
      assert.equal(current?.text, step.notice, `step ${index}: notice`);
      assert.equal(!!current?.action?.disabled, step.notice === "preparingUpdate", `step ${index}: action availability`);
      if (step.done !== undefined) assert.equal(current?.done, step.done, `step ${index}: progress`);
      if (step.saves !== undefined) assert.equal(saves, step.saves, `step ${index}: saves`);
      assert.equal(current?.worker?.name ?? null, step.owner, `step ${index}: worker`);
      if (step.posts !== undefined) assert.equal(posts, step.posts, `step ${index}: posts`);
    }
    assert.deepEqual(replies, [true]);
    assert.equal(timers.size, 0);
  } finally { window.close(); }
});
