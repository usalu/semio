/** 🧪️ The browser document states against their language-neutral table; SQLite ranks the same table independently. */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { browserReopenOwnerV1, nextBrowserReopensV1, browserDocumentAttachmentV1, browserBackupIsLiveV1, browserDocumentStateV1, BROWSER_DOCUMENT_LABELS_V1, BROWSER_DOCUMENT_STATE_TEXT_V1, documentChangeCountV1, documentPositionV1, watchDocumentPositionV1, watchFirstDocumentEditV1, whenTransfersEndV1, browserOnlyShellV1, browserShownStateV1, browserStorageUsableV1, shellDataDirV1, browserWouldLoseV1, type BrowserDocumentStateV1 } from "../🟦️.ts";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1 } from "../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import attachmentCases from "./attachments.json";
import cases from "./🧫️states.json";
import transfers from "./🧫️transfers.json";
import reopening from "./reopening.json";

test("late reopen results cannot replace a retry or change another editor", () => {
  const database = new Database(":memory:");
  try {
    database.exec("create table attempts (program text, document text, request integer, state text, primary key (program, document))");
    let attempts: ReturnType<typeof nextBrowserReopensV1> = new Map();
    for (const { program, document, request, attached, states } of reopening) {
      if (attached === null) database.run("insert or replace into attempts values (?, ?, ?, 'pending')", [program, document, request]);
      else database.run("update attempts set state = ? where program = ? and document = ? and request = ?", [attached ? null : "missed", program, document, request]);
      attempts = nextBrowserReopensV1(attempts, browserReopenOwnerV1(program, document), request, attached);
      const owners = reopening.slice(0, 3);
      expect<Array<string | null>>(owners.map(row => attempts.get(browserReopenOwnerV1(row.program, row.document))?.state ?? null)).toEqual(states);
      expect<unknown[]>(owners.map(row => database.query("select state from attempts where program = ? and document = ?").values(row.program, row.document)[0]?.[0] ?? null)).toEqual(states);
    }
  } finally {
    database.close();
  }
});

const statusOf = (status: (typeof cases.cases)[number]["status"]): ArtifactSyncStatus | null =>
  status && ({ persisted: status.persisted, pendingMutations: status.pendingMutations, ...("code" in status ? { writeFailure: { code: status.code } } : {}) } as unknown as ArtifactSyncStatus);

