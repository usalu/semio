import { fixtureOriginalWorkStock } from "@semio-tech/framework-actor/retained-turn/bootstrap/testing/fixtures";
// @vitest-environment node
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { findWorkspaceRoot } from "@semio-tech/process/routing";
import { describe, expect, it } from "vitest";
import { encodeDocumentArchiveBytes, decodeDocumentArchiveBytes } from "@semio-tech/framework-os";
import documentSurfaceFixture from "../../🧱️elements/🏛️ShellHost/🔀️surface-switch/📄️document/🧪️tests/🧫️fixtures/🔣️.json";
import emojiRegex from "emoji-regex";
import ts from "typescript";
import { loadTaxonomy, parseCanonicalWgpuPackageCatalog, parseSemanticPackageBrowserProfile } from "@semio-tech/repo-lib/inventory";
import browserAuthorityFixture from "../🧫️fixtures/🧊️wgpu-browser-entry-authority/🔣️.json";
import rendererSchema from "../../../🧬️schema/🔣️.json";
import { assertPinnedBunVersion, decodeAstralEscapes } from "@semio-tech/framework-renderer-wgpu/browser-build";
import { decodeInvocationPayloads, type WgpuPluginHandle } from "@semio-tech/framework-renderer-wgpu/plugin-bridge/typed-operations-and-handle";
import { pluginHandleForBridge } from "@semio-tech/framework-renderer-wgpu/plugin-bridge";
import { reconcileRetainedWindowPatch, retireWgpuOwnedUiInstanceLifecycle, WgpuOwnedUiInstanceRoute } from "@semio-tech/framework-renderer-wgpu/plugin-bridge/ui-intake-and-route";
import { settleFailedInstanceOpen } from "@semio-tech/framework-actor/shard-client";
import { resolvePlaygroundBoot, type PluginCatalog } from "@semio-tech/framework";
import bootSelectionFixture from "../🧫️fixtures/🔬️wgpu-shell-boot-selection/🔣️.json";
import activationFixture from "../../🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎬️artifact-activation/🔣️.json";
import operationPublicationCorpus from "../../🧱️elements/🛠️ShellHelpers/🧪️tests/🧫️fixtures/🧫️operation-publication/🔣️.json";

import { coerceTurnResult } from "../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { semioSchemaAjvV1 } from "@semio-tech/schema-ts/oracles/validator";

const browserBuildModule = new URL("../../🎯️targets/🧊️wgpu/⚙️browser-build/🟦️.ts", import.meta.url).href;
const frameWorkerModule = new URL("../../🎯️targets/🧊️wgpu/🎞️frame-worker/🏗️builder/🟦️.ts", import.meta.url).href;

/** 🥖️ Executes toolchain laws in the installed Bun process while Vitest owns its Node worker. */
function bunOracle<T>(body: string, input: unknown = null, context: { readonly cwd?: string; readonly env?: Record<string, string> } = {}): T {
  const source = `const input = JSON.parse(require("node:fs").readFileSync(0, "utf8")); console.log(JSON.stringify(await (async () => { ${body} })()));`;
  return JSON.parse(execFileSync("bun", ["--eval", source], { input: JSON.stringify(input), encoding: "utf8", cwd: context.cwd, env: { ...process.env, ...context.env }, maxBuffer: 32 * 1024 * 1024 })) as T;
}

function fakeHandle(overrides: Partial<WgpuPluginHandle> = {}): WgpuPluginHandle {
  return {
    pluginId: "draw",
    manifest: { pluginId: "draw", label: "Draw", version: "0.1.0", apps: [], workflows: [], examples: [] },
    packageId: "semio:draw",
    componentSha256: "d".repeat(64),
    createApp: async () => 1,
    destroyApp: async () => {},
    readWindowConfigPacks: async () => [],
    loadWindowConfigPack: async () => {},
    handleAction: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    handleCommand: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    render: async () => ({ type: "text", value: "hello" }),
    renderDocument: async () => "document",
    contextMenu: async () => [],
    captureExtensionCompletion: (instanceId, req) => ({
      instanceId,
      req,
      assertActive: () => {},
      complete: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    }),
    invoke: async () => new Uint8Array(),
    dispatchInvokeExtension: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    pushScopedContributions: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    documentBackbone: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    receiveDocumentBackbone: async () => ({ output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } }),
    applyMutations: async () => {},
    loadAppDocumentArchive: async () => {},
    readAppDocumentArchive: async () => new Uint8Array(),
    readHistory: async () => ({ cursor: 0 }),
    readAppDocumentIdentity: async (instanceId) => ({ appInstanceId: instanceId, parentDocumentId: null, baseRevision: "0" }),
    codec: () => Promise.reject(new Error("fake.codec")),
    ephemeralSnapshot: () => null,
    takeOperationPublications: () => [],
    takeOperationSettlements: () => ({ receipts: [], overflow: false }),
    submitMediaExport: () => Promise.reject(new Error("fake.media-export")),
    pollMediaExport: () => Promise.reject(new Error("fake.media-export")),
    cancelMediaExport: async () => {},
    takeMediaExportChunk: () => Promise.reject(new Error("fake.media-export")),
    dispose: async () => {},
    ...overrides,
  };
}

