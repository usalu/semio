/** 📋 Exercises the actual browser clipboard read helper with a deferred system result. */
import { expect, test } from "bun:test";
import { ClipboardActionQueue, captureClipboardWindowMount, readOwnedSystemClipboardText, reconcileClipboardWindowMounts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import cases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/clipboard-owner.json";

for (const row of cases) test(`retains Clipboard source across ${row.change}`, async () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  const started = Promise.withResolvers<void>();
  const response = Promise.withResolvers<string>();
  const originalOwner = { document: "initial", window: "main" };
  let document = originalOwner.document;
  let mounts = reconcileClipboardWindowMounts(new Map(), new Set([originalOwner.window, "preview"]));
  const mounted = captureClipboardWindowMount(() => mounts, originalOwner.window);
  let focus = originalOwner.window;
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      permissions: { query: async () => ({ state: "granted" }) },
      clipboard: { readText: () => { started.resolve(); return response.promise; } },
    },
  });
  const result = readOwnedSystemClipboardText(() => document === originalOwner.document && mounted());
  try {
    await started.promise;
    if (row.change === "document") document = "replacement";
    if (row.change === "window" || row.change === "reopen") mounts = reconcileClipboardWindowMounts(mounts, new Set(["preview"]));
    if (row.change === "reopen") mounts = reconcileClipboardWindowMounts(mounts, new Set(["preview", "main"]));
    if (row.change === "focus") {
      focus = "preview";
      mounts = reconcileClipboardWindowMounts(mounts, new Set(["preview", "main"]));
    }
    response.resolve("original system text");
    if (row.expected === "applied") {
      expect(focus).toBe("preview");
      expect(await result).toEqual({ kind: "current", text: "original system text" });
    } else {
      expect(await result).toEqual({ kind: "stale" });
    }
  } finally {
    response.resolve("");
    if (descriptor) Object.defineProperty(globalThis, "navigator", descriptor);
    else Reflect.deleteProperty(globalThis, "navigator");
  }
});

test("queued clipboard work checks its submitting window after the preceding operation settles", async () => {
  const queue = new ClipboardActionQueue();
  const prior = Promise.withResolvers<string>();
  const owner = { pluginId: "layout", appId: "editor" };
  const addressed = (action: string) => ({ action, commandAddress: { owner: { app: owner }, commandId: action } });
  let mounts = reconcileClipboardWindowMounts(new Map(), new Set(["main", "preview"]));
  const pendingCopy = queue.run(addressed("copy"), async () => prior.promise, owner);
  const original = captureClipboardWindowMount(() => mounts, "main");
  let sent = false;
  const pendingPaste = queue.run(addressed("paste"), async () => {
    sent = true;
    return original();
  }, owner);
  expect(sent).toBe(false);
  mounts = reconcileClipboardWindowMounts(mounts, new Set(["preview"]));
  mounts = reconcileClipboardWindowMounts(mounts, new Set(["main", "preview"]));
  prior.resolve("copied");
  expect(await pendingCopy).toBe("copied");
  expect(await pendingPaste).toBe(false);
  expect(queue.pending).toBe(false);
});

test("a clipboard command never borrows a later mount", () => {
  let mounts = reconcileClipboardWindowMounts(new Map(), new Set(["preview"]));
  const missing = captureClipboardWindowMount(() => mounts, "main");
  const windowless = captureClipboardWindowMount(() => mounts, null);
  expect(missing()).toBe(false);
  mounts = reconcileClipboardWindowMounts(mounts, new Set(["main", "preview"]));
  expect(missing()).toBe(false);
  expect(windowless()).toBe(true);
});
