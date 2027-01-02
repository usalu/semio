import { prepareNaturalSave } from "./📤️natural-save/🟦️.ts";
import { declaredNaturalMediaFileExportV1 } from "../../../🎬️media/📤️file/🟦️.ts";
import type { ShardNaturalSourceDeclaration } from "@semio-tech/framework/actor/shard-client/wire";
import type { NaturalSourceActionV1, NaturalSourceControlV1 } from "../../../🧱️elements/🔌️PluginRuntime/📚️natural-source/🟦️.ts";
import { withWgpuPickedNaturalSourceV1, type WgpuPickedNaturalSourceV1 } from "./📥️natural-action-range/🟦️.ts";
import { encodePackValue, packValueFromBase64 } from "@semio-tech/framework/packs";
import { decodeShellAppCommand, shellAppFault, shellAppFrameToJson } from "@semio-tech/framework/mcp/channel";
import { extensionSession, hostExtensionSessions } from "../../../../../../../../🔨️modules/🎠️kernel/🔀️extension-routing/🟦️.ts";
import { requiredDependencies, type InvocationResponse, type PluginDispatchHintV1 } from "@semio-tech/framework";
import type { WgpuEphemeralSnapshot, WgpuPluginHandle } from "./🧾️typed-operations-and-handle/🟦️.ts";
import { naturalFileMediaInputV1 } from "../../../🧱️elements/🛠️ShellHelpers/🎞️media-import/🟦️.ts";
import { cancelPendingWgpuDocumentEffect, jsonEffects } from "./🎛️contributions-and-effects/🟦️.ts";
import { WgpuOperationDocumentLoads, wgpuCancellationAdmissions, wgpuDocumentEffectHandoffs } from "./📥️operation-document-load/🟦️.ts";
import { decodeHostCancel, encodeHostProgress } from "../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import type { WgpuAttributedDocumentEffect } from "./🔌️plugin-module-loader/🖼️render-and-turn-drivers/attributed-document-effect.ts";
import { readSnapshotPack } from "../../../../../🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🟦️.ts";

/** ⏱️ How often a running guest call asks whether it was cancelled. */
const GUEST_CALL_CANCEL_POLL_MS = 16;

/** 🌉️ The raw string-in/string-out JS surface `🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`'s `wasm32` branch reads
 * via `Reflect::get` — `manifest`/`createApp`/`render` are HARD requirements at
 * `ProgramBridgeEntry::from_js` construction time; the rest are looked up lazily per call
 * (`destroyApp`/`handleAction` degrade to a harmless no-op/empty result if absent, `handleCommand`
 * errors loudly if actually invoked while absent — this adapter always provides all of them, so none
 * of those fallbacks trigger). */
export type WgpuNaturalActionRequestV1 = Readonly<{
  declaration: ShardNaturalSourceDeclaration;
  action: NaturalSourceActionV1;
  range: WgpuPickedNaturalSourceV1;
  cancelled: () => boolean;
  progress: NaturalSourceControlV1["progress"];
  notice?: NaturalSourceControlV1["notice"];
}>;

