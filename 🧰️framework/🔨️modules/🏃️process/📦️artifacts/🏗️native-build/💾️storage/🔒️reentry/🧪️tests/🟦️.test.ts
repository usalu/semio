import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import {requireNoNestedNativeJournalV1,withNativeJournalWriterScopeV1} from "../🟦️.ts";

test("only a live causal ancestor blocks the exact journal",async()=>{
 const db=new Database(":memory:");try{for(const row of cases.cases){const oracle=db.query("select ?1 = ?3 and ?2 = ?4 as refused").get(row.directory,row.resource,row.nestedDirectory,row.nestedResource) as {refused:number};expect(Boolean(oracle.refused)).toBe(row.refused);await withNativeJournalWriterScopeV1(row.directory,row.resource,async()=>{const nested=()=>requireNoNestedNativeJournalV1(row.nestedDirectory,row.nestedResource);if(row.refused)expect(nested).toThrow("Nested Native journal acquisition");else expect(nested).not.toThrow();});requireNoNestedNativeJournalV1(row.directory,row.resource);}}finally{db.close();}
});

test("independent concurrent tasks are not treated as nested",async()=>{
 let release!:()=>void,ready!:()=>void;const held=new Promise<void>(done=>release=done),started=new Promise<void>(done=>ready=done);
 const task=withNativeJournalWriterScopeV1("/leases","native-storage:a",async()=>{ready();await held;});await started;expect(()=>requireNoNestedNativeJournalV1("/leases","native-storage:a")).not.toThrow();release();await task;
});

test("a descendant resumed after release does not inherit live custody",async()=>{
 let release!:()=>void,late!:Promise<void>;const wait=new Promise<void>(done=>release=done);
 await withNativeJournalWriterScopeV1("/leases","native-storage:a",async()=>{late=wait.then(()=>requireNoNestedNativeJournalV1("/leases","native-storage:a"));});release();await expect(late).resolves.toBeUndefined();
});

test("the storage transaction refuses a nested acquisition before requesting a lease",async()=>{
 const {acquireNativeStorageV1}=await import("../../🟦️.ts"),root=process.cwd(),identity="nested-fixture",control={signal:new AbortController().signal,remainingMilliseconds:()=>10000,publish:async()=>{},yieldContinuation:async()=>{}},policy={version:1 as const,root,leaseDirectory:root,capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100},port={withOperation:async(_control:any,run:any)=>run(_control),withJournal:async(_control:any,run:any)=>run(_control),observe:async()=>({root,identity,maximumPhysicalBytes:100}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
 await withNativeJournalWriterScopeV1(root,"native-storage:"+identity,async()=>{await expect(acquireNativeStorageV1({policy,control,port,owner:"fixture",kind:"compiler-workspace",bytes:1})).rejects.toThrow("Nested Native journal acquisition");});
});

test("journal observation holds mapping custody for its physical rechecks",async()=>{
 const ts=await import("typescript"),{readFileSync}=await import("node:fs"),{createHash}=await import("node:crypto"),source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("storage.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="observeNativeStorageJournalV1");if(!fn)throw Error("Actual journal owner required");let mapped=false,acquired=false;const backing={root:"/fixture",identity:"original",maximumPhysicalBytes:100},control={signal:new AbortController().signal,remainingMilliseconds:()=>10000},policy={root:"/fixture",leaseDirectory:"/lease",capacityBytes:100,maximumWorkspaceBytes:100,maximumArtifactBytes:100},port={withOperation:async(c:any,run:any)=>run(c),withJournal:async(c:any,run:any)=>{mapped=true;try{return await run(c);}finally{mapped=false;}},check:()=>{},observe:async()=>backing,recheck:async()=>{if(!mapped)throw Error("mapping custody missing");}},bindings={requireIssuedResourceControlRefinementV1:()=>{},readNativeStorageObservationPolicyV1:(x:unknown)=>x,requireMaterializedPathV1:(x:unknown)=>x,refuseNativeBuildV1:()=>Error("invalid"),checkResourceLeaseControl:()=>{},requireNoNestedNativeJournalV1:()=>{},acquireQueuedResourceLease:async()=>{if(!mapped)throw Error("mapping custody missing at journal acquisition");acquired=true;return{release:()=>{}};},randomBytes:()=>Buffer.from("fixture"),readCleanupJournal:async()=>({present:true,state:{version:1,sequence:0,allocations:[]},text:""}),createHash,validateJsonSchemaSubset:()=>[],schema:{definitions:{ProtectedParentJournal:{}}},retainNativeStorageFailureV1:(errors:unknown[],error:unknown)=>errors.push(error)};const js=ts.transpileModule(fn.getText(tree).replace(/^export /,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,observe=new Function(...Object.keys(bindings),js+";return observeNativeStorageJournalV1;")(...Object.values(bindings));const result=await observe({policy,control,port});expect(acquired).toBe(true);expect(result.state.sequence).toBe(0);expect(mapped).toBe(false);
});
