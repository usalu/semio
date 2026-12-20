/** 🌅️ Law: the lane birth runs exactly for a Darwin command that is authorized to birth, whose quoted lane does not stand born, committed and present; the answer matches an independent SQLite decision. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./ensure.json" with {type:"json"};
import cases from "./provision.json" with {type:"json"};

test("lane birth is demanded exactly when an authorized Darwin command finds no born, committed and present lane",async()=>{
 const source=ts.createSourceFile("setup.ts",readFileSync(new URL("../🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="ensureDarwinCompilerLaneV1");
 if(!fn)throw Error("Ensure owner required");
 const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return ensureDarwinCompilerLaneV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 const decide=db.query("SELECT ?1='darwin' AND ?2 AND ?3 AND NOT (?4 AND ?5) AS birth");
 for(const row of rows){
  let births=0;
  const ports={process:{platform:row.platform},darwinRustBirthAuthorizedV1:()=>row.authorized,requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryQuotedDarwinCompilerPlacementV1:()=>row.quoted?{}:undefined,repositoryCommittedDarwinCompilerLaneV1:()=>row.committed,repositoryFundedDarwinCompilerPresentV1:()=>row.present,provisionDarwinCompilerSubstrateV1:async()=>{births++;}};
  await new Function(...Object.keys(ports),script)(...Object.values(ports))({}, {});
  const expected=Boolean((decide.get(row.platform,Number(row.authorized),Number(row.quoted),Number(row.committed),Number(row.present)) as {birth:number}).birth);
  expect(births>0,JSON.stringify(row)).toBe(expected);
 }
 db.close();
});

test("provisioning adopts committed custody or propagates the original refusal",async()=>{
 const source=ts.createSourceFile("setup.ts",readFileSync(new URL("../🛠️setup.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="provisionDarwinCompilerSubstrateV1");if(!owner)throw Error("Provision owner required");
 const script=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return provisionDarwinCompilerSubstrateV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 using db=new Database(":memory:");
 for(const row of cases){
  const failure=Error("original refusal"),events:string[]=[],invocation={},control={},placement={fence:"/fence"};
  const ports={requireDarwinRustBirthAuthorityV1:()=>"/workspace",repositoryPartitionBaseDirectoryV1:()=>"/original",checkResourceLeaseControl:()=>{},repositoryFundedDarwinCompilerPlacementV1:()=>placement,repositoryCommittedDarwinCompilerLaneV1:()=>row.committed,reregisterDarwinCompilerLaneCustodyV1:async()=>{events.push("register");if(row.fail==="register")throw failure;},withAdoptedDarwinCompilerChildV1:async(_p:unknown,_i:unknown,_c:unknown,body:()=>Promise<void>)=>{events.push("adopt");await body();},observeExistingRepositoryCompilerV1:async()=>{events.push("observe");throw failure;}};
  const result=await new Function(...Object.keys(ports),script)(...Object.values(ports))(invocation,control).then(()=>null,(error:unknown)=>error);
  const oracle=db.query("select case when ?1=1 and ?2 is null then 1 else 0 end as ok").get(Number(row.committed),row.fail) as {ok:number};
  expect(result).toBe(oracle.ok?null:failure);expect(events).toEqual(row.events);
 }
});
