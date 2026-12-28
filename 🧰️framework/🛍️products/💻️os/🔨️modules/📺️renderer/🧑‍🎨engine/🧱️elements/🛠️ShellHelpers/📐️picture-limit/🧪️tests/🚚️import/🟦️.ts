// @vitest-environment node
/** 🚚️ A picked picture above the command's limit reaches the program only after the person asks for the scaled copy, through
 * the real document-load effect; only the picker, the decoder and the dispatch are stubbed. */
import { expect, test, vi } from "vitest";
import { applyRequestFileOpenEffect } from "../../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts";

const mocks = vi.hoisted(() => ({ selection: vi.fn(), dispatch: vi.fn(), codec: vi.fn() }));
vi.mock("../../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts", async (original) => ({ ...(await original<object>()), requestFileSelectionV1: mocks.selection, fileChooserAllowedV1: () => true }));
vi.mock("../../../🔩️plumbing/🚀️effect-dispatch/🟦️.ts", () => ({ makeEffectDispatchOne: () => async (action: string, args: unknown) => mocks.dispatch(action, args), ownedEffectInvocationV1: vi.fn() }));
vi.mock("../../../📷️picture-import/🟦️.ts", async (original) => ({ ...(await original<object>()), browserPictureCodec: mocks.codec }));
vi.mock("../../../../🔌️PluginRuntime/🟦️.tsx", () => ({ coerceWireBytes: vi.fn() }));

test("an oversized picture is told with its size, and only the offer imports it scaled", async () => {
  mocks.codec.mockImplementation(async (file: Blob) => ({ width: file.size > 100 ? 6000 : 50, height: file.size > 100 ? 4000 : 50, opaque: true, close: () => {}, encode: async () => new Uint8Array([1, 2, 3]) }));
  mocks.selection.mockResolvedValue([new File([new Uint8Array(1000)], "large.jpg", { type: "image/jpeg" })]);
  const notice = vi.fn(), notify = vi.fn();
  const handle = { pluginId: "raster", subscribeOperationCompletions: () => () => {}, subscribeOperationTerminals: () => () => {} };
  const commands = [{ id: "importPngFile", args: [{ id: "pictureMaximumPixels", schema: { max: 16_777_216 } }] }];
  const session = { pluginId: "raster", instanceId: 1, app: { id: "a", actions: [], windowKinds: [], commands }, viewState: { windowId: "w" } };
  const core = { uiLocaleRef: { current: "de" }, openDocumentSessionsRef: { current: new Map() }, sessionWorkRef: { current: { begin: () => () => {} } }, documentTransferRef: { current: { trackDocumentTransfer: () => ({ signal: new AbortController().signal, progress: () => {}, finish: () => {} }), notifyDocumentTransfer: notify } } };
  await applyRequestFileOpenEffect({ loadedPlugins: [{ handle }], isCurrentEffectOwner: () => true, resolvedTargetViewState: () => session.viewState, effect: { requestFileOpen: { accept: "image/jpeg", readAs: "dataUrl", importAction: "importPngFile", multiple: false, maxFileBytes: 16_777_216 } }, baseSession: session, core, applyDeferredResponse: vi.fn(async () => {}), effectOwner: { inputSeq: 1, plugin: handle, session }, showTransientNoticeRef: { current: notice }, uiTerminologyRef: { current: "default" } } as never);
  expect(mocks.dispatch).not.toHaveBeenCalled();
  expect(notice).toHaveBeenCalledTimes(1);
  const [told, kind, code, action] = notice.mock.calls[0]!;
  expect([kind, code]).toEqual(["warning", "shell.documentTransfer.picture-too-large"]);
  expect(told).toContain("6.000 × 4.000 Pixel");
  expect(action.label).toBe("Mit 5.016 × 3.344 importieren");
  action.run();
  await vi.waitFor(() => expect(mocks.dispatch).toHaveBeenCalled());
  expect(mocks.dispatch.mock.calls[0]![1]).toMatchObject({ name: "large.jpg", payload: `data:image/jpeg;base64,${Buffer.from([1, 2, 3]).toString("base64")}` });
  expect(notice).toHaveBeenCalledTimes(1);
});
