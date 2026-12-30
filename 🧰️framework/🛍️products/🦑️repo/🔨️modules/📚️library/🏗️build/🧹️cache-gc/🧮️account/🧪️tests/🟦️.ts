/** 🧮️ Law: the account a clean-up writes is read back as written, and the `cache-images` class counts from it what no line about images says.
 * @see ../🟦️.ts, ./🔣️.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {collectCacheImagesV1,type CacheImagePortsV1} from "../../../🧺️fleet-collect/🖼️cache-images/🟦️.ts";
import {fleetCollectTextV1} from "../../../🧺️fleet-collect/🟦️.ts";
import {cacheGcAccountLineV1,cacheGcAccountOfV1,cacheGcPartsV1} from "../🟦️.ts";
import corpus from "./🔣️.json";

const GiB=2**30,signal=new AbortController().signal;

test("an account is read back as written; a damaged or absent one states nothing",()=>{
 const parts=cacheGcPartsV1({ledger:7,contentStore:0,bounds:{"run-records":9,"bad id":3,"nothing":0}});
 expect(parts).toEqual({ledger:7,"bound:run-records":9});
 expect(cacheGcAccountOfV1(`a line\n${cacheGcAccountLineV1(false,{ledger:1})}\n${cacheGcAccountLineV1(false,parts)}\nlast`)).toEqual({version:1,dryRun:false,parts});
 for(const damaged of["","semio-cache-gc-account {",'semio-cache-gc-account {"version":2,"dryRun":false,"parts":{}}','semio-cache-gc-account {"version":1,"dryRun":false,"parts":{"ledger":-1}}','semio-cache-gc-account {"version":1,"dryRun":false,"parts":{"elsewhere":1}}'])expect(cacheGcAccountOfV1(damaged),damaged).toBeUndefined();
});

for(const row of corpus.cases)test(`the class counts from the account: ${row.name}`,async()=>{
 const tail=row.account===null?"collected":cacheGcAccountLineV1(false,cacheGcPartsV1(row.account as Parameters<typeof cacheGcPartsV1>[0]));
 const ports:CacheImagePortsV1={volume:()=>({freeBytes:4*GiB,totalBytes:228*GiB}),oversize:()=>[],repo:()=>"/bin/repo",start:async()=>({code:0,tail})};
 const outcome=await collectCacheImagesV1("/w",ports,{dryRun:false,signal,report:()=>{},environment:{}}),db=new Database(":memory:");
 try{
  const onHost=db.query("select coalesce(sum(value->>'bytes'),0) as sum from json_each(?1) where value->>'reason'<>'removed-entries'").get(JSON.stringify(outcome.items??[]));
  expect(onHost).toEqual({sum:row.bytes});
 }finally{db.close();}
 expect(outcome.bytes).toBe(row.bytes);
 expect((outcome.items??[]).map(item=>item.reason)).toEqual(row.reasons);
 expect((outcome.kept??[]).some(kept=>kept.reason==="nothing-due")).toBe(row.nothingDue);
 expect(outcome.keptItems!.some(item=>item.path.startsWith("semio-cache-gc-account"))).toBe(false);
 for(const reason of row.reasons)for(const language of["en","de"] as const)expect(fleetCollectTextV1(language,`reason.${reason}`),reason).not.toContain(`reason.${reason}`);
});
