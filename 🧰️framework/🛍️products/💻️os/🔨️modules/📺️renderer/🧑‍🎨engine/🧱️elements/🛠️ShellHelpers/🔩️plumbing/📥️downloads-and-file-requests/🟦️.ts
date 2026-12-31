/** 📥️ Shell plumbing, downloads and file requests: the media-export and data-url downloads, the backbone file and folder path requests, the file open and selection requests and the bounded blob reads. */
import { MetadataRemovalJob } from "../../../../../../../../../🔨️modules/🔲️pixels/🖼️image/🧼️metadata/🟦️.ts";
import { MEDIA_EXPORT_BASE64_ENCODING, MediaExportEncodingError, mediaExportBytes } from "@semio-tech/framework";
import { wireMediaExportEncoding } from "@semio-tech/framework-actor/wire-turn";
import { segmentedDownloadSinkFactory, type SegmentedDownloadSinkFactory } from "../../../📤️SegmentedDownload/🟦️.ts";
import { MEDIA_SNIFF_BYTES_V1, mediaContentTypeV1, PICTURE_MEDIA_TYPES_V1 } from "../../🖼️media-clipboard/🧭️route/🟦️.ts";

//#region ShellHelpers
export const DOWNLOAD_MEDIA_EXPORT_REVOKE_MS = 10_000;

/** 📥️ Recovers the guest's `encoding` from the wire, whatever shape the WIT `option<string>`
 * arrived in — the SAME reader both renderer doors use (`🖼️wire-turn.ts`). Reading it flat here is
 * what dropped it for every binary export (`📓️io-surface-2026-09-13.md` §7.3). What the string MEANS
 * is `kernel::mediaExportBytes`; a `SEGMENTED_DOWNLOAD_MARKER_PREFIX` value is a handle, not an
 * encoding, and is consumed by the segmented lane before either reaches the bytes. */
export const mediaExportEncodingText = wireMediaExportEncoding;

/** 📥️ Host download of guest `download-media-export`. The bytes come from the kernel's own
 * `(data, encoding)` contract — not a local `atob` branch — so text stays text, base64 becomes bytes,
 * and an encoding no shell knows is a loud typed refusal rather than a corrupt file. The anchor must
 * be in the document and the object URL must outlive the click or the browser drops the file. */
export function downloadMediaExport(filename: string, mimeType: string, data: string, encoding?: string): void {
  if (typeof document === "undefined") return;
  downloadMediaExportBytes(filename, mimeType, mediaExportBytes(data, encoding));
}

/** 📥️ Delivers one native byte array as an anchor download. */
export function downloadMediaExportBytes(filename: string, mimeType: string, bytes: Uint8Array): void {
  if (typeof document === "undefined") return;
  downloadMediaExportBlob(filename, new Blob([bytes.slice()], { type: mimeType }));
}

/** 🧾️ Keeps the anchored Blob alive through a complete browser download handoff. */
export function downloadMediaExportBlob(filename: string, blob: Blob): void {
  if (typeof document === "undefined") return;
  const anchor = document.createElement("a");
  const url = URL.createObjectURL(blob);
  const release = () => {
    anchor.remove();
    URL.revokeObjectURL(url);
  };
  try {
    anchor.href = url;
    anchor.download = filename;
    anchor.style.display = "none";
    document.body.appendChild(anchor);
    anchor.click();
    window.setTimeout(release, DOWNLOAD_MEDIA_EXPORT_REVOKE_MS);
  } catch (error) {
    release();
    throw error;
  }
}

/** 🌊 The default shell sink delivers the verified Blob of its ordered pages. */
export const shellSegmentedDownloadSinkFactory: SegmentedDownloadSinkFactory = segmentedDownloadSinkFactory(downloadMediaExportBlob);

export const INLINE_BASE64_DOWNLOAD_THRESHOLD = 1024 * 1024;
const INLINE_BASE64_PAGE_CHARACTERS = 128 * 1024;

type InlineBase64DownloadControl = Readonly<{
  signal: AbortSignal;
  assertOwner: () => void;
  progress: (completed: number, total: number) => void;
  yieldToHost: () => Promise<void>;
}>;

