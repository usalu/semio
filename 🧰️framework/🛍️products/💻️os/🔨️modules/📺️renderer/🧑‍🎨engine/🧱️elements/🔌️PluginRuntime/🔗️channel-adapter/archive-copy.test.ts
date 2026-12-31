import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { AppChannelClient } from "@semio-tech/framework/app-channel";
import { adaptPluginHandle } from "./🟦️.ts";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🧪️tests/🧫️fixtures/📡️channel/🧲️document-archive-merge.json", "utf8"));

test("renderer routes detached copy to the exact instance channel with cancellation and progress", async () => {
  const original = AppChannelClient.prototype.copyDocumentArchive;
  const calls: unknown[][] = [];
  const status = { operation: 2n, state: "running" as const, completed: 1, total: 3, ahead: 0, fault: [] };
  AppChannelClient.prototype.copyDocumentArchive = async function (archive, signal, progress) { calls.push([this, archive, signal]); progress?.(status); };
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


test("archive progress witnesses the same status, and ends on abort", async () => {
  const original = AppChannelClient.prototype.copyDocumentArchive;
  const abort = new AbortController();
  const seen: unknown[] = [];
  const status = { operation: 2, state: "running" as const, completed: 3, total: 4, ahead: 0, fault: [] };
  AppChannelClient.prototype.copyDocumentArchive = async (_archive, _signal, progress) => { progress?.(status); abort.abort(); progress?.({ ...status, completed: 4 }); };
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async () => 7, destroyApp: async () => {} };
  const handle = await adaptPluginHandle("copy-witness", { handle: kernel as never, release: async () => {}, archiveProgress: (id) => ({ observe: (value) => seen.push([id, value.completed]), end: () => seen.push("end") }), retireArchiveProgress: (id) => seen.push(["retire", id]) });
  try {
    const id = await handle.createApp("shooting");
    const delivered: number[] = [];
    await handle.copyAppDocumentArchive!(id, { parent_pack: [], parent_spr: [], members: [] }, abort.signal, value => delivered.push(value.completed));
    expect(delivered).toEqual([3, 4]);
    expect(seen).toEqual([[7, 3], "end"]);
    await handle.destroyApp(id);
    expect(seen).toEqual([[7, 3], "end", ["retire", 7]]);
  } finally { AppChannelClient.prototype.copyDocumentArchive = original; }
});


test("archive progress permits an unavailable activation witness", async () => {
  const original = AppChannelClient.prototype.copyDocumentArchive;
  const status = { operation: 2n, state: "running" as const, completed: 1, total: 3, ahead: 0, fault: [] };
  AppChannelClient.prototype.copyDocumentArchive = async (_archive, _signal, progress) => { progress?.(status); };
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async () => 7, destroyApp: async () => {} };
  try {
    const handle = await adaptPluginHandle("unavailable-witness", { handle: kernel as never, release: async () => {}, archiveProgress: () => undefined });
    const id = await handle.createApp("shooting");
    const delivered: unknown[] = [];
    await handle.copyAppDocumentArchive!(id, { parent_pack: [], parent_spr: [], members: [] }, undefined, value => delivered.push(value));
    expect(delivered).toEqual([status]);
    await handle.destroyApp(id);
  } finally { AppChannelClient.prototype.copyDocumentArchive = original; }
});
