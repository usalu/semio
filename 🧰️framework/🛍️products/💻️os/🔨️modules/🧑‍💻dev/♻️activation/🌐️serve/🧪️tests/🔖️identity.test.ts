import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔖️identity.json";
import {receivedServeSelectionV1} from "../🪪️identity/🟦️.ts";

test("received serve selects only the authenticated request identity",()=>{
 const db=new Database(":memory:");
 try{const sql=db.query("select coalesce(?1 = 1 and ?2 = ?5 and ?3 = 'react' and ?3 = ?6 and ?4 = ?7 and ?4 = ?8, 0) as valid");
  for(const row of fixture.cases){const request=row.request,actual=receivedServeSelectionV1(request,row.args,row.mode);const result=sql.get(Number(request?.sourceCut===true),request?.variant??null,request?.renderer??null,request?.profile??null,row.args[0]??null,row.args[1]??null,row.args[2]??null,row.mode) as {valid:number};expect(actual,row.id).toBe(Boolean(result.valid));expect(actual,row.id).toBe(row.valid);}
 }finally{db.close();}
});

test("original caller binds the variant before received serve admission",async()=>{
 const root=process.cwd(),caller=await import(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts"),requestOwner=await import(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts"),routing=await import("@semio-tech/process/routing");
 const argv=["dev","playground","layout","react","prototype","--source-cut"],caps=caller.createNativeBuildCallerCapabilitiesV1(root,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:serve-identity",maximumElapsedMilliseconds:10000},caps,Date.now()),async invocation=>{
  const original=caller.readOwnedBuildInvocationV1(root,invocation,argv),request=requestOwner.rootDevPlaygroundRequestV1(argv);
  expect(receivedServeSelectionV1(request,["layout","react","prototype"],original.buildMode)).toBe(true);
  expect(receivedServeSelectionV1(request,["s","react","prototype"],original.buildMode)).toBe(false);
  expect(()=>caller.readOwnedBuildInvocationV1(root,invocation,["dev","playground","s","react","prototype","--source-cut"])).toThrow();
 });
});
