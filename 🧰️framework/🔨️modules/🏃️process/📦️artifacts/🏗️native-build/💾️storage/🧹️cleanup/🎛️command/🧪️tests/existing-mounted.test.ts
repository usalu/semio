import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./existing-mounted.json" with {type:"json"};

test("mounted-only observation does not start boot recovery for an absent backing",async()=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const inspect=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="inspectPersistentReceiver");
 expect(inspect).toBeDefined();
 const script=ts.transpileModule(inspect!.getText(source)+"\nreturn inspectPersistentReceiver;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  for(const sample of fixture){
   let bootReads=0,heals=0;
   const ports={checkResourceLeaseControl:()=>{},readNativeBootSessionV1:async()=>{bootReads++;},healNativeProcessBootV1:async()=>{heals++;},nativeRecomputableRetirementPendingV1:()=>false,existsSync:()=>false};
   const observe=new Function(...Object.keys(ports),script)(...Object.values(ports));
   const verdict=await observe({options:{directory:"/fixture/image",leaseDirectory:"/fixture/leases"},existingOnly:sample.mode??undefined,parents:new Map()}, {});
   const oracle=db.query("SELECT CASE WHEN ?='mounted' THEN 0 ELSE 1 END AS mutates").get(sample.mode) as {mutates:number};
   expect(verdict).toBe("absent");
   expect(bootReads).toBe(sample.bootReads);
   expect(heals).toBe(oracle.mutates);
  }
 }finally{db.close();}
});
