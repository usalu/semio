import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./snapshot-emitter-race.json" with {type:"json"};
import {prepareSnapshotEmitterV1} from "../snapshot-emitter.ts";
import ts from "typescript";
import {readFileSync} from "node:fs";
import {evaluateGeneratedSourceV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

test("the retained source selection survives an ordinary emitter replacement",async()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){let ordinary=row.sealed,privateReply="",selected="";
  const result=await prepareSnapshotEmitterV1({
   attempt:async()=>({request:"nonce",settle:async()=>{if(!privateReply)throw Error("missing sealed reply");selected="nonce";return 0;}}),
   ensure:async request=>{expect(request).toBe("nonce");privateReply=ordinary;ordinary=row.ordinaryAfter;},
   selected:()=>{expect(selected).toBe("nonce");return privateReply;},
  });
  const oracle=db.query("select ? as selected").get(row.sealed) as {selected:string};
  expect(result,row.id).toBe(oracle.selected);expect(result,row.id).toBe(row.expected);expect(ordinary).toBe(row.ordinaryAfter);
 }}finally{db.close();}
});

test("the actual preflight and describe select the same sealed attempt after replacement",async()=>{
 const path=new URL("../🟦️.ts",import.meta.url),source=readFileSync(path,"utf8"),tree=ts.createSourceFile(path.pathname,source,ts.ScriptTarget.ES2022,true);
 let preflight="",describe="",check="";
 const visit=(node:ts.Node)=>{if(ts.isIfStatement(node)&&node.getText(tree).includes("await checkDescriptorEmitterCapabilitiesV1"))preflight=node.getText(tree);if(ts.isVariableDeclaration(node)&&node.initializer){if(node.name.getText(tree)==="withDescribe")describe=node.initializer.getText(tree);if(node.name.getText(tree)==="checkSnapshotRelease")check=node.initializer.getText(tree);}node.forEachChild(visit);};visit(tree);
 expect(preflight).not.toBe("");expect(describe).not.toBe("");expect(check).not.toBe("");
 for(const row of fixture.cases){const request=Object.freeze({id:row.sealed}),events:string[]=[];let ordinary=row.sealed;
  const ports={repoRoot:"/repo",options:{invocation:{},snapshotRelease:true,snapshotDigest:"held",releaseEmitter:{selected:()=>request}},store:{storage:{}},control:{},selectedEmitterPin:undefined,sourceRoot:"/cut",buildsEmitter:false,leaseDirectory:"/leases",withProductLeaseTask:(body:()=>unknown)=>body(),
   requireCheckoutSnapshotRootV1:async(root:string,origin:string)=>{expect([root,origin]).toEqual(["/cut","/repo"]);return {digest:"held"};},
   checkDescriptorEmitterCapabilitiesV1:async(...args:unknown[])=>{expect(args[5]).toBe(request);events.push("preflight:"+request.id);ordinary=row.ordinaryAfter;},
   withCompilerStoreDescriptorEmitterV1:async(_w:unknown,_i:unknown,_s:unknown,_c:unknown,body:(tool:unknown,control:unknown)=>Promise<unknown>,_pin:unknown,actual:unknown)=>{expect(actual).toBe(request);events.push("describe:"+request.id);return body({},{});},
   withCompilerWorkspaceStageWriteV1:async(_s:unknown,_d:unknown,_c:unknown,body:(control:unknown)=>Promise<unknown>)=>body({})};
  const run=evaluateGeneratedSourceV1(`const checkSnapshotRelease=${check}; const withDescribe=${describe}; async function verify(){${preflight}; await withDescribe({control:{}},async()=>{});}`,"verify",ports);
  await run();expect(events).toEqual(["preflight:"+row.sealed,"describe:"+row.expected]);expect(ordinary).toBe(row.ordinaryAfter);
 }
});

test("a failed prerequisite or unsealed reply never selects a tool",async()=>{
 for(const failure of ["prerequisite","unsealed"]){let selected=false;
  await expect(prepareSnapshotEmitterV1({attempt:async()=>({request:"nonce",settle:async()=>failure==="unsealed"?1:0}),ensure:async()=>{if(failure==="prerequisite")throw Error("cancelled");},selected:()=>{selected=true;return "bad";}})).rejects.toThrow();expect(selected).toBe(false);
 }
});