describe("framework renderer wgpu plugin bridge", () => {
  it("transfers the complete document archive through the native browser bridge", async () => {
    const bytes = encodeDocumentArchiveBytes(documentSurfaceFixture.archive);
    const seen: number[] = [];
    let restored: Uint8Array | undefined;
    const bridge = pluginHandleForBridge(fakeHandle({
      readAppDocumentArchive: async (instanceId) => { seen.push(instanceId); return bytes; },
      loadAppDocumentArchive: async (instanceId, archive) => { seen.push(instanceId); restored = archive; },
    }));
    const captured = await bridge.readAppDocumentArchive(7);
    await bridge.loadAppDocumentArchive(8, captured);
    expect(seen).toEqual([7, 8]);
    expect(JSON.parse(JSON.stringify(decodeDocumentArchiveBytes(restored!), (_key, value) => value instanceof Uint8Array ? [...value] : value))).toEqual(documentSurfaceFixture.archive);
  });

  it("hands Rust the instance's whole history projection as JSON, a u64 cursor as a number", async () => {
    const seen: number[] = [];
    const bridge = pluginHandleForBridge(fakeHandle({ readHistory: async (instanceId) => { seen.push(instanceId); return { cursor: 12n, currentCheckpointId: "cp-2", upserts: [{ seq: 3n, editId: "e-3" }] }; } }));
    expect(JSON.parse(await bridge.readHistory(9))).toEqual({ cursor: 12, currentCheckpointId: "cp-2", upserts: [{ seq: 3, editId: "e-3" }] });
    expect(seen).toEqual([9]);
  });

  it("hands the guest's last ephemeral frame to Rust as bytes, and nothing before the guest published one", async () => {
    const { wgpuEphemeralSnapshot } = await import("@semio-tech/framework-renderer-wgpu/plugin-bridge/typed-operations-and-handle");
    const published = pluginHandleForBridge(fakeHandle({ ephemeralSnapshot: (instanceId) => (instanceId === 7 ? wgpuEphemeralSnapshot({ presence: [1, 2], presenceGeneration: 3, interaction: [4], toolRun: [5], historyEdit: [6, 7] }) : null) }));
    expect(published.ephemeralSnapshot(7), "the guest's own tool run and history edit ride along for the presence heartbeat").toEqual({ presence: Uint8Array.from([1, 2]), presenceGeneration: 3, interaction: Uint8Array.from([4]), toolRun: Uint8Array.from([5]), historyEdit: Uint8Array.from([6, 7]) });
    expect(published.ephemeralSnapshot(8), "an instance whose guest published nothing carries no app presence").toBeNull();
    expect(wgpuEphemeralSnapshot(null)).toBeNull();
  });

  it("queues what a guest publishes between two host calls and hands it to Rust once, as JSON", async () => {
    const { encodeAppFrame, encodePackValue, packUInt } = await import("@semio-tech/framework-os");
    const { operationCompletionPublication, stashOperationProgress, stashOperationPublication, takeOperationPublications, WGPU_OPERATION_PUBLICATION_CAPACITY } = await import("@semio-tech/framework-renderer-wgpu/plugin-bridge/typed-operations-and-handle");
    const frame = (carried: { readonly output?: unknown; readonly uiScope?: unknown; readonly historyPatch?: unknown }) => encodeAppFrame({ Invocation: { in_reply_to: 0, output: carried.output === undefined ? [] : Array.from(encodePackValue(carried.output as never)), diagnostics: [], ui_scope: carried.uiScope === undefined ? [] : Array.from(encodePackValue(carried.uiScope as never)), history_patch: carried.historyPatch === undefined ? [] : Array.from(encodePackValue(carried.historyPatch as never)), messages: [], mutations: [], inverse_group: [] } });
    expect(stashOperationProgress(9_001, frame({})), "a frame that says nothing stays the next dispatch's").toBe(false);
    expect(stashOperationProgress(9_001, frame({ historyPatch: { cursor: packUInt(4n), timeTravel: { stage: "replaying", done: packUInt(2n), total: packUInt(5n) } } })), "a pure progress frame is the lane's alone").toBe(true);
    expect(stashOperationProgress(9_001, frame({ output: { interactionView: {} }, uiScope: { kind: "full" } })), "a frame with an output still owes the next dispatch its fold").toBe(false);
    expect(stashOperationProgress(9_001, frame({ uiScope: { kind: "none" } })), "a scope that asks for nothing is consumed and queues nothing").toBe(true);
    expect(takeOperationPublications(9_001), "oldest first, each with exactly what its frame carried").toEqual([{ completed: false, historyPatch: { cursor: 4, timeTravel: { stage: "replaying", done: 2, total: 5 } } }, { completed: false, uiScope: { kind: "full" } }]);
    expect(takeOperationPublications(9_001), "a take drains the queue").toEqual([]);
    expect(operationPublicationCorpus.capacity).toBe(WGPU_OPERATION_PUBLICATION_CAPACITY);
    for (const row of operationPublicationCorpus.rows) {
      stashOperationPublication(9_002, row.publication as never);
      expect(takeOperationPublications(9_002), row.name).toEqual(row.queued ? [row.publication] : []);
    }
    expect(operationCompletionPublication({ uiScope: { kind: "none" }, historyPatch: { cursor: 3 } }), "a completion keeps its scope and its patch").toEqual({ completed: true, uiScope: { kind: "none" }, historyPatch: { cursor: 3 } });
    expect(operationCompletionPublication({ uiScope: null, historyPatch: undefined }), "an absent carrier is absent").toEqual({ completed: true });
    for (let index = 0; index <= WGPU_OPERATION_PUBLICATION_CAPACITY; index += 1) stashOperationPublication(9_003, { completed: index === 0, historyPatch: { cursor: index } as never });
    expect(takeOperationPublications(9_003), "a lane that outgrew its authority asks for a re-read instead of dropping rows").toEqual([{ completed: true, uiScope: { kind: "full" }, resync: true }]);
    const effect = { dispatchAction: { req: 41, action: "fill", delayMs: 16 } };
    for (let index = 0; index <= WGPU_OPERATION_PUBLICATION_CAPACITY; index += 1) stashOperationPublication(9_004, { completed: false, ...(index === 0 ? { requestedEffects: [effect] } : { uiScope: { kind: "full" } }) } as never);
    expect(takeOperationPublications(9_004)).toEqual([{ completed: false, uiScope: { kind: "full" }, resync: true, requestedEffects: [effect] }]);
    stashOperationPublication(9_006, { completed: false, requestedEffects: [effect] } as never);
    stashOperationPublication(9_007, { completed: false, uiScope: { kind: "full" } });
    expect(takeOperationPublications(9_007)).toEqual([{ completed: false, uiScope: { kind: "full" } }]);
    expect(takeOperationPublications(9_006)).toEqual([{ completed: false, requestedEffects: [effect] }]);
    stashOperationPublication(9_005, { completed: false, requestedEffects: [effect] } as never);
    const effectBridge = pluginHandleForBridge(fakeHandle({ takeOperationPublications }));
    expect(JSON.parse(effectBridge.takeOperationPublications(9_005))).toEqual([{ completed: false, requestedEffects: [effect] }]);
    expect(effectBridge.takeOperationPublications(9_005)).toBe("[]");
    const bridge = pluginHandleForBridge(fakeHandle({ takeOperationPublications: (instanceId) => (instanceId === 7 ? [{ completed: true, historyPatch: { cursor: 2n } as never }] : []) }));
    expect(bridge.takeOperationPublications(7)).toBe('[{"completed":true,"historyPatch":{"cursor":2}}]');
    expect(bridge.takeOperationPublications(8)).toBe("[]");
  });


  it("crosses the document-backbone door with an exact u64 binding generation and refuses an unknown operation", async () => {
    const seen: { operation: string; bindingGeneration: bigint; uri: string }[] = [];
    const bridge = pluginHandleForBridge(fakeHandle({
      documentBackbone: async (_instanceId, operation, bindingGeneration, uri) => {
        seen.push({ operation, bindingGeneration, uri });
        return { output: null, mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] }, requestedEffects: [{ sendMessage: { target: { backbone: { uri } }, payload: "Bw==", origin: null } }] };
      },
    }));
    const answer = JSON.parse(await bridge.documentBackbone(3, "bind", "18446744073709551615", "actor://doc-1")) as { readonly requestedEffects: readonly unknown[] };
    expect(seen).toEqual([{ operation: "bind", bindingGeneration: 18446744073709551615n, uri: "actor://doc-1" }]);
    expect(answer.requestedEffects).toEqual([{ sendMessage: { target: { backbone: { uri: "actor://doc-1" } }, payload: "Bw==", origin: null } }]);
    await expect(bridge.documentBackbone(3, "detach", "1", "actor://doc-1")).rejects.toThrow("actor-document-control.operation:detach");
  });

  it("builds a JS bridge whose manifest() is synchronous JSON, matching ProgramBridge.rs's Reflect::get(handle, \"manifest\") contract", () => {
    const bridge = pluginHandleForBridge(fakeHandle());
    expect(JSON.parse(bridge.manifest()).pluginId).toBe("draw");
  });

  it("answers the mounted package identity as the synchronous JSON ProgramBridge.rs's from_js requires", () => {
    const bridge = pluginHandleForBridge(fakeHandle());
    expect(JSON.parse(bridge.packageIdentity())).toEqual({ packageId: "semio:draw", componentSha256: "d".repeat(64) });
  });

  it("forwards createApp/destroyApp by identity", async () => {
    const created: string[] = [];
    const bridge = pluginHandleForBridge(fakeHandle({ createApp: async (appId) => (created.push(appId), 7), destroyApp: async () => void created.push("destroyed") }));
    expect(await bridge.createApp("s")).toBe(7);
    await bridge.destroyApp(7);
    expect(created).toEqual(["s", "destroyed"]);
  });

  it("unwraps handleAction's contextJson third argument down to just its decoded viewStatePack before calling the typed handle — ProgramBridge.rs passes {viewStatePack, actor} JSON, not the bare view state", async () => {
    const { packValueToBase64 } = await import("@semio-tech/framework-os");
    let seenViewState: unknown;
    const bridge = pluginHandleForBridge(
      fakeHandle({
        handleAction: async (_instanceId, _invocation, viewState) => {
          seenViewState = viewState;
          return { output: "ok", mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } };
        },
      }),
    );
    const result = await bridge.handleAction(1, packValueToBase64({}), JSON.stringify({ viewStatePack: packValueToBase64({ zoom: 2 }), actor: "local" }));
    expect(seenViewState).toEqual({ zoom: 2 });
    expect(JSON.parse(result).output).toBe("ok");
  });

  /** 🔢️ The view state crosses this seam as PACK, not JSON, because JSON is lossy about integrality and
   * the guest's `FromValue` is not: a `u64` field that arrived as `Float(1.0)` failed to decode and took
   * the whole dispatch with it (`toolRunTraceCursorByWindowId.<window>.run`, ticket
   * 26/09/09/PROCEDURAL-3D-END-TO-END). An integer carrier must survive the bridge as an integer, and a
   * float that happens to be whole must stay a float. */
  it("carries integer and float view-state fields across the bridge without collapsing either onto the other", async () => {
    const { encodePackValue, packUInt, packValueToBase64, isPackInteger, isPackMap, decodePackValue } = await import("@semio-tech/framework-os");
    let seenViewState: unknown;
    const bridge = pluginHandleForBridge(
      fakeHandle({
        handleAction: async (_instanceId, _invocation, viewState) => {
          seenViewState = viewState;
          return { output: "ok", mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } };
        },
      }),
    );
    const cursor = { toolRunTraceCursorByWindowId: { "procedural-preview": { run: packUInt(1n), generation: packUInt(0n), page: packUInt(0n) } }, ratio: 1 };
    await bridge.handleAction(1, packValueToBase64({}), JSON.stringify({ viewStatePack: packValueToBase64(cursor), actor: "local" }));
    const seen = seenViewState as { readonly toolRunTraceCursorByWindowId: Record<string, Record<string, unknown>>; readonly ratio: unknown };
    expect(isPackInteger(seen.toolRunTraceCursorByWindowId["procedural-preview"]!.run)).toBe(true);
    expect(seen.ratio).toBe(1);
    expect(decodePackValue(encodePackValue(seen))).toEqual(cursor);
    const viaJson = { toolRunTraceCursorByWindowId: { "procedural-preview": { run: 1, generation: 0, page: 0 } }, ratio: 1 };
    const decodedCursor = decodePackValue(encodePackValue(viaJson));
    if (!isPackMap(decodedCursor)) throw new Error("decoded cursor is not a pack map");
    const decodedWindows = decodedCursor.toolRunTraceCursorByWindowId;
    if (decodedWindows === undefined || !isPackMap(decodedWindows)) throw new Error("decoded cursor windows is not a pack map");
    const decodedWindow = decodedWindows["procedural-preview"];
    if (decodedWindow === undefined || !isPackMap(decodedWindow)) throw new Error("decoded cursor window is not a pack map");
    expect(isPackInteger(decodedWindow.run)).toBe(false);
  });

  /** 🔢️ The INVOCATION crosses this seam as PACK too, and for the same reason: `JSON.parse` collapses
   * `0` and `0.0` onto one JS `number`, and `encodePackValue` then writes every one of them as
   * `TAG_F64` — so every INTEGER action argument reached the guest as a float. An import chunk
   * envelope (`{payload, name, chunk: u32, chunkCount: u32}`) is refused outright by `FromValue`'s
   * unsigned arm, so `Import Document…` could not have landed a single chunk on this target no matter
   * how the picker behaved (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). */
  it("carries an integer action argument across the bridge as an integer — the import chunk envelope the guest decodes as u32", async () => {
    const { encodePackValue, packUInt, packValueToBase64, isPackInteger, isPackMap, decodePackValue } = await import("@semio-tech/framework-os");
    let seenInvocation: unknown;
    const bridge = pluginHandleForBridge(
      fakeHandle({
        handleAction: async (_instanceId, invocation) => {
          seenInvocation = invocation;
          return { output: "ok", mutations: [], inverseGroup: { invocationId: "", mutations: [], inverseMutations: [] } };
        },
      }),
    );
    const invocation = {
      address: { pluginId: "procedural", appId: "generation3d", modeId: "edit", windowKindId: "procedural-main", windowInstanceId: "procedural-main", actionId: "importDocument" },
      arguments: { payload: "solid probe\n", name: "probe-triangle.stl", chunk: packUInt(0n), chunkCount: packUInt(1n) },
    };
    await bridge.handleAction(1, packValueToBase64(invocation), JSON.stringify({ viewStatePack: packValueToBase64({}), actor: "local" }));
    const seen = seenInvocation as { readonly arguments: Record<string, unknown> };
    expect(isPackInteger(seen.arguments.chunk)).toBe(true);
    expect(isPackInteger(seen.arguments.chunkCount)).toBe(true);
    expect(decodePackValue(encodePackValue(seen))).toEqual(invocation);
    const viaJson = { ...invocation, arguments: { ...invocation.arguments, chunk: 0, chunkCount: 1 } };
    const decodedInvocation = decodePackValue(encodePackValue(viaJson));
    if (!isPackMap(decodedInvocation)) throw new Error("decoded invocation is not a pack map");
    const decodedArguments = decodedInvocation.arguments;
    if (decodedArguments === undefined || !isPackMap(decodedArguments)) throw new Error("decoded invocation arguments is not a pack map");
    expect(isPackInteger(decodedArguments.chunk)).toBe(false);
  });

  it("bridges render() through a pack-encoded view state", async () => {
    const { packValueToBase64 } = await import("@semio-tech/framework-os");
    const bridge = pluginHandleForBridge(fakeHandle());
    const result = await bridge.render(1, "window", "body", packValueToBase64({}));
    expect(JSON.parse(result)).toEqual({ type: "text", value: "hello" });
  });

  it("retains exact turn identity and private receipt bytes for the WGPU owner route", () => {
    const lifecycleReceipt = Uint8Array.of(1, 2, 3);
    const uiPatchReceipt = Uint8Array.of(4, 5, 6);
    const raw = { lifecycleReceipt, uiPatchReceipt, uiPatches: [], effects: [], nextWake: null, status: { tag: "idle" }, coldPairIngress: { tag: "idle" } };
    const decoded = coerceTurnResult(raw);
    expect(decoded.original).toBe(raw);
    expect(decoded.lifecycleReceipt).toBe(lifecycleReceipt);
    expect(decoded.uiPatchReceipt).toBe(uiPatchReceipt);
    expect(decoded.status).toEqual({ tag: "idle" });
    for (const invalid of [[1, 2], "AQI=", { bytes: [1, 2] }]) {
      expect(() => coerceTurnResult({ ...raw, lifecycleReceipt: invalid })).toThrow("actor-lifecycle.receipt-bytes");
      expect(() => coerceTurnResult({ ...raw, uiPatchReceipt: invalid })).toThrow("actor-ui-patch.receipt-bytes");
    }
  });

  it("composes one nonempty WGPU surface through exact patch acknowledgement and terminal owner retirement", async () => {
    const { default: fixture } = await import("../../🧱️elements/🔌️PluginRuntime/🧪️tests/🧫️fixtures/⏱️lifecycle-scheduler.json");
    const { default: equal } = await import("fast-deep-equal");
    const { encodePackValue } = await import("@semio-tech/framework-os");
    const { OwnedResidentLedger } = await import("@semio-tech/value-ts/resident");
    const { ShardClient } = await import("@semio-tech/framework-actor/shard-client");
    const { DEFAULT_SHARD_BUDGET } = await import("@semio-tech/framework-actor/shard-runtime");
    const { encodeActorInstanceLifecycle } = await import("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🟦️.ts");
    const { encodeActorUiPatchReceipt } = await import("../../../../../../../🔨️modules/🎭️actor/📦️packages/🟦️typescript/🚪️lifetime/🩹️patch/🟦️.ts");


    const sent: string[] = [];
    const plain = { uiPatches: [], effects: [], nextWake: null, status: { tag: "idle" }, coldPairIngress: { tag: "idle" } };
    const node = { id: 0, key: "root", component: { type: "text", value: "owned", emphasize: null, dataAttributes: null }, layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, accessibility: { label: null, description: null, live: "off", shortcut: null, hidden: false }, bindings: [], menu: null, children: [] };
    let lifetime: { readonly activationGeneration: bigint; readonly instanceId: number; readonly guestLifetime: bigint } | null = null;
    const worker = {
      onmessage: null as ((event: { readonly data: unknown }) => void) | null,
      onerror: null as ((event: unknown) => void) | null,
      postMessage(raw: unknown) {
        const message = raw as { readonly kind: string; readonly requestId?: string; readonly events?: readonly { readonly kind: string; readonly payload?: unknown }[] };
        if (message.kind === "dispose") { sent.push("dispose"); return; }
        if (!message.requestId) return;
        let value: unknown = undefined;
        if (message.kind === "turn") {
          const first = message.events?.[0];
          if (first) sent.push(first.kind);
          if (first?.kind === "instance-open") {
            const payload = first.payload as { readonly instance: number; readonly activationGeneration: bigint; readonly requestSequence: number };
            lifetime = { activationGeneration: payload.activationGeneration, instanceId: payload.instance, guestLifetime: BigInt(fixture.guestLifetime) };
            value = {
              ...plain,
              lifecycleReceipt: encodeActorInstanceLifecycle({ kind: "captured", lifetime, requestSequence: payload.requestSequence }),
              uiPatchReceipt: encodeActorUiPatchReceipt({ lifetime, patchSequence: BigInt(fixture.uiAcknowledgement.patchSequence) }),
              uiPatches: [{ surface: { instance: payload.instance, surface: fixture.runtimeUiComposition.surface }, revision: 1n, baseRevision: 0n, ops: [{ tag: "upsert", val: { node: encodePackValue(node) } }, { tag: "set-root", val: 0n }] }],
            };
          } else if (first?.kind === "instance-close") {
            const payload = first.payload as { readonly requestSequence: number };
            value = { ...plain, lifecycleReceipt: encodeActorInstanceLifecycle({ kind: "accepted", lifetime: lifetime!, requestSequence: payload.requestSequence, closeGeneration: BigInt(fixture.closeGeneration) }) };
          } else if (first?.kind === "instance-lifecycle-ack") {
            const receipt = (first.payload as { readonly receipt: { readonly kind: string; readonly requestSequence: number } }).receipt;
            value = receipt.kind === "accepted" ? { ...plain, lifecycleReceipt: encodeActorInstanceLifecycle({ kind: "retired", lifetime: lifetime!, requestSequence: receipt.requestSequence, closeGeneration: BigInt(fixture.closeGeneration) }) } : plain;
          } else value = plain;
        }
        queueMicrotask(() => worker.onmessage?.({ data: { kind: "result", requestId: message.requestId, ok: true, value } }));
      },
      terminate() {},
    };
    const client = new ShardClient({ originalWorkStock: fixtureOriginalWorkStock(), residentLedger: new OwnedResidentLedger({ bytes: 1_048_576, slots: 4_096, owners: 4_096, control: { bytes: 65_536, slots: 256, owners: 256 } }), shardCount: 1, createWorker: () => worker });
    const actorId = "wgpu-owned-ui#1";
    await client.activate(actorId, "/fixture.js", [], DEFAULT_SHARD_BUDGET);
    const lifecycle = client.captureInstanceLifecycle(actorId, 1);
    const execute = <T>(work: () => Promise<T>): Promise<T> => work();
    const opened = coerceTurnResult(await lifecycle.open({ appId: "fixture", purpose: { tag: "ordinary" }, actor: "local", config: [], assets: [], capabilities: [], quotas: [] }, DEFAULT_SHARD_BUDGET));
    const route = new WgpuOwnedUiInstanceRoute(lifecycle);
    route.trackBodySurface(fixture.runtimeUiComposition.surface);
    await route.accept(opened, execute);
    expect(route.bodyRevision).toBe(1);
    const captured = lifecycle.pendingReceipt;
    if (!captured || captured.kind !== "captured") throw new Error("fixture captured receipt missing");
    await lifecycle.acknowledge(captured, DEFAULT_SHARD_BUDGET);
    expect(lifecycle.progress().kind).toBe("open");
    const projected = await route.project(fixture.runtimeUiComposition.surface);
    expect(projected?.node).toMatchObject({ key: "root", component: { type: "text", value: "owned" }, children: [] });
    expect(projected?.document).toMatchObject({ surface: fixture.runtimeUiComposition.surface, revision: 1, root: 0, nodes: [{ id: 0, key: "root" }] });
    expect(sent).toEqual(fixture.runtimeUiComposition.openEvents);
    expect(equal(sent, fixture.runtimeUiComposition.openEvents)).toBe(true);
    const beforeClose = sent.length;
    lifecycle.beginClose();
    await lifecycle.close(DEFAULT_SHARD_BUDGET);
    const accepted = lifecycle.pendingReceipt;
    if (!accepted || accepted.kind !== "accepted") throw new Error("fixture accepted receipt missing");
    await lifecycle.acknowledge(accepted, DEFAULT_SHARD_BUDGET);
    const retired = lifecycle.pendingReceipt;
    if (!retired || retired.kind !== "retired") throw new Error("fixture retired receipt missing");
    const witness = await route.retire();
    await lifecycle.acknowledge(retired, DEFAULT_SHARD_BUDGET, witness);
    lifecycle.dispose();
    expect(route.terminalIsEmpty).toBe(true);
    expect(lifecycle.progress().kind).toBe("complete");
    expect(sent.slice(beforeClose)).toEqual(fixture.runtimeUiComposition.closeEvents);
    expect(equal(sent.slice(beforeClose), fixture.runtimeUiComposition.closeEvents)).toBe(true);

    const cancelledActorId = "wgpu-owned-ui-cancelled#2";
    await client.activate(cancelledActorId, "/fixture.js", [], DEFAULT_SHARD_BUDGET);
    const cancelledLifecycle = client.captureInstanceLifecycle(cancelledActorId, 2);
    const cancelledOpen = coerceTurnResult(await cancelledLifecycle.open({ appId: "fixture", purpose: { tag: "ordinary" }, actor: "local", config: [], assets: [], capabilities: [], quotas: [] }, DEFAULT_SHARD_BUDGET));
    const cancelledRoute = new WgpuOwnedUiInstanceRoute(cancelledLifecycle);
    await cancelledRoute.accept(cancelledOpen, execute);
    expect(cancelledRoute.bodyRevision).toBe(0);
    expect(cancelledLifecycle.pendingReceipt?.kind).toBe("captured");
    await retireWgpuOwnedUiInstanceLifecycle(cancelledLifecycle, cancelledRoute, execute);
    expect(cancelledLifecycle.progress().kind).toBe("complete");
    expect(cancelledRoute.terminalIsEmpty).toBe(true);
    client.disposeAll();
  });
});

