import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import protobuf from "protobufjs";
import type {RemoteExecutionContentV1} from "../../../🗄️content/🟦️.ts";
import {cachedResultCompleteV1} from "../🟦️.ts";
import {RemoteExecutionSchedulerV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const root=protobuf.parse(`syntax="proto3";
message Digest{string hash=1;int64 size_bytes=2;}
message FileNode{string name=1;Digest digest=2;}
message DirectoryNode{string name=1;Digest digest=2;}
message Directory{repeated FileNode files=1;repeated DirectoryNode directories=2;}
message Tree{Directory root=1;repeated Directory children=2;}
message OutputFile{string path=1;Digest digest=2;}
message OutputDirectory{string path=1;Digest tree_digest=3;Digest root_directory_digest=5;}
message ActionResult{repeated OutputFile output_files=2;repeated OutputDirectory output_directories=3;Digest stdout_digest=6;Digest stderr_digest=8;}`,{keepCase:true}).root;
const encode=(type:string,value:object):Uint8Array=>root.lookupType(type).encode(root.lookupType(type).fromObject(value)).finish();

type Folder={files?:string[];directories?:Record<string,Folder>};
type Result={files?:string[];stdout?:string;stderr?:string;directory?:Folder;tree?:Folder};

function store(result:Result){
 const blobs=new Map<string,Uint8Array>(),names=new Map<string,string>();
 const put=(name:string,bytes:Uint8Array)=>{const hash=createHash("sha256").update(bytes).digest("hex");blobs.set(hash,bytes);names.set(name,hash);return{hash,size_bytes:bytes.length};};
 const file=(name:string)=>put(name,new TextEncoder().encode((fixture.blobs as Record<string,string>)[name]!));
 const children:object[]=[];
 const node=(folder:Folder,path:string):{message:object;digest:{hash:string;size_bytes:number}}=>{
  const message={files:(folder.files??[]).map(name=>({name,digest:file(name)})),directories:Object.entries(folder.directories??{}).map(([name,child])=>{const built=node(child,path+"/"+name);children.push(built.message);return{name,digest:built.digest};})};
  return{message,digest:put(path||"/",encode("Directory",message))};
 };
 const output:object[]=[];
 if(result.directory)output.push({path:"out",root_directory_digest:node(result.directory,"").digest});
 if(result.tree){const top=node(result.tree,"");output.push({path:"out",tree_digest:put("tree",encode("Tree",{root:top.message,children}))});}
 const bytes=encode("ActionResult",{output_files:(result.files??[]).map(name=>({path:name,digest:file(name)})),output_directories:output,...result.stdout?{stdout_digest:file(result.stdout)}:{},...result.stderr?{stderr_digest:file(result.stderr)}:{}});
 const content={read:async(_:string,digest:{hash:string})=>blobs.get(digest.hash),missing:async(_:string,digests:readonly {hash:string}[])=>digests.filter(digest=>!blobs.has(digest.hash))} as unknown as RemoteExecutionContentV1;
 return{bytes,content,lose:(name:string)=>{expect(blobs.delete(names.get(name)!),name).toBe(true);}};
}

for(const row of fixture.cases)test(`a cached action result is served only with all of its outputs: ${row.name}`,async()=>{
 const {bytes,content,lose}=store(row.result as Result);
 for(const name of row.lost)lose(name);
 expect(await cachedResultCompleteV1(content,"main",bytes,new AbortController().signal)).toBe(row.served);
});

test("bytes that are no action result are never served",async()=>{
 expect(await cachedResultCompleteV1(store({}).content,"main",new Uint8Array([255,255,255]),new AbortController().signal)).toBe(false);
});

test("the scheduler's action cache answers a result only while its outputs are stored",async()=>{
 const {bytes,content,lose}=store({files:["object"]}),scheduler=new RemoteExecutionSchedulerV1({content:{...content,readActionResult:async()=>bytes},unmatchedSeconds:30,lingerSeconds:0,leaseSeconds:10,maximumAttempts:1,defaultActionSeconds:60,maximumActionSeconds:600,maximumQueued:1,heartbeatSeconds:2,pollSeconds:5,loadExpireSeconds:15,refusalCooldownSeconds:2,cache:{url:"http://c",relative:false},language:"none",sweepMilliseconds:0}),signal=new AbortController().signal;
 expect(await scheduler.readActionResult("main","a".repeat(64),signal)).toEqual(bytes);
 lose("object");
 expect(await scheduler.readActionResult("main","a".repeat(64),signal)).toBeUndefined();
});
