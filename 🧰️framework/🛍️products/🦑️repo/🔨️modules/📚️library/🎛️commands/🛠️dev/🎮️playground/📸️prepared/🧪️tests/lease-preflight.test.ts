import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import ts from "typescript";
import fixture from "./lease-preflight.json" with {type:"json"};

test("only signed Layout prepares Chromium after its lease check and before build work",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withPreparedPlaygroundCutChildV1");
 if(!owner)throw Error("Prepared owner required");
 const code=ts.transpileModule(owner.getText(tree).replace("export async function","async function")+";return withPreparedPlaygroundCutChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 try{
  for(const {browser,valid,lease,chromium,expected} of fixture.cases){
   const calls:string[]=[];
   const ports={join,requireIssuedResourceControlInvocationV1:()=>calls.push("control"),rootDevPlaygroundRequestV1:()=>({sourceCut:valid,variant:"layout",renderer:"react",profile:"prototype"}),readOwnedBuildInvocationV1:()=>({buildMode:"prototype"}),sameWorkspaceCheckoutV1:()=>true,refuseDevV1:()=>Error("invalid"),requireNativeLeaseCapabilityV1:async()=>{calls.push("lease");if(!lease)throw Error("lease");},prepareRepositoryBrowserV1:async()=>{calls.push("chromium");if(!chromium)throw Error("chromium");},preparedRendererRequestV1:()=>true,ensurePreparedRendererToolsV1:async()=>{calls.push("renderer");throw Error("renderer");}};
   const run=new Function(...Object.keys(ports),code)(...Object.values(ports));
   await expect(run("/workspace",{},[],{}, {},browser?()=>{}:undefined)).rejects.toThrow(expected);
   const oracle=db.query("select case when ?=0 then 'control' when ?=0 then 'control,renderer' when ?=0 then 'control,lease' when ?=0 then 'control,lease,chromium' else 'control,lease,chromium,renderer' end").values(Number(valid),Number(browser),Number(lease),Number(chromium))[0]![0];
   expect(calls.join(",")).toBe(oracle);
  }
 }finally{db.close();}
});
