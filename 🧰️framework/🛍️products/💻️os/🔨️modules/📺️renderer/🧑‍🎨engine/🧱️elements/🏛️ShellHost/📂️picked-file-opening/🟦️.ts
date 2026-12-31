import vocabulary from "./🔣️.json" with { type: "json" };
import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";
import { inspectPackageV1, type PackageClaimV1, type PackageSourceV1 } from "../../🛠️ShellHelpers/🗜️package-sniff/🟦️.ts";
import { FormatResolutionErrorV1, pickRevisionV1, resolveFormatV1, type FormatClaimsV1, type FormatResolutionV1, type RevisionSniffV1 } from "../../🛠️ShellHelpers/🧭️format-resolution/🟦️.ts";


export type PickedFileRefusalReasonV1 = keyof typeof vocabulary.reasons;

export type PickedFilePreviewRowV1 = Readonly<{ id: string; label: Readonly<Record<string, string>>; value: string }>;
export type PickedFilePreviewProviderV1 = Readonly<{ headBytes: number; inspect(head: Uint8Array): readonly PickedFilePreviewRowV1[] | null }>;
export type PickedFilePreviewStateV1 = Readonly<{ kind: "pending" | "unavailable" }> | Readonly<{ kind: "ready"; rows: readonly PickedFilePreviewRowV1[] }>;
export const PICKED_FILE_PREVIEW_BYTES_V1 = 65536;

/** 🔎️ Read only the bounded file head and pass it to the registered inspector. */
export async function inspectPickedFilePreviewV1(blob: Pick<Blob, "slice">, provider: PickedFilePreviewProviderV1, signal: AbortSignal, retained?: Readonly<{ bytes: Uint8Array; totalBytes: number }>): Promise<readonly PickedFilePreviewRowV1[] | null> {
  signal.throwIfAborted();
  if (!Number.isSafeInteger(provider.headBytes) || provider.headBytes <= 0) return null;
  const limit = Math.min(provider.headBytes, PICKED_FILE_PREVIEW_BYTES_V1);
  if (retained !== undefined) {
    const head = retained.bytes.subarray(0, limit);
    const rows = provider.inspect(head);
    signal.throwIfAborted();
    if (rows !== null || head.length >= limit || head.length >= retained.totalBytes) return rows;
  }
  const head = await readPickedFileHeadV1(blob, limit, signal);
  signal.throwIfAborted();
  return provider.inspect(head);
}

/** 🪝️ What the shell's Open file needs from its composition root: the registered format claims and the dialect coordinate (`kind@standard/subset`) whose owner opens each format. */
export type PickedFileFormatCatalogPortV1 = Readonly<{
  descriptors(): readonly FormatClaimsV1[];
  artifactRefOf(kindId: string): string | undefined;
  revisionsOf?(kindId: string): readonly RevisionSniffV1[];
  packageOf?(kindId: string): PackageClaimV1 | undefined;
  previewOf?(kindId: string): PickedFilePreviewProviderV1 | undefined;
}>;

/** 🔬️ How many leading bytes of a picked file the revision sniff may read. */
export const PICKED_FILE_SNIFF_BYTES_V1 = 4096;

export type PickedFileRouteV1 = Readonly<{ kind: "routed"; artifactRef: string; resolution: FormatResolutionV1; kindId?: string }> | Readonly<{ kind: "refused"; reason: PickedFileRefusalReasonV1 }>;

