/** 🧮️ Law: the `cache-images` class answers what it gave back by its own count, names what it passed over and that nothing was due, and keeps the free space of the host volume as a figure of its own, so that a "0 bytes" explains itself.
 * @see ../../🖼️cache-images/🟦️.ts, ./🔣️.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {fleetCollectTextV1} from "../../🟦️.ts";
import {cacheImageStoreRowsV1,collectCacheImagesV1,type CacheImagePortsV1} from "../../🖼️cache-images/🟦️.ts";
import corpus from "./🔣️.json";

const GiB=2**30,signal=new AbortController().signal;
type Case=(typeof corpus.cases)[number];
const run=(row:Case)=>{
 let volume=0,asked=0;const lines:string[]=[],rows=(pairs:(string|number)[][])=>pairs.map(([partition,gib])=>({partition:String(partition),bytes:Number(gib)*GiB}));
 const ports:CacheImagePortsV1={volume:()=>({freeBytes:row.free[Math.min(volume++,1)]!*GiB,totalBytes:228*GiB}),oversize:()=>rows(asked++===0?row.oversize:row.remaining),repo:()=>"/bin/repo",start:async()=>({code:0,tail:row.lines.join("\n")})};
 return collectCacheImagesV1("/w",ports,{dryRun:false,signal,report:line=>lines.push(line),environment:{}}).then(outcome=>({outcome,lines}));
};

for(const row of corpus.cases)test(`the class says what it won: ${row.name}`,async()=>{
 const{outcome,lines}=await run(row),db=new Database(":memory:");
 try{
  expect(outcome.bytes).toBe(row.bytes);
  expect(db.query("select coalesce(sum(value->>'bytes'),0) as sum from json_each(?1)").get(JSON.stringify(outcome.items??[]))).toEqual({sum:row.bytes});
 }finally{db.close();}
 expect((outcome.items??[]).map(item=>item.path)).toEqual(row.items);
 expect((outcome.kept??[]).map(kept=>[kept.reason,kept.count])).toEqual(row.kept);
 const host=outcome.keptItems!.find(item=>item.reason==="host-free-measured")!;
 expect(host.path).toContain(`${row.free[0]!*GiB} -> ${row.free[1]!*GiB} bytes`);
 expect(host.bytes).toBe(row.hostGain);
 expect(lines.join("\n")).toContain("by its own count");expect(lines.join("\n")).toContain("nach eigener Zählung");
});

test("every new reason and line is told in English and German",()=>{
 for(const language of["en","de"] as const)for(const key of["reason.image-passed-over","reason.image-given-back","reason.nothing-due","reason.host-free-measured"])expect(fleetCollectTextV1(language,key).length,key).toBeGreaterThan(20);
 expect(fleetCollectTextV1("de","item.host-free",{path:"x"})).toContain("auch andere schreiben");
});

test("the result says how much of the content store is held and by whom, and what is free to go",async()=>{
 const row=(bytes:number)=>({objects:bytes,bytes:bytes*GiB}),census={version:1 as const,atMs:0,objects:36,bytes:36*GiB,classes:{pinned:row(22),held:row(4),leased:row(3),linked:row(0),expired:row(1),young:row(2),unreferenced:row(4)},holders:[{kind:"unit-cache" as const,holder:"a",label:"/w/units",entries:7,objects:4,bytes:4*GiB},{kind:"pin" as const,holder:"b",label:"remote-cache-live",entries:0,objects:22,bytes:22*GiB}]};
 const rows=cacheImageStoreRowsV1(census,60000*10),db=new Database(":memory:");
 try{
  const sum=db.query("select sum(value->>'bytes') as sum from json_each(?1) where value->>'reason' in ('content-store-pinned','content-store-held','content-store-leased','content-store-linked','content-store-free')").get(JSON.stringify(rows));
  expect(sum).toEqual({sum:census.bytes});
 }finally{db.close();}
 expect(rows.map(item=>[item.reason,item.bytes/GiB]).slice(0,3)).toEqual([["content-store-total",36],["content-store-pinned",22],["content-store-held",4]]);
 expect(rows.filter(item=>item.reason==="content-store-holder").map(item=>item.path)).toEqual(["pin remote-cache-live (0 entries)","unit-cache /w/units (7 entries)"]);
 expect(rows[0]!.path).toContain("counted 10 min ago");
 for(const free of[4,100]){
  const{outcome}=await (async()=>{const ports:CacheImagePortsV1={volume:()=>({freeBytes:free*GiB,totalBytes:228*GiB}),store:async()=>census,oversize:()=>[],repo:()=>"/bin/repo",start:async()=>({code:0,tail:"collected"})};return{outcome:await collectCacheImagesV1("/w",ports,{dryRun:false,signal,report:()=>{},environment:{}})};})();
  expect(outcome.keptItems!.filter(item=>item.reason.startsWith("content-store-")).length,String(free)).toBe(rows.length);
  expect((outcome.kept??[]).some(kept=>kept.reason.startsWith("content-store-"))).toBe(false);
 }
 expect(cacheImageStoreRowsV1(undefined,0)).toEqual([]);
 for(const language of["en","de"] as const)for(const name of["total","pinned","held","leased","linked","free","holder"])expect(fleetCollectTextV1(language,`reason.content-store-${name}`).length).toBeGreaterThan(10);
});
