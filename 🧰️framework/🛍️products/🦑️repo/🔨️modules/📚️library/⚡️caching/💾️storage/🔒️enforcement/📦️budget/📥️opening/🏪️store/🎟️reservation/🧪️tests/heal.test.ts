import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {loadProductFunctionsSyncV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧩️extracted-function/🟦️.ts";
import {CATALOG_LANGUAGES_V1,textV1} from "../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {CACHING_TEXTS_V1,refuseCachingV1} from "../../../../../../../📖️texts/🟦️.ts";
import fixture from "./heal.json" with {type:"json"};

const url=new URL("../🟦️.ts",import.meta.url),allocation="57b1bb5aa98e86a1047a88fa4f7982da";

test("the charge verdict agrees with an independent SQLite judgement on every vector",()=>{
 const api=loadProductFunctionsSyncV1(url,["repositoryCacheChargeVerdictV1"]) as Record<string,Function>,db=new Database(":memory:");
 try{
  const query=db.query("SELECT CASE WHEN (SELECT count(*) FROM json_each(?1) WHERE json_extract(value,'$.owner')=?2)<>1 OR (SELECT count(*) FROM json_each(?1) WHERE json_extract(value,'$.owner')=?2 AND json_extract(value,'$.id')=?3 AND json_extract(value,'$.kind')='artifact-publication' AND json_extract(value,'$.phase')='committed')<>1 THEN 'foreign' WHEN ?4=?5 THEN 'agrees' WHEN (SELECT count(*) FROM json_each(?1) WHERE json_extract(value,'$.kind')='persistent-state' OR json_extract(value,'$.phase')<>'committed')>0 THEN 'held' ELSE 'free' END AS verdict");
  for(const row of fixture.verdicts){
   const oracle=(query.get(JSON.stringify(row.rows),fixture.owner,"a",row.receiptBytes,row.expectedBytes) as {verdict:string}).verdict;
   expect(oracle,row.name).toBe(row.verdict);
   expect(api.repositoryCacheChargeVerdictV1({owner:fixture.owner,receipt:{allocation:"a",bytes:row.receiptBytes},expectedBytes:row.expectedBytes,allocations:row.rows}),row.name).toBe(row.verdict);
  }
 }finally{db.close();}
});

test("a stale Products charge is re-quoted only when no owner holds it, with an audit line, and the refusal names both values in English and German",async()=>{
 for(const row of fixture.heals){
  const root=mkdtempSync(join(tmpdir(),"products-heal-")),receipt=join(root,"products.json"),owner=fixture.owner,events:string[]=[],lines:string[]=[];
  writeFileSync(receipt,JSON.stringify({version:1,allocation,owner,bytes:row.receipt})+"\n");
  const rows=row.journal.map(item=>({...item,owner:item.kind==="persistent-state"?"repository:state":owner,phase:"committed"}));let observations=0;
  const state={sequence:1,allocations:rows};
  const port={observe:async()=>({identity:"original"}),syncMetadata:async()=>{events.push("sync");},recheck:async()=>{}},custody={kind:"kernel-ex",control:{},proof:{}};
  const ports={checkResourceLeaseControl:()=>{},repositoryCacheBudgetV1:()=>({partitions:{products:{capacityBytes:524288000,filesystemBytes:419430400,maximumArtifactBytes:209715200}}}),machinePathV1:(_root:string,name:string)=>name,requireNativeStoragePathV1:(_root:string,name:string)=>name,observeNativeStorageStateV1:async()=>{observations++;const source=observations>1&&row.custodyJournal?row.custodyJournal:null,list=source?source.map(item=>({...item,owner:item.kind==="persistent-state"?"repository:state":owner,phase:"committed"})):state.allocations;return{sequence:state.sequence,allocations:list.map(item=>({...item}))};},regrowNativeStorageAllocationV1:async(input:any)=>{events.push("grow");state.allocations.find(item=>item.id===allocation)!.bytes=input.request.bytes;state.sequence++;},rebudgetNativeStorageAllocationV1:async()=>{throw Error("unexpected rebudget");}};
  const api=loadProductFunctionsSyncV1(url,["reconcileRepositoryCacheChargeV1"],ports) as Record<string,Function>;
  const image={root,port:{},withExclusiveMaintenance:async(_:unknown,run:Function)=>{events.push("exclusive");return row.busy?{acquired:false}:{acquired:true,value:await run(port,custody)};}};
  try{
   const result=await api.reconcileRepositoryCacheChargeV1("/w","products",image,{},(line:string)=>lines.push(line));
   expect(result,row.name).toEqual({outcome:row.outcome,consumed:row.consumed});
   expect(JSON.parse(readFileSync(receipt,"utf8")).bytes,row.name).toBe(row.receiptAfter);
   expect(state.allocations.find(item=>item.id===allocation)?.bytes??row.journalAfter,row.name).toBe(row.journalAfter);
   expect(events.includes("exclusive"),row.name).toBe(row.consumed);
   expect(lines.length>0,row.name).toBe(row.audit);
   if(row.audit){expect(lines[0]).toContain(String(row.receipt));expect(lines[0]).toContain("209715200");expect(lines[0]).toContain(" / ");}
  }finally{rmSync(root,{recursive:true,force:true});}
 }
 const error=refuseCachingV1("invalid","storage.original-cache-charge-disagrees-with-global-policy",{partition:"products",receipt:"25768755200",policy:"16105078784"});
 for(const language of CATALOG_LANGUAGES_V1){const text=textV1(CACHING_TEXTS_V1.catalog,"storage.original-cache-charge-disagrees-with-global-policy",language,error.values);expect(text).toContain("25768755200");expect(text).toContain("16105078784");expect(text).toContain("products");}
 expect(error.values).toEqual({partition:"products",receipt:"25768755200",policy:"16105078784"});
});
