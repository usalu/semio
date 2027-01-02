// #region 🧲️Header
/** 🚪️ The PAGE half of the wgpu renderer's file door — the one place a `<a download>` and an
 * `<input type="file">` are created for this target.
 *
 * 🐛️ Why it exists at all: the wgpu shell runs inside a dedicated Worker (`🎞️frame-worker/🟦️.ts` owns the
 * `OffscreenCanvas`), and a Worker has no `window` and no `document`. The shell's own browser halves
 * therefore answered `web_sys::window()` with `None` and returned silently — `Export Document…` produced
 * its bytes and handed them to nobody, and `Import Document…` opened nothing at all, on a renderer where
 * every other hop of both journeys was already correct (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
 * `📓️wgpu-end-to-end-verification-2026-09-14.md` §C).
 *
 * ⚖️ ONE binding, two installs: the shell always calls `globalThis.semioWgpuHostIo`. The page installs
 * {@link createWgpuPageHostIo} directly (`🎬️renderer-boot/🟦️.ts`, main-thread mount); the Worker installs
 * a `postMessage` bridge to this same implementation running on the page
 * (`🎞️frame-worker/🟦️.ts` ⇄ `🚚️browser-frame-transport/🟦️.ts`). The shell has no idea which isolate it is
 * in, so neither journey can regress on one variant while passing on the other.
 */
// #endregion 🧲️Header

import { segmentedDownloadSinkFactory } from "../../../🧱️elements/📤️SegmentedDownload/🟦️.ts";
import { createWgpuSegmentedDownloadDoor } from "./📤️segmented-download/🟦️.ts";
import { createWgpuFileSaveDoor } from "./📤️segmented-download/📁️file-save.ts";
import { openExternalLinkV1 } from "../../../../../../../../🔨️modules/🖱️ui/🖥️host/🔗️external-link/🟦️.ts";
import { FileOpenSizeRefusalV1, readSelectedFilesBoundedV1, requestFileSelectionV1 } from "../../../🧱️elements/🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/🟦️.ts";
import { svgPictureFileV1 } from "../../../🧱️elements/🛠️ShellHelpers/🖋️svg-picture/🟦️.ts";
import type { WgpuLocalCatalog } from "../🗂️local-catalog/🟦️.ts";
import { createWgpuPickedFiles, wgpuFormatClaimsJson, WGPU_PICKED_FILE_CAPACITY, type WgpuPickedFiles } from "../🛬️picked-files/🟦️.ts";
import type { PickedFileFormatCatalogPortV1 } from "../../../🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
import { WGPU_HOST_STORAGE_VALUE_MAX_BYTES, wgpuHostStorageCarriesKey, type WgpuHostStorageScope } from "../🧭️boot-descriptor/🟦️.ts";
import type { LocalizedLabel } from "@semio-tech/framework-manifest/generated/ui-axes";
import { parseLocalizedLabelV1 } from "@semio-tech/framework-manifest/localized-labels";
import { DEV_STREAM_ROUTES, STREAM_MUX_PATH } from "@semio-tech/framework/backbone";
import { retryWithJitteredBackoff } from "@semio-tech/framework";
import { pageStreamMuxChannelV1, streamMuxWatchV1 } from "@semio-tech/framework/io/stream-mux";
import groupSchema from "../../../../../🔌️plugin/🏪️store/📥️installation/🧬️schema/🧲️groups/🔣️.json" with { type: "json" };
import moduleRoutes from "@semio-tech/plugin-registry/deployment/routes.json" with { type: "json" };
import { formatHostTemporalValuesV1, type HostTemporalFormatPageStateV1, type HostTemporalFormatRequestV1 } from "@semio-tech/ui-contract/presentation/host-temporal-format";

const WGPU_EXTENSION_INSTALL_PATH = `${moduleRoutes.extension}/install`;

/** 📣️ Watches the Store only when the renderer's origin serves the extension endpoint. */
export async function watchWgpuExtensionStore(notify: () => void, signal: AbortSignal): Promise<() => void> {
  try {
    const response = await retryWithJitteredBackoff(async () => {
      const requestSignal = AbortSignal.any([signal, AbortSignal.timeout(3000)]);
      const response = await fetch(WGPU_EXTENSION_INSTALL_PATH, { method: "HEAD", cache: "no-store", credentials: "same-origin", signal: requestSignal });
      if (response.status === 408 || response.status === 429 || response.status >= 500) throw new Error(`Extension Store unavailable (${response.status})`);
      return response;
    }, { minMs: 75, maxMs: 500, maxAttempts: 4, signal });
    if (response.status !== 204 || signal.aborted) return () => {};
    const watch = streamMuxWatchV1(pageStreamMuxChannelV1(STREAM_MUX_PATH), DEV_STREAM_ROUTES.extensionModules);
    return watch(message => {
      if (!signal.aborted && typeof message === "object" && message !== null && "kind" in message && message.kind === "snapshot") notify();
    });
  } catch {
    return () => {};
  }
}

/** 🚪️ What the shell asks the page to do. `op` is the whole vocabulary — an unknown one is refused
 * loudly rather than answered with an empty pick, which is indistinguishable from a cancelled dialog. */