/** 📦️ Decodes canonical Base64 in quartet-aligned pages before handing the complete Blob to the browser. */
export async function downloadInlineBase64V1(filename: string, mimeType: string, data: string, control: InlineBase64DownloadControl): Promise<number> {
  const assertCurrent = () => {
    control.assertOwner();
    control.signal.throwIfAborted();
  };
  assertCurrent();
  if (data.length % 4 !== 0) throw new MediaExportEncodingError("malformed", MEDIA_EXPORT_BASE64_ENCODING, "invalid length");
  const padding = data.endsWith("==") ? 2 : data.endsWith("=") ? 1 : 0;
  const total = data.length / 4 * 3 - padding;
  const sink = await shellSegmentedDownloadSinkFactory(filename, mimeType);
  let written = 0;
  try {
    assertCurrent();
    control.progress(0, total);
    for (let offset = 0; offset < data.length; offset += INLINE_BASE64_PAGE_CHARACTERS) {
      await control.yieldToHost();
      assertCurrent();
      const end = Math.min(offset + INLINE_BASE64_PAGE_CHARACTERS, data.length);
      const bytes = mediaExportBytes(data.slice(offset, end), MEDIA_EXPORT_BASE64_ENCODING);
      if (end < data.length && bytes.byteLength !== (end - offset) / 4 * 3) {
        throw new MediaExportEncodingError("malformed", MEDIA_EXPORT_BASE64_ENCODING, "padding before the final quartet");
      }
      await sink.write(bytes);
      assertCurrent();
      written += bytes.byteLength;
      control.progress(written, total);
    }
    assertCurrent();
    await sink.close();
    return written;
  } catch (error) {
    await sink.abort(error);
    throw error;
  }
}

export function downloadDataUrl(filename: string, dataUrl: string): void {
  if (typeof document === "undefined") return;
  const anchor = document.createElement("a");
  anchor.href = dataUrl;
  anchor.download = filename;
  anchor.click();
}

/** 📤️ Opens the native file picker. Resolves with one entry per selected file, in selection order —
 * always an array (empty on cancel) so single-file callers just read `[0]` and `multiple` callers can
 * fan out over the whole list; single-file behavior (one `<input>`, one resolved entry) is unchanged
 * when `multiple` is false/absent. */
type FileWithNativePath = File & { readonly path?: string };

/** 📂 Opens a single-file picker for backbone `file://` attach — resolves an absolute path when the
 * host exposes one (`File.path` on native shells); otherwise `null` (cancel or path unavailable). */
export function requestBackboneFilePath(accept = ".json,application/json"): Promise<string | null> {
  if (typeof document === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.onchange = () => {
      const file = input.files?.[0] as FileWithNativePath | undefined;
      resolve(file?.path?.trim() ? file.path : null);
    };
    input.oncancel = () => resolve(null);
    input.click();
  });
}

/** 📂 Opens a folder picker for backbone `folder://` attach — resolves an absolute directory path when
 * the host exposes one; otherwise `null`. */
export function requestBackboneFolderPath(): Promise<string | null> {
  if (typeof document === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.webkitdirectory = true;
    input.onchange = () => {
      const files = input.files;
      const first = files?.[0] as FileWithNativePath | undefined;
      if (!first) {
        resolve(null);
        return;
      }
      const native = first.path?.trim();
      if (native) {
        resolve(native.replace(/[/\\][^/\\]+$/, "") || native);
        return;
      }
      resolve(null);
    };
    input.oncancel = () => resolve(null);
    input.click();
  });
}

/** 📂️ Reads files from {@link requestFileSelectionV1}; chooser cancellation settles before any file read. */
export async function requestFileOpen(accept: string, readAs?: string, multiple?: boolean): Promise<readonly { contents: string; name: string }[]> {
  const files = await requestFileSelectionV1(accept, multiple);
  return readSelectedFilesBoundedV1(files, readAs, NATURAL_FILE_BROWSER_MAXIMUM_BYTES_V1, {
    signal: new AbortController().signal,
    progress: () => {},
  });
}

/** 📏️ Maximum browser-owned natural-file buffer admitted before native codec admission. */
export const NATURAL_FILE_BROWSER_MAXIMUM_BYTES_V1 = 512 * 1024 * 1024;

/** 🧩️ Maximum Blob slice materialized by one cancellable natural-file read turn. */
export const NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1 = 256 * 1024;

