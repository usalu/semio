import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it, vi, afterEach, beforeEach } from "vitest";
import { JSDOM } from "jsdom";
import Ajv2020 from "ajv/dist/2020";
import Ajv from "ajv";
import { mediaTransportLabels } from "../../../../🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts";
import { collectMediaTransportBytes, mediaAppFaultNotice, MediaExportNotice, type MediaTransportPort } from "../../🎬️media/🚚️lifecycle/🟦️.ts";
import { mediaTransportPort } from "../../🎬️media/📡️channel/🟦️.ts";
import { BrowserMediaRegistry, parsePresentedMediaSlots, selectedBrowserPlaybackArtifactV1, type BrowserMediaKeepProgressV1, type PresentedMediaSlot, type BrowserMediaCommand } from "../../🎬️media/🌐️browser/🟦️.ts";
import { createBrowserMediaOverlay } from "../../🎬️media/🌐️browser/🎛️host/🟦️.ts";
import { BrowserFrameTransport } from "@semio-tech/framework-renderer-wgpu/browser-frame-transport";
import { type BrowserFrameUiMessage, type BrowserFrameWorkerMessage, type BrowserFrameWorkerPort } from "@semio-tech/framework-renderer-wgpu/browser-frame-transport/contract";
import { resolveWgpuBootDescriptor } from "@semio-tech/framework-renderer-wgpu/boot-descriptor";
import { createAccessibilityMirror } from "@semio-tech/framework-renderer-wgpu/accessibility-mirror";
import { AppChannelClient, AppChannelRequestSequence, decodeAppCommand, decodeAppFrame, encodeAppCommand, encodeAppFrame, type AppFrameValue } from "../../../../../🟦️.ts";
import { createTurnOutcomeBroadcast, SemioFaultError, validateFaultNotices, type Fault, type TurnOutcome } from "@semio-tech/framework";
import { encodePackValue } from "@semio-tech/framework/packs";
import { channelDocumentIdentitySchemaUrl } from "../../../../📡️spr/🧪️tests/🧫️fixtures/🟦️.ts";
import { launchChromium } from "../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";

const testDirectory = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(resolve(testDirectory, "../../🎬️media/🌐️browser/🧪️tests/🧫️fixtures/🔣️.json"), "utf8"));
const identityFixtureDirectory = resolve(testDirectory, "../../../../📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🪪️document-identity-wire");
const handle = { app_instance_id: 17, parent_document_id: "document-7", operation_id: BigInt(fixture.operation), base_revision: BigInt(fixture.revision), generation: BigInt(fixture.generation) };
function slot(token = "accepted:7"): PresentedMediaSlot {
  return { token, windowId: "media:main", nodeId: "7", nodeKey: "transport", rect: { x: 20, y: 30, width: 300, height: 180 }, clip: { x: 25, y: 35, width: 290, height: 170 }, paintOrder: 2, occluded: false, pluginId: "stdio.mp4", controllerId: "stdio.mp4.editor", appInstanceId: 17, parentDocumentId: "document-7", props: { schemaVersion: 1, kind: "audio", mediaType: "audio/wav", revision: fixture.revision, durationMs: 1000, positionMs: 250, selectionStartMs: 100, selectionEndMs: 900, locale: "en", labels: mediaTransportLabels("en"), resource: { kind: "artifact-media-export", controllerId: "stdio.mp4.editor", appInstanceId: 17, parentDocumentId: "document-7", outputPort: "playback:out", revision: fixture.revision, generation: fixture.generation, variant: 17 }, capability: { status: "ready", reason: null }, hostContentHeight: 180, trim: null } };
}
function command(operation: BrowserMediaCommand["operation"], token = "accepted:7"): BrowserMediaCommand {
  return { kind: "media-command", lifecycle: 1, requestId: 1, slotToken: token, operation, ...(operation === "submit" ? {} : { handle }) } as BrowserMediaCommand;
}
function port(state: "complete" | "running" = "complete", calls: string[] = []): MediaTransportPort {
  return {
    submitMediaExport: async () => { calls.push("submit"); return handle; },
    pollMediaExport: async () => { calls.push("poll"); return { handle, state, applied_progress: 1n, checkpoint_available: false, detail: "", descriptor: [1], mime_type: "audio/wav", total_bytes: 4n }; },
    cancelMediaExport: async () => { calls.push("cancel"); },
    takeMediaExportChunk: async () => { calls.push("take"); return { handle, data: Uint8Array.from(fixture.bytes), terminal: true }; },
  };
}
const turn = () => new Promise<void>((resolve) => setTimeout(resolve, 0));
beforeEach(() => {
  const dom = new JSDOM("<body></body>");
  for (const key of ["window", "document", "HTMLElement", "HTMLMediaElement", "HTMLInputElement", "HTMLTextAreaElement", "HTMLButtonElement", "KeyboardEvent", "Event"] as const) vi.stubGlobal(key, dom.window[key]);
});
afterEach(() => { vi.restoreAllMocks(); document.body.replaceChildren(); vi.unstubAllGlobals(); });

