/** 🧩️ The browser wgpu shell's lazy plugin source: the frame Worker's own module door. The eager boot
 * mount names only the boot plan's plugins, so a hub asked to open a kind whose owner is outside that
 * plan had no module source at all in the browser — these are the laws that source must keep. */

import { describe, expect, it, vi } from "vitest";
import { createLazyPluginInstallDoor, publishLazyPrepared, replacePluginOwner, retirePluginOwner, type LazyPluginInstallPhase } from "@semio-tech/framework-renderer-wgpu/frame-worker/lazy-install";
import { WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL, WGPU_DYNAMIC_EXTENSION_RETIRE_GLOBAL, admitWgpuDynamicExtension, installWgpuDynamicExtensionDoor, type WgpuDynamicExtensionDoorHost } from "@semio-tech/framework-renderer-wgpu/dynamic-extension";
import cancellationCases from "./🔣️lazy-cancellation.json";
import extensionFixture from "@semio-tech/plugin-extension-store/installation/testing/fixtures.json";
import { registerWgpuGuestBlobOwner, takeWgpuGuestBlobEffects } from "../../🎯️targets/🧊️wgpu/🐚️plugin-bridge/🫙️guest-blobs/🟦️.ts";

it("old blob owner retirement preserves its replacement", () => {
  let visits = 0;
  const owner = () => ({ instanceOf: () => { visits++; return undefined; }, complete: async () => {}, report: () => {} });
  const retireOld = registerWgpuGuestBlobOwner("fixture-owner", owner());
  const retireNew = registerWgpuGuestBlobOwner("fixture-owner", owner());
  retireOld();
  const turn = { effects: [{ tag: "blob-load", val: { req: 1n, params: {} } }] };
  takeWgpuGuestBlobEffects("actor", turn);
  expect(visits).toBe(1);
  retireNew();
  takeWgpuGuestBlobEffects("actor", turn);
  expect(visits).toBe(1);
});

it("retires an owner and preserves a failed or replaced owner", async () => {
  let closed = 0;
  const owner = { dispose: async () => { closed++; } };
  const mounted = new Map([["plugin", owner]]), deferred = new Map([["plugin", owner]]);
  await retirePluginOwner("plugin", mounted, deferred);
  expect(closed).toBe(1);
  expect(mounted.size).toBe(0);
  expect(deferred.size).toBe(0);
  const failed = { dispose: async () => { throw new Error("failed"); } };
  mounted.set("plugin", failed);
  await expect(retirePluginOwner("plugin", mounted, deferred)).rejects.toThrow("failed");
  expect(mounted.get("plugin")).toBe(failed);
});

it("keeps an admitted deferred replacement as the lazy installation owner", () => {
  const mounted = new Map<string, object>(), deferred = new Map<string, object>(), replacement = {};
  const seen: string[] = [];
  const activator = { markAdmitted: (id: string) => { seen.push(id); return id === "deferred"; } };
  expect(replacePluginOwner("deferred", replacement, mounted, deferred, activator)).toBeUndefined();
  expect(deferred.get("deferred")).toBe(replacement);
  replacePluginOwner("default", {}, mounted, deferred, activator);
  expect(deferred.has("default")).toBe(false);
  expect(seen).toEqual(["deferred", "default"]);
});

type Deferred = { readonly promise: Promise<unknown>; resolve: (value: unknown) => void; reject: (error: Error) => void };

function deferred(): Deferred {
  let resolve!: (value: unknown) => void;
  let reject!: (error: Error) => void;
  const promise = new Promise<unknown>((resolvePromise, rejectPromise) => {
    resolve = resolvePromise;
    reject = rejectPromise;
  });
  return { promise, resolve, reject };
}

const CATALOG: Record<string, string> = { cad: "/plugins/cad/bridge.js", beta: "/plugins/beta/bridge.js" };

function harness() {
  const mounts: { pluginId: string; moduleUrl: string; gate: Deferred }[] = [];
  const phases: { pluginId: string; phase: LazyPluginInstallPhase }[] = [];
  const door = createLazyPluginInstallDoor({
    moduleUrl: (pluginId) => CATALOG[pluginId] ? { url: CATALOG[pluginId] } : undefined,
    mount: (pluginId, source) => {
      const gate = deferred();
      mounts.push({ pluginId, moduleUrl: source.url, gate });
      return gate.promise;
    },
    progress: (pluginId, phase) => phases.push({ pluginId, phase }),
  });
  return { door, mounts, phases };
}

