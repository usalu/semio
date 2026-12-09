import { SqliteDatabaseV1 } from "../🟦️.ts";
import type { RuntimeSqliteOptionsV1 } from "../../📋️contract/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const policy = Object.freeze({ busySlice: schema.properties.busySliceMilliseconds.const, deadline: schema.properties.deadlineMilliseconds.const, step: schema.properties.backoffStepMilliseconds.const, maximum: schema.properties.backoffMaximumMilliseconds.const, journal: schema.properties.journalMode.const, synchronous: schema.properties.synchronous.const });

/** 🔁️ (`./🧬️schema/🔣️.json`) How long one blocked attempt waits inside SQLite before the caller gets control back to check its deadline, its signal and to report progress. */
export const sqliteBusySliceMillisecondsV1: number = policy.busySlice;
/** ⏳️ The default bound within which a contended SQLite writer keeps retrying before it gives up. */
export const sqliteBusyDeadlineMillisecondsV1: number = policy.deadline;
/** 🔒️ Bounds, cancels and reports the retries of one contended operation; `deadlineMilliseconds` counts from the first attempt. */
export type SqliteBusyOptionsV1 = Readonly<{ deadlineMilliseconds?: number; signal?: AbortSignal; onWait?: (waitedMilliseconds: number, attempt: number) => void }>;

/** 🔎️ Tells a transient lock contention (`SQLITE_BUSY`, `SQLITE_LOCKED`) from every other failure. */
export function isSqliteBusyV1(error: unknown): boolean {
  const source = error as { code?: unknown; message?: unknown } | null | undefined;
  return /^SQLITE_(BUSY|LOCKED)/u.test(String(source?.code ?? "")) || /database (table )?is locked|SQLITE_BUSY|SQLITE_LOCKED/iu.test(String(source?.message ?? ""));
}
const pause = (milliseconds: number): void => { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, milliseconds); };
/** 🔁️ Runs `attempt` until it stops failing with a transient lock, within the deadline and until the signal aborts; every other failure and the last busy failure after the deadline are thrown unchanged. */
export function retrySqliteBusyV1<T>(attempt: () => T, options: SqliteBusyOptionsV1 = {}): T {
  const started = Date.now(), deadline = options.deadlineMilliseconds ?? sqliteBusyDeadlineMillisecondsV1;
  for (let count = 1; ; count++) {
    options.signal?.throwIfAborted();
    try { return attempt(); } catch (error) {
      const waited = Date.now() - started;
      if (!isSqliteBusyV1(error) || waited >= deadline) throw error;
      options.onWait?.(waited, count);
      pause(Math.min(policy.step * count, policy.maximum, Math.max(1, deadline - waited)));
    }
  }
}
/** 🗃️ Opens a file database for many concurrent processes: a short busy slice, write-ahead logging (readers never block the writer) and `synchronous=NORMAL`; configuration contention is retried within the deadline. */
export function openSqliteSharedV1(path: string, options?: RuntimeSqliteOptionsV1, busy: SqliteBusyOptionsV1 = {}): SqliteDatabaseV1 {
  const db = new SqliteDatabaseV1(path, options);
  try {
    db.exec(`PRAGMA busy_timeout=${sqliteBusySliceMillisecondsV1}`);
    if (options?.readonly !== true) retrySqliteBusyV1(() => db.exec(`PRAGMA journal_mode=${policy.journal}; PRAGMA synchronous=${policy.synchronous}`), busy);
    return db;
  } catch (error) { db.close(); throw error; }
}
/** ✍️ Runs `body` as one short write transaction: `BEGIN IMMEDIATE` is retried while another writer holds the database (bounded, cancellable, with progress), so the body itself never sees contention; the body's failure rolls back and is thrown. The commit is retried too. */
export function withSqliteWriteV1<T>(db: SqliteDatabaseV1, body: () => T, busy: SqliteBusyOptionsV1 = {}): T {
  retrySqliteBusyV1(() => db.exec("BEGIN IMMEDIATE"), busy);
  let result: T;
  try { result = body(); } catch (error) { try { db.exec("ROLLBACK"); } catch {} throw error; }
  try { retrySqliteBusyV1(() => db.exec("COMMIT"), busy); } catch (error) { try { db.exec("ROLLBACK"); } catch {} throw error; }
  return result;
}