describe("accepted browser media authority", () => {
  it("admits the neutral real-app reservation journey with independent schema and production boot decoding", async () => {
    const { runBrowserMediaAppAcceptance } = await import("@semio-tech/framework-renderer-wgpu/testing/media-app");
    await expect(runBrowserMediaAppAcceptance([])).rejects.toThrow("requires serve, explicit locale and output");
    const path = resolve(testDirectory, "../🧫️fixtures/🎬️media-app-acceptance");
    const journey = JSON.parse(readFileSync(resolve(path, "🔣️.json"), "utf8"));
    for (const specimen of journey.cases) {
      const query = new URLSearchParams({ plugin: specimen.plugin, app: specimen.app, example: journey.example, role: journey.role, mode: journey.mode });
      const decoded = resolveWgpuBootDescriptor({ search: `?${query}`, defaultVariant: "puzzle" });
      expect(decoded.pluginVariant).toBe(specimen.plugin); expect(decoded.appId).toBe(specimen.app);
    }
  });
  it("agrees with independent JSON Schema on the bounded descriptor packet", () => {
    const schema = JSON.parse(readFileSync(resolve(testDirectory, "../../🎯️targets/🧊️wgpu/🎬️media-slots/🧬️contract/🔣️.json"), "utf8"));
    const mediaSchema = JSON.parse(readFileSync(resolve(testDirectory, "../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/🔣️.json"), "utf8"));
    const validate = new Ajv2020().addSchema(mediaSchema).compile(schema);
    for (const packet of [[slot()], [], [{ ...slot(), occluded: true, clip: { ...slot().clip, width: 0 } }], [{ ...slot(), windowId: "🎬".repeat(512) }], [{ ...slot(), windowId: "🎬".repeat(513) }], Array.from({ length: 33 }, (_, i) => slot(String(i))), [{ ...slot(), extra: true }], [{ ...slot(), rect: { x: 0, y: 0, width: -1, height: 10 } }]]) {
      expect(validate(packet)).toBe((() => { try { parsePresentedMediaSlots(packet); return true; } catch { return false; } })());
    }
    const scope = JSON.parse(readFileSync(resolve(testDirectory, "../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/window-scope.fixture.json"), "utf8"));
    for (const [accepted, cases] of [[true, scope.valid], [false, scope.invalid]] as const) for (const value of cases) {
      const sample = slot();
      const scoped = { ...sample, props: { ...sample.props, resource: { ...sample.props.resource!, windowConfigGeneration: value } } };
      expect(validate([scoped])).toBe(accepted);
      expect((() => { try { parsePresentedMediaSlots([scoped]); return true; } catch { return false; } })()).toBe(accepted);
    }
    for (const field of ["revision", "generation"] as const) {
      const sample = slot();
      const resource = { ...sample.props.resource!, [field]: "1\n" };
      const props = { ...sample.props, ...(field === "revision" ? { revision: "1\n" } : {}), resource };
      expect(validate([{ ...sample, props }])).toBe(false);
      expect(() => parsePresentedMediaSlots([{ ...sample, props }])).toThrow();
    }
    expect(() => parsePresentedMediaSlots([{ ...slot(), parentDocumentId: "foreign" }])).toThrow("browser-media.owner");
    expect(() => parsePresentedMediaSlots([slot(), slot()])).toThrow("browser-media.geometry");
    expect(() => parsePresentedMediaSlots([{ ...slot(), props: { ...slot().props, labels: Object.fromEntries(Object.keys(slot().props.labels).map((key) => [key, "x".repeat(5000)])) } }])).toThrow("browser-media.capacity");
  });
  for (const vector of fixture.cases) it(vector.name, async () => {
    const calls: string[] = [];
    const registry = new BrowserMediaRegistry(() => port(vector.state, calls));
    registry.accept([slot()]);
    const submitted = await registry.execute(command("submit"));
    expect(submitted).toEqual(handle);
    expect(typeof (submitted as typeof handle).generation).toBe("bigint");
    if (vector.retire) registry.accept([]);
    else {
      await registry.execute(command("poll"));
      const chunk = await registry.execute(command("take"));
      expect((chunk as { data: Uint8Array }).data).toEqual(Uint8Array.from(fixture.bytes));
    }
    await registry.close();
    expect(calls).toEqual(vector.expected);
  });
  it("retires a slot when its committed window configuration changes", async () => {
    const scope = JSON.parse(readFileSync(resolve(testDirectory, "../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/window-scope.fixture.json"), "utf8"));
    const calls: string[] = [];
    const base = slot();
    const scoped = { ...base, windowId: scope.windowId, props: { ...base.props, resource: { ...base.props.resource!, windowConfigGeneration: scope.windowConfigGeneration } } };
    const submitted: unknown[][] = [];
    const registry = new BrowserMediaRegistry(() => ({ ...port("running", calls), submitMediaExport: async (...args: Parameters<MediaTransportPort["submitMediaExport"]>) => { submitted.push(args); calls.push("submit"); return handle; } }));
    registry.accept([scoped]);
    await registry.execute(command("submit"));
    expect(submitted).toEqual([[17, "playback:out", "document-7", handle.base_revision, 17, scope.windowId, BigInt(scope.windowConfigGeneration)]]);
    registry.accept([{ ...scoped, props: { ...scoped.props, resource: { ...scoped.props.resource, windowConfigGeneration: "2" } } }]);
    await registry.close();
    expect(calls).toEqual(["submit", "poll", "cancel"]);
  });
  it("refuses candidate, retired, forged owner and foreign operation handles", async () => {
    const calls: string[] = [];
    const registry = new BrowserMediaRegistry(() => port("complete", calls));
    await expect(registry.execute(command("submit"))).rejects.toThrow("retired");
    registry.accept([slot()]);
    await registry.execute(command("submit"));
    for (const field of ["app_instance_id", "parent_document_id", "operation_id", "base_revision", "generation"] as const) {
      const value = field === "parent_document_id" ? "foreign" : field === "app_instance_id" ? 18 : handle[field] + 1n;
      await expect(registry.execute({ ...command("poll"), handle: { ...handle, [field]: value } } as BrowserMediaCommand)).rejects.toThrow("authority-mismatch");
    }
    registry.accept([]);
    await expect(registry.execute(command("poll"))).rejects.toThrow("retired");
    await registry.close();
    expect(calls).toEqual(["submit", "poll", "take"]);
  });
  it("routes an accepted slot's apply operation to the dispatcher with the slot's own window and controller, and refuses everything else", async () => {
    const dispatched: { windowId: string; controllerId: string; action: string; args: unknown }[] = [];
    const registry = new BrowserMediaRegistry(() => port(), (accepted, action, args) => { dispatched.push({ windowId: accepted.windowId, controllerId: accepted.controllerId, action, args }); });
    const apply = (token: string, extra: Record<string, unknown> = {}) => ({ kind: "media-command", lifecycle: 1, requestId: 2, slotToken: token, operation: "apply", action: "trim-audio", args: { revision: "r1", value: "0-5" }, ...extra }) as unknown as BrowserMediaCommand;
    await expect(registry.execute(apply("accepted:7"))).rejects.toThrow("retired");
    registry.accept([slot()]);
    await expect(registry.execute(apply("accepted:7"))).resolves.toBeNull();
    expect(dispatched).toEqual([{ windowId: "media:main", controllerId: slot().controllerId, action: "trim-audio", args: { revision: "r1", value: "0-5" } }]);
    await expect(registry.execute(apply("accepted:other"))).rejects.toThrow("retired");
    await expect(registry.execute(apply("accepted:7", { requestId: 0 }))).rejects.toThrow("browser-media.command");
    await expect(registry.execute(apply("accepted:7", { lifecycle: -1 }))).rejects.toThrow("browser-media.command");
    await expect(registry.execute(apply("accepted:7", { kind: "media-release" }))).rejects.toThrow("browser-media.command");
    await expect(registry.execute(apply("accepted:7", { action: "" }))).rejects.toThrow("apply-action");
    await expect(registry.execute(apply("accepted:7", { action: "x".repeat(129) }))).rejects.toThrow("apply-action");
    await expect(registry.execute(apply("accepted:7", { args: { value: "x".repeat(2000) } }))).rejects.toThrow("apply-arguments");
    await expect(registry.execute(apply("accepted:7", { args: [1] }))).rejects.toThrow("apply-arguments");
    await expect(registry.execute(apply("accepted:7", { extra: true }))).rejects.toThrow("browser-media.command");
    expect(dispatched).toHaveLength(1);
    await registry.close();
  });
  it("authorizes generated playback only for the current accepted slot and cancels it on request", async () => {
    const source = slot();
    const offered = { ...source, canKeepArtifact: true, props: { ...source.props, keepArtifact: "Keep WAV artifact" } };
    const refusal = new BrowserMediaRegistry(() => port());
    expect(refusal.accept([offered])[0]?.canKeepArtifact).toBe(false);
    await refusal.close();

    let entered!: () => void;
    const started = new Promise<void>(resolve => { entered = resolve; });
    const keep = vi.fn(async (_accepted: PresentedMediaSlot, signal: AbortSignal, current: () => boolean, progress?: BrowserMediaKeepProgressV1) => {
      expect(current()).toBe(true);
      progress?.("export", 3, 10);
      entered();
      await new Promise<void>((_, reject) => signal.addEventListener("abort", () => reject(signal.reason), { once: true }));
    });
    const registry = new BrowserMediaRegistry(() => port(), undefined, { available: () => true, keep });
    expect(registry.accept([offered])[0]?.canKeepArtifact).toBe(true);
    const selection = selectedBrowserPlaybackArtifactV1(offered)!;
    const request: BrowserMediaCommand = { kind: "media-command", lifecycle: 1, requestId: 2, slotToken: offered.token, operation: "apply", action: "keepPlaybackArtifact", args: selection };
    await expect(registry.execute({ ...request, args: { ...selection, variant: selection.variant + 1 } })).rejects.toThrow("keep-selection");
    const progress = vi.fn();
    const running = registry.execute(request, progress);
    const rejected = expect(running).rejects.toThrow("keep-cancelled");
    await started;
    await expect(registry.execute(request)).rejects.toThrow("keep-in-flight");
    await expect(registry.execute({ ...request, action: "cancelKeepPlaybackArtifact" })).resolves.toBeNull();
    await rejected;
    await registry.close();
    expect(keep).toHaveBeenCalledOnce();
    expect(progress).toHaveBeenCalledExactlyOnceWith("export", 3, 10);
  });
  it("refuses an apply operation when the worker offers no dispatcher", async () => {
    const registry = new BrowserMediaRegistry(() => port());
    registry.accept([slot()]);
    await expect(registry.execute({ kind: "media-command", lifecycle: 1, requestId: 2, slotToken: "accepted:7", operation: "apply", action: "trim-audio", args: {} } as unknown as BrowserMediaCommand)).rejects.toThrow("apply-unavailable");
    await registry.close();
  });
  it("never polls or cancels an export handle whose resource owner was refused", async () => {
    for (const field of ["app_instance_id", "parent_document_id", "base_revision", "generation"] as const) {
      const calls: string[] = [];
      const foreign = { ...handle, [field]: field === "parent_document_id" ? "foreign" : field === "app_instance_id" ? 18 : handle[field] + 1n };
      const source = { ...port("running", calls), submitMediaExport: async () => { calls.push("submit"); return foreign; } };
      const registry = new BrowserMediaRegistry(() => source);
      registry.accept([slot()]); await expect(registry.execute(command("submit"))).rejects.toThrow("authority-mismatch"); await registry.close();
      expect(calls).toEqual(["submit"]); calls.length = 0;
      await expect(collectMediaTransportBytes({ instanceId: 17, parentDocumentId: "document-7", revision: handle.base_revision, generation: handle.generation, mediaType: "audio/wav", port: source, cancelled: () => false, progress: () => {} })).rejects.toThrow("media-export.owner");
      expect(calls).toEqual(["submit"]);
    }
  });
  it("preserves the operation across geometry changes and retires an in-flight submit serially", async () => {
    const calls: string[] = [];
    let release!: (value: typeof handle) => void;
    const source = { ...port("running", calls), submitMediaExport: async () => { calls.push("submit"); return await new Promise<typeof handle>((resolve) => { release = resolve; }); } };
    const registry = new BrowserMediaRegistry(() => source);
    registry.accept([slot()]);
    const pending = registry.execute(command("submit"));
    registry.accept([{ ...slot(), rect: { ...slot().rect, x: 100 } }]);
    await expect(registry.execute(command("submit"))).rejects.toThrow("in-flight");
    registry.accept([]);
    release(handle);
    await expect(pending).rejects.toThrow("retired");
    await registry.close();
    expect(calls).toEqual(["submit", "poll", "cancel"]);
  });
  it("encodes scoped playback in the existing v29 media port", async () => {
    const scope = JSON.parse(readFileSync(resolve(testDirectory, "../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/window-scope.fixture.json"), "utf8"));
    const submitted: unknown[][] = [];
    const frames = { submitMediaExport: async (...args: unknown[]) => { submitted.push(args); return [{ MediaExportSubmitted: { handle, in_reply_to: 1n } }]; } };
    const adapter = mediaTransportPort(() => frames as never);
    await adapter.submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 17, scope.windowId, BigInt(scope.windowConfigGeneration));
    expect(submitted).toEqual([[`playback:out#window-config=${scope.windowConfigGeneration}:${scope.windowId}`, "document-7", handle.base_revision, null, 17]]);
    await expect(adapter.submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 17, scope.windowId)).rejects.toThrow("window-scope");
  });
  it("forwards a snapshot checkpoint with the live revision fence", async () => {
    const submitted: unknown[][] = [];
    const frames = { submitMediaExport: async (...args: unknown[]) => { submitted.push(args); return [{ MediaExportSubmitted: { handle, in_reply_to: 1n } }]; } };
    const adapter = mediaTransportPort(() => frames as never);
    await adapter.submitMediaExport(17, "semio.snapshot.pack", "document-7", handle.base_revision, undefined, undefined, undefined, "known");
    expect(submitted).toEqual([["semio.snapshot.pack", "document-7", handle.base_revision, "known", 0]]);
  });
  it("uses the same channel adapter and strict Done reply as React", async () => {
    const frames = { submitMediaExport: async () => [{ MediaExportSubmitted: { handle, in_reply_to: 1n } }], pollMediaExport: async () => [{ MediaExportStatus: { handle, in_reply_to: 1n, state: "complete", applied_progress: 0n, checkpoint_available: false, detail: "", descriptor: [1], mime_type: "audio/wav", total_bytes: 4n } }], cancelMediaExport: async () => [], takeMediaExportChunk: async () => [{ MediaExportChunk: { handle, in_reply_to: 1n, data: fixture.bytes, terminal: true } }] };
    const adapter = mediaTransportPort(() => frames as never);
    const bytes = await collectMediaTransportBytes({ instanceId: 17, parentDocumentId: "document-7", revision: handle.base_revision, generation: handle.generation, mediaType: "audio/wav", port: adapter, cancelled: () => false, progress: () => {} });
    expect(bytes?.chunks[0]).toEqual(Uint8Array.from(fixture.bytes));
    await expect(adapter.cancelMediaExport(17, handle)).rejects.toThrow("missing-reply");
    frames.cancelMediaExport = async () => [{ Done: { in_reply_to: 1n } }] as never;
    await expect(adapter.cancelMediaExport(17, handle)).resolves.toBeUndefined();
  });
  it("retains a correlated terminal app fault and leaves no running export to cancel", async () => {
    const fault: Fault = { origin: "app", code: "acoustic.playback.spatial-source-duration-limit", severity: "error", message: "private media diagnostic", scope: {}, retryable: false };
    const refusal = { Error: { in_reply_to: 2n, fault: Array.from(encodePackValue(fault)), report: [] } };
    const texts = { en: "Choose Dry or trim the WAV.", de: "Trocken wählen oder WAV kürzen." };
    const app = { id: "acoustic", faultNotices: [{ code: fault.code, label: { native: texts, reuse: texts } }] };
    expect(validateFaultNotices(app.faultNotices)).toEqual([]);
    for (const locale of ["en", "de"] as const) {
      expect(mediaAppFaultNotice(new SemioFaultError(fault), app, "plugin", 17, locale, "native")).toBe(texts[locale]);
      expect(mediaAppFaultNotice(new SemioFaultError({ ...fault, scope: { instanceId: "18" } }), app, "plugin", 17, locale, "native")).toBeNull();
      expect(mediaAppFaultNotice(new SemioFaultError({ ...fault, code: "other.error.bounded" }), app, "plugin", 17, locale, "native")).toBeNull();
      expect(mediaAppFaultNotice(new SemioFaultError({ ...fault, origin: "os" }), app, "plugin", 17, locale, "native")).toBeNull();
    }
    const cancelMediaExport = vi.fn(async () => []);
    const frames = {
      submitMediaExport: async () => [{ MediaExportSubmitted: { handle, in_reply_to: 1n } }],
      pollMediaExport: async () => [refusal],
      cancelMediaExport,
    };
    const adapter = mediaTransportPort(() => frames as never);
    const collect = () => collectMediaTransportBytes({ instanceId: 17, parentDocumentId: "document-7", revision: handle.base_revision, generation: handle.generation, mediaType: "audio/wav", port: adapter, cancelled: () => false, progress: () => {} });
    await expect(collect()).rejects.toMatchObject({ fault });
    expect(cancelMediaExport).not.toHaveBeenCalled();
    const registry = new BrowserMediaRegistry(() => adapter);
    registry.accept([slot()]);
    await registry.execute(command("submit"));
    await expect(registry.execute(command("poll"))).rejects.toBeInstanceOf(SemioFaultError);
    await expect(registry.execute(command("submit"))).resolves.toEqual(handle);
    await registry.close();
    const browser = new BrowserMediaRegistry(() => adapter, undefined, undefined, (_slot, error) => mediaAppFaultNotice(error, app, "plugin", 17, "de", "native"));
    browser.accept([slot()]);
    await browser.execute(command("submit"));
    await expect(browser.execute(command("poll"))).rejects.toMatchObject({ notice: texts.de, terminal: true });
    await browser.close();
    expect(cancelMediaExport).not.toHaveBeenCalled();
  });
  it("transfers owned chunk storage and retires a faulting running operation", async () => {
    const registry = new BrowserMediaRegistry(() => port());
    registry.accept([slot()]); await registry.execute(command("submit"));
    const chunk = await registry.execute(command("take")) as { handle: typeof handle; data: Uint8Array; terminal: boolean };
    const clone = structuredClone(chunk, { transfer: [chunk.data.buffer as ArrayBuffer] });
    expect(chunk.data.byteLength).toBe(0); expect(clone.data).toEqual(Uint8Array.from(fixture.bytes));
    await registry.close();
    const calls: string[] = [];
    const failed = new BrowserMediaRegistry(() => ({ ...port("running", calls), pollMediaExport: async () => { calls.push("fault"); throw new Error("guest-fault"); } }));
    failed.accept([slot()]); await failed.execute(command("submit"));
    await expect(failed.execute(command("poll"))).rejects.toThrow("guest-fault");
    await failed.close(); expect(calls).toEqual(["submit", "fault", "fault", "cancel"]);
  });
});

