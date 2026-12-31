/** 🌅️ Law: the lane birth runs exactly for a Darwin command that is authorized to birth, whose quoted lane does not stand born, committed and present; the answer matches an independent SQLite decision. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./ensure.json" with {type:"json"};
import {compilerChildRebirthModeV1} from "../♻️retire/🔄️rebirth/🟦️.ts";
import cases from "./provision.json" with {type:"json"};

test("lane birth is demanded, and an idle rebirth attempted, exactly when an authorized Darwin command finds no born, committed and present lane",async()=>{
 const source=ts.createSourceFile("setup.ts",readFileSync(new URL("../🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="ensureDarwinCompilerLaneV1");
 if(!fn)throw Error("Ensure owner required");
 const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return ensureDarwinCompilerLaneV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 const decide=db.query("SELECT ?1='darwin' AND ?2 AND ?3 AND NOT (?4 AND ?5) AS birth, ?1='darwin' AND ?2 AND ?3 AND ?4 AND ?5 AS rebirth");
 for(const row of rows){
  let births=0,rebirths=0;
  const ports={process:{platform:row.platform,env:{}},darwinRustBirthAuthorizedV1:()=>row.authorized,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryQuotedDarwinCompilerPlacementV1:()=>row.quoted?{}:undefined,repositoryCommittedDarwinCompilerLaneV1:()=>row.committed,repositoryFundedDarwinCompilerPresentV1:()=>row.present,repairRegisteredDarwinCompilerChildV1:async()=>{},provisionDarwinCompilerSubstrateV1:async()=>{births++;},rebirthUndersizedDarwinCompilerChildV1:async(_i:unknown,_c:unknown,mode?:string)=>{expect(mode).toBeUndefined();rebirths++;return {verdict:"fit"};}};
  await new Function(...Object.keys(ports),script)(...Object.values(ports))({}, {});
  const expected=decide.get(row.platform,Number(row.authorized),Number(row.quoted),Number(row.committed),Number(row.present)) as {birth:number;rebirth:number};
  expect(births>0,JSON.stringify(row)).toBe(Boolean(expected.birth));
  expect(rebirths>0,JSON.stringify(row)).toBe(Boolean(expected.rebirth));
 }
 db.close();
});

test("an undersized child is left untouched unless the command explicitly asks for its rebirth",async()=>{
 const source=ts.createSourceFile("setup.ts",readFileSync(new URL("../🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="rebirthUndersizedDarwinCompilerChildV1");
 if(!fn)throw Error("Rebirth owner required");
 const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return rebirthUndersizedDarwinCompilerChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const [env,retired] of [[{},0],[{SEMIO_COMPILER_CHILD_REBIRTH:"1"},0],[{SEMIO_COMPILER_CHILD_REBIRTH:"waiting"},1]] as const){
  let calls=0;
  const ports={process:{platform:"darwin",env},compilerChildRebirthModeV1,darwinRustBirthAuthorizedV1:()=>true,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryFundedDarwinCompilerPlacementV1:()=>({child:{filesystemBytes:1}}),repositoryCommittedDarwinCompilerLaneV1:()=>true,repositorySizedDarwinCompilerChildGeometryV1:()=>({filesystemBytes:2}),decideCompilerChildRebirthV1:()=>"rebirth",withDarwinCompilerParentSetupV1:async()=>{calls++;return {verdict:"busy"};}};
  await new Function(...Object.keys(ports),script)(...Object.values(ports))({}, {});
  expect(calls).toBe(retired);
 }
});

test("provisioning adopts committed custody or propagates the original refusal",async()=>{
 const source=ts.createSourceFile("setup.ts",readFileSync(new URL("../🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="provisionDarwinCompilerSubstrateV1");if(!owner)throw Error("Provision owner required");
 const script=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return provisionDarwinCompilerSubstrateV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 using db=new Database(":memory:");
 for(const row of cases){
  const failure=Error("original refusal"),events:string[]=[],invocation={},control={},placement={fence:"/fence"};
  const ports={requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryPartitionBaseDirectoryV1:()=>"/original",checkResourceLeaseControl:()=>{},repositoryFundedDarwinCompilerPlacementV1:()=>placement,repositoryCommittedDarwinCompilerLaneV1:()=>row.committed,repairRegisteredDarwinCompilerChildV1:async()=>{},reregisterDarwinCompilerLaneCustodyV1:async()=>{events.push("register");if(row.fail==="register")throw failure;},withAdoptedDarwinCompilerChildV1:async(_p:unknown,_i:unknown,_c:unknown,body:()=>Promise<void>)=>{events.push("adopt");await body();},observeExistingRepositoryCompilerV1:async()=>{events.push("observe");throw failure;}};
  const result=await new Function(...Object.keys(ports),script)(...Object.values(ports))(invocation,control).then(()=>null,(error:unknown)=>error);
  const oracle=db.query("select case when ?1=1 and ?2 is null then 1 else 0 end as ok").get(Number(row.committed),row.fail) as {ok:number};
  expect(result).toBe(oracle.ok?null:failure);expect(events).toEqual(row.events);
 }
});