describe("browser document state", () => {
  test("every case", () => {
    for (const row of cases.cases) {
      const state = browserDocumentStateV1({ available: row.available, attached: row.attached, status: statusOf(row.status), writer: row.writer, unopened: row.unopened, opening: row.opening === true });
      expect([row, state, browserBackupIsLiveV1(state)]).toEqual([row, row.state as typeof state, row.live]);
    }
  });

  test("SQLite ranks the same states", () => {
    const database = new Database(":memory:");
    for (const row of cases.cases) {
      const ranked = database
        .query(`with i(status, persisted, pending, code, writer, unopened, opening, attached, available) as (values (?, ?, ?, ?, ?, ?, ?, ?, ?))
          select case when not available then 'unavailable' when not attached then 'fresh' when code = 'folder-unreadable' then 'unreadable' when unopened then 'unopened' when opening then 'opening' when code = 'quota-exceeded' then 'full' when code = 'document-too-large' then 'large' when code = 'open-elsewhere' then 'elsewhere'
            when code = 'external-divergence' then 'diverged' when code is not null then 'failed' when not status then 'starting' when writer = 0 and pending = 0 then 'follower' when persisted and pending = 0 then 'saved' else 'saving' end as state from i`)
        .get(row.status !== null, row.status?.persisted ?? null, row.status?.pendingMutations ?? null, row.status && "code" in row.status ? row.status.code! : null, row.writer, row.unopened, row.opening === true, row.attached, row.available) as { state: string };
      expect(ranked.state).toBe(row.state);
    }
  });

  test("leaving asks only when something would be lost", () => {
    const database = new Database(":memory:");
    for (const row of cases.cases) {
      const state = row.state as BrowserDocumentStateV1;
      expect([row, browserWouldLoseV1(state, false), browserWouldLoseV1(state, true)]).toEqual([row, row.loses[0]!, row.loses[1]!]);
      for (const edited of [false, true]) {
        const ranked = database.query(`select case when ?1 in ('saved', 'follower', 'opening') then 0 when ?1 in ('saving', 'full', 'large', 'failed', 'elsewhere', 'diverged') then 1 else ?2 end as lost`).get(state, edited) as { lost: number };
        expect(ranked.lost === 1).toBe(row.loses[edited ? 1 : 0]!);
      }
    }
  });

  test("only a shell without hub, host and data folder keeps documents in the browser", () => {
    for (const row of cases.shells) expect([row, browserOnlyShellV1({ hostMode: row.hostMode, hubConfigured: row.hubConfigured, dataDir: row.dataDir ?? undefined, storage: row.storage })]).toEqual([row, row.browserOnly]);
  });

  test("a browser folder exists only while the browser keeps something", () => {
    const database = new Database(":memory:");
    for (const row of cases.dataDirs) {
      expect([row, shellDataDirV1(row.configured ?? undefined, row.hub, row.storage) ?? null]).toEqual([row, row.dataDir]);
      const ranked = database.query(`with i(dir) as (select coalesce(?1, iif(?2, null, '/@browser'))) select iif(not ?3 and (dir = '/@browser' or dir like '/@browser/%'), null, dir) as dir from i`).get(row.configured, row.hub, row.storage) as { dir: string | null };
      expect(ranked.dir).toBe(row.dataDir);
    }
  });

  test("saving starts with the first edit", () => {
    for (const row of cases.edits) {
      const input = new EventTarget();
      let count = 0, edited = 0, notify = () => {};
      const stop = watchFirstDocumentEditV1({ input, changeCount: () => count, subscribe: (listener) => ((notify = listener), () => {}), edited: () => edited++ });
      for (const step of row.steps) {
        if (step === "touch") input.dispatchEvent(new Event("pointerdown"));
        else {
          if (step === "change") count++;
          notify();
        }
      }
      stop();
      expect([row.name, edited]).toEqual([row.name, row.edited]);
    }
  });

  test("changes in an embedded document count like its own", () => {
    const database = new Database(":memory:");
    for (const row of cases.changes) {
      const counted = database.query("select ?1 ->> 'editCount' + (select count(*) from json_each(?1, '$.entries') entry, json_each(entry.value, '$.mutations') mutation where mutation.value ->> 'store' is not null) as count").get(JSON.stringify(row.history)) as { count: number };
      const entries = Object.fromEntries(Object.entries(row.history.entries).map(([id, entry]) => [
        id, { mutations: ("mutations" in entry ? entry.mutations : []).map((change: { id: string; store?: string }) => ({ store: change.store })) },
      ]));
      expect([row.name, documentChangeCountV1({ ...row.history, entries }), counted.count]).toEqual([row.name, row.count, row.count]);
    }
  });

  test("moving to another alternative or checkpoint asks for a save", () => {
    for (const row of cases.positions) {
      let index = 0, saves = 0, notify = (): void => {};
      const position = (): string => documentPositionV1({ activeAlternativeId: row.shown[index]![0] ?? undefined, currentCheckpointId: row.shown[index]![1] ?? undefined });
      watchDocumentPositionV1({ position, subscribe: (listener) => ((notify = listener), () => {}), moved: () => saves++ });
      for (index = 1; index < row.shown.length; index++) notify();
      expect([row.name, saves]).toEqual([row.name, row.saves]);
    }
  });

  test("only active transfers defer document attachment", () => {
    using oracle = new Database(":memory:");
    const busy = oracle.query<{ pending: number }, [string]>("SELECT count(*) > 0 AS pending FROM json_each(?)");
    for (const row of transfers) {
      expect(busy.get(JSON.stringify(row.initial))?.pending).toBe(Number(row.deferred));
      const running = new Set(row.initial), listeners = new Set<() => void>();
      let ended = 0;
      const remove = whenTransfersEndV1({ current: running }, { current: listeners }, () => ended++);
      expect(remove !== undefined).toBe(row.deferred);
      for (const id of row.finish) {
        expect(ended).toBe(0);
        running.delete(id);
        for (const listener of [...listeners]) listener();
      }
      expect([ended, listeners.size]).toEqual([row.ended, 0]);
      remove?.();
    }
  });

  test("a remembered copy is one that could not be opened only once its opening ended", () => {
    const database = new Database(":memory:");
    for (const row of cases.shown) {
      expect([row, browserShownStateV1(row.state as BrowserDocumentStateV1, row.reopening as "pending" | "missed" | null, row.followed)]).toEqual([row, row.shown as BrowserDocumentStateV1]);
      const ranked = database.query(`select case when ?1 != 'fresh' then ?1 when ?3 then 'diverged' when ?2 = 'missed' then 'unopened' when ?2 = 'pending' then 'opening' else ?1 end as shown`).get(row.state, row.reopening, row.followed) as { shown: string };
      expect(ranked.shown).toBe(row.shown);
    }
  });

  test("browser storage that refuses access counts as none", () => {
    for (const row of cases.storage) {
      const scope = {};
      for (const name of ["indexedDB", "localStorage"] as const) {
        const answer = row[name];
        if (answer !== "absent") Object.defineProperty(scope, name, { get: () => { if (answer === "throws") throw new DOMException("denied", "SecurityError"); return {}; } });
      }
      expect([row.name, browserStorageUsableV1(scope)]).toEqual([row.name, row.usable]);
    }
  });

  test("every text exists in English and German", () => {
    for (const copy of [...Object.values(BROWSER_DOCUMENT_STATE_TEXT_V1), ...Object.values(BROWSER_DOCUMENT_LABELS_V1)]) {
      expect(copy.en.length).toBeGreaterThan(0);
      expect(copy.de.length).toBeGreaterThan(0);
    }
  });
});

