/** 🔗️ Artifact route codec, live transaction ownership, targeted dispatch and cooperative cancellation laws. */
// #region 🧲️Header
// 🎨️ framework/products/os/modules/renderer/engine/elements/AgentBridge/🚏️artifact-routes.test.ts
/** 🚏️ AgentBridge artifact routes: the shell channel payload codec, the app command answer, the live artifact route and the artifact-bytes route of a live editor instance. */
// #endregion 🧲️Header

// #region 🔌️Adapters
import { resolve } from "node:path";
import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";
import { type AgentBridgeConfig, useAgentBridge } from "../../🟦️.tsx";
import { decodeShellToGateway, encodeGatewayToShell, type ShellToGateway } from "@semio-tech/framework/mcp/bridge";
import { answerAgentAppCommand, NO_ARTIFACT_ROUTE_MESSAGE } from "../../🟢️shared/🟦️.tsx";
import { shellAppFault } from "@semio-tech/framework/mcp/channel";
import { decodeChannelBase64, decodeShellAppCommand, encodeChannelBase64, shellAppFrameToJson, type ShellAppFrameV1 } from "@semio-tech/framework/mcp/channel";
import { channelAppPayloadsFixtureUrl } from "@semio-tech/framework-os-mcp/testing/fixtures";
import Ajv from "ajv";
import type { ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import { createAgentArtifactRouteV1, decodeAgentDeferredPlanV1 } from "../../../🏛️ShellHost/🌉️agent-artifact-route/🟦️.ts";
// #endregion 🔌️Adapters

//#region 🔖️LiveArtifactRoute
/** 🧪️ Ticket `26/09/18` slice LB1: the LIVE artifact route — the seam that makes an MCP client's
 * `action_invoke`/`history_undo`/`transaction_*` execute in THIS shell instead of in the gateway's
 * own headless interpreter. Two banks, one fixture file: these laws read the same
 * `🐚️channel/🧫️fixtures/🗿️app-payloads.json` the Rust side's own tests assert against, so a drift in
 * either codec is red here AND there, never a dropped mutation at runtime. */
const appPayloadFixtures = JSON.parse(readFileSync(channelAppPayloadsFixtureUrl, "utf8")) as readonly {
  readonly direction: "gateway_to_shell" | "shell_to_gateway";
  readonly kind: string;
  readonly payload: Record<string, unknown>;
}[];

const appPayload = (kind: string): Record<string, unknown> => {
  const row = appPayloadFixtures.find((entry) => entry.kind === kind);
  if (!row) throw new Error(`fixture \`${kind}\` exists`);
  return row.payload;
};

const appPayloadBytes = (kind: string): Uint8Array => new TextEncoder().encode(JSON.stringify(appPayload(kind)));

describe("shell channel payload codec", () => {
  it("round-trips base64 at every length class and refuses malformed text", () => {
    for (let length = 0; length <= 64; length += 1) {
      const bytes = Uint8Array.from({ length }, (_unused, index) => (index * 7) % 251);
      expect(Array.from(decodeChannelBase64(encodeChannelBase64(bytes)) ?? [])).toEqual(Array.from(bytes));
    }
    expect(decodeChannelBase64("AQI")).toBeNull();
    expect(decodeChannelBase64("A===")).toBeNull();
    expect(decodeChannelBase64("AQ=D")).toBeNull();
    expect(decodeChannelBase64("AQ!D")).toBeNull();
  });

  it("decodes every gateway→shell command in the shared fixture", () => {
    expect(decodeShellAppCommand(appPayloadBytes("readHistory"))).toEqual({ kind: "readHistory" });
    expect(decodeShellAppCommand(appPayloadBytes("frameworkHistory"))).toEqual({ kind: "frameworkHistory", action: { kind: "createAlternative", name: "Study" } });
    expect(decodeShellAppCommand(appPayloadBytes("frameworkCheckpoint"))).toEqual({ kind: "frameworkHistory", action: { kind: "commitCheckpoint", message: "Review α" } });
    expect(() => decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({version: 1, kind: "frameworkHistory", action: {kind: "unknown"}})))).toThrow();
    expect(decodeShellAppCommand(appPayloadBytes("readArtifact"))).toEqual({ kind: "readArtifact" });
    for (const kind of ["readViewState", "readConfigState", "readDraftState", "readWindowConfigState"] as const) expect(decodeShellAppCommand(appPayloadBytes(kind))).toEqual({ kind });
    expect(decodeShellAppCommand(appPayloadBytes("viewRun"))).toEqual({ kind: "viewRun", capabilityId: "framework.setCamera", input: { zoom: 2 } });
    expect(decodeShellAppCommand(appPayloadBytes("pureCommand"))).toEqual({ kind: "pureCommand", capabilityId: "note.note.appendParagraph", input: { text: "hello" } });
    const prepare = decodeShellAppCommand(appPayloadBytes("transactionPrepare"));
    expect(prepare.kind).toBe("transactionPrepare");
    expect(prepare.kind === "transactionPrepare" && Array.from(prepare.ops.document[0]!)).toEqual([1, 2, 3]);
    expect(prepare.kind === "transactionPrepare" && prepare.origin).toEqual({ kind: "agent", principal: "agent:local", invocationId: "inv_1" });
    expect(decodeShellAppCommand(appPayloadBytes("transactionCommit"))).toEqual({ kind: "transactionCommit", txnId: "txn_1" });
    expect(decodeShellAppCommand(appPayloadBytes("transactionRollback"))).toEqual({ kind: "transactionRollback", txnId: "txn_1" });
    expect(decodeShellAppCommand(appPayloadBytes("transactionUndo"))).toEqual({ kind: "transactionUndo", groupId: "edit_7" });
    expect(decodeShellAppCommand(appPayloadBytes("transactionRedo"))).toEqual({ kind: "transactionRedo", groupId: "edit_7" });
    const exported = decodeShellAppCommand(appPayloadBytes("exportMedia"));
    expect(exported.kind === "exportMedia" && Array.from(exported.document)).toEqual([1, 2, 3, 4]);
  });

  it("refuses an unimplemented document witness instead of discarding it", () => {
    for (const witness of [null, {version: 1, lifetime: {activationGeneration: "1", instanceId: 7, guestLifetime: "2"}, incarnation: "0"}]) {
      const request = new TextEncoder().encode(JSON.stringify({version: 1, kind: "pureCommand", capabilityId: "note.note.appendParagraph", input: {}, expectedDocumentWitness: witness}));
      expect(() => decodeShellAppCommand(request)).toThrow(/witness admission is not wired/i);
    }
  });

  it("encodes every shell→gateway frame back to the shared fixture, byte for byte", () => {
    const frames: readonly ShellAppFrameV1[] = [
      { kind: "historySnapshot", artifactId: "note-1", headEditId: "edit_7", cursor: "7" },
      { kind: "emit", ops: { document: [Uint8Array.from([1, 2, 3])], config: [], draft: [] }, warnings: [] },
      { kind: "transactionPrepared", txnId: "txn_1" },
      { kind: "transactionCommitted", txnId: "txn_1", editId: "edit_8" },
      { kind: "transactionRolledBack", txnId: "txn_1" },
      { kind: "transactionUndone", groupId: "edit_8" },
      { kind: "transactionRedone", groupId: "edit_8" },
      { kind: "artifact", pack: Uint8Array.from([1, 2, 3, 4]), spr: Uint8Array.from([5, 6]) },
      { kind: "exported", port: "pdf", descriptor: Uint8Array.from([1]), data: Uint8Array.from([2, 3]) },
      { kind: "error", code: "app.command.rejected", message: "the document is read-only for this actor" },
      { kind: "state", state: { activeModeId: "edit" } },
    ];
    for (const frame of frames) expect(shellAppFrameToJson(frame)).toEqual(appPayload(frame.kind));
    expect(frames.length).toBe(appPayloadFixtures.filter((row) => row.direction === "shell_to_gateway").length);
  });

  it("refuses a payload from another codec version and an unknown kind, by name", () => {
    const future = new TextEncoder().encode(JSON.stringify({ ...appPayload("transactionCommit"), version: 99 }));
    expect(() => decodeShellAppCommand(future)).toThrow(/99/);
    const unknown = new TextEncoder().encode(JSON.stringify({ ...appPayload("transactionCommit"), kind: "teleport" }));
    expect(() => decodeShellAppCommand(unknown)).toThrow(/teleport/);
  });
});