export interface WgpuJsBridge {
  readonly sendNaturalSourceAction?: (instanceId: number, request: WgpuNaturalActionRequestV1) => Promise<void>;
  readonly manifest: () => string;
  /** 🪪️ `{"packageId","componentSha256"}` JSON — `ProgramBridgeEntry::from_js` reads it as a hard requirement. */
  readonly packageIdentity: () => string;
  readonly createApp: (appId: string) => Promise<number>;
  readonly destroyApp: (instanceId: number) => Promise<void>;
  readonly readAppDocumentIdentity: (instanceId: number) => Promise<string>;
  readonly readDocumentFrontier: (instanceId: number) => Promise<string>;
  /** 📤️ Prepares and retains one exact natural export without committing page delivery. */
  readonly prepareNaturalSave: (instanceId: number, appId: string, formatJson: string, filename: string, cancelled: () => boolean, progress: (done: number, total: number | null) => void) => Promise<string>;
  readonly abortNaturalSave: (instanceId: number, token: string) => Promise<void>;
  /** 🎯️ `order` is the flat (wasm-bindgen-friendly) spelling of `PluginDispatchHintV1.order` — the
   * input ledger's causal key for this one call; omitted ⇒ arrival order. */
  readonly handleAction: (instanceId: number, invocationPack: string, contextJson: string, order?: number) => Promise<string>;
  readonly handleCommand: (instanceId: number, invocationPack: string, contextJson: string, order?: number) => Promise<string>;
  readonly render: (instanceId: number, surfaceId: string, bodyKey: string, viewStatePack: string) => Promise<string>;
  readonly renderDocument: (instanceId: number, surfaceId: string, bodyKey: string, viewStatePack: string) => Promise<string>;
  readonly contextMenu: (instanceId: number, requestJson: string) => Promise<string>;
  readonly dispatchInvokeExtension: (instanceId: number, extensionId: string, capability: string, requestJson: string, req: number) => Promise<string>;
  readonly pushScopedContributions: (instanceId: number, appId: string, viewStateJson: string) => Promise<string>;
  /** 📡️ `bindingGeneration` crosses as a decimal string: it is a `u64`, which a JS `number` cannot
   * carry exactly. Resolves the `InvocationResponse` JSON whose `requestedEffects` the shell routes. */
  readonly documentBackbone: (instanceId: number, operation: string, bindingGeneration: string, uri: string) => Promise<string>;
  readonly receiveDocumentBackbone: (instanceId: number, uri: string, payload: Uint8Array) => Promise<string>;
  readonly applyMutations: (instanceId: number, operations: Uint8Array) => Promise<void>;
  /** 🗃️ Loads one archive; an attributed load names the exact host effect (`operation`, `generation`, `sequence`, `attempt`) and reports its progress and honours its cancellation. */
  readonly loadAppDocumentArchive: (instanceId: number, archive: Uint8Array, operation?: string, generation?: string, sequence?: number, attempt?: number) => Promise<void>;
  /** 📦️ The next attributed document effect the guest published, as bytes with its exact origin, or `null`. */
  readonly takeAttributedDocumentEffect: (instanceId: number) => WgpuAttributedDocumentEffect | null;
  /** 🤝️ Delivers one canonical host outcome to its guest; `true` once the guest's exact receipt page is acknowledged. */
  readonly acknowledgeHostDocumentOutcome: (instanceId: number, receipt: Uint8Array) => Promise<boolean>;
  readonly cancelOperationDocumentLoad: (instanceId: number, operation: string, generation: string) => boolean;
  readonly readAppDocumentArchive: (instanceId: number, signal?: AbortSignal, progress?: (completed: number, total: number | null) => void) => Promise<Uint8Array>;
  /** 📸️ Reads a bounded snapshot for the exact document revision, retiring its export on cancellation. */
  readonly readSnapshotPack: (instanceId: number, documentId: string, revision: string, cancelled: () => boolean) => Promise<Uint8Array>;
  /** 📂️ The largest natural file the format's import command admits, the bound the shell reads a picked file under. */
  readonly naturalFileMaximumBytes: (formatKind: string) => number;
  /** 📂️ Imports one picked natural file's bytes into a fresh instance through the typed media door, the same `MediaIn` React's Open file sends. */
  readonly importNaturalFile: (instanceId: number, formatKind: string, bytes: Uint8Array) => Promise<void>;
  /** 🧾️ The history projection as JSON (`u64` carriers as numbers, `invocationResponseJson`'s rule). */
  readonly readHistory: (instanceId: number) => Promise<string>;
  /** 📇️ Answers one shell-channel call of the live guest as its frame JSON; `cancelled` is polled while it runs. */
  readonly answerGuestCall: (instanceId: number, artifactRef: string, commandJson: string, cancelled: () => boolean) => Promise<string>;
  /** 🔭️ The output one previewed invocation answers, as JSON. */
  readonly previewOutput: (instanceId: number, requestJson: string) => Promise<string>;
  /** 🧬️ `codec.pack-schema-hash(artifactKind)`: the kind's 32-byte structural fingerprint. */
  readonly codecPackSchemaHash: (artifactKind: string) => Promise<Uint8Array>;
  /** 📥️ `codec.print-mirror(artifactKind, pair)`: the pair's `[dsl, ops]` text mirror, its validation fence. */
  readonly codecPrintMirror: (artifactKind: string, pack: Uint8Array, spr: Uint8Array) => Promise<readonly [string, string]>;
  /** 👥️ `WgpuPluginHandle.ephemeralSnapshot`, synchronous — read after every action and command. */
  readonly ephemeralSnapshot: (instanceId: number) => WgpuEphemeralSnapshot | null;
  /** 🏁️ JSON array of `WgpuOperationPublication` — synchronous, taken by the shell every frame; `u64` carriers cross as numbers. */
  readonly takeOperationPublications: (instanceId: number) => string;
  readonly takeOperationSettlements: (instanceId: number) => string;
}

