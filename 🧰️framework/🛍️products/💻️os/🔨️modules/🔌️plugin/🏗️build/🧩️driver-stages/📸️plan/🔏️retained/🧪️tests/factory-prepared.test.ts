import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./factory-prepared.schema.json" with {type:"json"};
import {relative,sep} from "node:path";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./factory-prepared.json" with {type:"json"};

test("prepared factory claim retains exact release custody through the callback",async()=>{
 const tree=ts.createSourceFile("retained.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="withPreparedRetainedComponentFactoryClaimV1");
 expect(node).toBeDefined();if(!node)return;
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return withPreparedRetainedComponentFactoryClaimV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);for(const row of cases.cases){const events:string[]=[],invocation={},source={sourceRoot:"/cut",sourceDigest:"a".repeat(64)},control={},phase={leaseControl:control},claim={},cut={},overlay={root:"/overlay"};
  const ports={relative,sep,readNativeCallerAuthorityV1:()=>({original:{buildMode:row.release?"release":"debug"},codeRoot:"/code"}),sameCallerCheckoutV1:()=>row.same,componentSnapshotFactoryReleasePlanV1:()=>({passes:[{manifest:"/work/Cargo.toml",packages:[{name:"pdf"}]}]}),requireRetainedFactoryBatchV1:(_w:unknown,_p:unknown,rows:any[])=>{events.push("batch-check");expect(rows).toEqual([{manifest:"Cargo.toml",packages:["pdf"]}]);if(!row.batch)throw Error("batch")},withRetainedSourceCutPreparationOverlayV1:async(_w:unknown,_i:unknown,_a:unknown,digest:string,body:Function)=>{events.push("overlay");expect(digest).toBe(source.sourceDigest);return body(cut,overlay,control)},bindRetainedPlaygroundPreparationSelectionV1:()=>events.push("bind"),scriptInvocationEnvironment:()=>({}),withRepositoryCargoPreparationV1:async(_w:unknown,_r:unknown,_i:unknown,_c:unknown,_e:unknown,body:Function)=>{events.push("prepare");return body({},phase)},repositoryCargoPreparationStorageV1:()=>({}),withPreparedNativeCargoBatchV1:async(_w:unknown,_r:unknown,_i:unknown,_s:unknown,_p:unknown,body:Function)=>{events.push("batch");return body([],{});},prepareRetainedComponentFactoryClaimV1:async()=>{events.push("issue");return {}},sealRetainedComponentFactoryClaimV1:()=>{events.push("seal");return claim},withRetainedComponentFactoryClaimV1:async(_claim:unknown,_i:unknown,_c:unknown,body:Function)=>{events.push("borrow");if(!row.borrow)throw Error("claim");return body(claim)}};
  const run=new Function(...Object.keys(ports),code)(...Object.values(ports));let accepted=true;try{await run("/work",invocation,source,new Set(row.selected?["pdf"]:[]),async(actual:unknown,held:unknown)=>{expect(actual).toBe(claim);expect(held).toBe(control);events.push("body")});}catch{accepted=false;}const oracle=db.query("select ?1 and ?2 and ?3 and ?4 and ?5 as accepted").get(Number(row.release),Number(row.same),Number(row.selected),Number(row.batch),Number(row.borrow)) as {accepted:number};expect(accepted,row.name).toBe(Boolean(oracle.accepted));if(accepted)expect(events).toEqual(["batch-check","overlay","bind","prepare","batch","issue","seal","borrow","body"]);else expect(events).not.toContain("body");
 }}finally{db.close();}
});
