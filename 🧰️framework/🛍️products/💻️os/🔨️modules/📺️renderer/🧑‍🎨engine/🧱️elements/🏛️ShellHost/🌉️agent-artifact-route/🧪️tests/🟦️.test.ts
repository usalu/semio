import { noteShellInputCauseV1, noteShellOperationCauseV1, settleShellOperationCauseV1, refusesAgentReplacementV1 } from "../../🚧️agent-replacement-guard/🟦️.ts";
/** 🧪️ Bun execution of the neutral live artifact ownership and cancellation contract. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import { spawnedBridgeCensusV1 } from "../../🪟️spawned-program/🟦️.ts";
import { committedDocumentIdV1, commitDocumentCensusV1 } from "../../🪟️spawned-program/📇️document-census.ts";
import Ajv from "ajv";
import Ajv2020 from "ajv/dist/2020";
import { encodeAppFrame, decodeAppFrame } from "@semio-tech/framework/app-channel";
import { decodeShellAppCommand, shellAppFrameToJson } from "@semio-tech/framework/mcp/channel";
import type { ActionDispatchLifecycleV1 } from "@semio-tech/framework";
import type { InputOutcomeV1 } from "../../🎯️input-ledger/🟦️.ts";
import { createAgentArtifactRouteV1, decodeAgentDeferredPlanV1 } from "../🟦️.ts";
import { FRAMEWORK_RESERVED_ACTION_IDS } from "../../../🛠️ShellHelpers/🔩️plumbing/🆔️action-ids/🟦️.ts";
import { declaredProgramCommandV1, shellPerformsDocumentTransferV1, ownedCallerViewContextV1, invokeProgramInputV1, programInputResultV1, settledProgramOutputV1 } from "../../📨️program-invocation/🟦️.ts";
import type { ShellInputActionV1 } from "../../🎯️input-ledger/🟦️.ts";
import { startedTypedOperationV1, typedOperationCancellationActionV1 } from "../../🏁️operation-settle/🟦️.ts";
import { OS_MCP_SCHEMA_DOCUMENT, osMcpViolations, parseInvocationReport } from "../../../../../../🌉️mcp/🧬️schema/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("../🧪️fixtures/🔣️.json", import.meta.url), "utf8"));

/** 🪪️ Completes an owner-bound command the way the gateway addresses it. */
const owned = (instanceId: string, command: Record<string, any>) => ["pureCommand", "readHistory", "readArtifact", "readLocalInteraction"].includes(command.kind)
  ? { ownerPluginId: "note", ownerWindowId: command.context?.windowId ?? `note-${instanceId === "2" ? "a" : "b"}::editor`, ownerArtifactRef: `note:note:${instanceId}`, ...command }
  : command;

const harness = (dispatch: (action: unknown, origin?: unknown, propagate?: boolean, lifecycle?: ActionDispatchLifecycleV1) => Promise<InputOutcomeV1>, timing?: { now: () => number; yieldTurn: (delayMs: number) => Promise<void> }, viewStateOf?: Parameters<typeof createAgentArtifactRouteV1>[0]["viewStateOf"]) => {
  const app = { id: "note", controllerId: "note-controller", commands: [{ id: "refresh" }], modes: [{ id: "review", commands: [{ id: "accept" }] }], actions: [{ id: "appendParagraph" }, { id: "append.paragraph" }], windowKinds: [{ id: "editor", bodyKey: "editor" }, { id: "details", bodyKey: "details", actions: [{ id: "inspectRow" }] }] };
  const ownership = { current: (instance: string, plugin: string, window: string, _kind?: string) => plugin === "note" && window.startsWith(instance === "2" ? "note-a::" : "note-b::") };
  const ports = {
    agentDeferredPlansRef: { current: new Map<string, string>() },
    sessionRef: { current: { pluginId: "host", instanceId: 1, app: { ...app, id: "host", controllerId: "host-controller" } } },
    spawnedAppsRef: { current: [{ id: "note-a", pluginId: "note", appId: "note", instanceId: 2 }, { id: "note-b", pluginId: "note", appId: "note", instanceId: 3 }] },
    loadedPluginsRef: { current: [{ manifest: { apps: [app], commands: [{ id: "sync" }] }, handle: { pluginId: "note", readHistory: async () => ({ cursor: 8, upserts: [{ seq: 8, editId: "edit-8", actionId: "insert", applied: true }] }) } }] },
    onActionRef: { current: dispatch },
    viewStateOf,
    activeWindowIdRef: { current: "note-b::editor" },
    ownsWindow: (instance: string, plugin: string, window: string, kind?: string) => ownership.current(instance, plugin, window, kind),
  };
  const route = createAgentArtifactRouteV1(ports as unknown as Parameters<typeof createAgentArtifactRouteV1>[0], timing);
  const raw = (instanceId: string, command: unknown, notice: Parameters<typeof route>[1] = () => {}) => route({ seq: 1n, instanceId, command } as Parameters<typeof route>[0], notice);
  const send = (instanceId: string, command: unknown) => raw(instanceId, owned(instanceId, command as Record<string, any>));
  return { send, raw, ports, ownership };
};

test("caller preferences preserve the retained tool and each pane's utility", () => {
  const cases = JSON.parse(readFileSync(new URL("../🧪️fixtures/window-actions.json", import.meta.url), "utf8"));
  const windowInstances = cases.windows.map((row: { id: string; kind: string }) => ({ id: row.id, windowKindId: row.kind }));
  for (const { id, windowKindId } of windowInstances) {
    const actual = { locale: "en", terminology: "native", windowId: id, activeWindowKindId: windowKindId, windowInstances,
      activeToolId: cases.controls.tool, activeUtilityId: cases.controls.utilities[id], activeUtilityByWindowId: cases.controls.utilities } as const;
    const caller = { locale: "de", terminology: "reuse", windowId: "note-a::" + id, activeToolId: "other", activeUtilityId: "sibling",
      activeUtilityByWindowId: { ["note-a::" + id]: "sibling" } } as const;
    const projected = ownedCallerViewContextV1(caller, actual, "note-a", ["note-a"]);
    expect(projected).toEqual({ ...actual, locale: "de", terminology: "reuse" });
    const cleared = ownedCallerViewContextV1(caller, { ...actual, activeToolId: undefined, activeUtilityId: undefined, activeUtilityByWindowId: {} }, "note-a", ["note-a"]);
    expect(cleared?.activeToolId).toBeUndefined();
    expect(cleared?.activeUtilityId).toBeUndefined();
    expect(cleared?.activeUtilityByWindowId).toEqual({});
  }
});

