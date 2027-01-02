/** 🧪️ The media clipboard port against real PNG bytes: publication, paste capture, routing, the import path and its limit, with `sharp` as the independent decoder. */
import sharp from "sharp";
import limits from "./media-refusal-limits.json";
import fallback from "./clipboard-fallback.json";
import routing from "./media-routing-passes.json";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AppDefinition } from "@semio-tech/framework";
import {
  fragmentPngBytesV1, MEDIA_CLIPBOARD_BYTES_ARG, MEDIA_CLIPBOARD_TYPES_ARG, mediaClipboardNoticeTextV1, mediaClipboardPortsV1,
  pastedMediaImportEffectV1, preselectedFilesV1, readClipboardMediaV1, routeMediaFilesV1, systemPasteArgsV1, takeOfferedSystemPasteV1, takePastedMediaV1,
} from "../🟦️.ts";
import { captureSystemMediaPaste, chooseOwnedClipboardSourceV1, pasteActionWithRetainedFragment, publishClipboardOutcomeV1, writeSystemClipboardText } from "../../🪟️window-panes/📋️clipboard-activation/🟦️.ts";
import publication from "./clipboard-publication.json";
import ownerFixture from "./clipboard-owner.json";
import { FileOpenSizeRefusalV1, readSelectedFilesBoundedV1 } from "../../🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { documentTransferNoticeTextV1, documentExportFailureNoticeV1, openSecretPromptTextV1, DOCUMENT_TRANSFER_RETRY_LABEL_V1 } from "../../🧾️transfer-checkin-tutorial/🟦️.ts";
import declaration from "../../../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/📋️media-clipboard-port.json";

const PIXELS = Buffer.from([255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 0, 9, 8, 7, 255]);
const png = async (): Promise<Uint8Array<ArrayBuffer>> => new Uint8Array(await sharp(PIXELS, { raw: { width: 2, height: 2, channels: 4 } }).png().toBuffer());
const decoded = async (bytes: ArrayBuffer | Uint8Array): Promise<number[]> => Array.from(await sharp(Buffer.from(bytes as ArrayBuffer)).ensureAlpha().raw().toBuffer());
const bytesOf = (blob: Blob): Promise<ArrayBuffer> => new Promise((resolve) => { const reader = new FileReader(); reader.onload = () => resolve(reader.result as ArrayBuffer); reader.readAsArrayBuffer(blob); });
const app = {
  commands: [{ id: "importImage", args: [
    { id: declaration.typesArg, schema: { kind: "string", options: declaration.mimeTypes.map((value) => ({ value })) } },
    { id: declaration.bytesArg, schema: { kind: "number", max: declaration.maximumBytes } },
  ] }],
  modes: [],
} as unknown as AppDefinition;
const ports = mediaClipboardPortsV1(app);
const port = ports[0]!;
const fragment = async () => ({ schema: "s.raster.clipboard.v1", mediaType: { class: "twoD", form: "raster" }, dslText: "{\"version\":1}", packBytes: Array.from(await png()) });

class FakeClipboardItem {
  readonly items: Record<string, Blob>;

  constructor(items: Record<string, Blob>) { this.items = items; }
}

afterEach(() => vi.unstubAllGlobals());

