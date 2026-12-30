import { expect, test } from "bun:test";
import { browserLibraryV1, documentFileV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";

test("aborting an import during recovery does not reserve new custody", async () => {
  const started = Promise.withResolvers<void>(), read = Promise.withResolvers<null>(); let reads = 0, reserves = 0;
  const store = { readCustody: async () => { if (++reads === 1) { started.resolve(); return read.promise; } return {state:"pending",generation:1}; }, readRetiringCustody: async () => null, reserveCustody: async () => {reserves++;return {generation:1};}, retirePendingCustody: async () => true };
  const blobs = {};
  const locks = {request: async (name:string, _options:unknown, callback:(lock:unknown)=>Promise<unknown>) => callback({name,mode:"exclusive"})};
  const library = browserLibraryV1(store as never,blobs as never,()=>"fresh",locks as never);
  const file = await documentFileV1({name:"Drawing",schema:"drawing"},new Uint8Array([1]),[]);
  const controller = new AbortController(); const pending = library.open(file,controller.signal);
  await started.promise; controller.abort(); read.resolve(null);
  await expect(pending).rejects.toBeDefined(); expect(reserves).toBe(0);
});