test("the mounted pane selects its own action declaration for preview and commit", async () => {
  const cases = JSON.parse(readFileSync(new URL("../🧪️fixtures/window-actions.json", import.meta.url), "utf8"));
  using db = new Database(":memory:");
  const oracle = db.query<{ kind: string; destructive: number }, [string, string]>(
    "select value ->> '$.kind' as kind, value ->> '$.destructive' as destructive from json_each(?1) where value ->> '$.kind' = ?2",
  );
  for (const reverse of [false, true]) {
    const actions: ShellInputActionV1[] = [];
    const previews: unknown[] = [];
    const { send, ownership, ports } = harness(async action => { actions.push(action as ShellInputActionV1); return { kind: "applied", inputSeq: 1 }; }, undefined, () => ({
      locale: "en", terminology: "native", activeToolId: cases.controls.tool, activeUtilityId: cases.controls.utilities.editor,
      activeUtilityByWindowId: cases.controls.utilities, windowId: "editor", activeWindowKindId: "editor",
      windowInstances: cases.windows.map((row: { id: string; kind: string }) => ({ id: row.id, windowKindId: row.kind })),
    }));
    const plugin = ports.loadedPluginsRef.current[0]!;
    const app = plugin.manifest.apps[0]!;
    for (const declaration of cases.declarations) {
      const kind = app.windowKinds.find(entry => entry.id === declaration.kind)!;
      Object.assign(kind, { actions: [{ id: declaration.action, semantics: { effects: { destructive: declaration.destructive } } }] });
    }
    if (reverse) app.windowKinds.reverse();
    Object.assign(app.commands[0]!, { semantics: { effects: { destructive: true } } });
    Object.assign(plugin.handle, { previewReplacement: async (_id: number, invocation: { action?: { address: object }; command?: { address: object } }, view: { windowId: string; activeWindowKindId: string; activeToolId: string; activeUtilityId: string }) => {
      previews.push({ ...(invocation.action ?? invocation.command)!.address, viewWindow: view.windowId, viewKind: view.activeWindowKindId, tool: view.activeToolId, utility: view.activeUtilityId });
      return false;
    } });
    for (const row of cases.windows) {
      const ownerWindowId = "note-a::" + row.id;
      const expected = oracle.get(JSON.stringify(cases.declarations), row.kind)!;
      expect(Boolean(expected.destructive)).toBe(row.preview);
      ownership.current = (instance, plugin, window, kind) => instance === "2" && plugin === "note" && window === ownerWindowId && (!kind || kind === row.kind);
      ports.activeWindowIdRef.current = ownerWindowId;
      const frame = (await send("2", { kind: "pureCommand", capabilityId: "note.note.apply", ownerWindowId, input: {}, context: { locale: "en", terminology: "native", windowId: ownerWindowId, activeToolId: "other", activeUtilityId: "sibling" } }))[0];
      expect(frame?.kind).toBe("emit");
      if (frame?.kind !== "emit") throw new Error("Missing action plan");
      expect(previews.splice(0)).toEqual(row.preview ? [expect.objectContaining({ actionId: "apply", windowInstanceId: row.id, windowKindId: expected.kind, viewWindow: row.id, viewKind: expected.kind, tool: cases.controls.tool, utility: cases.controls.utilities[row.id] })] : []);
      const txnId = row.id;
      expect((await send("2", { kind: "transactionPrepare", txnId, ops: frame.ops }))[0]?.kind).toBe("transactionPrepared");
      ports.activeWindowIdRef.current = "note-b::editor";
      expect((await send("2", { kind: "transactionCommit", txnId }))[0]?.kind).toBe("transactionCommitted");
      expect(actions.splice(0)).toEqual([expect.objectContaining({ action: "apply", provenance: expect.objectContaining({ windowId: ownerWindowId }) })]);
      const command = (await send("2", { kind: "pureCommand", capabilityId: "note.note.cmd." + cases.command, ownerWindowId, input: {},
        context: { locale: "en", terminology: "native", windowId: ownerWindowId } }))[0];
      if (command?.kind !== "emit") throw new Error("Missing command plan");
      const address = { commandId: cases.command, owner: { app: { pluginId: "note", appId: "note" } } };
      expect(previews.splice(0)).toEqual([{ ...address, viewWindow: row.id, viewKind: expected.kind, tool: cases.controls.tool, utility: cases.controls.utilities[row.id] }]);
      expect((await send("2", { kind: "transactionPrepare", txnId, ops: command.ops }))[0]?.kind).toBe("transactionPrepared");
      expect((await send("2", { kind: "transactionCommit", txnId }))[0]?.kind).toBe("transactionCommitted");
      expect(actions.splice(0)).toEqual([expect.objectContaining({ commandAddress: address })]);
    }
  }
});

