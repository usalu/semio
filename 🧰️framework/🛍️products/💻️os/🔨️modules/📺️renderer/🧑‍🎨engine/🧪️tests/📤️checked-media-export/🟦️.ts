/** 📤️ Checked exports bind the saved source and drain their exact operation before delivery. */
import { describe, expect, it } from "vitest";
import Ajv2020 from "ajv/dist/2020";
import { createActor, createMachine } from "xstate";
import fixture from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";
import declarations from "./📜️declarations.json";
import exportMediaFixture from "../../../../../../../🔨️modules/🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions/export-media.fixture.json";
import cancellation from "./🩺️cancellation.json";
import scopeFixture from "../../../../🔌️plugin/🪟️window-kits/🎬️media/🧬️contract/window-scope.fixture.json";
import declarationSchema from "./🧬️schema/📜️declarations.json";
import operationPolicySchema from "../../🎬️media/🚚️lifecycle/🧬️schema/🔣️.json";
import agentRouteSchema from "../../🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/🧬️schema/🔣️.json";
import { EXPORT_MEDIA_FILE_ACTION_ID, EXPORT_SNAPSHOT_FILE_ACTION_ID, OPEN_ARTIFACT_FILE_ACTION_ID, SAVE_ARTIFACT_FILE_ACTION_ID, type AppDefinition } from "@semio-tech/framework";
import { matchesGeneratedMediaImportV1 } from "../../🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";
import generatedImport from "./generated-import.fixture.json";
import naturalExport from "./natural-save-codec-cases.json";
import naturalExportSchema from "./🧬️schema/natural-save-codec.schema.json";
import { declaredMediaFileExportV1, declaredNaturalMediaFileExportV1, selectedMediaFileVariantV1, downloadDeclaredMediaFileV1, mediaFileDescriptorMatchesV1, playbackFileSelectionV1 } from "../../🎬️media/📤️file/🟦️.ts";
import { encodePackValue } from "@semio-tech/framework/packs";
import { MEDIA_PLAYBACK_OUTPUT_PORT } from "../../../../🔌️plugin/🪟️window-kits/🎬️media/🟦️.ts";
import { collectMediaExportBytes, receiveMediaExportBytes, MEDIA_EXPORT_OPERATION_POLICY, type MediaExportBytes, type MediaTransportPort } from "../../🎬️media/🚚️lifecycle/🟦️.ts";
import type { MediaExportHandle, MediaExportStatus } from "@semio-tech/framework-os";

