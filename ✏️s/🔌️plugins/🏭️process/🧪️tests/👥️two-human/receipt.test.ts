import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {verifyProcessReceiptV1} from "./receipt";

const ticket=new URL("../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/",import.meta.url);
const read=(name:string)=>JSON.parse(readFileSync(new URL(name,ticket),"utf8"));
const peer=read("process-two-peer-receipts.json");
for(const [journey,vectors,defaultLocale] of [["edit",read("process-two-client-edit.json"),"en"],["reconnect",read("process-two-client-reconnect.json"),"en"],["concurrent",peer.concurrent,"de"],["cross-undo",peer.crossUndo,"en"]] as const){
 test(journey+" receipt matches independent portable vectors",()=>{
  for(const vector of vectors.cases){
   const report=structuredClone(vectors.report);
   for(const edit of [{path:vector.path,value:vector.value},...(vector.also??[])]){if(!edit.path.length)continue;let value=report;for(const key of edit.path.slice(0,-1))value=value[key];value[edit.path.at(-1)]=edit.value;}
   const locale=vector.locale??defaultLocale;
   expect(verifyProcessReceiptV1(report,{hub:report.hub,serve:report.serves[0],tag:report.tag,journey,locale}),vector.name).toBe(vector.accepted);
  }
 });
}