describe("live artifact neutral contract", () => {
  test("matches AJV on refreshed public result envelopes including null and false", () => {
    const doc = OS_MCP_SCHEMA_DOCUMENT;
    const ajv = new Ajv({ strict: true, allErrors: true }).addSchema(doc);
    const report = { invocationId: "invoke-output", capabilityId: "note.note.cmd.refresh", status: "SUCCEEDED", affectedResources: [], postconditions: [], replayed: false, warnings: [], untrusted: null };
    const check = (name: string, value: unknown, valid: boolean) => {
      expect(Boolean(ajv.getSchema(`${doc.$id}#/$defs/${name}`)!(value))).toBe(valid);
      expect(osMcpViolations(name, value).length === 0).toBe(valid);
    };
    check("InvocationReport", report, true);
    expect(parseInvocationReport(report).untrusted).toBeNull();
    const envelope = (doc.$defs.InvocationReport as any).properties.untrusted.anyOf[0];
    const output = { schema: "semio.mcp.untrusted-content/v1", notice: envelope.properties.notice.const, content: false, provenance: { source: "capability-output", artifactId: "document-a", artifactKind: null, spaceId: null, authors: { kind: "unattributed" }, revision: { contentSha256: "a".repeat(64), headEditId: "edit-8", commitSeq: null } } };
    check("InvocationReport", { ...report, untrusted: output }, true);
    check("InvocationReport", { ...report, untrusted: { ...output, content: { value: 7 } } }, true);
    check("InvocationReport", { ...report, untrusted: false }, false);
    check("InvocationReport", { ...report, untrusted: undefined }, false);
    const prepared = { preparedHandle: "prep-output", capabilityId: report.capabilityId, expiresAtMs: 100, preview: { opsCount: { document: 0, config: 0, draft: 0, childOpBytes: 0 }, warnings: [], untrusted: output } };
    check("PreparedActionReport", prepared, true);
    check("PreparedActionReport", { ...prepared, preview: { ...prepared.preview, untrusted: null } }, true);
    check("PreparedActionReport", { ...prepared, preview: { ...prepared.preview, extra: "untrusted escape" } }, false);
  });
  test("matches the shared Rust command result corpus and schema without trusting its text", () => {
    const rows = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🐚️channel/🧪️tests/🧫️fixtures/📦️command-results/🔣️.json", import.meta.url), "utf8"));
    const schema = JSON.parse(readFileSync(new URL("../../../../../../../../../🔨️modules/🤖️mcp/🐚️channel/🧬️schema/🔣️.json", import.meta.url), "utf8"));
    const oracle = new Ajv().compile(schema);
    for (const row of rows) {
      expect(oracle(row.payload)).toBe(true);
      const frame = row.kind === "emit" ? { ...row.payload, ops: { document: [], config: [], draft: [] } } : row.payload;
      const { version, ...reply } = frame;
      expect(shellAppFrameToJson(reply)).toEqual(row.payload);
    }
    const applied = { kind: "applied" as const, inputSeq: 1 };
    expect(programInputResultV1(applied, rows[0].payload.output)).toEqual({ ...applied, output: rows[0].payload.output });
    expect(programInputResultV1(applied, null)).toEqual({ ...applied, output: null });
    expect(programInputResultV1(applied, undefined)).toBe(applied);
    const refused = { kind: "superseded" as const, inputSeq: 1, by: 2 };
    expect(programInputResultV1(refused, rows[0].payload.output)).toBe(refused);
    const admission = { operationId: "19", generation: "7" };
    expect(settledProgramOutputV1(admission, true, { terminalOutput: rows[0].payload.output })).toEqual(rows[0].payload.output);
    expect(settledProgramOutputV1(admission, true, { terminalOutput: null })).toBeNull();
    expect(settledProgramOutputV1(admission, true, null)).toBeUndefined();
    expect(settledProgramOutputV1(rows[0].payload.output, false, null)).toEqual(rows[0].payload.output);
  });
  test("preserves actual committed guest output without executing preparation", async () => {
    const output = { status: "guest-readonly", nested: { value: 7 }, text: "untrusted guest text" };
    let calls = 0;
    const { send } = harness(async () => { calls++; return { kind: "applied", inputSeq: 1, output }; });
    const preview = (await send("2", { kind: "pureCommand", capabilityId: fixture.commandCases[0].id, input: {} }))[0];
    if (preview?.kind !== "emit") throw new Error("command must prepare");
    expect(calls).toBe(0);
    expect("output" in preview).toBe(false);
    await send("2", { kind: "transactionPrepare", txnId: "guest-output", ops: preview.ops });
    expect(calls).toBe(0);
    const committed = (await send("2", { kind: "transactionCommit", txnId: "guest-output" }))[0];
    expect(calls).toBe(1);
    expect(committed && shellAppFrameToJson(committed)).toEqual({ version: 1, kind: "transactionCommitted", txnId: "guest-output", editId: "edit-8", output });
  });
  test("tells the agent once when a replacement arrives after the run was reported committed", async () => {
    const law = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧵️bridge/🧪️tests/🧫️fixtures/📣️late-replacement.json", import.meta.url), "utf8"));
    const { raw } = harness(async (action) => {
      noteShellInputCauseV1({ inputSeq: 901, origin: "agent", causedBy: null }, (action as { args: unknown }).args);
      return { kind: "applied", inputSeq: 901 };
    });
    const notices: unknown[] = [];
    const route = (command: Record<string, unknown>) => raw(law.instanceId, owned(law.instanceId, command), (frame: Parameters<typeof shellAppFrameToJson>[0]) => notices.push(shellAppFrameToJson(frame)));
    const preview = (await route({ kind: "pureCommand", capabilityId: fixture.commandCases[0].id, input: {} }))[0];
    if (preview?.kind !== "emit") throw new Error("command must prepare");
    await route({ kind: "transactionPrepare", txnId: law.txnId, ops: preview.ops });
    expect((await route({ kind: "transactionCommit", txnId: law.txnId }))[0]?.kind).toBe("transactionCommitted");
    const load = { loadDocument: { pack: [1], spr: [2] } };
    expect(notices).toEqual([]);
    expect(refusesAgentReplacementV1("note", 2, 901, undefined, [load])).toBe(true);
    expect(refusesAgentReplacementV1("note", 2, 901, undefined, [load])).toBe(true);
    expect(notices).toEqual([law.frame]);
  });

  test("prepares and commits declared app, mode and plugin commands with their exact owner", async () => {
    const actions: any[] = [];
    const { send } = harness(async action => { actions.push(action); return { kind: "applied", inputSeq: 1 }; });
    for (const row of fixture.commandCases) {
      const frame = (await send("2", { kind: "pureCommand", capabilityId: row.id, input: { value: 7 } }))[0];
      expect(frame?.kind).toBe(row.kind === "error" ? "error" : "emit");
      if (frame?.kind !== "emit") continue;
      expect(new Ajv().compile(fixture.planSchema)(JSON.parse(new TextDecoder().decode(frame.ops.document[0])))).toBe(true);
      expect((await send("3", { kind: "transactionPrepare", txnId: row.id, ops: frame.ops }))[0]?.kind).toBe("error");
      expect((await send("2", { kind: "transactionPrepare", txnId: row.id, ops: frame.ops }))[0]?.kind).toBe("transactionPrepared");
      expect((await send("2", { kind: "transactionCommit", txnId: row.id }))[0]?.kind).toBe("transactionCommitted");
      expect(actions.at(-1)?.commandAddress).toEqual(row.address);
      expect(actions.at(-1)?.provenance.windowId).toBe("note-a::editor");
    }
    expect(actions).toHaveLength(3);
  });

  test("uses the actual typed command port with causal authority and unchanged response", async () => {
    const calls: unknown[] = [];
    const response = { historyPatch: { cursor: 9 }, requestedEffects: [{ kind: "refresh" }], output: { operation: 19 } };
    const plugin = { handleAction: async () => { throw new Error("command must never enter action port"); }, handleCommand: async (...args: unknown[]) => { calls.push(args); return response; } };
    for (const row of fixture.commandCases.filter((row: { kind: string }) => row.kind !== "error")) {
      const input: ShellInputActionV1 = { controllerId: "note-controller", action: `command:${row.address.commandId}`, args: { value: 7 }, commandAddress: row.address };
      const owner = { pluginId: "note", app: { id: "note", commands: [{ id: "refresh" }], modes: [{ id: "review", commands: [{ id: "accept" }] }] }, pluginCommands: [{ id: "sync" }] };
      expect(declaredProgramCommandV1(input, owner)?.id).toBe(row.address.commandId);
      expect(declaredProgramCommandV1(input, { ...owner, pluginId: "foreign" })).toBeNull();
      expect(await invokeProgramInputV1(plugin, 2, input, () => { throw new Error("no action encoding"); }, { locale: "de" }, { order: 11 })).toBe(response);
      expect(calls.at(-1)).toEqual([2, JSON.stringify({ address: row.address, arguments: { value: 7 } }), { locale: "de" }, { order: 11 }]);
    }
  });

  test("cancels a typed command through the action cancellation port", async () => {
    const started = startedTypedOperationV1({ operationId: "19", generation: "7" });
    if (!started) throw new Error("typed command must admit an operation");
    const original: ShellInputActionV1 = { controllerId: "note-controller", action: "command:refresh", commandAddress: fixture.commandCases[0].address, args: { value: 7 }, provenance: { origin: "agent", windowId: "note-a::editor", causedBy: null } };
    const cancellation = typedOperationCancellationActionV1(original, started);
    expect(cancellation.commandAddress).toBeUndefined();
    const calls: unknown[] = [];
    await invokeProgramInputV1({ handleAction: async (...args: unknown[]) => { calls.push(args); }, handleCommand: async () => { throw new Error("cancellation is an action"); } }, 2, cancellation, () => "cancel-action-wire", { locale: "en" }, { order: 11 });
    expect(calls).toEqual([[2, "cancel-action-wire", { locale: "en" }, { order: 11 }]]);
    expect(cancellation.provenance).toEqual(original.provenance);
  });
  test("preserves descriptor bytes in the shared Rust and TypeScript wire corpus", () => {
    const url = new URL("../../../../../../📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🔣️.json", import.meta.url);
    const wire = JSON.parse(readFileSync(url, "utf8"));
    const schema = JSON.parse(readFileSync(new URL("./🧬️schema/🔣️.json", url), "utf8"));
    expect(new Ajv2020().compile(schema)(wire)).toBe(true);
    const row = wire.frames.status.fields;
    const handle = { app_instance_id: row.handle.appInstanceId, parent_document_id: row.handle.parentDocumentId, operation_id: BigInt(row.handle.operationId), base_revision: BigInt(row.handle.baseRevision), generation: BigInt(row.handle.generation) };
    const frame = { MediaExportStatus: { in_reply_to: BigInt(row.inReplyTo), handle, state: "complete" as const, applied_progress: BigInt(row.appliedProgress), checkpoint_available: row.checkpointAvailable, mime_type: row.mimeType, total_bytes: BigInt(row.totalBytes), detail: row.detail, descriptor: row.descriptor } };
    const bytes = encodeAppFrame(frame);
    expect(Array.from(bytes)).toEqual(wire.frames.status.bytes);
    expect(Buffer.from(bytes).toString("hex")).toBe(wire.frames.status.hex);
    expect(decodeAppFrame(bytes)).toEqual(frame);
  });

  test("matches AJV on the plan corpus", () => {
    const ownedSchema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
    expect(ownedSchema.$defs.DeferredPlan).toEqual(fixture.planSchema);
    const oracle = new Ajv().compile(fixture.planSchema);
    for (const row of fixture.planCases) {
      expect(Boolean(oracle(row.value))).toBe(row.valid);
      expect(decodeAgentDeferredPlanV1(JSON.stringify(row.value)) !== null).toBe(row.valid);
    }
    expect(decodeAgentDeferredPlanV1("malformed")).toBeNull();
  });

  test("answers the view reads and mode switch in the shapes the schema declares", async () => {
    const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
    const wire = JSON.parse(readFileSync(new URL("../../../../../../../../../🔨️modules/🤖️mcp/🐚️channel/🧬️schema/🔣️.json", import.meta.url), "utf8"));
    const oracle = new Ajv().addSchema(schema, "route");
    const wireOracle = new Ajv().addSchema(wire, "wire");
    const command = oracle.getSchema("route#/$defs/ViewCommand")!;
    for (const row of fixture.viewCommandCases) {
      expect(Boolean(command(row.value))).toBe(row.valid);
      if (row.valid) expect(wireOracle.validate("wire", { version: 1, ...row.value })).toBe(true);
    }
    const { view, config, windowConfigs, cases } = fixture.viewReplies;
    const { ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    const loaded = ports.loadedPluginsRef.current[0]!;
    const handle = { ...loaded.handle, readStoreState: async () => ({ ops: config.ops, pack: Uint8Array.from(config.pack), spr: Uint8Array.from(config.spr) }), readWindowConfigPacks: async () => windowConfigs };
    const route = createAgentArtifactRouteV1({ ...ports, loadedPluginsRef: { current: [{ ...loaded, handle }] }, viewStateOf: () => view, changeMode: (_program: unknown, modeId: string) => modeId === "review" } as unknown as Parameters<typeof createAgentArtifactRouteV1>[0]);
    for (const row of cases) {
      const frame = (await route({ seq: 1n, instanceId: "2", command: decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({ version: 1, ...row.command }))) } as Parameters<typeof route>[0], () => {}))[0]!;
      expect(shellAppFrameToJson(frame)).toEqual({ version: 1, kind: "state", state: row.state });
      expect(oracle.validate(`route#/$defs/${row.reply}`, row.state)).toBe(true);
    }
  });

  test("answers history, decoded state and conflict commands through the plugin ports", async () => {
    const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
    const wire = JSON.parse(readFileSync(new URL("../../../../../../../../../🔨️modules/🤖️mcp/🐚️channel/🧬️schema/🔣️.json", import.meta.url), "utf8"));
    const command = new Ajv().addSchema(schema, "route").getSchema("route#/$defs/HistoryCommand")!;
    const wireOracle = new Ajv().addSchema(wire, "wire");
    for (const row of fixture.historyCommandCases) {
      expect(Boolean(command(row.value))).toBe(row.valid);
      if (row.valid) expect(wireOracle.validate("wire", { version: 1, ...row.value })).toBe(true);
    }
    const asked: unknown[] = [];
    const { ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    const loaded = ports.loadedPluginsRef.current[0]!;
    const handle = { ...loaded.handle, readDecodedState: async (_instanceId: number, query: unknown) => { asked.push(query); return { n: 1 }; }, conflicts: async (_instanceId: number, write?: unknown) => { asked.push(write ?? null); return []; } };
    const route = createAgentArtifactRouteV1({ ...ports, loadedPluginsRef: { current: [{ ...loaded, handle }] } } as unknown as Parameters<typeof createAgentArtifactRouteV1>[0]);
    const send = async (value: Record<string, unknown>) => shellAppFrameToJson((await route({ seq: 1n, instanceId: "2", command: decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({ version: 1, ...value }))) } as Parameters<typeof route>[0], () => {}))[0]!);
    expect(await send({ kind: "readDecodedState", query: { part: "config" } })).toEqual({ version: 1, kind: "state", state: { n: 1 } });
    expect(await send({ kind: "resolveConflict", conflictId: "c-1", resolution: 1 })).toEqual({ version: 1, kind: "state", state: [] });
    expect(await send({ kind: "readConflictState" })).toEqual({ version: 1, kind: "state", state: [] });
    expect(asked).toEqual([{ part: "config" }, { conflictId: "c-1", resolution: 1 }, null]);
    expect(await send({ kind: "readHistoryPatch" })).toEqual({ version: 1, kind: "state", state: { cursor: 8, upserts: [{ seq: 8, editId: "edit-8", actionId: "insert", applied: true }] } });
  });

  test("names every history verb as the shell action it dispatches", async () => {
    const fixture = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/history-verbs.json", import.meta.url), "utf8"));
    const rows = (fixture.verbs as { verb: string; args: Record<string, unknown>; accepted: boolean }[]).filter((row) => row.accepted && row.verb !== "restore");
    expect([...new Set(rows.map((row) => row.verb))].sort()).toEqual(["checkoutCheckpoint", "commitCheckpoint", "createAlternative", "redo", "revertToCommand", "setHistoryCommandFilter", "switchAlternative", "undo"]);
    const dispatched: unknown[] = [];
    const { send } = harness(async (action) => { dispatched.push(action); return { kind: "applied", inputSeq: 1 }; });
    for (const row of rows) {
      expect(FRAMEWORK_RESERVED_ACTION_IDS.has(row.verb)).toBe(true);
      const command = decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({ version: 1, kind: "historyVerb", verb: row.verb, args: row.args })));
      await send("2", command);
      expect(dispatched.at(-1)).toMatchObject({ controllerId: "note-controller", action: row.verb, args: row.args });
    }
    expect(dispatched).toHaveLength(rows.length);
  });

  test("cancels an admitted command through its actual lifecycle control", async () => {
    let finish: (() => void) | undefined;
    let cancelled = 0;
    const { send } = harness(async (_action, _origin, _propagate, lifecycle) => {
      lifecycle?.started({ operationId: "command-19", generation: "7", cancel: () => { cancelled++; finish?.(); } });
      await new Promise<void>(resolve => { finish = resolve; });
      return { kind: "applied", inputSeq: 1 };
    });
    const emitted = (await send("2", { kind: "pureCommand", capabilityId: fixture.commandCases[0].id, input: {} }))[0];
    if (emitted?.kind !== "emit") throw new Error("command must prepare");
    await send("2", { kind: "transactionPrepare", txnId: "cancel-command", ops: emitted.ops });
    const executing = send("2", { kind: "transactionCommit", txnId: "cancel-command" });
    expect((await send("3", { kind: "cancel", cancelSeq: 1n }))[0]?.kind).toBe("error");
    expect(cancelled).toBe(0);
    await send("2", { kind: "cancel", cancelSeq: 1n });
    expect(cancelled).toBe(1);
    expect((await executing)[0]?.kind).toBe("error");
  });

  test("binds full capability ownership and preserves dotted declared action ids", async () => {
    const { send } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    for (const row of fixture.capabilityCases) {
      const frame = (await send("2", { kind: "pureCommand", capabilityId: row.id, input: {} }))[0];
      expect(frame?.kind).toBe(row.kind);
      if (frame?.kind === "emit") {
        const plan = decodeAgentDeferredPlanV1(new TextDecoder().decode(frame.ops.document[0]));
        expect(plan?.deferredAction).toBe(row.action);
        expect(plan?.windowKindId).toBe(row.windowKindId);
      }
    }
  });

  test("dispatches a window-scoped published action through its declared pane", async () => {
    const actions: unknown[] = [];
    const { send, ports } = harness(async action => { actions.push(action); return { kind: "applied", inputSeq: 1 }; });
    ports.activeWindowIdRef.current = "note-a::editor";
    const frame = (await send("2", { kind: "pureCommand", capabilityId: "note.note.inspectRow", input: {}, ownerPluginId: "note", ownerWindowId: "note-a::details" }))[0];
    if (frame?.kind !== "emit") throw new Error("window action must prepare");
    expect((await send("2", { kind: "transactionPrepare", txnId: "window-action", ops: frame.ops }))[0]?.kind).toBe("transactionPrepared");
    expect((await send("2", { kind: "transactionCommit", txnId: "window-action" }))[0]?.kind).toBe("transactionCommitted");
    expect(actions).toEqual([{ controllerId: "note-controller", action: "inspectRow", args: {}, provenance: { origin: "agent", windowId: "note-a::details", causedBy: null } }]);
  });

  test("commits the addressed editor once despite foreign preparation, commit and rollback", async () => {
    const actions: unknown[] = [];
    const { send } = harness(async action => { actions.push(action); return { kind: "applied", inputSeq: 1 }; });
    let ops: unknown;
    for (const step of fixture.journey) {
      const command = step.kind === "pureCommand" ? { kind: step.kind, capabilityId: "note.note.appendParagraph", input: { text: "hello" } }
        : step.kind === "transactionPrepare" ? { kind: step.kind, txnId: "shared", ops, origin: { kind: "agent", principal: "agent:local", invocationId: "one" } }
        : { kind: step.kind, txnId: "shared" };
      const frames = await send(step.instance, command);
      expect(frames[0]?.kind).toBe(step.expect);
      if (frames[0]?.kind === "emit") ops = frames[0].ops;
    }
    expect(actions).toEqual([{ controllerId: "note-controller", action: "appendParagraph", args: { text: "hello" }, provenance: { origin: "agent", windowId: "note-a::editor", causedBy: null } }]);
  });

  test("rejects every invalid schema plan before preparing", async () => {
    let calls = 0;
    const { send } = harness(async () => { calls++; return { kind: "applied", inputSeq: 1 }; });
    for (const row of fixture.planCases.filter((row: { valid: boolean }) => !row.valid)) {
      const ops = { document: [new TextEncoder().encode(JSON.stringify(row.value))], config: [], draft: [] };
      expect((await send("2", { kind: "transactionPrepare", txnId: "invalid", ops }))[0]?.kind).toBe("error");
    }
    expect((await send("2", { kind: "transactionCommit", txnId: "invalid" }))[0]?.kind).toBe("error");
    expect(calls).toBe(0);
  });

  for (const beforeAdmission of [true, false]) test(`cancels an owned operation ${beforeAdmission ? "before" : "after"} admission`, async () => {
    const cancellation = fixture.cancellation;
    let lifecycle: ActionDispatchLifecycleV1 | undefined;
    let settle: (() => void) | undefined;
    let cancellations = 0;
    const cancel = () => { cancellations++; settle?.(); };
    const { send, ports } = harness(async (_action, _origin, _propagate, observer) => {
      lifecycle = observer;
      if (!beforeAdmission) lifecycle?.started({ operationId: cancellation.operationId, generation: cancellation.generation, cancel });
      await new Promise<void>(resolve => { settle = resolve; });
      return { kind: "applied", inputSeq: 1 };
    });
    const pending = send(cancellation.instance, { kind: "transactionUndo", groupId: "edit-8" });
    expect((await send(cancellation.instance, { kind: "transactionUndo", groupId: "edit-8" }))[0]?.kind).toBe("error");
    await send(cancellation.foreignInstance, { kind: "cancel", cancelSeq: BigInt(cancellation.seq) });
    expect(cancellations).toBe(0);
    ports.spawnedAppsRef.current = [];
    await send(cancellation.instance, { kind: "cancel", cancelSeq: BigInt(cancellation.seq) });
    if (beforeAdmission) lifecycle?.started({ operationId: cancellation.operationId, generation: cancellation.generation, cancel });
    expect(cancellations).toBe(cancellation.cancelCalls);
    expect((await pending)[0]?.kind).toBe(cancellation.terminal);
    await send(cancellation.instance, { kind: "cancel", cancelSeq: BigInt(cancellation.seq) });
    expect(cancellations).toBe(cancellation.cancelCalls);
  });

  test("exports bounded owner chunks and preserves the actual guest descriptor", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    const submissions: unknown[] = [];
    let page = 0;
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async (...args: unknown[]) => { submissions.push(args); return handle; },
      pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 3n, checkpoint_available: false, mime_type: row.mimeType, total_bytes: 3n, detail: "", descriptor: row.descriptor }),
      cancelMediaExport: async () => { throw new Error("successful export must not cancel"); },
      takeMediaExportChunk: async () => ({ handle, data: Uint8Array.from(row.chunks[page] ?? []), terminal: ++page === row.chunks.length }),
    });
    const frames = await send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() });
    expect(submissions).toEqual([[2, row.port, row.identity.parent_document_id, BigInt(row.identity.base_revision)]]);
    const exported = frames[0];
    expect(exported?.kind).toBe("exported");
    if (exported?.kind !== "exported") throw new Error("bounded export must produce an exported frame");
    const actual = { descriptor: Array.from(exported.descriptor), data: Array.from(exported.data) };
    expect(new Ajv().compile(row.schema)(actual)).toBe(true);
    expect(actual).toEqual({ descriptor: row.descriptor, data: row.expected });
  });

  test("cancels a real export handle when cancellation arrives before submission settles", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    let admit: ((value: typeof handle) => void) | undefined;
    let submitted: (() => void) | undefined;
    const submission = new Promise<void>(resolve => { submitted = resolve; });
    const cancelled: unknown[] = [];
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async () => { submitted?.(); return await new Promise<typeof handle>(resolve => { admit = resolve; }); },
      pollMediaExport: async () => ({ handle, state: "cancelled", applied_progress: 0n, checkpoint_available: false, mime_type: "", total_bytes: 0n, detail: "", descriptor: [] }),
      cancelMediaExport: async (...args: unknown[]) => { cancelled.push(args); },
      takeMediaExportChunk: async () => { throw new Error("cancelled export must not collect bytes"); },
    });
    const pending = send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() });
    await submission;
    await send("3", { kind: "cancel", cancelSeq: 1n });
    expect(cancelled).toEqual([]);
    await send("2", { kind: "cancel", cancelSeq: 1n });
    admit?.(handle);
    expect((await pending)[0]?.kind).toBe("error");
    expect(cancelled).toEqual([[2, handle]]);
  });

  test("cancels an admitted running export through its exact port handle", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    let entered: (() => void) | undefined;
    let release: (() => void) | undefined;
    const polling = new Promise<void>(resolve => { entered = resolve; });
    const cancelled: unknown[] = [];
    let polls = 0;
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async () => handle,
      pollMediaExport: async () => {
        if (++polls === 1) { entered?.(); await new Promise<void>(resolve => { release = resolve; }); }
        return { handle, state: polls === 1 ? "running" : "cancelled", applied_progress: 1n, checkpoint_available: false, mime_type: "", total_bytes: 0n, detail: "", descriptor: [] };
      },
      cancelMediaExport: async (...args: unknown[]) => { cancelled.push(args); release?.(); },
      takeMediaExportChunk: async () => { throw new Error("cancelled operation must not collect"); },
    });
    const pending = send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() });
    await polling;
    await send("2", { kind: "cancel", cancelSeq: 1n });
    expect((await pending)[0]?.kind).toBe("error");
    expect(cancelled).toEqual([[2, handle]]);
    expect(polls).toBe(2);
  });

  test("refuses every foreign export authority and cancels only its own admitted generation", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    for (const field of ["app_instance_id", "parent_document_id", "operation_id", "base_revision", "generation"]) {
      const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
      const value = handle[field], foreign = { ...handle, [field]: typeof value === "bigint" ? value + 1n : typeof value === "number" ? value + 1 : "foreign" };
      const cancelled: unknown[] = [];
      Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
        readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
        submitMediaExport: async () => handle,
        pollMediaExport: async () => ({ handle: foreign, state: "complete", applied_progress: 3n, checkpoint_available: false, mime_type: row.mimeType, total_bytes: 3n, detail: "", descriptor: row.descriptor }),
        cancelMediaExport: async (...args: unknown[]) => { cancelled.push(args); },
        takeMediaExportChunk: async () => { throw new Error("foreign completion must not collect bytes"); },
      });
      const frames = await send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() });
      expect(frames[0]?.kind).toBe("error");
      expect(cancelled).toEqual([[2, handle]]);
    }
  });

  for (const cancelLate of [false, true]) test(`keeps explicit export time policy past the output page count${cancelLate ? " until cancellation" : " until completion"}`, async () => {
    const row = fixture.export;
    const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
    const validate = new Ajv().compile(schema.$defs.ExportOperationPolicy);
    expect(validate(row.operationPolicy)).toBe(true);
    expect(validate({ ...row.operationPolicy, maximumStallMs: 0 })).toBe(false);
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    let now = 0, polls = 0, cancels = 0;
    const timing = { now: () => now, yieldTurn: async (delayMs: number) => {
      now += delayMs;
      if (cancelLate && polls === row.longRunningPolls) await send("2", { kind: "cancel", cancelSeq: 1n });
    } };
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }), timing);
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async () => handle,
      pollMediaExport: async () => ({ handle, state: cancels ? "cancelled" : ++polls > row.longRunningPolls ? "complete" : "running", applied_progress: BigInt(polls), checkpoint_available: false, mime_type: row.mimeType, total_bytes: 0n, detail: "", descriptor: row.descriptor }),
      cancelMediaExport: async () => { cancels++; },
      takeMediaExportChunk: async () => ({ handle, data: new Uint8Array(), terminal: true }),
    });
    const frames = await send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() });
    expect(frames[0]?.kind).toBe(cancelLate ? "error" : "exported");
    expect(polls).toBeGreaterThan(8192);
    expect(cancels).toBe(cancelLate ? 1 : 0);
    expect(now).toBe(row.longRunningPolls * row.operationPolicy.pollIntervalMs);
  });

  test("enforces the explicit export deadline and cancels the real admitted handle", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    let now = 0, polls = 0;
    const cancelled: unknown[] = [];
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }), { now: () => now, yieldTurn: async () => { now = row.operationPolicy.maximumStallMs; } });
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async () => handle,
      pollMediaExport: async () => { polls++; return { handle, state: "running", applied_progress: BigInt(polls), checkpoint_available: false, mime_type: "", total_bytes: 0n, detail: "", descriptor: [] }; },
      cancelMediaExport: async (...args: unknown[]) => { cancelled.push(args); },
      takeMediaExportChunk: async () => { throw new Error("expired operation must not collect bytes"); },
    });
    const frames = await send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() });
    expect(frames[0]).toEqual(expect.objectContaining({ kind: "error", code: "budget.exceeded" }));
    expect(cancelled).toEqual([[2, handle]]);
    expect(polls).toBe(1);
  });

  test("keeps descriptor metadata capacity separate from output chunk capacity", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    const descriptor = Array.from({ length: row.largeDescriptorBytes }, (_, index) => index % 256);
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async () => handle,
      pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 0n, checkpoint_available: false, mime_type: row.mimeType, total_bytes: 0n, detail: "", descriptor }),
      cancelMediaExport: async () => { throw new Error("valid metadata must not cancel"); },
      takeMediaExportChunk: async () => ({ handle, data: new Uint8Array(), terminal: true }),
    });
    const frame = (await send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() }))[0];
    expect(frame?.kind).toBe("exported");
    expect(frame?.kind === "exported" && Array.from(frame.descriptor)).toEqual(descriptor);
  });

  test("cancels completed native output ownership while chunk collection is in progress", async () => {
    const row = fixture.export;
    const handle = { ...row.handle, base_revision: BigInt(row.handle.base_revision), operation_id: BigInt(row.handle.operation_id), generation: BigInt(row.handle.generation) };
    let cancelled = false, reads = 0;
    const cancellations: unknown[] = [];
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }), { now: () => 0, yieldTurn: async () => { await send("2", { kind: "cancel", cancelSeq: 1n }); } });
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentIdentity: async () => ({ ...row.identity, base_revision: BigInt(row.identity.base_revision) }),
      submitMediaExport: async () => handle,
      pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 3n, checkpoint_available: false, mime_type: row.mimeType, total_bytes: 3n, detail: "", descriptor: row.descriptor }),
      cancelMediaExport: async (...args: unknown[]) => { cancellations.push(args); cancelled = true; },
      takeMediaExportChunk: async () => { reads++; if (cancelled) throw new Error("native completed output was retired by exact-handle cancellation"); return { handle, data: Uint8Array.from(row.chunks[0]), terminal: false }; },
    });
    const frame = (await send("2", { kind: "exportMedia", port: row.port, document: new Uint8Array(), documentSpr: new Uint8Array() }))[0];
    expect(frame).toEqual(expect.objectContaining({ kind: "error", code: "budget.exceeded" }));
    expect(cancellations).toEqual([[2, handle]]);
    expect(reads).toBe(2);
  });
});

