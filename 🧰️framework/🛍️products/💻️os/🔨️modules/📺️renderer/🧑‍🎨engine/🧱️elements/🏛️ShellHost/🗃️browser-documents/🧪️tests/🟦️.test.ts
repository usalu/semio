/** 🧪️ The browser document states against their language-neutral table; SQLite ranks the same table independently. */
import { Database } from "bun:sqlite";
import { describe, expect, test } from "bun:test";
import type { ArtifactSyncStatus } from "@semio-tech/framework/backbone";
import { browserBackupIsLiveV1, browserDocumentStateV1, BROWSER_DOCUMENT_LABELS_V1, BROWSER_DOCUMENT_STATE_TEXT_V1, documentChangeCountV1, documentPositionV1, watchDocumentPositionV1, watchFirstDocumentEditV1, whenTransfersEndV1, browserOnlyShellV1, browserShownStateV1, browserWouldLoseV1, type BrowserDocumentStateV1 } from "../🟦️.ts";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1 } from "../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import cases from "./🧫️states.json";
import transfers from "./🧫️transfers.json";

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
            when code = 'external-divergence' then 'diverged' when code is not null then 'failed' when not status then 'starting' when writer = 0 then 'follower' when persisted and pending = 0 then 'saved' else 'saving' end as state from i`)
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
      expect([row.name, documentChangeCountV1(row.history), counted.count]).toEqual([row.name, row.count, row.count]);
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

  test("a remembered copy that is not attached is one that could not be opened", () => {
    expect([browserShownStateV1("fresh", true, false), browserShownStateV1("fresh", false, false), browserShownStateV1("unavailable", true, true), browserShownStateV1("saved", true, false), browserShownStateV1("fresh", true, true)]).toEqual(["unopened", "fresh", "unavailable", "saved", "diverged"]);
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