describe("🖼️ media clipboard port", () => {
  it.each(publication)("reports the actual clipboard write ($locale, $succeeds)", async ({ locale, succeeds, expected }) => {
    const writeText = vi.fn(async () => { if (!succeeds) throw new DOMException("denied", "NotAllowedError"); });
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    const notices: { message: string; success: boolean }[] = [];
    await publishClipboardOutcomeV1({ schema: "text.plain", dslText: "<svg/>", label: "SVG" }, locale, () => true, (message, success) => notices.push({ message, success }));
    expect(writeText).toHaveBeenCalledWith("<svg/>");
    expect(notices).toEqual([{ message: expected, success: succeeds }]);
  });

  it("does not announce a result after the owner has gone", async () => {
    vi.stubGlobal("navigator", { clipboard: { writeText: async () => {} } });
    const notify = vi.fn();
    await publishClipboardOutcomeV1({ dslText: "<svg/>", label: "SVG" }, "en", () => false, notify);
    expect(notify).not.toHaveBeenCalled();
  });

  it("removes a retired owner's queued export without replacing the system clipboard", async () => {
    const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    const writeText = vi.fn(async (text: string) => {
      if (text !== ownerFixture.held) return;
      started.resolve();
      await finish.promise;
    });
    vi.stubGlobal("navigator", { clipboard: { writeText } });

    let current = true;
    const notify = vi.fn();
    const held = writeSystemClipboardText({ dslText: ownerFixture.held });
    await started.promise;
    const retired = publishClipboardOutcomeV1({ dslText: ownerFixture.retired, label: "SVG" }, "en", () => current, notify);
    current = false;
    const next = writeSystemClipboardText({ dslText: ownerFixture.next });
    finish.resolve();
    await Promise.all([held, retired, next]);

    expect(writeText.mock.calls.flat()).toEqual(ownerFixture.expectedTextWrites);
    expect(notify).not.toHaveBeenCalled();
  });

  it("skips a retired PNG export's text fallback", async () => {
    const started = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
    const write = vi.fn(async () => {
      started.resolve();
      await finish.promise;
    });
    const writeText = vi.fn(async () => {});
    vi.stubGlobal("ClipboardItem", FakeClipboardItem);
    vi.stubGlobal("navigator", { clipboard: { write, writeText } });

    let current = true;
    const notify = vi.fn();
    const request = publishClipboardOutcomeV1({ ...await fragment(), dslText: ownerFixture.pngFallback, label: "PNG" }, "en", () => current, notify);
    await started.promise;
    current = false;
    finish.reject(new DOMException("denied", "NotAllowedError"));
    await request;

    expect(write).toHaveBeenCalledOnce();
    expect(writeText).not.toHaveBeenCalled();
    expect(notify).not.toHaveBeenCalled();
  });

  it("does not report image success when only the fallback text was written", async () => {
    vi.stubGlobal("navigator", { clipboard: { writeText: async () => {} } });
    const notices: { message: string; success: boolean }[] = [];
    await publishClipboardOutcomeV1({ ...await fragment(), label: "PNG" }, "en", () => true, (message, success) => notices.push({ message, success }));
    expect(notices).toEqual([{ message: "Could not copy as PNG to the system clipboard.", success: false }]);
  });
  it("reads the declaration the manifest publishes and leaves other apps without a port", () => {
    expect([MEDIA_CLIPBOARD_TYPES_ARG, MEDIA_CLIPBOARD_BYTES_ARG]).toEqual([declaration.typesArg, declaration.bytesArg]);
    expect(port).toEqual({ action: "importImage", mimeTypes: declaration.mimeTypes, maximumBytes: declaration.maximumBytes });
    expect(mediaClipboardPortsV1({ commands: [{ id: "paste", args: [] }], modes: [] } as unknown as AppDefinition)).toEqual([]);
  });

  it("publishes a raster fragment as a PNG other applications decode, with its text lane beside it", async () => {
    const written: FakeClipboardItem[] = [];
    vi.stubGlobal("ClipboardItem", FakeClipboardItem);
    vi.stubGlobal("navigator", { clipboard: { write: async (items: FakeClipboardItem[]) => void written.push(...items), writeText: vi.fn() } });
    expect(await writeSystemClipboardText(await fragment())).toBe(true);
    expect(await decoded(await bytesOf(written[0]!.items["image/png"]!))).toEqual(Array.from(PIXELS));
    expect(new TextDecoder().decode(await bytesOf(written[0]!.items["text/plain"]!))).toBe("{\"version\":1}");
    expect(fragmentPngBytesV1({ mediaType: { class: "text", form: "document" }, packBytes: Array.from(await png()) })).toBeUndefined();
  });

  it("says why an image stayed off the system clipboard and still writes the text", async () => {
    const writeText = vi.fn(async () => {});
    const refused: string[] = [];
    vi.stubGlobal("navigator", { clipboard: { writeText } });
    await writeSystemClipboardText(await fragment(), (notice) => refused.push(notice));
    vi.stubGlobal("ClipboardItem", FakeClipboardItem);
    vi.stubGlobal("navigator", { clipboard: { writeText, write: async () => { throw new DOMException("no", "NotAllowedError"); } } });
    await writeSystemClipboardText(await fragment(), (notice) => refused.push(notice));
    expect(refused).toEqual(["copy-unsupported", "copy-denied"]);
    expect(writeText).toHaveBeenCalledTimes(2);
    for (const notice of ["copy-unsupported", "copy-denied", "paste-unsupported", "paste-denied", "paste-type"] as const) {
      expect(mediaClipboardNoticeTextV1(notice, "de-CH")).not.toBe(mediaClipboardNoticeTextV1(notice, "en-GB"));
    }
  });

  it("captures the images of a native paste and offers them exactly once", async () => {
    const target = new EventTarget();
    const read = captureSystemMediaPaste(target);
    const file = new File([await png()], "shot.png", { type: "image/png" });
    target.dispatchEvent(Object.assign(new Event("paste"), { clipboardData: { items: [{ kind: "file", type: "image/png", getAsFile: () => file }], getData: () => "" } }));
    const pasted = await read();
    expect(pasted).toEqual({ text: undefined, files: [file], captured: true });
    expect(systemPasteArgsV1([], { ...pasted, files: [] })).toEqual({});
    const token = systemPasteArgsV1(ports, pasted).systemMedia;
    expect(takePastedMediaV1(token)).toEqual([file]);
    expect(takePastedMediaV1(token)).toBeUndefined();
  });

  for (const timing of ["settled", "pending"] as const) {
    it(`keeps the retained cut when system publication is denied (${timing})`, async () => {
      let rejectWrite!: (error: Error) => void;
      const denied = new Promise<void>((_, reject) => { rejectWrite = reject; });
      vi.stubGlobal("ClipboardItem", FakeClipboardItem);
      vi.stubGlobal("navigator", { clipboard: { write: () => denied, writeText: async () => { throw new DOMException("no", "NotAllowedError"); } } });
      const retained = await fragment();
      expect(retained.dslText).toBe(fallback.fragmentText);
      const write = writeSystemClipboardText(retained);
      if (timing === "settled") { rejectWrite(new DOMException("no", "NotAllowedError")); expect(await write).toBe(false); }
      const target = new EventTarget();
      const read = captureSystemMediaPaste(target);
      const file = new File([await png()], "stale.png", { type: "image/png" });
      target.dispatchEvent(Object.assign(new Event("paste"), { clipboardData: { items: [{ kind: "file", type: "image/png", getAsFile: () => file }], getData: (type: string) => type === "text/plain" ? fallback.staleText : "" } }));
      if (timing === "pending") { rejectWrite(new DOMException("no", "NotAllowedError")); expect(await write).toBe(false); }
      const pasted = await read();
      expect(pasted.text).toBeUndefined();
      expect(pasted.files).toHaveLength(fallback.expected.files);
      expect(pasted.captured).toBe(fallback.expected.captured);
      const args = systemPasteArgsV1(ports, pasted);
      expect(args).toEqual({});
      const action = { action: "paste", commandAddress: { owner: { app: { pluginId: "raster", appId: "editor" } }, commandId: "paste" }, args };
      expect(pasteActionWithRetainedFragment(action, retained).args).toEqual({ fragment: retained });
      expect(await decoded(Uint8Array.from(retained.packBytes))).toEqual(Array.from(PIXELS));
    });
  }

  it("offers a denied Cut and a later native PNG as distinct clipboard sources", async () => {
    const readSystem = vi.fn();
    vi.stubGlobal("ClipboardItem", FakeClipboardItem);
    vi.stubGlobal("navigator", { clipboard: {
      write: async () => { throw new DOMException("no", "NotAllowedError"); },
      writeText: async () => { throw new DOMException("no", "NotAllowedError"); },
      read: readSystem,
    } });
    const retained = await fragment();
    expect(await writeSystemClipboardText(retained)).toBe(false);
    const target = new EventTarget();
    const read = captureSystemMediaPaste(target, true);
    const replacement = Uint8Array.from(PIXELS).map(value => value ^ 127);
    const bytes = await sharp(replacement, {raw: {width: 2, height: 2, channels: 4}}).png().toBuffer();
    const file = new File([new Uint8Array(bytes)], "external.png", { type: "image/png" });
    target.dispatchEvent(Object.assign(new Event("paste"), { clipboardData: { items: [{ kind: "file", getAsFile: () => file }], getData: (type: string) => type === "text/plain" ? "External image caption" : "" } }));
    const captured = await read();
    expect(captured).toMatchObject({ files: [file], captured: true, needsSourceChoice: true });
    const args = systemPasteArgsV1(ports, captured);
    expect(args.systemPasteChoice).toBe(true);
    expect(args.systemText).toBeUndefined();
    const carried = takeOfferedSystemPasteV1(args.systemMedia);
    expect(carried).toEqual({ files: [file], text: "External image caption" });
    expect(takePastedMediaV1(args.systemMedia)).toBeUndefined();
    expect(await decoded(await bytesOf(carried!.files[0]!))).toEqual(Array.from(replacement));
    expect(await decoded(Uint8Array.from(retained.packBytes))).toEqual(Array.from(PIXELS));
    expect(readSystem).not.toHaveBeenCalled();
  });

  it("retires a clipboard choice whose original document leaves during the prompt", async () => {
    vi.useFakeTimers();
    try {
      let current = true;
      const ask = vi.fn((signal: AbortSignal) => new Promise<"system" | null>(resolve => signal.addEventListener("abort", () => resolve(null), { once: true })));
      const choice = chooseOwnedClipboardSourceV1(() => current, ask);
      expect(ask).toHaveBeenCalledOnce();
      current = false;
      await vi.advanceTimersByTimeAsync(100);
      expect(await choice).toBeNull();
      expect(vi.getTimerCount()).toBe(0);
      expect(await chooseOwnedClipboardSourceV1(() => current, ask)).toBeNull();
      expect(ask).toHaveBeenCalledOnce();
    } finally { vi.useRealTimers(); }
  });

  it("discards clipboard source metadata before dispatching a retained or external fragment", async () => {
    const retained = await fragment();
    const paste = { action: "paste", commandAddress: { owner: { app: { pluginId: "raster", appId: "editor" } }, commandId: "paste" } };
    expect(pasteActionWithRetainedFragment({ ...paste, args: { systemPasteChoice: true } }, retained).args).toEqual({ fragment: retained });
    expect(pasteActionWithRetainedFragment({ ...paste, args: { systemPasteChoice: true, systemText: retained.dslText } }, undefined).args)
      .toEqual({ fragment: { schema: "text.plain", mediaType: { class: "text", form: "document" }, dslText: retained.dslText, sourceApp: "system-clipboard", label: "" } });
  });

  it("restores native paste capture after a later successful publication", async () => {
    vi.stubGlobal("ClipboardItem", FakeClipboardItem);
    vi.stubGlobal("navigator", { clipboard: { write: async () => {} } });
    expect(await writeSystemClipboardText(await fragment())).toBe(true);
    const target = new EventTarget();
    const read = captureSystemMediaPaste(target);
    const file = new File([await png()], "external.png", { type: "image/png" });
    target.dispatchEvent(Object.assign(new Event("paste"), { clipboardData: { items: [{ kind: "file", type: "image/png", getAsFile: () => file }], getData: (type: string) => type === "text/plain" ? fallback.staleText : "" } }));
    expect(await read()).toEqual({ text: fallback.staleText, files: [file], captured: true });
  });

  it("places a file under the type of its content and leaves what no port lists", async () => {
    const shot = new File([await png()], "shot.bin", { type: "" });
    const other = new File(["{}"], "a.semio", { type: "" });
    const large = new File([await png(), new Uint8Array(port.maximumBytes)], "large.png", { type: "image/png" });
    const routed = await routeMediaFilesV1(ports, [shot, other, large]);
    expect(routed.groups.map((group) => [group.port.action, group.files.map((file) => [file.name, file.type])])).toEqual([["importImage", [["shot.bin", "image/png"]]]]);
    expect(await decoded(await bytesOf(routed.groups[0]!.files[0]!))).toEqual(Array.from(PIXELS));
    expect(routed.unrouted).toEqual([other]);
    expect(routed.refused).toEqual([{ file: large, maximumBytes: port.maximumBytes }]);
  });

  it("reads the immutable file header once while each target applies its own policy", async () => {
    const file = new File([await png()], routing.name, { lastModified: routing.lastModified });
    const firstRead = vi.spyOn(file, "slice");
    expect((await routeMediaFilesV1([], [file])).unrouted).toEqual([file]);
    expect(firstRead).not.toHaveBeenCalled();
    const [first, concurrent] = await Promise.all([routeMediaFilesV1(ports, [file]), routeMediaFilesV1(ports, [file])]);
    const placed = first.groups[0]!.files[0]!;
    expect(concurrent.groups[0]!.files[0]!.type).toBe(routing.mimeType);
    const routedRead = vi.spyOn(placed, "slice");
    const stricter = { ...port, maximumBytes: routing.stricterBytes };
    expect((await routeMediaFilesV1([stricter], [placed])).refused).toEqual([{ file: placed, maximumBytes: routing.stricterBytes }]);
    expect((await routeMediaFilesV1(ports, [placed])).groups[0]!.files[0]).toBe(placed);
    expect([firstRead.mock.calls.length, routedRead.mock.calls.length]).toEqual(routing.expectedReads);
    expect([placed.name, placed.type, placed.lastModified]).toEqual([routing.name, routing.mimeType, routing.lastModified]);
    expect(await decoded(await bytesOf(placed))).toEqual(Array.from(PIXELS));
  });

  it("retries a temporary read failure without reusing another file's header", async () => {
    const file = new File([await png()], routing.name);
    const read = vi.spyOn(file, "slice").mockImplementationOnce(() => { throw new Error("temporary read failure"); });
    await expect(routeMediaFilesV1(ports, [file])).rejects.toThrow("temporary read failure");
    const other = new File(["{}"], routing.name);
    expect((await routeMediaFilesV1(ports, [other])).unrouted).toEqual([other]);
    expect((await routeMediaFilesV1(ports, [file])).groups[0]!.files[0]!.type).toBe(routing.mimeType);
    expect(read).toHaveBeenCalledTimes(2);
  });

  it("reports the exact MIME-specific limit applied to each refused import", async () => {
    const selected = [new File([limits.svg], "drawing.svg", { type: "image/svg+xml" }), new File([await png()], "photo.png", { type: "image/png" })];
    const routed = await routeMediaFilesV1([limits.port], selected);
    expect(routed.groups).toEqual([]);
    expect(routed.refused.map(({ file, maximumBytes }) => [file.type, maximumBytes])).toEqual(limits.refused);
  });

  it("imports a pasted PNG through the bounded file path without losing a pixel", async () => {
    const file = new File([await png()], "shot.png", { type: "image/png" });
    const effect = pastedMediaImportEffectV1(port, [file]);
    expect(effect).toMatchObject({ requestFileOpen: { importAction: "importImage", readAs: "dataUrl", maxFileBytes: declaration.maximumBytes, multiple: false } });
    const [opened] = await readSelectedFilesBoundedV1(preselectedFilesV1(effect as object)!, "dataUrl", port.maximumBytes, { signal: new AbortController().signal, progress: () => {} });
    expect(await decoded(Buffer.from(opened!.contents.split(",")[1]!, "base64"))).toEqual(Array.from(PIXELS));
  });

  it("labels a bounded file with its own media type, or as unspecified bytes when it has none that is valid", async () => {
    for (const [type, label] of [["image/png", "image/png"], ["image/jpeg", "image/jpeg"], ["", "application/octet-stream"], ["png", "application/octet-stream"]] as const) {
      const [opened] = await readSelectedFilesBoundedV1([new File([new Uint8Array([1, 2, 3])], "a", { type })], "dataUrl", port.maximumBytes, { signal: new AbortController().signal, progress: () => {} });
      expect(opened!.contents).toBe(`data:${label};base64,AQID`);
    }
  });

  it("refuses a pasted image above the limit with that number in English and German", async () => {
    const file = new File([new Uint8Array(port.maximumBytes + 1)], "large.png", { type: "image/png" });
    const refusal = await readSelectedFilesBoundedV1([file], "dataUrl", port.maximumBytes, { signal: new AbortController().signal, progress: () => {} }).catch((error: unknown) => error);
    expect(refusal).toBeInstanceOf(FileOpenSizeRefusalV1);
    expect(documentTransferNoticeTextV1("import-size-limit", file.name, "en", port.maximumBytes)).toContain("16.0 MiB");
    expect(documentTransferNoticeTextV1("import-size-limit", file.name, "de", port.maximumBytes)).toContain("16,0 MiB");
  });

  it("reads the clipboard for a menu paste and names a refusal", async () => {
    const blob = new Blob([await png()], { type: "image/png" });
    vi.stubGlobal("navigator", { clipboard: { read: async () => [{ types: ["image/png"], getType: async () => blob }] } });
    const read = await readClipboardMediaV1();
    expect(read.kind === "read" && await decoded(await bytesOf(read.files[0]!))).toEqual(Array.from(PIXELS));
    vi.stubGlobal("navigator", { clipboard: { read: async () => { throw new DOMException("no", "NotAllowedError"); } } });
    expect(await readClipboardMediaV1()).toEqual({ kind: "refused", reason: "paste-denied" });
    vi.stubGlobal("navigator", { clipboard: {} });
    expect(await readClipboardMediaV1()).toEqual({ kind: "refused", reason: "paste-unsupported" });
  });
});

describe("transfer notice interpolation", () => {
  it("keeps filenames literal and formats limits in every displayed language", () => {
    const name = "sample-$&-{limit}.png";
    const notice = documentTransferNoticeTextV1("import-size-limit", name, "zz", 16 * 1024 * 1024);
    expect(notice).toContain(name);
    expect(notice).toContain("16.0 MiB");
    expect(notice).toContain("16,0 MiB");
    expect(openSecretPromptTextV1("body", name, "en")).toContain(name);
  });
});

describe("failed export notices", () => {
  it("name the file in every language, tell a stalled export apart and offer a retry", () => {
    expect(documentExportFailureNoticeV1(new Error("media-export.deadline"))).toBe("export-stalled");
    expect(documentExportFailureNoticeV1(new Error("media-export.length"))).toBe("export-failed");
    for (const notice of ["export-failed", "export-stalled", "export-cancelled"] as const)
      for (const locale of ["en", "de"]) expect(documentTransferNoticeTextV1(notice, "mesh.glb", locale)).toContain("mesh.glb");
    expect(DOCUMENT_TRANSFER_RETRY_LABEL_V1).toEqual({ en: "Try again", de: "Erneut versuchen" });
  });
});
