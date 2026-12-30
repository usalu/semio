import { expect, it } from "vitest";
import { CatalogStore } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🟦️.ts";
import walker from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🚶️reference-walker/🔣️.json";

it("retains or restarts findings while a later reader stays", async () => {
  const entry = { id: "sample", category: "humans", title: walker.title } as never;
  const manifest = { categories: [{ id: "humans", folder: "humans" }], entries: [entry] } as never;
  let requested = 0;
  const store = new CatalogStore({ manifest: async () => manifest, category: async () => null, asset: async () => ({ asset: { ...walker, id: "sample", category: "humans" } as never }) }, (_asset, control) => {
    requested++;
    return new Promise((_resolve, reject) => control?.signal?.addEventListener("abort", () => reject(new DOMException("left", "AbortError")), { once: true }));
  });
  const first = new AbortController(), second = new AbortController();
  await store.loadAsset(entry, first.signal);
  await store.loadAsset(entry, second.signal);
  first.abort();
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(requested).toBeGreaterThan(1);
  second.abort();
});
