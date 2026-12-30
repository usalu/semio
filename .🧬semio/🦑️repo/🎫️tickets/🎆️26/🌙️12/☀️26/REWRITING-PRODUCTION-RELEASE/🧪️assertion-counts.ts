import { afterEach, expect } from "vitest";
import { appendFileSync } from "node:fs";
afterEach(() => {
  const state = expect.getState();
  appendFileSync(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/REWRITING-PRODUCTION-RELEASE/🗑️generated/window-panel-assertions.jsonl", JSON.stringify({ name: state.currentTestName, count: state.assertionCalls }) + "\n");
});