test("retains exact explicit caller context through deferred preparation and committed dispatch", async () => {
  const seen: ShellInputActionV1[] = [];
  const {send}=harness(async action => {seen.push(action as ShellInputActionV1);return {kind:"applied"} as InputOutcomeV1;});
  const context={locale:"de",terminology:"reuse",windowId:"note-a::editor"} as const;
  const prepared=await send("2",{kind:"pureCommand",capabilityId:"note.note.cmd.refresh",input:{},context});
  expect(prepared[0].kind).toBe("emit");
  if(prepared[0].kind!=="emit")throw new Error("expected emit");
  const plan=JSON.parse(new TextDecoder().decode(prepared[0].ops.document[0]));
  expect(plan.context).toEqual(context);
  expect(seen).toHaveLength(0);
  await send("2",{kind:"transactionPrepare",txnId:"context",ops:prepared[0].ops,origin:{kind:"agent",principal:"agent:test",invocationId:"ctx"}});
  await send("2",{kind:"transactionCommit",txnId:"context"});
  expect(seen[0].callerViewState).toEqual(context);
  expect(seen[0].provenance?.windowId).toBe("note-a::editor");
  const foreign=await send("2",{kind:"pureCommand",capabilityId:"note.note.cmd.refresh",input:{},context:{...context,windowId:"note-b::editor"}});
  expect(foreign[0].kind).toBe("error");
  const foreignMode=await send("2",{kind:"pureCommand",capabilityId:"note.note.cmd.refresh",input:{},context:{...context,activeModeId:"foreign"}});
  expect(foreignMode[0].kind).toBe("error");
});