class Worker implements BrowserFrameWorkerPort {
  onmessage: BrowserFrameWorkerPort["onmessage"] = null;
  onmessageerror: BrowserFrameWorkerPort["onmessageerror"] = null;
  onerror: BrowserFrameWorkerPort["onerror"] = null;
  messages: BrowserFrameUiMessage[] = [];
  postMessage(message: BrowserFrameUiMessage): void { this.messages.push(structuredClone(message)); }
  terminate(): void {}
  reply(message: BrowserFrameWorkerMessage): void { this.onmessage?.({ data: message } as MessageEvent<BrowserFrameWorkerMessage>); }
}
function transport(worker: Worker, setTimer: NonNullable<ConstructorParameters<typeof BrowserFrameTransport>[0]["setTimer"]> = () => 1): BrowserFrameTransport {
  return new BrowserFrameTransport({ originalWorkStock: fixtureOriginalWorkStock(), worker, boot: { extensionStoreConfigured: false, bindingsModuleUrl: "test.js", bindingsWasmUrl: "test.wasm", canvas: {} as OffscreenCanvas, width: 800, height: 600, dpr: 1, locale: "en", descriptor: resolveWgpuBootDescriptor({ defaultVariant: "s" }), appearance: { preference: "", systemDark: false }, platform: "MacIntel", storage: {}, catalog: { version: 1 as const, targets: [], hosts: [], playgrounds: [] } }, setTimer, clearTimer: () => {} });
}
function frame(worker: Worker, slots: readonly PresentedMediaSlot[], frameSequence = 1, generation = 0): void {
  worker.reply({ kind: "frame", unsaved: false, mediaSlots: slots, lifecycle: 1, frameSequence, generation, cursor: "default", fullscreen: null, requestFrame: false, nextDeadlineDelayMs: null, progress: 1, workerDurationMs: 1, workerExecutingMs: 1, workerStepVerdict: "admitted" });
}

