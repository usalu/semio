/** 💀️ One life of a document's store worker in its own process: `author` makes an edit and takes it through the outbox, the
 * folder and the hub until the forced cut kills the process with SIGKILL; `reopen` starts over on the same disk.
 * Simulated: IndexedDB (the in-memory double, its committed state written to SQLite before `oncomplete`), the folder server
 * (SQLite behind `fetch`) and the hub (an id-deduplicating SQLite log behind the socket). Real: the worker's own code, the
 * process death and SQLite's atomic commits. */
import { Database } from "bun:sqlite";
import { deserialize, serialize } from "node:v8";
import { decodeClientFrame, decodeDocumentBackboneEnvelopeBatchExact, encodeDocumentBackboneEnvelopeBatchExact, type ExactWireMutationEnvelope, type WireMutationEnvelope } from "@semio-tech/framework-replication";
import { encodeDocumentArchiveBytes, type ArtifactActorConfig } from "../../../../../../🟦️.ts";
import { decodeBackboneMessage, encodeBackboneMessage } from "../../../../../../../../🔨️modules/🛰️backbone/🔀️message/🟦️.ts";
import { atomicBackbonePart } from "../../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🧩️atomic-group/🟦️.ts";
import { decodeAtomicDocumentBackboneBatch } from "../../../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🧮️backbone/🟦️.ts";
import { IndexedDbDouble } from "../../../🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";
import { handleLocalMsg, newArtifactState } from "../../../♻️artifact-lifecycle/🟦️.ts";
import { artifacts, setWorkerPostTestSink } from "../../../🧾️document-state/🟦️.ts";
import { acknowledgeAtomicHubGroup } from "../../../📦️atomic-hub-group/🟦️.ts";
import { handleAck } from "../../../🧮️hub-ack/🟦️.ts";
import { durableOutboxBound, flushMutationsToHubIfReady } from "../../../📮️hub-outbox/🟦️.ts";
import { restoreFolderOutbox } from "../../../📮️hub-outbox/🔁️restore/🟦️.ts";

const [directory, mode, lane, kind, cut] = process.argv.slice(2) as [string, "author" | "reopen", "folder" | "folder-hub", "single" | "group", string?];
const ids = kind === "group" ? ["row-1", "row-2", "row-3"] : ["edit-1"];
const actor = `hub.v1.${"a".repeat(64)}`;
const documentId = "document";

const disk = new Database(`${directory}/disk.sqlite`);
disk.run("create table if not exists blob (name text primary key, bytes blob)");
disk.run("create table if not exists folder (id text primary key)");
disk.run("create table if not exists hub (id text primary key)");
const blob = (name: string): Uint8Array | undefined => (disk.query("select bytes from blob where name = ?").get(name) as { bytes: Uint8Array } | null)?.bytes;
const keep = (name: string, bytes: Uint8Array) => disk.run("insert or replace into blob values (?, ?)", [name, bytes]);
const die = (at: string) => {
  if (mode === "author" && cut === at) process.kill(process.pid, "SIGKILL");
};

let entries = 0;
const count = (databases: Map<string, { tables: Map<string, { rows: Map<unknown, unknown> }> }>) => databases.get("semio-outbox")?.tables.get("entries")?.rows.size ?? 0;
const double = new IndexedDbDouble({
  read: () => {
    const stored = blob("indexeddb");
    const databases = stored === undefined ? undefined : deserialize(Buffer.from(stored));
    entries = databases === undefined ? 0 : count(databases);
    return databases;
  },
  write: (databases) => {
    const next = count(databases);
    const step = next > entries ? "outbox" : next < entries ? "removal" : undefined;
    if (step !== undefined) die(`${step}-uncommitted`);
    keep("indexeddb", serialize(databases));
    entries = next;
    if (step !== undefined) die(`${step}-committed`);
  },
});
globalThis.indexedDB = double.factory;

let archived: readonly string[] = [];
globalThis.fetch = (async (_url: string, init?: RequestInit) => {
  if (init?.method !== "PUT") {
    const stored = blob("folder");
    return new Response(stored === undefined ? null : stored.slice(), { status: stored === undefined ? 204 : 200 });
  }
  disk.transaction(() => {
    keep("folder", new Uint8Array(init.body as ArrayBuffer));
    for (const id of archived) disk.run("insert or ignore into folder values (?)", [id]);
  })();
  die("folder-written-unanswered");
  return new Response(null, { status: 200 });
}) as unknown as typeof fetch;

const replayed: string[][] = [];
let assembled: Uint8Array[] = [];
setWorkerPostTestSink((message) => {
  if (message.kind !== "event" || message.event.kind !== "documentBackbone") return;
  const payload = decodeBackboneMessage(message.event.message);
  if (payload.kind !== "mutations") return;
  if (atomicBackbonePart(payload.envelopes) === undefined) replayed.push(decodeDocumentBackboneEnvelopeBatchExact(payload.envelopes).map((row) => row.mutation_id));
  else {
    assembled.push(payload.envelopes);
    const rows = sealedIds(assembled);
    if (rows !== undefined) {
      replayed.push(rows);
      assembled = [];
    }
  }
});

function sealedIds(parts: readonly Uint8Array[]): string[] | undefined {
  const decoded = parts.map((part) => atomicBackbonePart(part)!);
  if (decoded.length < decoded[0]!.count) return undefined;
  const full = Buffer.concat(decoded.map((part) => part.body));
  return decodeAtomicDocumentBackboneBatch(full.subarray(5 + full[4]!)).map((row) => row.mutation_id);
}

