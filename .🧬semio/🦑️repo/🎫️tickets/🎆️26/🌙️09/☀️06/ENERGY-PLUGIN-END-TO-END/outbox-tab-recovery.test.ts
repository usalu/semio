import { expect, test } from "bun:test";
import fixture from "./outbox-tab-recovery.fixture.json";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import { IndexedDbDouble } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

test("writer-scoped cleanup must retain another tab's adopted draft", async () => {
  const db = new IndexedDbDouble(), held = new Set<string>();
  const locks = {
    async request(name: string, run: () => Promise<void>) { held.add(name); try { await run(); } finally { held.delete(name); } },
    async query() { return { held: [...held].map(name => ({ name })) }; },
  };
  const box = durableOutbox({ factory: db.factory, locks: locks as never });
  const abandoned = box.writer(fixture.scope);
  abandoned.append([{ id: fixture.abandoned, dependencies: [], payload: fixture.abandoned }]);
  await abandoned.settled(); await abandoned.close();
  const other = box.writer(fixture.scope);
  other.append([{ id: fixture.other, dependencies: [], payload: fixture.other }]);
  await other.settled();
  const current = box.writer(fixture.scope);
  expect((await current.adopt()).map(row => row.id)).toEqual([fixture.abandoned]);
  current.append([{ id: fixture.current, dependencies: [], payload: fixture.current }]);
  await current.settled();
  await box.discard({ ...fixture.scope, writer: current.writer, through: Number.MAX_SAFE_INTEGER });
  const retained = db.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).map(row => row.id);
  await current.close(); await other.close();
  expect(retained).toEqual(fixture.expectedRetained);
});
