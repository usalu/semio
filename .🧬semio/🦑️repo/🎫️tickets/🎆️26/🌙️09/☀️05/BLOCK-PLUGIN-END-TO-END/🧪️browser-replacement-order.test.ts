import { expect, test } from "bun:test";
import { openBrowserDocumentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts";
import { parkDocumentOpeningReplacementV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";

test("a same-document successor reads and parks before the publication retirement boundary", async () => {
  const plugin = {}, key = "document", old = { plugin, session: { instanceId: 1 }, clientInstanceId: "old" };
  const next = { plugin, session: { instanceId: 2 }, clientInstanceId: "next" };
  const owners = new Map([[key, old]]);
  const steps: string[] = [];
  const stored = new Uint8Array([1]);
  await openBrowserDocumentV1({
    store: {
      read: async () => { steps.push("read"); return { bytes: stored } as never; },
      write: async () => { throw new Error("unexpected write"); },
    },
    start: async () => ({
      load: async bytes => { expect(bytes).toBe(stored); steps.push("load"); },
      archive: async () => { throw new Error("unexpected archive"); },
      identity: async () => key,
      attach: async () => {
        steps.push("park");
        expect(parkDocumentOpeningReplacementV1({ runtimeKey: key, plugin, instanceId: 2, background: false }, owners, next)).not.toBeNull();
        return true;
      },
      publish: async () => {
        steps.push("publish");
        expect(owners.get(key)).toBe(next);
        expect(owners.get(key) === old).toBe(false);
        return true;
      },
      discard: async () => { throw new Error("unexpected discard"); },
    }),
  }, { id: key, name: "document", schema: "block" }, new AbortController().signal);
  expect(steps).toEqual(["read", "load", "park", "publish"]);
});
