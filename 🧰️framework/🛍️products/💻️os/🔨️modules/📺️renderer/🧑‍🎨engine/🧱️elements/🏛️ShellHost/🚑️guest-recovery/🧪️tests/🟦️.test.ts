/** 🚑️ Restarting a dead guest: order of the steps, the crash limit (with SQLite's window count as the independent oracle), superseded starts. */
import { DatabaseSync } from "node:sqlite";
import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { GUEST_CRASH_LIMIT_V1, GUEST_CRASH_WINDOW_MS_V1, GuestEditReplaysV1, GuestRecoveryV1, GuestUnwrittenEditsV1, guestEditGuardV1, guestRecoveryTextV1, type GuestRecoveryDocumentV1, type GuestRecoveryPortV1, type GuestRecoveryStatusV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "../🧫️fixtures/⏱️crash-timelines/🔣️.json";
import partialReopen from "../🧫️fixtures/⏱️crash-timelines/partial-reopen.json";

type Document = GuestRecoveryDocumentV1 & { readonly id: string };

const named = (document: Omit<Document, "key">): Document => ({ ...document, key: document.id });

const harness = (documents: readonly Document[] = [named({ id: "house", unsaved: false })], overrides: Partial<GuestRecoveryPortV1<Document>> = {}) => {
  const log: string[] = [], statuses: GuestRecoveryStatusV1[] = [], clock = { ms: 0 };
  let next = 1, open = [...documents];
  const port: GuestRecoveryPortV1<Document> = {
    documents: () => open,
    close: (document) => { log.push(`close ${document.id}`); open = open.filter((other) => other !== document); },
    create: async () => { next += 1; log.push(`create ${next}`); return next; },
    destroy: async (id) => void log.push(`destroy ${id}`),
    adopt: (previous, id) => void log.push(`adopt ${previous}>${id}`),
    reopen: async (document, id) => { log.push(`reopen ${document.id} ${id}`); open.push(document); return true; },
    ready: () => {},
    ...overrides,
  };
  const recovery = new GuestRecoveryV1<Document>((status) => statuses.push(status), () => clock.ms);
  return { log, statuses, clock, port, recovery, phases: () => statuses.map((status) => status.phase) };
};

describe("guest recovery", () => {
  it("closes the dead instance's documents, starts a successor, adopts it and reopens them", async () => {
    const { log, phases, port, recovery } = harness();
    await recovery.lost("bim#editor", 1, port);
    expect(log).toEqual(["close house", "create 2", "adopt 1>2", "reopen house 2"]);
    expect(phases()).toEqual(["restarting", "restarted"]);
  });

  it("says before the document is back whether one will be, so nothing else fills or saves the new instance", async () => {
    for (const documents of [[named({ id: "house", unsaved: false })], []]) {
      const told: boolean[] = [];
      const { port, recovery } = harness(documents, { adopt: (_previous, _id, reopens) => void told.push(reopens) });
      await recovery.lost("bim#editor", 1, port);
      expect(told).toEqual([documents.length > 0]);
    }
  });

  it("releases the new instance for editing only after all documents reopen", async () => {
    const documents = partialReopen.documents.map(entry => named({ id: entry.key, unsaved: entry.unsaved }));
    const { port, recovery, log } = harness(documents);
    port.ready = id => void log.push(`ready ${id}`);
    await recovery.lost("shooting#editor", 1, port);
    expect(log.slice(-3)).toEqual([...partialReopen.expectedRetry.map(key => `reopen ${key} 2`), "ready 2"]);
  });

  it("follows the shared crash timelines, and SQLite counts the same crashes within the window", async () => {
    expect(new Ajv({ strict: true }).compile(schema)(fixture)).toBe(true);
    const database = new DatabaseSync(":memory:");
    for (const timeline of fixture.cases) {
      database.exec("DROP TABLE IF EXISTS crash; CREATE TABLE crash(at INTEGER)");
      const { clock, statuses, port, recovery } = harness();
      let instance = 1;
      const phases: string[] = [], oracle: string[] = [];
      for (const at of timeline.crashesMs) {
        clock.ms = at;
        await recovery.lost("bim#editor", instance, port);
        instance += 1;
        phases.push(statuses.at(-1)!.phase);
        database.prepare("INSERT INTO crash VALUES (?)").run(at);
        const row = database.prepare("SELECT count(*) AS n FROM crash WHERE ? - at < ?").get(at, GUEST_CRASH_WINDOW_MS_V1) as { n: number };
        oracle.push(row.n < GUEST_CRASH_LIMIT_V1 ? "restarted" : "stopped");
      }
      expect(phases, timeline.name).toEqual(timeline.phases);
      expect(oracle, timeline.name).toEqual(timeline.phases);
    }
    database.close();
  });

  it("keeps the last archive for a copy and another try when the successor dies before it holds one", async () => {
    const archive = new Uint8Array([4, 2]);
    const { statuses, port, recovery, clock } = harness([named({ id: "house", unsaved: false, archive })]);
    const bare = { ...port, documents: (id: number) => port.documents(id).map(({ archive: _, ...document }) => (id === 1 ? { ...document, archive } : document)) };
    await recovery.lost("bim#editor#session", 1, bare);
    clock.ms = 1;
    await recovery.lost("bim#editor#session", 2, bare);
    expect(statuses.at(-1)).toMatchObject({ phase: "stopped", archive });
    expect(recovery.documents("bim#editor#session")[0]?.archive).toEqual(archive);
  });

  it("retries every document after the successor stops partway through reopening", async () => {
    using oracle = new DatabaseSync(":memory:");
    oracle.exec("CREATE TABLE documents (key TEXT PRIMARY KEY, ordinal INTEGER)");
    const documents = partialReopen.documents.map((entry, ordinal) => {
      oracle.prepare("INSERT INTO documents VALUES (?, ?)").run(entry.key, ordinal);
      return named({ id: entry.key, unsaved: entry.unsaved, archive: Uint8Array.from(entry.archive) });
    });
    const { port, recovery, statuses } = harness(documents);
    let reopenStarted!: () => void;
    let finishReopen!: (success: boolean) => void;
    const reopening = new Promise<void>(resolve => { reopenStarted = resolve; });
    const paused = new Promise<boolean>(resolve => { finishReopen = resolve; });
    const first = recovery.lost("shooting#editor", 1, {
      ...port,
      reopen: async (document, instance) => {
        if (partialReopen.reopenedBeforeLoss.includes(document.key)) return port.reopen(document, instance);
        reopenStarted();
        return paused;
      },
    });
    await reopening;
    try {
      await recovery.lost("shooting#editor", 2, port);
      expect(statuses.at(-1)).toMatchObject({ phase: "stopped", unsaved: true });
      expect(recovery.documents("shooting#editor")).toEqual(documents);
      const retried: string[] = [];
      const reopen = port.reopen;
      port.reopen = async (document, instance) => { retried.push(document.key); return reopen(document, instance); };
      await recovery.retry("shooting#editor");
      const expected = oracle.prepare("SELECT key FROM documents ORDER BY ordinal").all().map(row => row.key);
      expect(expected).toEqual(partialReopen.expectedRetry);
      expect(retried).toEqual(expected);
    } finally {
      finishReopen(false);
      await first;
    }
  });

  it("retires a successor that refuses a document after reopening another", async () => {
    using oracle = new DatabaseSync(":memory:");
    oracle.exec("CREATE TABLE remaining_writers (key TEXT PRIMARY KEY)");
    const documents = partialReopen.documents.map(entry => named({
      id: entry.key, unsaved: entry.unsaved, archive: Uint8Array.from(entry.archive),
    }));
    const { port, recovery, log, statuses } = harness(documents);
    const reopened = port.reopen;
    const close = port.close;
    port.reopen = async (document, instance) => {
      if (instance === 2 && !partialReopen.reopenedBeforeLoss.includes(document.key)) return false;
      oracle.prepare("INSERT INTO remaining_writers VALUES (?)").run(document.key);
      return reopened(document, instance);
    };
    port.close = document => {
      oracle.prepare("DELETE FROM remaining_writers WHERE key = ?").run(document.key);
      close(document);
    };
    await recovery.lost("shooting#editor", 1, port);
    expect(statuses.at(-1)).toMatchObject({ phase: "stopped", unsaved: true });
    expect(log.slice(-2)).toEqual(partialReopen.expectedFailedReopenCleanup);
    expect(oracle.prepare("SELECT key FROM remaining_writers").all()).toEqual([]);
    await recovery.retry("shooting#editor");
    const stillOpen = oracle.prepare("SELECT key FROM remaining_writers ORDER BY rowid").all().map(row => row.key);
    expect(stillOpen).toEqual(partialReopen.expectedRetry);
  });

  it("counts and restarts a second program beside the main one on its own", async () => {
    const main = harness(), second = harness([named({ id: "plan", unsaved: false })]);
    const statuses: GuestRecoveryStatusV1[] = [];
    const recovery = new GuestRecoveryV1<Document>((status) => statuses.push(status), () => 0);
    await Promise.all([recovery.lost("bim#editor#session", 1, main.port), recovery.lost("bim#editor#spawned-1", 1, second.port)]);
    expect(second.log).toEqual(["close plan", "create 2", "adopt 1>2", "reopen plan 2"]);
    expect(main.log).toEqual(["close house", "create 2", "adopt 1>2", "reopen house 2"]);
    expect(statuses.filter((status) => status.phase === "restarted").map((status) => status.key).sort()).toEqual(["bim#editor#session", "bim#editor#spawned-1"]);
  });

  it("pauses editing while a program is not bound again, when it stopped, and when a document cannot be written", () => {
    expect(guestEditGuardV1(["restarted"], [undefined])).toBeNull();
    expect(guestEditGuardV1(["restarted", "restarting"], [])).toBe("restarting");
    expect(guestEditGuardV1(["restarting", "stopped"], [])).toBe("stopped");
    expect(guestEditGuardV1([], [undefined, "folder-write-failed"])).toBe("unwritable");
    expect(guestEditGuardV1([], ["edit-not-stored"])).toBe("unwritable");
    expect(guestEditGuardV1([], ["external-divergence"])).toBeNull();
  });

  it("stops after a start that fails, keeps the documents and the archive, and starts again on request", async () => {
    let broken = true;
    const archive = new Uint8Array([1, 2, 3]);
    const { log, statuses, port, recovery, phases } = harness([named({ id: "house", unsaved: true, archive })]);
    const create = port.create;
    const failing = { ...port, create: async () => { if (broken) throw new Error("trap on open"); return create(); } };
    await recovery.lost("bim#editor", 1, failing);
    expect(phases()).toEqual(["restarting", "stopped"]);
    expect(statuses.at(-1)).toMatchObject({ unsaved: true, archive });
    broken = false;
    await recovery.retry("bim#editor");
    expect(phases().slice(-2)).toEqual(["restarting", "restarted"]);
    expect(log).toEqual(["close house", "create 2", "adopt 1>2", "reopen house 2"]);
  });

  it("destroys a successor that a newer crash made obsolete and never adopts it", async () => {
    let release!: (id: number) => void;
    const { log, port, recovery, phases } = harness([], { create: () => new Promise<number>((resolve) => { release = resolve; }) });
    const first = recovery.lost("bim#editor", 1, port);
    await recovery.lost("bim#editor", 1, { ...port, destroy: async id => void log.push(`unexpected destroy ${id}`) });
    release(2);
    await first;
    expect(log).toEqual(["destroy 2"]);
    expect(phases()).toEqual(["restarting", "stopped"]);
  });

  it("does not revive a document the healthy successor has since closed", async () => {
    const { port, recovery } = harness();
    await recovery.lost("shooting#editor", 1, port);
    await recovery.lost("shooting#editor", 2, { ...port, documents: () => [] });
    expect(recovery.documents("shooting#editor")).toEqual([]);
  });

  it("keeps an edit until the journal wrote it", () => {
    const edits = new GuestUnwrittenEditsV1();
    edits.sent(Uint8Array.of(1), ["first"]);
    edits.written(["unrelated"]);
    expect(edits.messages()).toEqual([Uint8Array.of(1)]);
    edits.sent(Uint8Array.of(2), ["second"]);
    edits.written(["first"]);
    expect(edits.messages()).toEqual([Uint8Array.of(2)]);
  });

  it("gives a successor unwritten edits once and retains them until exact archive coverage", async () => {
    const replays = new GuestEditReplaysV1(), received: Uint8Array[] = [];
    replays.keep("house", [Uint8Array.of(7)]);
    await replays.confirm("house", async () => [0], () => true);
    replays.deliver("house", (edit) => received.push(edit));
    replays.deliver("house", (edit) => received.push(edit));
    expect(received).toEqual([Uint8Array.of(7)]);
    expect(replays.edits("house")).toEqual([Uint8Array.of(7)]);
    await replays.confirm("house", async () => [0], () => true);
    expect(replays.edits("house")).toEqual([]);
  });

  it("speaks German and English", () => {
    expect(guestRecoveryTextV1("de-CH").retry).toBe("Erneut versuchen");
    expect(guestRecoveryTextV1("en").saveCopy).toBe("Save a copy");
    expect(Object.keys(guestRecoveryTextV1("de"))).toEqual(Object.keys(guestRecoveryTextV1("en")));
  });
});