it("disposes a late prepared owner before any publication", async () => {
  const gate = deferred();
  const cancel = new AbortController();
  const events: string[] = [];
  const result = publishLazyPrepared(gate.promise as Promise<{ publish(): string; dispose(): Promise<void> }>, cancel.signal, owner => { events.push(owner); return owner; });
  cancel.abort();
  gate.resolve({ publish: () => { events.push("published"); return "owner"; }, dispose: async () => { events.push("disposed"); } });
  await expect(result).rejects.toThrow();
  expect(events).toEqual(cancellationCases.cancelledPreparation);
});

describe("frame-worker lazy plugin install door", () => {
  it("mounts one plugin from its catalog module url and reports every phase", async () => {
    const { door, mounts, phases } = harness();
    const install = door.install("cad");
    expect(door.pending()).toEqual(["cad"]);
    expect(mounts).toHaveLength(1);
    expect(mounts[0]!.moduleUrl).toBe("/plugins/cad/bridge.js");
    mounts[0]!.gate.resolve({ pluginId: "cad" });
    await expect(install).resolves.toEqual({ pluginId: "cad" });
    expect(phases.map((entry) => entry.phase)).toEqual(["resolving", "loading", "mounted"]);
    expect(door.pending()).toEqual([]);
  });

  it("refuses a plugin the catalog does not carry without ever mounting", async () => {
    const { door, mounts, phases } = harness();
    await expect(door.install("gamma")).rejects.toThrow(/plugin-install\.unknown-plugin: gamma/);
    expect(mounts).toHaveLength(0);
    expect(phases.map((entry) => entry.phase)).toEqual(["resolving", "failed"]);
    expect(door.pending()).toEqual([]);
  });

  it("joins a second request for the same plugin to the first fetch", async () => {
    const { door, mounts } = harness();
    const first = door.install("cad");
    const second = door.install("cad");
    expect(mounts).toHaveLength(1);
    mounts[0]!.gate.resolve({ pluginId: "cad" });
    await expect(first).resolves.toEqual({ pluginId: "cad" });
    await expect(second).resolves.toEqual({ pluginId: "cad" });
  });

  it("settles cancellation promptly and serializes the next owner through cleanup", async () => {
    const { door, mounts } = harness();
    const first = door.install("cad");
    expect(door.cancel("cad")).toBe(true);
    await expect(first).rejects.toThrow(/plugin-install\.cancelled: cad/);
    const next = door.install("cad");
    expect(mounts).toHaveLength(1);
    mounts[0]!.gate.resolve({ pluginId: "late" });
    await vi.waitFor(() => expect(mounts).toHaveLength(2));
    mounts[1]!.gate.resolve({ pluginId: "new" });
    await expect(next).resolves.toEqual({ pluginId: "new" });
  });

  it("cancels a queued successor without starting or cancelling a later scope", async () => {
    const { door, mounts } = harness();
    const first = door.install("cad");
    door.cancel("cad");
    await expect(first).rejects.toThrow(/cancelled/);
    const second = door.install("cad");
    door.cancel("cad");
    await expect(second).rejects.toThrow(/cancelled/);
    const third = door.install("cad");
    mounts[0]!.gate.resolve({ pluginId: "late" });
    await vi.waitFor(() => expect(mounts).toHaveLength(2));
    mounts[1]!.gate.resolve({ pluginId: "third" });
    await expect(third).resolves.toEqual({ pluginId: "third" });
  });

  it("does not report a withdrawn scope over its immediate successor", async () => {
    const { door, mounts, phases } = harness();
    const first = door.install("cad");
    door.cancel("cad");
    const next = door.install("cad");
    await expect(first).rejects.toThrow(/cancelled/);
    expect(phases.map(entry => entry.phase)).toEqual(cancellationCases.staleProgress);
    mounts[0]!.gate.resolve("old");
    await vi.waitFor(() => expect(mounts).toHaveLength(2));
    mounts[1]!.gate.resolve("new");
    await expect(next).resolves.toBe("new");
    expect(phases.at(-1)?.phase).toBe("mounted");
  });

  it("surfaces a mount fault as a failure, not a cancellation, and retains nothing", async () => {
    const { door, phases, mounts } = harness();
    const install = door.install("beta");
    mounts[0]!.gate.reject(new Error("module fetch 404"));
    await expect(install).rejects.toThrow(/module fetch 404/);
    expect(phases.map((entry) => entry.phase)).toEqual(["resolving", "loading", "failed"]);
    expect(door.pending()).toEqual([]);
  });

  it("cancelling an idle plugin is inert", () => {
    const { door } = harness();
    expect(door.cancel("cad")).toBe(false);
    expect(door.pending()).toEqual([]);
  });
});