describe("answerAgentAppCommand", () => {
  it("matches the native shell's language-neutral missing-route refusal", async () => {
    const fixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "../🧫️fixtures/🗿️app-command-refusal/🔣️.json"), "utf8"));
    const request = { seq: BigInt(fixture.request.seq), instanceId: fixture.request.instanceId, command: decodeShellAppCommand(new TextEncoder().encode(JSON.stringify(fixture.request.command))) };
    const answer = await answerAgentAppCommand(request, undefined);
    expect(answer.variant === "appFrames" && answer.inReplyTo).toBe(request.seq);
    expect(answer.variant === "appFrames" && answer.instanceId).toBe(request.instanceId);
    expect(answer.variant === "appFrames" && JSON.parse(new TextDecoder().decode(answer.frames[0]!))).toEqual(fixture.response);
  });

  it("refuses immediately when no host mounted an artifact route, instead of going silent", async () => {
    const answer = await answerAgentAppCommand({ seq: 7n, instanceId: "inst-1", command: { kind: "readHistory" } }, undefined);
    expect(answer.variant).toBe("appFrames");
    expect(answer.variant === "appFrames" && answer.inReplyTo).toBe(7n);
    expect(answer.variant === "appFrames" && answer.instanceId).toBe("inst-1");
    const decoded = JSON.parse(new TextDecoder().decode((answer as { frames: Uint8Array[] }).frames[0]!)) as Record<string, unknown>;
    expect(decoded.kind).toBe("error");
    expect(decoded.code).toBe("plugin.unavailable");
    expect(String(decoded.message)).toBe(NO_ARTIFACT_ROUTE_MESSAGE);
  });

  it("turns a throwing host handler into a named error frame on the same correlation id", async () => {
    const answer = await answerAgentAppCommand({ seq: 9n, instanceId: "inst-2", command: { kind: "transactionCommit", txnId: "txn_1" } }, () => {
      throw new Error("the active window rejected the dispatch");
    });
    expect(answer.variant === "appFrames" && answer.inReplyTo).toBe(9n);
    const decoded = JSON.parse(new TextDecoder().decode((answer as { frames: Uint8Array[] }).frames[0]!)) as Record<string, unknown>;
    expect(decoded.code).toBe("channel.not-wired");
    expect(decoded.message).toBe("the active window rejected the dispatch");
  });
});

