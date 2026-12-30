import { expect, test } from "bun:test";
import replay from "./browser-archive-fencing.json";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { createBrowserArchiveLaneV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";

test("the archive transport fences stale writers and keeps confirmed checkpoint bytes", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1(), { now: () => 1 });
  const tabs = new Map(["a", "b"].map(key => [key, createBrowserArchiveLaneV1(async () => store)]));
  const epochs = new Map<string, number>();
  const encoder = new TextEncoder();
  for (const [tab, step, expected, body] of replay.steps) {
    const key = String(tab);
    if (step === "claim") {
      const epoch = await store.claim(replay.document);
      epochs.set(key, epoch);
      expect(epoch).toBe(expected);
      continue;
    }
    const lane = tabs.get(key)!;
    const response = await lane.request(replay.document, step === "write" ? {
      method: "PUT",
      body: encoder.encode(String(body)),
      epoch: epochs.get(key),
    } : undefined);
    expect(response.status).toBe(expected);
    if (step === "read") expect(await response.text()).toBe(body);
    if (expected === 409) expect(response.headers.get("X-Semio-Refusal")).toBe("conflict");
    if (expected === 423) expect(response.headers.get("X-Semio-Refusal")).toBe("follower");
  }
  expect((await store.read(replay.document))?.revision).toBe(replay.history.length);
  expect(new TextDecoder().decode((await store.previous(replay.document))!)).toBe(replay.history[0]);
  expect(await store.prove(replay.document, encoder.encode(replay.history[1]!))).toBe(true);
  expect(new TextDecoder().decode((await store.proven(replay.document))!.bytes)).toBe(replay.history[1]);
});
