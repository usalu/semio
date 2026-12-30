import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { MessageChannel } from "node:worker_threads";
import fixture from "./update-channels.json" with { type: "json" };

test("update releases every tab deadline and message channel before a retry", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const declarations = source.slice(source.indexOf("const tabsUnavailable ="), source.indexOf("class CacheWriteRefusal"));
  const deadlineCode = source.slice(source.indexOf("const bounded ="), source.indexOf("const boundedCache ="));
  const code = declarations + deadlineCode + source.slice(source.indexOf("const prepared ="), source.indexOf('self.addEventListener("install"'));
  const allPorts = new Set<MessageChannel>();
  const senderPorts = new Set<MessageChannel["port1"]>();
  const timers = new Map<number, () => void>();
  let next = 0, activations = 0, clients: Array<{postMessage: (message: {type: string}, ports: MessageChannel["port2"][]) => void}> = [];
  let deadlineSet: () => void;
  class TrackedChannel extends MessageChannel {
    constructor() {
      super();
      allPorts.add(this);
      senderPorts.add(this.port1);
      const close = this.port1.close.bind(this.port1);
      this.port1.close = () => { senderPorts.delete(this.port1); close(); };
    }
  }
  const update = new Script(code + "\nupdate;").runInNewContext({
    AbortController, MessageChannel: TrackedChannel,
    setTimeout: (callback: () => void) => { timers.set(++next, callback); deadlineSet(); return next; },
    clearTimeout: (id: number) => timers.delete(id),
    windows: async () => clients,
    self: { skipWaiting: async () => { activations++; } },
  }) as () => Promise<void>;
  try {
    for (const step of fixture) {
      clients = step.outcomes.map(outcome => ({
        postMessage({ type }, [port]) {
          assert.equal(type, "semio.prepare");
          if (outcome === "throw") throw new Error("tab disappeared while posting");
          if (outcome !== "pending") port!.postMessage(outcome === "ready");
        },
      }));
      const scheduled = new Promise<void>(resolve => { deadlineSet = resolve; });
      const updated = update().then(() => true, () => false);
      if (step.expire) {
        await scheduled;
        const deadline = timers.values().next().value;
        assert.ok(deadline);
        deadline();
      }
      assert.equal(await updated, step.activated);
      assert.equal(activations, Number(step.activated));
      assert.equal(timers.size, 0, `deadlines after ${step.outcomes.join(", ")}`);
      assert.equal(senderPorts.size, 0, `ports after ${step.outcomes.join(", ")}`);
    }
  } finally {
    for (const channel of allPorts) {
      channel.port1.close();
      channel.port2.close();
    }
  }
});