describe("useAgentBridge live artifact route", () => {
  it("declares relayAppCommands only with a handler, publishes its instance census, and answers an inbound appCommand", async () => {
    const { renderHook, act } = await import("@testing-library/react");
    const sent: ShellToGateway[] = [];
    let live: { onopen: (() => void) | null; onmessage: ((event: { data: ArrayBuffer }) => void) | null } | null = null;
    class Socket {
      static OPEN = 1;
      readyState = 1;
      onopen: (() => void) | null = null;
      onmessage: ((event: { data: ArrayBuffer }) => void) | null = null;
      onerror: (() => void) | null = null;
      onclose: (() => void) | null = null;
      binaryType = "arraybuffer";
      constructor() {
        live = this as unknown as { onopen: (() => void) | null; onmessage: ((event: { data: ArrayBuffer }) => void) | null };
      }
      send(bytes: Uint8Array): void {
        sent.push(decodeShellToGateway(bytes));
      }
      close(): void {}
    }
    vi.stubGlobal("WebSocket", Socket);
    const config: AgentBridgeConfig = { url: "ws://127.0.0.1:6300/bridge", admissionProof: "session.v1.route.proof" };
    const instances = [{ pluginId: "note", appId: "note", instanceId: "inst-1", artifactRef: "note-1", windowIds: ["note-composite"] }];
    const seen: string[] = [];
    const hook = renderHook(() =>
      useAgentBridge({
        config,
        instances,
        onAppCommand: (request) => {
          seen.push(`${request.instanceId}:${request.command.kind}`);
          return [{ kind: "transactionCommitted", txnId: "txn_1", editId: "edit_8" }];
        },
      }),
    );
    try {
      act(() => live?.onopen?.());
      const hello = sent.find((frame) => frame.variant === "hello");
      expect(hello?.variant === "hello" && hello.flags.relayAppCommands).toBe(true);

      const welcome = encodeGatewayToShell({ variant: "welcome", bridgeVersion: 1, connection: "conn_1", principal: "agent:local" });
      act(() => live?.onmessage?.({ data: welcome.buffer.slice(welcome.byteOffset, welcome.byteOffset + welcome.byteLength) as ArrayBuffer }));
      const census = sent.find((frame) => frame.variant === "instances");
      expect(census?.variant === "instances" && census.entries).toEqual(instances);

      const command = encodeGatewayToShell({ variant: "appCommand", seq: 11n, instanceId: "inst-1", command: appPayloadBytes("transactionCommit") });
      await act(async () => {
        live?.onmessage?.({ data: command.buffer.slice(command.byteOffset, command.byteOffset + command.byteLength) as ArrayBuffer });
        await Promise.resolve();
        await Promise.resolve();
      });
      expect(seen).toEqual(["inst-1:transactionCommit"]);
      const reply = sent.find((frame) => frame.variant === "appFrames");
      expect(reply?.variant === "appFrames" && reply.inReplyTo).toBe(11n);
      const decoded = JSON.parse(new TextDecoder().decode((reply as { frames: Uint8Array[] }).frames[0]!)) as Record<string, unknown>;
      expect(decoded).toEqual(appPayload("transactionCommitted"));
    } finally {
      hook.unmount();
      vi.unstubAllGlobals();
    }
  });

  it("does not claim the relay when no handler is mounted, so the gateway keeps its headless workspace", async () => {
    const { renderHook, act } = await import("@testing-library/react");
    const sent: ShellToGateway[] = [];
    let live: { onopen: (() => void) | null } | null = null;
    class Socket {
      static OPEN = 1;
      readyState = 1;
      onopen: (() => void) | null = null;
      onmessage: ((event: { data: ArrayBuffer }) => void) | null = null;
      onerror: (() => void) | null = null;
      onclose: (() => void) | null = null;
      binaryType = "arraybuffer";
      constructor() {
        live = this as unknown as { onopen: (() => void) | null };
      }
      send(bytes: Uint8Array): void {
        sent.push(decodeShellToGateway(bytes));
      }
      close(): void {}
    }
    vi.stubGlobal("WebSocket", Socket);
    const hook = renderHook(() => useAgentBridge({ config: { url: "ws://127.0.0.1:6300/bridge", admissionProof: "session.v1.norelay.proof" } }));
    try {
      act(() => live?.onopen?.());
      const hello = sent.find((frame) => frame.variant === "hello");
      expect(hello?.variant === "hello" && hello.flags.relayAppCommands).toBe(false);
    } finally {
      hook.unmount();
      vi.unstubAllGlobals();
    }
  });
});
//#endregion 🔖️LiveArtifactRoute