describe("framework renderer wgpu pack integer carriers", () => {
  it("projects lossless pack integer carriers and WIT bigint revisions off the retained-window patch boundary", async () => {
    const { encodePackValue, packUInt } = await import("@semio-tech/framework-os");
    const node = { id: packUInt(7n), key: "leaf-7", component: { type: "text", value: "a" }, children: [packUInt(9n)] };
    const first = reconcileRetainedWindowPatch(null, { revision: 1n as unknown as number, baseRevision: 0n as unknown as number, ops: [{ tag: "replace", val: { path: [], node: Array.from(encodePackValue(node)) } }] });
    expect(first.desynced).toBe(false);
    expect(first.surface).toEqual({ revision: 1, node: { id: 7, key: "leaf-7", component: { type: "text", value: "a" }, children: [9] } });
    const second = reconcileRetainedWindowPatch(first.surface, { revision: 2n as unknown as number, baseRevision: 1n as unknown as number, ops: [{ tag: "replace", val: { path: [], node: Array.from(encodePackValue({ ...node, key: "leaf-7b" })) } }] });
    expect(second.desynced).toBe(false);
    expect((second.surface?.node as { key: string }).key).toBe("leaf-7b");
  });

  it("rejects a pack integer no JSON number represents exactly instead of rounding it", async () => {
    const { encodePackValue, packUInt } = await import("@semio-tech/framework-os");
    const ops = [{ tag: "replace", val: { path: [], node: Array.from(encodePackValue({ id: packUInt(2n ** 60n) })) } }];
    expect(() => reconcileRetainedWindowPatch(null, { revision: 1n as unknown as number, baseRevision: 0n as unknown as number, ops })).toThrow(/\$\.id/u);
    expect(() => reconcileRetainedWindowPatch(null, { revision: 2n ** 60n as unknown as number, baseRevision: 0n as unknown as number, ops: [] })).toThrow(/uiPatch\.revision/u);
  });

  it("projects every pack payload of an Invocation reply frame, matching an independent JSON.parse oracle", async () => {
    const { encodePackValue, packUInt } = await import("@semio-tech/framework-os");
    const output = { revision: packUInt(9007199254740991n), label: "done" };
    const diagnostics = [{ severity: "info", code: packUInt(3n) }];
    const decoded = decodeInvocationPayloads({
      output: Array.from(encodePackValue(output)),
      diagnostics: Array.from(encodePackValue(diagnostics)),
      ui_scope: Array.from(encodePackValue({ surfaces: [packUInt(1n)] })),
      history_patch: Array.from(encodePackValue({ revision: packUInt(2n) })),
      mutations: Array.from(encodePackValue([])),
      inverse_group: Array.from(encodePackValue({ invocationId: "", mutations: [], inverseMutations: [] })),
    });
    expect(decoded.output).toEqual(JSON.parse('{"revision":9007199254740991,"label":"done"}'));
    expect(decoded.diagnostics).toEqual(JSON.parse('[{"severity":"info","code":3}]'));
    expect(decoded.uiScope).toEqual(JSON.parse('{"surfaces":[1]}'));
    expect(decoded.historyPatch).toEqual(JSON.parse('{"revision":2}'));
    expect(decoded.mutations).toEqual([]);
    expect(decoded.inverseGroup).toEqual({ invocationId: "", mutations: [], inverseMutations: [] });
    expect(JSON.stringify(decoded.output)).not.toContain("kind");
  });
});

