import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import rows from "./committed-reader.json" with {type:"json"};

test("committed child read retains mapping and journal through the original receipt",async()=>{
 const path=new URL("./🟦️.ts",import.meta.url),tree=ts.createSourceFile("storage.ts",readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),names=new Set(["requireNativeCommittedMountedAllocationV1","readNativeStorageCommittedMountedChildV1"]),nodes=tree.statements.filter((n):n is import("typescript").FunctionDeclaration=>ts.isFunctionDeclaration(n)&&!!n.name&&names.has(n.name.text));
 expect(nodes).toHaveLength(2);
 const js=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return readNativeStorageCommittedMountedChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of rows){
  const events:string[]=[],request={directory:"/p/c",allocation:"a"},allocation={id:"a",phase:row.phase,child:request},control={signal:new AbortController().signal,remainingMilliseconds:()=>1000},stamp={stamp:"receipt",bytes:Buffer.from("{}")},staged={stamp:"stage",publication:{receiptSha256:"digest"}};
  const ports={checkResourceLeaseControl:()=>{},requireNativeStorageMappingReadV1:()=>{if(!row.mapping)throw Error("mapping");},acquireQueuedResourceLease:async()=>{events.push("acquire");return {release:()=>events.push("release")};},randomBytes:()=>Buffer.alloc(16),readCleanupJournal:async()=>({present:true,state:{allocations:[allocation]}}),readNativeStorageMountedChildV1:async()=>({image:"/p/c/fixed.dmg",receipt:"receipt"}),readNativeImageRetirementFileV1:()=>stamp,join:(...parts:string[])=>parts.join("/"),readPublishedNativeFundedStageReceiptV1:()=>row.receipt?staged:undefined,requirePublishedNativeFundedStageAllocationV1:()=>{},requireNativeFundedStageReceiptUnchangedV1:()=>{},Buffer};
  const run=new Function(...Object.keys(ports),js)(...Object.values(ports));let accepted=true;try{await run({root:"/p",identity:"parent",maximumPhysicalBytes:100},"/p/c","/l",control);}catch{accepted=false;}
  const expected=db.query("SELECT ?1='committed' AND ?2 AND ?3 AS accepted").get(row.phase,row.receipt,row.mapping) as {accepted:number};expect(accepted,row.id).toBe(row.accepted);expect(accepted,row.id).toBe(Boolean(expected.accepted));expect(events.includes("release"),row.id).toBe(row.mapping);
 }}finally{db.close();}
});
