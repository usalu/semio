import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import fixture from "./🔣️.json" with { type: "json" };
import { mountWhileDocumentActive, onDocumentExit } from "../../🟦️.ts";

for (const vector of fixture.cases) {
  test(vector.id, () => {
    const { window } = new JSDOM();
    const hide = (persisted: boolean) => window.dispatchEvent(new window.PageTransitionEvent("pagehide", { persisted }));
    let disposals = 0;
    const remove = onDocumentExit(window, () => {
      disposals++;
      if ("reenter" in vector && vector.reenter && disposals === 1) hide(false);
    });
    try {
      const observed = vector.actions.map(action => {
        if (action.event === "remove") remove();
        else hide("persisted" in action && action.persisted);
        return disposals;
      });
      expect(observed).toEqual(vector.disposals);
    } finally {
      remove();
      window.close();
    }
  });
}

for (const vector of fixture.mounts) {
  test(vector.id, async () => {
    const { window } = new JSDOM();
    const hide = (persisted: boolean) => window.dispatchEvent(new window.PageTransitionEvent("pagehide", { persisted }));
    const ready = Promise.withResolvers<{ dispose(): void; marker: string }>();
    let disposals = 0;
    let signal: AbortSignal | undefined;
    let result: Awaited<typeof ready.promise> | undefined;
    const mount = mountWhileDocumentActive(window, (lifetime) => {
      signal = lifetime;
      return ready.promise;
    });
    try {
      const observed: number[] = [];
      const aborted: boolean[] = [];
      for (const action of vector.actions) {
        if (action === "ready") {
          ready.resolve({ dispose: () => { disposals++; }, marker: "mounted" });
          result = await mount;
          expect(result.marker).toBe("mounted");
        } else if (action === "reject") {
          ready.reject(new Error("boot failed"));
          await expect(mount).rejects.toThrow("boot failed");
        } else if (action === "manual") result?.dispose();
        else hide(action === "cache");
        observed.push(disposals);
        aborted.push(signal?.aborted === true);
      }
      expect(observed).toEqual(vector.disposals);
      expect(aborted).toEqual(vector.aborted);
    } finally {
      result?.dispose();
      window.close();
    }
  });
}
