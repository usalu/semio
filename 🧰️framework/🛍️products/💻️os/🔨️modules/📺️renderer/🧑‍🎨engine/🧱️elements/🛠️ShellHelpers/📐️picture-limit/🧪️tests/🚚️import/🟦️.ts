// @vitest-environment node
/** 🚚️ A picked picture above the command's limit reaches the program only after the person asks for the scaled copy, through
 * the real document-load effect; only the picker, the decoder and the dispatch are stubbed. */
import { beforeEach, expect, test, vi } from "vitest";
import { applyRequestFileOpenEffect } from "../../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";

import law from "../🔣️.json";

beforeEach(() => { vi.resetAllMocks(); });

const mocks = vi.hoisted(() => ({ selection: vi.fn(), dispatch: vi.fn(), codec: vi.fn() }));
vi.mock("../../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async (original) => ({ ...(await original<object>()), requestFileSelectionV1: mocks.selection, fileChooserAllowedV1: () => true }));
vi.mock("../../../🔩️plumbing/🚀️effect-dispatch/🟦️.ts", () => ({ makeEffectDispatchOne: () => async (action: string, args: unknown) => mocks.dispatch(action, args), ownedEffectInvocationV1: (_session: unknown, action: string, args: unknown) => ({ action, args }) }));
vi.mock("../../../📷️picture-import/🟦️.ts", async (original) => ({ ...(await original<object>()), browserPictureCodec: mocks.codec }));
vi.mock("../../../../🔌️PluginRuntime/🟦️.tsx", () => ({ coerceWireBytes: vi.fn() }));

function openPicker(files: readonly { name: string; size: number }[], multiple = false, limits = law.limits, scoped = false) {
  mocks.selection.mockResolvedValue(files.map(({ name, size }) => new File([new Uint8Array(size)], name, { type: "image/jpeg" })));
  const notice = vi.fn(), notify = vi.fn();
  const task = { signal: new AbortController().signal, progress: vi.fn(), finish: vi.fn() };
  const track = vi.fn(() => task);
  const handle = { pluginId: "raster", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const commands = [{ id: "importPngFile", args: [{ id: "pictureMaximumPixels", schema: { max: limits.maximumPixels } }] }];
  const session = { pluginId: "raster", instanceId: 1, app: { id: "a", actions: scoped ? [{ id: "importPickBegin" }] : [], windowKinds: [], commands }, viewState: { windowId: "w" } };
  const core = { uiLocaleRef: { current: "de" }, openDocumentSessionsRef: { current: new Map() }, sessionWorkRef: { current: { begin: () => () => {} } }, documentTransferRef: { current: { trackDocumentTransfer: track, notifyDocumentTransfer: notify } } };
  const actor = scoped ? { retained: { actions: { watchOperationCompletion: (_result: unknown, receive: (result: object) => void) => { queueMicrotask(() => receive({})); return () => {}; } } } } : undefined;
  const dispatchDirect = async (_actor: unknown, invocation: { action: string; args: unknown }) => {
    const received = await mocks.dispatch(invocation.action, invocation.args);
    return { outcome: "applied", started: received === false ? undefined : { operationId: "1", generation: "1" } };
  };
  const open = () => applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: "image/jpeg", readAs: "dataUrl", importAction: "importPngFile", multiple, maxFileBytes: limits.maximumBytes } }, baseSession: session, core: { ...core, directBrowserActorForSession: () => actor, dispatchDirectBrowserActorCommand: dispatchDirect }, applyDeferredResponse: vi.fn(async () => {}), effectOwner: { inputSeq: 1, plugin: handle, session, browserActor: actor }, showTransientNoticeRef: { current: notice }, uiTerminologyRef: { current: "default" } } as never);
  return { open, notice, notify, task, track };
}

const decodedPicture = (file: Blob, encode: () => Promise<Uint8Array> = async () => Uint8Array.from(law.offer.resizeOutput)) => ({
  width: file.size > 100 ? 6000 : 50, height: file.size > 100 ? 4000 : 50, opaque: true, close: vi.fn(), encode,
});

test("an oversized picture is told with its size, and only the offer imports it scaled", async () => {
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file));
  const { open, notice } = openPicker([law.offer.files[1]!]);
  await open();
  expect(mocks.dispatch).not.toHaveBeenCalled();
  expect(notice).toHaveBeenCalledTimes(1);
  const [told, kind, code, action] = notice.mock.calls[0]!;
  expect([kind, code]).toEqual(["warning", "shell.documentTransfer.picture-too-large"]);
  expect(told).toContain("6.000 × 4.000 Pixel");
  const size = new Intl.NumberFormat("de");
  expect(action.label).toBe(`Mit ${size.format(law.offer.fitted.width)} × ${size.format(law.offer.fitted.height)} importieren`);
  action.run();
  await vi.waitFor(() => expect(mocks.dispatch).toHaveBeenCalled());
  expect(mocks.dispatch.mock.calls[0]![1]).toMatchObject({ name: "large.jpg", payload: `data:image/jpeg;base64,${Buffer.from(law.offer.resizeOutput).toString("base64")}` });
  expect(notice).toHaveBeenCalledTimes(1);
});