describe("a saved document that is being opened", () => {
  for (const [name, error] of [["cancelled", new DOMException("cancelled", "AbortError")], ["failed", new Error("load timed out")]] as const) {
    test(`is never written over when its load is ${name}`, async () => {
      let written = 0, detached = 0;
      const persistence = new FolderArchivePersistenceV1(async () => void written++);
      const route = new FolderReadBackRouteV1<string>(persistence);
      persistence.suspend();
      await persistence.published(false);
      const outcome = await route.archive("saved", () => true, {
        merge: async () => ({ kind: "unmergeable" }),
        load: async () => { await persistence.published(false); throw error; },
        cancelled: (thrown) => thrown instanceof DOMException && thrown.name === "AbortError",
        detach: async () => void detached++,
        history: async () => {},
        refresh: async () => {},
      });
      await persistence.published();
      expect([outcome, detached, written, persistence.writable]).toEqual(["detached", 1, 0, false]);
    });
  }
});

test.each(attachmentCases)("$name", row => {
  const entries = row.attachments.map(([key, entry]) => [String(key), entry as { persistenceBindings: { kind: string; path?: string }[] }] as const);
  using db = new Database(":memory:");
  const expected = db.query<{ id: string; path: string }, [string]>(`select entry.value ->> 0 as id, binding.value ->> 'path' as path
    from json_each(?1) as entry, json_each(entry.value, '$[1].persistenceBindings') as binding
    where binding.value ->> 'kind' = 'folder' and (binding.value ->> 'path' = '/@browser' or substr(binding.value ->> 'path', 1, 10) = '/@browser/')
    group by 1 + 0 having count(*) = 1`).get(JSON.stringify(row.attachments));
  expect(expected === null ? null : [expected.id, expected.path]).toEqual(row.expected);
  for (const order of [entries, [...entries].reverse()]) {
    const actual = browserDocumentAttachmentV1(order);
    expect(row.kind).toBe(actual.kind);
    expect(actual.kind === "folder" ? [actual.key, actual.path] : null).toEqual(row.expected);
    if ("entry" in actual) expect(entries.find(([key]) => key === actual.key)?.[1]).toBe(actual.entry);
  }
});
