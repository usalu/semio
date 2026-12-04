import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./⏱️budget.json" with {type:"json"};

test("the actual resolver phase respects the authored ceiling and original budget",async()=>{
 const text=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("custody.ts",text,ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="captureCargoPreparationProgramV1");
 expect(node).toBeDefined();const code=ts.transpileModule(node!.getText(tree).replace('fileURLToPath(new URL("../📜️script.ts",import.meta.url))','"/fixture/script"')+";return captureCargoPreparationProgramV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of fixture.cases){let issued=0;const signal=new AbortController().signal,lease={signal,remainingMilliseconds:()=>row.parent},control={leaseControl:lease,signal,advance:async()=>{},childBudget:()=>row.requested,childOptions:()=>({signal,output:{maximumBytes:1024,maximumLines:32},onProgress:()=>{}})},ports={cargoPreparationControlSnapshotV1:(value:unknown)=>value,requireIssuedResourceControlV1:()=>{},custodyControlProtocol:schema.$defs.CargoPreparationControlProtocolV1.const,withRequestedIssuedResourceControlV1:async(_parent:unknown,maximum:number,body:Function)=>{issued=maximum;return body({});},captureOwnedCommandResultV1:async()=>({status:0,signal:null,stdout:"{}"}),scriptResourceProcessEnvironmentV1:()=>({}),annotateCargoPreparationProgramFailureV1:()=>{},process,JSON},run=new Function(...Object.keys(ports),code)(...Object.values(ports));await run("/fixture","/fixture/program","capture-program",[],control);const oracle=db.query("select min(?1,?2,?3) value").get(schema.$defs.CargoPreparationControlProtocolV1.const.maximumChildMilliseconds,row.parent,row.requested) as {value:number};expect(issued).toBe(row.expected);expect(issued).toBe(oracle.value);}}finally{db.close();}
});
