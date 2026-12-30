import { expect, test } from "bun:test";
import { createBrowserDocumentWritersV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🗄️browser-documents/🎟️writers/🟦️.ts";

test("only the exact attached program receives a writer binding", async () => {
 let epoch:number|undefined; const tab={epoch:()=>epoch,claim:async()=>({role:"editor" as const,epoch:epoch=7}),release:()=>{epoch=undefined}};
 const writer=createBrowserDocumentWritersV1(async()=>tab),owner={handle:{},instanceId:1},other={handle:{},instanceId:1};
 expect(writer.binding("key",owner).epoch).toBeUndefined();
 await writer.open("key",owner,new AbortController().signal,async binding=>{expect(binding.epoch).toBe(7);return {};});
 expect(writer.binding("key",owner).epoch).toBe(7);expect(writer.binding("key",other).epoch).toBeUndefined();
});


test("refusal and cancellation release only a newly acquired claim", async () => {
 let epoch:number|undefined, releases=0;
 const tab={epoch:()=>epoch,claim:async()=>({role:"editor" as const,epoch:epoch=8}),release:()=>{releases++;epoch=undefined}};
 const writer=createBrowserDocumentWritersV1(async()=>tab),owner={handle:{},instanceId:2};
 expect(await writer.open("x",owner,new AbortController().signal,async()=>null)).toBeNull();
 expect(releases).toBe(1);expect(writer.binding("x",owner).epoch).toBeUndefined();
 const aborted=new AbortController();aborted.abort();
 await expect(writer.open("x",owner,aborted.signal,async()=>({}))).rejects.toThrow();
 expect(releases).toBe(1);
});