export type WgpuHostIoRequest =
  | { readonly op: "file-save-begin"; readonly filename: string; readonly mimeType: string; readonly totalBytes: number; readonly mode: "picker" | "download" }
  | { readonly op: "file-save-write" | "file-save-seal" | "file-save-commit" | "file-save-abort"; readonly token: string }
  | { readonly op: "segmented-download-begin"; readonly filename: string; readonly mimeType: string }
  | { readonly op: "segmented-download-write" | "segmented-download-close" | "segmented-download-abort"; readonly token: number }
  | { readonly op: "download-media-export"; readonly filename: string; readonly mimeType: string }
  | { readonly op: "write-clipboard"; readonly text: string }
  | { readonly op: "open-external-url"; readonly url: string }
  | { readonly op: "select-held-files"; readonly accept: string; readonly multiple: boolean }
  | { readonly op: "request-file-open"; readonly accept: string; readonly readAs?: string; readonly multiple?: boolean; readonly maxFileBytes?: number; readonly vectorPictureMaxPixels?: number | null }
  | { readonly op: "import-held-file"; readonly token: number; readonly readAs?: string; readonly maxFileBytes: number; readonly accept?: string; readonly vectorPictureMaxPixels?: number | null }
  | { readonly op: "format-claims" }
  | { readonly op: "local-catalog-admit"; readonly document: import("@semio-tech/framework/config/mutations").LocalDocument }
  | { readonly op: "local-catalog-read" }
  | { readonly op: "local-catalog-generated-folder" }
  | { readonly op: "local-catalog-publish-generated"; readonly documentId: string; readonly generation: string }
  | { readonly op: "local-catalog-retire"; readonly documentId: string }
  | { readonly op: "sha256-hex"; readonly text: string }
  | { readonly op: "request-picked-file" | "request-picked-files"; readonly accept: string }
  | { readonly op: "read-picked-file"; readonly token: number; readonly start: number; readonly end: number }
  | { readonly op: "probe-picked-file"; readonly token: number; readonly kindId: string }
  | { readonly op: "prepare-picked-file"; readonly token: number }
  | { readonly op: "observe-picked-file-preparation"; readonly token: number; readonly after: number }
  | { readonly op: "release-picked-file"; readonly token: number }
  | { readonly op: "request-native-file-path"; readonly accept?: string }
  | { readonly op: "request-native-folder-path" }
  | { readonly op: "extension-store-list" }
  | { readonly op: "extension-store-groups" }
  | { readonly op: "extension-store-install-url"; readonly url?: string; readonly prompt?: string }
  | { readonly op: "extension-store-install-file" }
  | { readonly op: "extension-store-uninstall"; readonly extensionId: string }
  | ({ readonly op: "format-temporal-values" } & HostTemporalFormatRequestV1)
  | { readonly op: "directory-http"; readonly method: string; readonly url: string; readonly timeoutMs: number; readonly bearer?: string; readonly body?: string; readonly accept?: string }
  | { readonly op: "backbone-folder"; readonly verb: "read" | "write"; readonly uri: string; readonly documentId: string; readonly schema?: string }
  | { readonly op: "storage"; readonly verb: "get" | "set" | "remove"; readonly scope?: WgpuHostStorageScope; readonly key: string; readonly value?: string }
  | { readonly op: "socket"; readonly verb: "open"; readonly socketId: number; readonly url: string; readonly protocols?: readonly string[] }
  | { readonly op: "socket"; readonly verb: "send"; readonly socketId: number; readonly text?: string; readonly binary?: string }
  | { readonly op: "socket"; readonly verb: "poll"; readonly socketId: number; readonly maxMessages?: number; readonly maxBytes?: number }
  | { readonly op: "socket"; readonly verb: "close"; readonly socketId: number };

/** 📇️ One hub directory hop the shell asks the page to make. It is the SAME call the React shell's
 * TypeScript `DirectoryClient` makes — cookie session (`credentials: "include"`), JSON bodies, the
 * frozen paths `/auth/sessions/me`, `/directory/spaces[/{id}]`, `/directory/commands`,
 * `/directory/event-page/v1` — so both renderers reach one hub surface through one contract.
 *
 * 🐛️ Why the page and not the Worker: the shell's isolate is the Worker that owns the
 * `OffscreenCanvas`, which has no `document` and therefore no same-site cookie jar to send. Routing
 * the fetch through the page is what makes the session cookie travel at all. */
export type WgpuDirectoryHttpAnswer = { readonly status: number; readonly body: string } | { readonly status: number; readonly bodyBase64: string } | { readonly error: string };

/** 🗄️ One durable preference hop the shell asks the page to make against the SAME keys and value
 * encodings React's `StoragePort` uses (`🖥️platform/🟦️.ts`), so a preference survives a renderer
 * switch in either direction. `value` is `null` for a key the store does not hold and for every
 * `set`/`remove`, which answer only that they landed.
 *
 * 🐛️ Why the page and not the Worker: the shell's isolate is the Worker that owns the
 * `OffscreenCanvas` and has no `window`, so its `localStorage` read resolved to nothing and EVERY
 * `prefs_get`/`prefs_set` on the browser build was a silent no-op — appearance, locale, terminology,
 * themes, keybinding overrides, the compute worker count, the dock skeleton and the introduction
 * seen-flag all read as empty and written to nothing (`📓️w4a-boot-appearance-and-tour.md` §6). */
export type WgpuHostStorageAnswer = { readonly value: string | null } | { readonly error: string };

/** 🔌️ One duplex socket hop. The wgpu shell owns no socket of its own: it asks the page to dial,
 * hands it frames to write, and PAGES whatever the peer sent back, because the trait seams it has to
 * satisfy (`DirectoryWsConnection::try_recv_text`, and the MCP bridge's own byte-oriented consumer)
 * are synchronous and a wasm isolate may not block on a promise.
 *
 * 🐛️ Why the page and not `new WebSocket(...)` inside the Worker: `WebSocket` does exist in a
 * dedicated Worker, so the constructor alone would work — but the same-site session cookie the hub
 * authenticates the directory socket with travels only from the document, the page-mounted variant of
 * this renderer (`🎬️renderer-boot/🟦️.ts`) has no Worker at all, and one door is one place to audit
 * every origin this shell talks to. Both isolates therefore call the SAME `semioWgpuHostIo`.
 *
 * 🌊️ Bounded on BOTH counts ({@link WGPU_SOCKET_QUEUE_MAX_MESSAGES}/{@link WGPU_SOCKET_QUEUE_MAX_BYTES}):
 * a peer that outruns the shell's poll cadence loses the OLDEST frames and the loss is REPORTED as
 * `dropped` on the very next answer. A Worker cannot apply real TCP back-pressure (the browser owns
 * the receive side), so a bounded queue that says what it lost is the honest shape; an unbounded one
 * eventually takes the tab with it. */
