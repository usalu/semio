import { expect, test } from "bun:test";
import { z } from "zod";
import type { PersistenceBinding } from "@semio-tech/framework/backbone";
import { createBrowserDocumentWritersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts";
import { createBrowserTabV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import input from "./🔣️browser-writer.json" with { type: "json" };

const fixture = z.object({
  key: z.string().min(1),
  steps: z.array(z.tuple([z.enum(["open", "release"]), z.string().min(1), z.string().min(1).nullable(), z.number().int().nonnegative()])),
}).parse(input);

test("only the last live owner releases an editor epoch", async () => {
  let epoch: number | undefined, releases = 0;
  const writers = createBrowserDocumentWritersV1(async () => ({
    claim: async () => ({ role: "editor", epoch: epoch ??= 7 }),
    epoch: () => epoch,
    release: () => { releases += 1; epoch = undefined; },
  }));
  const issued = new Map<string, PersistenceBinding>();
  const owners = { a: {}, b: {} };
  for (const [command, label, save, expected] of fixture.steps) {
    if (command === "open" && save !== null) {
      const owner = owners[label as keyof typeof owners];
      await writers.open(fixture.key, { handle: owner, instanceId: 1 }, new AbortController().signal, async binding => {
        expect(binding).toEqual({ kind: "browser", dataClass: "persistedLocalOnly", key: fixture.key, epoch: 7 });
        issued.set(save, binding);
        return "connected";
      });
    } else await writers.release(issued.get(label)!);
    expect(releases).toBe(expected);
  }
  expect(epoch).toBeUndefined();
});

test("a failed attachment releases only a newly acquired epoch; an attached viewer never releases it", async () => {
  let epoch: number | undefined, releases = 0, follower = false;
  const writers = createBrowserDocumentWritersV1(async () => ({
    claim: async () => follower ? { role: "viewer" } : { role: "editor", epoch: epoch ??= 7 },
    epoch: () => epoch,
    release: () => { releases += 1; epoch = undefined; },
  }));
  const owner = { handle: {}, instanceId: 2 }, signal = new AbortController().signal;
  await writers.open(fixture.key, owner, signal, async () => null);
  expect(releases).toBe(1);

  epoch = 9;
  await expect(writers.open(fixture.key, owner, signal, async () => { throw Error("attach failed"); })).rejects.toThrow("attach failed");
  expect(epoch).toBe(9);
  expect(releases).toBe(1);

  follower = true;
  const binding = await writers.open(fixture.key, owner, signal, async value => value);
  expect(binding).toEqual({ kind: "browser", dataClass: "persistedLocalOnly", key: fixture.key });
  await writers.release(binding!);
  expect(releases).toBe(1);
});

test("a failed browser-store claim releases its unfenced lock", async () => {
  let locked = false;
  const tab = createBrowserTabV1({
    store: { claim: async () => { throw Error("claim storage failed"); } },
    locks: {
      request: (async (name: string, _options: LockOptions, callback: LockGrantedCallback) => {
        locked = true;
        try { return await callback({ name, mode: "exclusive" }); }
        finally { locked = false; }
      }) as LockManager["request"],
      query: async () => ({}),
    },
    channel: { postMessage() {}, addEventListener() {}, close() {} },
    hooks: { handOver: async () => false, handedOver() {}, lost() {} },
    tab: "test",
  });
  const writers = createBrowserDocumentWritersV1(async () => tab);
  await expect(writers.open(fixture.key, { handle: {}, instanceId: 3 }, new AbortController().signal, async () => "connected")).rejects.toThrow("claim storage failed");
  expect(locked).toBeFalse();
});
