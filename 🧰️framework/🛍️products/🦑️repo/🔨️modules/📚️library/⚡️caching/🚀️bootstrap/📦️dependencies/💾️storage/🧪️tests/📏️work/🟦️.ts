import {readFileSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {javascriptInstallSchemaV1 as installSchema} from "../../🧱️schemas/🟦️.ts";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {javascriptDependencyAnchorKeptV1,javascriptDependencyStoreWorkV1} from "../../🟦️.ts";
import corpus from "./🔣️.json";

/** 🧮️ Keeps native guard checks cancellable while charging only explicit semantic work, with independent SQLite arithmetic. */
test("dependency Store semantic work is independent of platform guard volume",()=>{
 const validate=new Ajv({strict:true}).compile(corpus.schema),database=new Database(":memory:");
 try{for(const row of corpus.cases){
  expect(validate(row),row.id).toBe(true);let checkpoints=0,reason:string|null=null;const work=javascriptDependencyStoreWorkV1(row.maximum,()=>{if(++checkpoints===row.cancelAt)throw Error("cancelled");});
  try{for(let index=0;index<row.guardChecks;index++)work.check();for(let index=0;index<row.charges;index++)work.charge();}catch(error){reason=(error as Error).message==="cancelled"?"cancelled":"capacity";}
  const actual={accepted:reason===null,completed:work.completed,checkpoints,reason},expected={accepted:row.accepted,completed:row.completed,checkpoints:row.checkpoints,reason:row.reason};
  const oracle=database.query("with p as (select ?1 g,?2 n,?3 m,?4 c,?1+min(?2,?3+1) calls), r as (select *,case when c>0 and c<=calls then 'cancelled' when n>m then 'capacity' else null end reason from p) select reason is null accepted,min(n,m,case when reason='cancelled' then max(0,c-g-1) else n end) completed,case when c>0 then min(c,calls) else calls end checkpoints,reason from r").get(row.guardChecks,row.charges,row.maximum,row.cancelAt)as{accepted:number;completed:number;checkpoints:number;reason:string|null};
  expect(actual,row.id).toEqual(expected);expect({...oracle,accepted:Boolean(oracle.accepted)},row.id).toEqual(expected);
 }}finally{database.close();}
});

/** 🧱️ Counts each short I/O attempt, rejects overflow, and preserves cancellation checks before capacity rejection. */
test("dependency Store semantic work bounds short writes and invalid capacities",()=>{
 const database=new Database(":memory:");try{for(const maximum of corpus.invalidMaximum){let refused=false;try{javascriptDependencyStoreWorkV1(maximum,()=>{});}catch{refused=true;}expect(refused).toBe(true);}
 for(const row of corpus.writes){const work=javascriptDependencyStoreWorkV1(row.maximum,()=>{});let position=0,reason:string|null=null,index=0;try{while(position<row.bytes){work.charge();const count=row.counts[index++]!;if(!count){reason="no-progress";break;}if(count>Math.min(row.chunkBytes,row.bytes-position))throw Error("Invalid authored write count");position+=count;}}catch{reason="capacity";}
 const actual={completed:work.completed,position,reason},oracle=database.query("with recursive r(step,position,reason) as (select 0,0,null union all select step+1,position+json_extract(?1,'$['||step||']'),case when json_extract(?1,'$['||step||']')=0 then 'no-progress' else null end from r where step<?3 and position<?2 and reason is null) select step completed,position,case when reason is not null then reason when position>=?2 then null else 'capacity' end reason from r order by step desc limit 1").get(JSON.stringify(row.counts),row.bytes,row.maximum);expect(actual,row.id).toEqual(row.expected);expect(oracle,row.id).toEqual(row.expected);}
 }finally{database.close();}
});

const storageSource=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");

/** 🧪️ Exercises the unchanged descriptor staging, capture, and replay boundaries against amplified guards and short writes. */
test("dependency Store stage capture and replay share semantic accounting",async()=>{
 const validatePhase=new Ajv({strict:true}).compile(corpus.phaseSchema);
 for(const authored of corpus.phases){expect(validatePhase(authored),authored.id).toBe(true);const row=authored as {id:string;guards:number;shortWrite:number;shortRead?:number;empty?:boolean;shape?:{roots:number;directories:number;files:number;bytes:number;maximumDepth:number};capacityByTracker?:number[];expected:number[];refused?:boolean;requireProgress?:boolean;expectedReadBuffersPerTraversal?:number;cancelOnPhase?:string};
  type Node={kind:"directory"|"file";id:bigint;bytes:Buffer;children:Map<string,Node>};let id=0n,amplified=false;const node=(kind:"directory"|"file"):Node=>({kind,id:++id,bytes:Buffer.alloc(0),children:new Map()}),rootNode=node("directory"),completed:number[]=[],trackers:ReturnType<typeof javascriptDependencyStoreWorkV1>[]=[];
  const seenReadBuffers=new WeakSet<Buffer>(),readBuffers:number[]=[];
  const identity=(node:Node)=>({dev:1n,ino:node.id,mode:node.kind==="directory"?0o40755n:0o100644n,nlink:1n,size:BigInt(node.bytes.length),mtimeNs:1n,ctimeNs:1n});
  const directory=(node:Node,check:()=>void):any=>{const guard=()=>{check();},child=(name:string)=>{const value=node.children.get(name);if(!value)throw Error("Missing mock descriptor child");return value;},file=(node:Node)=>({stat(){guard();return identity(node);},sync(){guard();},write(bytes:Buffer,offset:number,length:number,position:number){guard();const count=Math.min(length,row.shortWrite),next=Buffer.alloc(position+count);node.bytes.copy(next);bytes.copy(next,position,offset,offset+count);node.bytes=next;return count;},read(bytes:Buffer,offset:number,length:number,position:number){guard();if(!seenReadBuffers.has(bytes)){seenReadBuffers.add(bytes);const index=trackers.length-1;readBuffers[index]=(readBuffers[index]??0)+1;}const count=Math.min(length,row.shortRead??65536,Math.max(0,node.bytes.length-position));node.bytes.copy(bytes,offset,position,position+count);return count;}});return{stat(){guard();return identity(node);},async sync(){guard();},async withDirectoryPath(path:any[],body:(value:any)=>Promise<unknown>){guard();let current=node;for(const part of path){const next=current.children.get(part.name);if(!next||next.kind!=="directory"||next.id!==part.identity.ino)throw Error("Mock directory identity changed");current=next;guard();}return body(directory(current,check));},async names(){guard();return[...node.children.keys()].sort();},async entry(name:string){guard();const value=node.children.get(name);return value?{...identity(value),kind:value.kind}:null;},async withDirectory(name:string,body:(value:any)=>Promise<unknown>){guard();return body(directory(child(name),check));},async withNewDirectory(name:string,body:(value:any)=>Promise<unknown>){guard();if(node.children.has(name))throw Error("Duplicate mock directory");const value={...node,kind:"directory",id:++id,children:new Map(),bytes:Buffer.alloc(0)}as Node;node.children.set(name,value);return body(directory(value,check));},async withNewFile(name:string,body:(value:any)=>Promise<unknown>){guard();if(node.children.has(name))throw Error("Duplicate mock file");const value={...node,kind:"file",id:++id,children:new Map(),bytes:Buffer.alloc(0)}as Node;node.children.set(name,value);return body(file(value));},async withFile(name:string,body:(value:any)=>Promise<unknown>){guard();return body(file(child(name)));}};};
  const withRoot=async(_path:string,check:()=>void,body:(value:any)=>Promise<unknown>)=>{if(!amplified){amplified=true;for(let index=0;index<row.guards;index++)check();}check();return body(directory(rootNode,check));},walk=async(root:any,parts:string[],_create:boolean,body:(value:any)=>Promise<unknown>):Promise<unknown>=>parts.length?root.withDirectory(parts[0]!,async(child:any)=>walk(child,parts.slice(1),false,body)):body(root);
  const extract=(name:string)=>{const start=storageSource.indexOf("async function "+name+"("),body=storageSource.indexOf("{\n",start);let depth=1,end=body+1;while(depth){end++;if(storageSource[end]==="{")depth++;if(storageSource[end]==="}")depth--;}return storageSource.slice(start,end+1);},transpiler=new Bun.Transpiler({loader:"ts"}),names=["withJavascriptDependencyInputParentsV1","stageJavascriptDependencyDescriptorGroupV1","captureJavascriptDependencyDescriptorInputsV1","verifyJavascriptDependencyDescriptorGroupV1"],compiled=transpiler.transformSync(names.map(extract).join("\n"));
  const api=new Function("installSchema","javascriptDependencyStoreWorkV1","readNativeProtectedArtifactInputGroupV1","withArtifactRelativeDirectoryV1","withJavascriptDependencyProducedDirectoryV1","createHash","join","javascriptDependencyAnchorKeptV1",compiled+";return {stage:stageJavascriptDependencyDescriptorGroupV1,capture:captureJavascriptDependencyDescriptorInputsV1,replay:verifyJavascriptDependencyDescriptorGroupV1};")({...installSchema,$defs:{...installSchema.$defs,SourceOwnerStoreProtocol:{...installSchema.$defs.SourceOwnerStoreProtocol,const:{...installSchema.$defs.SourceOwnerStoreProtocol.const,progressIntervalMilliseconds:0,turnOverheadRatio:0}}}},(maximum:number,checkpoint:()=>void,pace:{progressIntervalMilliseconds:number;turnOverheadRatio:number})=>{const work=javascriptDependencyStoreWorkV1(row.capacityByTracker?.[trackers.length]??maximum,checkpoint,pace);trackers.push(work);return work;},(input:unknown)=>input,withRoot,walk,createHash,join,javascriptDependencyAnchorKeptV1);
  const shape=row.shape??{roots:1,directories:row.empty?1:3,files:row.empty?1:2,bytes:row.empty?0:12,maximumDepth:row.empty?1:3},inputs:Array<{root:number;path:string;text:string}>=[];
  if(row.shape){let file=0;const slots=shape.directories-2*shape.roots;for(let index=0;index<slots;index++){const bytes=Math.floor(shape.bytes/shape.files)+Number(file<shape.bytes%shape.files);inputs.push({root:index%shape.roots,path:"w/"+index+"/package.json",text:"x".repeat(bytes)});file++;}while(file<shape.files){const bytes=Math.floor(shape.bytes/shape.files)+Number(file<shape.bytes%shape.files);inputs.push({root:file%shape.roots,path:"f"+file+".json",text:"x".repeat(bytes)});file++;}}
  else{inputs.push({root:0,path:"package.json",text:row.empty?"":"{}"});if(!row.empty)inputs.push({root:0,path:"w/0/package.json",text:"abcdefghij"});}
  const group={version:1,purpose:"stage-immutable-artifact-input-group",batches:Array.from({length:shape.roots},(_,root)=>({version:1,purpose:"stage-fresh-immutable-artifact-inputs",roots:["j/"+"a".repeat(19)+root.toString(16)],files:inputs.filter(input=>input.root===root).map(input=>({root:0,path:input.path,bytes:Buffer.byteLength(input.text),data:Buffer.from(input.text).toString("base64"),sha256:createHash("sha256").update(input.text).digest("hex")}))}))},progress={stage:0,capture:0,replay:0};let phase:"stage"|"capture"|"replay"="stage",refused=false,reason:string|null=null;
  const control={async publish(){progress[phase]++;},async yieldContinuation(){if(row.cancelOnPhase===phase)throw Error("cancelled");}};
  try{const staged=await api.stage("mock",group,control,()=>{});expect(staged.directories.size,row.id).toBe(shape.directories);expect(staged.files.size,row.id).toBe(shape.files);phase="capture";const receipt=await api.capture("mock",group,control,()=>{});phase="replay";await api.replay("mock",receipt,control,()=>{});}catch(error){refused=true;reason=(error as Error).message;}
  for(const tracker of trackers)completed.push(tracker.completed);expect(refused,`${row.id}: ${reason}`).toBe(Boolean(row.refused));expect(completed,row.id).toEqual(row.expected);if(row.cancelOnPhase)expect(reason,row.id).toBe("cancelled");if(row.requireProgress){expect(progress.capture>0,row.id).toBe(true);expect(progress.replay>0,row.id).toBe(true);}
  if(row.expectedReadBuffersPerTraversal!==undefined)expect<unknown>(readBuffers.slice(1),row.id).toEqual(Array.from({length:4},()=>row.expectedReadBuffersPerTraversal));
  expect(inputs.reduce((bytes,input)=>bytes+Buffer.byteLength(input.text),0),row.id).toBe(shape.bytes);expect(Math.max(...inputs.map(input=>input.path.split("/").length)),row.id).toBe(shape.maximumDepth);
  const prefixes=new Set<string>();for(const batch of group.batches)for(const file of batch.files){const parts=(batch.roots[0]+"/"+file.path).split("/");parts.pop();while(parts.length){prefixes.add(parts.join("/"));parts.pop();}}const database=new Database(":memory:");try{const oracle=database.query("with io as (select sum((value+?2-1)/?2) writes,sum((value+?3-1)/?3) reads,count(*) files from json_each(?1)) select json_array(2*files+?4-1+writes,?4+2*files+reads,?4+2*files+reads,?4+2*files+reads,?4+2*files+reads) counts from io").get(JSON.stringify(inputs.map(input=>Buffer.byteLength(input.text))),row.shortWrite,row.shortRead??65536,prefixes.size)as{counts:string};const full=JSON.parse(oracle.counts)as number[],expected=row.cancelOnPhase?[...full.slice(0,2),1]:row.refused?[full[0],row.capacityByTracker![1]]:full;expect(expected,row.id).toEqual(row.expected);}finally{database.close();}
 }
});

/** 🔒️ A sealed generation root keeps its anchor; a replaced or widened directory does not. */
test("dependency Store input directory anchors tolerate sealing and refuse replacement or widening",()=>{
 const anchor=(device:number,inode:number,mode:number)=>JSON.stringify([device,inode,mode].map(String));
 expect(javascriptDependencyAnchorKeptV1(anchor(1,2,0o40700),anchor(1,2,0o40700))).toBe(true);
 expect(javascriptDependencyAnchorKeptV1(anchor(16777239,5574700,16832),anchor(16777239,5574700,16704))).toBe(true);
 expect(javascriptDependencyAnchorKeptV1(anchor(1,2,0o40500),anchor(1,2,0o40700))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(anchor(1,2,0o40700),anchor(1,3,0o40700))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(anchor(1,2,0o40700),anchor(2,2,0o40700))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(anchor(1,2,0o40700),anchor(1,2,0o100700))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(anchor(1,2,0o40700),"not json")).toBe(false);
});

/** 🔒️ A staged immutable input that was sealed or touched by the host afterwards keeps its stamp; other bytes, a replacement, a widened mode or a changed size do not. */
test("dependency Store input file stamps tolerate sealing and a changed change time and refuse replacement, widening or other extents",()=>{
 const stamp=(inode:number,mode:number,nlink:number,size:number,mtime:number,ctime:number)=>JSON.stringify([1,inode,mode,nlink,size,mtime,ctime].map(String));
 const staged=stamp(7,0o100644,1,12,100,100);
 expect(javascriptDependencyAnchorKeptV1(staged,staged)).toBe(true);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(7,0o100444,1,12,100,250))).toBe(true);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(7,0o100644,1,12,100,250))).toBe(true);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(7,0o100755,1,12,100,100))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(8,0o100644,1,12,100,100))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(7,0o100644,2,12,100,100))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(7,0o100644,1,13,100,100))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(staged,stamp(7,0o100644,1,12,101,100))).toBe(false);
 expect(javascriptDependencyAnchorKeptV1(undefined as unknown as string,staged)).toBe(false);
});
