import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {appendFileSync,chmodSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {createServer} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {snapshotFeedAskV1,snapshotFeedDecodeV1,snapshotFeedRequestV1,type SnapshotFeedPolicyV1} from "../🟦️.ts";
import {snapshotFeedExpandV1,type SnapshotFeedDiskV1} from "../🧭️expand/🟦️.ts";
import decode from "./decode.json" with {type:"json"};
import expand from "./expand.json" with {type:"json"};

const python=()=>requireTestToolV1("python"),here=import.meta.dir;
const oracle=JSON.parse(spawnSync(python(),["-I",join(here,"🐍️.py"),join(here,"decode.json"),join(here,"expand.json")],{encoding:"utf8"}).stdout) as {decode:Record<string,unknown>;expand:Record<string,string[]>};
const limits:SnapshotFeedPolicyV1={kind:"git-fsmonitor",socket:".git/fsmonitor--daemon.ipc",timeoutMilliseconds:400,maximumBytes:1024};

test("answers of the daemon read exactly as the independent decoder reads them, and a torn answer is never a quiet tree",()=>{
 for(const row of decode.cases){
  const got=snapshotFeedDecodeV1(Buffer.from(row.hex,"hex")),want=(row as {invalid?:boolean}).invalid?undefined:row.everything?{token:row.token}:{token:row.token,paths:row.paths};
  expect(got,row.id).toEqual(want as never);
  expect(oracle.decode[row.id],row.id).toEqual((want===undefined?null:row.everything?{token:row.token,everything:true}:want) as never);
 }
});

test("the request is one packet line and the flush",()=>{
 expect(snapshotFeedRequestV1("tok").toString()).toBe("0007tok0000");
 expect(snapshotFeedRequestV1("").toString()).toBe("00040000");
 expect(snapshotFeedRequestV1("🧰").toString("hex")).toBe(Buffer.from("0008").toString("hex")+"f09fa7b0"+Buffer.from("0000").toString("hex"));
});

const disk=(live:readonly string[],empty:readonly string[]):SnapshotFeedDiskV1=>({
 kind:path=>live.includes(path)?"other":empty.includes(path)||live.some(file=>file.startsWith(path+"/"))?"directory":undefined,
 list:path=>{
  const names=new Map<string,boolean>();
  for(const file of live)if(file.startsWith(path+"/")){const rest=file.slice(path.length+1),slash=rest.indexOf("/");names.set(slash<0?rest:rest.slice(0,slash),slash>=0);}
  for(const directory of empty)if(directory.startsWith(path+"/")&&!directory.slice(path.length+1).includes("/"))names.set(directory.slice(path.length+1),true);
  return names.size?[...names].map(([name,directory])=>({name,directory})):live.includes(path)?undefined:[];
 }
});
const belongs=(path:string):boolean=>{const parts=path.split("/");return !parts.some(part=>expand.closure.excluded.includes(part))&&(parts.length===1||expand.closure.roots.includes(parts[0]!));};

test("what a feed answer names equals the independent model, case by case",()=>{
 for(const row of expand.cases){
  const known=new Set(row.known),got=[...snapshotFeedExpandV1({events:row.events,belongs,known:path=>known.has(path),keys:()=>row.known,disk:disk(row.live,(row as {emptyDirectories?:string[]}).emptyDirectories??[])})].sort();
  expect(got,row.id).toEqual(row.expected);
  expect(oracle.expand[row.id],row.id).toEqual(row.expected);
 }
});

const serve=async(answer:(socket:import("node:net").Socket)=>void)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-feed-")),server=createServer(answer);
 mkdirSync(join(directory,".git"));
 await new Promise<void>(done=>server.listen(join(directory,".git","fsmonitor--daemon.ipc"),done));
 return {directory,close:()=>{server.close();rmSync(directory,{recursive:true,force:true});}};
};
const packet=(text:string)=>Buffer.from((Buffer.byteLength(text)+4).toString(16).padStart(4,"0")+text);
const frame=(token:string,paths:string[])=>Buffer.concat([packet(token+"\0"),...paths.length?[packet(paths.map(path=>path+"\0").join(""))]:[],Buffer.from("0000")]);

test("a daemon that answers is heard, one that is silent, too talkative or absent is not, and a cancelled question ends at once",async()=>{
 const quiet=await serve(socket=>{socket.once("data",()=>socket.end(frame("builtin:a:1",[])));});
 try{expect(await snapshotFeedAskV1(quiet.directory,"builtin:a:0",undefined,limits)).toEqual({token:"builtin:a:1",paths:[]});}finally{quiet.close();}
 const received:string[]=[];
 const named=await serve(socket=>{socket.once("data",data=>{received.push(data.toString());socket.end(frame("builtin:a:2",["x.ts","d/"]));});});
 try{expect(await snapshotFeedAskV1(named.directory,"builtin:a:0",undefined,limits)).toEqual({token:"builtin:a:2",paths:["x.ts","d/"]});expect(received).toEqual([snapshotFeedRequestV1("builtin:a:0").toString()]);}finally{named.close();}
 const silent=await serve(()=>{});
 try{
  const began=Date.now();
  expect(await snapshotFeedAskV1(silent.directory,"t",undefined,limits)).toBeUndefined();
  expect(Date.now()-began).toBeLessThan(limits.timeoutMilliseconds*5);
  const stop=new AbortController();setTimeout(()=>stop.abort(),50);
  const cancelled=Date.now();
  expect(await snapshotFeedAskV1(silent.directory,"t",stop.signal,{...limits,timeoutMilliseconds:60000})).toBeUndefined();
  expect(Date.now()-cancelled).toBeLessThan(2000);
 }finally{silent.close();}
 const loud=await serve(socket=>{socket.once("data",()=>socket.end(frame("builtin:a:1",["x".repeat(4000)])));});
 try{expect(await snapshotFeedAskV1(loud.directory,"t",undefined,limits)).toBeUndefined();}finally{loud.close();}
 const absent=mkdtempSync(join(tmpdir(),"semio-feed-"));
 try{
  expect(await snapshotFeedAskV1(absent,"t",undefined,limits)).toBeUndefined();
  expect(await snapshotFeedAskV1(absent,"a\0b",undefined,limits)).toBeUndefined();
  expect(await snapshotFeedAskV1(absent,"t",undefined,{...limits,kind:"off"})).toBeUndefined();
 }finally{rmSync(absent,{recursive:true,force:true});}
});

