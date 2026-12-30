import { expect,test } from "bun:test";
import fixture from "./outbox-revert-order.fixture.json";
import { durableOutbox,OUTBOX_DATABASE_NAME,OUTBOX_STORE } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import { IndexedDbDouble } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

test("confirmed revert must not leave a previously queued unpinned edit", async () => {
  const local=new IndexedDbDouble(), requestStarted=Promise.withResolvers<void>(), grant=Promise.withResolvers<void>();
  const locks={async request(_name:string,body:()=>Promise<unknown>){requestStarted.resolve();await grant.promise;return body();},async query(){return {held:[]};}};
  const worker=durableOutbox({factory:local.factory,locks:locks as never});
  const page=durableOutbox({factory:local.factory});
  const writer=worker.writer(fixture.scope);
  writer.append([fixture.edit]);await requestStarted.promise;
  await page.discard(fixture.scope);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE)).toHaveLength(0);
  grant.resolve();await writer.settled();
  const remaining=local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id);
  await writer.close();
  expect(remaining).toEqual(fixture.expectedAfterRevert);
});