test("projects explicit caller windows into genuine retained guest surface authority",()=>{
 const actual={locale:"en",terminology:"native",activeModeId:"review",windowId:"editor",activeWindowKindId:"editor",windowInstances:[{id:"editor",windowKindId:"editor"}],sessionIdentity:{userId:"user-a",displayName:"A"}} as const;
 const caller={locale:"de",terminology:"reuse",activeModeId:"review",windowId:"note-a::editor",windowInstances:[{id:"note-a::editor",windowKindId:"editor"}]} as const;
 const projected=ownedCallerViewContextV1(caller,actual,"note-a",["note-a","note-b"]);
 expect(projected).toEqual({...actual,...caller,windowId:"editor",windowInstances:actual.windowInstances});
 expect(ownedCallerViewContextV1({...caller,windowId:"note-b::editor"},actual,"note-a",["note-a","note-b"])).toBeNull();
 expect(ownedCallerViewContextV1({...caller,activeModeId:"other"},actual,"note-a",["note-a","note-b"])).toBeNull();
 expect(ownedCallerViewContextV1({...caller,sessionIdentity:{userId:"user-b",displayName:"B"}},actual,"note-a",["note-a","note-b"])).toBeNull();
});

describe("document transfer is shell-owned however it is addressed", () => {
  const owner = { pluginId: "p", app: { id: "a", commands: [{ id: "exportArtifactDocument" }] } };
  const address = (commandId: string) => ({ owner: { app: { pluginId: "p", appId: "a" } }, commandId }) as never;
  test("an action-declared export or import carries no address and is shell-performed", () => {
    expect(shellPerformsDocumentTransferV1({ action: "exportArtifactDocument" }, owner)).toBe(true);
    expect(shellPerformsDocumentTransferV1({ action: "importArtifactDocument" }, owner)).toBe(true);
  });
  test("a declared command address is shell-performed, an undeclared one is left to the refusal", () => {
    expect(shellPerformsDocumentTransferV1({ action: "exportArtifactDocument", commandAddress: address("exportArtifactDocument") }, owner)).toBe(true);
    expect(shellPerformsDocumentTransferV1({ action: "importArtifactDocument", commandAddress: address("importArtifactDocument") }, owner)).toBe(false);
  });
  test("other verbs are never document transfer", () => {
    expect(shellPerformsDocumentTransferV1({ action: "setStock" }, owner)).toBe(false);
  });
});


