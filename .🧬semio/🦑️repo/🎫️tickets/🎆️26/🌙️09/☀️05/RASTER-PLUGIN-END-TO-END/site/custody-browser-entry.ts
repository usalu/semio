import { createBrowserStoreV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { browserCustodyHolderV1, withBrowserCustodyV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { runBrowserCustodyRecoveryPassV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🔒️custody/🔄️sweep/🟦️.ts";
import { browserLibraryBlobsV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts";
import { browserBlobStore } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { blake3Hex } from "@semio-tech/framework-hash";

const database = new URL(location.href).searchParams.get("db");
if (!database || !navigator.locks) throw new Error("custody preflight requires an isolated database and Web Locks");
const records = await openIndexedRecordStoreV1(indexedDB, database);
const store = await createBrowserStoreV1(records);
const blobs = browserBlobStore({ factory: indexedDB });
const archive = new Uint8Array([9, 8, 7]);
const payload = new Uint8Array([1, 3, 5, 7]);
const hash = blake3Hex(payload);
const source = `${database}-source`, copy = `${database}-copy`, forged = `${database}-forged`;
const previousCopy = `${database}-previous`, forgedPrevious = `${database}-forged-previous`;
const library = (id: string) => browserLibraryV1(store, browserLibraryBlobsV1(blobs), () => id, navigator.locks);
const pendingIds = Array.from({length:5}, (_,index) => database + "-pending-" + index);
const liveId = database + "-live";
const pinPending = async (id:string, permit:Parameters<Parameters<typeof withBrowserCustodyV1>[2]>[0]) => {
  const {generation}=await store.reserveCustody(id,permit);
  await blobs.pin(browserCustodyHolderV1(id,generation),[{hash,bytes:payload,mediaType:"application/octet-stream",encoding:"raw"}]);
};
const custodyPreflight = {
  async seed() {
    await library(source).create("Source", "s.draw");
    await withActiveBrowserCustodyV1(store, navigator.locks, source, async scope => {
      await blobs.pin(scope.holder, [{ hash, bytes: payload, mediaType: "application/octet-stream", encoding: "raw" }]);
      const written = await store.write(source, archive, null, { references: [hash], custody: scope.custody });
      if (!written.ok) throw new Error(written.reason);
    });
    if (!await store.prove(source, archive)) throw new Error("source proof failed");
    await withActiveBrowserCustodyV1(store, navigator.locks, source, async scope => {
      const earlier = await store.write(source, new Uint8Array([9, 8, 6]), 1, { references: [hash], custody: scope.custody });
      if (!earlier.ok) throw new Error(earlier.reason);
      const newest = await store.write(source, new Uint8Array([9, 8, 5]), earlier.revision, { references: [hash], custody: scope.custody });
      if (!newest.ok) throw new Error(newest.reason);
    });
    const head = await store.read(source), previous = await store.previous(source), proven = await store.proven(source);
    if (!head || !previous || !proven) throw new Error("source head or recovery checkpoints missing");
    return { head: [...head.bytes], previous: [...previous.bytes], proven: [...proven.bytes] };
  },
  async copy() {
    const proven = await store.proven(source);
    if (!proven) throw new Error("proven selection missing");
    return library(copy).copyVersion(source, "Copy", { ...proven, kind: "proven" });
  },
  async copyForged() {
    const proven = await store.proven(source);
    if (!proven) throw new Error("proven selection missing");
    return library(forged).copyVersion(source, "Forged", { ...proven, bytes: new Uint8Array([9, 8, 5]), kind: "proven" });
  },
  async copyHeadAsPrevious() {
    const head = await store.read(source);
    if (!head) throw new Error("source head missing");
    return library(forgedPrevious).copyVersion(source, "Forged previous", { ...head, kind: "previous" });
  },
  async copyPrevious() {
    const previous = await store.previous(source);
    if (!previous) throw new Error("previous selection missing");
    const id = await library(previousCopy).copyVersion(source, "Previous", { ...previous, kind: "previous" });
    const saved = await store.read(id);
    if (!saved) throw new Error("previous copy missing");
    await library(previousCopy).remove(id);
    await library(previousCopy).purge(id);
    return [...saved.bytes];
  },
  async seedPending() {
    for (const id of pendingIds) await withBrowserCustodyV1(navigator.locks,id,permit=>pinPending(id,permit));
    let entered!:()=>void,failed!:(error:unknown)=>void;
    const ready=new Promise<void>((resolve,reject)=>{entered=resolve;failed=reject;});
    void withBrowserCustodyV1(navigator.locks,liveId,async permit=>{try{await pinPending(liveId,permit);entered();await new Promise<void>(()=>{});}catch(error){failed(error);}});
    await ready;return {pendingIds,liveId};
  },
  async pages() {
    let cursor:readonly (string|number)[]|undefined;const pages:string[][]=[];
    do {const page=await store.custodyRecoveryPage(cursor,2);pages.push(page.items.map(row=>row.id));cursor=page.next??undefined;}while(cursor);
    return pages;
  },
  async sweep() {
    const result=await runBrowserCustodyRecoveryPassV1(store,blobs,navigator.locks,new AbortController().signal,async()=>{});
    const holders=await blobs.holders();return {...result,holders,liveHolder:browserCustodyHolderV1(liveId,1)};
  },
  async verify() {
    await library(source).remove(source);
    await library(source).purge(source);
    const saved = await store.read(copy), blob = await blobs.get(hash), holders = await blobs.holders();
    if (!saved || !blob) throw new Error("copy or blob missing after source purge");
    if (await store.read(forged) || await store.read(forgedPrevious)) throw new Error("newer unproven archive was published");
    const custody = await withBrowserCustodyV1(navigator.locks, copy, permit => store.readCustody(copy, permit));
    if (!custody || custody.state !== "active") throw new Error("winner custody missing");
    return { archive: [...saved.bytes], payload: [...blob.bytes], holders, expectedHolder: browserCustodyHolderV1(copy, custody.generation), generation: custody.generation };
  },
  close() { records.close(); },
};
export type CustodyPreflightV1 = typeof custodyPreflight;
Object.assign(window, { custodyPreflight });
