import { expect, test } from "bun:test";
import { deliverRetainedZipPlan } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
test("delivers a bounded inline archive after checking ownership", async () => {
 const chunks: Uint8Array[]=[]; let current=0, closed=false;
 const data=JSON.stringify({ version:1, revision:"a".repeat(64), entries:[{ path:"data/readme.txt", text:"hello" }] });
 await deliverRetainedZipPlan("example.zip","application/zip",data,{signal:new AbortController().signal, active:()=>true, beginRead:async()=>({read:async()=>new Uint8Array(),assertCurrent:async()=>{current++;}}), sinkFactory:async()=>({write:async bytes=>{chunks.push(bytes)},close:async()=>{closed=true},abort:async()=>{}})});
 expect(current).toBe(1); expect(closed).toBe(true);
 await Bun.write(new URL("./🗑️generated/zip-oracle.zip", import.meta.url), new Blob(chunks));
});