/** 📦️ `handle_action_js`/`handle_command_js` pass the INVOCATION as `pk:`-prefixed pack too, for the
 * same reason the view state crosses that way: `JSON.parse` collapses `0` and `0.0` onto one JS
 * `number` and {@link encodePackValue} then writes every one of them as `TAG_F64`, so every INTEGER
 * argument an action carried reached the guest as a float and failed its `FromValue` decode — an
 * import chunk envelope (`{payload, name, chunk: u32, chunkCount: u32}`) is refused outright by the
 * unsigned arm (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). A decoded {@link PackValue} keeps its
 * integer carriers and re-encodes through `encodePackValue` unchanged.
 *
 * 📥️ `🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`'s `handle_action_js`/`handle_command_js` pass a THIRD argument
 * that is `{"viewStatePack": "pk:…", "actor": "local"}` JSON (its own `context_json`, not the bare view
 * state) — this unwraps and DECODES `.viewStatePack` from it.
 *
 * ⚖️ The payload is pack, not JSON, because JSON is lossy about integrality here and pack is not: the
 * Rust producer writes a `u64` as `1` and an `f64` as `1.0`, `JSON.parse` collapses both onto one JS
 * `number`, and {@link encodePackValue} then writes every one of them as `TAG_F64` — so the guest saw
 * `toolRunTraceCursorByWindowId.<window>.run` as `Float(1.0)`, failed its `u64` decode, and every
 * dispatch on this target died with it (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). A decoded
 * {@link PackValue} keeps its integer carriers and re-encodes through `encodePackValue` unchanged. */
function viewStateFromContextJson(contextJson: string): unknown {
  try {
    const parsed = JSON.parse(contextJson) as { readonly viewStatePack?: unknown } | null;
    const packed = parsed && typeof parsed === "object" ? parsed.viewStatePack : undefined;
    return typeof packed === "string" ? packValueFromBase64(packed) : undefined;
  } catch {
    return undefined;
  }
}

/** 🔗️ Lifts the JS bridge's flat `order` argument into a `PluginDispatchHintV1`; a missing or
 * non-finite value (wasm-bindgen hands `undefined` for an omitted optional) means "no hint". */
function bridgeDispatchHint(order: number | undefined): PluginDispatchHintV1 | undefined {
  return typeof order === "number" && Number.isFinite(order) ? { order } : undefined;
}

