import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "./🔣️.json";
import { mountWhileDocumentActive, onDocumentExit } from "../🟦️.ts";

for (const row of fixture) {
  test(`pagehide restores the document until its first exit ${row.events.join(",")}`, () => {
    const { window } = new JSDOM();
    let exits = 0;
    const remove = onDocumentExit(window, () => { exits++; });
    try {
      for (const persisted of row.events) {
        window.dispatchEvent(new window.PageTransitionEvent("pagehide", { persisted }));
      }
      expect(exits).toBe(row.exits);
    } finally {
      remove();
      window.close();
    }
  });

  test(`pagehide handles an editor that mounts after navigation ${row.events.join(",")}`, async () => {
    const { window } = new JSDOM();
    const completion = Promise.withResolvers<{ dispose: () => void }>();
    let disposals = 0;
    let signal: AbortSignal | undefined;
    const mounting = mountWhileDocumentActive(window, active => {
      signal = active;
      return completion.promise;
    });
    try {
      for (const persisted of row.events) {
        window.dispatchEvent(new window.PageTransitionEvent("pagehide", { persisted }));
      }
      expect(signal?.aborted).toBe(row.exits > 0);
      completion.resolve({ dispose: () => { disposals++; } });
      const mounted = await mounting;
      expect(disposals).toBe(row.exits);
      mounted.dispose();
      mounted.dispose();
      expect(disposals).toBe(1);
    } finally {
      window.close();
    }
  });
}