export type WgpuSocketFrame = { readonly text: string } | { readonly binary: string };

export type WgpuSocketAnswer = { readonly state: "connecting" | "open" | "closed"; readonly messages?: readonly WgpuSocketFrame[]; readonly more?: boolean; readonly dropped?: number; readonly closeCode?: number } | { readonly error: string };

/** 🌊️ How many messages one socket's page-side queue holds before the oldest are dropped. */
export const WGPU_SOCKET_QUEUE_MAX_MESSAGES = 256;

/** 🌊️ How many payload bytes one socket's page-side queue holds before the oldest are dropped. */
export const WGPU_SOCKET_QUEUE_MAX_BYTES = 1024 * 1024;

/** 📃️ The ceilings ONE `poll` hop may carry back, whatever the request asks for. The Rust half
 * clamps its own request to the identical pair (`🔌️socket-door/🦀️.rs`); clamping here too is what
 * makes the door safe against any caller, not only against the one that exists today. */
export const WGPU_SOCKET_POLL_MAX_MESSAGES = 32;
export const WGPU_SOCKET_POLL_MAX_BYTES = 48 * 1024;

/** 📤️ The largest single frame this door writes — the Rust encoder refuses a larger one before it
 * is ever sealed, and this is the second half of that same law. */
export const WGPU_SOCKET_SEND_MAX_BYTES = 48 * 1024;

/** ⏳️ The longest one page-owned directory fetch may retain the renderer interaction owner. */
export const WGPU_DIRECTORY_HTTP_TIMEOUT_MS = 5_000;

/** 📤️ One file a picker handed back. The NAME is half the payload: every import leaf in the repo
 * resolves the file's format from its extension, so contents alone can only be guessed at. */
export type WgpuOpenedFile = { readonly name: string; readonly contents: string };

export type WgpuInstalledExtensionRecord = {
  readonly extensionId: string;
  readonly directoryName: string;
  readonly version: string;
  readonly label: LocalizedLabel;
  readonly extends: string;
  readonly moduleUrl: string;
  readonly packageHash: string;
  readonly installedAt: number;
};

/** 🚪️ The binding the wgpu shell calls. `bytes` carries a download's already-decoded payload (the
 * `(data, encoding) → bytes` rule is the kernel's, answered in the shell before this is reached), and the
 * resolved string is the request's answer — `[]`-shaped JSON for a pick, `""` for a download. */
export type WgpuHostIo = (requestJson: string, bytes: Uint8Array | null, signal?: AbortSignal) => Promise<string>;

/** 🚪️ The global name the shell looks up. Declared here, beside both installs, so the three sites cannot
 * drift into two spellings. */
export const WGPU_HOST_IO_GLOBAL = "semioWgpuHostIo";

/** ⬇️ Hands the viewer a file. The anchor is mounted before the click: a detached anchor is not
 * guaranteed to start a download in every browser, and an off-screen mounted one is. */
function downloadBytes(filename: string, mimeType: string, bytes: Uint8Array): void {
  const blob = new Blob([bytes.slice().buffer as ArrayBuffer], { type: mimeType || "application/octet-stream" });
  downloadBlob(filename, blob);
}

function downloadBlob(filename: string, blob: Blob): void {
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.setAttribute("type", blob.type);
  anchor.style.position = "fixed";
  anchor.style.left = "-10000px";
  document.body.appendChild(anchor);
  try {
    anchor.click();
  } finally {
    anchor.remove();
    setTimeout(() => URL.revokeObjectURL(url), 0);
  }
}

/** 📤️ Opens the native file picker; one entry per selected file, in selection order, empty on cancel.
 *
 * ⌛️ `cancel` is a real browser event on the input, so a dismissed dialog resolves rather than leaving
 * the shell's action drain awaiting a promise nothing will settle. */
function openFiles(accept: string, readAs: string | undefined, multiple: boolean): Promise<readonly WgpuOpenedFile[]> {
  if (typeof document === "undefined") return Promise.resolve([]);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = accept;
    input.multiple = multiple;
    input.style.position = "fixed";
    input.style.left = "-10000px";
    document.body.appendChild(input);
    let settled = false;
    const settle = async (): Promise<void> => {
      if (settled) return;
      settled = true;
      const files = input.files ? Array.from(input.files) : [];
      input.remove();
      const opened: WgpuOpenedFile[] = [];
      for (const file of files) {
        if (readAs === "dataUrl") {
          const contents = await new Promise<string | null>((resolveFile) => {
            const reader = new FileReader();
            reader.onload = () => resolveFile(typeof reader.result === "string" ? reader.result : null);
            reader.onerror = () => resolveFile(null);
            reader.readAsDataURL(file);
          });
          if (contents !== null) opened.push({ contents, name: file.name });
          continue;
        }
        opened.push({ contents: await file.text(), name: file.name });
      }
      resolve(opened);
    };
    input.onchange = () => void settle();
    input.oncancel = () => void settle();
    input.click();
  });
}

function pickExtensionPackage(): Promise<Uint8Array<ArrayBuffer> | null> {
  if (typeof document === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".sxt,.semio,application/octet-stream";
    input.style.position = "fixed";
    input.style.left = "-10000px";
    document.body.appendChild(input);
    let settled = false;
    const settle = async (): Promise<void> => {
      if (settled) return;
      settled = true;
      const file = input.files?.[0];
      input.remove();
      resolve(file ? new Uint8Array(await file.arrayBuffer()) : null);
    };
    input.onchange = () => void settle();
    input.oncancel = () => void settle();
    input.click();
  });
}

function installedExtensionRecord(input: unknown): WgpuInstalledExtensionRecord {
  if (!input || typeof input !== "object" || Array.isArray(input)) throw new Error("extension store returned no record");
  const row = input as Record<string, unknown>;
  for (const key of ["extensionId", "directoryName", "version", "extends", "moduleUrl", "packageHash"] as const) if (typeof row[key] !== "string" || row[key].length === 0) throw new Error(`extension store returned invalid ${key}`);
  if (!Number.isSafeInteger(row.installedAt) || Number(row.installedAt) < 0) throw new Error("extension store returned invalid installedAt");
  return { ...row, label: parseLocalizedLabelV1(row.label, "extension store label") } as WgpuInstalledExtensionRecord;
}

