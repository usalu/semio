import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./lease-preflight.json" with {type:"json"};
import schema from "../🧬️schema/lease-preflight.json" with {type:"json"};

test("Layout authenticates its control and exact request before renderer tools",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withPreparedPlaygroundCutChildV1");
 if(!owner)throw Error("Prepared owner required");
 const code=ts.transpileModule(owner.getText(tree).replace("export async function","async function")+";return withPreparedPlaygroundCutChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  for(const {issued,valid,matching,expected} of fixture.cases){
   const calls:string[]=[];
   const ports={requireIssuedResourceControlInvocationV1:()=>{calls.push("control");if(!issued)throw Error("control");},rootDevPlaygroundRequestV1:()=>({sourceCut:valid,variant:"layout",renderer:"react",profile:"prototype"}),readOwnedBuildInvocationV1:()=>({buildMode:"prototype"}),sameWorkspaceCheckoutV1:()=>matching,refuseDevV1:()=>Error("invalid"),preparedRendererRequestV1:()=>true,ensurePreparedRendererToolsV1:async()=>{calls.push("renderer");throw Error("renderer");}};
   const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
   await expect(run("/workspace",{},[],{},{})).rejects.toThrow(expected);
   const oracle=db.query("select case when ?=0 then 'control' when ?=0 or ?=0 then 'control' else 'control,renderer' end").values(Number(issued),Number(valid),Number(matching))[0]![0];
   expect(calls.join(",")).toBe(oracle);
  }
 }finally{db.close();}
});
