/** 🧮️ Contract: the closure digest pin of a workspace request is the digest the independent Python oracle computes from the same manifests, localises a difference to directory groups, is derived from the manifest closure of a real workspace with a stat-validated record that never serves a changed manifest, is carried by the request schema, and a worker refuses `base` (input-differs) naming the differing groups unless its replica reaches the digest within the bounded wait.
 * @see ../../📌️pins/🧮️closure/🟦️.ts */
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{remoteOperationProblemV1}from"../../📐️policy/🟦️.ts";
import{createRemoteOperationsV1}from"../../👷️worker/🟦️.ts";
import{remoteClosureWithStartsV1,remoteClosureComputeV1,remoteClosureDifferencesV1,remoteClosureEntriesOfV1,remoteClosureOfEntriesV1,remoteClosureOfV1,remoteClosureWantedV1,remoteClosureWorkspaceV1,type RemoteClosureEntryV1}from"../../📌️pins/🧮️closure/🟦️.ts";
import vectors from"./closure.json"with{type:"json"};

type Case={name:string;files?:Record<string,string>;listings?:Record<string,string[]>;entries:string[];generate?:{tops:number;subs:number};other?:{files:Record<string,string>;listings:Record<string,string[]>;entries:string[]};extra?:string[];same?:boolean};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const entriesOf=(files:Record<string,string>,_listings:Record<string,string[]>,paths:readonly string[]):RemoteClosureEntryV1[]=>paths.map(path=>({path,digest:path in files?sha(files[path]!):null}));
const sides=(item:Case)=>{
 if(item.generate){const files=Object.fromEntries(Array.from({length:item.generate.tops*item.generate.subs},(_,at)=>{const i=Math.floor(at/item.generate!.subs),j=at%item.generate!.subs;return[`t${i}/s${j}/Cargo.toml`,`c${i}-${j}`];}));return{files,listings:{},paths:Object.keys(files)};}
 return{files:item.files!,listings:item.listings!,paths:item.entries};
};

test("the closure digest of every case equals the independent Python oracle",()=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./closure.py",import.meta.url)),fileURLToPath(new URL("./closure.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 const rows=JSON.parse(done.stdout) as {name:string;files:number;digest:string;groups:{from:string;files:number;sha256:string}[];differences?:string[]}[];
 expect(rows.length).toBe(vectors.cases.length);
 for(const [at,row] of rows.entries()){
  const item=vectors.cases[at] as Case,{files,listings,paths}=sides(item),ours=remoteClosureOfEntriesV1("w",entriesOf(files,listings,paths)),starts=ours.groups.map(group=>group.from);
  expect(ours.files,item.name).toBe(row.files);expect(ours.digest,item.name).toBe(row.digest);expect(ours.groups,item.name).toEqual(row.groups);
  const theirs=item.other?entriesOf(item.other.files,item.other.listings,item.other.entries):item.extra?entriesOf({...files,...Object.fromEntries(item.extra.map(path=>[path,"extra"]))},listings,[...paths,...item.extra]):undefined;
  if(theirs){
   expect(remoteClosureDifferencesV1(ours,remoteClosureWithStartsV1("w",theirs,starts)),item.name).toEqual(row.differences!);
   expect(row.differences!.length>0).toBe(item.same!==true);
  }
 }
});

test("a wide workspace is cut into at most 64 runs, the order of entries does not matter, a cut over the same entries equals the closure",()=>{
 const wide=vectors.cases.find(row=>row.name.startsWith("a wide"))! as Case,{files,paths}=sides(wide),entries=entriesOf(files,{},paths),ours=remoteClosureOfEntriesV1("w",entries);
 expect(ours.groups.length).toBeLessThanOrEqual(64);expect(ours.groups.length).toBeGreaterThan(32);
 expect(remoteClosureOfEntriesV1("w",[...entries].reverse()).digest).toBe(ours.digest);
 expect(remoteClosureWithStartsV1("w",entries,ours.groups.map(group=>group.from))).toEqual(ours);
 expect(remoteClosureWithStartsV1("w",entries.slice(1),ours.groups.map(group=>group.from)).digest,"a missing entry changes the digest").not.toBe(ours.digest);
 expect(remoteClosureOfEntriesV1("w",[]).groups).toEqual([]);
});

const temporary=()=>mkdtempSync(join(tmpdir(),"closure-"));
const write=(root:string,path:string,text:string)=>{mkdirSync(join(root,path,".."),{recursive:true});writeFileSync(join(root,path),text);const old=new Date(Date.now()-3600_000);utimesSync(join(root,path),old,old);};
const workspace=(root:string)=>{
 write(root,"ws/Cargo.toml",'[workspace]\nmembers = ["a", "b"]\n');
 write(root,"ws/a/Cargo.toml",'[package]\nname = "a"\nversion = "0.1.0"\n[dependencies]\nlib = { path = "../../lib" }\n');
 write(root,"ws/b/Cargo.toml",'[package]\nname = "b"\nversion = "0.1.0"\n');
 write(root,"lib/Cargo.toml",'[package]\nname = "lib"\nversion = "0.1.0"\n');
};

