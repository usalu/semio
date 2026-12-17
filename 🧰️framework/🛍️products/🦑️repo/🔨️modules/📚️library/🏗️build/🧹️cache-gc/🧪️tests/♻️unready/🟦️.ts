/** ♻️ Law: a missing optional recovery is reported in both languages and a consuming recovery runs only after ordinary collection.
 * @see ../../🚰️reclaim/🟦️.ts */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {cacheLedgerV1} from "../../../../⚡️caching/💾️storage/🧾️ledger/🟦️.ts";
import {reclaimGraphOptionalV1,type GraphReclaimPortsV1} from "../../🚰️reclaim/🟦️.ts";

const ledger=cacheLedgerV1(),target=ledger.areas.find(area=>area.id==="graph-inference")!.reclaim!.targetAvailableBytes;
const ports=(log:string[],optional:boolean):GraphReclaimPortsV1=>({
 exclusive:async()=>({release:()=>{log.push("release");}}),
 open:async()=>({close:async()=>{log.push("close");}}),
 free:async()=>target-1,
 selected:async()=>{log.push("selected");},
 ...(optional?{optional:async()=>{log.push("optional");return{consumed:true as const,acquired:false as const};}}:{}),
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

test("optional recovery consumes the receiver only after all ordinary phases",async()=>{
 const db=new Database(":memory:");try{for(const acquired of [false,true]){
  const events:string[]=[],record=(event:string)=>events.push(event);let live=true;
  const check=(event:string)=>{expect(live,event).toBe(true);record(event);};
  const run:GraphReclaimPortsV1={
   exclusive:async()=>({release:()=>record("release")}),open:async()=>({close:async()=>record("close")}),
   free:async()=>{check("free");return target-1;},selected:async()=>{check("selected");},
   lru:async()=>{check("lru");return{usedBytes:0,maximumBytes:1,targetBytes:1,remainingBytes:0,retiredGroups:0,retiredFiles:0,retiredBytes:0,busy:0,protected:0,cancelled:false};},
   optional:async()=>{check("optional");live=false;return acquired?{consumed:true,acquired:true,availableBytes:target,retiredBytes:1,retiredFiles:1}:{consumed:true,acquired:false,retiredBytes:0,retiredFiles:0};}
  };
  await reclaimGraphOptionalV1("/w",ledger,false,"en",run);
  const result=db.query("select sum(value='optional') calls, max(case when value='lru' then key end)<min(case when value='optional' then key end) ordinary_first, sum(case when value='free' and key>(select min(key) from json_each(?1) where value='optional') then 1 else 0 end) reads_after from json_each(?1)").get(JSON.stringify(events));
  expect(result).toEqual({calls:1,ordinary_first:1,reads_after:0});expect(events.slice(-2)).toEqual(["release","close"]);
 }}finally{db.close();}
});