describe("correlated media frame lane", () => {
  it("preserves bigint and refuses stale slots, foreign correlation and parallel commands", async () => {
    const worker = new Worker(); const lane = transport(worker);
    worker.reply({ kind: "booted", lifecycle: 1 }); frame(worker, [slot()]);
    const media = lane.mediaPort(slot().token);
    await expect(media.submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 18)).rejects.toThrow("owner");
    const pending = media.submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 17);
    const request = worker.messages.at(-1)! as BrowserMediaCommand;
    await expect(media.submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 17)).rejects.toThrow("in-flight");
    worker.reply({ kind: "media-result", lifecycle: 1, requestId: request.requestId, slotToken: "foreign", result: handle });
    worker.reply({ kind: "media-result", lifecycle: 1, requestId: request.requestId, slotToken: request.slotToken, result: structuredClone(handle) });
    expect(await pending).toEqual(handle);
    const poll = media.pollMediaExport(17, handle);
    expect((worker.messages.at(-1)! as Extract<BrowserMediaCommand, { handle: unknown }>).handle.generation).toBe(handle.generation);
    frame(worker, [], 2);
    await expect(poll).rejects.toThrow("retired");
    await expect(media.pollMediaExport(17, handle)).rejects.toThrow("retired");
    lane.close();
  });
  it("rejects foreign slot notices and preserves the accepted terminal notice", async () => {
    const worker = new Worker(), lane = transport(worker);
    worker.reply({ kind: "booted", lifecycle: 1 });
    const presented = slot();
    frame(worker, [presented]);
    const pending = lane.mediaPort(presented.token).submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 17);
    const request = worker.messages.at(-1)! as BrowserMediaCommand;
    worker.reply({ kind: "media-result", lifecycle: 1, requestId: request.requestId, slotToken: "foreign", appRefusal: { notice: "Foreign notice", terminal: true } });
    worker.reply({ kind: "media-result", lifecycle: 1, requestId: request.requestId, slotToken: request.slotToken, appRefusal: { notice: "Accepted notice", terminal: true } });
    await expect(pending).rejects.toMatchObject({ notice: "Accepted notice", terminal: true });
    lane.close();
  });
  it("keeps ownership until the correlated Keep result and bounds its separate cancel command", async () => {
    const worker = new Worker();
    const setTimer = vi.fn(() => 1);
    const lane = transport(worker, setTimer);
    worker.reply({ kind: "booted", lifecycle: 1 });
    const presented = slot();
    frame(worker, [presented]);
    const progress = vi.fn(), selected = selectedBrowserPlaybackArtifactV1(presented)!;
    setTimer.mockClear();
    const saved = lane.applyMediaAction(presented.token, "keepPlaybackArtifact", selected, progress);
    const timersWhileSaving = setTimer.mock.calls.length;
    const keep = worker.messages.at(-1)! as BrowserMediaCommand;
    worker.reply({ kind: "media-progress", lifecycle: 1, requestId: keep.requestId, slotToken: "wrong", stage: "archive", completed: 1, total: 2 });
    expect(progress).not.toHaveBeenCalled();
    worker.reply({ kind: "media-progress", lifecycle: 1, requestId: keep.requestId, slotToken: keep.slotToken, stage: "archive", completed: 1, total: 2 });
    expect(progress).toHaveBeenCalledExactlyOnceWith("archive", 1, 2);
    const cancelled = lane.applyMediaAction(presented.token, "cancelKeepPlaybackArtifact", selected);
    const cancel = worker.messages.at(-1)! as BrowserMediaCommand;
    const timersAfterCancelling = setTimer.mock.calls.length;
    expect(cancel.requestId).not.toBe(keep.requestId);
    worker.reply({ kind: "media-result", lifecycle: 1, requestId: cancel.requestId, slotToken: keep.slotToken, result: null });
    worker.reply({ kind: "media-result", lifecycle: 1, requestId: keep.requestId, slotToken: keep.slotToken, fault: "browser-media.keep-cancelled" });
    await expect(cancelled).resolves.toBeUndefined();
    await expect(saved).rejects.toThrow("keep-cancelled");
    expect(timersWhileSaving).toBe(0);
    expect(timersAfterCancelling).toBe(1);
    lane.close();
  });
  it("retires an outstanding Keep when its playback slot disappears", async () => {
    const worker = new Worker(), lane = transport(worker);
    worker.reply({ kind: "booted", lifecycle: 1 });
    const presented = slot();
    frame(worker, [presented]);
    const saved = lane.applyMediaAction(presented.token, "keepPlaybackArtifact", selectedBrowserPlaybackArtifactV1(presented)!);
    frame(worker, [], 2);
    await expect(saved).rejects.toThrow("browser-media.retired");
    lane.close();
  });
  for (const terminal of ["close", "fault", "quarantine"] as const) it(`rejects pending commands on ${terminal}`, async () => {
    const worker = new Worker(); const lane = transport(worker);
    worker.reply({ kind: "booted", lifecycle: 1 }); frame(worker, [slot()]);
    const pending = lane.mediaPort(slot().token).submitMediaExport(17, "playback:out", "document-7", handle.base_revision, 17);
    if (terminal === "close") lane.close();
    else if (terminal === "fault") worker.reply({ kind: "fault", lifecycle: 1, code: "test", detail: "test" });
    else worker.reply({ kind: "frame", unsaved: false, mediaSlots: [], lifecycle: 1, frameSequence: 2, generation: 0, cursor: "default", fullscreen: null, requestFrame: false, nextDeadlineDelayMs: null, progress: 1, workerDurationMs: 1, workerExecutingMs: 1, workerStepVerdict: "admitted", quarantined: true });
    await expect(pending).rejects.toThrow("closed");
    lane.close();
  });
});

