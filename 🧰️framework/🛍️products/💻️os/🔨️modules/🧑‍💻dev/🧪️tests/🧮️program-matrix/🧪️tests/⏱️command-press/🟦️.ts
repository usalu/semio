import assert from "node:assert/strict";
import { test } from "bun:test";
import { clickCommandRow } from "../../🟦️.ts";

/** 🧫️ A page whose command row appears after two category tabs; it logs every fixed wait and click. */
function commandPanel(log: string[]) {
  let opened = 0;
  const locator = (selector: string) => {
    const tabs = selector.startsWith('[id^="command.category."]');
    const row = selector.includes('.groupObjects"]');
    const self = {
      first: () => self,
      count: async () => (row ? Number(opened >= 2) : 1),
      click: async () => {
        if (selector.startsWith('[id="command.category.')) opened += 1;
        log.push(`click ${selector}`);
      },
      evaluate: async () => [] as string[],
      evaluateAll: async () => (tabs ? ["command.category.a", "command.category.b"] : []),
    };
    return self;
  };
  return { locator, waitForTimeout: async (ms: number) => void log.push(`wait ${ms}`) };
}

test("the latency clock starts after every harness wait, at the row press", async () => {
  const log: string[] = [];
  assert.equal(await clickCommandRow(commandPanel(log) as never, "groupObjects", () => void log.push("clock")), "ok");
  const measured = log.slice(log.indexOf("clock") + 1);
  assert.equal(measured.length, 1);
  assert.match(measured[0]!, /^click .*groupObjects/);
  assert.equal(log.filter(entry => entry.startsWith("wait")).length, 3);
});
