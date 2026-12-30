/** 🧷 Checks the actor queue boundary without borrowing the native document. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🧫️archive-actor-admission.json" with { type: "json" };
import { ReservationSnapshotReads } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🎭️actor/🟦️.ts";

const sql = new Database(":memory:");
sql.exec("CREATE TABLE admission (current INTEGER NOT NULL CHECK (current IN (0,1)));");

for (const row of fixture) test(row.title, async () => {
  let current = true, nativeCalls = 0;
  let proceed!: () => void;
  const waiting = new Promise<void>(resolve => { proceed = resolve; });
  const hub = {
    session: { scope: { documentId: "remodel" }, child: {}, generation: 1n },
    backbone: { assertDocumentOwnerCurrent() {} },
    lanes: {
      async enqueueTurn<T>(run: () => T): Promise<Awaited<T>> { await waiting; return await run(); },
      async invokeCommandPage() { nativeCalls++; throw Error("fixture-native-boundary"); },
    },
  };
  const reader = new ReservationSnapshotReads(hub as unknown as ConstructorParameters<typeof ReservationSnapshotReads>[0]);
  const result = reader.readArchive(() => current);
  current = row.current;
  proceed();
  await expect(result).rejects.toThrow(row.expected);
  expect(nativeCalls).toBe(row.nativeCalls);
  sql.exec("DELETE FROM admission;");
  sql.query("INSERT INTO admission VALUES (?)").run(Number(row.current));
  const reference = sql.query("SELECT COUNT(*) AS nativeCalls FROM admission WHERE current = 1").get();
  expect(reference).toEqual({ nativeCalls: row.nativeCalls });
});