export function pluginHandleForBridge(handle: WgpuPluginHandle): WgpuJsBridge {
  const operationLoads = new WgpuOperationDocumentLoads();
  const admissions = new Map<number, (payload: Uint8Array) => boolean>();
  const snapshots = new Map<number, Map<AbortController, Promise<void>>>();
  const appIds = new Map<number, string>();
  type SaveOwner = { token?: string; cancelled: boolean; done: Promise<void>; finish: () => void; timer?: ReturnType<typeof setInterval>; retirement?: Promise<void> };
  const saves = new Map<number, SaveOwner>();
  const host = async (request: string, bytes: Uint8Array | null): Promise<string> => {
    const door = Reflect.get(globalThis, "semioWgpuHostIo");
    if (typeof door !== "function") throw new Error("natural-save.host-unavailable");
    const result: unknown = await door(request, bytes);
    if (typeof result !== "string") throw new Error("natural-save.host-reply");
    return result;
  };
  const retireSave = async (instance: number, owner: SaveOwner): Promise<void> => {
    if (owner.retirement) return owner.retirement;
    owner.cancelled = true;
    if (owner.timer !== undefined) { clearInterval(owner.timer); owner.timer = undefined; }
    const retirement = (async () => {
      await owner.done;
      if (owner.token !== undefined) {
        const token = owner.token;
        if (await host(JSON.stringify({ op: "file-save-abort", token }), null) !== "") throw new Error("natural-save.abort-reply");
        owner.token = undefined;
      }
      if (saves.get(instance) === owner) saves.delete(instance);
    })();
    owner.retirement = retirement;
    try { await retirement; } catch (error) { owner.retirement = undefined; throw error; }
  };
  const sender = handle.sendNaturalSourceAction?.bind(handle);
  return {
    ...(sender ? {
      sendNaturalSourceAction: (instanceId: number, request: WgpuNaturalActionRequestV1) => {
        const admitted = admissions.get(instanceId);
        return withWgpuPickedNaturalSourceV1(
          request.range,
          () => admitted === undefined || admissions.get(instanceId) !== admitted || request.cancelled(),
          (file, signal) => sender(instanceId, request.declaration, request.action, file, {
            signal, progress: request.progress, ...(request.notice ? { notice: request.notice } : {}),
          }),
        );
      },
    } : {}),
    manifest: () => JSON.stringify({ ...handle.manifest, dependencies: requiredDependencies(handle.manifest) }),
    packageIdentity: () => JSON.stringify({ packageId: handle.packageId, componentSha256: handle.componentSha256 }),
    createApp: async (appId) => {
      const instanceId = await handle.createApp(appId);
      const admit = (payload: Uint8Array): boolean => {
        const token = decodeHostCancel(payload);
        if (token === null || token.receiver !== instanceId || !operationLoads.admitCancellation(instanceId, String(token.operation), String(token.generation), token.sequence, token.attempt)) return false;
        handle.adoptHostDocumentEffect(instanceId, token.operation, token.generation, token.sequence, token.attempt);
        return true;
      };
      admissions.set(instanceId, admit);
      appIds.set(instanceId, appId);
      wgpuCancellationAdmissions.set(instanceId, admit);
      return instanceId;
    },
    destroyApp: async (instanceId) => {
      const active = snapshots.get(instanceId);
      for (const controller of active?.keys() ?? []) controller.abort();
      snapshots.delete(instanceId);
      if (wgpuCancellationAdmissions.get(instanceId) === admissions.get(instanceId)) wgpuCancellationAdmissions.delete(instanceId);
      admissions.delete(instanceId);
      appIds.delete(instanceId);
      const save = saves.get(instanceId);
      if (save) await retireSave(instanceId, save);
      operationLoads.retire(instanceId);
      wgpuDocumentEffectHandoffs.retire(instanceId);
      void hostExtensionSessions.close(extensionSession(handle.pluginId, instanceId));
      await Promise.all(active?.values() ?? []);
      return handle.destroyApp(instanceId);
    },
    handleAction: (instanceId, invocationPack, contextJson, order) => handle.handleAction(instanceId, packValueFromBase64(invocationPack), viewStateFromContextJson(contextJson), bridgeDispatchHint(order)).then(invocationResponseJson),
    handleCommand: (instanceId, invocationPack, contextJson, order) => handle.handleCommand(instanceId, packValueFromBase64(invocationPack), viewStateFromContextJson(contextJson), bridgeDispatchHint(order)).then(invocationResponseJson),
    render: (instanceId, surfaceId, bodyKey, viewStatePack) => handle.render(instanceId, surfaceId, bodyKey, packValueFromBase64(viewStatePack)).then((node) => JSON.stringify(node)),
    renderDocument: (instanceId, surfaceId, bodyKey, viewStatePack) => handle.renderDocument(instanceId, surfaceId, bodyKey, packValueFromBase64(viewStatePack)),
    contextMenu: (instanceId, requestJson) => handle.contextMenu(instanceId, JSON.parse(requestJson)).then((items) => JSON.stringify(items)),
    dispatchInvokeExtension: (instanceId, extensionId, capability, requestJson, req) => handle.dispatchInvokeExtension(instanceId, extensionId, capability, requestJson, BigInt(req)).then(invocationResponseJson),
    pushScopedContributions: (instanceId, appId, viewStateJson) => handle.pushScopedContributions(instanceId, appId, viewStateJson).then(invocationResponseJson),
    documentBackbone: (instanceId, operation, bindingGeneration, uri) => {
      if (operation !== "bind" && operation !== "retire") return Promise.reject(new Error(`actor-document-control.operation:${operation}`));
      return handle.documentBackbone(instanceId, operation, BigInt(bindingGeneration), uri).then(invocationResponseJson);
    },
    receiveDocumentBackbone: (instanceId, uri, payload) => handle.receiveDocumentBackbone(instanceId, uri, payload).then(invocationResponseJson),
    applyMutations: (instanceId, operations) => handle.applyMutations(instanceId, operations),
    loadAppDocumentArchive: (instanceId, archive, operation, generation, sequence, attempt) => {
      if (operation === undefined && generation === undefined && sequence === undefined && attempt === undefined) return handle.loadAppDocumentArchive(instanceId, archive);
      if (operation === undefined || generation === undefined || sequence === undefined || attempt === undefined) return Promise.reject(new Error("wgpu-document-load.identity"));
      return operationLoads.start(instanceId, operation, generation, async (signal) => {
        const token = { receiver: instanceId, operation: BigInt(operation), generation: BigInt(generation), sequence, attempt };
        handle.adoptHostDocumentEffect(instanceId, token.operation, token.generation, sequence, attempt);
        signal.throwIfAborted();
        await handle.loadAppDocumentArchive(instanceId, archive, signal, (status) => {
          if (!Number.isSafeInteger(status.completed) || status.completed < 0) return;
          try { handle.notifyHostDocumentProgress(instanceId, encodeHostProgress(token, BigInt(status.completed))); } catch {}
        });
      }, sequence, attempt);
    },
    takeAttributedDocumentEffect: (instanceId) => handle.takeAttributedDocumentEffect(instanceId),
    acknowledgeHostDocumentOutcome: (instanceId, receipt) => handle.acknowledgeHostDocumentOutcome(instanceId, receipt),
    cancelOperationDocumentLoad: (instanceId, operation, generation) => { const pending = cancelPendingWgpuDocumentEffect(instanceId, operation, generation); const handoff = wgpuDocumentEffectHandoffs.cancel(instanceId, operation, generation); const load = operationLoads.cancel(instanceId, operation, generation); return pending || handoff || load; },
    readAppDocumentArchive: (instanceId, signal, progress) => handle.readAppDocumentArchive(instanceId, signal, progress),
    readSnapshotPack: async (instanceId, documentId, revision, cancelled) => {
      if (!admissions.has(instanceId) || !/^(0|[1-9][0-9]*)$/.test(revision)) throw new Error("snapshot-read.identity");
      const expected = BigInt(revision);
      if (expected > 0xffffffffffffffffn) throw new Error("snapshot-read.identity");
      const controller = new AbortController();
      const held = snapshots.get(instanceId) ?? new Map<AbortController, Promise<void>>();
      let settled!: () => void;
      held.set(controller, new Promise<void>(resolve => { settled = resolve; }));
      snapshots.set(instanceId, held);
      const current = () => { if (cancelled() || snapshots.get(instanceId) !== held) controller.abort(); controller.signal.throwIfAborted(); };
      const matches = async () => { const identity = await handle.readAppDocumentIdentity(instanceId); current(); return identity.appInstanceId === instanceId && identity.parentDocumentId === documentId && identity.baseRevision === revision; };
      const poll = setInterval(() => { if (cancelled()) controller.abort(); }, GUEST_CALL_CANCEL_POLL_MS);
      try {
        current();
        if (!await matches()) throw new Error("snapshot-read.stale-target");
        const bytes = await readSnapshotPack({
          submit: (port, document, base) => handle.submitMediaExport(instanceId, port, document, base),
          poll: operation => handle.pollMediaExport(instanceId, operation),
          take: operation => handle.takeMediaExportChunk(instanceId, operation),
          cancel: operation => handle.cancelMediaExport(instanceId, operation),
        }, { instance: instanceId, documentId, revision: expected }, { signal: controller.signal, deadlineMs: Date.now() + 120_000, assertCurrent: current, progress: () => {}, yieldTurn: () => new Promise(resolve => setTimeout(resolve, 0)) });
        try { if (!await matches()) throw new Error("snapshot-read.stale-target"); return bytes; }
        catch (error) { bytes.fill(0); throw error; }
      } finally {
        clearInterval(poll);
        held.delete(controller);
        if (held.size === 0 && snapshots.get(instanceId) === held) snapshots.delete(instanceId);
        settled();
      }
    },
    naturalFileMaximumBytes: (formatKind) => naturalFileMediaInputV1(formatKind).maximumBytes,
    importNaturalFile: (instanceId, formatKind, bytes) => {
      const input = naturalFileMediaInputV1(formatKind);
      return handle.importAppMedia(instanceId, input.port, input.descriptor, bytes);
    },
    readHistory: (instanceId) => handle.readHistory(instanceId).then((patch) => JSON.stringify(patch, (_key, value: unknown) => (typeof value === "bigint" ? Number(value) : value))),
    answerGuestCall: async (instanceId, artifactRef, commandJson, cancelled) => {
      const operation: { cancelled: boolean; cancel?: () => void | Promise<unknown> } = { cancelled: false };
      const poll = setInterval(() => {
        if (operation.cancelled || !cancelled()) return;
        operation.cancelled = true;
        void operation.cancel?.();
      }, GUEST_CALL_CANCEL_POLL_MS);
      try {
        return JSON.stringify(shellAppFrameToJson(await handle.answerGuestCall(instanceId, artifactRef, decodeShellAppCommand(new TextEncoder().encode(commandJson)), operation)), (_key, value: unknown) => (typeof value === "bigint" ? Number(value) : value));
      } catch (error) {
        return JSON.stringify(shellAppFrameToJson(shellAppFault("plugin.unavailable", error instanceof Error ? error.message : String(error))));
      } finally {
        clearInterval(poll);
      }
    },
    previewOutput: (instanceId, requestJson) => handle.previewOutput(instanceId, encodePackValue(JSON.parse(requestJson))).then((output) => JSON.stringify(output, (_key, value: unknown) => (typeof value === "bigint" ? Number(value) : value))),
    prepareNaturalSave: async (instanceId, appId, formatJson, filename, cancelled, progress) => {
      const admission = admissions.get(instanceId);
      if (!admission || appIds.get(instanceId) !== appId || saves.has(instanceId)) throw new Error("natural-save.owner");
      const apps = handle.manifest.apps.filter(app => app.id === appId);
      if (apps.length !== 1) throw new Error("natural-save.app");
      const format: unknown = JSON.parse(formatJson);
      if (!format || typeof format !== "object") throw new Error("natural-save.format");
      const row = format as { formatKind?: unknown; mediaType?: unknown; extension?: unknown };
      if (typeof row.formatKind !== "string" || typeof row.mediaType !== "string" || typeof row.extension !== "string") throw new Error("natural-save.format");
      const declaration = declaredNaturalMediaFileExportV1(apps[0]!, { formatKind: row.formatKind, mediaType: row.mediaType, extension: row.extension }, filename);
      if (!declaration) throw new Error("natural-save.declaration");
      let finish!: () => void;
      const owner: SaveOwner = { cancelled: false, done: new Promise<void>(resolve => { finish = resolve; }), finish: () => finish() };
      saves.set(instanceId, owner);
      const current = () => {
        try { return !owner.cancelled && saves.get(instanceId) === owner && admissions.get(instanceId) === admission && !cancelled(); }
        catch { return false; }
      };
      owner.timer = setInterval(() => {
        if (!current()) { if (owner.timer !== undefined) clearInterval(owner.timer); owner.timer = undefined; void retireSave(instanceId, owner).catch(() => {}); }
      }, GUEST_CALL_CANCEL_POLL_MS);
      try {
        const prepared = await prepareNaturalSave({
          instance: instanceId, declaration, actor: handle, host, current,
          retain: token => { if (owner.token !== undefined) throw new Error("natural-save.token-owner"); owner.token = token; },
          release: token => { if (owner.token === token) owner.token = undefined; },
          progress: (done, total) => { try { progress(done, total); } catch { owner.cancelled = true; } },
        });
        return JSON.stringify(prepared);
      } finally {
        owner.finish();
        if (owner.token === undefined && saves.get(instanceId) === owner) {
          if (owner.timer !== undefined) clearInterval(owner.timer);
          saves.delete(instanceId);
        }
      }
    },
    abortNaturalSave: async (instanceId, token) => {
      const owner = saves.get(instanceId);
      if (!owner || owner.token !== token) throw new Error("natural-save.token-owner");
      await retireSave(instanceId, owner);
    },
    readDocumentFrontier: async (instanceId) => {
      const admission = admissions.get(instanceId);
      if (!admission) throw new Error("local-interaction.retired");
      const frontier = await handle.readDocumentFrontier(instanceId);
      if (admissions.get(instanceId) !== admission || frontier.appInstanceId !== instanceId) throw new Error("local-interaction.retired");
      return JSON.stringify(frontier);
    },
    readAppDocumentIdentity: (instanceId) => handle.readAppDocumentIdentity(instanceId).then((identity) => JSON.stringify(identity)),
    codecPackSchemaHash: (artifactKind) => handle.codec({ operation: "pack-schema-hash", artifactKind }),
    codecPrintMirror: (artifactKind, pack, spr) => handle.codec({ operation: "print-mirror", artifactKind, pair: { pack, spr } }),
    ephemeralSnapshot: (instanceId) => handle.ephemeralSnapshot(instanceId),
    takeOperationSettlements: (instanceId) => JSON.stringify(handle.takeOperationSettlements(instanceId)),
    takeOperationPublications: (instanceId) => JSON.stringify(handle.takeOperationPublications(instanceId).map(publication => ({ ...publication, ...(publication.requestedEffects ? { requestedEffects: jsonEffects(publication.requestedEffects) } : {}) })), (_key, value: unknown) => (typeof value === "bigint" ? Number(value) : value)),
  };
}

/** 📤️ The ONE projection of an `InvocationResponse` onto the JSON string
 * `🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs` parses back into `kernel::InvocationResult`.
 *
 * ⚖️ `req` is a `u64` and crosses this seam as a JS `bigint`, which `JSON.stringify` refuses outright.
 * Two of the four verbs carried a replacer and two did not, so the FIRST command whose reply
 * requested an `invokeExtension` died with `Do not know how to serialize a BigInt` — the same
 * `InvocationResponse` shape, projected two different ways (ticket
 * 26/09/09/PROCEDURAL-3D-END-TO-END). One projection, all four verbs. */
export function invocationResponseJson(result: InvocationResponse): string {
  return JSON.stringify({ ...result, ...(result.requestedEffects === undefined ? {} : { requestedEffects: jsonEffects(result.requestedEffects) }) }, (_key, value: unknown) => (typeof value === "bigint" ? Number(value) : value));
}
