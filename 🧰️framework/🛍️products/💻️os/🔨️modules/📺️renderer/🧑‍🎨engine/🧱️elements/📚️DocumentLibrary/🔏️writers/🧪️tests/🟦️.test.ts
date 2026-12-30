import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createBrowserDocumentWritersV1 } from "../🟦️.ts";
import cases from "./cases.json" with { type: "json" };

const phases = new Ajv().compile({ type: "array", uniqueItems: true, items: { enum: ["claim", "stage", "attach", "publish", "close", "release"] } });

test.each(cases)("$id", async ({ failure, order, kept }) => {
  const calls: string[] = [];
  const signal = new AbortController();
  const writer = createBrowserDocumentWritersV1({
    claim: async () => {
      calls.push("claim");
      if (failure === "claim") return undefined;
      return { epoch: 5, release: async () => { calls.push("release"); } };
    },
    request: async (_key, write) => {
      calls.push("stage");
      expect(write?.epoch).toBe(5);
      return new Response(null, { status: 200 });
    },
    identify: async (_key, epoch) => {
      calls.push("publish");
      expect(epoch).toBe(5);
      return new Response(null, { status: failure === "publish" ? 507 : 200 });
    },
  });
  const owner = { handle: {}, instanceId: 7 };
  const key = "retained-document";
  const opening = writer.keep({
    owner,
    key,
    schema: "cad",
    archive: Uint8Array.of(1, 1, 7, 0, 0),
    identity: { pluginId: "trinity", appId: "rewrite", documentId: "river", name: "River" },
    signal: signal.signal,
    attach: async () => {
      calls.push("attach");
      expect(writer.binding(key, owner).epoch).toBe(5);
      expect(writer.binding(key, { handle: {}, instanceId: 7 }).epoch).toBeUndefined();
      if (failure === "cancel") signal.abort();
      return failure === "attach" ? null : "receipt";
    },
    close: async () => { calls.push("close"); },
  });
  if (kept) expect(await opening).toBe("receipt");
  else await expect(opening).rejects.toBeInstanceOf(Error);
  expect(phases(calls)).toBe(true);
  expect(calls).toEqual(order);
  const binding = writer.binding(key, owner);
  expect(binding.epoch).toBe(kept ? 5 : undefined);
  expect(writer.writeGone(binding)).toBe(!kept);
  if (kept) {
    await writer.release(binding);
    expect(writer.writeGone(binding)).toBe(true);
    expect(calls.at(-1)).toBe("release");
  }
});

test("reopening in the same shell waits for the writer release", async () => {
  const stopping = Promise.withResolvers<void>();
  let owned = false;
  let epoch = 0;
  const writers = createBrowserDocumentWritersV1({
    claim: async () => {
      if (owned) return undefined;
      owned = true;
      return { epoch: ++epoch, release: async () => { await stopping.promise; owned = false; } };
    },
    request: async () => new Response(null, { status: 200 }),
    identify: async () => new Response(null, { status: 200 }),
  });
  const owner = { handle: {}, instanceId: 7 }, signal = new AbortController().signal;
  await writers.open("a", owner, signal, async (binding) => { expect(binding.epoch).toBe(1); return "first"; });
  const released = writers.release(writers.binding("a", owner));
  const reopened = writers.open("a", owner, signal, async (binding) => binding.epoch);
  stopping.resolve();
  await released;
  expect(await reopened).toBe(2);
  await writers.release(writers.binding("a", owner));
});
