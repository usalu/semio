import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./cleanup-allocation.json" with {type:"json"};

test("cleanup lends only the exact live committed parent allocation",()=>{
 const path=new URL("./🟦️.ts",import.meta.url),tree=ts.createSourceFile("storage.ts",readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),names=new Set(["requireNativeStorageChildCleanupV1","withNativeStorageChildCleanupAllocationV1"]),nodes=tree.statements.filter((n):n is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(n)&&!!n.name&&names.has(n.name.text));
 expect(nodes).toHaveLength(2);const js=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return withNativeStorageChildCleanupAllocationV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){
  const owner={},enrollment={},request={allocation:"a",parentIdentity:"p"},port={},parent={root:"/p",port:row.sameParent?port:{}},allocation={id:"a",phase:row.phase,kind:"compiler-state",child:request},source={allocation,phase:()=>row.phase,options:{port},backing:{root:"/p",identity:"p"}},scope={used:false,enrollment,source,childRequest:request},allocationCleanups=new WeakMap([[owner,scope]]);
  const ports={allocationCleanups,checkAcceptedPhysicalCleanupV1:()=>{if(!row.active)throw Error("expired")},requireArtifactDescriptorClosureV1:()=>{},bindNativeBackingIdentityV1:(a:string,b:string)=>a===b?"same":"mismatch"};
  const run=new Function(...Object.keys(ports),js)(...Object.values(ports));let called=false;try{run(owner,enrollment,row.sameRequest?request:{...request},parent,()=>{called=true});}catch{}
  const oracle=db.query("SELECT ?1 AND ?2 AND ?3 AND ?4='committed' AS accepted").get(row.active,row.sameRequest,row.sameParent,row.phase) as {accepted:number};expect(called,row.id).toBe(row.called);expect(called,row.id).toBe(Boolean(oracle.accepted));
 }}finally{db.close();}
});
