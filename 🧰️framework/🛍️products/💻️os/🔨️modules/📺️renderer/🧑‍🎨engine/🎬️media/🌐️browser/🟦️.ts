import { SemioFaultError } from "@semio-tech/framework";
import type { MediaExportHandle, MediaExportStatus } from "@semio-tech/framework-os";
import { parseMediaTransportProps, type MediaTransportProps } from "../../../../🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts";
import { assertMediaExportAuthority, MediaExportNotice, MediaExportTerminalFault, type MediaExportChunk, type MediaTransportPort } from "../🚚️lifecycle/🟦️.ts";
import { SEGMENTED_DOWNLOAD_CONTRACT } from "../../🧱️elements/📤️SegmentedDownload/🟦️.ts";

export { mediaAppFaultNotice, MediaExportNotice } from "../🚚️lifecycle/🟦️.ts";

export const BROWSER_MEDIA_CAPACITY = { slots: 32, descriptorBytes: 65_536, commandBytes: 8192, commandTimeoutMs: 30_000 } as const;
export type MediaRect = { readonly x: number; readonly y: number; readonly width: number; readonly height: number };
export type PresentedMediaSlot = {
  readonly token: string;
  readonly windowId: string;
  readonly nodeId: string;
  readonly nodeKey: string;
  readonly rect: MediaRect;
  readonly clip: MediaRect;
  readonly paintOrder: number;
  readonly occluded: boolean;
  readonly pluginId: string;
  readonly controllerId: string;
  readonly appInstanceId: number;
  readonly parentDocumentId: string;
  readonly props: MediaTransportProps;
  readonly canKeepArtifact?: boolean;
};
export type BrowserMediaOperation = { readonly operation: "submit" } | { readonly operation: "poll" | "cancel" | "take"; readonly handle: MediaExportHandle } | { readonly operation: "apply"; readonly action: string; readonly args: Readonly<Record<string, unknown>> };

/** ✂️ Bounds of one slot-scoped action (the trim "Cut selection"): a short action id and a small JSON-object argument. */
export const BROWSER_MEDIA_APPLY_LIMITS = { actionBytes: 128, argumentBytes: 1024 } as const;
export type BrowserMediaCommand = BrowserMediaOperation & { readonly kind: "media-command"; readonly lifecycle: number; readonly requestId: number; readonly slotToken: string };
export type BrowserMediaRelease = { readonly kind: "media-release"; readonly lifecycle: number; readonly slotToken: string };
export type BrowserMediaValue = MediaExportHandle | MediaExportStatus | MediaExportChunk | null;
export type BrowserMediaResult = { readonly kind: "media-result"; readonly lifecycle: number; readonly requestId: number; readonly slotToken: string; readonly result?: BrowserMediaValue; readonly fault?: string; readonly appRefusal?: { readonly notice: string | null; readonly terminal: boolean } };

function exact(value: Record<string, unknown>, keys: readonly string[]): boolean {
  return Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key));
}
function rect(value: unknown): value is MediaRect {
  if (!value || typeof value !== "object") return false;
  const record = value as Record<string, unknown>;
  return exact(record, ["x", "y", "width", "height"]) && [record.x, record.y, record.width, record.height].every((number) => typeof number === "number" && Number.isFinite(number)) && (record.width as number) >= 0 && (record.height as number) >= 0;
}

/** 🧬️ Admits bounded canonical descriptors and exact shell/resource ownership together. */
export function parsePresentedMediaSlots(value: unknown): readonly PresentedMediaSlot[] {
  if (!Array.isArray(value) || value.length > BROWSER_MEDIA_CAPACITY.slots || new TextEncoder().encode(JSON.stringify(value)).byteLength > BROWSER_MEDIA_CAPACITY.descriptorBytes) throw new Error("browser-media.capacity");
  const tokens = new Set<string>();
  return value.map((candidate) => {
    const fields = ["token", "windowId", "nodeId", "nodeKey", "rect", "clip", "paintOrder", "occluded", "pluginId", "controllerId", "appInstanceId", "parentDocumentId", "props"];
    if (!candidate || typeof candidate !== "object" || !exact(candidate, Object.hasOwn(candidate, "canKeepArtifact") ? [...fields, "canKeepArtifact"] : fields)) throw new Error("browser-media.descriptor");
    const slot = candidate as PresentedMediaSlot;
    if (Object.hasOwn(slot, "canKeepArtifact") && typeof slot.canKeepArtifact !== "boolean") throw new Error("browser-media.descriptor");
    for (const [key, maximum] of [["token", 4096], ["windowId", 512], ["nodeId", 32], ["nodeKey", 512], ["pluginId", 256], ["controllerId", 256], ["parentDocumentId", 512]] as const) if (typeof slot[key] !== "string" || slot[key].length === 0 || [...slot[key]].length > maximum) throw new Error("browser-media.identity");
    if (!Number.isSafeInteger(slot.appInstanceId) || slot.appInstanceId < 0 || slot.appInstanceId > 0xffff_ffff || !Number.isSafeInteger(slot.paintOrder) || slot.paintOrder < 0 || slot.paintOrder >= BROWSER_MEDIA_CAPACITY.slots || typeof slot.occluded !== "boolean" || !rect(slot.rect) || !rect(slot.clip) || (!slot.occluded && (slot.rect.width === 0 || slot.rect.height === 0 || slot.clip.width === 0 || slot.clip.height === 0)) || tokens.has(slot.token)) throw new Error("browser-media.geometry");
    if (!/^(0|[1-9][0-9]{0,19})$/.test(slot.nodeId) || BigInt(slot.nodeId) > 0xffff_ffff_ffff_ffffn) throw new Error("browser-media.node");
    const props = parseMediaTransportProps(slot.props);
    const resource = props.resource;
    if (resource && (resource.controllerId !== slot.controllerId || resource.appInstanceId !== slot.appInstanceId || resource.parentDocumentId !== slot.parentDocumentId)) throw new Error("browser-media.owner");
    tokens.add(slot.token);
    return slot;
  });
}

