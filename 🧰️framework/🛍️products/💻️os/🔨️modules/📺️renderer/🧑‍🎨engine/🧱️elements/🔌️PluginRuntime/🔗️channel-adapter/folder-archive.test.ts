import { expect, test } from "bun:test";
import { AppChannelClient, DocumentArchiveCustodyUncertainError } from "@semio-tech/framework/app-channel";
import { adaptPluginHandle } from "./🟦️.ts";

test("folder transfer settles its exact admitted operation on its instance channel", async () => {
  const original = AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad;
  const calls: unknown[][] = [];
  const operation = 9007199254740997n;
  const status = { operation, state: "running", completed: 3, total: 7, fault: [] };
  AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad = async function (id, signal, progress) { calls.push([this, id, signal]); progress?.(status as never); };
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async () => 7, destroyApp: async () => {} };
  const signal = new AbortController().signal, source = {} as never, progress: unknown[] = [];
  const transfers: unknown[][] = [];
  const ingress = async (id: number, archive: unknown, cancellation: AbortSignal, report?: (completed: number, total: number) => void) => { transfers.push([id, archive, cancellation]); report?.(2, 5); return operation; };
  try {
    const handle = await adaptPluginHandle("folder-test", { handle: kernel as never, release: async () => {} }, undefined, ingress);
    const instance = await handle.createApp("shooting");
    await handle.loadAppFolderArchive!(instance, source, signal, (...entry) => progress.push(entry));
    expect(transfers).toEqual([[instance, source, signal]]);
    expect(calls).toHaveLength(1);
    expect(calls[0]!.slice(1)).toEqual([operation, signal]);
    expect(progress).toEqual([["transfer", 2, 5], ["load", 3, 7]]);
    await handle.destroyApp(instance);
    await expect(handle.loadAppFolderArchive!(instance, source, signal)).rejects.toThrow();
    expect(transfers).toHaveLength(1);
  } finally { AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad = original; }
});

 test("a failed folder ingress never polls an unadmitted operation", async () => {
  const original = AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad;
  let finished = false;
  AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad = async () => { finished = true; };
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async () => 8, destroyApp: async () => {} };
  const failure = new Error("transfer failed");
  try {
    const handle = await adaptPluginHandle("folder-failure-test", { handle: kernel as never, release: async () => {} }, undefined, async () => { throw failure; });
    const instance = await handle.createApp("shooting");
    await expect(handle.loadAppFolderArchive!(instance, {} as never, new AbortController().signal)).rejects.toBe(failure);
    expect(finished).toBe(false);
    await handle.destroyApp(instance);
  } finally { AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad = original; }
});


test("folder adapter preserves the admitted-operation uncertainty without retry", async () => {
  const original = AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad;
  const operation = 9007199254740997n, cause = new Error("reply lost"), failure = new DocumentArchiveCustodyUncertainError(operation, cause);
  let calls = 0;
  AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad = async id => { expect(id).toBe(operation); throw failure; };
  const kernel = { manifest: {}, outcomes: { async *[Symbol.asyncIterator]() {} }, createApp: async () => 9, destroyApp: async () => {} };
  try {
    const handle = await adaptPluginHandle("folder-uncertain", { handle: kernel as never, release: async () => {} }, undefined, async () => { calls++; return operation; });
    const id = await handle.createApp("shooting");
    await expect(handle.loadAppFolderArchive!(id, {} as never, new AbortController().signal)).rejects.toBe(failure);
    expect(calls).toBe(1);
    await handle.destroyApp(id);
  } finally { AppChannelClient.prototype.finishAdmittedDocumentArchiveLoad = original; }
});