test("accepting the resize preserves the whole pick and its order", async () => {
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file));
  const { open, notice } = openPicker(law.offer.files, true);
  await open();
  expect(mocks.dispatch).not.toHaveBeenCalled();
  const action = notice.mock.calls[0]![3];
  action.run();
  action.run();
  await vi.waitFor(() => expect(mocks.dispatch.mock.calls.map(([, args]) => args.name)).toEqual(law.offer.files.map(({ name }) => name)));
});

test("successive resize offers retain the earlier choice and the selection order", async () => {
  const files = [law.offer.files[0]!, law.offer.files[1]!, law.offer.secondOversized, law.offer.files[2]!];
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file));
  const { open, notice } = openPicker(files, true);
  await open();
  notice.mock.calls[0]![3].run();
  await vi.waitFor(() => expect(notice).toHaveBeenCalledTimes(2));
  expect(notice.mock.calls[1]![0]).toContain(law.offer.secondOversized.name);
  expect(mocks.dispatch).not.toHaveBeenCalled();
  notice.mock.calls[1]![3].run();
  await vi.waitFor(() => expect(mocks.dispatch.mock.calls.map(([, args]) => args.name)).toEqual(files.map(({ name }) => name)));
});

test("cancelling the tracked resize before encoding finishes discards the result", async () => {
  const pending = Promise.withResolvers<Uint8Array>();
  const encode = vi.fn(() => pending.promise);
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file, encode));
  const { open, notice, notify, task, track } = openPicker(law.offer.files, true);
  const cancellation = new AbortController();
  task.signal = cancellation.signal;
  await open();
  notice.mock.calls[0]![3].run();
  await vi.waitFor(() => expect(encode).toHaveBeenCalledOnce());
  expect(track.mock.calls).toEqual([[law.offer.files.map(file => file.name).join(", "), "raster"], ["large.jpg", "raster"]]);
  cancellation.abort();
  pending.resolve(Uint8Array.from(law.offer.resizeOutput));
  await vi.waitFor(() => expect(notify).toHaveBeenCalledWith("import-cancelled", "large.jpg", "info"));
  expect(task.finish).toHaveBeenCalledTimes(2);
  expect(mocks.dispatch).not.toHaveBeenCalled();
});

test("reports the byte limit without reoffering an impossible one-pixel resize", async () => {
  const { width, height, maximumBytes } = law.minimumEncoding;
  const file = { name: "pixel.jpg", size: maximumBytes + 1 };
  mocks.codec.mockImplementation(async () => ({
    width, height, opaque: true, close() {}, encode: async () => new Uint8Array(file.size),
  }));
  const { open, notice, notify } = openPicker([file], false, { maximumPixels: width * height, maximumBytes });
  await open();
  notice.mock.calls[0]![3].run();
  await vi.waitFor(() => expect(notify).toHaveBeenCalledWith("import-size-limit", file.name, "error", { maximumBytes }));
  expect(notice).toHaveBeenCalledOnce();
  expect(mocks.dispatch).not.toHaveBeenCalled();
});

test("a scoped resize offer survives picker cleanup and starts a fresh exact guest pick", async () => {
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file));
  const { open, notice } = openPicker([law.offer.files[1]!], false, law.limits, true);
  await open();
  expect(mocks.dispatch.mock.calls.map(([action]) => action)).toEqual(["importPickBegin", "importAbort"]);
  const action = notice.mock.calls[0]![3];
  expect(action.available()).toBe(true);
  action.run();
  await vi.waitFor(() => expect(mocks.dispatch.mock.calls.map(([action]) => action)).toEqual(["importPickBegin", "importAbort", "importPickBegin", "importPngFile", "importPickFinish"]));
  const sequences = mocks.dispatch.mock.calls.map(([, args]) => args.pickSequence);
  expect(sequences[0]).toBe(sequences[1]);
  expect(sequences[2]).not.toBe(sequences[0]);
  expect(sequences.slice(2)).toEqual([sequences[2], sequences[2], sequences[2]]);
});