function ownedHandle(slot: PresentedMediaSlot, handle: MediaExportHandle): void {
  const resource = slot.props.resource;
  if (!resource) throw new Error("browser-media.resource");
  assertMediaExportAuthority(handle, { app_instance_id: slot.appInstanceId, parent_document_id: slot.parentDocumentId, base_revision: BigInt(resource.revision), generation: BigInt(resource.generation) });
}

/** 🔑️ Geometry may move while the accepted resource authority remains unchanged. */
export function mediaSlotAuthorityKey(slot: PresentedMediaSlot): string {
  return JSON.stringify([slot.windowId, slot.nodeId, slot.nodeKey, slot.pluginId, slot.controllerId, slot.appInstanceId, slot.parentDocumentId, slot.props.resource, slot.props.kind, slot.props.mediaType]);
}

export type BrowserMediaKeepStageV1 = "activate" | "export" | "import" | "archive" | "catalog";
export type BrowserMediaKeepProgressV1 = (stage: BrowserMediaKeepStageV1, completed?: number, total?: number | null) => void;
export type BrowserMediaProgress = Readonly<{ kind: "media-progress"; lifecycle: number; requestId: number; slotToken: string; stage: BrowserMediaKeepStageV1; completed?: number; total?: number | null }>;

export type BrowserMediaKeepPortV1 = Readonly<{
  available(slot: PresentedMediaSlot): boolean;
  keep(slot: PresentedMediaSlot, signal: AbortSignal, current: () => boolean, progress?: BrowserMediaKeepProgressV1): Promise<void>;
}>;

/** 📥️ Builds selected playback authority from a presented slot. */
export function selectedBrowserPlaybackArtifactV1(slot: PresentedMediaSlot) {
  const resource = slot.props.resource;
  if (!resource) return null;
  return { windowId: slot.windowId, parentDocumentId: resource.parentDocumentId, revision: resource.revision, generation: resource.generation,
    variant: resource.variant, ...(resource.windowConfigGeneration === undefined ? {} : { windowConfigGeneration: resource.windowConfigGeneration }) };
}

type WorkerRun = { slot: PresentedMediaSlot; readonly port: MediaTransportPort; active: boolean; busy: boolean; handle: MediaExportHandle | null; tail: Promise<unknown>; keep?: { controller: AbortController; job: Promise<void> } };

/** 🔐️ The worker owns accepted descriptors and serial export retirement, independently of page claims. */
export class BrowserMediaRegistry {
  private readonly runs = new Map<string, WorkerRun>();
  private readonly retired = new Set<Promise<void>>();
  private closed = false;
  constructor(
    private readonly resolvePort: (pluginId: string) => MediaTransportPort | undefined,
    private readonly dispatchAction?: (slot: PresentedMediaSlot, action: string, args: Readonly<Record<string, unknown>>) => void,
    private readonly keepPort?: BrowserMediaKeepPortV1,
    private readonly faultNotice?: (slot: PresentedMediaSlot, error: SemioFaultError) => string | null,
  ) {}

  private refusal(run: WorkerRun, error: unknown): unknown {
    if (this.closed || !run.active) return new Error("browser-media.retired");
    if (error instanceof SemioFaultError && error.fault.origin === "app" && this.faultNotice) {
      return new MediaExportNotice(this.faultNotice(run.slot, error), error instanceof MediaExportTerminalFault);
    }
    return error;
  }