let offered: readonly File[] | null = null;

/** 🤲️ Hands files the app already holds to the next {@link requestFileSelectionV1}, which then settles with them without a chooser; the returned call withdraws an offer nobody took. */
export function offerSelectedFilesV1(files: readonly File[]): () => void {
  const offer = [...files];
  offered = offer;
  return () => {
    if (offered === offer) offered = null;
  };
}

/** 🖱️ Whether the browser would open a file chooser now: it does so only shortly after a person's click, and a chooser it blocks
 * never reports back.
 * @see https://developer.mozilla.org/en-US/docs/Web/Security/User_activation */
export function fileChooserAllowedV1(): boolean {
  return offered !== null || typeof navigator === "undefined" || navigator.userActivation?.isActive !== false;
}

/** 📂️ Opens a picker without reading the selected files. Cancel always settles with an empty list and
 * every terminal path detaches handlers and the transient input exactly once. */
export function requestFileSelectionV1(accept: string, multiple = false, signal?: AbortSignal): Promise<readonly File[]> {
  if (signal?.aborted) return Promise.resolve([]);
  const offer = offered;
  if (offer !== null) {
    offered = null;
    return Promise.resolve(multiple ? offer : offer.slice(0, 1));
  }
  if (typeof document === "undefined") return Promise.resolve([]);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.multiple = multiple;
    let settled = false;
    const settle = (files: readonly File[]): void => {
      if (settled) return;
      settled = true;
      input.onchange = null;
      input.oncancel = null;
      signal?.removeEventListener("abort", cancel);
      input.remove();
      resolve(files);
    };
    input.onchange = () => settle(input.files ? Array.from(input.files) : []);
    const cancel = () => settle([]);
    input.oncancel = cancel;
    signal?.addEventListener("abort", cancel, { once: true });
    try {
      input.click();
    } catch {
      settle([]);
    }
  });
}

const readBlobSliceV1 = (blob: Blob, signal: AbortSignal): Promise<ArrayBuffer> => {
  if (typeof FileReader === "undefined") {
    let onAbort: (() => void) | undefined;
    const aborted = new Promise<never>((_, reject) => {
      onAbort = () => reject(signal.reason ?? new DOMException("The operation was aborted", "AbortError"));
      signal.addEventListener("abort", onAbort, { once: true });
    });
    return Promise.race([blob.arrayBuffer(), aborted]).finally(() => {
      if (onAbort !== undefined) signal.removeEventListener("abort", onAbort);
    });
  }
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    let settled = false;
    const finish = (result: { readonly ok: true; readonly value: ArrayBuffer } | { readonly ok: false; readonly error: unknown }): void => {
      if (settled) return;
      settled = true;
      signal.removeEventListener("abort", abort);
      reader.onload = null;
      reader.onerror = null;
      reader.onabort = null;
      if (result.ok) resolve(result.value); else reject(result.error);
    };
    const abort = (): void => {
      reader.abort();
      finish({ ok: false, error: signal.reason ?? new DOMException("The operation was aborted", "AbortError") });
    };
    reader.onload = () => reader.result instanceof ArrayBuffer
      ? finish({ ok: true, value: reader.result })
      : finish({ ok: false, error: new Error("natural-file.read-result-invalid") });
    reader.onerror = () => finish({ ok: false, error: reader.error ?? new Error("natural-file.read-failed") });
    reader.onabort = () => finish({ ok: false, error: signal.reason ?? new DOMException("The operation was aborted", "AbortError") });
    signal.addEventListener("abort", abort, { once: true });
    try {
      if (signal.aborted) abort(); else reader.readAsArrayBuffer(blob);
    } catch (error) {
      finish({ ok: false, error });
    }
  });
};

/** 🌊 Reads one Blob through bounded slices with exact byte progress and cancellation between every
 * slice. The final contiguous owner is admitted before any slice is read. */
