import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "./notice-lifetime.json" with { type: "json" };

test("launcher theme polling lives only while a notice is displayed", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const boot = source.slice(source.indexOf("const render ="), source.indexOf("const release ="));
  const { window } = new JSDOM("<main></main>");
  const { document } = window, panel = document.createElement("aside"), status = document.createElement("span");
  panel.append(status);
  const timers = new Map<number, () => void>();
  let next = 0, paints = 0;
  try {
    const show = new Script("let view = null;\n" + boot + "\nshow;").runInNewContext({
      document, panel, status, amount: document.createElement("span"), bar: document.createElement("progress"),
      actionButton: document.createElement("button"), alternateButton: document.createElement("button"), licences: document.createElement("a"), choices: [],
      say: (text: string) => text, paint: () => { paints++; },
      setInterval: (callback: () => void) => { timers.set(++next, callback); return next; },
      clearInterval: (id: number) => timers.delete(id),
    });
    for (const step of fixture) {
      show(step.notice === null ? null : { text: step.notice });
      assert.equal(timers.size, step.activeTimers);
      assert.equal(panel.isConnected, step.notice !== null);
      const before = paints;
      for (const run of timers.values()) run();
      assert.equal(paints - before, step.activeTimers);
    }
  } finally { window.close(); }
});
