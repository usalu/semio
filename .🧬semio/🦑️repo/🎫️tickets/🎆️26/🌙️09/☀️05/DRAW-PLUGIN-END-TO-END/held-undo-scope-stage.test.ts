import { expect, test } from "bun:test";
import { HeldReadOwner } from "./held-undo-completion-owner.ts";
import { registerSnapshotBlobActor, rememberSnapshotBlobRoots, acceptSnapshotBlobPlan, captureSnapshotBlobScopeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/snapshot-blob-owner.ts";
import { prepareDrainSnapshotReadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/blob-page-effect.ts";
import { serializeCommandIngressForActor } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts";
import { writePagedBlob } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📦️blob/📄️pages/🟦️.ts";

const tick = () => new Promise(resolve => setTimeout(resolve, 0));

test("real scope revocation rejects a held authenticated read before queued delivery", async () => {
  const pages = new Map<string, Uint8Array>();
  const issued = Promise.withResolvers<AbortSignal>();
  const resume = Promise.withResolvers<void>();
  let hold = false;
  const store = {
    async put(hash: string, value: Uint8Array) { pages.set(hash, value); },
    async get(hash: string, signal: AbortSignal) { if (hold) { issued.resolve(signal); await resume.promise; } return pages.get(hash); },
  };
  const signal = new AbortController().signal;
  const bytes = Uint8Array.from([1, 2, 3]);
  const reference = await writePagedBlob({ size: bytes.length, current: () => true, async read(offset, length) { return bytes.subarray(offset, offset + length); } }, store, signal);
  const actor = "snapshot-owner-stage-proof";
  const dispose = registerSnapshotBlobActor(actor, () => true, store);
  try {
    rememberSnapshotBlobRoots(actor, [reference]);
    await acceptSnapshotBlobPlan(actor, JSON.stringify({ kind: "root", operation: 1, ordinal: 0, root: reference.root, size: reference.size, pages: reference.pages }), signal);
    await acceptSnapshotBlobPlan(actor, JSON.stringify({ kind: "complete", operation: 1, roots: 1 }), signal);
    const lease = captureSnapshotBlobScopeV1(actor);
    expect(lease?.current()).toBe(true);
    const prepared = prepareDrainSnapshotReadV1(actor, { tag: "blob-load", val: { req: 1n, params: { hash: reference.root } } });
    expect(prepared).toBeDefined();
    const owner = new HeldReadOwner({ enqueue: serializeCommandIngressForActor }, error => { throw error; });
    const delivered: unknown[] = [];
    hold = true;
    expect(owner.start(actor, prepared!.lease, prepared!.read, async result => { delivered.push(result); })).toBe(true);
    const activeSignal = await issued.promise;
    await serializeCommandIngressForActor(actor, async () => {
      await acceptSnapshotBlobPlan(actor, JSON.stringify({ kind: "close", operation: 1 }), signal);
    });
    expect(activeSignal.aborted).toBe(true);
    expect(lease!.current()).toBe(false);
    await acceptSnapshotBlobPlan(actor, JSON.stringify({ kind: "root", operation: 2, ordinal: 0, root: reference.root, size: reference.size, pages: reference.pages }), signal);
    await acceptSnapshotBlobPlan(actor, JSON.stringify({ kind: "complete", operation: 2, roots: 1 }), signal);
    expect(captureSnapshotBlobScopeV1(actor)?.current()).toBe(true);
    expect(lease!.current()).toBe(false);
    resume.resolve();
    await tick();
    expect(delivered).toEqual([]);
    expect(owner.has(actor)).toBe(false);
  } finally { resume.resolve(); dispose(); }
});