describe("dynamic extension admission", () => {
  it("loads exactly the Store-authored module URL and admits its matching manifest", async () => {
    const calls: unknown[] = [];
    const handle = { id: "bridge" };
    const candidate = await admitWgpuDynamicExtension(JSON.stringify(extensionFixture), async (record) => {
      calls.push(record);
      return { handle, manifest: { pluginId: record.extensionId, version: record.version }, publish: () => { calls.push("published"); }, dispose: async () => {} };
    });
    expect(candidate.handle).toBe(handle);
    expect(calls).toEqual([extensionFixture]);
    candidate.commit();
    expect(calls).toEqual([extensionFixture, "published"]);
  });

  it("refuses substituted identity or version after load", async () => {
    await expect(admitWgpuDynamicExtension(JSON.stringify(extensionFixture), async () => ({ handle: {}, manifest: { pluginId: "substituted", version: extensionFixture.version }, publish() {}, async dispose() {} }))).rejects.toThrow(/extension-install\.identity/);
    await expect(admitWgpuDynamicExtension(JSON.stringify(extensionFixture), async () => ({ handle: {}, manifest: { pluginId: extensionFixture.extensionId, version: "9.9.9" }, publish() {}, async dispose() {} }))).rejects.toThrow(/extension-install\.version/);
  });

  it("refuses caller-shaped metadata outside the exact Store record", async () => {
    await expect(admitWgpuDynamicExtension(JSON.stringify({ ...extensionFixture, enabled: true }), async () => ({ handle: {}, manifest: { pluginId: extensionFixture.extensionId, version: extensionFixture.version }, publish() {}, async dispose() {} }))).rejects.toThrow(/fields mismatch/);
  });

  it("keeps dynamic installation and actor retirement on separate bridge doors", async () => {
    const host: WgpuDynamicExtensionDoorHost = {};
    const retired: string[] = [];
    installWgpuDynamicExtensionDoor(host, async (record) => ({ handle: { id: record.extensionId }, manifest: { pluginId: record.extensionId, version: record.version }, publish() {}, async dispose() {} }), async (extensionId) => { retired.push(extensionId); });
    const lease = await host[WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL]!(JSON.stringify(extensionFixture));
    expect(lease.handle).toEqual({ id: extensionFixture.extensionId });
    lease.commit();
    await expect(host[WGPU_DYNAMIC_EXTENSION_RETIRE_GLOBAL]!(extensionFixture.extensionId)).resolves.toBeUndefined();
    expect(retired).toEqual([extensionFixture.extensionId]);
  });

  it("disposes only the prepared candidate when admission rejects its identity", async () => {
    const host: WgpuDynamicExtensionDoorHost = {};
    const retired: string[] = [];
    let discarded = 0;
    installWgpuDynamicExtensionDoor(host, async () => ({ handle: {}, manifest: { pluginId: "substituted", version: extensionFixture.version }, publish() {}, async dispose() { discarded++; } }), async (extensionId) => { retired.push(extensionId); });
    await expect(host[WGPU_DYNAMIC_EXTENSION_INSTALL_GLOBAL]!(JSON.stringify(extensionFixture))).rejects.toThrow(/extension-install\.identity/);
    expect(discarded).toBe(1);
    expect(retired).toEqual([]);
  });
});