/** 📂️ Routes one picked file to the dialect whose owner editor opens it, picking among a format\'s revisions by sniffing the file head and, for a format that claims a package check, verifying the package content and routing by the dialect its root namespace declares; every dead end is a named refusal, never a guess or a fallback format. */
export async function routePickedFileV1(catalog: PickedFileFormatCatalogPortV1 | undefined, file: Readonly<{ name: string; type?: string }>, readHead: (bytes: number) => Promise<Uint8Array>, content?: Readonly<{ source: PackageSourceV1; signal: AbortSignal }>): Promise<PickedFileRouteV1> {
  if (catalog === undefined) return { kind: "refused", reason: "format-catalog-unavailable" };
  let resolution: FormatResolutionV1 | null;
  try {
    resolution = resolveFormatV1(catalog.descriptors(), { fileName: file.name, ...(file.type ? { mime: file.type } : {}) });
  } catch (error) {
    return { kind: "refused", reason: error instanceof FormatResolutionErrorV1 && error.code === "ambiguous" ? "format-ambiguous" : "format-unresolved" };
  }
  if (resolution === null) return { kind: "refused", reason: "format-unresolved" };
  const revisions = catalog.revisionsOf?.(resolution.format.kindId) ?? [];
  const kindId = revisions.length === 0 ? resolution.format.kindId : pickRevisionV1(resolution.format.kindId, revisions, await readHead(PICKED_FILE_SNIFF_BYTES_V1));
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

/** 📖️ Reads the leading bytes of a picked blob; a cancel settles the wait at once even though the browser read itself cannot be aborted. */
export function readPickedFileHeadV1(blob: Pick<Blob, "slice">, bytes: number, signal: AbortSignal): Promise<Uint8Array> {
  return readPickedFileRangeV1(blob, 0, bytes, signal);
}

/** 📖️ Reads `[start, end)` of a picked blob under the same cancellation rule as the head read. */
export async function readPickedFileRangeV1(blob: Pick<Blob, "slice">, start: number, end: number, signal: AbortSignal): Promise<Uint8Array> {
  if (signal.aborted) throw signal.reason ?? new DOMException("The operation was aborted", "AbortError");
  let onAbort: (() => void) | undefined;
  const cancelled = new Promise<never>((_resolve, reject) => {
    onAbort = () => reject(signal.reason ?? new DOMException("The operation was aborted", "AbortError"));
    signal.addEventListener("abort", onAbort, { once: true });
  });
  try {
    return await Promise.race([blob.slice(start, end).arrayBuffer().then((buffer) => new Uint8Array(buffer)), cancelled]);
  } finally {
    if (onAbort !== undefined) signal.removeEventListener("abort", onAbort);
  }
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

/** 💾️ Awaits admission before publishing opened; cancellation retires the caller even if storage is still settling. */
async function commitPickedFileV1<TOwner, TPicked extends Readonly<{ name: string }>>(port: PickedFileFlowPortV1<TOwner, TPicked>, owner: TOwner, instanceId: number, task: PickedFileTaskV1, adopt: () => void): Promise<boolean> {
  task.signal.throwIfAborted();
  const controller = new AbortController();
  let adopted = false, abort!: () => void;
  const cancelled = new Promise<never>((_resolve, reject) => {
    abort = () => {
      if (adopted) return;
      controller.abort(task.signal.reason);
      reject(task.signal.reason ?? new DOMException("The operation was aborted", "AbortError"));
    };
    task.signal.addEventListener("abort", abort, { once: true });
  });
  try {
    const commit = Promise.resolve().then(() => {
      controller.signal.throwIfAborted();
      return port.commit(owner, instanceId, { ...task, signal: controller.signal }, () => { adopted = true; adopt(); });
    });
    const committed = await Promise.race([commit, cancelled]);
    if (!adopted) controller.signal.throwIfAborted();
    return committed;
  } finally {
    task.signal.removeEventListener("abort", abort);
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
  const task = port.track(picked.name);
  let created: { owner: TOwner; instanceId: number } | null = null, adopted = false;
  try {
    task.signal.throwIfAborted();
    const route = await port.route(picked, task.signal);
    task.signal.throwIfAborted();
    if (route.kind === "refused") return port.notify({ kind: "refused", reason: route.reason, name: picked.name });
    const owner = await port.resolveOwner(route, picked, task);
    task.signal.throwIfAborted();
    if (owner === null) return port.notify({ kind: "refused", reason: "owner-unavailable", name: picked.name });
    const refusal = port.admit?.(owner, picked) ?? null;
    if (refusal !== null) return port.notify({ kind: "refused", reason: refusal, name: picked.name });
    const instanceId = await port.importInto(owner, picked, task);
    created = { owner, instanceId };
    if (!await commitPickedFileV1(port, owner, instanceId, task, () => { adopted = true; })) throw new Error("open-file.commit-unavailable");
    created = null;
    port.notify({ kind: "opened", name: picked.name });
  } catch (error) {
    if (adopted) { port.report("opened file finalization failed", error); port.notify({ kind: "opened", name: picked.name }); return; }
    port.report("file open failed", error);
    if (created !== null) await port.destroy(created.owner, created.instanceId).catch((destroyError: unknown) => port.report("opened instance could not be closed", destroyError));
    if (error instanceof PickedFileRefusedV1 && !task.signal.aborted) port.notify({ kind: "refused", reason: error.reason, name: picked.name });
    else port.notify({ kind: task.signal.aborted ? "cancelled" : "failed", name: picked.name });
  } finally {
    task.finish();
    port.release();
  }
}
