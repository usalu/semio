/** 🧑‍🔧️ Contract: `partitionUseV1` answers free, in use with who, or unknown, never free on an error; the cases are language-agnostic (`./🗂️partition.json`) and a Python oracle decides them independently; one test asks the real machine about a real process.
 * @see ../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🗂️partition.json" with {type:"json"};
import {PARTITION_USE_POLICY_V1,freshWriteV1,partitionUseV1,type PartitionPortsV1} from "../🟨️.mjs";
import growth from "../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🔮️growth/🔣️.json" with {type:"json"};
import mesh from "../../../../../🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};

const ports=(row:typeof fixture.cases[number]):PartitionPortsV1=>{
 let clock=0;
 return {platform:row.platform,now:()=>clock,alive:pid=>(row.alive as number[]).includes(pid),open:()=>{clock+=row.tookMs;return row.fault===null?{rows:row.rows}:{fault:row.fault};},realpath:path=>path,
  written:()=>(row.write==="quiet"?{quiet:true}:row.write==="cut"?{cut:true}:row.write) as never,
  lockRecord:path=>{const owner=(row.locks as Record<string,number|string>)[path];return owner===undefined?undefined:owner==="unreadable"?"unreadable":{pid:owner as number};},leases:()=>row.leases as never};
};

test("the shared cases are answered as expected and as the python oracle answers them",()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🗂️partition.py"),join(import.meta.dir,"🗂️partition.json")],{encoding:"utf8"}).stdout);
 for(const[index,row]of fixture.cases.entries()){
  const answer=partitionUseV1({paths:row.paths,self:row.self,timeoutMs:fixture.timeoutMs},ports(row)),by:string[]=answer.state==="in-use"?[...new Set(answer.holders.map(holder=>holder.by))].sort():[];
  expect([row.id,answer.state,by]).toEqual([row.id,row.state,row.by]);
  expect([row.id,oracle.cases[index]]).toEqual([row.id,{state:row.state,by:row.by}]);
 }
});

test("a holder is named with its process and command",()=>{
 const row=fixture.cases.find(candidate=>candidate.id==="between-two-compiler-calls")!,answer=partitionUseV1({paths:row.paths,self:row.self},ports(row));
 expect(answer.state==="in-use"&&answer.holders.map(holder=>[holder.pid,holder.command,holder.by])).toEqual([[11,"cargo","open-file"]]);
});

test("the lease locations are those of the mesh emergency policy",()=>{
 const emergency=mesh.definitions.Policy.const.disk.emergency as Record<string,unknown>;
 for(const key of ["leaseDirectory","leasePartitionDirectory","leaseMountedDirectory","leaseMountedBacking","leaseDirectoryBacking","leaseReceipt","leaseResourcePrefix","leaseQueueFreshMilliseconds","nativeRoot"] as const)expect([key,PARTITION_USE_POLICY_V1[key]]).toEqual([key,emergency[key]] as never);
});

test.skipIf(process.platform==="win32")("a real process that holds only its build lock, or only stands in the folder, is found, and nothing once it ended",async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-partition-use-"))),partition=join(root,"r");
 mkdirSync(join(partition,"debug"),{recursive:true});writeFileSync(join(partition,"debug",".cargo-lock"),"");
 const holder=spawn(process.execPath,["-e",`const fs=require("node:fs");fs.openSync(${JSON.stringify(join(partition,"debug",".cargo-lock"))},"r");process.chdir(${JSON.stringify(partition)});process.stdout.write("ready");setTimeout(()=>{},60000);`],{stdio:["ignore","pipe","inherit"]});
 try{
  await new Promise<void>((accept,reject)=>{holder.stdout.once("data",()=>accept());holder.once("error",reject);});
  const answer=partitionUseV1({paths:[partition]});
  expect(answer.state==="in-use"&&[...new Set(answer.holders.filter(row=>row.pid===holder.pid).map(row=>row.by))].sort()).toEqual(["open-file","working-directory"]);
  holder.kill();await new Promise(accept=>holder.once("exit",accept));
  expect(partitionUseV1({paths:[partition]}).state).toBe("free");
 }finally{holder.kill();rmSync(root,{recursive:true,force:true});}
});

const tree=(files:readonly {path:string;ageMinutes:number}[])=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"semio-partition-write-"))),partition=join(root,"r"),at=Date.now();
 for(const file of files){const path=join(partition,file.path);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,"x");const then=new Date(at-file.ageMinutes*60_000);utimesSync(path,then,then);}
 return {root,partition};
};
const quiet:PartitionPortsV1={platform:"linux",now:Date.now,alive:()=>false,open:()=>({rows:[]}),realpath:path=>path,lockRecord:()=>undefined,leases:()=>({held:[],queued:[],owners:[]}),written:(paths,quietMs,deadline,sinceMs)=>freshWriteV1(paths,{quietMs,deadline,sinceMs})};
const unheld=(paths:readonly string[],writesSinceMs?:number)=>partitionUseV1({paths,timeoutMs:60_000,writesSinceMs},quiet);

test("real folders: recent writes keep a partition in use with their age, bookkeeping does not, a since moment replaces the quiet time, as the python oracle says",()=>{
 const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🗂️partition.py"),join(import.meta.dir,"🗂️partition.json")],{encoding:"utf8"}).stdout).trees;
 for(const[index,row]of fixture.trees.entries()){
  const{root,partition}=tree(row.files);
  try{
   const answer=unheld([partition],row.sinceMinutes===null?undefined:Date.now()-row.sinceMinutes*60_000),holder=answer.state==="in-use"?answer.holders[0]!:undefined,found=holder===undefined?null:holder.path.slice(partition.length+1).replaceAll("\\","/");
   expect([row.id,found,oracle[index]]).toEqual([row.id,row.fresh,row.fresh]);
   expect([row.id,answer.state]).toEqual([row.id,row.fresh===null?"free":"in-use"]);
   if(holder!==undefined){const age=Math.max(0,row.files[0]!.ageMinutes)*60_000;expect([holder.by,holder.pid,holder.ageMs!>=age&&holder.ageMs!<age+60_000]).toEqual(["recent-write",undefined,true]);}
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a walk the deadline cuts is unknown, and a folder renamed just now with old content is free",()=>{
 const{root,partition}=tree([{path:"m/debug/x.rlib",ageMinutes:500}]);
 try{
  expect(freshWriteV1([partition],{quietMs:600_000,deadline:0})).toEqual({cut:true});
  const renamed=join(root,"birth-0a1b"),at=Date.now();renameSync(partition,renamed);
  expect([unheld([renamed]),unheld([renamed,partition]),unheld([renamed,partition],at)]).toEqual([{state:"free"},{state:"free"},{state:"free"}]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the bookkeeping files are at least the collector's cold files and its inode forecast",()=>{
 for(const name of [...growth.coldFiles,growth.forecast])expect(PARTITION_USE_POLICY_V1.bookkeepingFiles).toContain(name);
 expect(PARTITION_USE_POLICY_V1.quietMilliseconds).toBe(600_000);
});
