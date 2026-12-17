import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {readyWardenPeakMegabytesV1,readyFailureAppliesV1,readyDecideV1} from "../../🟦️.ts";
import rows from "./resource-retry.json" with {type:"json"};
import schema from "./resource-retry.schema.json" with {type:"json"};

test("only attributed warden peaks inform a bounded stage retry",()=>{
 expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of rows.peaks){
  const oracle=db.query("with r as (select cast(key as integer) n,json_extract(value,'$.stage') stage,json_extract(value,'$.outcome') outcome,json_extract(value,'$.sender') sender,json_extract(value,'$.peakMegabytes') peak from json_each(?1)), recent as (select * from r where stage='native' order by n desc limit 16) select coalesce(max(peak),0) peak from recent where outcome='interrupted' and sender='warden' and peak>0 and n>coalesce((select max(n) from recent where outcome='ok' and peak>0),-1)").get(JSON.stringify(row.runs)) as {peak:number};
  expect(oracle.peak,row.id).toBe(row.expected);expect(readyWardenPeakMegabytesV1('native',row.runs),row.id).toBe(row.expected);
 }
 for(const row of rows.backoff){
  const oracle=db.query("select (?1 or (?2 and ?3 in ('memory-cancelled','disk-guard','image-full','store-full'))) applies").get(Number(row.sameDigest),Number(row.sameStage),row.code) as {applies:number};
  expect(!!oracle.applies,row.id).toBe(row.expected);
  expect(readyFailureAppliesV1({digest:row.sameDigest?'a':'b',stage:row.sameStage?'native':'tools',code:row.code as Parameters<typeof readyFailureAppliesV1>[0]["code"],nextAttemptMs:10},'a','native'),row.id).toBe(row.expected);
 }
 const base={server:false,digest:'a',stages:[{name:'native',digest:'a'}],done:{},marker:false,repo:true,human:false,lease:'free' as const,memoryOk:false,failure:null,now:0};
 expect(readyDecideV1({...base,inflight:'native'}).action).toBe('run');
 expect(readyDecideV1({...base,inflight:null}).action).toBe('wait');
 }finally{db.close();}
});
