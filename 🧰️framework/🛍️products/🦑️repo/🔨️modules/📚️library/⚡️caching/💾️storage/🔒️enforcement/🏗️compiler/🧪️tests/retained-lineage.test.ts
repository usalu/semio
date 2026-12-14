import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import * as routing from "@semio-tech/process/routing";
import {checkResourceLeaseControl} from "@semio-tech/process/leases";
import fixture from "./retained-lineage.json" with {type:"json"};

test("retained compiler store keeps cut ancestry and store custody",async()=>{
 const text=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("store.ts",text,ts.ScriptTarget.Latest,true),fn=tree.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text==="withRepositoryCompilerStoreV1");if(!fn)throw Error("Actual compiler store owner required");
 const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText.replaceAll("export ",""),db=new Database(":memory:"),events:string[]=[];db.run("create table scope (name text,parent text)");db.run("insert into scope values ('store',null),('cut','store'),('consumer','cut')");
 try{await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:retained-lineage",maximumElapsedMilliseconds:10000},{fixture:"lineage"},Date.now()),async invocation=>routing.withIssuedResourceControlV1(invocation,"test:store",0,async storeControl=>routing.withRequestedIssuedResourceControlV1(storeControl,5000,async cutControl=>{
  const store={storage:{recheck:async()=>{events.push("recheck");}}},entry={live:true,control:storeControl,invocation,store},ports={checkResourceLeaseControl,retainedCompilerStores:{getStore:()=>new Map([["key",entry]])},retainedCompilerKeyV1:()=>"key",requireIssuedResourceControlInvocationV1:routing.requireIssuedResourceControlInvocationV1,requireIssuedResourceControlRefinementV1:routing.requireIssuedResourceControlRefinementV1,withRequestedIssuedResourceControlV1:routing.withRequestedIssuedResourceControlV1},run=new Function(...Object.keys(ports),code+";return withRepositoryCompilerStoreV1;")(...Object.values(ports));
  await run("/workspace","release",cutControl,{},async(actualStore:unknown,actual:any)=>{expect(actualStore).toBe(store);routing.requireIssuedResourceControlDescendantV1(cutControl,actual);routing.requireIssuedResourceControlRefinementV1(storeControl,actual);const names=db.query("with recursive path(name,parent) as (select name,parent from scope where name='consumer' union all select s.name,s.parent from scope s join path p on s.name=p.parent) select name from path").values().map(x=>x[0]);expect(names).toEqual([...fixture.expected].reverse());events.push("body");});
  entry.control=routing.createRequestedIssuedResourceControlV1(storeControl,5000);expect(()=>run("/workspace","release",cutControl,{},async()=>{})).toThrow("Actual inherited control restriction required");
 })));expect(events).toEqual(["recheck","body","recheck"]);}finally{db.close();}
});