describe("framework renderer wgpu generated worker", () => {
  it("activates only the current no-follow package through both independent TypeScript compilers", () => {
    const taxonomy = loadTaxonomy(), contract = taxonomy.generatorContracts["wgpu-frame-worker"]!;
    const directory = dirname(fileURLToPath(import.meta.url));
    const source = readFileSync(join(directory, "../../../../../../🦑️repo/🔨️modules/📚️library/🧹️normalization/🛫️embedded-roots/🟦️.ts"), "utf8");
    const definition = source.match(/^(?:export )?function packageGeneratorActivated\([\s\S]*?^\}/mu)![0].replace(/^export /u, "");
    const catalogBytes = readFileSync(join(directory, "../../🎯️targets/🧊️wgpu/🪪️package-catalog.json"), "utf8");
    const catalog = parseCanonicalWgpuPackageCatalog(catalogBytes, contract.packageGeneration!.catalogSha256, contract.packageGeneration!.browserProfile, taxonomy);
    const manifest = `${catalog.ownerPath}/${catalog.packageRelativePath}/Cargo.toml`;
    for (const compile of [
      (code: string) => bunOracle<string>('return new Bun.Transpiler({ loader: "ts" }).transformSync(input);', code),
      (code: string) => ts.transpileModule(code, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText,
    ]) {
      const compiled = compile(definition);
      for (const scenario of browserAuthorityFixture.activationCases) {
        const visited: string[] = [];
        const support = {
          assertLexicalInputOutsideOpaque: (_root: string, path: string) => path,
          lstatOrNull: (path: string) => {
            visited.push(path);
            const kind = path === contract.packageGeneration!.catalogPath ? scenario.catalog : path === manifest ? scenario.manifest : "absent";
            return kind === "absent" ? null : { isFile: () => kind === "file", isSymbolicLink: () => kind === "symlink" };
          },
          readFileSync: () => catalogBytes,
          parseCanonicalWgpuPackageCatalog,
          parseSemanticPackageBrowserProfile,
        };
        const activate = new Function(...Object.keys(support), `${compiled}\nreturn packageGeneratorActivated;`)(...Object.values(support));
        let observed = false;
        try { observed = activate(".", [], contract, { discoverySchema: taxonomy }, []); } catch {}
        expect(observed, scenario.id).toBe(scenario.expected);
        expect(visited.every((path) => path === contract.packageGeneration!.catalogPath || path === manifest), scenario.id).toBe(true);
      }
    }
  }, 15_000);

  it("validates the current package catalog with Ajv and independent WebCrypto integrity vectors", async () => {
    const taxonomy = loadTaxonomy(), generation = taxonomy.generatorContracts["wgpu-frame-worker"]!.packageGeneration!;
    const bytes = readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../../🎯️targets/🧊️wgpu/🪪️package-catalog.json"), "utf8");
    const catalogExport = semioSchemaAjvV1({ strict: true, allErrors: true }).addSchema(rendererSchema)
      .getSchema(`${rendererSchema.$id}#/$defs/RendererPackageCatalogV1`)!;
    expect(catalogExport(JSON.parse(bytes)), JSON.stringify(catalogExport.errors)).toBe(true);
    for (const scenario of browserAuthorityFixture.catalogCases) {
      const content = bytes + scenario.suffix;
      const digest = Buffer.from(await crypto.subtle.digest("SHA-256", Buffer.from(content))).toString("hex");
      expect(digest === generation.catalogSha256, scenario.id).toBe(scenario.expected);
      if (scenario.expected) expect(parseCanonicalWgpuPackageCatalog(content, generation.catalogSha256, generation.browserProfile, taxonomy).artifacts).toHaveLength(4);
      else expect(() => parseCanonicalWgpuPackageCatalog(content, generation.catalogSha256, generation.browserProfile, taxonomy)).toThrow(/digest drift/);
    }
    const changed = JSON.parse(bytes);
    changed.artifacts[0].targetRelativePath = "⌨️native-entrypoint/🦀️.rs";
    const changedBytes = JSON.stringify(changed), digest = createHash("sha256").update(changedBytes).digest("hex");
    expect(() => parseCanonicalWgpuPackageCatalog(changedBytes, digest, generation.browserProfile, taxonomy)).toThrow(/target drift/);
  });

  it("validates explicit browser entry identities against neutral vectors and independent Ajv/emoji parsing", () => {
    const validate = semioSchemaAjvV1({ strict: true, allErrors: true }).addSchema(rendererSchema)
      .getSchema(`${rendererSchema.$id}#/$defs/RendererPackageCatalogBrowserEntries`)!;
    const template = loadTaxonomy().generatorContracts["wgpu-frame-worker"]!.packageGeneration!.browserProfile;
    for (const scenario of browserAuthorityFixture.cases) {
      const entries = structuredClone(browserAuthorityFixture.entries) as Record<string, unknown>[];
      for (const change of scenario.changes) {
        if (change.value === null) delete entries[change.entry]![change.field];
        else entries[change.entry]![change.field] = change.value;
      }
      const identities = entries.map((entry) => {
        const directory = String(entry.sourceRelativePath).split("/")[0]!;
        const matches = [...directory.matchAll(emojiRegex())];
        return { directory, matches, emoji: matches[0]?.[0].replaceAll("\uFE0F", "") };
      });
      const oracle = Boolean(validate(entries)) && entries.every((entry, index) => {
        const identity = identities[index]!;
        return identity.matches.length === 1 && identity.matches[0]!.index === 0 && !["📁", "📂", "📄"].includes(identity.emoji!) && identity.directory.replace(emojiRegex(), "").replaceAll("\uFE0F", "") === entry.id && entry.sourceRelativePath === `${identity.directory}/🟦️.ts` && entry.outputRelativePath === `${identity.directory}/🤖️generated/🟨️.js` && entry.id === ["frame-worker", "browser-boot", "renderer-boot", "plugin-store-worker"][index] && entry.inclusion === "ignored";
      }) && new Set(identities.map((entry) => entry.emoji)).size === entries.length;
      expect(oracle, scenario.id).toBe(scenario.expected);
      const profile = { ...template, ownerPath: "🧊️fixture", entries, sourceModulePaths: [...new Set([...template.sourceModulePaths, ...entries.map((entry) => `🧊️fixture/${entry.sourceRelativePath}`)])].sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right))) };
      if (scenario.expected) expect(() => parseSemanticPackageBrowserProfile(profile, loadTaxonomy().pathEmojiPolicy.genericEmojiIdentities), scenario.id).not.toThrow();
      else expect(() => parseSemanticPackageBrowserProfile(profile, loadTaxonomy().pathEmojiPolicy.genericEmojiIdentities), scenario.id).toThrow();
    }
  });

  it("owns the browser accessibility import in the neutral package authority", () => {
    const profile = loadTaxonomy().generatorContracts["wgpu-frame-worker"]!.packageGeneration!.browserProfile;
    for (const scenario of browserAuthorityFixture.browserImports) {
      const path = join(dirname(fileURLToPath(import.meta.url)), "../../🎯️targets/🧊️wgpu", scenario.source);
      const source = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
      const declaration = source.statements.find((node) => ts.isImportDeclaration(node) && ts.isStringLiteral(node.moduleSpecifier) && node.moduleSpecifier.text === scenario.module);
      expect(declaration?.getText(source)).toContain(scenario.binding);
      expect(profile.sourceModulePaths).toContain(`${profile.ownerPath}/${scenario.target}`);
    }
  });

  it("owns every static relative browser runtime import in the neutral package authority", () => {
    const profile = loadTaxonomy().generatorContracts["wgpu-frame-worker"]!.packageGeneration!.browserProfile;
    const root = findWorkspaceRoot(dirname(fileURLToPath(import.meta.url)));
    for (const path of profile.sourceModulePaths) {
      if (!/\.(ts|mjs)$/u.test(path)) continue;
      const emitted = ts.transpileModule(readFileSync(join(root, path), "utf8"), { compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext } }).outputText;
      const source = ts.createSourceFile(path, emitted, ts.ScriptTarget.Latest, true);
      for (const declaration of source.statements) {
        if (!(ts.isImportDeclaration(declaration) || ts.isExportDeclaration(declaration)) || !declaration.moduleSpecifier || !ts.isStringLiteral(declaration.moduleSpecifier) || !declaration.moduleSpecifier.text.startsWith(".")) continue;
        const target = relative(root, resolve(root, dirname(path), declaration.moduleSpecifier.text)).replaceAll("\\", "/");
          expect(profile.sourceModulePaths, `${path} imports ${target}`).toContain(target);
      }
    }
    }, 30_000);

  it("fails closed unless the renderer uses the repository-pinned Bun runtime", () => {
    const actual = bunOracle<{ version: string; accepted: string }>("const { assertPinnedBunVersion } = await import(input); return { version: Bun.version, accepted: assertPinnedBunVersion() };", browserBuildModule);
    expect(actual.accepted).toBe(actual.version);
    expect(() => assertPinnedBunVersion("0.0.0")).toThrow(/requires Bun/);
  });

  it("builds every browser entry from the complete reviewed module set", () => {
    const root = findWorkspaceRoot(dirname(fileURLToPath(import.meta.url)));
    const projection = new URL("../../🎯️targets/🧊️wgpu/📽️projection/🟦️.ts", import.meta.url).href;
    const nodes = bunOracle<{ path: string; inclusion: string }[]>(
      "const { loadWgpuPackageTaxonomy, renderWgpuBrowserBundles } = await import(input.module); const taxonomy = loadWgpuPackageTaxonomy(input.root); const profile = taxonomy.generatorContracts['wgpu-frame-worker'].packageGeneration.browserProfile; const result = await renderWgpuBrowserBundles(input.root, profile, { taxonomy }); return result.nodes.map(({ path, inclusion }) => ({ path, inclusion }));",
      { module: projection, root },
    );
    const owner = loadTaxonomy().generatorContracts["wgpu-frame-worker"]!.packageGeneration!.browserProfile.ownerPath;
    expect(nodes).toHaveLength(browserAuthorityFixture.entries.length);
    expect(nodes).toEqual(expect.arrayContaining(browserAuthorityFixture.entries.map((entry) => ({
      path: `${owner}/${entry.outputRelativePath}`,
      inclusion: entry.inclusion,
    }))));
  }, 30_000);

  it("renders identical bytes twice with matching independent SHA-256 implementations", async () => {
    const bundleRoot = join(dirname(fileURLToPath(import.meta.url)), "../../🎯️targets/🧊️wgpu/📦️packages/🦀️rust");
    const [first, second] = bunOracle<[{ path: string; content: string }, { path: string; content: string }]>("const { renderFrameWorker } = await import(input.module); return [await renderFrameWorker(input.bundleRoot), await renderFrameWorker(input.bundleRoot)];", { module: frameWorkerModule, bundleRoot });
    const subtle = Buffer.from(await crypto.subtle.digest("SHA-256", Buffer.from(first.content))).toString("hex");
    expect(second).toEqual(first);
    expect(createHash("sha256").update(first.content).digest("hex")).toBe(subtle);
  }, 30_000);

  it("renders byte-identical worker bytes from unrelated working directories and renderer environments, because the generate target runs in the package directory while the dev lane checks from the repository root", async () => {
    const bundleRoot = join(dirname(fileURLToPath(import.meta.url)), "../../🎯️targets/🧊️wgpu/📦️packages/🦀️rust");
    const workspaceRoot = findWorkspaceRoot(dirname(fileURLToPath(import.meta.url)));
    const contexts: readonly { readonly cwd: string; readonly env: Record<string, string> }[] = [
      { cwd: workspaceRoot, env: {} },
      { cwd: bundleRoot, env: { SEMIO_RENDERER: "wgpu", S_OS_PORT: "6118", CARGO_TARGET_DIR: join(workspaceRoot, "target-cross-context-probe") } },
      { cwd: dirname(workspaceRoot), env: { SEMIO_RENDERER: "react", S_OS_PORT: "6018", NODE_ENV: "production" } },
    ];
    const callerCwd = process.cwd();
    const renders: string[] = [];
    for (const context of contexts) {
      const rendered = bunOracle<{ content: string; cwd: string }>("const { renderFrameWorker } = await import(input.module); const rendered = await renderFrameWorker(input.bundleRoot); return { content: rendered.content, cwd: process.cwd() };", { module: frameWorkerModule, bundleRoot }, { cwd: context.cwd, env: { ...context.env, SEMIO_WORKSPACE_ROOT: workspaceRoot } });
      renders.push(rendered.content);
      expect(rendered.cwd).toBe(context.cwd);
    }
    expect(process.cwd()).toBe(callerCwd);
    for (const render of renders) expect(createHash("sha256").update(render).digest("hex")).toBe(createHash("sha256").update(renders[0]!).digest("hex"));
    expect(renders[0]).not.toMatch(/[0-9a-f]{64}/u);
  }, 30_000);

  it("aligns digest-verified devcontainer and native Bun provisioning with the packageManager pin", () => {
    const repoRoot = findWorkspaceRoot(dirname(fileURLToPath(import.meta.url)));
    const dockerfile = readFileSync(join(repoRoot, ".devcontainer/Dockerfile"), "utf8");
    const packageManager = JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")).packageManager;
    const pinnedVersion = /^bun@(\d+\.\d+\.\d+)$/u.exec(packageManager)?.[1];
    const configuration = ts.parseConfigFileTextToJson("devcontainer.json", readFileSync(join(repoRoot, ".devcontainer/devcontainer.json"), "utf8"));
    const nativeBootstrapPath = join(repoRoot, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh");
    const nativeBootstrap = readFileSync(nativeBootstrapPath, "utf8");
    const bunVersion = bunOracle<string>("return Bun.version;");
    expect(pinnedVersion).toBe(bunVersion);
    expect(dockerfile).not.toContain("BUN_VERSION");
    expect(configuration.error).toBeUndefined();
    expect(configuration.config.postCreateCommand).toEqual(["bash", relative(repoRoot, nativeBootstrapPath).replaceAll("\\", "/"), "setup"]);
    expect(JSON.parse(readFileSync(join(repoRoot, "📋️project.json"), "utf8")).targets.setup.dependsOn).toContain("deps-js-all");
    expect(dockerfile).not.toContain("bun.sh/install");
    expect(nativeBootstrap).not.toContain("install_pinned_bun");
    expect(nativeBootstrap).not.toContain("bun.sh/install");
    expect(nativeBootstrap).not.toContain(bunVersion);
    if (process.platform !== "win32") {
      execFileSync("bash", ["-n", nativeBootstrapPath]);
    }
  });

  it("decodeAstralEscapes matches JSON.parse (an independent, spec-compliant \\uXXXX decoder) on every well-formed surrogate pair, and is a no-op on plain ASCII/BMP text", () => {
    const cases = ["\\uD83E\\uDDF0️framework/\\uD83D\\uDD28️modules/\\uD83D\\uDDBC️assets", "no escapes here", "café — 日本語 — é", "\\uD83C\\uDF31️metabolism/\\uD83C\\uDFA8️representation"];
    for (const input of cases) {
      const viaOracle = JSON.parse(`"${input}"`) as string;
      expect(decodeAstralEscapes(input)).toBe(viaOracle);
    }
  });

  it("settleFailedInstanceOpen runs the instance cleanup and still rejects with the ORIGINAL open fault, even when the cleanup itself throws — the masking that turned every guest first-step trap into create_app promise failed: wgpu-ui.native-owner-required", async () => {
    const opened = new Error("shard 0 worker fault [handler/first-step] interactive-job.catalog-authority");
    const ran: string[] = [];
    await expect(settleFailedInstanceOpen(opened, async () => void ran.push("clean"))).rejects.toBe(opened);
    await expect(
      settleFailedInstanceOpen(opened, async () => {
        ran.push("threw");
        throw new Error("wgpu-ui.native-owner-required");
      }),
    ).rejects.toBe(opened);
    expect(ran).toEqual(["clean", "threw"]);
  });

  it("hands the shell its injected boot plan in dependency order", () => {
    const catalog: PluginCatalog = {
      plugins: bootSelectionFixture.catalog.plugins.map((entry) => ({ ...entry, wasmOut: `${entry.pluginId}.wasm`, role: "plugin", contributes: [], consumes: [] })),
      extensions: [],
      hosts: [],
      playgrounds: bootSelectionFixture.catalog.playgrounds,
      moduleUrl: (pluginId) => `${pluginId}.wasm`,
      extensionModuleUrl: (pluginId) => `${pluginId}.wasm`,
    };
    const fixtureCase = bootSelectionFixture.cases.find((entry) => entry.id === "dependency-sorts-first")!;
    const declaration = catalog.playgrounds.find(entry => entry.variant === fixtureCase.variant)!;
    const boot = resolvePlaygroundBoot(catalog, fixtureCase.variant);
    const ids = boot.plugins.map((entry) => entry.pluginId);
    const dependency = catalog.plugins.find(entry => entry.pluginId === declaration.pluginId)!.dependsOn![0]!;
    expect(ids).toContain(declaration.pluginId);
    expect(ids).toContain(dependency);
    expect(ids.indexOf(dependency)).toBeLessThan(ids.indexOf(declaration.pluginId));
    expect(ids[0]).not.toBe(declaration.pluginId);
    expect(fixtureCase.programs.map((program) => program.pluginId)).toEqual(ids);
    expect(fixtureCase.expected?.appId).toBe(boot.defaultAppId);
  });

  it("resolves injected artifact activation with an independent Map oracle", () => {
    const owners = new Map(activationFixture.rows.map(row => [row[0], row[1]]));
    expect(owners.size).toBe(activationFixture.rows.length);
    expect(new Set(owners.values()).size).toBeGreaterThan(1);
    expect(owners.get(activationFixture.relay.artifactRef.split("@")[0]!)).toBe(activationFixture.relay.expectedOwner);
    expect(owners.get("no.such.kind")).toBeUndefined();
  });

  it("renders an astral-emoji-bearing browser entry (🟦️.ts, which references the \"🎞️frame-worker.js\" filename by URL) with the emoji as literal UTF-8, not Bun's astral \\uXXXX surrogate-pair escapes — otherwise the reference scanner cannot see or rewrite it", async () => {
    const bundleRoot = dirname(fileURLToPath(import.meta.url));
    const content = bunOracle<string>("const { renderBrowserEntry } = await import(input.module); return await renderBrowserEntry(input.entry);", { module: browserBuildModule, entry: join(bundleRoot, "../../🎯️targets/🧊️wgpu/🚀️browser-boot/🟦️.ts") });
    expect(content).toContain("🎞️frame-worker.js");
    expect(content).not.toMatch(/\\u[Dd][89abAB][0-9a-fA-F]{2}\\u[Dd][c-fC-F][0-9a-fA-F]{2}/);
  }, 30_000);
});
