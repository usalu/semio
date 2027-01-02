import type { NaturalMediaFileExportTransportV1, NaturalMediaFileFormatV1 } from "../../../🎬️media/📤️file/🟦️.ts";
import vocabulary from "./🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { readBlobSliceV1 } from "../../🛠️ShellHelpers/🔩️plumbing/📥️downloads-and-file-requests/📖️bounded-blob.ts";
import { inspectPackageV1, type PackageClaimV1, type PackageSourceV1 } from "../../🛠️ShellHelpers/🗜️package-sniff/🟦️.ts";
import { FormatResolutionErrorV1, pickRevisionV1, resolveFormatV1, type FormatClaimsV1, type FormatResolutionV1, type RevisionSniffV1 } from "../../🛠️ShellHelpers/🧭️format-resolution/🟦️.ts";


export type PickedFileRefusalReasonV1 = keyof typeof vocabulary.reasons;


export type PickedFileTransportRefusalV1 = Readonly<{
  kind: "refused";
  reason: "file-too-large" | "content-mismatch";
}>;

export type PickedFileContentProbeV1 = Readonly<{ headBytes: number; inspect(head: Uint8Array, signal?: AbortSignal): string | null | Promise<string | null> }>;

export type PickedFilePreviewRowV1 = Readonly<{ id: string; label: Readonly<Record<string, string>>; value: string }>;
export type PickedFilePreviewProviderV1 = Readonly<{ headBytes: number; inspect(head: Uint8Array, signal?: AbortSignal): readonly PickedFilePreviewRowV1[] | null | Promise<readonly PickedFilePreviewRowV1[] | null> }>;
export type PickedFilePreviewStateV1 = Readonly<{ kind: "pending" | "unavailable" }> | Readonly<{ kind: "ready"; rows: readonly PickedFilePreviewRowV1[] }>;
export const PICKED_FILE_PREVIEW_BYTES_V1 = 65536;

/** 🔎️ Read only the bounded file head and pass it to the registered inspector. */
export async function inspectPickedFilePreviewV1(blob: Pick<Blob, "slice">, provider: PickedFilePreviewProviderV1, signal: AbortSignal, retained?: Readonly<{ bytes: Uint8Array; totalBytes: number }>): Promise<readonly PickedFilePreviewRowV1[] | null> {
  signal.throwIfAborted();
  if (!Number.isSafeInteger(provider.headBytes) || provider.headBytes <= 0) return null;
  const limit = Math.min(provider.headBytes, PICKED_FILE_PREVIEW_BYTES_V1);
  if (retained !== undefined) {
    const head = retained.bytes.subarray(0, limit);
    const rows = await provider.inspect(head, signal);
    signal.throwIfAborted();
    if (rows !== null || head.length >= limit || head.length >= retained.totalBytes) return rows;
  }
  const head = await readPickedFileHeadV1(blob, limit, signal);
  signal.throwIfAborted();
  const rows = await provider.inspect(head, signal);
  signal.throwIfAborted();
  return rows;
}

/** 🪝️ What the shell's Open file needs from its composition root: the registered format claims and the dialect coordinate (`kind@standard/subset`) whose owner opens each format. */
export type PickedFileFormatCatalogPortV1 = Readonly<{
  descriptors(): readonly FormatClaimsV1[];
  artifactRefOf(kindId: string): string | undefined;
  revisionsOf?(kindId: string): readonly RevisionSniffV1[];
  probeOf?(kindId: string): PickedFileContentProbeV1 | undefined;
  packageOf?(kindId: string): PackageClaimV1 | undefined;
  previewOf?(kindId: string): PickedFilePreviewProviderV1 | undefined;
  naturalExportTransportsOf?(format: NaturalMediaFileFormatV1): readonly NaturalMediaFileExportTransportV1[];
  transportExtensions?: readonly string[];
  preparePickedFile?(source: File, signal: AbortSignal, progress: (completed: number, total: number) => void): Promise<File | PickedFileTransportRefusalV1 | null>;
}>;

