/** ♻️ Law: the collector never runs the scoped optional recovery that needs the retained graph image exclusively (it failed whole runs with a receiver that is not ready): it reports the skip in both languages and the other graph phases run; a port that is given still runs.
 * @see ../../🚰️reclaim/🟦️.ts */
import {expect,test} from "bun:test";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {reclaimGraphOptionalV1,type GraphReclaimPortsV1} from "../../🚰️reclaim/🟦️.ts";

const ledger=cacheLedgerV1(),target=ledger.areas.find(area=>area.id==="graph-inference")!.reclaim!.targetAvailableBytes;
const ports=(log:string[],optional:boolean):GraphReclaimPortsV1=>({
 exclusive:async()=>({release:()=>{log.push("release");}}),
 open:async()=>({close:async()=>{log.push("close");}}),
 free:async()=>target-1,
 selected:async()=>{log.push("selected");},
 ...(optional?{optional:async()=>{log.push("optional");}}:{}),
 lru:async()=>{log.push("lru");return{usedBytes:0,maximumBytes:1,targetBytes:1,remainingBytes:0,retiredGroups:0,retiredFiles:0,retiredBytes:0,busy:0,protected:0,cancelled:false};}
});

test("without an optional recovery port the skip is reported in both languages and the collection goes on",async()=>{
 for(const [language,words] of [["en","not run by the collector"],["de","läuft nicht im Sammler"]] as const){
  const log:string[]=[],text=await reclaimGraphOptionalV1("/w",ledger,false,language,ports(log,false));
  expect(text).toContain(words);expect(log).toContain("lru");expect(log).not.toContain("optional");expect(log.slice(-2)).toEqual(["release","close"]);
 }
});

test("a given optional recovery port still runs",async()=>{
 const log:string[]=[];
 await reclaimGraphOptionalV1("/w",ledger,false,"en",ports(log,true));
 expect(log).toContain("optional");
});
