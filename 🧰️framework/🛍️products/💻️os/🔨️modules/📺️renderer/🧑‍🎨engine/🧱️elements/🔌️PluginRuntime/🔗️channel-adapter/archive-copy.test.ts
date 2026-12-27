import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { AppChannelClient } from "@semio-tech/framework/app-channel";
import { adaptPluginHandle } from "./🟦️.ts";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📡️channel/🧲️document-archive-merge.json", "utf8"));

test("renderer routes detached copy to the exact instance channel with cancellation and progress", async () => {
  const original = AppChannelClient.prototype.copyDocumentArchive;
  const calls: unknown[][] = [];
  const status = { operation: 2, state: "copying", completed: 1, total: 3, ahead: 0, fault: [] };
  AppChannelClient.prototype.copyDocumentArchive = async function (archive, signal, progress) { calls.push([this, archive, signal]); progress?.(status as never); };
  let nextId = 7;
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async (_id: string) => nextId++, destroyApp: async (_id: number) => {} };
  const handle = await adaptPluginHandle("copy-test", { handle: kernel as never, release: async () => {} });
  const archive = { parent_pack: Uint8Array.from(fixture.archive.parent_pack), parent_spr: Uint8Array.from(fixture.archive.parent_spr), members: [] };
  const signal = new AbortController().signal, statuses: unknown[] = [];
  try {
    const id = await handle.createApp("shooting");
    expect(typeof handle.copyAppDocumentArchive).toBe("function");
    await handle.copyAppDocumentArchive!(id, archive, signal, status => statuses.push(status));
    expect(calls).toHaveLength(1);
    expect(calls[0]![1]).toBe(archive);
    expect(calls[0]![2]).toBe(signal);
    expect(statuses).toEqual([status]);
    const other = await handle.createApp("shooting");
    await handle.copyAppDocumentArchive!(other, archive, signal);
    expect(calls[1]![0]).not.toBe(calls[0]![0]);
    await handle.destroyApp(id);
    expect(() => handle.copyAppDocumentArchive!(id, archive, signal)).toThrow();
    await handle.copyAppDocumentArchive!(other, archive, signal);
    expect(calls[2]![0]).toBe(calls[1]![0]);
    await handle.destroyApp(other);
  } finally { AppChannelClient.prototype.copyDocumentArchive = original; }
});