/** 🔬️ How many leading bytes of a picked file the revision sniff may read. */
export const PICKED_FILE_SNIFF_BYTES_V1 = 4096;
export const PICKED_FILE_CONTENT_PROBE_MAXIMUM_BYTES_V1 = 256 * 1024;

export type PickedFileRouteV1 = Readonly<{ kind: "routed"; artifactRef: string; resolution: FormatResolutionV1; kindId?: string }> | Readonly<{ kind: "refused"; reason: PickedFileRefusalReasonV1 }>;

/** 📂️ Routes one picked file to the dialect whose owner editor opens it, picking among a format\'s revisions by sniffing the file head and, for a format that claims a package check, verifying the package content and routing by the dialect its root namespace declares; every dead end is a named refusal, never a guess or a fallback format. */
export async function routePickedFileV1(catalog: PickedFileFormatCatalogPortV1 | undefined, file: Readonly<{ name: string; type?: string }>, readHead: (bytes: number) => Promise<Uint8Array>, content?: Readonly<{ source: PackageSourceV1; signal: AbortSignal }>, signal = content?.signal): Promise<PickedFileRouteV1> {
  signal?.throwIfAborted();
  if (catalog === undefined) return { kind: "refused", reason: "format-catalog-unavailable" };
  let resolution: FormatResolutionV1 | null;
  try {
    resolution = resolveFormatV1(catalog.descriptors(), { fileName: file.name, ...(file.type ? { mime: file.type } : {}) });
  } catch (error) {
    return { kind: "refused", reason: error instanceof FormatResolutionErrorV1 && error.code === "ambiguous" ? "format-ambiguous" : "format-unresolved" };
  }
  if (resolution === null) return { kind: "refused", reason: "format-unresolved" };
  const ownerKind = resolution.format.kindId;
  const probe = catalog.probeOf?.(ownerKind);
  let kindId: string;
  if (probe === undefined) {
    const revisions = catalog.revisionsOf?.(ownerKind) ?? [];
    kindId = revisions.length === 0 ? ownerKind : pickRevisionV1(ownerKind, revisions, await readHead(PICKED_FILE_SNIFF_BYTES_V1));
  } else {
    if (!Number.isSafeInteger(probe.headBytes) || probe.headBytes <= 0 || probe.headBytes > PICKED_FILE_CONTENT_PROBE_MAXIMUM_BYTES_V1) {
      return { kind: "refused", reason: "format-catalog-unavailable" };
    }
    const head = await readHead(probe.headBytes);
    signal?.throwIfAborted();
    if (head.length > probe.headBytes) return { kind: "refused", reason: "content-mismatch" };
    const identified = await probe.inspect(head, signal);
    signal?.throwIfAborted();
    if (identified === null) return { kind: "refused", reason: "content-mismatch" };
    kindId = identified;
  }
  signal?.throwIfAborted();
  const claim = catalog.packageOf?.(kindId);
  const verdict = claim === undefined || content === undefined ? null : await inspectPackageV1(content.source, claim, content.signal);
  if (verdict?.kind === "mismatch") return { kind: "refused", reason: "content-mismatch" };
  const artifactRef = verdict?.kind === "match" && verdict.artifactRef !== null ? verdict.artifactRef : catalog.artifactRefOf(kindId);
  return artifactRef === undefined ? { kind: "refused", reason: "owner-unavailable" } : { kind: "routed", artifactRef, resolution, kindId };
}

/** 🗣️ Refusal notice text with `{file}` filled; an unknown locale renders every language. */
export function pickedFileRefusalTextV1(reason: PickedFileRefusalReasonV1, file: string, locale: string): string {
  return localizedLabelTextV1(vocabulary.reasons[reason], locale).replaceAll("{file}", file);
}

/** 🚪️ The notice of a file Open file cannot open while another entry of the app takes it, `{entry}` being that entry's title. */
export function pickedFileOtherEntryTextV1(entry: string, file: string, locale: string): string {
  return localizedLabelTextV1(vocabulary.otherEntry, locale).replaceAll("{file}", file).replaceAll("{entry}", entry);
}

/** 🩺️ Fault code carried on the refusal notice. */
export function pickedFileRefusalCodeV1(reason: PickedFileRefusalReasonV1): string {
  return `${vocabulary.codePrefix}${reason}`;
}