test("bound windows remain owned through prepare and commit", async () => {
  const actions: any[] = [];
  const { send, ownership } = harness(async action => { actions.push(action); return { kind: "applied", inputSeq: 1 }; });
  const windows = new Set(["note-a::editor", "note-a::aux"]);
  ownership.current = (instance: string, plugin: string, window: string) => instance === "2" && plugin === "note" && windows.has(window);
  for (const row of fixture.boundWindows) {
    const frame = (await send("2", { kind: "pureCommand", capabilityId: "note.note.cmd.refresh", input: {}, ownerPluginId: "note", ownerWindowId: row.window }))[0];
    expect(frame?.kind).toBe(row.accepted ? "emit" : "error");
    if (frame?.kind !== "emit") continue;
    const plan = JSON.parse(new TextDecoder().decode(frame.ops.document[0]));
    const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
    expect(new Ajv().compile(schema.$defs.DeferredPlan)(plan)).toBe(true);
    expect(plan.ownerWindowId).toBe(row.window);
    expect((await send("2", { kind: "transactionPrepare", txnId: row.window, ops: frame.ops }))[0]?.kind).toBe("transactionPrepared");
    expect((await send("2", { kind: "transactionCommit", txnId: row.window }))[0]?.kind).toBe("transactionCommitted");
    expect(actions.at(-1).provenance.windowId).toBe(row.window);
  }
  const frame = (await send("2", { kind: "pureCommand", capabilityId: "note.note.cmd.refresh", input: {}, ownerPluginId: "note", ownerWindowId: "note-a::aux" }))[0];
  if (frame?.kind !== "emit") throw new Error("expected plan");
  const dispatched = actions.length;
  windows.delete("note-a::aux");
  expect((await send("2", { kind: "transactionPrepare", txnId: "closed", ops: frame.ops }))[0]?.kind).toBe("error");
  expect(actions).toHaveLength(dispatched);
  windows.add("note-a::aux");
  expect((await send("2", { kind: "transactionPrepare", txnId: "closed", ops: frame.ops }))[0]?.kind).toBe("transactionPrepared");
  windows.delete("note-a::aux");
  expect((await send("2", { kind: "transactionCommit", txnId: "closed" }))[0]?.kind).toBe("error");
  expect((await send("2", { kind: "pureCommand", capabilityId: "note.note.cmd.refresh", input: {}, ownerPluginId: "note", ownerWindowId: "note-a::guessed" }))[0]?.kind).toBe("error");
  expect((await send("2", { kind: "pureCommand", capabilityId: "note.note.cmd.refresh", input: {}, ownerPluginId: "note", ownerWindowId: "note-a::editor", context: { locale: "en", terminology: "native", windowId: "note-b::editor" } }))[0]?.kind).toBe("error");
  expect(actions).toHaveLength(dispatched);
});