test("a newer picture selection invalidates the previous offer for the same receiver", async () => {
  const encode = vi.fn(async () => Uint8Array.from(law.offer.resizeOutput));
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file, encode));
  const { open, notice } = openPicker([law.offer.files[1]!]);
  await open();
  const old = notice.mock.calls[0]![3];
  await open();
  expect(old.available()).toBe(false);
  old.run();
  expect(encode).not.toHaveBeenCalled();
  notice.mock.calls[1]![3].run();
  await vi.waitFor(() => expect(mocks.dispatch).toHaveBeenCalledOnce());
  expect(encode).toHaveBeenCalledOnce();
});

test("a replacement selection discards a pending resize result for the same receiver", async () => {
  const pending = Promise.withResolvers<Uint8Array>();
  const encode = vi.fn(() => pending.promise);
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file, encode));
  const { open, notice, notify, task } = openPicker([law.offer.files[1]!]);
  await open();
  notice.mock.calls[0]![3].run();
  await vi.waitFor(() => expect(encode).toHaveBeenCalledOnce());
  await open();
  pending.resolve(Uint8Array.from(law.offer.resizeOutput));
  await vi.waitFor(() => expect(task.finish).toHaveBeenCalledTimes(3));
  expect(mocks.dispatch).not.toHaveBeenCalled();
  expect(notify).not.toHaveBeenCalled();
  expect(notice.mock.calls[1]![3].available()).toBe(true);
});

test("a scoped resize cannot start before the old pick confirms retirement", async () => {
  const cleanup = Promise.withResolvers<void>();
  mocks.dispatch.mockImplementation((action: string) => action === "importAbort" ? cleanup.promise : undefined);
  const encode = vi.fn(async () => Uint8Array.from(law.offer.resizeOutput));
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file, encode));
  const { open, notice } = openPicker([law.offer.files[1]!], false, law.limits, true);
  const first = open();
  await vi.waitFor(() => expect(mocks.dispatch.mock.calls.map(([action]) => action)).toEqual(["importPickBegin", "importAbort"]));
  notice.mock.calls[0]![3].run();
  await Promise.resolve();
  expect(encode).not.toHaveBeenCalled();
  cleanup.resolve();
  await first;
  await vi.waitFor(() => expect(mocks.dispatch.mock.calls.map(([action]) => action)).toEqual(["importPickBegin", "importAbort", "importPickBegin", "importPngFile", "importPickFinish"]));
});

test("a scoped resize remains unavailable when retirement fails", async () => {
  mocks.dispatch.mockImplementation((action: string) => {
    if (action === "importAbort") throw new Error("transport closed");
  });
  const encode = vi.fn(async () => Uint8Array.from(law.offer.resizeOutput));
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file, encode));
  const { open, notice, notify } = openPicker([law.offer.files[1]!], false, law.limits, true);
  await open();
  expect(notice.mock.calls[0]![3].available()).toBe(false);
  notice.mock.calls[0]![3].run();
  expect(notify).toHaveBeenCalledWith("import-unconfirmed", "Import", "warning");
  expect(mocks.dispatch.mock.calls.map(([action]) => action)).toEqual(["importPickBegin", "importAbort"]);
  expect(encode).not.toHaveBeenCalled();
});

test("a missing scoped retirement receipt produces one unconfirmed resize notice", async () => {
  mocks.dispatch.mockImplementation((action: string) => action === "importAbort" ? false : undefined);
  mocks.codec.mockImplementation(async (file: Blob) => decodedPicture(file));
  const { open, notice, notify } = openPicker([law.offer.files[1]!], false, law.limits, true);
  await open();
  expect(notice.mock.calls[0]![3].available()).toBe(false);
  expect(notify).toHaveBeenCalledExactlyOnceWith("import-unconfirmed", "Import", "warning");
});

test("cancelling while checking a picture discards its decode and prevents an offer", async () => {
  const { open, notice, notify, task, track } = openPicker([law.offer.files[1]!]);
  const cancellation = new AbortController();
  task.signal = cancellation.signal;
  const pending = Promise.withResolvers<ReturnType<typeof decodedPicture>>();
  mocks.codec.mockReturnValue(pending.promise);
  const opening = open();
  await vi.waitFor(() => expect(mocks.codec).toHaveBeenCalledOnce());
  const trackedDuringDecode = track.mock.calls.length;
  cancellation.abort();
  const result = decodedPicture(new Blob([new Uint8Array(law.offer.files[1]!.size)]));
  pending.resolve(result);
  await opening;
  expect(trackedDuringDecode).toBe(1);
  expect(result.close).toHaveBeenCalledOnce();
  expect(task.finish).toHaveBeenCalledOnce();
  expect(notice).not.toHaveBeenCalled();
  expect(notify).toHaveBeenCalledExactlyOnceWith("import-cancelled", "large.jpg", "info");
  expect(mocks.dispatch).not.toHaveBeenCalled();
});
