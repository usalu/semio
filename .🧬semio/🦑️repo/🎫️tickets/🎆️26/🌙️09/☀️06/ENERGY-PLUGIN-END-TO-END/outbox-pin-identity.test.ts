import { expect, test } from "bun:test";
import fixture from "./outbox-pin-identity.fixture.json";
import { durableOutbox, OUTBOX_DATABASE_NAME, OUTBOX_STORE } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/📮️hub-outbox/🗄️durable/🟦️.ts";
import { IndexedDbDouble } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/🗄️indexeddb-double/🟦️.ts";

const draftRows = (local: IndexedDbDouble) => local.rows(OUTBOX_DATABASE_NAME, OUTBOX_STORE).filter(row => typeof row.sequence === "number");

const blob = (hash: string) => ({hash,mediaType:"application/octet-stream",bytes:new Uint8Array([1])});
function pins() {
  const values = new Map<string, Set<string>>(), calls: string[] = [];
  return {
    values,calls,
    pin: async (holder:string,blobs:readonly {hash:string}[]) => {calls.push(holder);for(const item of blobs){const held=values.get(item.hash)??new Set<string>();held.add(holder);values.set(item.hash,held);}},
    acknowledge: async (holder:string) => {for(const held of values.values())held.delete(holder);return {released:1,retained:0};}
  };
}

test("old post-commit release preserves a new generation of the same edit", async () => {
  const local=new IndexedDbDouble(), store=pins(), entered=Promise.withResolvers<void>(), finish=Promise.withResolvers<void>();
  const blobs={...store,acknowledge:async (holder:string)=>{entered.resolve();await finish.promise;return store.acknowledge(holder);}};
  const box=durableOutbox({factory:local.factory,blobs:blobs as never}), first=box.writer(fixture.scope), next=box.writer(fixture.scope);
  const edit={id:fixture.id,dependencies:[],payload:1,blobs:[blob(fixture.hashes.original)]};
  first.append([edit]);await first.settled();const old=store.calls[0]!;
  const through=Number(draftRows(local)[0]!.sequence);
  const deletion=box.discard({...fixture.scope,writer:first.writer,through});await entered.promise;
  next.append([edit]);await next.settled();const replacement=store.calls[1]!;
  finish.resolve();await deletion;
  const rows=draftRows(local);
  expect(rows.map(row=>row.id)).toEqual([fixture.id]);
  expect(old!==replacement).toBe(fixture.expected.holderGenerationsDistinct);
  expect(store.values.get(fixture.hashes.original)?.has(replacement)).toBe(fixture.expected.replacementPinned);
  await first.close();await next.close();
});

test("scope component delimiters cannot make two record holders alias", async () => {
  const local=new IndexedDbDouble(),store=pins(),box=durableOutbox({factory:local.factory,blobs:store as never});
  const first=box.writer(fixture.collision[0]!),second=box.writer(fixture.collision[1]!);
  const edit={id:fixture.id,dependencies:[],payload:1,blobs:[blob(fixture.hashes.original)]};
  first.append([edit]);await first.settled();second.append([edit]);await second.settled();
  const holder=store.calls[1]!;
  const through=Number(draftRows(local)[0]!.sequence);
  await box.discard({...fixture.collision[0]!,writer:first.writer,through});
  expect(draftRows(local)).toHaveLength(1);
  expect(store.values.get(fixture.hashes.original)?.has(holder)).toBe(fixture.expected.foreignScopePinned);
  await first.close();await second.close();
});

test("a skipped duplicate id does not retain its unadmitted blob pin", async () => {
  const local=new IndexedDbDouble(),store=pins(),box=durableOutbox({factory:local.factory,blobs:store as never});
  const first=box.writer(fixture.scope),second=box.writer(fixture.scope);
  first.append([{id:fixture.id,dependencies:[],payload:1,blobs:[blob(fixture.hashes.original)]}]);await first.settled();
  second.append([{id:fixture.id,dependencies:[],payload:2,blobs:[blob(fixture.hashes.duplicate)]}]);await second.settled();
  expect(draftRows(local)).toHaveLength(1);
  expect((store.values.get(fixture.hashes.duplicate)?.size??0)>0).toBe(fixture.expected.duplicateRetainsExtraBlob);
  await first.close();await second.close();
});

test("adoption keeps the original row's pin custody until removal", async () => {
  const local=new IndexedDbDouble(),store=pins(),held=new Set<string>();
  const locks={
    async request<T>(name:string, options:LockOptions | LockGrantedCallback<T>, callback?:LockGrantedCallback<T>):Promise<T> {
      const body=typeof options==="function"?options:callback!;
      if(held.has(name)) {
        if(typeof options!=="function" && options.ifAvailable) return body(null);
        throw new Error("unexpected blocking lock request");
      }
      held.add(name);
      try { return await body({name,mode:"exclusive"}); }
      finally { held.delete(name); }
    },
    async query(){return {};},
  };
  const box=durableOutbox({factory:local.factory,locks,blobs:store as never});
  const first=box.writer(fixture.scope);first.append([{id:fixture.id,dependencies:[],payload:1,blobs:[blob(fixture.hashes.original)]}]);await first.settled();await first.close();
  const second=box.writer(fixture.scope);expect(await second.adopt()).toMatchObject([{id:fixture.id,pinHolder:store.calls[0]}]);
  expect(store.values.get(fixture.hashes.original)?.size).toBe(1);
  second.remove([fixture.id]);await second.settled();
  expect(store.values.get(fixture.hashes.original)?.size).toBe(0);
  expect(draftRows(local)).toHaveLength(0);await second.close();
});

test("retry reuses the pending admission holder and removes it once", async () => {
  const local=new IndexedDbDouble(),store=pins(); let attempts=0;
  const blobs={...store,pin:async (holder:string,items:readonly {hash:string}[])=>{await store.pin(holder,items);if(++attempts===1)throw new Error("transient pin failure");}};
  const box=durableOutbox({factory:local.factory,blobs:blobs as never}),writer=box.writer(fixture.scope);
  writer.append([{id:fixture.id,dependencies:[],payload:1,blobs:[blob(fixture.hashes.original)]}]);await writer.settled();
  expect(draftRows(local)).toHaveLength(0);
  writer.append([]);await writer.settled();
  expect(store.calls).toHaveLength(2);expect(store.calls[0]).toBe(store.calls[1]);
  expect(draftRows(local)).toHaveLength(1);
  writer.remove([fixture.id]);await writer.settled();
  expect(store.values.get(fixture.hashes.original)?.size).toBe(0);await writer.close();
});