test("channel accepts only a complete window owner", () => {
  const decode = (owner: object) => decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({ version: 1, kind: "pureCommand", capabilityId: "note.note.cmd.refresh", input: {}, ...owner })));
  const complete = { ownerPluginId: "note", ownerWindowId: "note-a::editor", ownerArtifactRef: "note:note:2" };
  expect(decode(complete)).toMatchObject(complete);
  for (const value of [{ ownerPluginId: "note" }, { ownerWindowId: "editor" }, { ownerPluginId: "note", ownerWindowId: "editor" }, { ...complete, ownerPluginId: "" }, { ...complete, ownerArtifactRef: null }]) expect(() => decode(value)).toThrow();
});

test("the mounted window kind owns the scoped command throughout preparation and commit", async () => {
  const actions: unknown[] = [];
  const {send, ownership} = harness(async action => { actions.push(action); return {kind: "applied", inputSeq: 1}; });
  const kinds = new Map<string, string>(fixture.boundWindowKinds.map((row: {window: string; kind: string}) => [row.window, row.kind]));
  ownership.current = (instance, plugin, window, kind) => instance === "2" && plugin === "note" && kinds.has(window) && (kind === undefined || kind === kinds.get(window));
  using db = new Database(":memory:");
  const matches = db.query<{allowed: number}, [string, string]>("select (?1 = ?2) as allowed");
  for (const row of fixture.boundWindowKinds) {
    expect(matches.get(row.kind, "details")?.allowed).toBe(Number(row.expected));
    const frame = (await send("2", {kind: "pureCommand", capabilityId: "note.note.inspectRow", input: {}, ownerPluginId: "note", ownerWindowId: row.window}))[0];
    expect(frame?.kind).toBe(row.expected ? "emit" : "error");
    const contextual = (await send("2", {kind: "pureCommand", capabilityId: "note.note.inspectRow", input: {}, context: {locale: "en", terminology: "native", windowId: row.window}}))[0];
    expect(contextual?.kind).toBe(row.expected ? "emit" : "error");
    if (frame?.kind !== "emit") continue;
    expect((await send("2", {kind: "transactionPrepare", txnId: "exact-kind", ops: frame.ops}))[0]?.kind).toBe("transactionPrepared");
    kinds.set(row.window, "editor");
    expect((await send("2", {kind: "transactionCommit", txnId: "exact-kind"}))[0]?.kind).toBe("error");
    expect(actions).toHaveLength(0);
    kinds.set(row.window, row.kind);
    expect((await send("2", {kind: "transactionPrepare", txnId: "exact-kind", ops: frame.ops}))[0]?.kind).toBe("transactionPrepared");
    expect((await send("2", {kind: "transactionCommit", txnId: "exact-kind"}))[0]?.kind).toBe("transactionCommitted");
    expect(actions).toEqual([{controllerId: "note-controller", action: "inspectRow", args: {}, provenance: {origin: "agent", windowId: row.window, causedBy: null}}]);
  }
});


test("committed document identities and bridge program handles retain their distinct owners", () => {
  const db = new Database(":memory:");
  db.run("CREATE TABLE owners(plugin TEXT, app TEXT, instance INTEGER, document TEXT, committed INTEGER)");
  for (const entry of fixture.documentOwners.entries) db.run("INSERT INTO owners VALUES (?, ?, ?, ?, ?)", [entry.session.pluginId, entry.session.app.id, entry.session.instanceId, entry.documentId, Number(entry.committed)]);
  const owners = new Map<string, (typeof fixture.documentOwners.entries)[number]>();
  fixture.documentOwners.entries.forEach((entry: (typeof fixture.documentOwners.entries)[number], index: number) => {
    owners.set(String(index), entry);
    if (entry.committed) commitDocumentCensusV1(owners, entry);
  });
  for (const row of fixture.documentOwners.cases) {
    const matches = db.query("SELECT document FROM owners WHERE plugin = ? AND app = ? AND instance = ? AND committed = 1").all(row.pluginId, row.appId, row.instanceId) as { document: string }[];
    const expected = matches.length === 1 ? matches[0].document : null;
    expect(expected).toBe(row.expected);
    expect(committedDocumentIdV1(owners, row.pluginId, row.appId, row.instanceId) ?? null).toBe(expected);
    const [published] = spawnedBridgeCensusV1({ ...row, windowIds: [] }, [], null);
    expect(published.artifactRef).toBe(`${row.pluginId}:${row.appId}:${row.instanceId}`);
  }
  db.close();
});

const ownerCorpus = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/🪪️owner/🔣️.json", import.meta.url), "utf8"));

test("every owner-bound call needs the complete live owner of the shared corpus", async () => {
  const { raw, ownership } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
  const live = ownerCorpus.live;
  ownership.current = (instance, plugin, window) => instance === live.instanceId && plugin === live.pluginId && live.windowIds.includes(window);
  const owner = { type: "object", additionalProperties: false, required: ["ownerPluginId", "ownerWindowId", "ownerArtifactRef"], properties: { ownerPluginId: { const: live.pluginId }, ownerWindowId: { enum: live.windowIds }, ownerArtifactRef: { const: live.artifactRef } } };
  const oracle = new Ajv().compile(owner);
  expect(spawnedBridgeCensusV1({ ...live, instanceId: Number(live.instanceId) }, [], null)[0]!.artifactRef).toBe(live.artifactRef);
  for (const kind of ownerCorpus.ownerBoundKinds) for (const row of ownerCorpus.owned) {
    expect(oracle(row.owner)).toBe(row.accepted);
    let refused: boolean;
    try {
      const command = decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({ version: 1, ...kind, ...row.owner })));
      const frame = (await raw(live.instanceId, command))[0]!;
      refused = frame.kind === "error" && frame.message.includes("do not own this call");
    } catch {
      refused = true;
    }
    expect([kind.kind, row.name, !refused]).toEqual([kind.kind, row.name, row.accepted]);
  }
});