const git=(directory:string,...args:string[])=>spawnSync("git",["-C",directory,...args],{encoding:"utf8"});
const listing=(directory:string):Record<string,string>=>JSON.parse(spawnSync(python(),["-I",join(here,"🐍️tree.py"),directory],{encoding:"utf8"}).stdout);
const realDisk=(root:string):SnapshotFeedDiskV1=>({
 kind:path=>{try{return lstatSync(join(root,path)).isDirectory()?"directory":"other";}catch{return undefined;}},
 list:path=>{try{return readdirSync(join(root,path),{withFileTypes:true}).map(entry=>({name:entry.name,directory:entry.isDirectory()}));}catch{return undefined;}}
});

test("against the real file system monitor daemon of git: every file that changed between two questions is named, with no pause after the writes",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-fsm-")),outside=mkdtempSync(join(tmpdir(),"semio-out-"));
 try{
  if(git(root,"init","-q").status!==0)return;
  git(root,"config","core.fsmonitor","true");
  if(git(root,"fsmonitor--daemon","start").status!==0)return;
  const put=(base:string,path:string,text:string)=>{mkdirSync(join(base,path,".."),{recursive:true});writeFileSync(join(base,path),text);};
  put(root,"a/keep.ts","1");put(root,"a/edit.ts","1");put(root,"a/gone.ts","1");put(root,"b/c/deep.ts","1");put(root,"b/c/more.ts","1");put(root,"old/x.ts","1");put(root,"old/s/y.ts","1");put(root,"rename.ts","1");put(root,"mode.sh","1");
  put(outside,"moved/m.ts","1");put(outside,"moved/s/n.ts","1");
  const first=await snapshotFeedAskV1(root,"",undefined,{...limits,timeoutMilliseconds:5000,maximumBytes:1<<26});
  expect(first?.token).toBeDefined();
  const before=listing(root),known=new Set(Object.keys(before));
  let token=first!.token,performed=0;
  const step=async(name:string,act:()=>void)=>{
   performed++;
   const prior=listing(root);
   act();
   const answer=await snapshotFeedAskV1(root,token,undefined,{...limits,timeoutMilliseconds:5000,maximumBytes:1<<26});
   expect(answer?.paths,name).toBeDefined();
   token=answer!.token;
   const after=listing(root),changed=[...new Set([...Object.keys(prior),...Object.keys(after)])].filter(path=>prior[path]!==after[path]);
   for(const path of Object.keys(after))known.add(path);
   const named=snapshotFeedExpandV1({events:answer!.paths!,belongs:path=>!path.startsWith(".git"),known:path=>Object.hasOwn(prior,path),keys:()=>Object.keys(prior),disk:realDisk(root)});
   expect(changed.filter(path=>!named.has(path)),name).toEqual([]);
   expect(changed.length>0,name).toBe(true);
  };
  await step("an edit in place",()=>appendFileSync(join(root,"a/edit.ts"),"2"));
  await step("a new file and a new folder",()=>{put(root,"a/new.ts","n");put(root,"fresh/deep/er.ts","n");});
  await step("a deleted file",()=>rmSync(join(root,"a/gone.ts")));
  await step("a renamed file",()=>renameSync(join(root,"rename.ts"),join(root,"renamed.ts")));
  await step("a changed execute bit",()=>chmodSync(join(root,"mode.sh"),0o755));
  await step("a folder renamed inside the tree",()=>renameSync(join(root,"b/c"),join(root,"b/d")));
  await step("a folder moved in from outside, children not named by the system",()=>renameSync(join(outside,"moved"),join(root,"moved")));
  await step("a folder removed with its children",()=>rmSync(join(root,"old"),{recursive:true}));
  await step("several writes in a row",()=>{for(let index=0;index<40;index++)put(root,`burst/${index%5}/f${index}.ts`,String(index));});
  expect(performed).toBe(9);
  const quiet=await snapshotFeedAskV1(root,token,undefined,{...limits,timeoutMilliseconds:5000,maximumBytes:1<<26});
  expect(quiet?.paths?.filter(path=>!path.startsWith(".git"))).toEqual([]);
  const stale=await snapshotFeedAskV1(root,"builtin:unknown:1",undefined,{...limits,timeoutMilliseconds:5000,maximumBytes:1<<26});
  expect(stale?.paths).toBeUndefined();
  expect(stale?.token).toBeDefined();
 }finally{
  git(root,"fsmonitor--daemon","stop");
  rmSync(root,{recursive:true,force:true});rmSync(outside,{recursive:true,force:true});
 }
},60000);