describe("checked media export lifecycle", () => {
  it("only imports generated media into an exact binary editor declaration", () => {
    for (const row of generatedImport.cases) {
      const format = {
        ...generatedImport.format,
        formatKind: row.formatKind ?? generatedImport.format.formatKind,
        mediaType: row.mediaType ?? generatedImport.format.mediaType,
        binary: row.binary ?? generatedImport.format.binary,
      };
      const command = (id: string, mediaType: string) => ({ id, args: Object.entries({ ...format, mediaType }).map(([id, value]) => ({ id, default: value })) });
      const app = {
        role: row.role ?? "editor", windowKinds: [],
        commands: [command(OPEN_ARTIFACT_FILE_ACTION_ID, row.openMediaType ?? format.mediaType), command(SAVE_ARTIFACT_FILE_ACTION_ID, format.mediaType)],
        io: { importFormats: row.importable === false ? [] : [format.formatKind], exportFormats: [format.formatKind] },
      } as unknown as AppDefinition;
      expect(matchesGeneratedMediaImportV1(app, generatedImport.format), row.id).toBe(row.expected);
    }
  });

  it("uses the retained byte-stream owner for the exact text IFC natural codec", () => {
    expect(new Ajv2020({strict:true}).compile(naturalExportSchema)(naturalExport)).toBe(true);
    for (const row of naturalExport.cases) {
      const port = { ...declarations.port, id: row.port ?? naturalExport.port, direction: row.direction ?? "out" };
      const format = {...naturalExport.format, binary: row.binary ?? naturalExport.format.binary};
      const defaults = {
        outputPort: port.id, filename: row.filename ?? "document.ifc",
        mediaType: row.mediaType ?? format.mediaType, formatKind: row.formatKind ?? format.formatKind,
      };
      const args = Object.entries(defaults).map(([id, value]) => ({ id, default: value }));
      const app = { commands: row.missing ? [] : [{ id: EXPORT_MEDIA_FILE_ACTION_ID, args }], io: { ports: [port] } } as unknown as AppDefinition;
      const declaration = declaredNaturalMediaFileExportV1(app, format, naturalExport.filename);
      expect(declaration, row.id).toEqual(row.eligible ? {...defaults, filename: naturalExport.filename, portMediaType: port.mediaType} : null);
      if (declaration !== null) {
        expect(mediaFileDescriptorMatchesV1({portId: port.id, mediaType: port.mediaType, wire: {kind:"binary", format_kind: format.formatKind}}, declaration)).toBe(true);
      }
    }
  });
  it("validates neutral vectors independently", () => {
    expect(new Ajv2020({ strict: true }).compile(schema)(fixture)).toBe(true);
    expect(new Ajv2020({ strict: true }).compile(declarationSchema)(declarations)).toBe(true);
    expect(new Ajv2020({ strict: true }).compile(operationPolicySchema)(MEDIA_EXPORT_OPERATION_POLICY)).toBe(true);
    expect(MEDIA_EXPORT_OPERATION_POLICY).toEqual(agentRouteSchema.$defs.ExportOperationPolicy.const);
  });
  it("binds static action metadata to one declared output and binary descriptor", () => {
    expect(EXPORT_MEDIA_FILE_ACTION_ID).toBe(declarations.actionId);
    const app = { commands: [{ id: declarations.actionId, args: Object.entries(declarations.defaults).map(([id, value]) => ({ id, default: value })) }], windowKinds: [], io: { ports: [declarations.port] } } as unknown as AppDefinition;
    const declaration = declaredMediaFileExportV1(app, EXPORT_MEDIA_FILE_ACTION_ID);
    expect(declaration).toEqual({ ...declarations.defaults, portMediaType: declarations.port.mediaType });
    expect(mediaFileDescriptorMatchesV1(declarations.descriptor, declaration!)).toBe(true);
    for (const descriptor of [{ ...declarations.descriptor, portId: "foreign" }, { ...declarations.descriptor, wire: { kind: "document", schema: "3d.mesh" } }, { ...declarations.descriptor, mediaType: { class: "twoD", form: "raster" } }]) expect(mediaFileDescriptorMatchesV1(descriptor, declaration!)).toBe(false);
    for (const filename of declarations.rejectedFilenames) {
      const invalid = structuredClone(app);
      invalid.commands[0]!.args.find(arg => arg.id === "filename")!.default = filename;
      expect(declaredMediaFileExportV1(invalid, EXPORT_MEDIA_FILE_ACTION_ID)).toBeNull();
    }
    expect(declaredMediaFileExportV1({ ...app, commands: [...app.commands, ...app.commands] }, EXPORT_MEDIA_FILE_ACTION_ID)).toEqual(declaration);
    const conflicting = structuredClone(app.commands[0]!);
    conflicting.args.find(arg => arg.id === "outputPort")!.default = "other:out";
    expect(declaredMediaFileExportV1({ ...app, commands: [...app.commands, conflicting] }, EXPORT_MEDIA_FILE_ACTION_ID)).toBeNull();
    expect(declaredMediaFileExportV1({ ...app, io: { ...app.io!, ports: [{ ...app.io!.ports[0]!, direction: "in" }] } }, EXPORT_MEDIA_FILE_ACTION_ID)).toBeNull();
    expect(declaredMediaFileExportV1({ ...app, io: { ...app.io!, ports: [] } }, EXPORT_MEDIA_FILE_ACTION_ID)).toBeNull();
  });
  it("binds qualified media commands to their declared output port", () => {
    for (const row of exportMediaFixture.cases) {
      if (row.id === "exportPlaybackFile" || row.id === "exportSnapshotFile") continue;
      const port = { ...declarations.port, id: row.port ?? "geometry:out" };
      const args = Object.entries({ ...declarations.defaults, outputPort: port.id }).map(([id, value]) => ({ id, default: value }));
      const app = { commands: [{ id: row.id, args }], io: { ports: [port] } } as unknown as AppDefinition;
      expect(declaredMediaFileExportV1(app, row.id as any) !== null, row.id).toBe(row.action);
    }
    const port = { ...declarations.port, id: "geometry:obj" };
    const args = Object.entries({ ...declarations.defaults, outputPort: port.id }).map(([id, value]) => ({ id, default: value }));
    const app = { commands: [{ id: "exportMediaFile:geometry:obj", args }], io: { ports: [port] } } as unknown as AppDefinition;
    expect(declaredMediaFileExportV1(app, "exportMediaFile:geometry:obj")).toMatchObject({ outputPort: port.id });
    for (const id of ["exportMediaFile:", "exportMediaFile:geometry/obj", "exportMediaFile:other", "exportMediaFile:" + "a".repeat(129)]) {
      const candidate = { ...app, commands: [{ id, args }] } as unknown as AppDefinition;
      expect(declaredMediaFileExportV1(candidate, id as any)).toBeNull();
    }
  });
  it("reserves the playback output for its scoped export", () => {
    const port = { ...declarations.port, id: MEDIA_PLAYBACK_OUTPUT_PORT };
    const args = Object.entries({ ...declarations.defaults, outputPort: port.id }).map(([id, value]) => ({ id, default: value }));
    const id = `exportMediaFile:${port.id}` as const;
    const app = { commands: [{ id, args }, { id: "exportPlaybackFile", args }, { id: "keepPlaybackArtifact", args }], io: { ports: [port] } } as unknown as AppDefinition;
    expect(declaredMediaFileExportV1(app, id)).toBeNull();
    expect(declaredMediaFileExportV1(app, "exportPlaybackFile")?.outputPort).toBe(port.id);
    expect(declaredMediaFileExportV1(app, "keepPlaybackArtifact")?.outputPort).toBe(port.id);
    expect(declaredMediaFileExportV1({ ...app, io: { ports: [{ ...port, id: "other" }] } } as unknown as AppDefinition, "keepPlaybackArtifact")).toBeNull();
  });
  it("validates declared generic variants", () => {
    const id = "exportMediaFile:geometry:out";
    const field = { id: "variant", default: "0", schema: { kind: "string", options: [{ value: "0" }, { value: "1" }] } };
    const app = { commands: [{ id, args: [field] }] } as unknown as AppDefinition;
    expect(selectedMediaFileVariantV1(app, id)).toBe(0);
    expect(selectedMediaFileVariantV1(app, id, { variant: "1" })).toBe(1);
    for (const variant of ["2", "01", "1\n", 1, null]) expect(selectedMediaFileVariantV1(app, id, { variant })).toBeNull();
    const absent = { commands: [{ id, args: [] }] } as unknown as AppDefinition;
    expect(selectedMediaFileVariantV1(absent, id)).toBe(0);
    expect(selectedMediaFileVariantV1(absent, id, { variant: "0" })).toBeNull();
    const duplicate = { commands: [{ id, args: [field, field] }] } as unknown as AppDefinition;
    expect(selectedMediaFileVariantV1(duplicate, id)).toBeNull();
  });
  it("resolves mesh and current snapshot actions independently on the same app", () => {
    expect(EXPORT_SNAPSHOT_FILE_ACTION_ID).toBe(declarations.snapshot.actionId);
    const rows = [[EXPORT_MEDIA_FILE_ACTION_ID, declarations], [EXPORT_SNAPSHOT_FILE_ACTION_ID, declarations.snapshot]] as const;
    const app = { commands: rows.map(([id, row]) => ({ id, args: Object.entries(row.defaults).map(([id, value]) => ({ id, default: value })) })), windowKinds: [], io: { ports: rows.map(([, row]) => row.port) } } as unknown as AppDefinition;
    for (const [id, row] of rows) {
      const result = declaredMediaFileExportV1(app, id);
      expect(result).toEqual({ ...row.defaults, portMediaType: row.port.mediaType });
      expect(mediaFileDescriptorMatchesV1(row.descriptor, result!)).toBe(true);
    }
    expect(declaredMediaFileExportV1({ ...app, commands: [app.commands[0]!] }, EXPORT_SNAPSHOT_FILE_ACTION_ID)).toBeNull();
  });
  it("saves the same playback window and committed configuration token", async () => {
    const owner = { windowId: scopeFixture.windowId, instanceId: fixture.instanceId, controllerId: "room" };
    const args = { windowId: owner.windowId, parentDocumentId: fixture.documentId, revision: fixture.revision, generation: fixture.generation, variant: 17, windowConfigGeneration: scopeFixture.windowConfigGeneration };
    const selection = playbackFileSelectionV1(args, owner)!;
    expect(playbackFileSelectionV1({ ...args, windowId: "foreign" }, owner)).toBeNull();
    for (const windowConfigGeneration of scopeFixture.invalid) expect(playbackFileSelectionV1({ ...args, windowConfigGeneration }, owner)).toBeNull();
    const identity = { app_instance_id: fixture.instanceId, parent_document_id: fixture.documentId, base_revision: BigInt(fixture.revision) };
    const handle = { ...identity, operation_id: 9n, generation: BigInt(fixture.generation) };
    const submitted: unknown[][] = [];
    const declaration = { ...declarations.defaults, outputPort: MEDIA_PLAYBACK_OUTPUT_PORT, portMediaType: { class: "threeD" as const, form: "mesh" as const } };
    const descriptor = { ...declarations.descriptor, portId: MEDIA_PLAYBACK_OUTPUT_PORT };
    let pages = 0;
    const port = {
      readAppDocumentIdentity: async () => identity,
      submitMediaExport: async (...values: Parameters<MediaTransportPort["submitMediaExport"]>) => { submitted.push(values); return handle; },
      pollMediaExport: async (): Promise<MediaExportStatus> => ({ handle, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: declaration.mediaType, total_bytes: 0n, detail: "", descriptor: [...encodePackValue(descriptor)] }),
      takeMediaExportChunk: async () => { pages++; return { handle, data: new Uint8Array(), terminal: true }; },
      cancelMediaExport: async () => {},
    };
    expect(await downloadDeclaredMediaFileV1({ instanceId: owner.instanceId, declaration, selection, port, signal: new AbortController().signal, current: () => true, progress: () => {}, sinkFactory: async () => ({ write: async () => {}, close: async () => {}, abort: async () => {} }) })).toBe(true);
    expect(pages).toBe(1);
    expect(submitted).toEqual([[owner.instanceId, MEDIA_PLAYBACK_OUTPUT_PORT, fixture.documentId, BigInt(fixture.revision), 17, owner.windowId, BigInt(scopeFixture.windowConfigGeneration)]]);
  });
  for (const row of declarations.deliveryCases) it(`delivery ${row.id}`, async () => {
    const declaration = { ...declarations.defaults, portMediaType: { class: "threeD" as const, form: "mesh" as const } };
    const identity = { app_instance_id: fixture.instanceId, parent_document_id: fixture.documentId, base_revision: BigInt(fixture.revision) };
    const handle: MediaExportHandle = { ...identity, operation_id: 9n, generation: BigInt(fixture.generation) };
    const abort = new AbortController(), sink: string[] = [], transport: string[] = [], names: unknown[][] = [], written: Uint8Array[] = [];
    let reads = 0, pages = 0, current = true;
    const descriptor = row.id === "wrong-format" ? { ...declarations.descriptor, wire: { kind: "binary", format_kind: "png" } } : declarations.descriptor;
    const port = {
      readAppDocumentIdentity: async () => {
        reads += 1;
        return { ...identity, base_revision: identity.base_revision + (row.id === "source-changed-after-drain" && reads >= 2 || row.id === "source-changed-before-delivery" && reads >= 3 ? 1n : 0n) };
      },
      submitMediaExport: async () => handle,
      pollMediaExport: async (): Promise<MediaExportStatus> => ({ handle, state: "complete", applied_progress: 4n, checkpoint_available: false, mime_type: fixture.mediaType, total_bytes: 4n, detail: "", descriptor: [...encodePackValue(descriptor)] }),
      cancelMediaExport: async () => { transport.push("cancel"); },
      takeMediaExportChunk: async () => { transport.push("take"); return { handle, data: Uint8Array.from(fixture.chunks[pages++] ?? []), terminal: pages > fixture.chunks.length }; },
    };
    let delivered = false, failure: unknown;
    try {
      delivered = await downloadDeclaredMediaFileV1({ instanceId: fixture.instanceId, declaration, port, signal: abort.signal, current: () => current, progress: () => {}, yieldTurn: async () => {}, ...(row.id.startsWith("archive-") ? { beforeDelivery: async () => {
        expect(pages).toBe(fixture.chunks.length + 1);
        expect(sink).toEqual(["open", "write", "write"]);
        if (row.id === "archive-cancelled-before-delivery") abort.abort();
        else throw new Error("natural-file.saved-revision-changed");
      } } : {}), sinkFactory: async (filename, mediaType) => {
        names.push([filename, mediaType]); sink.push("open"); transport.push("open");
        return {
          write: async chunk => { sink.push("write"); transport.push("write"); written.push(chunk.slice()); if (row.id === "cancelled-during-copy") abort.abort(); if (row.id === "owner-retired-during-copy") current = false; },
          close: async () => { sink.push("close"); transport.push("close"); },
          abort: async () => { sink.push("abort"); },
        };
      } });
    } catch (error) { failure = error; }
    expect(delivered).toBe(row.delivered);
    expect(failure instanceof Error ? failure.message : null).toBe(row.error);
    expect(sink).toEqual(row.sink);
    if (row.transport !== undefined) expect(transport).toEqual(row.transport);
    for (const name of names) expect(name).toEqual([declarations.defaults.filename, declarations.defaults.mediaType]);
    if (delivered) expect([...Buffer.concat(written)]).toEqual(fixture.chunks.flat());
  });
  for (const row of declarations.interruptedDelivery) it(`cancels while awaiting sink ${row.stage}`, async () => {
    const declaration = { ...declarations.defaults, portMediaType: { class: "threeD" as const, form: "mesh" as const } };
    const identity = { app_instance_id: fixture.instanceId, parent_document_id: fixture.documentId, base_revision: BigInt(fixture.revision) };
    const handle: MediaExportHandle = { ...identity, operation_id: 9n, generation: BigInt(fixture.generation) };
    const controller = new AbortController();
    const suspended = Promise.withResolvers<void>(), entered = Promise.withResolvers<void>(), cleanup = Promise.withResolvers<void>();
    let takes = 0, writes = 0, producerCancels = 0, sinkAborts = 0, closes = 0;
    const model = createActor(createMachine({ initial: "active", states: {
      active: { on: { cancel: "retiring" } },
      retiring: { on: { abort: "retired" } },
      retired: { type: "final" },
    } })).start();
    const stall = async (stage: string) => {
      if (row.stage === stage) { entered.resolve(); await suspended.promise; }
    };
    const port: MediaTransportPort & { readAppDocumentIdentity: () => Promise<typeof identity> } = {
      readAppDocumentIdentity: async () => identity,
      submitMediaExport: async () => handle,
      pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 4n, checkpoint_available: false, mime_type: fixture.mediaType, total_bytes: 4n, detail: "", descriptor: [...encodePackValue(declarations.descriptor)] }),
      cancelMediaExport: async (_instance, cancelledHandle) => { expect(cancelledHandle).toEqual(handle); producerCancels += 1; },
      takeMediaExportChunk: async () => ({ handle, data: Uint8Array.from(fixture.chunks[takes++] ?? []), terminal: takes > fixture.chunks.length }),
    };
    const delivery = downloadDeclaredMediaFileV1({
      instanceId: fixture.instanceId, declaration, port, signal: controller.signal, current: () => true,
      progress: () => {}, beforeDelivery: () => stall("prepare"), sinkFactory: async () => {
        await stall("open");
        return {
          write: async () => { writes += 1; await stall("write"); },
          close: async () => { closes += 1; },
          abort: async () => { sinkAborts += 1; model.send({ type: "abort" }); await cleanup.promise; },
        };
      },
    });
    try {
      await entered.promise;
      model.send({ type: "cancel" });
      controller.abort(null);
      const nextTurn = new Promise<"pending">(resolve => setTimeout(() => resolve("pending"), 0));
      expect(await Promise.race([delivery, nextTurn])).toBe(false);
      expect({ producerCancels, takes, writes, closes, sinkAborts }).toEqual({ producerCancels: row.producerCancels, takes: row.takes, writes: row.writes, closes: 0, sinkAborts: row.stage === "open" ? 0 : 1 });
      suspended.resolve();
      await nextTurn;
      expect(model.getSnapshot().value).toBe("retired");
      expect({ sinkAborts, closes, writes }).toEqual({ sinkAborts: 1, closes: 0, writes: row.writes });
    } finally {
      suspended.resolve();
      cleanup.resolve();
      await delivery.catch(() => {});
      model.stop();
    }
  });
  for (const row of fixture.cases) it(row.id, async () => {
    const handle: MediaExportHandle = { app_instance_id: fixture.instanceId, parent_document_id: fixture.documentId, base_revision: BigInt(fixture.revision), generation: BigInt(fixture.generation), operation_id: 9n };
    const calls: string[] = [];
    const transitions: boolean[] = [], authorities: MediaExportHandle[] = [], submissions: unknown[][] = [];
    let polls = 0, pages = 0, clock = 0, cancelled = row.fault === "cancel-before-submit";
    const model = createActor(createMachine({ initial: "ready", states: {
      ready: { on: { submit: "running" } },
      running: { on: { poll: "running", take: "draining", cancel: "retired" } },
      draining: { on: { take: "draining", cancel: "retired" } },
      retired: { type: "final" },
    } }));
    model.start();
    const record = (event: string): void => { transitions.push(model.getSnapshot().can({ type: event })); model.send({ type: event }); calls.push(event); };
    const port: MediaTransportPort = {
      submitMediaExport: async (instanceId, outputPort, documentId, revision) => {
        record("submit");
        submissions.push([instanceId, outputPort, documentId, revision]);
        return row.fault === "foreign-submit" ? { ...handle, parent_document_id: "foreign" } : handle;
      },
      pollMediaExport: async (_instanceId, authority) => {
        record("poll"); authorities.push(authority); polls += 1;
        if (row.fault === "poll-fault") throw new Error("fixture-fault");
        if (row.fault === "cancel-running") cancelled = true;
        if (row.fault === "deadline") clock = MEDIA_EXPORT_OPERATION_POLICY.maximumStallMs;
        if (row.fault === "slow-progress") clock += MEDIA_EXPORT_OPERATION_POLICY.maximumStallMs - 1;
        const status: MediaExportStatus = { handle: row.fault === "foreign-status" ? { ...handle, operation_id: 10n } : handle, state: row.fault === "producer-cancelled" ? "cancelled" : polls === 1 || row.fault === "progress-regression" || (row.fault === "slow-progress" && polls < 3) ? "running" : "complete", applied_progress: row.fault === "progress-regression" && polls === 2 ? 0n : BigInt(polls), checkpoint_available: false, mime_type: fixture.mediaType, total_bytes: row.fault === "wrong-length" ? 5n : 4n, detail: "", descriptor: row.fault === "descriptor-empty" ? [] : row.fault === "descriptor-too-large" ? Array(MEDIA_EXPORT_OPERATION_POLICY.maximumDescriptorBytes + 1).fill(0) : [1, 2] };
        return status;
      },
      cancelMediaExport: async (_instanceId, authority) => { record("cancel"); authorities.push(authority); },
      takeMediaExportChunk: async (_instanceId, authority) => {
        record("take"); authorities.push(authority);
        if (row.fault === "take-fault") throw new Error("fixture-take-fault");
        const data = Uint8Array.from(fixture.chunks[pages++] ?? []);
        return { handle: row.fault === "foreign-chunk" ? { ...handle, generation: 72n } : handle, data, terminal: pages > fixture.chunks.length };
      },
    };
    performance.clearMeasures("semio.media.export.poll");
    let result: MediaExportBytes | null | undefined, failure: unknown;
    try {
      result = await collectMediaExportBytes({ instanceId: fixture.instanceId, parentDocumentId: fixture.documentId, revision: handle.base_revision, outputPort: fixture.outputPort, mediaType: fixture.mediaType, port, cancelled: () => cancelled, progress: () => {}, yieldTurn: async () => {}, now: () => clock });
    } catch (error) { failure = error; }
    model.stop();
    const outcome = failure === undefined ? result === null ? "cancelled" : "complete" : "refused";
    if (result != null) {
      expect([...Buffer.concat(result.chunks)]).toEqual(fixture.chunks.flat());
      expect(result.descriptor).toEqual([1, 2]);
    }
    expect(failure instanceof Error ? failure.message : null).toBe(row.error);
    if (row.fault === "deadline") expect((failure as Error).cause).toMatchObject({ phase: "poll", state: "running", progress: "1", polls: 1, elapsedMs: MEDIA_EXPORT_OPERATION_POLICY.maximumStallMs, reason: "deadline" });
    expect(transitions.every(Boolean)).toBe(true);
    for (const authority of authorities) expect(authority).toEqual(handle);
    for (const submission of submissions) expect(submission).toEqual([fixture.instanceId, fixture.outputPort, fixture.documentId, handle.base_revision]);
    expect(calls).toEqual(row.calls);
    expect(outcome).toBe(row.outcome);
    const expected = cancellation.find(entry => entry.id === row.id);
    if (expected !== undefined) expect(performance.getEntriesByName("semio.media.export.poll", "measure").map(entry => (entry as PerformanceMeasure).detail)).toContainEqual(expect.objectContaining({ reason: expected.reason, phase: expected.phase }));
  });
});