export async function readBlobBytesBoundedV1(blob: Blob, control: Readonly<{
  signal: AbortSignal;
  maximumBytes: number;
  chunkBytes: number;
  progress: (completed: number, total: number) => void;
}>, range?: Readonly<{ offset: number; length: number }>): Promise<Uint8Array<ArrayBuffer>> {
  if (!Number.isSafeInteger(control.maximumBytes) || control.maximumBytes < 0 || !Number.isSafeInteger(control.chunkBytes) || control.chunkBytes < 1)
    throw new Error("natural-file.read-control-invalid");
  const { offset: start, length } = range ?? { offset: 0, length: blob.size };
  if (!Number.isSafeInteger(blob.size) || blob.size < 0 || !Number.isSafeInteger(start) || start < 0 ||
      !Number.isSafeInteger(length) || length < 0 || start > blob.size - length || length > control.maximumBytes)
    throw new Error("natural-file.read-limit");
  const cancelled = (): never => { throw control.signal.reason ?? new DOMException("The operation was aborted", "AbortError"); };
  if (control.signal.aborted) cancelled();
  const bytes = new Uint8Array(length);
  control.progress(0, length);
  for (let offset = 0; offset < length; offset += control.chunkBytes) {
    if (control.signal.aborted) cancelled();
    const end = Math.min(length, offset + control.chunkBytes);
    const slice = blob.slice(start + offset, start + end);
    try {
      const chunk = new Uint8Array(await readBlobSliceV1(slice, control.signal));
      if (chunk.byteLength !== end - offset) throw new Error("natural-file.read-truncated");
      bytes.set(chunk, offset);
    } catch (error) {
      if (control.signal.aborted) cancelled();
      throw new Error("natural-file.read-failed", { cause: error });
    }
    control.progress(end, length);
  }
  if (control.signal.aborted) cancelled();
  return bytes;
}

/** 📏️ A byte extent as told to a person: a limit rounds down so it never promises more than is accepted, a refused size
 * rounds up so it never reads as within the limit. */
export function byteExtentTextV1(bytes: number, locale: string | undefined, roundingMode: "floor" | "ceil" = "floor"): string {
  const mebi = bytes >= 1_048_576, digits = mebi ? 1 : 0;
  const figure = new Intl.NumberFormat(locale, { useGrouping: false, roundingMode, minimumFractionDigits: digits, maximumFractionDigits: digits } as Intl.NumberFormatOptions).format(bytes / (mebi ? 1_048_576 : 1024));
  return `${figure} ${mebi ? "MiB" : "KiB"}`;
}

/** 🚧️ Refuses a selected file before its bytes can be allocated. */
export class FileOpenSizeRefusalV1 extends Error {
  readonly fileName: string;readonly size: number;readonly maximumBytes: number;
  constructor(fileName: string, size: number, maximumBytes: number) {
    super(`“${fileName}” is ${size} bytes, above the ${maximumBytes}-byte limit.`);
    this.fileName = fileName;
    this.size = size;
    this.maximumBytes = maximumBytes;
    this.name = "FileOpenSizeRefusalV1";
  }
}

/** ⌛ An exact encoding extent, or opaque preparation before cleaned bytes are available. */
export type FilePreparationProgressV1 =
  | { readonly phase: "preparing" }
  | { readonly phase: "encoding"; readonly completed: number; readonly total: number };