//#region 🔖️ArtifactBytesRoute
/** 🧪️ Slice LB1 §11: an agent's `ReadArtifact`/`ExportMedia` against a live editor instance. The
 * host handler is the seam `🏛️ShellHost` fills from the plugin handle's own `readAppDocumentPack`;
 * these laws pin BOTH outcomes the route promises — real bytes for a plugin with a document port,
 * and a refusal that NAMES the missing port for one without. Never silence: a dropped answer costs
 * the agent its whole wall budget and tells it nothing. */
describe("agent artifact-bytes route", () => {
  const decodeFrame = (answer: ShellToGateway): Record<string, unknown> => JSON.parse(new TextDecoder().decode((answer as { frames: Uint8Array[] }).frames[0]!)) as Record<string, unknown>;

  it("answers a ReadArtifact for a live instance with the document's own pack and spr bytes", async () => {
    const pack = Uint8Array.from([1, 2, 3, 4]);
    const spr = Uint8Array.from([5, 6]);
    const answer = await answerAgentAppCommand({ seq: 21n, instanceId: "inst-1", command: { kind: "readArtifact" } }, async () => {
      const document: { readonly pack: Uint8Array; readonly spr: Uint8Array } | null = { pack, spr };
      if (!document) return [shellAppFault("plugin.unavailable", "no document")];
      return [{ kind: "artifact", pack: document.pack, spr: document.spr }];
    });
    expect(answer.variant === "appFrames" && answer.inReplyTo).toBe(21n);
    const decoded = decodeFrame(answer);
    expect(decoded.kind).toBe("artifact");
    expect(decoded.pack).toBe(encodeChannelBase64(pack));
    expect(decoded.spr).toBe(encodeChannelBase64(spr));
    expect(decoded).toEqual(appPayload("artifact"));
  });

  it("refuses by name when the plugin exposes no document port, and when it holds no document", async () => {
    const noPort = await answerAgentAppCommand({ seq: 22n, instanceId: "inst-1", command: { kind: "readArtifact" } }, () => [
      shellAppFault("plugin.unavailable", "plugin `space` exposes no document port in this shell — an agent needing a genesis read must resolve a headless context (`--folder`/`--hub`)"),
    ]);
    const refused = decodeFrame(noPort);
    expect(refused.kind).toBe("error");
    expect(refused.code).toBe("plugin.unavailable");
    expect(String(refused.message)).toContain("no document port");
    expect(String(refused.message)).toContain("space");

    const noDocument = await answerAgentAppCommand({ seq: 23n, instanceId: "inst-1", command: { kind: "readArtifact" } }, () => [shellAppFault("plugin.unavailable", "plugin `note` instance 3 holds no document to read")]);
    expect(String(decodeFrame(noDocument).message)).toContain("holds no document");
  });

  it("refuses an ExportMedia by naming the missing OUT port, never a silent or empty export", async () => {
    const answer = await answerAgentAppCommand({ seq: 24n, instanceId: "inst-1", command: { kind: "exportMedia", port: "pdf", document: new Uint8Array(), documentSpr: new Uint8Array() } }, () => [
      shellAppFault("plugin.unavailable", "this shell has no media OUT port for `pdf` — `PluginWasmHandle` exposes none, and the UI's export path hands the human a download rather than returning bytes; `artifact_export` needs a headless context (`--folder`/`--hub`)"),
    ]);
    const decoded = decodeFrame(answer);
    expect(decoded.kind).toBe("error");
    expect(String(decoded.message)).toContain("media OUT port for `pdf`");
    expect(answer.variant === "appFrames" && answer.instanceId).toBe("inst-1");
  });

  it("encodes a real exported frame back to the shared fixture, so the day a port exists the wire is already pinned", () => {
    expect(shellAppFrameToJson({ kind: "exported", port: "pdf", descriptor: Uint8Array.from([1]), data: Uint8Array.from([2, 3]) })).toEqual(appPayload("exported"));
  });
});
//#endregion 🔖️ArtifactBytesRoute