  accept(value: unknown): readonly PresentedMediaSlot[] {
    if (this.closed) return [];
    const slots = parsePresentedMediaSlots(value).map(({ canKeepArtifact: _untrusted, ...slot }) => slot);
    const next = new Map(slots.map(slot => [slot.token, slot]));
    for (const [token, run] of this.runs) {
      const replacement = next.get(token);
      if (!replacement || replacement.props.capability.status !== "ready" || !replacement.props.resource
        || mediaSlotAuthorityKey(replacement) !== mediaSlotAuthorityKey(run.slot)) this.retire(token);
      else run.slot = replacement;
    }
    for (const slot of slots) {
      if (this.runs.has(slot.token) || slot.props.capability.status !== "ready" || !slot.props.resource) continue;
      const port = this.resolvePort(slot.pluginId);
      if (port && this.runs.size + this.retired.size < BROWSER_MEDIA_CAPACITY.slots) this.runs.set(slot.token, { slot, port, active: true, busy: false, handle: null, tail: Promise.resolve() });
    }
    return slots.map(slot => ({
      ...slot,
      canKeepArtifact: !slot.occluded && this.runs.has(slot.token) && !!slot.props.keepArtifact && this.keepPort?.available(slot) === true,
    }));
  }

  private async applyAction(command: Extract<BrowserMediaCommand, { operation: "apply" }>, progress?: BrowserMediaKeepProgressV1): Promise<null> {
    const run = this.runs.get(command.slotToken);
    if (this.closed || !run?.active) throw new Error("browser-media.retired");
    const args = command.args;
    if (typeof command.action !== "string" || command.action === "" || new TextEncoder().encode(command.action).byteLength > BROWSER_MEDIA_APPLY_LIMITS.actionBytes) throw new Error("browser-media.apply-action");
    if (!args || typeof args !== "object" || Array.isArray(args) || new TextEncoder().encode(JSON.stringify(args)).byteLength > BROWSER_MEDIA_APPLY_LIMITS.argumentBytes) throw new Error("browser-media.apply-arguments");
    if (!exact(command as unknown as Record<string, unknown>, ["kind", "lifecycle", "requestId", "slotToken", "operation", "action", "args"])) throw new Error("browser-media.command");
    if (command.action === "keepPlaybackArtifact" || command.action === "cancelKeepPlaybackArtifact") {
      const port = this.keepPort;
      const slot = run.slot;
      const selection = selectedBrowserPlaybackArtifactV1(slot);
      if (!port || slot.occluded || !slot.props.keepArtifact || !selection || !port.available(slot)) throw new Error("browser-media.keep-unavailable");
      const fields = Object.keys(selection) as (keyof typeof selection)[];
      if (!exact(args, fields) || fields.some(key => args[key] !== selection[key])) throw new Error("browser-media.keep-selection");
      if (command.action === "cancelKeepPlaybackArtifact") {
        run.keep?.controller.abort(new DOMException("browser-media.keep-cancelled", "AbortError"));
        return null;
      }
      if (run.keep) throw new Error("browser-media.keep-in-flight");
      const controller = new AbortController();
      const current = () => !this.closed && run.active && !controller.signal.aborted && port.available(run.slot);
      const job = Promise.resolve().then(() => port.keep(slot, controller.signal, current, (...status) => { if (current()) progress?.(...status); }));
      run.keep = { controller, job };
      try { await job; }
      catch (error) { throw this.refusal(run, error); }
      finally { delete run.keep; }
      return null;
    }
    if (!this.dispatchAction) throw new Error("browser-media.apply-unavailable");
    this.dispatchAction(run.slot, command.action, args);
    return null;
  }

