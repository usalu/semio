/** 🗃️ LAW: a document attached to a local folder survives a reload (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING follow-ups
 * 3 and 4, e2e finding 7). The device remembers the folder in its local-only `os.config.local-folders` facet; after the reload
 * the same document identity is offered its folder back, and the reconnect restores the head and the history rows. Attach → edit → reload → re-attach walks the real worker actor over a fake folder: every edit the program
 * publishes is admitted (a local document has no hub cold pair to wait for — the Rust actor never asked for one), the
 * program's archive write is the folder's content, the watch reading that write back is the document's own echo and replaces
 * nothing, and after the reload the one read-back is restored through `restoreDocumentArchiveV1`, which hands the fresh
 * program the saved head and re-reads its history rows before any surface paints again. A stale restore hydrates nothing. */
import { encodeDocumentBackboneEnvelopeBatchExact } from "@semio-tech/framework-replication";
import { decodeBackboneWorkerResponse, decodeDocumentArchiveBytes, encodeBackboneMessage, encodeBackboneWorkerResponse, encodeDocumentArchiveBytes, encodePackValue, type ArtifactActorConfig, type BackboneWorkerRequest, type BackboneWorkerResponse, type DocumentArchivePack } from "../../🟦️.ts";
import { restoreDocumentArchiveV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { commitLocalFoldersConfigMutationV1, localFolderReconnectOfferV1, readLocalFolderBindingsV1, readLocalFolderEventsV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📎️local-folders/🟦️.tsx";
import { attachLocalFolder, detachLocalFolder, LOCAL_FOLDERS_CONFIG_SCHEMA } from "@semio-tech/framework/config/mutations";
import { createMemoryStoragePort, OsShellConfig } from "@semio-tech/framework";

type Point = readonly [number, number];
type Folder = Map<string, Uint8Array>;

/** 🧩️ A program that owns one head and its history rows, exported and loaded whole as a document archive. */
class FolderProgram {
  positions: Record<string, Point> = { A: [86, 11], B: [120, 11] };
  rows: string[] = ["Set Active Example"];
  #edits = 0;

  readonly documentId: string;readonly actor: string;
  constructor(documentId: string, actor: string) {this.documentId=documentId;this.actor=actor;}

  drag(id: string, to: Point): Uint8Array {
    this.#edits += 1;
    this.positions = { ...this.positions, [id]: to };
    this.rows = [...this.rows, `Drag ${id} to (${to[0]}, ${to[1]})`];
    return encodeBackboneMessage({
      kind: "mutations",
      envelopes: encodeDocumentBackboneEnvelopeBatchExact([{
        mutation_id: `${this.actor}-drag-${this.#edits}`,
        document_id: this.documentId,
        actor: this.actor,
        dependencies: [],
        observed: null,
        target: [],
        diff: { schema: "demo/v1", payload: encodePackValue({ id, to: [...to] }) },
        inverse: { schema: "demo/v1", payload: encodePackValue(null) },
        timestamp: { actor: 1n, physical_ms: BigInt(1_000 + this.#edits), logical: 0n },
        transaction: null,
        verb: null,
        line: null,
      }]),
    });
  }

  archive(): DocumentArchivePack {
    return { parent_pack: Array.from(new TextEncoder().encode(JSON.stringify({ positions: this.positions, rows: this.rows }))), parent_spr: [], members: [] };
  }

  load(archive: DocumentArchivePack): void {
    const state = JSON.parse(new TextDecoder().decode(Uint8Array.from(archive.parent_pack))) as { positions: Record<string, Point>; rows: string[] };
    this.positions = state.positions;
    this.rows = state.rows;
  }
}

export async function registerFolderArchiveRestoreTests(
  vitest: NonNullable<ImportMeta["vitest"]>,
  worker: {
    readonly testSeams: { workerPostTestSink: ((message: BackboneWorkerResponse) => void) | null };
    readonly artifactState: (documentId: string, spaceId?: string) => { readonly pendingMutations: readonly unknown[]; readonly revalidateFolder: () => Promise<void> } | undefined;
    readonly closeArtifact: (documentId: string, spaceId: string | undefined, clientInstanceId: string) => void;
    readonly handleTsRequest: (request: BackboneWorkerRequest) => void;
    readonly installStreamMuxEndpoint: (endpoint: null) => void;
  },
): Promise<void> {
  const { describe, it, expect } = vitest;
  const documentId = "puzzle-folder-restore";
  const binding = { kind: "folder", dataClass: "persistedLocalOnly", path: "/tmp/folder-archive-restore" } as const;
  const config = (clientInstanceId: string): ArtifactActorConfig & { readonly kind: "open"; readonly clientInstanceId: string } => ({ kind: "open", actorIdentityGrant: { maximumItems: 1024, maximumCopyBytes: 65536, maximumCapacityBytes: 65536, maximumReleaseBytes: 65536, maximumDepth: 64 }, clientInstanceId, documentId, schema: "demo/v1", bindings: [binding], watchExternal: false, actor: "actor-1" });
  const settle = async (done: () => boolean): Promise<void> => {
    for (let turn = 0; turn < 200 && !done(); turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
    expect(done()).toBe(true);
  };
  const folderFetch = (folder: Folder, reads: { count: number }, missingStatus = 204) => async (url: string, init?: RequestInit) => {
    if (init?.method === "PUT") {
      folder.set(url, new Uint8Array(init.body as Uint8Array));
      return new Response(null, { status: 200 });
    }
    reads.count += 1;
    const bytes = folder.get(url);
    return bytes === undefined ? new Response(null, { status: missingStatus }) : new Response(bytes.slice(), { status: 200 });
  };
  const events = (posted: readonly BackboneWorkerResponse[], kind: string) => posted.flatMap((message) => (message.kind === "event" && message.event.kind === kind ? [message.event] : []));

  describe("folder archive restore", () => {
    for (const missingStatus of [204, 404]) it(`restores a deleted folder archive after ${missingStatus} when the held document is saved again`, async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = folderFetch(folder, reads, missingStatus);
      worker.installStreamMuxEndpoint(null);
      worker.testSeams.workerPostTestSink = (message) => posted.push(message);
      const client = crypto.randomUUID();
      try {
        worker.handleTsRequest(config(client));
        await settle(() => reads.count === 1);
        const archive = encodeDocumentArchiveBytes(new FolderProgram(documentId, "actor-1").archive());
        const save = () => worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "localDocumentArchive", archive } });
        save();
        await settle(() => events(posted, "documentArchiveHeld").length === 1);
        expect([...folder.values()]).toEqual([archive]);
        folder.clear();
        save();
        await settle(() => events(posted, "documentArchiveHeld").length === 2);
        expect([...folder.values()]).toEqual([archive]);
      } finally {
        worker.closeArtifact(documentId, undefined, client);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });
    it("accepts a missing preflight after the watcher observes the same deletion", async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const originalFetch = globalThis.fetch;
      const fetchFolder = folderFetch(folder, reads);
      let hold = false, release: (() => void) | undefined, started = false;
      (globalThis as unknown as { fetch: unknown }).fetch = async (url: string, init?: RequestInit) => {
        const response = await fetchFolder(url, init);
        if (hold && init?.method !== "PUT") {
          hold = false;
          started = true;
          await new Promise<void>(resolve => { release = resolve; });
        }
        return response;
      };
      worker.installStreamMuxEndpoint(null);
      worker.testSeams.workerPostTestSink = message => posted.push(message);
      const client = crypto.randomUUID();
      try {
        worker.handleTsRequest(config(client));
        await settle(() => reads.count === 1);
        const archive = encodeDocumentArchiveBytes(new FolderProgram(documentId, "actor-1").archive());
        const save = () => worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "localDocumentArchive", archive } });
        save();
        await settle(() => events(posted, "documentArchiveHeld").length === 1);
        folder.clear();
        hold = true;
        save();
        await settle(() => started);
        await worker.artifactState(documentId)!.revalidateFolder();
        release!();
        for (let turn = 0; turn < 1000 && events(posted, "documentArchiveHeld").length < 2; turn++) await new Promise(resolve => setTimeout(resolve, 1));
        expect(events(posted, "documentArchiveHeld")).toHaveLength(2);
        expect([...folder.values()]).toEqual([archive]);
        expect(events(posted, "status").some(event => event.kind === "status" && event.writeFailure?.code === "folder-write-failed")).toBe(false);
      } finally {
        release?.();
        worker.closeArtifact(documentId, undefined, client);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

    it("persists a new save submitted as the previous write settles", async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = folderFetch(folder, reads);
      worker.installStreamMuxEndpoint(null);
      const client = crypto.randomUUID();
      const program = new FolderProgram(documentId, "actor-1");
      const first = encodeDocumentArchiveBytes(program.archive());
      program.drag("A", [206, 81]);
      const second = encodeDocumentArchiveBytes(program.archive());
      let queued = false;
      worker.testSeams.workerPostTestSink = message => {
        posted.push(message);
        if (!queued && message.kind === "event" && message.event.kind === "status" && events(posted, "documentArchiveHeld").length === 1) {
          queued = true;
          queueMicrotask(() => worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "localDocumentArchive", archive: second } }));
        }
      };
      try {
        worker.handleTsRequest(config(client));
        await settle(() => reads.count === 1);
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "localDocumentArchive", archive: first } });
        for (let turn = 0; turn < 500 && events(posted, "documentArchiveHeld").length < 2; turn++) await new Promise(resolve => setTimeout(resolve, 1));
        expect(queued).toBe(true);
        expect(events(posted, "documentArchiveHeld")).toHaveLength(2);
        expect([...folder.values()]).toEqual([second]);
      } finally {
        worker.closeArtifact(documentId, undefined, client);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

    it("ignores a stale folder read that completes after an own write", async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const originalFetch = globalThis.fetch;
      const fetchFolder = folderFetch(folder, reads);
      let hold = false, release: (() => void) | undefined, started = false;
      (globalThis as unknown as { fetch: unknown }).fetch = async (url: string, init?: RequestInit) => {
        if (hold && init?.method !== "PUT") {
          hold = false;
          const response = await fetchFolder(url, init);
          started = true;
          await new Promise<void>((resolve) => { release = resolve; });
          return response;
        }
        return fetchFolder(url, init);
      };
      worker.installStreamMuxEndpoint(null);
      worker.testSeams.workerPostTestSink = (message) => posted.push(message);
      const client = crypto.randomUUID();
      try {
        worker.handleTsRequest(config(client));
        await settle(() => reads.count === 1);
        const program = new FolderProgram(documentId, "actor-1");
        const sendArchive = () => worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "localDocumentArchive", archive: encodeDocumentArchiveBytes(program.archive()) } });
        sendArchive();
        await settle(() => events(posted, "documentArchiveHeld").length === 1);
        hold = true;
        const poll = worker.artifactState(documentId)!.revalidateFolder();
        await settle(() => started);
        program.drag("A", [206, 81]);
        sendArchive();
        await settle(() => events(posted, "documentArchiveHeld").length === 2);
        release!();
        await poll;
        expect(events(posted, "documentArchiveReplaced")).toEqual([]);
        program.drag("B", [140, 30]);
        sendArchive();
        await settle(() => events(posted, "documentArchiveHeld").length === 3);
      } finally {
        release?.();
        worker.closeArtifact(documentId, undefined, client);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

    it("attach, edit, reload and re-attach restores the head and the history rows, with no refused edit and no own-write echo", async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = folderFetch(folder, reads);
      worker.installStreamMuxEndpoint(null);
      worker.testSeams.workerPostTestSink = (message) => posted.push(message);
      const first = crypto.randomUUID();
      const second = crypto.randomUUID();
      try {
        worker.handleTsRequest(config(first));
        await settle(() => reads.count === 1);
        const before = new FolderProgram(documentId, "actor-1");
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: first, message: { kind: "documentBackbone", message: before.drag("A", [206, 81]) } });
        await settle(() => (worker.artifactState(documentId)?.pendingMutations.length ?? 0) === 1);
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: first, message: { kind: "localDocumentArchive", archive: encodeDocumentArchiveBytes(before.archive()) } });
        await settle(() => folder.size === 1 && worker.artifactState(documentId)?.pendingMutations.length === 0);
        await worker.artifactState(documentId)!.revalidateFolder();
        expect(reads.count).toBe(3);
        expect(events(posted, "commandOutcome")).toEqual([]);
        expect(events(posted, "documentArchiveReplaced")).toEqual([]);
        const acknowledged = events(posted, "documentArchiveHeld") as { readonly kind: string; readonly archive: Uint8Array }[];
        const written = encodeDocumentArchiveBytes(before.archive());
        expect(acknowledged.map((event) => event.kind)).toEqual(["documentArchiveHeld"]);
        expect([...acknowledged[0]!.archive]).toEqual([...written]);
        const acknowledgedWire = { kind: "event" as const, documentId, clientInstanceId: first, event: { kind: "documentArchiveHeld" as const, archive: written } };
        expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(acknowledgedWire))).toEqual(acknowledgedWire);
        expect(() => encodeBackboneWorkerResponse({ kind: "event", documentId, clientInstanceId: first, event: { kind: "documentArchiveHeld", archive: new Uint8Array([2]) } })).toThrow("unsupported or missing version");
        worker.closeArtifact(documentId, undefined, first);

        posted.length = 0;
        const after = new FolderProgram(documentId, "actor-1");
        expect(after.positions.A).toEqual([86, 11]);
        worker.handleTsRequest(config(second));
        await settle(() => events(posted, "documentArchiveReplaced").length === 1);
        expect(events(posted, "documentArchiveHeld")).toEqual([]);
        const replaced = events(posted, "documentArchiveReplaced")[0] as { readonly archive: Uint8Array };
        const painted: { positions: Record<string, Point> | null; rows: readonly string[] | null } = { positions: null, rows: null };
        const restored = await restoreDocumentArchiveV1(decodeDocumentArchiveBytes(Uint8Array.from(replaced.archive)), () => true, {
          load: async (archive) => { after.load(archive); return true; },
          history: async () => { painted.rows = [...after.rows]; },
          refresh: async () => { painted.positions = { ...after.positions }; },
        });
        expect(restored).toBe(true);
        expect(after.positions.A).toEqual([206, 81]);
        expect(painted).toEqual({ positions: { A: [206, 81], B: [120, 11] }, rows: ["Set Active Example", "Drag A to (206, 81)"] });
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: second, message: { kind: "documentBackbone", message: after.drag("B", [140, 30]) } });
        await settle(() => (worker.artifactState(documentId)?.pendingMutations.length ?? 0) === 1);
        expect(events(posted, "commandOutcome")).toEqual([]);
      } finally {
        worker.closeArtifact(documentId, undefined, second);
        worker.closeArtifact(documentId, undefined, first);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

    it("a remembered folder binding survives the reload and its reconnect restores the head and the history rows", async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const device = createMemoryStoragePort();
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = folderFetch(folder, reads);
      worker.installStreamMuxEndpoint(null);
      worker.testSeams.workerPostTestSink = (message) => posted.push(message);
      const first = crypto.randomUUID();
      const second = crypto.randomUUID();
      const identity = { documentId, pluginId: "puzzle2d", appId: "s.puzzle.puzzle2d@1/*#editor" };
      try {
        worker.handleTsRequest(config(first));
        await settle(() => reads.count === 1);
        commitLocalFoldersConfigMutationV1(device, attachLocalFolder({ ...identity, folder: { kind: "path", path: binding.path } }));
        const before = new FolderProgram(documentId, "actor-1");
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: first, message: { kind: "documentBackbone", message: before.drag("A", [206, 81]) } });
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: first, message: { kind: "localDocumentArchive", archive: encodeDocumentArchiveBytes(before.archive()) } });
        await settle(() => folder.size === 1);
        worker.closeArtifact(documentId, undefined, first);

        posted.length = 0;
        const after = new FolderProgram(documentId, "actor-1");
        const offer = localFolderReconnectOfferV1(readLocalFolderBindingsV1(device), identity, new Set());
        expect(offer).toEqual({ ...identity, folder: { kind: "path", path: binding.path } });
        expect(localFolderReconnectOfferV1(readLocalFolderBindingsV1(device), { ...identity, appId: "s.puzzle.puzzle2d@1/*#viewer" }, new Set()), "another program holding the same id is offered nothing").toBeNull();
        expect(localFolderReconnectOfferV1(readLocalFolderBindingsV1(device), identity, new Set([documentId])), "an attached document is offered nothing").toBeNull();
        worker.handleTsRequest({ ...config(second), bindings: [{ kind: "folder", dataClass: "persistedLocalOnly", path: offer!.folder.path }] });
        await settle(() => events(posted, "documentArchiveReplaced").length === 1);
        const replaced = events(posted, "documentArchiveReplaced")[0] as { readonly archive: Uint8Array };
        const painted: { positions: Record<string, Point> | null; rows: readonly string[] | null } = { positions: null, rows: null };
        expect(await restoreDocumentArchiveV1(decodeDocumentArchiveBytes(Uint8Array.from(replaced.archive)), () => true, {
          load: async (archive) => { after.load(archive); return true; },
          history: async () => { painted.rows = [...after.rows]; },
          refresh: async () => { painted.positions = { ...after.positions }; },
        })).toBe(true);
        expect(painted).toEqual({ positions: { A: [206, 81], B: [120, 11] }, rows: ["Set Active Example", "Drag A to (206, 81)"] });
      } finally {
        worker.closeArtifact(documentId, undefined, second);
        worker.closeArtifact(documentId, undefined, first);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

    it("a detached folder is forgotten across the reload, and a binding is written to this device's local-only facet alone", () => {
      const device = createMemoryStoragePort();
      const identity = { documentId, pluginId: "puzzle2d", appId: "s.puzzle.puzzle2d@1/*#editor" };
      const attached = commitLocalFoldersConfigMutationV1(device, attachLocalFolder({ ...identity, folder: { kind: "path", path: binding.path } }));
      expect(attached.bindings).toHaveLength(1);
      expect(Object.keys(new OsShellConfig(device).getSnapshot().preferences)).toEqual([LOCAL_FOLDERS_CONFIG_SCHEMA]);
      expect(commitLocalFoldersConfigMutationV1(device, attachLocalFolder({ ...identity, folder: { kind: "path", path: binding.path } }))).toEqual(attached);
      expect(readLocalFolderEventsV1(device), "an attachment that changes nothing is not recorded").toHaveLength(1);
      commitLocalFoldersConfigMutationV1(device, detachLocalFolder(documentId));
      expect(readLocalFolderBindingsV1(device)).toEqual({ bindings: [] });
      expect(localFolderReconnectOfferV1(readLocalFolderBindingsV1(device), identity, new Set())).toBeNull();
      expect(readLocalFolderEventsV1(device).map((event) => event.mutation)).toEqual(["attachLocalFolder", "detachLocalFolder"]);
      new OsShellConfig(device).setPreference(LOCAL_FOLDERS_CONFIG_SCHEMA, JSON.stringify({ version: 1, events: [{ mutation: "attachLocalFolder", ...identity, folder: { kind: "handle", handleId: "h" } }] }));
      expect(readLocalFolderBindingsV1(device), "a log that is not the facet's reattaches nothing").toEqual({ bindings: [] });
    });

    it("a folder-bound document admits the edits its program stamps with its own identity, and refuses a batch addressed by a runtime counter (e2e R2-4)", async () => {
      const folder: Folder = new Map();
      const reads = { count: 0 };
      const posted: BackboneWorkerResponse[] = [];
      const originalFetch = globalThis.fetch;
      (globalThis as unknown as { fetch: unknown }).fetch = folderFetch(folder, reads);
      worker.installStreamMuxEndpoint(null);
      worker.testSeams.workerPostTestSink = (message) => posted.push(message);
      const client = crypto.randomUUID();
      try {
        worker.handleTsRequest(config(client));
        await settle(() => reads.count === 1);
        const own = new FolderProgram(documentId, "actor-1");
        for (const [id, to] of [["A", [206, 81]], ["B", [140, 30]], ["A", [210, 90]]] as const) worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "documentBackbone", message: own.drag(id, to) } });
        await settle(() => (worker.artifactState(documentId)?.pendingMutations.length ?? 0) === 3);
        expect(events(posted, "commandOutcome"), "every edit stamped with the document's own identity is admitted").toEqual([]);
        const counter = new FolderProgram("puzzle2d-1", "actor-2");
        worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "documentBackbone", message: counter.drag("A", [1, 1]) } });
        await settle(() => events(posted, "commandOutcome").length === 1);
        const refused = events(posted, "commandOutcome")[0] as { readonly outcome: { readonly kind: string; readonly code?: string } };
        expect([refused.outcome.kind, refused.outcome.code, worker.artifactState(documentId)?.pendingMutations.length]).toEqual(["rejected", "local.backbone-scope-mismatch", 3]);
      } finally {
        worker.closeArtifact(documentId, undefined, client);
        worker.testSeams.workerPostTestSink = null;
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
    });

    it("a superseded or stale restore neither re-reads history nor refreshes a surface", async () => {
      const calls: string[] = [];
      const ports = { history: async () => { calls.push("history"); }, refresh: async () => { calls.push("refresh"); } };
      expect(await restoreDocumentArchiveV1("archive", () => true, { ...ports, load: async () => false })).toBe(false);
      expect(await restoreDocumentArchiveV1("archive", () => false, { ...ports, load: async () => true })).toBe(false);
      expect(calls).toEqual([]);
      let live = true;
      expect(await restoreDocumentArchiveV1("archive", () => live, { ...ports, load: async () => true, refresh: async () => { calls.push("refresh"); live = false; } })).toBe(false);
      expect(calls).toEqual(["history", "refresh"]);
    });

    it("the folder-archive-presence corpus: an absent archive is announced once and the same bytes are not written twice", async () => {
      const { readFileSync } = await import("node:fs");
      const { default: Ajv } = await import("ajv");
      const read = (path: string) => JSON.parse(readFileSync(new URL(path, import.meta.url), "utf8"));
      type PresenceCase = { readonly name: string; readonly bootstrap: string; readonly steps: readonly ({ readonly read: string } | { readonly write: string })[]; readonly expected: { readonly absent: number; readonly puts: number } };
      const corpus = read("../../🔨️modules/🏪️store/🧪️tests/🧫️fixtures/🧫️folder-archive-presence/🔣️.json") as { readonly cases: readonly PresenceCase[] };
      const bytesOf = (name: string): Uint8Array => encodeDocumentArchiveBytes({ parent_pack: Array.from(new TextEncoder().encode(name)), parent_spr: [], members: [] });
      const same = (left: Uint8Array | null, right: Uint8Array | null): boolean => (left === null || right === null ? left === right : left.length === right.length && left.every((byte, index) => byte === right[index]));
      const originalFetch = globalThis.fetch;
      worker.installStreamMuxEndpoint(null);
      try {
        for (const testCase of corpus.cases) {
          let held: Uint8Array | null = testCase.bootstrap === "absent" ? null : bytesOf(testCase.bootstrap);
          const counts = { reads: 0, puts: 0 };
          const posted: BackboneWorkerResponse[] = [];
          (globalThis as unknown as { fetch: unknown }).fetch = async (_url: string, init?: RequestInit) => {
            if (init?.method === "PUT") {
              counts.puts += 1;
              held = new Uint8Array(init.body as Uint8Array);
              return new Response(null, { status: 200 });
            }
            counts.reads += 1;
            return held === null ? new Response(null, { status: 204 }) : new Response(held.slice(), { status: 200 });
          };
          worker.testSeams.workerPostTestSink = (message) => posted.push(message);
          const client = crypto.randomUUID();
          const program = new FolderProgram(documentId, "actor-1");
          try {
            worker.handleTsRequest(config(client));
            await settle(() => counts.reads >= 1);
            await worker.artifactState(documentId)!.revalidateFolder();
            for (const step of testCase.steps) {
              if ("read" in step) {
                const content = step.read === "absent" ? null : bytesOf(step.read);
                if (!same(held, content)) held = content;
                await worker.artifactState(documentId)!.revalidateFolder();
                continue;
              }
              worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "documentBackbone", message: program.drag("A", [1, 1]) } });
              await settle(() => (worker.artifactState(documentId)?.pendingMutations.length ?? 0) === 1);
              worker.handleTsRequest({ kind: "send", documentId, clientInstanceId: client, message: { kind: "localDocumentArchive", archive: bytesOf(step.write) } });
              await settle(() => worker.artifactState(documentId)?.pendingMutations.length === 0);
            }
            expect({ absent: events(posted, "documentArchiveAbsent").length, puts: counts.puts }, testCase.name).toEqual(testCase.expected);
            expect(events(posted, "commandOutcome"), testCase.name).toEqual([]);
          } finally {
            worker.closeArtifact(documentId, undefined, client);
            worker.testSeams.workerPostTestSink = null;
          }
        }
      } finally {
        (globalThis as unknown as { fetch: unknown }).fetch = originalFetch;
      }
      const clientInstanceId = crypto.randomUUID();
      const absent: BackboneWorkerResponse = { kind: "event", documentId, clientInstanceId, event: { kind: "documentArchiveAbsent" } };
      expect(decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(absent))).toEqual(absent);
      const malformed = { kind: "event", documentId, clientInstanceId, event: { kind: "documentArchiveAbsent", archive: [1] } } as unknown as BackboneWorkerResponse;
      expect(() => decodeBackboneWorkerResponse(encodeBackboneWorkerResponse(malformed))).toThrow("invalid document archive absence");
    });
  });
}