const bindings = [{ kind: "folder", dataClass: "persistedLocalOnly", path: directory }, ...(lane === "folder" ? [] : [{ kind: "hub", dataClass: "persistedShared", baseUrl: "http://127.0.0.1:1", spaceId: "space" }])];
const state = newArtifactState({ documentId, schema: "test.document", actor, bindings, watchExternal: false } as unknown as ArtifactActorConfig, "space/document", new BroadcastChannel(`killed-${process.pid}`), `client-${process.pid}`);
artifacts.set(state.runtimeKey, state);
Object.assign(state, {
  actor, hubActorReady: true, currentPack: new Uint8Array(1), currentSpr: new Uint8Array(1), verifiedColdPair: { assertCurrent() {} }, folderBootstrapped: true,
  frontier: { document_id: documentId, head_edit_ordinal: 0, head_edit_id: "", last_commit_seq: 0, chain_hash: Array(32).fill(0) },
  executionTargetLease: lane === "folder" ? null : { live: true, fields: () => ({ grant: { write: true } }) },
});

const row = (id: string): ExactWireMutationEnvelope => ({
  mutation_id: id, document_id: documentId, actor, dependencies: [], observed: null, target: [], diff: { schema: "test.diff", payload: new Uint8Array([1]) }, inverse: { schema: "test.diff", payload: new Uint8Array([0]) },
  timestamp: { actor: 1n, physical_ms: 1n, logical: 0n }, transaction: kind === "group" ? { id: "transaction-1", tool: "draw#original-media" } : null, verb: null, line: null,
});

async function groupParts(): Promise<Uint8Array[]> {
  const editId = new TextEncoder().encode("atomic-edit-1");
  const full = Buffer.concat([Uint8Array.of(0x80, 0, 0x47, 0, editId.length), editId, encodeDocumentBackboneEnvelopeBatchExact(ids.map(row))]);
  const header = new Uint8Array(42);
  header.set([0x80, 0, 0x47, 1]);
  header.set(new Uint8Array(await crypto.subtle.digest("SHA-256", full)), 4);
  new DataView(header.buffer).setUint32(36, full.length, true);
  return [new Uint8Array(Buffer.concat([header, full]))];
}

const sent: Uint8Array[] = [];
const socket = { readyState: WebSocket.OPEN, send: (bytes: Uint8Array) => void sent.push(bytes), close() {} } as unknown as WebSocket;
const settled = () => durableOutboxBound(state)!.settled();
const log = (rows: readonly string[]) =>
  disk.transaction(() => {
    for (const id of rows) disk.run("insert or ignore into hub values (?)", [id]);
  })();

async function hub(): Promise<void> {
  state.socket = socket;
  flushMutationsToHubIfReady(state);
  const parts: Uint8Array[] = [];
  for (let bytes = sent.shift(); bytes !== undefined; bytes = sent.shift()) {
    if (bytes[1] === 8) {
      parts.push(bytes.subarray(10));
      const rows = sealedIds(parts);
      if (rows === undefined) continue;
      const id = Number(new DataView(bytes.buffer, bytes.byteOffset).getBigUint64(2, true));
      parts.length = 0;
      log(rows);
      die("hub-logged-unanswered");
      acknowledgeAtomicHubGroup(state, id, ["Persisted", { Applied: { outcome: "Accepted" } }] as never);
    } else {
      const { frame } = decodeClientFrame(bytes) as { frame: { Commands: { batch_id: number; envelopes: WireMutationEnvelope[] } } };
      log(frame.Commands.envelopes.map((envelope) => String(envelope.mutation_id)));
      die("hub-logged-unanswered");
      await handleAck(state, frame.Commands.batch_id, [{ Applied: { outcome: "Accepted" } }] as never);
    }
    flushMutationsToHubIfReady(state);
  }
}

async function folder(): Promise<void> {
  archived = state.pendingMutations.map((envelope) => envelope.id);
  await handleLocalMsg(state, { kind: "localDocumentArchiveCapture" });
  await handleLocalMsg(state, { kind: "localDocumentArchive", archive: encodeDocumentArchiveBytes({ parent_pack: new TextEncoder().encode(archived.join()), parent_spr: [], members: [] }) });
  die("folder-acknowledged");
}

state.folderArchive = blob("folder")?.slice() ?? null;
await restoreFolderOutbox(state);
if (mode === "author") {
  if (kind === "group") for (const part of await groupParts()) await handleLocalMsg(state, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: part }) });
  else await handleLocalMsg(state, { kind: "documentBackbone", message: encodeBackboneMessage({ kind: "mutations", envelopes: encodeDocumentBackboneEnvelopeBatchExact(ids.map(row)) }) });
  die("admitted");
  await settled();
}
const restored = state.pendingMutations.map((envelope) => envelope.id);
if (state.pendingMutations.length > 0) {
  await folder();
  if (lane === "folder-hub") await hub();
}
await settled();

const column = (table: "folder" | "hub") => (disk.query(`select id from ${table} order by id`).all() as { id: string }[]).map((entry) => entry.id);
process.stdout.write(JSON.stringify({ restored, replayed, folder: column("folder"), hub: column("hub"), pending: state.pendingMutations.length, stored: count(deserialize(Buffer.from(blob("indexeddb") ?? serialize(new Map())))) }));
state.channel.close();
process.exit(0);