test("every read of the shared corpus answers the same frame as the wgpu shell", async () => {
  const corpus = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json", import.meta.url), "utf8"));
  for (const read of corpus.reads) {
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    const answer = read.answer;
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, {
      readAppDocumentPack: async () => ({ pack: Uint8Array.from(answer.pack), spr: Uint8Array.from(answer.spr) }),
      readStoreState: async () => ({ ops: answer.ops, pack: Uint8Array.from(answer.pack), spr: Uint8Array.from(answer.spr) }),
      readWindowConfigPacks: async () => answer.windows.map((entry: any) => ({ window_id: entry.windowId, window_kind_id: entry.windowKindId, envelope_pack: entry.envelope })),
      readAppChildHeads: async () => answer.members.map((entry: any) => ({ slot: entry.slot, child_id: entry.childId, head_pack: entry.pack })),
      readDecodedState: async (_instance: number, query: unknown) => { expect(query).toEqual(read.query); return answer.state; },
      readSnapshotPack: async (_instance: number, query: unknown) => { expect(query).toEqual(read.query); return Uint8Array.from(answer.bytes); },
    });
    const command = decodeShellAppCommand(new TextEncoder().encode(JSON.stringify({ version: 1, kind: read.kind, ...(read.query ? { query: read.query } : {}) })));
    expect([read.name, shellAppFrameToJson((await send("2", command))[0]!)]).toEqual([read.name, { version: 1, ...read.frame }]);
  }
});

test("every committed run of the shared corpus answers and follows its load like the wgpu shell", async () => {
  const corpus = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json", import.meta.url), "utf8"));
  for (const [index, run] of corpus.commits.entries()) {
    const inputSeq = 9_000_000 + index;
    let finish = (_settled: string): void => {};
    const { send } = harness(async (action: any) => {
      if (run.loadsDocument) {
        noteShellInputCauseV1({ inputSeq, origin: "agent", causedBy: null }, action.args);
        noteShellOperationCauseV1("note", 2, BigInt(inputSeq), inputSeq);
        finish = (settled) => settleShellOperationCauseV1("note", 2, BigInt(inputSeq), settled === "refused");
      }
      return { kind: "applied", inputSeq, ...(run.output === null ? {} : { output: run.output }) };
    });
    const preview = (await send("2", { kind: "pureCommand", capabilityId: fixture.commandCases[0].id, input: {} }))[0];
    if (preview?.kind !== "emit") throw new Error("command must prepare");
    await send("2", { kind: "transactionPrepare", txnId: `run-${index}`, ops: preview.ops });
    const committed = (await send("2", { kind: "transactionCommit", txnId: `run-${index}` }))[0]!;
    expect([run.name, shellAppFrameToJson(committed)]).toEqual([run.name, { version: 1, kind: "transactionCommitted", txnId: `run-${index}`, editId: "edit-8", ...(run.loadsDocument ? { followUp: true } : {}), ...(run.output === null ? {} : { output: run.output }) }]);
    for (const poll of run.polls) {
      if (poll.settle) finish(poll.settle);
      const answered = shellAppFrameToJson((await send("2", { kind: "readDecodedState", query: { followUp: `run-${index}` } }))[0]!) as any;
      expect([run.name, answered.state.state]).toEqual([run.name, poll.state]);
    }
  }
});

test("every mode switch of the shared corpus moves the same session as the wgpu shell", async () => {
  const { modes } = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json", import.meta.url), "utf8"));
  const { ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
  ports.sessionRef.current.instanceId = modes.primary;
  ports.spawnedAppsRef.current = modes.spawned.map((instanceId: number) => ({ id: `spawned-${instanceId}`, instanceId, pluginId: "note", appId: "note" }));
  const declared = modes.declared.map((id: string) => ({ id }));
  Object.assign(ports.sessionRef.current.app, { modes: declared });
  Object.assign(ports.loadedPluginsRef.current[0]!.manifest.apps[0]!, { modes: declared });
  const targets: (string | null)[] = [];
  const route = createAgentArtifactRouteV1({
    ...ports,
    changeMode: ({ spawnedId }: { spawnedId: string | null }) => { targets.push(spawnedId); return true; },
  } as unknown as Parameters<typeof createAgentArtifactRouteV1>[0]);
  for (const row of modes.cases) {
    const [frame] = await route({ seq: 1n, instanceId: String(row.instance), command: { kind: "viewRun", modeId: row.mode } }, () => {});
    const expected = row.target === null ? [] : [row.target === "primary" ? null : `spawned-${row.instance}`];
    expect([row.name, targets.splice(0), frame?.kind]).toEqual([row.name, expected, row.target === null ? "error" : "state"]);
  }
});

test("every history head of the shared corpus is the one the wgpu shell and the gateway stamp", async () => {
  const { heads } = JSON.parse(readFileSync(new URL("../../../../../../🌉️mcp/🧪️tests/📖️shell-reads/🔣️.json", import.meta.url), "utf8"));
  for (const row of heads) {
    const { send, ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    Object.assign(ports.loadedPluginsRef.current[0]!.handle, { readHistory: async () => ({ cursor: 3, upserts: row.upserts }) });
    const frame = shellAppFrameToJson((await send("2", { kind: "readHistory" }))[0]!) as any;
    expect([row.name, frame.headEditId]).toEqual([row.name, row.head]);
  }
});


test("agent calls resolve colliding instance numbers using the mounted program owner", async () => {
  const cases = JSON.parse(readFileSync(new URL("../🧪️fixtures/program-owners.json", import.meta.url), "utf8"));
  using db = new Database(":memory:");
  const owner = db.query<{ pluginId: string }, [string, number, string | null, string | null, string | null]>(
    "select value ->> '$.pluginId' as pluginId from json_each(?1) where value ->> '$.instanceId' = ?2 and (?3 is null or (value ->> '$.pluginId' = ?3 and (value ->> '$.pluginId') || ':' || (value ->> '$.appId') || ':' || ?2 = ?4 and value ->> '$.windowId' = ?5))",
  );
  for (const reverse of [false, true]) {
    const { ports } = harness(async () => ({ kind: "applied", inputSeq: 1 }));
    ports.sessionRef.current.instanceId = cases.programs[0].instanceId;
    if (reverse) ports.spawnedAppsRef.current.reverse();
    const seen: string[] = [];
    const note = ports.loadedPluginsRef.current[0]!;
    const historyOf = (pluginId: string) => async () => {
      seen.push(pluginId);
      return { cursor: 0, upserts: [] };
    };
    ports.loadedPluginsRef.current = [
      { manifest: { apps: [ports.sessionRef.current.app], commands: [] }, handle: { pluginId: "host", readHistory: historyOf("host") } },
      { ...note, handle: { ...note.handle, readHistory: historyOf("note") } },
    ];
    const route = createAgentArtifactRouteV1({
      ...ports,
      ownsWindow: (instance: string, plugin: string, window: string) => cases.programs.some((entry: { instanceId: number; pluginId: string; windowId: string }) => String(entry.instanceId) === instance && entry.pluginId === plugin && entry.windowId === window),
      viewStateOf: () => { seen.push("view"); return null; },
      changeMode: ({ pluginId }: { pluginId: string }) => { seen.push(pluginId); return true; },
    } as unknown as Parameters<typeof createAgentArtifactRouteV1>[0]);
    for (const { instanceId, expected, ...command } of cases.calls) {
      const matches = owner.all(JSON.stringify(cases.programs), instanceId, command.ownerPluginId ?? null, command.ownerArtifactRef ?? null, command.ownerWindowId ?? null);
      expect(matches.length === 1 ? matches[0]!.pluginId : null).toBe(expected);
      const frame = (await route({ seq: 1n, instanceId: String(instanceId), command }, () => {}))[0];
      expect(seen.splice(0)).toEqual(expected === null ? [] : [expected]);
      expect(frame?.kind === "error").toBe(expected === null);
    }
  }
});