/** 📖️ Reads the leading bytes of a picked blob under its routing task’s cancellation signal. */
export function readPickedFileHeadV1(blob: Pick<Blob, "slice">, bytes: number, signal: AbortSignal): Promise<Uint8Array> {
  return readPickedFileRangeV1(blob, 0, bytes, signal);
}

/** 📖️ Reads `[start, end)` of a picked blob under the same cancellation rule as the head read. */
export async function readPickedFileRangeV1(blob: Pick<Blob, "slice">, start: number, end: number, signal: AbortSignal): Promise<Uint8Array> {
  signal.throwIfAborted();
  return new Uint8Array(await readBlobSliceV1(blob.slice(start, end), signal));
}

export type PickedFileTaskV1 = Readonly<{ signal: AbortSignal; cancel: () => void; finish: () => void; progress: (completed: number, total: number | null) => void }>;

/** 🔔️ Every outcome the Open file flow tells a person about. */
export type PickedFileOutcomeV1 =
  | Readonly<{ kind: "opened" | "cancelled" | "failed" | "busy"; name: string }>
  | Readonly<{ kind: "refused"; reason: PickedFileRefusalReasonV1; name: string }>;

/** 🪝️ What one Open file gesture needs from its host; the single-flight slot is claimed only after the picker answered, so a picker that never reports back cannot block later opens. */
export interface PickedFileFlowPortV1<TOwner, TPicked extends Readonly<{ name: string }>> {
  readonly select: () => Promise<TPicked | undefined>;
  readonly claim: () => boolean;
  readonly release: () => void;
  readonly track: (name: string) => PickedFileTaskV1;
  readonly prepare?: (original: TPicked, task: PickedFileTaskV1) => Promise<TPicked | PickedFileTransportRefusalV1 | null>;
  readonly route: (picked: TPicked, signal: AbortSignal) => Promise<PickedFileRouteV1>;
  readonly resolveOwner: (route: Extract<PickedFileRouteV1, { kind: "routed" }>, picked: TPicked, task: PickedFileTaskV1) => Promise<TOwner | null>;
  readonly admit?: (owner: TOwner, picked: TPicked) => PickedFileRefusalReasonV1 | null;
  readonly importInto: (owner: TOwner, picked: TPicked, task: PickedFileTaskV1) => Promise<number>;
  readonly commit: (owner: TOwner, instanceId: number, task: PickedFileTaskV1, adopt: () => void) => boolean | Promise<boolean>;
  readonly destroy: (owner: TOwner, instanceId: number) => Promise<void>;
  readonly report: (message: string, error: unknown) => void;
  readonly notify: (outcome: PickedFileOutcomeV1) => void;
}

/** 🚫️ A refusal the import itself discovers, told like one found before it. */
export class PickedFileRefusedV1 extends Error {
  readonly reason: PickedFileRefusalReasonV1;
  constructor(reason: PickedFileRefusalReasonV1) {
    super(`open-file.${reason}`);
    this.reason = reason;
  }
}

/** 💾️ Keeps the opened instance until publication returns, while forwarding cancellation before adoption. */
async function commitPickedFileV1<TOwner, TPicked extends Readonly<{ name: string }>>(port: PickedFileFlowPortV1<TOwner, TPicked>, owner: TOwner, instanceId: number, task: PickedFileTaskV1, adopt: () => void): Promise<boolean> {
  task.signal.throwIfAborted();
  const controller = new AbortController();
  let adopted = false;
  const abort = () => { if (!adopted) controller.abort(task.signal.reason); };
  task.signal.addEventListener("abort", abort, { once: true });
  try {
    const committed = await port.commit(owner, instanceId, { ...task, signal: controller.signal }, () => {
      adopted = true;
      adopt();
    });
    if (!adopted) controller.signal.throwIfAborted();
    return committed;
  } finally {
    task.signal.removeEventListener("abort", abort);
  }
}

