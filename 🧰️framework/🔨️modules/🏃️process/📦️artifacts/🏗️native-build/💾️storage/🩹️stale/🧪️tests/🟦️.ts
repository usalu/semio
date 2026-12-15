import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdtempSync,mkdirSync,writeFileSync,existsSync,readdirSync,rmSync}from"node:fs";
import{join}from"node:path";
import{tmpdir}from"node:os";
import corpus from"./🔣️.json";
import{planStaleNativeStorageRetirementV1,retireStaleNativeStorageV1,isUnreadableNativeStorageJournalErrorV1}from"../🟦️.ts";
import{createNativeStorageJournalProjectionV1}from"../../📜️journal/🟦️.ts";

const text=(row:{lines?:unknown[];raw?:string},root:string)=>row.raw??(row.lines??[]).map(line=>JSON.stringify(line).replaceAll("@ROOT@",root)).join("\n")+"\n";
const fixture=()=>mkdtempSync(join(tmpdir(),"stale-journal-"));

test("a pre-sibling journal is recognised from its own lines and plans exactly the nested namespace directories below the root, agreeing with SQLite",()=>{
 const db=new Database(":memory:");
 try{for(const row of corpus.cases){const root="/fixture/m",journal=text(row,root),plan=planStaleNativeStorageRetirementV1(root,journal);
  const oracle=db.query("select count(*)=count(json_type(value,'$.type')) all_typed from json_each(?1)").get(JSON.stringify(row.raw===undefined?(row.lines??[]):[])) as {all_typed:number};
  expect(plan!==undefined,row.id).toBe(row.recognised);if(row.raw===undefined)expect(oracle.all_typed===1,row.id).toBe(row.recognised);
  if(plan)expect([...plan.targets].map(target=>target.slice(root.length+1)).sort(),row.id).toEqual([...row.targets].sort());}
 }finally{db.close();}
});

test("the current schema refuses the pre-sibling journal, and only that refusal is the unreadable-journal signal",()=>{
 const row=corpus.cases[0]!,projection=createNativeStorageJournalProjectionV1();let refusal:unknown;
 try{projection.project({version:1,root:"/fixture/m",text:text(row,"/fixture/m"),capacityBytes:1<<30},()=>{});}catch(error){refusal=Error("Native storage journal /x unreadable: "+(error as Error).message,{cause:error});}
 expect(refusal).toBeInstanceOf(Error);expect(isUnreadableNativeStorageJournalErrorV1(refusal)).toBe(true);
 expect(isUnreadableNativeStorageJournalErrorV1(Error("Incomplete Native cleanup journal retained"))).toBe(false);
 expect(isUnreadableNativeStorageJournalErrorV1("x")).toBe(false);
});

