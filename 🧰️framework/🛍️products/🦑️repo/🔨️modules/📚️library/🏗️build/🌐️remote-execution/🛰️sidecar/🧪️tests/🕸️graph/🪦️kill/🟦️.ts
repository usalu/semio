/** 🪦️ Contract: a graph read that ends is judged by its evidence, not by its status alone: a warden cancel record of its process tree is a memory kill whatever the status, status 137 without a record is a kill, the largest footprint of its log and of the warden record becomes its measured peak, and a read started with a size asks the capacity gate for exactly that memory in front of `repo show projects`.
 * @see ../../../🕸️graph/🔭️read/🟦️.ts */
import{expect,test}from"bun:test";
import{chmodSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{wantedServerPolicyV1}from"../../../../../🪪️graph-state/🙋️wanted/🛠️server/🟦️.ts";
import{graphReadCommandV1,graphReadLogPeakMegabytesV1,inferGraphReadV1}from"../../../🕸️graph/🔭️read/🟦️.ts";

const small={...wantedServerPolicyV1,watchMilliseconds:30,readPollMilliseconds:30,stallDumpMilliseconds:600_000};
const fakeRepo=(script:string)=>{const dir=mkdtempSync(join(tmpdir(),"graph-kill-")),path=join(dir,"repo"),argv=join(dir,"argv.txt");writeFileSync(path,`#!/bin/sh\nprintf '%s\\n' "$@" > "${argv}"\n${script}\n`);chmodSync(path,0o755);return{dir,path,argv};};
const LOG='graph: the process needed 12103 MB live of its grant of 4096 MB; collected and shrunk to 11900 MB live (peak footprint 21256 MB, not an admission figure) | graph: the process needed 2841 MB live (peak footprint 4945 MB, not an admission figure)';

test("the command is the plain read until a size is known, then the read behind a capacity run of exactly that size",()=>{
 expect(graphReadCommandV1({command:"repo",language:"en"})).toEqual(["repo","show","projects"]);
 expect(graphReadCommandV1({command:"/bin/repo",language:"de",memoryMegabytes:23552})).toEqual(["/bin/repo","capacity","run","--memory=23552","--language=de","--","/bin/repo","show","projects"]);
});

test("the log peak is the largest peak footprint line, also across a chunk boundary, and zero without any",()=>{
 const dir=mkdtempSync(join(tmpdir(),"graph-kill-log-")),file=join(dir,"read.log");
 try{
  writeFileSync(file,LOG);expect(graphReadLogPeakMegabytesV1(file)).toBe(21256);
  writeFileSync(file,"x".repeat(1048576-20)+"peak footprint 31337 MB");expect(graphReadLogPeakMegabytesV1(file)).toBe(31337);
  writeFileSync(file,"nothing here");expect(graphReadLogPeakMegabytesV1(file)).toBe(0);expect(graphReadLogPeakMegabytesV1(join(dir,"absent.log"))).toBe(0);
 }finally{rmSync(dir,{recursive:true,force:true});}
});

test("a read that dies with 137 and a warden record of its tree is a memory kill, sized from the larger of its log and of the record, and was started behind the sized capacity run",async()=>{
 const{dir,path,argv}=fakeRepo(`echo '${LOG}' >&2\nexit 137`),steer=mkdtempSync(join(tmpdir(),"graph-kill-steer-")),asked:{pids:readonly number[];since:number}[]=[];
 try{
  const result=await inferGraphReadV1({command:path,cwd:tmpdir(),environment:{},reason:"refresh",signal:undefined,language:"en",policy:small,directory:steer,memoryMegabytes:23552,cancels:async(pids,since)=>{asked.push({pids,since});return[{megabytes:20568,atMs:Date.now()}];}});
  expect(result.ok).toBe(false);expect(result.status).toBe(137);expect(result.cause).toBe("memory-kill");expect(result.peakMegabytes).toBe(21256);
  expect(asked).toHaveLength(1);expect(asked[0]!.pids.length).toBe(2);
  expect(readFileSync(argv,"utf8").trim().split("\n")).toEqual(["capacity","run","--memory=23552","--language=en","--",path,"show","projects"]);
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});}
},30000);

test("the record of the kill can carry the larger peak than the log, and status 137 without any record is a plain kill",async()=>{
 const{dir,path}=fakeRepo("exit 137"),steer=mkdtempSync(join(tmpdir(),"graph-kill-steer-"));
 try{
  const base={command:path,cwd:tmpdir(),environment:{},reason:"refresh" as const,signal:undefined,language:"en" as const,policy:small,directory:steer};
  const warden=await inferGraphReadV1({...base,cancels:async()=>[{megabytes:20568,atMs:1},{megabytes:19000,atMs:2}]});
  expect(warden.cause).toBe("memory-kill");expect(warden.peakMegabytes).toBe(20568);
  const plain=await inferGraphReadV1({...base,cancels:async()=>[]});
  expect(plain.cause).toBe("killed");expect(plain.peakMegabytes).toBeUndefined();
 }finally{rmSync(dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});}
},30000);

test("an ordinary failure is a failure and a read that ends well carries its log peak and no cause",async()=>{
 const steer=mkdtempSync(join(tmpdir(),"graph-kill-steer-")),failing=fakeRepo("exit 2"),fine=fakeRepo(`echo '${LOG}' >&2\nexit 0`);
 try{
  const base={cwd:tmpdir(),environment:{},reason:"refresh" as const,signal:undefined,language:"en" as const,policy:small,directory:steer,cancels:async()=>[]};
  const bad=await inferGraphReadV1({...base,command:failing.path});expect(bad.ok).toBe(false);expect(bad.cause).toBe("failed");
  const good=await inferGraphReadV1({...base,command:fine.path});expect(good.ok).toBe(true);expect(good.cause).toBeUndefined();expect(good.peakMegabytes).toBe(21256);
 }finally{for(const row of[failing,fine])rmSync(row.dir,{recursive:true,force:true});rmSync(steer,{recursive:true,force:true});}
},30000);
