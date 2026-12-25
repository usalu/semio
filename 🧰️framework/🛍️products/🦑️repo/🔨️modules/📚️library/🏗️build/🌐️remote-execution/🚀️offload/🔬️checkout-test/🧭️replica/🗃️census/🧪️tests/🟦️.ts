import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readyCensusV1,settleReadyCensusV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";

/** 🗃️ Contract: workers are chosen from the last complete census while it is usable; the store is read live only without one. Ajv validates every record written. */
const root=mkdtempSync(join(tmpdir(),"census-")),now=1_700_000_000_000,store="/store";
const valid=new Ajv({strict:false}).compile(schema.definitions.Record);
const rows=(origin:string)=>[{origin,liveness:"ready"}];
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test.each(cases)("$name",async row=>{
 const file=join(root,cases.indexOf(row)+".json");
 if(row.record!==null)writeFileSync(file,JSON.stringify({version:1,store:row.record.store??store,takenMs:now-row.record.ageMs,rows:rows("g1-record")}));
 let live=0,refresh=0;
 const chosen=await readyCensusV1({file,store,now:()=>now,live:async()=>{live++;return rows("g1-live");},refresh:async()=>{refresh++;return rows("g1-refresh");}});
 await settleReadyCensusV1(file);
 const written=JSON.parse(readFileSync(file,"utf8"));
 expect(valid(written),JSON.stringify(valid.errors)).toBe(true);
 expect({chosen:chosen[0]!.origin,recorded:written.rows[0].origin,live,refresh}).toEqual({chosen:row.chosen,recorded:row.recorded,live:row.live,refresh:row.refresh});
});
