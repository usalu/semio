/** 🧹️ Contract: a folder the live tree no longer has does not linger in the persistent snapshot or in its lane roots. The folders of the snapshot are compared with the folders Python's `os.walk` finds, and with the vector, after every step.
 * @see ../🟦️.ts (`snapshotRemoveFileV1`)
 * @see ./empty-directories.vectors.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {snapshotAcquireV1,snapshotBasePathsV1,type SnapshotAdvancePortsV1} from "../🟦️.ts";
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import vectors from "./empty-directories.vectors.json" with {type:"json"};

const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const sha=(root:string,path:string):string=>{try{return createHash("sha256").update(readFileSync(join(root,path))).digest("hex");}catch{return "0".repeat(64);}};
const segment=(store:string)=>join(store,"v1","origins","g1-test","segments","000000000001.jsonl");
const event=(store:string,root:string,path:string,operation="put")=>{mkdirSync(dirname(segment(store)),{recursive:true});appendFileSync(segment(store),JSON.stringify({version:1,hlc:`${Date.now()}-${String(Math.floor(Math.random()*1e6)).padStart(6,"0")}-g1-test`,operation,path,sha256:sha(root,path),bytes:1,executable:false})+"\n");};
const walked=(root:string):{directories:string[];files:string[]}=>JSON.parse(spawnSync("python3",["-I","-c","import json,os,sys\nr=sys.argv[1]\nd=[];f=[]\nfor p,ds,fs in os.walk(r):\n  for n in ds: d.append(os.path.relpath(os.path.join(p,n),r))\n  for n in fs: f.append(os.path.relpath(os.path.join(p,n),r))\nprint(json.dumps({'directories':sorted(d),'files':sorted(f)}))",root],{encoding:"utf8"}).stdout);

test("a renamed or deleted folder leaves neither the persistent snapshot nor the lane root, whatever the journal names",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-empty-")),store=join(directory,"store"),root=join(directory,"live"),base=join(directory,"base");
 try{
  mkdirSync(store,{recursive:true});await storeGateV1.settle(store);
  for(const [file,text] of Object.entries(vectors.files))write(root,file,text);
  const options={base,store,heavyMembers:[],link:async()=>{},sleep:async()=>{}} as unknown as SnapshotAdvancePortsV1&{store:string};
  const take=async()=>(await snapshotAcquireV1({root,lane:"h97",mode:"root",base,build:true},options))!;
  event(store,root,"seed.rs");
  const first=await take();
  expect(first.via).toBe("listing");
  for(const step of vectors.steps){
   const persistent=snapshotBasePathsV1(base).directory;
   for(const [from,to] of step.moves){mkdirSync(dirname(join(root,to)),{recursive:true});renameSync(join(root,from),join(root,to));}
   for(const folder of step.leftovers)for(const target of [persistent,first.snapshotRoot])mkdirSync(join(target,folder),{recursive:true});
   for(const [from,to] of step.moves){event(store,root,from,"delete");event(store,root,to);}
   for(const folder of step.deleted)event(store,root,folder,"delete");
   const next=await take();
   for(const target of [persistent,next.snapshotRoot]){
    const found=walked(target);
    expect(found.directories,`${step.name} in ${target}`).toEqual(step.directories);
    for(const folder of found.directories)expect(found.files.some(file=>file.startsWith(folder+"/")),`${folder} holds a file`).toBe(true);
   }
   expect(existsSync(join(next.snapshotRoot,"🧰️framework/old"))).toBe(false);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});