async function extensionStoreFetch(init?: RequestInit, query = ""): Promise<unknown> {
  const response = await fetch(`${WGPU_EXTENSION_INSTALL_PATH}${query}`, { credentials: "same-origin", cache: "no-store", ...init });
  const body = await response.json() as unknown;
  if (!response.ok) throw new Error(typeof body === "object" && body && "error" in body ? String((body as { readonly error: unknown }).error) : `extension store failed (${response.status})`);
  return body;
}

/** 🧲️ Admits exactly one bounded metadata outcome for each exact roster generation. */
export function parseWgpuExtensionStoreGroups(value: unknown) {
  if (!value || typeof value !== "object" || Array.isArray(value) || Object.keys(value).sort().join(",") !== "failures,groups,roster") throw new Error("extension-store.invalid-groups");
  const row = value as Record<string, unknown>;
  const roster = parseWgpuExtensionStoreRoster(row.roster);
  if (!Array.isArray(row.groups) || !Array.isArray(row.failures) || row.groups.length + row.failures.length !== roster.extensions.length || row.groups.length > groupSchema.properties.groups.maxItems || row.failures.length > groupSchema.properties.failures.maxItems) throw new Error("extension-store.invalid-groups");
  const remaining = new Map(roster.extensions.map(record => [record.extensionId, record.packageHash]));
  const consume = (entry: Record<string, unknown>) => {
    if (typeof entry.extensionId !== "string" || typeof entry.packageHash !== "string" || remaining.get(entry.extensionId) !== entry.packageHash) throw new Error("extension-store.invalid-group-owner");
    remaining.delete(entry.extensionId);
  };
  const policy = groupSchema.properties.groups.items.properties;
  for (const entry of row.groups) {
    if (!entry || typeof entry !== "object" || Array.isArray(entry) || Object.keys(entry).sort().join(",") !== "dependencies,extensionId,packageHash,tags") throw new Error("extension-store.invalid-group");
    consume(entry);
    if (!Array.isArray(entry.tags) || entry.tags.length > policy.tags.maxItems || new Set(entry.tags).size !== entry.tags.length || entry.tags.some((tag: unknown) => typeof tag !== "string" || tag.length > policy.tags.items.maxLength || !new RegExp(policy.tags.items.pattern, "u").test(tag))) throw new Error("extension-store.invalid-group-tags");
    if (!Array.isArray(entry.dependencies) || entry.dependencies.length > policy.dependencies.maxItems || entry.dependencies.some((dependency: unknown) => !dependency || typeof dependency !== "object" || Array.isArray(dependency) || Object.keys(dependency).sort().join(",") !== "pluginId,version" || typeof (dependency as any).pluginId !== "string" || !(dependency as any).pluginId || (dependency as any).pluginId.length > policy.dependencies.items.properties.pluginId.maxLength || typeof (dependency as any).version !== "string" || (dependency as any).version.length > policy.dependencies.items.properties.version.maxLength || !new RegExp(policy.dependencies.items.properties.version.pattern, "u").test((dependency as any).version)) || new Set(entry.dependencies.map((dependency: { pluginId: string }) => dependency.pluginId)).size !== entry.dependencies.length) throw new Error("extension-store.invalid-group-dependencies");
  }
  for (const entry of row.failures) {
    if (!entry || typeof entry !== "object" || Array.isArray(entry) || Object.keys(entry).sort().join(",") !== "error,extensionId,packageHash" || typeof entry.error !== "string" || !entry.error || [...entry.error].length > groupSchema.properties.failures.items.properties.error.maxLength) throw new Error("extension-store.invalid-group-failure");
    consume(entry);
  }
  return { roster, groups: row.groups, failures: row.failures };
}

async function extensionStoreHop(request: Extract<WgpuHostIoRequest, { readonly op: `extension-store-${string}` }>, signal?: AbortSignal): Promise<unknown> {
  try {
    signal?.throwIfAborted();
    if (request.op === "extension-store-groups") {
      const deadline = AbortSignal.timeout(30_000);
      return parseWgpuExtensionStoreGroups(await extensionStoreFetch({ signal: signal === undefined ? deadline : AbortSignal.any([signal, deadline]) }, "?groups=1"));
    }
    if (request.op === "extension-store-list") {
      const deadline = AbortSignal.timeout(30_000);
      return parseWgpuExtensionStoreRoster(await extensionStoreFetch({ signal: signal === undefined ? deadline : AbortSignal.any([signal, deadline]) }, "?roster=1"));
    }
    if (request.op === "extension-store-uninstall") {
      if (!request.extensionId) throw new Error("extensionId is required");
      await extensionStoreFetch({ method: "DELETE", signal: signal ?? null }, `?extensionId=${encodeURIComponent(request.extensionId)}`);
      return { extensionId: request.extensionId };
    }
    let body: unknown;
    if (request.op === "extension-store-install-url") {
      const url = request.url?.trim() || (typeof window === "undefined" ? null : window.prompt(request.prompt ?? "Extension package URL")?.trim());
      if (!url) return { cancelled: true };
      body = await extensionStoreFetch({ method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ url }), signal: signal ?? null });
    } else {
      const bytes = await pickExtensionPackage();
      if (!bytes) return { cancelled: true };
      body = await extensionStoreFetch({ method: "POST", headers: { "content-type": "application/octet-stream" }, body: bytes, signal: signal ?? null });
    }
    return { extension: installedExtensionRecord(body) };
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) };
  }
}

type FileWithNativePath = File & { readonly path?: string };

