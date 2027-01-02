/** 🧪️ `link-resolve` on a page without a hub: the fixture's links against open programs and kept documents, with `ajv` as the
 * link oracle and `@noble/hashes` as the snapshot address oracle. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { blake3 } from "@noble/hashes/blake3.js";
import { decodePackValue } from "@semio-tech/framework/packs";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";

import fixture from "../🧫️fixtures/🔗️linked-read/🔣️.json";
import nativeFixture from "../../../🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/⚙️settings-and-dock-persistence/linked-artifact.fixture.json";
import linkSchema from "../../../../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/🔗️link/🧬️schema/🔣️.json";
import referenceSchema from "../../../../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/🔣️.json";
import blobSchema from "../../../../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/📦️blob/🧬️schema/🔣️.json";
import { createLinkedArtifactSourceV1, verifyKeptArtifactV1, type LinkedArtifactPortV1, type LinkedProgramHandleV1 } from "../../../🏛️ShellHost/🔗️linked-artifact-source/🟦️.ts";
import { answerLinkedRead, createLinkedReadServer, registerLinkedArtifactSource, type LinkedReadOutcome } from "../../🛰️runtime-singletons/linked-read-effect.ts";
import { verifySnapshotPackReader } from "../../../../../../🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🧪️tests/🟦️.ts";

test("snapshot export owns cancellation and pages until settlement", verifySnapshotPackReader);

type Row = (typeof fixture.cases)[number] & { openDialect?: string; keptDialect?: string };
const text = (value: string) => new TextEncoder().encode(value);
const linkOf = (row: Row) => ({ target: { artifactId: row.target, dialect: fixture.dialect }, pin: row.pin, role: "weather" });
const wire = (link: unknown) => text(JSON.stringify(link));
const faultOf = (outcome: LinkedReadOutcome) => ("fault" in outcome ? (decodePackValue(outcome.fault) as { code: string; message: string }) : undefined);
const appId = (dialect: string) => `${dialect}#editor`;

function world(row: Row, log: string[] = []) {
  const dialectOf = (name?: string) => (name === "otherDialect" ? fixture.otherDialect : fixture.dialect);
  const coordinate = (name?: string) => { const d = dialectOf(name); return appId(`${d.artifactKind}@${d.standard}/${d.subset}`); };
  const documents = new Map<number, Readonly<{ documentId: string; pack: Uint8Array }>>();
  if (row.open) documents.set(1, { documentId: row.open, pack: text(fixture.packs.open) });
  let exported = new Uint8Array();
  const handle: LinkedProgramHandleV1 = {
    createApp: async () => { log.push("create"); documents.set(2, { documentId: row.kept!, pack: text(fixture.packs.kept) }); return 2; },
    destroyApp: async (id) => { log.push("destroy"); documents.delete(id); },
    loadAppDocumentArchive: async () => { log.push("load"); },
    readAppDocumentIdentity: async (id) => ({ app_instance_id: id, parent_document_id: documents.get(id)!.documentId, base_revision: 3n }),
    submitMediaExport: async (id, _port, documentId, revision, _variant, _window, _generation, checkpoint) => { expect(checkpoint).toBe(row.pin.kind === "checkpoint" ? row.pin.id : undefined); if (checkpoint === "missing") throw Error("link-read.target-unavailable"); exported = documents.get(id)!.pack; return { app_instance_id: id, parent_document_id: documentId, operation_id: 1n, base_revision: revision, generation: 1n }; },
    pollMediaExport: async (_id, operation) => ({ handle: operation, state: "complete", applied_progress: 1n, checkpoint_available: false, mime_type: "application/vnd.semio.pack", total_bytes: BigInt(exported.length), detail: "", descriptor: [] }),
    takeMediaExportChunk: async (_id, operation) => ({ handle: operation, data: exported.slice(), terminal: true }),
    cancelMediaExport: async () => {},
  };
  const port: LinkedArtifactPortV1 = {
    openPrograms: () => (row.open ? [{ pluginId: "stdio", appId: coordinate(row.openDialect), instanceId: 1 }] : []),
    plugin: () => ({ handle, apps: ["dialect", "otherDialect"].map((name) => ({ id: coordinate(name), dialect: dialectOf(name), io: { artifactSchema: fixture.schema } })) as never }),
    loadPlugin: async () => {},
    keptDocument: (documentId) => (documentId === row.kept ? ({ documentId, schema: fixture.schema, surface: { pluginId: "stdio", appId: coordinate(row.keptDialect) } } as never) : undefined),
    readKept: async () => encodeDocumentArchiveBytes({ parent_pack: [1], parent_spr: [], members: [] } as never),
    drain: async () => {},
    blob: async () => undefined,
  };
  return { port, log, documents };
}

test("every fixture link is a link the schema accepts", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(referenceSchema);
  ajv.addSchema(blobSchema);
  const validate = ajv.compile(linkSchema);
  for (const row of fixture.cases as Row[]) expect(validate(linkOf(row))).toBe(true);
});

test("the mounted checkpoint uses the shared native fixture", () => {
  const native = nativeFixture.cases.find((row) => row.id === "exact-mounted-checkpoint")!;
  const local = fixture.cases.find((row) => row.name === "an open checkpoint is read")!;
  expect(local.pin).toEqual({ kind: "checkpoint", id: native.checkpoint });
});

test.each(fixture.cases as Row[])("$name", async (row) => {
  const { port, log, documents } = world(row);
  const outcome = await answerLinkedRead(createLinkedArtifactSourceV1(port), wire(linkOf(row)), new AbortController().signal);
  if (row.fault) expect(faultOf(outcome)).toMatchObject({ code: "artifact.link.resolve", message: row.fault });
  else expect("ok" in outcome && new TextDecoder().decode(outcome.ok)).toBe(fixture.packs[row.answer as "open" | "kept"]);
  expect(log).toEqual(row.answer === "kept" ? ["create", "load", "destroy"] : []);
  expect(documents.has(2)).toBe(false);
});

test("duplicate mounted documents are refused before export", async () => {
  const row = fixture.cases[0] as Row;
  const { port, documents } = world(row);
  documents.set(2, { documentId: row.target, pack: text(fixture.packs.open) });
  const first = port.openPrograms()[0]!;
  let exports = 0;
  const plugin = port.plugin("stdio")!;
  const handle = { ...plugin.handle, submitMediaExport: async (...args: Parameters<typeof plugin.handle.submitMediaExport>) => { exports++; return plugin.handle.submitMediaExport(...args); } };
  const source = createLinkedArtifactSourceV1({ ...port, plugin: () => ({ ...plugin, handle }), openPrograms: () => [first, { ...first, instanceId: 2 }] });
  expect(faultOf(await answerLinkedRead(source, wire(linkOf(row)), new AbortController().signal))?.message).toBe("link-read.target-unavailable");
  expect(exports).toBe(0);
});

test("the link wire limit includes exactly 16384 bytes", async () => {
  const row = fixture.cases[0] as Row;
  const json = JSON.stringify(linkOf(row));
  const padded = json + " ".repeat(16384 - text(json).length);
  const source = createLinkedArtifactSourceV1(world(row).port);
  expect("ok" in await answerLinkedRead(source, text(padded), new AbortController().signal)).toBe(true);
  expect(faultOf(await answerLinkedRead(source, text(padded + " "), new AbortController().signal))?.message).toBe("link-read.link-capacity");
});

test("a mounted target retired during export is refused", async () => {
  const row = fixture.cases[0] as Row;
  const { port } = world(row);
  const plugin = port.plugin("stdio")!;
  let mounted = true;
  const handle = { ...plugin.handle, takeMediaExportChunk: async (...args: Parameters<typeof plugin.handle.takeMediaExportChunk>) => { const result = await plugin.handle.takeMediaExportChunk(...args); mounted = false; return result; } };
  const source = createLinkedArtifactSourceV1({ ...port, plugin: () => ({ ...plugin, handle }), openPrograms: () => mounted ? port.openPrograms() : [] });
  expect(faultOf(await answerLinkedRead(source, wire(linkOf(row)), new AbortController().signal))?.message).toBe("link-read.stale-target");
});

test("linked-read refusal carries the host fault wire shape", async () => {
  const row = fixture.cases[0] as Row;
  const outcome = await answerLinkedRead(undefined, wire(linkOf(row)), new AbortController().signal);
  expect("fault" in outcome).toBe(true);
  if ("fault" in outcome) expect(decodePackValue(outcome.fault)).toEqual({ origin: "framework", code: "artifact.link.resolve", severity: "error", message: "link-read.target-unavailable", scope: {}, retryable: false, retainedProgress: { copiedItems: { kind: "uint", value: 0n }, copiedBytes: { kind: "uint", value: 0n }, retainedCapacityBytes: { kind: "uint", value: 0n }, releasedBytes: { kind: "uint", value: 0n } } });
});

test("a stored snapshot is answered only under its own address", async () => {
  const bytes = text(fixture.packs.kept);
  const hash = Buffer.from(blake3(bytes)).toString("hex");
  const row = fixture.cases[0] as Row;
  const source = createLinkedArtifactSourceV1({ ...world(row).port, blob: async () => ({ bytes, mediaType: "application/vnd.semio.pack" }) });
  const read = (address: string) => answerLinkedRead(source, text(JSON.stringify(linkOf(row)).replace('{"kind":"head"}', `{"kind":"snapshot","blob":{"hash":"${address}","size":${bytes.length},"mediaType":"application/vnd.semio.pack"}}`)), new AbortController().signal);
  const good = await read(hash);
  expect("ok" in good && Array.from(good.ok)).toEqual(Array.from(bytes));
  expect(faultOf(await read("0".repeat(64)))?.message).toBe("link-read.blob-integrity");
});

test("a kept read cancelled while its archive is read creates no program", async () => {
  const row = fixture.cases[2] as Row;
  const { port, log } = world(row);
  const controller = new AbortController();
  const source = createLinkedArtifactSourceV1({ ...port, readKept: async (document, signal) => { expect(signal).toBe(controller.signal); controller.abort(); return port.readKept(document, signal); } });
  expect(faultOf(await answerLinkedRead(source, wire(linkOf(row)), controller.signal))?.message).toBe("link-read.cancelled");
  await new Promise((resolve) => setTimeout(resolve, 5));
  expect(log).toEqual([]);
});

test("binding verification reads the kept copy even while the imported actor is open", async () => {
  const row = fixture.cases[1] as Row;
  const { port, log } = world(row);
  await verifyKeptArtifactV1(port, row.target, fixture.dialect, new AbortController().signal, 3n);
  expect(log).toEqual(["create", "load", "destroy"]);
  await expect(verifyKeptArtifactV1(port, row.target, fixture.dialect, new AbortController().signal, 4n)).rejects.toThrow("link-read.stale-target");
  await expect(verifyKeptArtifactV1({ ...port, readKept: async () => null }, row.target, fixture.dialect, new AbortController().signal)).rejects.toThrow("link-read.target-unavailable");
});

test("a snapshot whose revision changed during export is refused and its actor retired", async () => {
  const row = fixture.cases[2] as Row;
  const { port, log } = world(row);
  const plugin = port.plugin("stdio")!;
  let identities = 0;
  const handle = { ...plugin.handle, readAppDocumentIdentity: async (instance: number) => ({ ...(await plugin.handle.readAppDocumentIdentity(instance)), base_revision: ++identities === 1 ? 3n : 4n }) };
  const source = createLinkedArtifactSourceV1({ ...port, plugin: () => ({ ...plugin, handle }) });
  expect(faultOf(await answerLinkedRead(source, wire(linkOf(row)), new AbortController().signal))?.message).toBe("link-read.stale-target");
  expect(log).toEqual(["create", "load", "destroy"]);
});

function server(deadlineMs?: number) {
  const answers: { instanceId: number; req: bigint; outcome: LinkedReadOutcome }[] = [];
  const reports: unknown[] = [];
  const served = createLinkedReadServer<number>({
    capture: (instanceId, req) => ({ complete: async (outcome) => answers.push({ instanceId, req, outcome }) }),
    publish: () => {},
    report: (_, error) => reports.push(error),
    deadlineMs,
  });
  const ask = (instanceId: number, req: bigint) => served.serve(instanceId, { val: { req, link: wire(linkOf(fixture.cases[0] as Row)) } });
  return { served, ask, answers, reports };
}
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

test("one request is answered once, and a fifth pending one is refused", async () => {
  let release = (_: Uint8Array) => {};
  const pending = new Promise<Uint8Array>((resolve) => { release = resolve; });
  const unregister = registerLinkedArtifactSource({ read: () => pending });
  const { ask, answers, reports } = server();
  for (const req of [1n, 2n, 3n, 4n, 5n, 1n]) ask(7, req);
  await settle();
  expect(answers.map((answer) => [answer.req, faultOf(answer.outcome)?.message])).toEqual([[5n, "link-read.capacity"]]);
  release(text("pack"));
  await settle();
  expect(answers.map((answer) => answer.req).sort()).toEqual([1n, 2n, 3n, 4n, 5n]);
  expect(reports).toEqual([]);
  unregister();
});

test("a closing instance cancels its reads and is never answered", async () => {
  let cancelled = false;
  const unregister = registerLinkedArtifactSource({ read: (_, signal) => new Promise(() => signal.addEventListener("abort", () => { cancelled = true; })) });
  const { served, ask, answers, reports } = server();
  ask(7, 1n);
  await settle();
  served.retire(7);
  await settle();
  expect({ cancelled, answers, reports }).toEqual({ cancelled: true, answers: [], reports: [] });
  unregister();
});

test("a source that never returns ends at the deadline", async () => {
  const unregister = registerLinkedArtifactSource({ read: () => new Promise(() => {}) });
  const { ask, answers } = server(5);
  ask(7, 1n);
  await settle();
  expect(answers.map((answer) => faultOf(answer.outcome)?.message)).toEqual(["link-read.cancelled"]);
  unregister();
});
