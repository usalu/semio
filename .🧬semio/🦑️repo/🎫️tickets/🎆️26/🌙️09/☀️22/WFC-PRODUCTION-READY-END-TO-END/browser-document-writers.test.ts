import { expect, test } from "bun:test";
import startupClaims from "./browser-document-startup-claims.json" with { type: "json" };
import { createBrowserDocumentWritersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts";
import { createBrowserDocumentKeepV1, shellBrowserDocumentsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/💾️keep/🟦️.ts";

test("bindings share one writer only for the same program and release on the last close", async () => {
  let epoch: number | undefined = 7, releases = 0;
  const tab = { claim: async () => ({ role: "editor" as const, epoch: 7 }), epoch: () => epoch, release: () => { releases++; epoch = undefined; } };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const owner = { handle: { pluginId: "plugin" }, instanceId: 1 };
  const first = await writers.open("key", owner, new AbortController().signal, async binding => binding);
  const second = await writers.open("key", owner, new AbortController().signal, async binding => binding);
  expect(first?.epoch).toBe(7);
  await expect(writers.open("key", { ...owner, instanceId: 2 }, new AbortController().signal, async binding => binding)).rejects.toThrow("writer-owned");
  await writers.release(first!);
  expect(releases).toBe(0);
  await writers.release(second!);
  expect(releases).toBe(1);
});

test("claims are released on cancellation and browser mode respects data folder", async () => {
  let epoch: number | undefined, releases = 0;
  const tab = { claim: async () => ({ role: "editor" as const, epoch: epoch = 4 }), epoch: () => epoch, release: () => { releases++; epoch = undefined; } };
  const writers = createBrowserDocumentWritersV1(async () => tab);
  const signal = new AbortController().signal;
  await expect(writers.open("key", { handle: { pluginId: "p" }, instanceId: 1 }, signal, async () => { throw Error("attach failed"); })).rejects.toThrow("attach failed");
  expect(releases).toBe(1);
  expect(shellBrowserDocumentsV1("1", "/data")).toBe(false);
  expect(shellBrowserDocumentsV1("1")).toBe(true);
});

test("retirement during attachment closes the receipt, removes the new document and releases its writer", async () => {
  const actions: string[] = [];
  let current = true, epoch: number | undefined = 3;
  const tab = { claim: async () => ({ role: "editor" as const, epoch: 3 }), epoch: () => epoch, release: () => { actions.push("release"); epoch = undefined; } };
  const writer = createBrowserDocumentWritersV1(async () => tab);
  const keep = createBrowserDocumentKeepV1(async () => ({
    store: { write: async (_, bytes, expected, about) => {
      expect([...bytes]).toEqual([1]);
      expect(expected).toBeNull();
      expect(about).toEqual({ name: "Test", schema: "schema", epoch: 3 });
      actions.push("write");
      return { ok: true, revision: 1 };
    } },
    library: { remove: async () => { actions.push("remove"); }, purge: async () => { actions.push("purge"); } },
  }), writer);
  await expect(keep({
    handle: { pluginId: "plugin" }, instanceId: 1, name: "Test", schema: "schema", signal: new AbortController().signal,
    current: () => current, identity: async () => "document", archive: async () => new Uint8Array([1]),
    attach: async () => { actions.push("attach"); current = false; return { runtimeKey: "r", clientInstanceId: "c" }; },
    close: async () => { actions.push("close"); },
  })).rejects.toThrow("program-retired");
  expect(actions).toEqual(["write", "attach", "close", "release", "remove", "purge"]);
});

for (const fixture of startupClaims) {
  test(`startup claim recovery preserves writer ownership: ${fixture.name}`, async () => {
    let epoch: number | undefined = fixture.current, released = false;
    const tab = {
      claim: async () => ({ role: "editor" as const, epoch: fixture.current }),
      epoch: () => epoch,
      release: () => { released = true; epoch = undefined; },
    };
    const writers = createBrowserDocumentWritersV1(async () => tab);
    if (fixture.attached) {
      await writers.open("startup", { handle: {}, instanceId: 1 }, new AbortController().signal, async binding => binding);
    }
    await writers.releaseUnattached("startup", fixture.boot);
    expect(released).toBe(fixture.released);
  });
}