/** 📂 One absolute file path for backbone attach, or `null` on cancel / when the host hides paths. */
function pickNativeFilePath(accept: string | undefined): Promise<string | null> {
  if (typeof document === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    if (accept) input.accept = accept;
    input.style.position = "fixed";
    input.style.left = "-10000px";
    document.body.appendChild(input);
    let settled = false;
    const settle = (): void => {
      if (settled) return;
      settled = true;
      const file = input.files?.[0] as FileWithNativePath | undefined;
      input.remove();
      resolve(file?.path?.trim() ? file.path : null);
    };
    input.onchange = () => settle();
    input.oncancel = () => settle();
    input.click();
  });
}

/** 📂 One absolute folder path for backbone attach, or `null` on cancel / when the host hides paths. */
function pickNativeFolderPath(): Promise<string | null> {
  if (typeof document === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.webkitdirectory = true;
    input.style.position = "fixed";
    input.style.left = "-10000px";
    document.body.appendChild(input);
    let settled = false;
    const settle = (): void => {
      if (settled) return;
      settled = true;
      const first = input.files?.[0] as FileWithNativePath | undefined;
      input.remove();
      const native = first?.path?.trim();
      if (native) resolve(native.replace(/[/\\][^/\\]+$/, "") || native);
      else resolve(null);
    };
    input.onchange = () => settle();
    input.oncancel = () => settle();
    input.click();
  });
}

/** 📇️ Makes one directory hop. A refusal is answered as `{error}` rather than a fabricated status:
 * a fetch that never reached the hub and a hub that answered 5xx are different outcomes, and the
 * shell's directory client branches its retry policy on exactly that distinction. */
async function directoryHttp(request: Extract<WgpuHostIoRequest, { op: "directory-http" }>): Promise<WgpuDirectoryHttpAnswer> {
  if (!Number.isInteger(request.timeoutMs) || request.timeoutMs < 1 || request.timeoutMs > WGPU_DIRECTORY_HTTP_TIMEOUT_MS) return { error: "directory-http deadline is invalid" };
  const headers: Record<string, string> = {};
  if (request.body !== undefined) headers["content-type"] = "application/json";
  if (request.bearer !== undefined) headers.authorization = `Bearer ${request.bearer}`;
  if (request.accept !== undefined) headers.accept = request.accept;
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(new Error("directory-http deadline exceeded")), request.timeoutMs);
  try {
    const response = await fetch(request.url, { body: request.body, credentials: "include", headers, method: request.method, signal: controller.signal });
    if (request.accept !== undefined) return { bodyBase64: socketBytesToBase64(await response.arrayBuffer()), status: response.status };
    return { body: await response.text(), status: response.status };
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) };
  } finally {
    clearTimeout(timeout);
  }
}

/** 🗃️ The dev host's backbone route — the one React's worker keeps folder and file documents through
 * (`🏪️store/👷️worker/🟦️.ts`, served by the Vite `semioBackboneVitePlugin`). */
export const WGPU_BACKBONE_FOLDER_ENDPOINT = "/semio-backbone";

/** 📬️ One backbone hop's answer: the HTTP status (a read's stored archive as base64), or the transport refusal. */
export type WgpuBackboneFolderAnswer = { readonly status: number; readonly bodyBase64?: string } | { readonly error: string };

/** ⏳️ How long one backbone hop may hang before it is refused — React's `FOLDER_FETCH_TIMEOUT_MS`. */
const WGPU_BACKBONE_FOLDER_TIMEOUT_MS = 15_000;

/** 🗃️ One folder-document hop for the browser shell, which has no filesystem: a read answers the stored archive as
 * base64 (`204` = nothing written yet), a write PUTs the archive bytes it was handed. A status is answered as itself and
 * a fetch that never reached the host as `{error}` — the shell tells the two apart. Pinned for both halves by
 * `🧑‍🎨engine/🧫️fixtures/🧫️wgpu-backbone-folder-door`. */
export async function backboneFolderHop(request: Extract<WgpuHostIoRequest, { op: "backbone-folder" }>, bytes: Uint8Array | null, fetchImpl: typeof fetch = fetch, signal?: AbortSignal): Promise<WgpuBackboneFolderAnswer> {
  const query = new URLSearchParams({ uri: request.uri, documentId: request.documentId, ...(request.schema === undefined ? {} : { schema: request.schema }) });
  const write = request.verb === "write";
  if (write && bytes === null) return { error: "backbone-folder: a write carries no archive" };
  const controller = new AbortController();
  const cancel = () => controller.abort(signal?.reason);
  if (signal?.aborted) cancel();
  else signal?.addEventListener("abort", cancel, { once: true });
  const timeout = setTimeout(() => controller.abort(new Error("backbone-folder deadline exceeded")), WGPU_BACKBONE_FOLDER_TIMEOUT_MS);
  try {
    controller.signal.throwIfAborted();
    const response = await fetchImpl(`${WGPU_BACKBONE_FOLDER_ENDPOINT}?${query.toString()}`, write ? { body: bytes!.slice().buffer as ArrayBuffer, headers: { "content-type": "application/octet-stream" }, method: "PUT", signal: controller.signal } : { method: "GET", signal: controller.signal });
    controller.signal.throwIfAborted();
    if (!write && response.status === 200) {
      const body = await response.arrayBuffer();
      controller.signal.throwIfAborted();
      return { bodyBase64: socketBytesToBase64(body), status: 200 };
    }
    return { status: response.status };
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) };
  } finally {
    clearTimeout(timeout);
    signal?.removeEventListener("abort", cancel);
  }
}

/** 🗄️ Services one preference hop against the page's real stores. Bounded on BOTH sides: the key must
 * be one the census carries and a written value must fit {@link WGPU_HOST_STORAGE_VALUE_MAX_BYTES}, so
 * the door can never become a wider hole into the origin's storage than the shell's own store already
 * is. A refusal is `{error}`, never a fabricated empty read: "this key holds nothing" and "this call
 * was refused" are different answers and the shell branches on the difference. */
