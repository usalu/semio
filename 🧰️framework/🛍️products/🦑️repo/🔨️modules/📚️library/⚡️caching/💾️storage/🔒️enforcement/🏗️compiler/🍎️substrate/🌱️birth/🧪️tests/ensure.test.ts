/** 🌅️ Law: the lane birth runs exactly for a Darwin command that is authorized to birth, whose quoted lane does not stand born, committed and present; the answer matches an independent SQLite decision. */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./ensure.json" with {type:"json"};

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
