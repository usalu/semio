import assert from "node:assert/strict";
import type { Locator } from "playwright";

/** 🧊️ Observes the mounted preview and the canonical World rows in the same window. */
export async function watchRawBrepPreview(world: Locator, previousRows: readonly string[]) {
  const watch = await world.evaluateHandle((root, before) => {
    const previewSelector = '[data-slot="world-pending-mesh"]';
    const rows = new Set(before);
    let landed = false;
    let shownBeforeLanding = false;
    const observe = () => {
      const current = JSON.parse(root.getAttribute("data-instances-json") ?? "[]") as { id: string }[];
      const visible = root.querySelector(previewSelector) !== null;
      landed ||= current.some(row => !rows.has(row.id));
      shownBeforeLanding ||= visible && !landed;
    };
    const observer = new MutationObserver(observe);
    observer.observe(root, { subtree: true, childList: true, attributes: true, attributeFilter: ["data-instances-json"] });
    return { finish() {
      observe();
      observer.disconnect();
      return { shownBeforeLanding, landed, retired: root.querySelector(previewSelector) === null };
    } };
  }, previousRows);
  return async () => {
    try {
      await world.locator('[data-slot="world-pending-mesh"]').waitFor({ state: "detached", timeout: 15_000 });
      const observed = await watch.evaluate(entry => entry.finish());
      assert.deepEqual(observed, { shownBeforeLanding: true, landed: true, retired: true },
        "the exact World must show the raw BRep preview before the new representation lands and retire it afterward");
    } finally { await watch.dispose(); }
  };
}
