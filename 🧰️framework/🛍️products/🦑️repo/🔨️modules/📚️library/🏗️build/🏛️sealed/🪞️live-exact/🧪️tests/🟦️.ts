import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readdirSync,realpathSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import {sealedLiveExactV1} from "../🟦️.ts";
import {proveSealedLiveExactV1} from "../🛫️run/🟦️.ts";
import {sealedEntryOfV1,sealedTreeOfCaptureV1,type SealedPointerV1} from "../../🟦️.ts";
import {acquirePartitionGroupV1,partitionGroupV1,releasePartitionPinV1} from "../../🔀️partition/📌️retention/🟦️.ts";

const entries={door:"entries/door/🟦️.ts",kernels:["entries/kernel/🟦️.ts"]},environment={};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const apply=(root:string,change:{op:string;path:string;to?:string;content?:string})=>{Bun.sleepSync(20);const path=join(root,...change.path.split("/"));if(change.op==="rename")renameSync(path,join(root,...change.to!.split("/")));else if(change.op==="delete")rmSync(path);else writeFileSync(path,change.content!);};

/** 🧫️ A checkout with the two sealed entries of the vectors, captured from its live files. */
function checkout(receipt:string,published:boolean):string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-live-exact-"))),at=(path:string)=>join(root,...path.split("/"));
 for(const[path,content] of Object.entries(vectors.tree.files))put(at(path),content);
 if(receipt==="absent")return root;
 const pointers=(["door","kernel"] as const).map((name,index)=>{
  const held=vectors.tree[name],entry=[entries.door,...entries.kernels][index]!,store=sealedEntryOfV1(root,entry);
  const listed=held.listed.map(path=>({kind:"directory" as const,path,entries:readdirSync(at(path),{withFileTypes:true}).map(row=>[row.name,row.isDirectory()?"d":"f"] as const).sort((a,b)=>Buffer.compare(Buffer.from(a[0]),Buffer.from(b[0])))}));
  const directories=["","lib"].map(path=>{const row=statSync(path===""?root:at(path),{bigint:true});return{path,dev:String(row.dev),ino:String(row.ino)};});
  const tree=sealedTreeOfCaptureV1(root,held.files.map(path=>({path,sha256:sha(vectors.tree.files[path as "a.ts"])})),{directories,observations:[...listed,...held.absent.map(path=>({kind:"absent" as const,path}))]},undefined,environment)!;
  const snapshot=JSON.stringify({version:1,root,entry,files:[]}),loader=`loader of ${name}`,digest=sha(snapshot);
  put(store.snapshot(digest),snapshot);put(store.loader(sha(loader)),loader);
  put(store.receipt(digest),JSON.stringify({version:2,entry,digest,loader:sha(loader),createdAtMs:1,...receipt==="exact"?{capturedAtMs:1,exactSource:true}:{},changes:{previous:null,added:0,removed:0,changed:0,paths:[]},validation:{syntaxFiles:0,syntaxMilliseconds:0,loadMilliseconds:null},tree}));
  const pointer:SealedPointerV1={version:1,entry,digest,loader:sha(loader),bytes:Buffer.byteLength(snapshot),files:1,promotedAtMs:1,previous:[]};
  put(store.pointer,JSON.stringify(pointer));return pointer;
 });
 if(published)releasePartitionPinV1(root,acquirePartitionGroupV1(root,entries.door,entries.kernels,partitionGroupV1(pointers[0]!,pointers.slice(1))).token);
 return root;
}

test("every vector gives the reason of the vectors and of the Python model",()=>{
 const model=spawnSync("python3",["-I",join(import.meta.dir,"..","🐍️.py"),join(import.meta.dir,"..","🧪️vectors.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const expected=JSON.parse(model.stdout) as string[];
 vectors.cases.forEach((row,index)=>{
  const root=checkout(row.receipt,row.published);
  try{
   const step=(moment:string)=>{for(const change of row.changes)if(change.at===moment)apply(root,change);};
   step("before");
   const answer=sealedLiveExactV1({root,environment,entries,step:name=>step(name==="between"?name:`${name.split(":")[0]}-${name.includes("/door/")?"door":"kernel"}`)});
   expect(answer.exact?"exact":answer.reason,row.name).toBe(row.want);
   expect(expected[index],row.name).toBe(row.want);
  }finally{rmSync(root,{recursive:true,force:true});}
 });
});

test("the proof runs on its own thread: it proves an exact tree and says why for an edited tree, a spent time limit and a cancellation",async()=>{
 const root=checkout("exact",true),signal=new AbortController().signal,prove=(milliseconds:number,abort:AbortSignal=signal)=>proveSealedLiveExactV1({root,environment,entries,milliseconds,signal:abort});
 try{
  let ticks=0;const timer=setInterval(()=>ticks++,1);
  expect(await prove(30000)).toEqual({exact:true});
  clearInterval(timer);
  expect(ticks,"the loop of the caller kept running").toBeGreaterThan(0);
  expect(await prove(0)).toMatchObject({exact:false,reason:"unavailable"});
  expect(await prove(30000,AbortSignal.abort())).toMatchObject({exact:false,reason:"unavailable"});
  const cancel=new AbortController(),pending=prove(30000,cancel.signal);cancel.abort();
  expect(await pending).toMatchObject({exact:false,reason:"unavailable"});
  writeFileSync(join(root,"a.ts"),"edited");
  expect(await prove(30000)).toMatchObject({exact:false,reason:"source"});
  expect(await proveSealedLiveExactV1({root:join(root,"no-such-checkout"),environment,entries,milliseconds:30000,signal})).toMatchObject({exact:false});
 }finally{rmSync(root,{recursive:true,force:true});}
},120000);