  async execute(command: BrowserMediaCommand, progress?: BrowserMediaKeepProgressV1): Promise<BrowserMediaValue> {
    if (command.kind !== "media-command" || !Number.isSafeInteger(command.requestId) || command.requestId < 1
      || !Number.isSafeInteger(command.lifecycle) || command.lifecycle < 0
      || typeof command.slotToken !== "string" || command.slotToken.length === 0 || command.slotToken.length > 4096) throw new Error("browser-media.command");
    if (command.operation === "apply") return this.applyAction(command, progress);
    if (!["submit", "poll", "cancel", "take"].includes(command.operation)) throw new Error("browser-media.command");
    const fields = command.operation === "submit" ? ["kind", "lifecycle", "requestId", "slotToken", "operation"] : ["kind", "lifecycle", "requestId", "slotToken", "operation", "handle"];
    if (!exact(command as unknown as Record<string, unknown>, fields) || new TextEncoder().encode(JSON.stringify(command, (_, value) => typeof value === "bigint" ? String(value) : value)).byteLength > BROWSER_MEDIA_CAPACITY.commandBytes) throw new Error("browser-media.command-capacity");
    if (command.operation !== "submit") {
      const handle = command.handle;
      if (!handle || !exact(handle as unknown as Record<string, unknown>, ["app_instance_id", "parent_document_id", "operation_id", "base_revision", "generation"]) || typeof handle.parent_document_id !== "string" || [...handle.parent_document_id].length > 512 || ![handle.operation_id, handle.base_revision, handle.generation].every((value) => typeof value === "bigint" && value >= 0n && value <= 0xffff_ffff_ffff_ffffn)) throw new Error("browser-media.handle");
    }
    const run = this.runs.get(command.slotToken);
    if (this.closed || !run?.active) throw new Error("browser-media.retired");
    if (run.busy) throw new Error("browser-media.in-flight");
    if (command.operation !== "submit") {
      if (!run.handle) throw new Error("browser-media.missing-operation");
      ownedHandle(run.slot, command.handle);
      assertMediaExportAuthority(command.handle, run.handle);
    } else if (run.handle) throw new Error("browser-media.duplicate-submit");
    run.busy = true;
    const work = async (): Promise<BrowserMediaValue> => {
      const slot = run.slot;
      if (command.operation === "submit") {
        const resource = slot.props.resource!;
        const handle = resource.windowConfigGeneration === undefined
          ? await run.port.submitMediaExport(slot.appInstanceId, resource.outputPort, slot.parentDocumentId, BigInt(slot.props.revision), resource.variant)
          : await run.port.submitMediaExport(slot.appInstanceId, resource.outputPort, slot.parentDocumentId, BigInt(slot.props.revision), resource.variant, slot.windowId, BigInt(resource.windowConfigGeneration));
        ownedHandle(slot, handle);
        run.handle = handle;
        return handle;
      }
      if (command.operation === "cancel") {
        await run.port.cancelMediaExport(slot.appInstanceId, command.handle);
        run.handle = null;
        return null;
      }
      if (command.operation === "poll") {
        const status = await run.port.pollMediaExport(slot.appInstanceId, command.handle);
        assertMediaExportAuthority(status.handle, command.handle);
        if (status.state === "failed" || status.state === "cancelled") run.handle = null;
        return status;
      }
      const chunk = await run.port.takeMediaExportChunk(slot.appInstanceId, command.handle);
      assertMediaExportAuthority(chunk.handle, command.handle);
      if (chunk.data.byteLength > SEGMENTED_DOWNLOAD_CONTRACT.chunkBytes) throw new Error("browser-media.chunk-capacity");
      if (chunk.terminal) run.handle = null;
      return chunk;
    };
    run.tail = work().finally(() => { run.busy = false; });
    try {
      const result = await run.tail as BrowserMediaValue;
      if (!run.active || this.closed) throw new Error("browser-media.retired");
      return result;
    } catch (error) {
      if (command.operation === "poll" && error instanceof MediaExportTerminalFault) {
        run.handle = null;
        throw this.refusal(run, error);
      }
      if (command.operation === "submit" && error instanceof SemioFaultError && error.fault.origin === "app") throw this.refusal(run, error);
      if (run.active) this.retire(command.slotToken);
      throw error;
    }
  }

  release(token: string): void { this.retire(token); }

  private retire(token: string): void {
    const run = this.runs.get(token);
    if (!run) return;
    this.runs.delete(token);
    run.active = false;
    run.keep?.controller.abort(new DOMException("Media slot retired", "AbortError"));
    const cleanup = Promise.allSettled([run.tail, run.keep?.job]).then(async () => {
      if (!run.handle) return;
      const handle = run.handle;
      let status: MediaExportStatus;
      try {
        status = await run.port.pollMediaExport(run.slot.appInstanceId, handle);
        assertMediaExportAuthority(status.handle, handle);
      } catch (error) {
        if (!(error instanceof MediaExportTerminalFault)) await run.port.cancelMediaExport(run.slot.appInstanceId, handle);
        run.handle = null;
        return;
      }
      if (status.state === "running") await run.port.cancelMediaExport(run.slot.appInstanceId, handle);
      else if (status.state === "complete") for (let page = 0; page < SEGMENTED_DOWNLOAD_CONTRACT.maximumOutstandingChunks; page++) {
        const chunk = await run.port.takeMediaExportChunk(run.slot.appInstanceId, handle);
        assertMediaExportAuthority(chunk.handle, handle);
        if (chunk.terminal) break;
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
      }
      run.handle = null;
    }).catch(() => {}).finally(() => { this.retired.delete(cleanup); });
    this.retired.add(cleanup);
  }

  async close(): Promise<void> {
    this.closed = true;
    for (const token of this.runs.keys()) this.retire(token);
    await Promise.all(this.retired);
  }
}
