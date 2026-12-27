import { expect, test } from "bun:test";
import { provePluginComponents } from "./reload-proof.ts";

test("isolated proof visits every component and releases the failed actor", async () => {
  const descriptor = {
    manifest: { pluginId: "stdio-video" },
    components: { declarations: [{ id: "reader", apps: ["read"] }, { id: "writer", apps: ["write"] }], byApp: new Map([["read", "reader"], ["write", "writer"]]) },
  };
  const immutableUrl = "https://example.test/generation/video/actor.js";
  const started = new Map<string, string | null | undefined>();
  const disposed: string[] = [];
  const port = {
    async activate(id: string, url: string, caps: readonly unknown[], _budget: unknown, _assets?: readonly unknown[], component?: string | null) {
      expect(url).toBe(immutableUrl);
      expect(caps).toEqual([]);
      started.set(id, component);
      if (component === "writer") throw new Error("writer failed to instantiate");
    },
    dispose(id: string) { disposed.push(id); },
  };
  await expect(provePluginComponents(port, descriptor, immutableUrl, new AbortController().signal)).rejects.toThrow("writer failed");
  expect([...started.values()]).toEqual(["reader", "writer"]);
  expect(disposed).toEqual([...started.keys()]);
});