test("the digest of a real workspace follows its manifests, the record is trusted per stat and never serves a changed or added manifest",()=>{
 const root=temporary(),directory=join(root,"record");
 try{
  workspace(root);
  const entries=remoteClosureEntriesOfV1(root,"ws",directory),paths=entries.map(row=>row.path);
  expect(paths).toContain("ws/a/Cargo.toml");expect(paths).toContain("lib/Cargo.toml");expect(paths.some(path=>path.startsWith("ls:")),"a listing is no entry").toBe(false);
  const first=remoteClosureOfEntriesV1("ws",entries);
  expect(remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",directory)).digest,"a recalled record answers the same").toBe(first.digest);
  const old=new Date(Date.now()-3600_000);
  utimesSync(join(root,"lib/Cargo.toml"),old,old);
  expect(remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",directory)).digest,"touching without changing keeps the digest").toBe(first.digest);
  mkdirSync(join(root,"ws/junk"),{recursive:true});writeFileSync(join(root,"ws/.DS_Store"),"x");
  expect(remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",join(root,"junk-record"))).digest,"untracked files change nothing").toBe(first.digest);
  write(root,"lib/Cargo.toml",'[package]\nname = "lib"\nversion = "0.2.0"\n');
  const changed=remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",directory));
  expect(changed.digest,"an edited path dependency changes the digest").not.toBe(first.digest);
  expect(remoteClosureDifferencesV1(first,remoteClosureWithStartsV1("ws",remoteClosureEntriesOfV1(root,"ws",directory),first.groups.map(group=>group.from))).join()).toContain("lib");
  write(root,"ws/c/Cargo.toml",'[package]\nname = "c"\nversion = "0.1.0"\n');
  write(root,"ws/Cargo.toml",'[workspace]\nmembers = ["a", "b", "c"]\n');
  expect(remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",directory)).digest,"a new member changes the digest").not.toBe(changed.digest);
  const fresh=remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",join(root,"other-record")));
  expect(remoteClosureOfEntriesV1("ws",remoteClosureEntriesOfV1(root,"ws",directory)).digest,"the record equals a cold derivation").toBe(fresh.digest);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the thread derivation equals the synchronous one and honours a cancelled signal; only declared operations and checkout paths carry a closure",async()=>{
 const root=temporary(),directory=join(root,"record");
 try{
  workspace(root);
  expect(await remoteClosureComputeV1(root,"ws",directory)).toEqual(remoteClosureEntriesOfV1(root,"ws",join(root,"sync-record")));
  const stop=new AbortController();stop.abort(new Error("stop"));
  await expect(remoteClosureComputeV1(root,"ws",directory,stop.signal)).rejects.toThrow("stop");
  expect(remoteClosureOfV1(root,"cargo build",{workspace:["ws"]},directory)?.workspace).toBe("ws");
  expect(remoteClosureOfV1(root,"cargo build",{workspace:["../ws"]},directory)).toBeUndefined();
  expect(remoteClosureOfV1(root,"cargo build",{workspace:["nothing"]},directory)).toBeUndefined();
  expect(remoteClosureOfV1(root,"cargo check",{workspace:["ws"]},directory)).toBeUndefined();
  expect(remoteClosureWantedV1("cargo build")).toBe(true);expect(remoteClosureWorkspaceV1("run",{workspace:["ws"]})).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});

const base={version:1 as const,kind:"operation" as const,nonce:"3".repeat(32),operation:{id:"cargo build",arguments:{configuration:"release",target:"wasm32-wasip2",packages:"a",workspace:["ws"]}},target:{kind:"worker" as const,name:"g1-m04"},cut:{"g1-m01":{segment:2,bytes:50}},language:"en" as const,budget:{seconds:600,memoryMegabytes:6144}};
const want=remoteClosureOfEntriesV1("ws",entriesOf({"ws/Cargo.toml":"w","ws/a/Cargo.toml":"a","lib/Cargo.toml":"l"},{},["ws/Cargo.toml","ws/a/Cargo.toml","lib/Cargo.toml"]));

test("the request schema accepts a closure and refuses malformed ones",()=>{
 expect(remoteOperationProblemV1("Request",{...base,closure:want})).toBeUndefined();
 expect(remoteOperationProblemV1("Request",{...base,closure:{...want,digest:"zz"}})).toBeDefined();
 expect(remoteOperationProblemV1("Request",{...base,closure:{...want,groups:[]}})).toBeDefined();
 expect(remoteOperationProblemV1("Request",{...base,closure:{...want,extra:1}})).toBeDefined();
 expect(remoteOperationProblemV1("Request",{...base,closure:{...want,groups:Array.from({length:65},(_,at)=>({prefix:"p"+at,files:1,sha256:"a".repeat(64)}))}})).toBeDefined();
});

const workerOf=(held:()=>readonly RemoteClosureEntryV1[],extra:object={})=>{
 const log:string[]=[];
 const table=new Map([["cargo build",{id:"cargo build",prefix:["cargo","build"],spec:{mode:"allowed" as const,execution:"command" as const,capability:"cargo",memoryMegabytes:6144,seconds:3600,arguments:[{name:"configuration",kind:"choice" as const,flag:"--configuration",values:["release"]},{name:"target",kind:"token" as const,flag:"--target",pattern:"^[a-z0-9-]+$"},{name:"packages",kind:"token" as const,flag:"--packages",pattern:"^[a-z0-9-]+$"},{name:"workspace",kind:"paths" as const,min:1,max:1}]}}]]);
 const operations=createRemoteOperationsV1({root:"/checkout",replica:{origin:"g1-m04",cut:async()=>base.cut,ready:async()=>({ready:true,detail:"ready"}),namedSetup:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},repo:"/bin/repo",environment:{PATH:"/bin"},table,capabilities:["cargo"],available:async()=>20000,waitMilliseconds:20,pollMilliseconds:5,sleep:async()=>{},now:(()=>{let at=0;return()=>at+=1;})(),directory:"/nonexistent-remote-operations",closure:async()=>held(),note:line=>{log.push(line);},...extra});
 return{operations,log};
};
const entriesWant:RemoteClosureEntryV1[]=entriesOf({"ws/Cargo.toml":"w","ws/a/Cargo.toml":"a","lib/Cargo.toml":"l"},{},["ws/Cargo.toml","ws/a/Cargo.toml","lib/Cargo.toml"]);
const signal=new AbortController().signal;

test("a worker whose replica holds another manifest of the closure refuses base naming the differing groups, one that holds the digest runs",async()=>{
 const stale=entriesOf({"ws/Cargo.toml":"w","ws/a/Cargo.toml":"OLD","lib/Cargo.toml":"l"},{},["ws/Cargo.toml","ws/a/Cargo.toml","lib/Cargo.toml"]);
 const refused=workerOf(()=>stale);
 const answer=await refused.operations.begin({...base,closure:want} as never,signal);
 expect(answer.kind).toBe("refuse");expect((answer as {reason:string}).reason).toBe("input-differs");
 expect((answer as {message:string}).message).toContain("ws/a");
 expect(refused.log.length,"the wait reports progress").toBeGreaterThan(0);expect(refused.log[0]).toContain("waiting");
 expect((await workerOf(()=>entriesWant).operations.begin({...base,closure:want} as never,signal)).kind).toBe("run");
 expect((await workerOf(()=>stale).operations.begin(base as never,signal)).kind,"no closure, no check").toBe("run");
});

test("a worker waits for its replica to catch up within the bound and runs, and gives up at the bound",async()=>{
 const stale=entriesOf({"ws/Cargo.toml":"w","ws/a/Cargo.toml":"OLD","lib/Cargo.toml":"l"},{},["ws/Cargo.toml","ws/a/Cargo.toml","lib/Cargo.toml"]);
 let calls=0;
 const catching=workerOf(()=>++calls<4?stale:entriesWant);
 expect((await catching.operations.begin({...base,closure:want} as never,signal)).kind).toBe("run");
 expect(calls).toBe(4);expect(catching.log.length).toBe(3);
 const never=workerOf(()=>stale,{waitMilliseconds:0});
 expect(((await never.operations.begin({...base,closure:want} as never,signal)) as {reason:string}).reason).toBe("input-differs");
 const other=await workerOf(()=>entriesWant).operations.begin({...base,operation:{...base.operation,arguments:{...base.operation.arguments,workspace:["elsewhere"]}},closure:want} as never,signal);
 expect(other.kind,"a closure of another workspace than the one named is refused").toBe("fail");
});

test("a member glob makes untracked folders no part of the digest while a new member under it, seen through the record, is",()=>{
 const root=temporary(),directory=join(root,"record");
 try{
  write(root,"g/Cargo.toml",'[workspace]\nmembers = ["m/*/*"]\n');
  write(root,"g/m/x/p/Cargo.toml",'[package]\nname = "p"\nversion = "0.1.0"\n');
  const digest=(dir:string)=>remoteClosureOfEntriesV1("g",remoteClosureEntriesOfV1(root,"g",dir)).digest,first=digest(directory);
  mkdirSync(join(root,"g/m/junk/deeper"),{recursive:true});mkdirSync(join(root,"g/,"),{recursive:true});
  expect(digest(directory),"an untracked folder under the glob changes nothing").toBe(first);
  expect(digest(join(root,"cold")),"and neither does a cold derivation").toBe(first);
  write(root,"g/m/y/q/Cargo.toml",'[package]\nname = "q"\nversion = "0.1.0"\n');
  expect(digest(directory),"a new member under the glob is seen through the record").not.toBe(first);
  expect(digest(directory)).toBe(digest(join(root,"cold2")));
 }finally{rmSync(root,{recursive:true,force:true});}
});