function storageHop(request: Extract<WgpuHostIoRequest, { op: "storage" }>): WgpuHostStorageAnswer {
  if (!wgpuHostStorageCarriesKey(request.key)) return { error: `wgpu-host-io.storage: ${JSON.stringify(request.key)} is not a carried key` };
  const store = request.scope === "session" ? globalThis.sessionStorage : globalThis.localStorage;
  if (!store) return { error: `wgpu-host-io.storage: this realm owns no ${request.scope ?? "local"}Storage` };
  try {
    if (request.verb === "get") return { value: store.getItem(request.key) };
    if (request.verb === "remove") {
      store.removeItem(request.key);
      return { value: null };
    }
    const value = request.value ?? "";
    if (value.length > WGPU_HOST_STORAGE_VALUE_MAX_BYTES) return { error: `wgpu-host-io.storage: ${request.key} exceeds ${WGPU_HOST_STORAGE_VALUE_MAX_BYTES} bytes` };
    store.setItem(request.key, value);
    return { value: null };
  } catch (error) {
    return { error: error instanceof Error ? error.message : String(error) };
  }
}

/** 🔌️ One page-owned socket and its bounded receive queue. `state` is the socket's own readiness as
 * the shell sees it: `connecting` until `onopen`, `closed` from `onclose`/`onerror`/an explicit
 * `close`, and never back again — a redial is a NEW socket id, so a late frame from a dead socket can
 * never be mistaken for its successor's. */
type WgpuSocketEntry = {
  socket: WebSocket;
  state: "connecting" | "open" | "closed";
  queue: WgpuSocketFrame[];
  queueBytes: number;
  dropped: number;
  closeCode?: number;
  error?: string;
};

function socketFrameBytes(frame: WgpuSocketFrame): number {
  return "text" in frame ? frame.text.length : frame.binary.length;
}

/** 🌊️ Admits one frame the peer sent, dropping the OLDEST when either ceiling is reached. A live
 * view must show the newest traffic; what is lost is counted, never hidden. */
function admitSocketFrame(entry: WgpuSocketEntry, frame: WgpuSocketFrame): void {
  entry.queue.push(frame);
  entry.queueBytes += socketFrameBytes(frame);
  while (entry.queue.length > WGPU_SOCKET_QUEUE_MAX_MESSAGES || (entry.queueBytes > WGPU_SOCKET_QUEUE_MAX_BYTES && entry.queue.length > 1)) {
    const dropped = entry.queue.shift();
    if (!dropped) break;
    entry.queueBytes -= socketFrameBytes(dropped);
    entry.dropped += 1;
  }
}

/** 🔤️ `ArrayBuffer` → standard base64, the encoding the Rust half decodes. Chunked so a large frame
 * cannot overflow the argument list of `String.fromCharCode`. */
function socketBytesToBase64(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer);
  let binary = "";
  for (let offset = 0; offset < bytes.length; offset += 0x8000) binary += String.fromCharCode(...bytes.subarray(offset, offset + 0x8000));
  return btoa(binary);
}

/** 🔤️ Standard base64 → the bytes a `send` writes to the socket. */
function socketBase64ToBytes(value: string): Uint8Array<ArrayBuffer> {
  const binary = atob(value);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) bytes[index] = binary.charCodeAt(index);
  return bytes;
}

/** 🔌️ Services every socket verb against one table of page-owned sockets. The table belongs to the
 * door INSTANCE, not to the module, so two mounts on one page (and every test) own disjoint
 * sockets. */
function createSocketDoor(): (request: Extract<WgpuHostIoRequest, { op: "socket" }>) => WgpuSocketAnswer {
  const sockets = new Map<number, WgpuSocketEntry>();

  /** 🧾️ Builds one answer and CONSUMES the loss count in the same step, so `dropped` always means
   * "lost since you last looked" — a total re-reported on every hop would be counted again by the
   * shell-side lane on each one. */
  const answerFor = (entry: WgpuSocketEntry, messages: readonly WgpuSocketFrame[], more: boolean): WgpuSocketAnswer => {
    const dropped = entry.dropped;
    entry.dropped = 0;
    return { closeCode: entry.closeCode, dropped, messages, more, state: entry.state };
  };

  return (request) => {
    if (request.verb === "open") {
      if (sockets.has(request.socketId)) return { error: `wgpu-host-io.socket: ${request.socketId} is already open` };
      let socket: WebSocket;
      try {
        socket = new WebSocket(request.url, request.protocols ? [...request.protocols] : undefined);
      } catch (error) {
        return { error: error instanceof Error ? error.message : String(error) };
      }
      socket.binaryType = "arraybuffer";
      const entry: WgpuSocketEntry = { dropped: 0, queue: [], queueBytes: 0, socket, state: "connecting" };
      sockets.set(request.socketId, entry);
      socket.onopen = () => {
        if (entry.state === "connecting") entry.state = "open";
      };
      socket.onmessage = (event: MessageEvent<unknown>) => {
        const data = event.data;
        if (typeof data === "string") admitSocketFrame(entry, { text: data });
        else if (data instanceof ArrayBuffer) admitSocketFrame(entry, { binary: socketBytesToBase64(data) });
        else entry.dropped += 1;
      };
      socket.onerror = () => {
        entry.error = "wgpu-host-io.socket: socket error";
      };
      socket.onclose = (event: CloseEvent) => {
        entry.state = "closed";
        entry.closeCode = event.code;
      };
      return answerFor(entry, [], false);
    }

    const entry = sockets.get(request.socketId);
    if (!entry) return { error: `wgpu-host-io.socket: unknown socket ${request.socketId}` };

    if (request.verb === "close") {
      entry.state = "closed";
      sockets.delete(request.socketId);
      try {
        entry.socket.close();
      } catch {}
      return answerFor(entry, [], false);
    }

    if (request.verb === "send") {
      if (entry.state !== "open") return { error: `wgpu-host-io.socket: ${request.socketId} is ${entry.state}` };
      try {
        if (request.text !== undefined) {
          if (request.text.length > WGPU_SOCKET_SEND_MAX_BYTES) return { error: `wgpu-host-io.socket: frame exceeds ${WGPU_SOCKET_SEND_MAX_BYTES} bytes` };
          entry.socket.send(request.text);
        } else if (request.binary !== undefined) {
          const bytes = socketBase64ToBytes(request.binary);
          if (bytes.byteLength > WGPU_SOCKET_SEND_MAX_BYTES) return { error: `wgpu-host-io.socket: frame exceeds ${WGPU_SOCKET_SEND_MAX_BYTES} bytes` };
          entry.socket.send(bytes);
        } else {
          return { error: "wgpu-host-io.socket: send carries neither text nor binary" };
        }
      } catch (error) {
        return { error: error instanceof Error ? error.message : String(error) };
      }
      return answerFor(entry, [], entry.queue.length > 0);
    }

    const maxMessages = Math.max(1, Math.min(request.maxMessages ?? WGPU_SOCKET_POLL_MAX_MESSAGES, WGPU_SOCKET_POLL_MAX_MESSAGES));
    const maxBytes = Math.max(1, Math.min(request.maxBytes ?? WGPU_SOCKET_POLL_MAX_BYTES, WGPU_SOCKET_POLL_MAX_BYTES));
    const page: WgpuSocketFrame[] = [];
    let pageBytes = 0;
    while (page.length < maxMessages && entry.queue.length > 0) {
      const next = entry.queue[0];
      if (!next) break;
      const nextBytes = pageBytes + socketFrameBytes(next);
      if (page.length > 0 && nextBytes > maxBytes) break;
      pageBytes = nextBytes;
      page.push(next);
      entry.queue.shift();
      entry.queueBytes -= socketFrameBytes(next);
    }
    const answer = answerFor(entry, page, entry.queue.length > 0);
    if (entry.state === "closed" && entry.queue.length === 0) sockets.delete(request.socketId);
    return answer;
  };
}