describe("imperative media DOM host", () => {
  it("synchronously retires duplicate canvas AX ownership and restores the native fallback", async () => {
    const root = document.createElement("div"); document.body.append(root);
    const overlay = createBrowserMediaOverlay(root, () => port());
    const surfaces = { windows: [{ windowId: "media:main", windowGeneration: 1, nodes: [{ nodeId: 7, key: "transport", role: "status", depth: 0, live: "off", label: "Native fallback" }] }] };
    const mirror = createAccessibilityMirror(root, { introspect: async () => JSON.stringify(surfaces), enqueueLossless: () => true }, "en", undefined, (surface, node) => overlay.owns(surface.windowId, node.nodeId, node.key));
    mirror.refresh(); await new Promise<void>((resolve) => setTimeout(resolve, 450));
    expect(root.querySelector('#semio-wgpu-accessibility [data-node-id="7"]')).not.toBeNull();
    const unsupported = { ...slot(), props: { ...slot().props, resource: null, capability: { status: "unsupported" as const, reason: null } } };
    overlay.accept([unsupported]); mirror.refresh();
    expect(root.querySelector('#semio-wgpu-accessibility [data-node-id="7"]')).toBeNull();
    overlay.accept([]); mirror.refresh(); await new Promise<void>((resolve) => setTimeout(resolve, 450));
    expect(root.querySelector('#semio-wgpu-accessibility [data-node-id="7"]')).not.toBeNull();
    overlay.dispose(); mirror.dispose();
  });
  it("mounts audio controls with accepted bounds, isolated input, stable token and exactly one URL revoke", async () => {
    const play = vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue(undefined);
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    const create = vi.fn(() => "blob:media"); const revoke = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = create; static revokeObjectURL = revoke; });
    const root = document.createElement("div"); document.body.append(root);
    const overlay = createBrowserMediaOverlay(root, () => port());
    overlay.accept([slot()]); await turn();
    const host = root.querySelector<HTMLElement>("[data-media-slot]")!;
    const audio = host.querySelector("audio")!;
    expect(audio.autoplay).toBe(false);
    expect(audio.getAttribute("aria-label")).toBe("Audio");
    expect(host.style.left).toBe("20px"); expect(host.style.top).toBe("30px");
    expect(host.style.clipPath).toBe("inset(5px 5px 5px 5px)");
    expect(host.querySelectorAll('input[type="range"]')).toHaveLength(3);
    const canvasLane = vi.fn(); root.addEventListener("keydown", canvasLane);
    host.dispatchEvent(new KeyboardEvent("keydown", { key: " ", bubbles: true }));
    expect(play).toHaveBeenCalledOnce();
    expect(canvasLane).not.toHaveBeenCalled();
    expect(overlay.owns("media:main", 7, "transport")).toBe(true);
    overlay.accept([{ ...slot(), rect: { ...slot().rect, x: 80 } }]);
    expect(root.querySelector("audio")).toBe(audio); expect(create).toHaveBeenCalledOnce();
    overlay.accept([{ ...slot(), occluded: true, clip: { ...slot().clip, width: 0 } }]);
    expect(host.style.visibility).toBe("hidden"); expect(host.style.pointerEvents).toBe("none"); expect(host.getAttribute("aria-hidden")).toBe("true"); expect(host.inert).toBe(true);
    expect(root.querySelector("audio")).toBe(audio); expect(revoke).not.toHaveBeenCalled();
    overlay.accept([slot()]); expect(host.style.visibility).toBe("visible"); expect(host.hasAttribute("aria-hidden")).toBe(false);
    overlay.accept([]); overlay.dispose();
    expect(revoke).toHaveBeenCalledExactlyOnceWith("blob:media");
  });
  it("reports delivery only for authenticated pages and never counts a foreign page", async () => {
    const progress = vi.fn();
    const source = { ...port(), takeMediaExportChunk: async () => ({ handle: { ...handle, generation: handle.generation + 1n }, data: Uint8Array.from(fixture.bytes), terminal: true }) };
    await expect(collectMediaTransportBytes({ instanceId: 17, parentDocumentId: "document-7", revision: handle.base_revision, generation: handle.generation, mediaType: "audio/wav", port: source, cancelled: () => false, progress: () => {}, deliveryProgress: progress })).rejects.toThrow("media-export.chunk-owner");
    expect(progress).toHaveBeenCalledExactlyOnceWith(0, 4);
  });
  it("announces only validated delivery bytes as localized bounded playback progress", async () => {
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    vi.stubGlobal("URL", class extends URL { static createObjectURL = () => "blob:progress"; static revokeObjectURL = vi.fn(); });
    const poll = Promise.withResolvers<void>();
    const lastPage = Promise.withResolvers<void>();
    let page = 0;
    const source = {
      ...port(),
      pollMediaExport: async () => { await poll.promise; return { handle, state: "complete" as const, applied_progress: 800n, checkpoint_available: false, detail: "", descriptor: [1], mime_type: "audio/wav", total_bytes: 4n }; },
      takeMediaExportChunk: async () => { page += 1; if (page === 2) await lastPage.promise; return { handle, data: Uint8Array.of(page, page), terminal: page === 2 }; },
    };
    const root = document.createElement("div");
    const overlay = createBrowserMediaOverlay(root, () => source);
    const offered = slot();
    overlay.accept([{ ...offered, props: { ...offered.props, locale: "de", labels: mediaTransportLabels("de") } }]);
    await turn();
    const progress = root.querySelector("progress")!;
    expect(progress.hasAttribute("value")).toBe(false);
    poll.resolve();
    await turn();
    expect(progress.max).toBe(100);
    expect(progress.value).toBe(50);
    expect(root.querySelector('[role="status"]')?.textContent).toContain(new Intl.NumberFormat("de", { style: "percent", maximumFractionDigits: 0 }).format(0.5));
    lastPage.resolve();
    await turn();
    expect(root.querySelector("audio")).not.toBeNull();
    overlay.dispose();
  });
  it("offers Keep WAV only with current catalog authority and keeps the selected media mounted", async () => {
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    vi.stubGlobal("URL", class extends URL { static createObjectURL = () => "blob:kept"; static revokeObjectURL = vi.fn(); });
    const root = document.createElement("div");
    let finish!: () => void;
    const gate = new Promise<void>(resolve => { finish = resolve; });
    const apply = vi.fn((_action: string, _args: Readonly<Record<string, unknown>>, progress?: BrowserMediaKeepProgressV1) => {
      progress?.("export", 4, 10);
      return gate;
    });
    const overlay = createBrowserMediaOverlay(root, () => port(), () => apply);
    const source = slot();
    const offered = { ...source, props: { ...source.props, keepArtifact: "Keep WAV artifact" } };
    overlay.accept([offered]);
    await turn();
    const keep = root.querySelector<HTMLButtonElement>("[data-keep-playback-artifact]")!;
    expect(keep.hidden).toBe(true);
    keep.click();
    expect(apply).not.toHaveBeenCalled();
    const audio = root.querySelector("audio");
    overlay.accept([{ ...offered, canKeepArtifact: true }]);
    expect(keep.hidden).toBe(false);
    keep.click();
    keep.click();
    expect(keep.disabled).toBe(true);
    expect(apply).toHaveBeenCalledExactlyOnceWith("keepPlaybackArtifact", selectedBrowserPlaybackArtifactV1(offered), expect.any(Function));
    expect(root.querySelector("progress")?.value).toBe(4);
    finish();
    await turn();
    expect(keep.disabled).toBe(false);
    expect(root.querySelector("[role='status']")?.textContent).toBe("WAV saved to the local catalog.");
    expect(root.querySelector("audio")).toBe(audio);
    overlay.dispose();
  });
  it("preserves a video player after an interrupted play request and releases an actual decode fault", async () => {
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "play").mockRejectedValue(new DOMException("Pause interrupted play", "AbortError"));
    const revoke = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = () => "blob:video"; static revokeObjectURL = revoke; });
    const root = document.createElement("div"); document.body.append(root);
    const overlay = createBrowserMediaOverlay(root, () => port());
    overlay.accept([{ ...slot(), props: { ...slot().props, kind: "video" } }]); await turn();
    const video = root.querySelector("video")!;
    expect(video.autoplay).toBe(false); expect(video.getAttribute("aria-label")).toBe("Video");
    root.querySelector("button")!.click(); await turn();
    expect(root.querySelector("video")).toBe(video); expect(revoke).not.toHaveBeenCalled();
    video.dispatchEvent(new Event("error"));
    expect(root.querySelector('[data-media-state="failed"]')).not.toBeNull(); expect(revoke).toHaveBeenCalledOnce();
    root.querySelector<HTMLButtonElement>("[data-retry-media]")!.click();
    await turn();
    const replacement = root.querySelector("video")!;
    expect(replacement).not.toBe(video);
    video.dispatchEvent(new Event("error"));
    expect(root.querySelector("video")).toBe(replacement);
    expect(revoke).toHaveBeenCalledOnce();
    overlay.dispose(); expect(revoke).toHaveBeenCalledTimes(2);
  });
  it("retries rendering in the same slot only after cancellation settles", async () => {
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    const create = vi.fn(() => "blob:retry");
    vi.stubGlobal("URL", class extends URL { static createObjectURL = create; static revokeObjectURL = vi.fn(); });
    const firstPoll = Promise.withResolvers<void>();
    const retired = Promise.withResolvers<void>();
    const calls: string[] = [];
    const base = port("complete", calls);
    const poll = vi.fn(base.pollMediaExport).mockImplementationOnce(async (...args) => {
      await firstPoll.promise;
      return base.pollMediaExport(...args);
    });
    const source = {
      ...base,
      pollMediaExport: poll,
      cancelMediaExport: vi.fn(async () => { await retired.promise; }),
    };
    const root = document.createElement("div");
    document.body.append(root);
    const overlay = createBrowserMediaOverlay(root, () => source);
    overlay.accept([slot()]);
    await turn();
    const host = root.querySelector<HTMLElement>("[data-media-slot]")!;
    host.querySelector("button")!.click();
    expect(host.querySelector("button")!.disabled).toBe(true);
    firstPoll.resolve();
    await turn();
    expect(source.cancelMediaExport).toHaveBeenCalledOnce();
    expect(host.querySelector("[data-retry-media]")).toBeNull();
    retired.resolve();
    await turn();
    const retry = host.querySelector<HTMLButtonElement>("[data-retry-media]")!;
    expect(retry.textContent).toBe("Retry");
    retry.click();
    retry.click();
    await turn();
    expect(calls).toEqual(["submit", "poll", "submit", "poll", "take"]);
    expect(host.querySelector("audio")).not.toBeNull();
    expect(create).toHaveBeenCalledOnce();
    overlay.dispose();
  });
  it("shows a verified app notice without displaying raw media error text", async () => {
    const source = { ...port(), submitMediaExport: async () => { throw new MediaExportNotice("Choose Dry or trim the WAV.", false); } };
    const root = document.createElement("div");
    const overlay = createBrowserMediaOverlay(root, () => source);
    overlay.accept([slot()]);
    await turn();
    expect(root.querySelector('[data-media-state="failed"] span[data-shared-border-cell]')?.textContent).toBe("Choose Dry or trim the WAV.");
    overlay.dispose();
  });
  it("never publishes a stale completion and cancels or drains replacement before creating another URL", async () => {
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(() => {});
    vi.spyOn(HTMLMediaElement.prototype, "load").mockImplementation(() => {});
    const create = vi.fn(() => "blob:media"); const revoke = vi.fn();
    vi.stubGlobal("URL", class extends URL { static createObjectURL = create; static revokeObjectURL = revoke; });
    let release!: () => void; const calls: string[] = [];
    const source = { ...port("complete", calls), pollMediaExport: async () => { calls.push("poll"); await new Promise<void>((resolve) => { release = resolve; }); return { handle, state: "complete" as const, applied_progress: 0n, checkpoint_available: false, detail: "", descriptor: [1], mime_type: "audio/wav", total_bytes: 4n }; } };
    const root = document.createElement("div"); document.body.append(root);
    const overlay = createBrowserMediaOverlay(root, () => source);
    overlay.accept([slot()]); await turn(); overlay.accept([]); release(); await turn();
    expect(create).not.toHaveBeenCalled(); expect(revoke).not.toHaveBeenCalled();
    expect(calls).toEqual(["submit", "poll", "cancel"]); expect(root.querySelector("audio")).toBeNull();
    overlay.dispose();
  });
});