const routeFixture = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../🏛️ShellHost/🌉️agent-artifact-route/🧪️fixtures/🔣️.json"), "utf8"));

describe("live shell artifact transaction ownership", () => {
  const harness = () => {
    const app = { id: "note", controllerId: "note-controller", actions: [{ id: "appendParagraph" }], windowKinds: [{ id: "editor", bodyKey: "editor" }] };
    const dispatch = vi.fn(async (_action: unknown, _origin?: unknown, _propagate?: boolean, _lifecycle?: ActionDispatchLifecycleV1) => ({ kind: "applied", inputSeq: 1 }));
    const ports = {
      agentDeferredPlansRef: { current: new Map<string, string>() },
      sessionRef: { current: { pluginId: "host", instanceId: 1n, app: { ...app, id: "host", controllerId: "host-controller" } } },
      spawnedAppsRef: { current: [{ id: "note-a", pluginId: "note", appId: "note", instanceId: 2n }, { id: "note-b", pluginId: "note", appId: "note", instanceId: 3n }] },
      loadedPluginsRef: { current: [{ manifest: { apps: [app] }, handle: { pluginId: "note", readHistory: async () => ({ cursor: 8, upserts: [{ seq: 8, editId: "edit-8", actionId: "createAlternative", applied: true }] }) } }] },
      onActionRef: { current: dispatch },
      activeWindowIdRef: { current: "note-b::editor" },
      ownsWindow: (instance: string, plugin: string, window: string) => plugin === "note" && window.startsWith(instance === "2" ? "note-a::" : "note-b::"),
    };
    const route = createAgentArtifactRouteV1(ports as unknown as Parameters<typeof createAgentArtifactRouteV1>[0]);
    const owned = (instanceId: string, command: Record<string, any>) => ["pureCommand", "readHistory", "readArtifact", "readLocalInteraction"].includes(command.kind)
      ? { ownerPluginId: "note", ownerWindowId: command.context?.windowId ?? `note-${instanceId === "2" ? "a" : "b"}::editor`, ownerArtifactRef: `note:note:${instanceId}`, ...command }
      : command;
    const send = (instanceId: string, command: unknown) => route({ seq: 1n, instanceId, command: owned(instanceId, command as Record<string, any>) } as Parameters<typeof route>[0], () => {});
    return { ports, dispatch, send };
  };

  it("agrees with the independent JSON Schema oracle on every neutral plan fixture", () => {
    const validate = new Ajv().compile(routeFixture.planSchema);
    for (const row of routeFixture.planCases) {
      expect(Boolean(validate(row.value))).toBe(row.valid);
      expect(decodeAgentDeferredPlanV1(JSON.stringify(row.value)) !== null).toBe(row.valid);
    }
    expect(decodeAgentDeferredPlanV1("malformed")).toBeNull();
  });

  it("reads the addressed instance selection through the local interaction port", async () => {
    const { ports, send } = harness();
    const capture = { identity: { appInstanceId: 2, generation: "1", revision: "a", documentRevision: "b", topologyRevision: "c" }, state: { selection: { nodes: { granularity: "object", ids: ["node-1"], anchorId: "node-1" } }, activeMode: {}, activeGranularity: {} } };
    const read = vi.fn(async () => capture);
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, { readLocalInteraction: read });
    const [frame] = await send("2", { kind: "readLocalInteraction" });
    expect(read).toHaveBeenCalledWith(2n, expect.any(AbortSignal));
    expect(frame).toEqual({ kind: "localInteraction", capture });
    const schema = JSON.parse(readFileSync(resolve(import.meta.dirname, "../../../🏛️ShellHost/🌉️agent-artifact-route/🧬️schema/selection.json"), "utf8"));
    expect(new Ajv().validate(schema, shellAppFrameToJson(frame as ShellAppFrameV1))).toBe(true);
  });

  it("refuses a capture for another instance and an instance closed during read", async () => {
    const { ports, send } = harness();
    const capture = { identity: { appInstanceId: 3, generation: "1", revision: "a", documentRevision: "b", topologyRevision: "c" }, state: { selection: {}, activeMode: {}, activeGranularity: {} } };
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, { readLocalInteraction: async () => capture });
    expect((await send("2", { kind: "readLocalInteraction" }))[0]).toMatchObject({ kind: "error" });
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, { readLocalInteraction: async () => { ports.spawnedAppsRef.current = []; return { ...capture, identity: { ...capture.identity, appInstanceId: 2 } }; } });
    expect((await send("2", { kind: "readLocalInteraction" }))[0]).toMatchObject({ kind: "error" });
  });

  it("cancels the in-flight interaction capture", async () => {
    const { ports, send } = harness();
    let observed: AbortSignal | undefined;
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, { readLocalInteraction: (_id: number, signal: AbortSignal) => new Promise((_resolve, reject) => {
      observed = signal;
      signal.addEventListener("abort", () => reject(new Error("cancelled")), { once: true });
    }) });
    const pending = send("2", { kind: "readLocalInteraction" });
    expect(observed?.aborted).toBe(false);
    expect((await send("2", { kind: "cancel", cancelSeq: 1n }))[0]).toMatchObject({ kind: "error", code: "budget.exceeded" });
    expect(observed?.aborted).toBe(true);
    expect((await pending)[0]).toMatchObject({ kind: "error", code: "budget.exceeded" });
  });

  it("dispatches history to the addressed instance and reads its resulting revision", async () => {
    const { send, dispatch } = harness();
    const [frame] = await send("2", decodeShellAppCommand(appPayloadBytes("frameworkHistory")));
    expect(frame).toMatchObject({ kind: "historySnapshot", cursor: "8", headEditId: "edit-8" });
    expect(dispatch).toHaveBeenCalledTimes(1);
    expect(dispatch.mock.calls[0]?.[0]).toMatchObject({ action: "createAlternative", args: { name: "Study" } });
  });

  it("passes the checkpoint message through to the history action", async () => {
    const { send, dispatch } = harness();
    const [frame] = await send("2", decodeShellAppCommand(appPayloadBytes("frameworkCheckpoint")));
    expect(frame).toMatchObject({ kind: "historySnapshot", cursor: "8" });
    expect(dispatch.mock.calls[0]?.[0]).toMatchObject({ action: "commitCheckpoint", args: { message: "Review α" } });
  });

  it("executes the fixture journey in the addressed editor while another editor owns focus", async () => {
    const { send, dispatch } = harness();
    let ops: unknown;
    for (const step of routeFixture.journey) {
      const command = step.kind === "pureCommand" ? { kind: step.kind, capabilityId: "note.note.appendParagraph", input: { text: "hello" } }
        : step.kind === "transactionPrepare" ? { kind: step.kind, txnId: "shared", ops, origin: { kind: "agent", principal: "agent:local", invocationId: "one" } }
        : { kind: step.kind, txnId: "shared" };
      const frames = await send(step.instance, command);
      expect(frames[0]?.kind).toBe(step.expect);
      if (frames[0]?.kind === "emit") ops = frames[0].ops;
    }
    expect(dispatch).toHaveBeenCalledTimes(1);
    expect(dispatch.mock.calls[0]?.[0]).toEqual(expect.objectContaining({ action: "appendParagraph", args: { text: "hello" }, provenance: { origin: "agent", windowId: "note-a::editor", causedBy: null } }));
  });

  it("rejects malformed, extra and undeclared operations before acknowledging prepare", async () => {
    const { send, dispatch } = harness();
    expect((await send("2", { kind: "pureCommand", capabilityId: "note.note.appendParagraph", input: [] }))[0]?.kind).toBe("error");
    const emitted = await send("2", { kind: "pureCommand", capabilityId: "note.note.appendParagraph", input: {} });
    expect(emitted[0]?.kind === "emit" && emitted[0].warnings).toEqual(["This live shell prepares a deferred action; domain argument validation and mutation occur at commit."]);
    const plan = emitted[0]?.kind === "emit" ? emitted[0].ops.document[0]! : new Uint8Array();
    const invalid = [
      { document: [], config: [], draft: [] },
      { document: [plan, plan], config: [], draft: [] },
      { document: [plan], config: [plan], draft: [] },
      { document: [new TextEncoder().encode("null")], config: [], draft: [] },
      { document: [new TextEncoder().encode(JSON.stringify({ ...JSON.parse(new TextDecoder().decode(plan)), deferredAction: "missing" }))], config: [], draft: [] },
    ];
    for (const ops of invalid) expect((await send("2", { kind: "transactionPrepare", txnId: "bad", ops }))[0]?.kind).toBe("error");
    expect((await send("2", { kind: "transactionCommit", txnId: "bad" }))[0]?.kind).toBe("error");
    expect(dispatch).not.toHaveBeenCalled();
  });

  it("keeps independent same-id plans and refuses duplicate prepare without replacing the first", async () => {
    const { send, dispatch } = harness();
    for (const instanceId of ["2", "3"]) {
      const frames = await send(instanceId, { kind: "pureCommand", capabilityId: "note.note.appendParagraph", input: { instanceId } });
      const ops = frames[0]?.kind === "emit" ? frames[0].ops : null;
      expect((await send(instanceId, { kind: "transactionPrepare", txnId: "same", ops }))[0]?.kind).toBe("transactionPrepared");
      expect((await send(instanceId, { kind: "transactionPrepare", txnId: "same", ops }))[0]?.kind).toBe("error");
    }
    await send("2", { kind: "transactionRollback", txnId: "same" });
    expect((await send("2", { kind: "transactionCommit", txnId: "same" }))[0]?.kind).toBe("error");
    expect((await send("3", { kind: "transactionCommit", txnId: "same" }))[0]?.kind).toBe("transactionCommitted");
    expect(dispatch).toHaveBeenCalledTimes(1);
    expect(dispatch.mock.calls[0]?.[0]).toEqual(expect.objectContaining({ args: { instanceId: "3" } }));
  });

  it("refuses superseded dispatch and a closed target instead of acknowledging a mutation", async () => {
    const { ports, send, dispatch } = harness();
    const frames = await send("2", { kind: "pureCommand", capabilityId: "note.note.appendParagraph", input: {} });
    const ops = frames[0]?.kind === "emit" ? frames[0].ops : null;
    await send("2", { kind: "transactionPrepare", txnId: "lost", ops });
    dispatch.mockResolvedValueOnce({ kind: "superseded", inputSeq: 1, by: 2 } as never);
    expect((await send("2", { kind: "transactionCommit", txnId: "lost" }))[0]?.kind).toBe("error");
    ports.spawnedAppsRef.current = [];
    expect((await send("2", { kind: "transactionCommit", txnId: "lost" }))[0]?.kind).toBe("error");
  });

  it("cancels the exact admitted operation, including a cancellation arriving before admission", async () => {
    const { ports, send, dispatch } = harness();
    const fixture = routeFixture.cancellation;
    let lifecycle: ActionDispatchLifecycleV1 | undefined;
    let settle: (() => void) | undefined;
    dispatch.mockImplementationOnce(async (_action, _origin, _propagate, observer) => {
      lifecycle = observer;
      await new Promise<void>(resolve => { settle = resolve; });
      return { kind: "applied", inputSeq: 1 };
    });
    const pending = send(fixture.instance, { kind: "transactionUndo", groupId: "edit-8" });
    const cancel = vi.fn(() => { settle?.(); });
    await send(fixture.foreignInstance, { kind: "cancel", cancelSeq: BigInt(fixture.seq) });
    expect(cancel).not.toHaveBeenCalled();
    ports.spawnedAppsRef.current = [];
    await send(fixture.instance, { kind: "cancel", cancelSeq: BigInt(fixture.seq) });
    lifecycle?.started({ operationId: fixture.operationId, generation: fixture.generation, cancel });
    expect(cancel).toHaveBeenCalledTimes(fixture.cancelCalls);
    expect((await pending)[0]?.kind).toBe(fixture.terminal);
    await send(fixture.instance, { kind: "cancel", cancelSeq: BigInt(fixture.seq) });
    expect(cancel).toHaveBeenCalledTimes(fixture.cancelCalls);
  });

  it("delivers cancellation directly to an already admitted operation", async () => {
    const { send, dispatch } = harness();
    const fixture = routeFixture.cancellation;
    let settle: (() => void) | undefined;
    const cancel = vi.fn(() => { settle?.(); });
    dispatch.mockImplementationOnce(async (_action, _origin, _propagate, lifecycle) => {
      lifecycle?.started({ operationId: fixture.operationId, generation: fixture.generation, cancel });
      await new Promise<void>(resolve => { settle = resolve; });
      return { kind: "applied", inputSeq: 1 };
    });
    const pending = send(fixture.instance, { kind: "transactionRedo", groupId: "edit-8" });
    expect((await send(fixture.instance, { kind: "transactionRedo", groupId: "edit-8" }))[0]?.kind).toBe("error");
    expect(dispatch).toHaveBeenCalledTimes(1);
    await send(fixture.instance, { kind: "cancel", cancelSeq: BigInt(fixture.seq) });
    expect(cancel).toHaveBeenCalledTimes(fixture.cancelCalls);
    expect((await pending)[0]?.kind).toBe(fixture.terminal);
  });
});
