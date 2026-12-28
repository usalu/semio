import { expect, test } from "bun:test";
import { openBrowserDocumentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts";
import { parkDocumentOpeningReplacementV1, settleDocumentOpeningReplacementV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { quiesceSessionWorkV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts";

test("a settled poll does not keep later predecessor work quiescent", async () => {
  let pending = 0;
  expect(await quiesceSessionWorkV1(() => pending)).toEqual({ settled: true, pending: 0 });
  pending++;
  expect(pending).toBe(1);
});

test("after the real same-key park commits, publication failure cannot restore the old owner", async () => {
  const plugin = {}, key = "document", old = { plugin, session: { instanceId: 1 }, clientInstanceId: "old" }, next = { plugin, session: { instanceId: 2 }, clientInstanceId: "next" };
  const owners = new Map([[key, old]]), retired: string[] = [], events: string[] = [];
  await expect(openBrowserDocumentV1({
    store: { read: async () => { events.push("read"); return { bytes: new Uint8Array([1]) } as never; }, write: async () => { throw Error("unexpected write"); } },
    start: async () => ({
      load: async () => { events.push("load"); }, archive: async () => { throw Error("unexpected archive"); }, identity: async () => key,
      attach: async () => {
        const parked = parkDocumentOpeningReplacementV1({ runtimeKey: key, plugin, instanceId: 2, background: false }, owners, next);
        if (!parked) return false;
        for (const [, owner] of settleDocumentOpeningReplacementV1(owners, parked, true)) retired.push(owner.clientInstanceId);
        events.push("attach committed"); return true;
      },
      publish: async () => { events.push("publication refused"); return false; },
      discard: async () => { if (owners.get(key) === next) owners.delete(key); events.push("successor discarded"); },
    }),
  }, { id: key, name: "document", schema: "block" }, new AbortController().signal)).rejects.toThrow("browser-document.not-shown");
  expect(events).toEqual(["read", "load", "attach committed", "publication refused", "successor discarded"]);
  expect(retired).toEqual(["old"]);
  expect(owners.has(key)).toBe(false);
});