describe("trusted app document identity", () => {
  it("matches shared Rust vectors and independent Ajv/LEB128 without lossy u64 conversion", async () => {
    const vectors = JSON.parse(readFileSync(resolve(identityFixtureDirectory, "🔣️.json"), "utf8"));
    const schema = JSON.parse(readFileSync(channelDocumentIdentitySchemaUrl, "utf8"));
    const validate = new Ajv().compile(schema);
    const oracleModule = "@webassemblyjs/leb128/lib/leb.js";
    const { default: leb } = await import(oracleModule);
    const u64 = (value: bigint): number[] => { const input = Buffer.alloc(8); input.writeBigUInt64LE(value); return Array.from(leb.encodeUIntBuffer(input)); };
    for (const vector of vectors.cases) {
      expect(validate(vector.identity)).toBe(true);
      const seq = BigInt(vector.seq);
      const command = { ReadDocumentIdentity: { seq } };
      const identity = { app_instance_id: vector.identity.appInstanceId, parent_document_id: vector.identity.parentDocumentId, base_revision: BigInt(vector.identity.baseRevision) };
      const reply = { DocumentIdentity: { in_reply_to: seq, identity } };
      const document = identity.parent_document_id === null ? null : Buffer.from(identity.parent_document_id, "utf8");
      const independent = [vectors.frameTag, ...u64(seq), ...u64(BigInt(identity.app_instance_id)), ...(document === null ? [0] : [1, ...u64(BigInt(document.length)), ...document]), ...u64(identity.base_revision)];
      expect([vectors.commandTag, ...u64(seq)]).toEqual(vector.commandBytes);
      expect(independent).toEqual(vector.frameBytes);
      expect(Array.from(encodeAppCommand(command))).toEqual(vector.commandBytes);
      expect(decodeAppCommand(Uint8Array.from(vector.commandBytes))).toEqual(command);
      expect(Array.from(encodeAppFrame(reply))).toEqual(vector.frameBytes);
      expect(decodeAppFrame(Uint8Array.from(vector.frameBytes))).toEqual(reply);
    }
  });
  it("rejects malformed UTF8, owner ranges, empty/oversized documents and trailing identity authority", () => {
    for (const bytes of [[31, 1, 17, 2], [31, 1, 17, 1, 1, 255], [31, 1, 17, 1, 0], [31, 1, 17, 0, 0, 0], [31, 1, 17]]) expect(() => decodeAppFrame(Uint8Array.from(bytes))).toThrow();
    expect(() => decodeAppCommand(Uint8Array.from([41, 1, 0]))).toThrow("trailing");
    for (const identity of [{ app_instance_id: 0x1_0000_0000, parent_document_id: null, base_revision: 0n }, { app_instance_id: 17, parent_document_id: "", base_revision: 0n }, { app_instance_id: 17, parent_document_id: "x".repeat(513), base_revision: 0n }]) expect(() => encodeAppFrame({ DocumentIdentity: { in_reply_to: 1n, identity } })).toThrow("invalid owner");
    const boundary = { DocumentIdentity: { in_reply_to: 1n, identity: { app_instance_id: 17, parent_document_id: "🎬".repeat(512), base_revision: 0xffff_ffff_ffff_ffffn } } };
    expect(decodeAppFrame(encodeAppFrame(boundary))).toEqual(boundary);
  });
  it("queries through the real AppChannelClient and rejects ambiguous/missing/foreign replies", async () => {
    for (const variant of ["valid", "ambiguous", "missing", "foreign"] as const) {
      const broadcast = createTurnOutcomeBroadcast<TurnOutcome>();
      const sent: ReturnType<typeof decodeAppCommand>[] = [];
      const client = new AppChannelClient({ outcomes: broadcast.stream, enqueue: (_instance, packets) => { sent.push(...packets.map(decodeAppCommand)); } }, new AppChannelRequestSequence(), 17, "media-controller");
      try {
        const pending = client.readDocumentIdentity();
        expect(sent).toEqual([{ ReadDocumentIdentity: { seq: 1n } }]);
        const identity = { app_instance_id: variant === "foreign" ? 18 : 17, parent_document_id: "trusted-document", base_revision: 17n };
        const reply: AppFrameValue = { DocumentIdentity: { in_reply_to: 1n, identity } };
        const frames: AppFrameValue[] = variant === "missing" ? [{ Done: { in_reply_to: 1 } }] : variant === "ambiguous" ? [reply, reply] : [{ DocumentIdentity: { in_reply_to: 0xffff_ffff_ffff_ffffn, identity } }, reply];
        broadcast.push({ instanceId: 17, frames: frames.map(encodeAppFrame) });
        if (variant === "valid") expect(await pending).toEqual(identity);
        else await expect(pending).rejects.toThrow(variant === "foreign" ? "foreign instance" : "missing or ambiguous");
      } finally { client.dispose(); }
    }
  });
});