/** 📏️ A bounded read the page neither tracks nor cancels; the shell lists the import once the bytes arrive. */
const UNTRACKED_READ = { signal: new AbortController().signal, progress: () => {} };

/** 🚧️ The answer for a file above its limit; every other failure is thrown on. */
function sizeRefusalJson(error: unknown): string {
  if (error instanceof FileOpenSizeRefusalV1) return JSON.stringify({ refusal: { notice: "import-size-limit", file: error.fileName, maximumBytes: error.maximumBytes } });
  throw error;
}

function svgPicturePixels(value: unknown): number | undefined {
  if (value === undefined || value === null) return undefined;
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0 || value > 0xffffffff) throw new Error("wgpu-host-io.invalid-vector-picture-capability");
  return value;
}

function fileRefusalJson(error: unknown, file: string, signal?: AbortSignal): string {
  if (signal?.aborted) throw error;
  if (error instanceof Error && error.message.startsWith("svg-picture.")) return JSON.stringify({ refusal: { notice: "import-svg-unsupported", file } });
  return sizeRefusalJson(error);
}

/** 🚪️ The page-owned implementation of {@link WgpuHostIo}. */
export function createWgpuPageHostIo(pickedFiles: WgpuPickedFiles = createWgpuPickedFiles(), formatCatalog?: PickedFileFormatCatalogPortV1, localCatalog?: WgpuLocalCatalog): WgpuHostIo & { dispose(): Promise<void> } {
  const downloads = createWgpuSegmentedDownloadDoor(segmentedDownloadSinkFactory(downloadBlob));
  const fileSave = createWgpuFileSaveDoor(downloadBlob);
  const socketDoor = createSocketDoor();
  const temporalProfile: HostTemporalFormatPageStateV1 = { profileRevision: 0, profileSignature: "" };
  const invoke: WgpuHostIo = async (requestJson, bytes, signal) => {
    const request = JSON.parse(requestJson) as WgpuHostIoRequest;
    if (request.op === "format-temporal-values") return JSON.stringify(formatHostTemporalValuesV1(request, temporalProfile));
    if (request.op === "directory-http") return JSON.stringify(await directoryHttp(request));
    if (request.op === "backbone-folder") return JSON.stringify(await backboneFolderHop(request, bytes, fetch, signal));
    if (request.op === "storage") return JSON.stringify(storageHop(request));
    if (request.op === "socket") return JSON.stringify(socketDoor(request));
    if (request.op.startsWith("extension-store-")) return JSON.stringify(await extensionStoreHop(request as Extract<WgpuHostIoRequest, { readonly op: `extension-store-${string}` }>, signal));
    if (request.op === "file-save-begin") { signal?.throwIfAborted(); return JSON.stringify(await fileSave.begin(request.filename,request.mimeType,request.totalBytes,request.mode,signal)); }
    if (request.op === "file-save-write") {
      signal?.throwIfAborted();
      if (!bytes) throw Error("wgpu-file-save.bytes-required");
      await fileSave.write(request.token,bytes,signal);
      if (signal?.aborted) {
        try { await fileSave.abort(request.token); }
        catch (retirement) { throw new AggregateError([signal.reason,retirement],"wgpu-file-save.retirement-failed"); }
        signal.throwIfAborted();
      }
      return "";
    }
    if (request.op === "file-save-seal") { signal?.throwIfAborted(); return JSON.stringify(fileSave.seal(request.token)); }
    if (request.op === "file-save-commit") { signal?.throwIfAborted(); return JSON.stringify(await fileSave.commit(request.token)); }
    if (request.op === "file-save-abort") { await fileSave.abort(request.token); return ""; }
    if (request.op === "segmented-download-begin") return String(await downloads.begin(request.filename, request.mimeType));
    if (request.op === "segmented-download-write") {
      if (!bytes) throw new Error("wgpu-segmented-download.bytes-required");
      await downloads.write(request.token, bytes);
      return "";
    }
    if (request.op === "segmented-download-close" || request.op === "segmented-download-abort") {
      if (request.op === "segmented-download-close") await downloads.close(request.token);
      else await downloads.abort(request.token);
      return "";
    }
    if (request.op === "download-media-export") {
      if (!bytes) throw new Error("wgpu-host-io.download-media-export: no bytes");
      downloadBytes(request.filename, request.mimeType, bytes);
      return "";
    }
    if (request.op === "write-clipboard") {
      if (typeof navigator === "undefined" || navigator.clipboard === undefined) throw new Error("wgpu-host-io.write-clipboard: no clipboard");
      await navigator.clipboard.writeText(request.text);
      return "";
    }
    if (request.op === "open-external-url") {
      if (!openExternalLinkV1(request.url)) throw new Error("wgpu-host-io.open-external-url: refused address");
      return "";
    }
    if (request.op === "select-held-files") {
      const files = await requestFileSelectionV1(request.accept, request.multiple);
      if (files.length > WGPU_PICKED_FILE_CAPACITY) throw new Error("wgpu-picked-files.capacity");
      return JSON.stringify(files.map((file) => pickedFiles.hold(file)));
    }
    if (request.op === "request-file-open") {
      let subject = "";
      try {
        const pixels = svgPicturePixels(request.vectorPictureMaxPixels);
        if (pixels !== undefined && request.maxFileBytes == null) throw new Error("wgpu-host-io.vector-picture-missing-limit");
        let opened;
        if (request.maxFileBytes == null) opened = await openFiles(request.accept, request.readAs, Boolean(request.multiple));
        else {
          const files = await requestFileSelectionV1(request.accept, request.multiple); const selected: File[] = [];
          for (const file of files) { subject = file.name; selected.push(pixels === undefined ? file : await svgPictureFileV1(file, request.maxFileBytes, pixels, signal ?? UNTRACKED_READ.signal)); }
          opened = await readSelectedFilesBoundedV1(selected, request.readAs, request.maxFileBytes, { ...UNTRACKED_READ, signal: signal ?? UNTRACKED_READ.signal, accept: request.accept });
        }
        return JSON.stringify(opened);
      } catch (error) {
        return fileRefusalJson(error, subject, signal);
      }
    }
    if (request.op === "import-held-file") {
      let subject = "";
      try {
        const pixels = svgPicturePixels(request.vectorPictureMaxPixels); const file = pickedFiles.take(request.token); subject = file.name;
        const selected = pixels === undefined ? file : await svgPictureFileV1(file, request.maxFileBytes, pixels, signal ?? UNTRACKED_READ.signal);
        return JSON.stringify(await readSelectedFilesBoundedV1([selected], request.readAs, request.maxFileBytes, { ...UNTRACKED_READ, signal: signal ?? UNTRACKED_READ.signal, accept: request.accept }));
      } catch (error) {
        return fileRefusalJson(error, subject, signal);
      }
    }
    if (request.op === "local-catalog-generated-folder") return JSON.stringify(localCatalog?.generatedFolder() ?? null);
    if (request.op === "local-catalog-publish-generated") return JSON.stringify(await (localCatalog?.publishGenerated(request.documentId, request.generation) ?? false));
    if (request.op === "local-catalog-read") {
      if (localCatalog === undefined) throw new Error("wgpu-host-io.local-catalog: no catalog facet");
      return JSON.stringify(localCatalog.catalog());
    }
    if (request.op === "local-catalog-admit" || request.op === "local-catalog-retire") {
      if (localCatalog === undefined) throw new Error("wgpu-host-io.local-catalog: no catalog facet");
      return JSON.stringify(await (request.op === "local-catalog-admit" ? localCatalog.admit(request.document) : localCatalog.retire(request.documentId)));
    }
    if (request.op === "format-claims") return wgpuFormatClaimsJson(formatCatalog);
    if (request.op === "sha256-hex") return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(request.text))), (byte) => byte.toString(16).padStart(2, "0")).join("");
    if (request.op === "request-picked-file") return JSON.stringify(await pickedFiles.pick(request.accept, signal));
    if (request.op === "request-picked-files") return JSON.stringify(await pickedFiles.pickMany(request.accept, signal));
    if (request.op === "read-picked-file") {
      const bytes = await pickedFiles.read(request.token, request.start, request.end, signal);
      signal?.throwIfAborted();
      return socketBytesToBase64(bytes.slice().buffer);
    }
    if (request.op === "prepare-picked-file") {
      const prepare = formatCatalog?.preparePickedFile;
      if (prepare === undefined) throw new Error("wgpu-host-io.file-preparation-unavailable");
      return JSON.stringify(await pickedFiles.prepare(request.token, prepare, signal));
    }
    if (request.op === "observe-picked-file-preparation") {
      return JSON.stringify(await pickedFiles.observePreparation(request.token, request.after, signal));
    }
    if (request.op === "probe-picked-file") {
      const probe = formatCatalog?.probeOf?.(request.kindId);
      if (probe === undefined) throw new Error("wgpu-host-io.file-probe-unavailable");
      return JSON.stringify(await pickedFiles.probe(request.token, probe, signal));
    }
    if (request.op === "release-picked-file") {
      pickedFiles.release(request.token);
      return "";
    }
    if (request.op === "request-native-file-path") {
      return JSON.stringify(await pickNativeFilePath(request.accept));
    }
    if (request.op === "request-native-folder-path") {
      return JSON.stringify(await pickNativeFolderPath());
    }
    throw new Error(`wgpu-host-io: unknown op ${JSON.stringify((request as { readonly op?: unknown }).op)}`);
  };
  return Object.assign(invoke, { dispose: async () => { await Promise.all([downloads.dispose(), fileSave.dispose()]); } });
}

/** 🚪️ Installs {@link createWgpuPageHostIo} as the global the shell calls, when this isolate really owns
 * a document. Idempotent: a second mount on the same page keeps the first install. */
export function installWgpuPageHostIo(host: { [WGPU_HOST_IO_GLOBAL]?: WgpuHostIo } = globalThis as never): void {
  if (typeof document === "undefined" || host[WGPU_HOST_IO_GLOBAL]) return;
  host[WGPU_HOST_IO_GLOBAL] = createWgpuPageHostIo();
}
import { parseWgpuExtensionStoreRoster } from "../🧩️dynamic-extension/🟦️.ts";