test("retirement detaches mounted images below each namespace, removes the namespaces and the journal, and keeps everything else",async()=>{
 const root=fixture();
 try{const row=corpus.cases[0]!,journal=join(root,"storage-events.jsonl");
  for(const name of row.targets){mkdirSync(join(root,name,"native","m"),{recursive:true});writeFileSync(join(root,name,"native","fixed.dmg"),"image");}
  mkdirSync(join(root,"manifests"));writeFileSync(join(root,"manifests","kept"),"x");writeFileSync(journal,text(row,root));
  const attached=new Set([join(root,row.targets[0]!,"native","m")]),detached:string[]=[];
  const plan=planStaleNativeStorageRetirementV1(root,text(row,root))!;
  await retireStaleNativeStorageV1(root,journal,plan,{mountPoints:()=>[...attached],detach:mountPoint=>{detached.push(mountPoint);attached.delete(mountPoint);}});
  expect(detached).toEqual([join(root,row.targets[0]!,"native","m")]);
  expect(readdirSync(root).sort()).toEqual(["manifests"]);expect(existsSync(join(root,"manifests","kept"))).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("retirement refuses to remove a namespace while an image below it stays attached, and leaves the journal for the next opener",async()=>{
 const root=fixture();
 try{const row=corpus.cases[0]!,journal=join(root,"storage-events.jsonl"),target=join(root,row.targets[0]!);
  mkdirSync(join(target,"native","m"),{recursive:true});writeFileSync(journal,text(row,root));
  const plan=planStaleNativeStorageRetirementV1(root,text(row,root))!;
  await expect(retireStaleNativeStorageV1(root,journal,plan,{mountPoints:()=>[join(target,"native","m")],detach:()=>{}})).rejects.toThrow();
  expect(existsSync(target)).toBe(true);expect(existsSync(journal)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

import*as issuer from"../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{observeNativeStorageStateV1}from"../../🟦️.ts";
import type{ResourceLeaseControl}from"../../../../../🔒️leases/🎛️control/🟦️.ts";

test("the store opens a pre-sibling journal cleanly: it retires the journal with its nested namespaces and starts a fresh valid journal, also under concurrent openers",async()=>{
 const base=fixture(),root=join(base,"m"),leaseDirectory=join(base,"l"),row=corpus.cases[0]!;
 try{mkdirSync(root);mkdirSync(leaseDirectory);for(const name of row.targets)mkdirSync(join(root,name,"native"),{recursive:true});mkdirSync(join(root,"manifests"));writeFileSync(join(root,"storage-events.jsonl"),text(row,root));
  await issuer.withScriptProcessEnvelope(issuer.createScriptProcessEnvelope({version:1,owner:"native-stale-journal-model",maximumElapsedMilliseconds:60000},{workspaceRoot:process.cwd()},Date.now()),async original=>{
   const parent=issuer.createIssuedResourceControlV1(original,"native:stale-journal-model",0);
   const port={withJournal:async<T>(control:ResourceLeaseControl,run:(actual:ResourceLeaseControl)=>Promise<T>)=>run(control),withOperation:async<T>(control:ResourceLeaseControl,run:(actual:ResourceLeaseControl)=>Promise<T>)=>issuer.withRequestedIssuedResourceControlV1(control,0,run),observe:async()=>({identity:"stale-model",root,maximumPhysicalBytes:1<<30}),recheck:async()=>{},syncMetadata:async()=>{},retire:async()=>{}};
   const policy={version:1 as const,root,leaseDirectory,capacityBytes:1<<30,maximumWorkspaceBytes:1<<28,maximumArtifactBytes:1<<28};
   const states=await Promise.all([1,2,3].map(()=>issuer.withRequestedIssuedResourceControlV1(parent,30000,phase=>observeNativeStorageStateV1({policy,control:phase,port}))));
   for(const state of states)expect(state).toEqual({version:1,sequence:0,allocations:[]});
  });
  expect(readdirSync(root).sort()).toEqual(["manifests"]);
 }finally{rmSync(base,{recursive:true,force:true});}
},60000);

test("a stale journal also plans the funded sibling children of its parent (<parent directory>-<hash>), never any other path outside the root",async()=>{
 const base=fixture(),parentDirectory=join(base,"n"),root=join(parentDirectory,"m"),hash="1a4bbf52523edd8f76e707dfd4d0e61602f61870",sibling=join(base,"n-"+hash),stranger=join(base,"other-"+hash),escaped=join(base,"..","elsewhere");
 try{
  const lines=[{type:"allocation",allocation:{child:{directory:sibling}}},{type:"allocation",allocation:{child:{directory:stranger}}},{type:"allocation",allocation:{child:{directory:escaped}}},{type:"allocation",allocation:{child:{directory:join(root,"nested","a")}}}].map(line=>JSON.stringify(line)).join("\n")+"\n";
  const plan=planStaleNativeStorageRetirementV1(root,lines);
  expect([...plan!.targets].sort()).toEqual([join(root,"nested"),sibling].sort());
  mkdirSync(join(sibling,"m"),{recursive:true});writeFileSync(join(sibling,"fixed.dmg"),"x");mkdirSync(root,{recursive:true});writeFileSync(join(root,"storage-events.jsonl"),lines);
  const mounted=new Set([join(sibling,"m")]),detached:string[]=[];
  await retireStaleNativeStorageV1(root,join(root,"storage-events.jsonl"),plan!,{mountPoints:()=>[...mounted],detach:point=>{detached.push(point);mounted.delete(point);}});
  expect(detached).toEqual([join(sibling,"m")]);expect(existsSync(sibling)).toBe(false);expect(existsSync(join(root,"storage-events.jsonl"))).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