/** 📂️ Admits every selected file's raw byte extent before reading any of them. */
export async function readSelectedFilesBoundedV1(
  files: readonly File[],
  readAs: string | undefined,
  maximumBytes: number,
  control: Readonly<{
    signal: AbortSignal;
    progress: (completed: number, total: number) => void;
    preparation?: (phase: FilePreparationProgressV1) => void;
    accept?: string;
    reference?: Readonly<{ above: number; keep: (file: File, control: Readonly<{ signal: AbortSignal; progress: (written: number) => void }>) => Promise<string> }>;
  }>,
): Promise<readonly { contents: string; name: string }[]> {
  if (!Number.isInteger(maximumBytes) || maximumBytes < 0 || maximumBytes > 0xffffffff) throw new Error("file-open.invalid-limit");
  const limit = Math.min(maximumBytes, NATURAL_FILE_BROWSER_MAXIMUM_BYTES_V1);
  let total = 0;
  for (const file of files) {
    if (!Number.isSafeInteger(file.size) || file.size < 0 || file.size > limit) {
      throw new FileOpenSizeRefusalV1(file.name, file.size, limit);
    }
    total += file.size;
  }

  const accept = control.accept?.split(",").map(entry => entry.trim().toLowerCase()) ?? [];
  const pictureTypes = [...PICTURE_MEDIA_TYPES_V1, "image/bmp", "image/tiff"].filter(type => accept.includes(type) || accept.includes("image/*"));
  const opened: { contents: string; name: string }[] = [];
  let completed = 0;
  for (const file of files) {
    control.signal.throwIfAborted();
    if (control.reference !== undefined && file.size > control.reference.above) {
      const contents = await control.reference.keep(file, { signal: control.signal, progress: (written) => { control.signal.throwIfAborted(); control.progress(completed + written, total); } });
      control.signal.throwIfAborted();
      opened.push({ contents, name: file.name });
      completed += file.size;
      continue;
    }
    const bytes = await readBlobBytesBoundedV1(file, {
      signal: control.signal,
      maximumBytes: limit,
      chunkBytes: NATURAL_FILE_BROWSER_READ_CHUNK_BYTES_V1,
      progress: (read) => control.progress(completed + read, total),
    });
    control.signal.throwIfAborted();
    const contents = readAs === "dataUrl"
      ? await boundedFileDataUrl(bytes, file.type, pictureTypes, control.signal, control.preparation)
      : new TextDecoder().decode(bytes);
    control.signal.throwIfAborted();
    opened.push({ contents, name: file.name });
    completed += bytes.length;
  }
  return opened;
}

/** 🏷️ A `type/subtype` media type without parameters; anything else is labelled as unspecified bytes. */
const MEDIA_TYPE_PATTERN = /^[a-z0-9][a-z0-9!#$&^_.+-]{0,126}\/[a-z0-9][a-z0-9!#$&^_.+-]{0,126}$/i;

/** 🧵️ Encodes bytes directly where available and yields between 1.5 MiB ranges to service cancellation and paint progress. */
async function boundedFileDataUrl(
  bytes: Uint8Array,
  type: string,
  pictureTypes: readonly string[],
  signal: AbortSignal,
  preparation?: (phase: FilePreparationProgressV1) => void,
): Promise<string> {
  preparation?.({ phase: "preparing" });
  signal.throwIfAborted();
  const yieldBytes = 1_536 * 1024;
  const encodeBytes = (Uint8Array.prototype as Uint8Array & { toBase64?: () => string }).toBase64;
  const quantum = encodeBytes === undefined ? 24 * 1024 : yieldBytes;
  const job = new MetadataRemovalJob(bytes);
  while (!job.advance(yieldBytes)) {
    await new Promise<void>((resolve) => setTimeout(resolve, 0));
    signal.throwIfAborted();
  }
  const clean = job.result();
  const reportEncoding = (completed: number) => preparation?.({ phase: "encoding", completed, total: clean.byteLength });
  reportEncoding(0);
  signal.throwIfAborted();
  const chunk = new Uint8Array(Math.min(quantum, clean.byteLength));
  const tiff = bytes.length >= 4 && ((bytes[0] === 0x49 && bytes[1] === 0x49 && bytes[2] === 0x2a && bytes[3] === 0) || (bytes[0] === 0x4d && bytes[1] === 0x4d && bytes[2] === 0 && bytes[3] === 0x2a));
  const bmp = bytes.length >= 2 && bytes[0] === 0x42 && bytes[1] === 0x4d;
  const detected = pictureTypes.length ? (tiff ? "image/tiff" : bmp ? "image/bmp" : mediaContentTypeV1(bytes.subarray(0, MEDIA_SNIFF_BYTES_V1))) : undefined;
  const declared = MEDIA_TYPE_PATTERN.test(type) ? type : "application/octet-stream";
  const mediaType = detected && pictureTypes.includes(detected) ? detected : declared;
  let data = `data:${mediaType};base64,`;
  for (let at = 0; at < clean.byteLength; at += quantum) {
    if (at > 0 && at % yieldBytes === 0) {
      reportEncoding(at);
      await new Promise<void>((resolve) => setTimeout(resolve, 0));
      signal.throwIfAborted();
    }
    const view = chunk.subarray(0, clean.read(at, chunk));
    data += encodeBytes?.call(view) ?? btoa(String.fromCharCode(...view));
  }
  if (clean.byteLength > 0) reportEncoding(clean.byteLength);
  return data;
}
//#endregion ShellHelpers