type DrainBoundsRow = Readonly<{id:string;dataPages:number;pageBytes:number;terminal:boolean;expectedDelivery:boolean;expectedPages:number;expectedTakes:number;expectedCancel:number;expectedError:string|null}>;
async function exerciseDrainBounds(row: DrainBoundsRow) {
  const handle: MediaExportHandle = { app_instance_id: 4, parent_document_id: "saved", operation_id: 9n, generation: 6n, base_revision: 8n };
  const reusable = new Uint8Array(row.pageBytes), empty = new Uint8Array();
  let takes = 0, pages = 0, cancelled = 0, delivered = false, error = null;
  try {
    delivered = await receiveMediaExportBytes({
      instanceId: handle.app_instance_id, parentDocumentId: handle.parent_document_id, revision: handle.base_revision,
      outputPort: "artifact:native", mediaType: "application/pdf", cancelled: () => false, progress: () => {},
      now: () => 0, yieldTurn: async () => {},
      port: {
        submitMediaExport: async () => handle,
        pollMediaExport: async () => ({ handle, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: "application/pdf", total_bytes: BigInt(row.dataPages * row.pageBytes), detail: "", descriptor: [1] }),
        cancelMediaExport: async () => { cancelled++; },
        takeMediaExportChunk: async () => {
          const data = ++takes <= row.dataPages;
          return { handle, data: data ? reusable : empty, terminal: !data && row.terminal };
        },
      },
    }, { begin: () => {}, page: () => { pages++; } });
  } catch (failure) {
    error = failure instanceof Error ? failure.message : String(failure);
  }
  return { pages, takes, cancelled, delivered, error };
}
for (const row of declarations.drainBounds) it("verified media page limit " + row.id, async () => {
  expect(await exerciseDrainBounds(row)).toEqual({ pages: row.expectedPages, takes: row.expectedTakes, cancelled: row.expectedCancel, delivered: row.expectedDelivery, error: row.expectedError });
});
