import { expect, test } from "bun:test";
import Ajv from "ajv";
import { observeBrowserDocumentNameV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/📛️name/🟦️.ts";

test("refreshes the exact name and discards stale asynchronous reads", async () => {
 let notify=()=>{}, pending:((rows:readonly {id:string;name:string}[])=>void)[]=[];
 const library={subscribe:(listener:()=>void)=>{notify=listener;return ()=>{notify=()=>{}}},list:()=>new Promise<readonly {id:string;name:string}[]>(resolve=>pending.push(resolve))};
 const names:(string|null)[]=[]; const stop=observeBrowserDocumentNameV1(library,"one",name=>names.push(name));
 notify(); pending[1]!([{id:"one",name:"new"}]); await Promise.resolve(); pending[0]!([{id:"one",name:"old"}]); await Promise.resolve();
 expect(new Ajv().validate({const:["new"]},names)).toBe(true); stop(); notify(); expect(pending.length).toBe(2);
});


test("shell exposes its reactive document name hook", async () => {
 const shell = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx");
 expect(typeof shell.useBrowserDocumentNameV1).toBe("function");
 expect(typeof shell.keepInBrowserV1).toBe("function");
});


test("document content closure is pinned and a missing chunk is refused", async () => {
 const { blake3Hex } = await import("../../../../../../../🧰️framework/🔨️modules/🔏️hash/🟦️.ts");
 const { keepBrowserImagesV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🫧️images/🟦️.ts");
 const { storedReferenceLine } = await import("../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts");
 const bytes = new TextEncoder().encode("attachment"), hash=blake3Hex(bytes), line=storedReferenceLine([{root:hash,byteSize:bytes.length}])!;
 const pinned:string[]=[]; const store={get:async(key:string)=>key===hash?{hash,bytes,mediaType:"application/octet-stream",size:bytes.length}:undefined,pin:async(_holder:string,blobs:readonly {hash:string}[])=>{pinned.push(...blobs.map(row=>row.hash))}};
 expect(await keepBrowserImagesV1(store as never,"doc",[line])).toEqual([hash]);expect(pinned).toEqual([hash]);
 await expect(keepBrowserImagesV1({...store,get:async()=>undefined} as never,"doc",[line])).rejects.toThrow();
});


test("save status follows acknowledgment and failures", async () => {
 const { deriveSavedStateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/💾️saved-state/🟦️.ts");
 expect(deriveSavedStateV1({persisted:true,pendingMutations:0} as never).kind).toBe("saved");
 expect(deriveSavedStateV1({persisted:true,pendingMutations:1} as never).kind).toBe("unsaved");
 expect(deriveSavedStateV1({persisted:true,pendingMutations:0,writeFailure:{code:"browser-quota"}} as never).kind).toBe("unsaved");
});
