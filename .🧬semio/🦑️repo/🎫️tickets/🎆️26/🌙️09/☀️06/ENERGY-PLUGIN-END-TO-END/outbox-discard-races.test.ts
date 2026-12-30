import { expect, test } from "bun:test";
import fixture from "./outbox-discard-races.fixture.json";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import { IndexedDbDouble } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

test("scope and writer selection preserve all other committed rows", async () => {
  const local = new IndexedDbDouble(), box = durableOutbox({factory:local.factory});
  const writers = [fixture.scope,fixture.scope,...fixture.otherScopes].map(scope=>box.writer(scope));
  for (const [index,id] of [fixture.lost,...fixture.retained].entries()) {
    writers[index]!.append([{id,dependencies:[],payload:id}]);
    await writers[index]!.settled();
  }
  await box.discard({...fixture.scope,writer:writers[0]!.writer,through:1});
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual(fixture.retained);
  await box.discard(fixture.scope);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual(fixture.retained.slice(1));
  for (const writer of writers) await writer.close();
});

test("counterexample: post-commit acknowledgement can unpin a replacement row", async () => {
  const local = new IndexedDbDouble(), pins = new Set<string>();
  const entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const blobs = {
    pin: async (holder:string) => { pins.add(holder); },
    acknowledge: async (holder:string) => { entered.resolve(); await finish.promise; pins.delete(holder); return {released:1,retained:0}; }
  };
  const box = durableOutbox({factory:local.factory,blobs:blobs as never});
  const first = box.writer(fixture.scope), next = box.writer(fixture.scope);
  const edit = {id:fixture.lost,dependencies:[],payload:1,blobs:[{...fixture.blob,bytes:new Uint8Array([1])}]};
  first.append([edit]); await first.settled();
  const deleting = box.discard({...fixture.scope,writer:first.writer,through:1});
  await entered.promise;
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE)).toHaveLength(0);
  next.append([edit]); await next.settled();
  const holder = `${fixture.scope.user}/${fixture.scope.document}/${fixture.lost}`;
  expect(pins.has(holder)).toBe(true);
  finish.resolve(); await deleting;
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual([fixture.lost]);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE)[0]?.pinned).toBe(true);
  expect(pins.has(holder)).toBe(false);
  await first.close(); await next.close();
});

test("counterexample: a queued pin can publish after a completed discard", async () => {
  const local = new IndexedDbDouble(), entered = Promise.withResolvers<void>(), finish = Promise.withResolvers<void>();
  const blobs = {
    pin: async () => { entered.resolve(); await finish.promise; },
    acknowledge: async () => ({released:1,retained:0})
  };
  const box = durableOutbox({factory:local.factory,blobs:blobs as never}), writer = box.writer(fixture.scope);
  writer.append([{id:fixture.lost,dependencies:[],payload:1,blobs:[{...fixture.blob,bytes:new Uint8Array([1])}]}]);
  await entered.promise; await box.discard(fixture.scope);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE)).toHaveLength(0);
  finish.resolve(); await writer.settled();
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual([fixture.lost]);
  await writer.close();
});

test("a delayed sequence-bounded notice preserves later rows of that writer", async () => {
  const local = new IndexedDbDouble(), box = durableOutbox({factory:local.factory}), writer = box.writer(fixture.scope);
  writer.append([{id:fixture.lost,dependencies:[],payload:1}]); await writer.settled();
  const notice = {...fixture.scope,writer:writer.writer,through:1};
  writer.append([{id:"newer-edit",dependencies:[],payload:2}]); await writer.settled();
  await box.discard(notice);
  expect(local.rows(OUTBOX_DATABASE_NAME,OUTBOX_STORE).map(row=>row.id)).toEqual(["newer-edit"]);
  await writer.close();
});
