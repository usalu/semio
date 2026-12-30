"""🕰️ Builds `promotion-survives-an-edit-stage` on the live text: a promote run publishes one proven moment whatever is edited afterwards. Page promotion-survives-an-edit-2026-12-29.md. Usage: python3 -I promotion-survives-an-edit-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='promotion-survives-an-edit-stage';S=H+ID+'/'
E='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/';M=E+'🕰️moment/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
sha=lambda b:hashlib.sha256(b).hexdigest()
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def new(p,t):assert not os.path.exists(R+p),p;bases[p]=None;put(p,t)
def stop(p,what):
    shutil.rmtree(S,ignore_errors=True);raise SystemExit(f"{ID}: the text of {p} does not fit ({what}). Nothing was built: adjust the generator and run it again.")
def edit(p,*pairs):
    b=open(R+p,'rb').read();bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c in pairs:
        if t.count(a)!=1:stop(p,f"{t.count(a)} matches of {a[:70]!r}")
        t=t.replace(a,c)
    put(p,t)
dumps=lambda v:json.dumps(v,ensure_ascii=False,indent=1)+'\n'

edit(E+'🔣️.json',
('"stored": {"environment"','"retake": {"rounds": 6, "milliseconds": 600000},\n    "moment": {"rounds": 12, "milliseconds": 300000},\n    "refusals": {"keep": 200},\n    "stored": {"environment"'),
('"texts": {\n    "blocked": {','''"texts": {
    "newerWaits": {"en": "[implementation] Published {digest} as the live tree stood at one moment after this run began; a newer edit waits for the next run.", "de": "[implementation] {digest} wurde veröffentlicht, wie der Arbeitsbaum zu einem Zeitpunkt nach Beginn dieses Laufs stand; eine neuere Änderung wartet auf den nächsten Lauf."},
    "notOneMoment": {"en": "This file is not the one of the moment the run proved; nothing is published.", "de": "Diese Datei ist nicht die des Zeitpunkts, den der Lauf nachgewiesen hat; nichts wird veröffentlicht."},
    "momentMoving": {"en": "[implementation] No single moment of the live tree could be proven, {path} kept moving; nothing is published.", "de": "[implementation] Kein einzelner Zeitpunkt des Arbeitsbaums ließ sich nachweisen, {path} änderte sich weiter; nichts wird veröffentlicht."},
    "blocked": {'''))
whole={"type":"object","additionalProperties":False}
def bounds(*names):return dict(whole,required=list(names),properties={n:{"type":"integer","minimum":1} for n in names})
edit(E+'🧬️schema/🔣️.json',
('"stored": {"description"','"retake": '+json.dumps(bounds("rounds","milliseconds"))+',\n        "moment": '+json.dumps(bounds("rounds","milliseconds"))+',\n        "refusals": '+json.dumps(bounds("keep"))+',\n        "stored": {"description"'),
('        "verdictKeep",\n        "spreadMilliseconds",\n','        "verdictKeep",\n        "retake",\n        "moment",\n        "refusals",\n        "spreadMilliseconds",\n'))

new(M+'🟦️.ts','''import {appendFileSync,lstatSync,readFileSync,writeFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {readLiveFileV1,sealedHashV1,sealedPolicyV1,type SealedPolicyV1,type SealedTreeV1} from "../🟦️.ts";

/** 🕰️ One proven moment: every file of `files` (its path below the root) held that digest at `since`; or the path that kept moving, with which nothing may be published. */
export type SealedMomentV1=Readonly<{since:number;files:ReadonlyMap<string,string>;rounds:number}>|Readonly<{moving:string;rounds:number}>;

const stampV1=(path:string):Readonly<{stamp:string;changedMs:number}>|undefined=>{try{const row=lstatSync(path,{bigint:true});return row.isFile()?{stamp:[row.dev,row.ino,row.size,row.mtimeNs,row.ctimeNs].join(":"),changedMs:Number(row.ctimeNs/1000000n)}:undefined;}catch{return undefined;}};

/** 🕰️ Proves that the bytes a read session holds are the live tree at one instant. A round takes the instant first and then looks at every held file: unchanged since before the instant and still the held bytes means it held them at the instant. Moved files are read again where they keep their imports, else `capture` runs again; rounds and time are bounded. Proven is what is held: a file a later capture reads beyond `files` is not part of the moment.
 * @see ./🧪️tests/🐍️.py */
export async function sealedMomentV1(input:Readonly<{root:string;cache:Map<string,Promise<Uint8Array>>;capture():Promise<void>;specifiers(path:string,text:string):string;rounds:number;milliseconds:number;signal:AbortSignal;pause(signal:AbortSignal):Promise<void>;now?():number;step?(round:number):void}>):Promise<SealedMomentV1>{
 const root=resolve(input.root),now=input.now??Date.now,until=now()+input.milliseconds,known=new Map<string,Readonly<{stamp:string;digest:string}>>();
 let recapture=true,round=0,first="-";
 while(round<input.rounds&&(round===0||now()<until)){
  input.signal.throwIfAborted();
  if(recapture){await input.capture();recapture=false;}
  input.step?.(++round);
  const since=now(),moved:string[]=[],files=new Map<string,string>();
  for(const[path,held] of input.cache){
   const digest=sealedHashV1(await held),found=stampV1(path);
   let live=found&&known.get(path);
   if(found&&live?.stamp!==found.stamp)try{live={stamp:found.stamp,digest:sealedHashV1(readLiveFileV1(path))};known.set(path,live);}catch{live=undefined;}
   if(!found||live===undefined||live.digest!==digest||found.changedMs>=since)moved.push(path);
   else files.set(relative(root,path).replaceAll("\\\\","/"),digest);
  }
  if(!moved.length)return{since,files,rounds:round};
  first=relative(root,moved[0]!).replaceAll("\\\\","/");
  for(const path of moved){
   let bytes:Uint8Array|undefined;try{const before=stampV1(path)?.stamp,read=readLiveFileV1(path);if(stampV1(path)?.stamp===before)bytes=read;}catch{}
   const held=input.specifiers(path,Buffer.from(await input.cache.get(path)!).toString("utf8"));
   if(bytes===undefined||input.specifiers(path,Buffer.from(bytes).toString("utf8"))!==held){input.cache.delete(path);recapture=true;}
   else input.cache.set(path,Promise.resolve(bytes));
   known.delete(path);
  }
  await input.pause(input.signal);
 }
 return{moving:first,rounds:round};
}

/** 🕰️ The first file of a capture that is not of the moment: it differs from the digest held there, or the moment never held it and it cannot be shown unchanged since before the instant and equal to the captured digest. */
export function sealedOutsideMomentV1(root:string,moment:Readonly<{since:number;files:ReadonlyMap<string,string>}>,files:readonly Readonly<{path:string;sha256:string}>[]):string|undefined{
 return files.find(file=>{
  const held=moment.files.get(file.path);
  if(held!==undefined)return held!==file.sha256;
  const path=join(resolve(root),...file.path.split("/")),found=stampV1(path);
  try{return found===undefined||found.changedMs>=moment.since||sealedHashV1(readLiveFileV1(path))!==file.sha256;}catch{return true;}
 })?.path;
}

/** 🕰️ The tree of a proven moment: a file of the capture that is gone by now stays a row with a stale stamp, so the group stays one and reads as behind. */
export function sealedPastTreeV1<F extends Readonly<{path:string;sha256:string}>>(root:string,files:readonly F[],stale:string,treeOf:(present:readonly F[])=>SealedTreeV1|undefined):SealedTreeV1|null{
 const gone=files.filter(file=>stampV1(join(resolve(root),...file.path.split("/")))===undefined),tree=treeOf(files.filter(file=>!gone.includes(file)));
 return tree===undefined?null:gone.length===0?tree:Object.freeze({...tree,files:[...tree.files,...gone.map(file=>[file.path,file.sha256,stale] as const)]});
}

/** 🧾️ Adds one refused promotion to the list of a store (`refusals.jsonl`): a later success removes nothing, the list keeps its newest rows. */
export function noteSealedRefusalV1(store:string,row:Readonly<{atMs:number;entry:string;path:string;milliseconds:number;rounds:number}>,policy:SealedPolicyV1=sealedPolicyV1):void{
 const file=join(store,"refusals.jsonl"),keep=policy.promotion.refusals.keep;
 try{appendFileSync(file,JSON.stringify(row)+"\\n");const rows=readFileSync(file,"utf8").split("\\n").filter(Boolean);if(rows.length>2*keep)writeFileSync(file,rows.slice(-keep).join("\\n")+"\\n");}catch{}
}
''')

edit(E+'📤️promotion/🟦️.ts',
('say("unstable",{files,digest:shortDigest(current.pointer.digest)});','noteSealedRefusalV1(entry.store,{atMs:now(),entry:entry.entry,path:moving[0]??"-",milliseconds:now()-started,rounds:round},policy);say("unstable",{files,digest:shortDigest(current.pointer.digest)});'),
(' readonly current?:boolean;\n',''' readonly current?:boolean;
 /** 🕰️ A promote run: it publishes the proven `moment` also when the tree has moved since, without the witness of the current sources. Without a `moment` it has no effect. */
 readonly behind?:boolean;
 /** 🕰️ The digests of the files of the one moment the run proved (`🕰️moment`); a capture that holds anything else is refused. */
 readonly moment?:Readonly<{since:number;files:ReadonlyMap<string,string>}>;
 /** 🧽️ Drops what the read session holds, so that the next capture reads the live tree again. */
 readonly forget?:()=>void;
'''),
(' const commandStartedMs=dependencies.commandStartedMs??now(),',' const behind=dependencies.behind===true&&dependencies.moment!==undefined;\n const commandStartedMs=dependencies.commandStartedMs??now(),'),
('return refusedOrBehind(rows,captures,"blocked",current);};','noteSealedRefusalV1(entry.store,{atMs:now(),entry:entry.entry,path:rows[0]?.path??"-",milliseconds:now()-started,rounds:round},policy);return refusedOrBehind(rows,captures,"blocked",current);};'),
('   captures++;capturedAtMs=','''   const outside=behind?sealedOutsideMomentV1(workspace,dependencies.moment!,candidate.snapshot.files):undefined;
   if(outside!==undefined)return block([{path:outside,line:0,column:0,message:sealedTextV1(languages,"notOneMoment",{},policy)}],null,true);
   captures++;capturedAtMs='''),
('   tree=sealedTreeOfCaptureV1(workspace,candidate.snapshot.files,candidate.structure,policy,environment,absentHolesV1(candidate),capturedAtMs)??null;\n',
 '''   const treeOf=(files:readonly SealedImageV1[])=>sealedTreeOfCaptureV1(workspace,files,candidate!.structure,policy,environment,absentHolesV1(candidate!),capturedAtMs);
   tree=behind?sealedPastTreeV1(workspace,candidate.snapshot.files,sealedStaleStampV1,treeOf):treeOf(candidate.snapshot.files)??null;
'''),
('   const changed=dependencies.generation===true?[]:stillMoved(workspace,tree,candidate.snapshot,begun);moving=[','   const changed=dependencies.generation===true?[]:stillMoved(workspace,tree,candidate.snapshot,begun);moving=behind?[]:['),
('  if(dependencies.current===true&&(!tree||!sealedTreeDriftV1(workspace,tree,policy,environment).fresh)){if(stagedLease)releaseStagedSealedV1(entry,digest);return block(',
 '''  const exact=dependencies.current===true&&!!tree&&sealedTreeDriftV1(workspace,tree,policy,environment).fresh;
  if(behind&&!exact)say("newerWaits",{digest:shortDigest(digest)});
  if(dependencies.current===true&&!behind&&!exact){if(stagedLease)releaseStagedSealedV1(entry,digest);if(round<policy.promotion.retake.rounds&&now()-started<policy.promotion.retake.milliseconds){dependencies.forget?.();return promotionRetryV1;}return block('''),
('...dependencies.current===true?{exactSource:true as const}:{}};','...exact?{exactSource:true as const}:{}};'),
('import{lastProvenFallbackV1}from"./🛟️last-proven/🟦️.ts";\n','import{lastProvenFallbackV1}from"./🛟️last-proven/🟦️.ts";\nimport{noteSealedRefusalV1,sealedOutsideMomentV1,sealedPastTreeV1}from"../🕰️moment/🟦️.ts";\n'))

P=E+'🔁️promoter/🟦️.ts'
edit(P,
('isolatedStore?:string;current?:boolean;','isolatedStore?:string;current?:boolean;behind?:boolean;moment?:Readonly<{since:number;files:ReadonlyMap<string,string>}>;'),
('...(options.current?{current:true}:{}),','...(options.current?{current:true}:{}),...(options.behind?{behind:true}:{}),...(options.moment?{moment:options.moment}:{}),...(options.generation===undefined?{}:{forget:()=>{options.generation!.files.clear();options.generation!.listings.clear();options.generation!.kinds.clear();}}),'),
('\n/** 🧪️ Moves the pointer of a candidate that','''
/** 🕰️ Reads the closures of every entry into the read session of a run and proves them one moment (`🕰️moment`): every entry staged afterwards is answered from the session. The session then counts as begun at that moment. */
export async function primeSealedMomentV1(root:string,entries:readonly string[],environment:Readonly<Record<string,string|undefined>>,generation:NxAuthorizerReadSessionV1,signal:AbortSignal,policy:SealedPolicyV1=sealedPolicyV1):Promise<SealedMomentV1>{
 const workspace=resolve(root),memo=nxAuthorizerMemoBaseV1(environment);
 const moment=await sealedMomentV1({root:workspace,cache:generation.files,signal,rounds:policy.promotion.moment.rounds,milliseconds:policy.promotion.moment.milliseconds,
  specifiers:(path,text)=>specifiersOfV1(path,text,policy),pause:stop=>new Promise<void>((done,failed)=>{const timer=setTimeout(done,policy.settleMilliseconds);stop.addEventListener("abort",()=>{clearTimeout(timer);failed(stop.reason);},{once:true});}),
  capture:async()=>{generation.listings.clear();generation.kinds.clear();for(const entry of entries){signal.throwIfAborted();await withNxAuthorizerReadSessionV1(generation,()=>captureNxAuthorizerSourcesV1(workspace,entry,signal,sealedCaptureOptionsV1(false,nxAuthorizerMemoFileV1(memo,workspace,entry,true))));}}});
 if("since" in moment)generationStartsV1.set(generation,moment.since);
 return moment;
}

/** 🧪️ Moves the pointer of a candidate that'''),
('import{join,resolve}from"node:path";\n','import{join,resolve}from"node:path";\nimport{sealedMomentV1,type SealedMomentV1}from"../🕰️moment/🟦️.ts";\n'),
('import{sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1}from"../🟦️.ts";','import{sealedEntryOfV1,sealedLanguagesV1,sealedPolicyV1,sealedTextV1,type SealedPolicyV1}from"../🟦️.ts";'),
('import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1,','import{commitStagedSealedV1,discardStagedSealedV1,resolveSealedImplementationV1,specifiersOfV1,'))

V=E+'✅️verification/🏃️promote/🟦️.ts'
edit(V,
(' readonly stage:(entry:string,generation:NxAuthorizerReadSessionV1)=>',''' /** 🕰️ Proves the one moment the entries are staged from, before any is staged; a path that kept moving means nothing is published. */
 readonly moment?:(entries:readonly string[],generation:NxAuthorizerReadSessionV1)=>Promise<string|undefined>;
 readonly stage:(entry:string,generation:NxAuthorizerReadSessionV1)=>'''),
(' const results:({status:string;result?:SealedStagedV1;error?:unknown}|undefined)[]=entries.map(()=>undefined);let next=0,stopped=false;\n',''' const results:({status:string;result?:SealedStagedV1;error?:unknown}|undefined)[]=entries.map(()=>undefined);let next=0,stopped=false;
 const begun=now(),moving=await deps.moment?.(entries,generation);
 if(moving!==undefined){say("momentMoving",{path:moving});noteSealedRefusalV1(store(deps.door).store,{atMs:now(),entry:deps.door,path:moving,milliseconds:now()-begun,rounds:policy.promotion.moment.rounds},policy);return 1;}
'''),
('import{appendFileSync}from"node:fs";\n','import{appendFileSync}from"node:fs";\nimport{noteSealedRefusalV1}from"../../🕰️moment/🟦️.ts";\n'))

T_=E+'🚦️trampoline/🟦️.ts'
edit(T_,
('export interface TrampolineDemandV1{readonly current?:true;','export interface TrampolineDemandV1{readonly current?:true;readonly behind?:true;readonly moment?:Readonly<{since:number;files:ReadonlyMap<string,string>}>;'),
('...demand?.current===true?{current:true}:{},','...demand?.current===true?{current:true}:{},...demand?.behind===true?{behind:true}:{},...demand?.moment!==undefined?{moment:demand.moment}:{},'),
('export interface TrampolineOptionsV1{readonly entry?:string;','export interface TrampolineOptionsV1{readonly entry?:string;readonly moment?:(root:string,entries:readonly string[],environment:NodeJS.ProcessEnv,generation:NxAuthorizerReadSessionV1,signal:AbortSignal)=>Promise<Readonly<{since:number;files:ReadonlyMap<string,string>}>|Readonly<{moving:string}>>;'),
('   return (await import("../✅️verification/🏃️promote/🟦️.ts")).promoteVerifiedV1({','''   const prove=options.moment??(options.promote?undefined:(async(...input:Parameters<NonNullable<TrampolineOptionsV1["moment"]>>)=>(await import("../🔁️promoter/🟦️.ts")).primeSealedMomentV1(...input)));
   let held:Readonly<{since:number;files:ReadonlyMap<string,string>}>|undefined;
   return (await import("../✅️verification/🏃️promote/🟦️.ts")).promoteVerifiedV1({...prove===undefined?{}:{moment:async(entries,generation)=>{const found=await prove(root,entries,admitted,generation,signal);if("moving" in found)return found.moving;held=found;return undefined;}},'''),
('promote(root,path,admitted,say,true,generation,{current:true,signal})','promote(root,path,admitted,say,true,generation,{current:true,signal,...held===undefined?{}:{behind:true as const,moment:held}})'))

K=E+'🧪️tests/🕰️survives-an-edit/'
new(K+'🟦️.ts','''/** 🕰️ Contract: an edit of an unrelated file while syntax and load run does not throw a promote run away; a broken file still does, and a command that asks for the current sources gets them or nothing.
 * @see ../../🚦️trampoline/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{rmSync,writeFileSync}from"node:fs";
import{join}from"node:path";
import{startImplementationV1}from"../../🚦️trampoline/🟦️.ts";
import{readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";
import{commitStagedSealedV1,resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),options={policy:testPolicyV1,loader:fixtureLoaderV1,capture:fixtureCaptureV1(root),environment:{SEMIO_LANGUAGE:"en"}};
 await resolveSealedImplementationV1(root,entry,options);
 let edits=0;
 const edit=()=>writeFileSync(join(root,"tool/data.json"),JSON.stringify({edit:++edits}));
 return{root,entry,options,edit,before:readSealedPointerV1(entry)!.digest};
};
const promoted=async(scene:Awaited<ReturnType<typeof fresh>>)=>{
 const{root,entry,options,edit}=scene,exit=process.exitCode;
 try{
  process.exitCode=0;
  await startImplementationV1(root,["repo","run","os-hub-ts:two-client-e2e"],{SEMIO_LANGUAGE:"en",SEMIO_REPO_SEAL:"promote"},{
   entry:fixtureEntryV1,policy:testPolicyV1,promotionCapacity:async(admitted,_write,signal,work)=>work(admitted,signal??new AbortController().signal),
   moment:async()=>({since:Date.now(),files:new Map((await options.capture(new AbortController().signal)).snapshot.files.map(file=>[file.path,createHash("sha256").update(file.bytes()).digest("hex")]))}),
   promote:async(_root,_entry,environment,write,stage,_generation,demand)=>resolveSealedImplementationV1(root,entry,{...options,environment,write,stage,current:demand?.current,signal:demand?.signal,...demand as object,step:name=>{if(name==="validate"||name==="load")edit();}}) as never,
   commit:async(_root,_entry,staged,environment,write,tested)=>commitStagedSealedV1(root,entry,staged,{policy:testPolicyV1,environment,write,tested}) as never});
  return Number(process.exitCode??0);
 }finally{process.exitCode=exit??0;}
};

test("an unrelated file that keeps changing while syntax and load run is published as one moment, without the witness of the current sources",async()=>{
 const scene=await fresh();setFixtureTreeV1(scene.root,"B");
 expect(await promoted(scene)).toBe(0);
 const pointer=readSealedPointerV1(scene.entry)!;
 expect(pointer.digest).not.toBe(scene.before);
 expect(readSealedReceiptV1(scene.entry,pointer.digest)?.exactSource).toBeUndefined();
},120_000);

test("an edit that breaks the syntax is refused and the old tools stay",async()=>{
 const scene=await fresh();setFixtureTreeV1(scene.root,"S");
 expect(await promoted(scene)).toBe(1);
 expect(readSealedPointerV1(scene.entry)!.digest).toBe(scene.before);
},120_000);

test("a command that asks for the current sources takes a moved file again once, and is refused while the tree keeps moving",async()=>{
 for(const edits of[1,Number.MAX_SAFE_INTEGER]){
  const scene=await fresh();setFixtureTreeV1(scene.root,"B");
  let made=0;
  const answer=await resolveSealedImplementationV1(scene.root,scene.entry,{...scene.options,current:true,step:name=>{if(name==="validate"&&made<edits){made++;scene.edit();}}});
  const pointer=readSealedPointerV1(scene.entry)!;
  if(edits===1){expect(answer.status).toBe("promoted");expect(readSealedReceiptV1(scene.entry,pointer.digest)?.exactSource).toBe(true);}
  else{expect(answer.status).toBe("blocked");expect(pointer.digest).toBe(scene.before);}
 }
},120_000);
''')

case={"rounds":4,"scenarios":[
 {"name":"nothing is edited","edits":[],"recapture":False,"outcome":"moment","rounds":1,"captures":1},
 {"name":"one edit before the first look","edits":[1],"recapture":False,"outcome":"moment","rounds":2,"captures":1},
 {"name":"an edit that changes the imports","edits":[1],"recapture":True,"outcome":"moment","rounds":2,"captures":2},
 {"name":"a file that is edited before every look","edits":[1,2,3,4],"recapture":False,"outcome":"moving","rounds":4,"captures":1}]}
new(M+'🧪️tests/🔣️.json',dumps(case))
new(M+'🧪️tests/🐍️.py','''"""🕰️ Independent Python oracle of `🔣️.json`: the rounds and captures until what was read is one moment of the files. Usage: python3 -I 🐍️.py"""
import json,os
F=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
def run(scenario):
    live,held,captures,recapture=0,None,0,True
    for round_ in range(1,F["rounds"]+1):
        if recapture: held=live;captures+=1;recapture=False
        if round_ in scenario["edits"]: live+=1
        if held==live: return ["moment",round_,captures]
        if scenario["recapture"]: recapture=True
        else: held=live
    return ["moving",F["rounds"],captures]
print(json.dumps([run(row) for row in F["scenarios"]]))
''')
new(M+'🧪️tests/🟦️.ts','''import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{noteSealedRefusalV1,sealedMomentV1}from"../🟦️.ts";
import{sealedPolicyV1}from"../../🟦️.ts";
import fixture from"./🔣️.json";

const roots:string[]=[],scratch=()=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-moment-")));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const proof=(root:string,signal:AbortSignal,step:(round:number)=>void,cache:Map<string,Promise<Uint8Array>>,capture:()=>Promise<void>,specifiers:(path:string,text:string)=>string)=>sealedMomentV1({root,cache,capture,specifiers,rounds:fixture.rounds,milliseconds:60_000,signal,step,pause:()=>new Promise(done=>setTimeout(done,150))});

test("rounds, captures and outcome are those of the Python oracle, and a proven moment holds what the files hold",async()=>{
 const got:[string,number,number][]=[];
 for(const row of fixture.scenarios){
  const root=scratch(),file=join(root,"tool.ts"),cache=new Map<string,Promise<Uint8Array>>();let edit=0,captures=0;
  writeFileSync(file,"0");await new Promise(done=>setTimeout(done,150));
  const found=await proof(root,new AbortController().signal,round=>{if(row.edits.includes(round))writeFileSync(file,String(++edit));},cache,async()=>{captures++;cache.set(file,Promise.resolve(readFileSync(file)));},(_path,text)=>row.recapture?text:"");
  got.push(["since" in found?"moment":"moving",found.rounds,captures]);
  if("since" in found)expect(Buffer.from(await cache.get(file)!).toString()).toBe(readFileSync(file,"utf8"));
 }
 expect(got).toEqual(fixture.scenarios.map(row=>[row.outcome,row.rounds,row.captures]));
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dirname,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(got);
},60_000);

test("a cancelled proof ends at once and the list of refusals keeps its newest rows",async()=>{
 const stop=new AbortController();stop.abort(Error("stopped"));
 await expect(proof(scratch(),stop.signal,()=>{},new Map(),async()=>{},()=>"")).rejects.toThrow("stopped");
 const store=scratch(),keep=sealedPolicyV1.promotion.refusals.keep;
 for(let atMs=1;atMs<=2*keep+1;atMs++)noteSealedRefusalV1(store,{atMs,entry:"e",path:"p",milliseconds:1,rounds:1});
 const rows=readFileSync(join(store,"refusals.jsonl"),"utf8").trim().split("\\n").map(line=>(JSON.parse(line) as{atMs:number}).atMs);
 expect(rows.length).toBe(keep);expect(rows.at(-1)).toBe(2*keep+1);
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A promote run survives an edit: it publishes one proven moment","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
