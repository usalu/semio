import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import ts from "typescript";
import fixture from "./native-disjoint-cases-dec13.json";
import {recoverNativeStorageReservationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1,withContainedIssuedResourceControlV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {requireNativeStorageDisjointQuotaV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📜️journal/🟦️.ts";

test("the canonical disjoint law matches SQLite for recovered and added charges",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){db.exec("drop table if exists charges;create table charges(kind text, bytes integer)");for(const item of [...row.held,...row.added?[row.added]:[]])db.query("insert into charges values (?,?)").run(item.kind,item.bytes);const result=db.query("select coalesce(sum(case when kind='persistent-state' then bytes else 0 end),0) s,coalesce(sum(case when kind<>'persistent-state' then bytes else 0 end),0) o from charges").get() as {s:number;o:number};expect(result.s<=40&&result.o<=60,row.name).toBe(row.allowed);if(row.allowed)expect(()=>requireNativeStorageDisjointQuotaV1(fixture.policy,row.held,row.added??undefined)).not.toThrow();else expect(()=>requireNativeStorageDisjointQuotaV1(fixture.policy,row.held,row.added??undefined)).toThrow();}}finally{db.close()}
});

test("recovery and funded reservation check the serialized state before admission",()=>{
 const text=readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts",import.meta.url),"utf8"),source=ts.createSourceFile("storage.ts",text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
 for(const name of ["recoverNativeStorageReservationV1","withNativeStorageFundedChildReservationV1"]){
  const fn=source.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text===name);expect(fn,name).toBeDefined();const body=fn!.getText(source);
  expect(body,name).toContain("requireNativeStorageDisjointQuotaV1");
  expect(body.indexOf("requireNativeStorageDisjointQuotaV1"),name).toBeLessThan(name.startsWith("recover")?body.indexOf("return allocation"):body.indexOf('append({type:"reserved",allocation})'));
  expect(body,name).toContain("custody.transaction");
 }
});

test("recovery refuses an over-quota replay under actual journal custody",async()=>{
 const root=mkdtempSync(join(tmpdir(),"native-quota-")),id="a".repeat(32),allocation={id,owner:"fixture",kind:"persistent-state",bytes:41,phase:"reserved"};
 try{writeFileSync(join(root,"storage-events.jsonl"),JSON.stringify({type:"reserved",allocation})+"\n"+JSON.stringify({type:"committed",id})+"\n");
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:quota-recover",maximumElapsedMilliseconds:0},{},Date.now()),async invocation=>{const control=createIssuedResourceControlV1(invocation,"test:quota",20000),backing={identity:"fixture-backing",root,maximumPhysicalBytes:100};
   const port={withOperation:async(c:any,run:any)=>run(c),withJournal:async(c:any,run:any)=>run(c),observe:async()=>backing,recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{throw Error("no retirement")}};
   const attempt=await withContainedIssuedResourceControlV1(control,actual=>recoverNativeStorageReservationV1({policy:{version:1,root,leaseDirectory:root,capacityBytes:100,...fixture.policy},control:actual,port,id}));
   expect(attempt.status).toBe("failed");if(attempt.status==="failed")expect(String(attempt.error)).toContain("disjoint quota exhausted");
  });
 }finally{rmSync(root,{recursive:true,force:true});}
});