/** 🛑 Stops waiting on cancellation and retires a result that arrives after the caller leaves. */
async function waitPickedFileResolutionV1<T>(signal: AbortSignal, start: () => Promise<T>, discard?: (result: T) => Promise<void>): Promise<T> {
  signal.throwIfAborted();
  let abort!: () => void;
  let pending: Promise<T> | undefined;
  const cancelled = new Promise<never>((_, reject) => {
    abort = () => reject(signal.reason ?? new DOMException("The operation was aborted", "AbortError"));
    signal.addEventListener("abort", abort, { once: true });
  });
  try {
    pending = Promise.resolve().then(() => {
      signal.throwIfAborted();
      return start();
    });
    return await Promise.race([cancelled, pending]);
  } catch (error) {
    if (signal.aborted && pending !== undefined && discard !== undefined) {
      void pending.then(discard, () => undefined).catch(() => undefined);
    }
    throw error;
  } finally {
    signal.removeEventListener("abort", abort);
  }
}

/** 📂️ One Open file gesture, every failure visible and every created instance released: selection, routing, head read, owner resolution, import and the panel commit all run inside one guarded, cancellable task. */
export async function openPickedFileV1<TOwner, TPicked extends Readonly<{ name: string }>>(port: PickedFileFlowPortV1<TOwner, TPicked>): Promise<void> {
  let picked: TPicked | undefined;
  try {
    picked = await port.select();
  } catch (error) {
    port.report("file selection failed", error);
    return port.notify({ kind: "failed", name: "" });
  }
  if (picked === undefined) return;
  if (!port.claim()) return port.notify({ kind: "busy", name: picked.name });
  let task: PickedFileTaskV1 | undefined;
  let created: { owner: TOwner; instanceId: number } | null = null, adopted = false;
  try {
    task = port.track(picked.name);
    task.signal.throwIfAborted();
    const original = picked, preparing = task;
    const effective = port.prepare === undefined ? original :
      await waitPickedFileResolutionV1(preparing.signal, () => port.prepare!(original, preparing));
    task.signal.throwIfAborted();
    if (effective === null || !("name" in effective)) {
      return port.notify({ kind: "refused", reason: effective?.reason ?? "content-mismatch", name: original.name });
    }
    const route = await port.route(effective, task.signal);
    task.signal.throwIfAborted();
    if (route.kind === "refused") return port.notify({ kind: "refused", reason: route.reason, name: picked.name });
    const owner = await port.resolveOwner(route, effective, task);
    task.signal.throwIfAborted();
    if (owner === null) return port.notify({ kind: "refused", reason: "owner-unavailable", name: picked.name });
    const refusal = port.admit?.(owner, effective) ?? null;
    if (refusal !== null) return port.notify({ kind: "refused", reason: refusal, name: picked.name });
    const importTask = task, importFile = effective;
    const instanceId = await waitPickedFileResolutionV1(
      importTask.signal,
      () => port.importInto(owner, importFile, {
        ...importTask,
        progress: (completed, total) => {
          if (!importTask.signal.aborted) importTask.progress(completed, total);
        },
      }),
      async (retired) => {
        try { await port.destroy(owner, retired); }
        catch (error) { port.report("opened instance could not be closed", error); }
      },
    );
    created = { owner, instanceId };
    if (!await commitPickedFileV1(port, owner, instanceId, task, () => { adopted = true; })) throw new Error("open-file.commit-unavailable");
    created = null;
    port.notify({ kind: "opened", name: picked.name });
  } catch (error) {
    if (adopted) { port.report("opened file finalization failed", error); port.notify({ kind: "opened", name: picked.name }); return; }
    port.report("file open failed", error);
    if (created !== null) await port.destroy(created.owner, created.instanceId).catch((destroyError: unknown) => port.report("opened instance could not be closed", destroyError));
    const cancelled = task?.signal.aborted === true;
    if (error instanceof PickedFileRefusedV1 && !cancelled) port.notify({ kind: "refused", reason: error.reason, name: picked.name });
    else port.notify({ kind: cancelled ? "cancelled" : "failed", name: picked.name });
  } finally {
    try { task?.finish(); }
    catch (error) { port.report("file open task could not be finished", error); }
    finally { port.release(); }
  }
}