for (const kind of ["audio", "video"] as const) it(`runs the production browser ${kind} host handlers and Chromium decoder`, async () => {
  const video = kind === "video" ? readFileSync(resolve(testDirectory, "../../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🎬️.mp4" )).toString("base64") : null;
  const { build } = await import("esbuild");
  const bundle = await build({ entryPoints: [resolve(testDirectory, "../../🎬️media/🌐️browser/🎛️host/🟦️.ts")], bundle: true, format: "iife", globalName: "MediaHostModule", platform: "browser", target: "chrome120", write: false, logLevel: "silent", define: { "import.meta.vitest": "undefined" } });
  const browser = await launchChromium(process.env.SEMIO_TEST_CHROMIUM_EXECUTABLE ? { executablePath: process.env.SEMIO_TEST_CHROMIUM_EXECUTABLE } : {});
  const page = await browser.newPage();
  try {
    await page.setContent('<div id="root" style="position:relative;width:800px;height:600px"></div>');
    await page.addScriptTag({ content: bundle.outputFiles[0]!.text });
    await page.evaluate(({ accepted, wav, video }) => {
      let wave = new Uint8Array(44 + wav.sampleCount);
      const view = new DataView(wave.buffer);
      const ascii = (offset: number, value: string) => { for (let i = 0; i < value.length; i++) wave[offset + i] = value.charCodeAt(i); };
      ascii(0, "RIFF"); view.setUint32(4, 36 + wav.sampleCount, true); ascii(8, "WAVE"); ascii(12, "fmt "); view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true); view.setUint32(24, wav.sampleRate, true); view.setUint32(28, wav.sampleRate, true); view.setUint16(32, 1, true); view.setUint16(34, 8, true); ascii(36, "data"); view.setUint32(40, wav.sampleCount, true); wave.fill(wav.sampleValue, 44);
      if (video) wave = Uint8Array.from(atob(video), (character) => character.charCodeAt(0));
      const owner = { app_instance_id: accepted.appInstanceId, parent_document_id: accepted.parentDocumentId, operation_id: 9n, base_revision: BigInt(accepted.props.revision), generation: BigInt(accepted.props.resource!.generation) };
      const calls: string[] = []; let offset = 0;
      const port = { submitMediaExport: async (_instance: number, _port: string, _document: string, _revision: bigint, variant?: number) => { if (variant !== accepted.props.resource!.variant) throw Error("media-export.variant"); calls.push("submit"); return owner; }, pollMediaExport: async () => { calls.push("poll"); return { handle: owner, state: "complete", applied_progress: 0n, checkpoint_available: false, descriptor: [1], mime_type: accepted.props.mediaType, total_bytes: BigInt(wave.length), detail: "" }; }, cancelMediaExport: async () => { calls.push("cancel"); }, takeMediaExportChunk: async () => { calls.push("take"); const data = wave.slice(offset, offset + 4096); offset += data.length; return { handle: owner, data, terminal: offset === wave.length }; } };
      const nativeRevoke = URL.revokeObjectURL.bind(URL); let revoked = 0;
      URL.revokeObjectURL = (url) => { revoked++; nativeRevoke(url); };
      const host = (window as unknown as { MediaHostModule: { createBrowserMediaOverlay: typeof createBrowserMediaOverlay } }).MediaHostModule.createBrowserMediaOverlay(document.getElementById("root")!, () => port as MediaTransportPort);
      host.accept([accepted]);
      Object.assign(window, { mediaOracle: { host, calls, accepted, revoked: () => revoked } });
    }, { accepted: { ...slot(), props: { ...slot().props, kind, mediaType: kind === "video" ? "video/mp4" : "audio/wav" } }, wav: fixture.wav, video });
    await page.waitForSelector('[data-media-state="ready"] audio,[data-media-state="ready"] video', { state: "attached" });
    await page.waitForFunction(() => document.querySelector<HTMLMediaElement>("audio,video")!.readyState >= 1);
    const state = await page.evaluate(() => { const audio = document.querySelector<HTMLMediaElement>("audio,video")!; const host = document.querySelector<HTMLElement>("[data-media-slot]")!;  return { paused: audio.paused, autoplay: audio.autoplay, positionMs: Math.round(audio.currentTime * 1000), durationMs: Math.round(audio.duration * 1000), left: host.style.left, top: host.style.top, selectionLabels: Array.from(host.querySelectorAll('input[type="range"]')).map((input) => input.getAttribute("aria-label")) }; });
    expect(state.durationMs).toBeGreaterThan(0);
    if (kind === "video") expect(await page.evaluate(() => { const video = document.querySelector("video")!; return video.videoWidth > 0 && video.videoHeight > 0; })).toBe(true);
    expect(state).toEqual({ paused: true, autoplay: false, positionMs: 250, durationMs: kind === "audio" ? fixture.wav.durationMs : expect.any(Number), left: "20px", top: "30px", selectionLabels: ["Seek", "Selection start", "Selection end"] });
    await page.getByRole("button", { name: "Play", exact: true }).click();
    await page.waitForFunction(() => !document.querySelector<HTMLMediaElement>("audio,video")!.paused);
    const concealed = await page.evaluate(() => {
      const oracle = (window as unknown as { mediaOracle: { host: ReturnType<typeof createBrowserMediaOverlay>; accepted: PresentedMediaSlot; calls: string[]; revoked: () => number } }).mediaOracle;
      const player = document.querySelector<HTMLMediaElement>("audio,video")!; const time = player.currentTime;
      oracle.host.accept([{ ...oracle.accepted, occluded: true, clip: { ...oracle.accepted.clip, width: 0 } }]);
      const hidden = document.querySelector<HTMLElement>("[data-media-slot]")!;
      const concealed = hidden.style.visibility === "hidden" && hidden.inert && hidden.getAttribute("aria-hidden") === "true";
      oracle.host.accept([oracle.accepted]);
      return { concealed, playing: !player.paused, samePlayer: player === document.querySelector<HTMLMediaElement>("audio,video"), sameTime: player.currentTime >= time, revoked: oracle.revoked(), calls: oracle.calls };
    });
    expect(concealed).toEqual({ concealed: true, playing: true, samePlayer: true, sameTime: true, revoked: 0, calls: ["submit", "poll", ...Array.from({ length: Math.ceil((video ? Buffer.from(video, "base64").byteLength : 8044) / 4096) }, () => "take")] });
    await page.getByRole("button", { name: "Pause", exact: true }).click();
    expect(await page.evaluate(() => document.querySelector<HTMLMediaElement>("audio,video")!.paused)).toBe(true);
    await page.getByRole("slider", { name: "Seek", exact: true }).evaluate((input) => { (input as HTMLInputElement).value = "500"; input.dispatchEvent(new Event("input", { bubbles: true })); });
    expect(await page.evaluate(() => document.querySelector<HTMLMediaElement>("audio,video")!.currentTime)).toBeCloseTo(0.5, 2);
    await page.getByRole("slider", { name: "Selection start", exact: true }).evaluate((input) => { (input as HTMLInputElement).value = "200"; input.dispatchEvent(new Event("input", { bubbles: true })); });
    expect(await page.getByRole("slider", { name: "Selection end", exact: true }).getAttribute("min")).toBe("201");
    const cleanup = await page.evaluate(() => { const oracle = (window as unknown as { mediaOracle: { host: ReturnType<typeof createBrowserMediaOverlay>; calls: string[]; revoked: () => number } }).mediaOracle; oracle.host.accept([]); oracle.host.dispose();  return { revoked: oracle.revoked(), calls: oracle.calls, audio: document.querySelector<HTMLMediaElement>("audio,video") !== null }; });
    expect(cleanup).toEqual({ revoked: 1, calls: ["submit", "poll", ...Array.from({ length: Math.ceil((video ? Buffer.from(video, "base64").byteLength : 8044) / 4096) }, () => "take")], audio: false });
  } finally { await browser.close(); }
}, 30_000);
