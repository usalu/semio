import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {boundFsmonitorV1,fsmonitorPidsV1,fsmonitorRunsV1,fsmonitorWorktreeFromDirsV1,fsmonitorWorktreeV1,stopFsmonitorV1} from "../🟦️.ts";
import {keepFsmonitorBoundV1,systemFsmonitorPortsV1} from "../🧯️fsmonitor/🟦️.ts";
import schema from "../🧯️fsmonitor/🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🧯️fsmonitor.json" with {type:"json"};

const python=testPythonV1(),oracle=python===null?null:Bun.spawnSync([python,join(import.meta.dirname,"🐍️fsmonitor.py"),join(import.meta.dirname,"🧫️fixtures","🧯️fsmonitor.json")]).stdout.toString().trim().split("\n");

test("fsmonitor daemons are found in process listings and attributed by their IPC socket, alike with the Python oracle",()=>{
 for(const vector of fixture.listings){expect([vector.id,fsmonitorPidsV1(vector.text)]).toEqual([vector.id,vector.pids]);if(oracle!==null)expect(oracle).toContain(`pids:${vector.id}:${JSON.stringify(vector.pids).replaceAll(",",", ")}`);}
 for(const vector of fixture.sockets){expect([vector.id,fsmonitorWorktreeV1(vector.text)??null]).toEqual([vector.id,vector.worktree]);if(oracle!==null)expect(oracle).toContain(`socket:${vector.id}:${JSON.stringify(vector.worktree)}`);}
});

test("a daemon whose socket is named relative to its directory is attributed to the first numbered directory it holds, alike with the Python oracle",()=>{
 for(const vector of fixture.dirs){expect([vector.id,fsmonitorWorktreeFromDirsV1(vector.text)??null]).toEqual([vector.id,vector.worktree]);if(oracle!==null)expect(oracle).toContain(`dirs:${vector.id}:${JSON.stringify(vector.worktree)}`);}
});

test("the bound stops only the measured daemon of the own worktree above the declared bytes, alike with the Python oracle",async()=>{
 for(const vector of fixture.bounds){
  const stopped:string[]=[];
  const found=await boundFsmonitorV1(vector.worktree,vector.maximum,{daemons:async()=>vector.daemons.map(daemon=>({pid:daemon.pid,worktree:daemon.worktree??undefined})),bytes:async pid=>(vector.bytes as Readonly<Record<string,number|undefined>>)[String(pid)]??null,stop:async worktree=>{stopped.push(worktree);return true;}});
  expect([vector.id,found??null]).toEqual([vector.id,vector.expected]);
  expect([vector.id,stopped]).toEqual([vector.id,vector.expected?.stopped===true?[vector.worktree]:[]]);
  if(oracle!==null){const line=oracle.find(item=>item.startsWith(`bound:${vector.id}:`))!;expect(JSON.parse(line.slice(`bound:${vector.id}:`.length))).toEqual(vector.expected);}
 }
 expect(await boundFsmonitorV1("/w",1,{daemons:async()=>{throw Error("listing failed");},bytes:async()=>1,stop:async()=>true})).toBeUndefined();
});

test("the keeper checks at once and then every checkMilliseconds, and says in both languages each daemon above the bound, alike with the Python oracle",async()=>{
 for(const vector of fixture.keepings){
  const controller=new AbortController(),said:string[]=[],waits:number[]=[];let check=0;
  await keepFsmonitorBoundV1({worktree:"/w",signal:controller.signal,platform:vector.platform as NodeJS.Platform,write:line=>said.push(line),
   ports:{daemons:async()=>[{pid:7,worktree:"/w"}],bytes:async()=>vector.checks[check]??null,stop:async()=>vector.stops},
   wait:async milliseconds=>{waits.push(milliseconds);if(++check===vector.checks.length)controller.abort();}});
  const runs=vector.platform==="linux"?0:vector.checks.length;
  expect([vector.id,waits]).toEqual([vector.id,Array.from({length:runs},()=>schema.definitions.Fsmonitor.const.checkMilliseconds)]);
  expect([vector.id,said.length]).toEqual([vector.id,vector.lines.length]);
  if(oracle!==null){const line=oracle.find(item=>item.startsWith(`keeping:${vector.id}:`))!;expect([vector.id,said]).toEqual([vector.id,JSON.parse(line.slice(`keeping:${vector.id}:`.length))]);}
 }
});

test.skipIf(process.platform!=="darwin")("the system ports find a real daemon of a worktree, measure its footprint and the keeper stops it above the bound",async()=>{
 const repository=realpathSync(mkdtempSync(join(tmpdir(),"fsm-bound-"))),controller=new AbortController(),said:string[]=[];
 const git=(...args:string[])=>Bun.spawnSync(["git",...args],{cwd:repository,stdout:"ignore",stderr:"ignore"}).exitCode;
 try{
  expect(git("init","-q")).toBe(0);
  git("fsmonitor--daemon","start");
  expect(await fsmonitorRunsV1(repository)).toBe(true);
  const ports=systemFsmonitorPortsV1(),own=(await ports.daemons(repository)).find(daemon=>daemon.worktree===repository)!;
  const bytes=(await ports.bytes(own.pid))!;
  expect(bytes).toBeGreaterThan(0);
  await keepFsmonitorBoundV1({worktree:repository,signal:controller.signal,maximumBytes:0,write:line=>said.push(line),wait:async()=>{controller.abort();}});
  expect(said.length).toBe(1);
  expect(await fsmonitorRunsV1(repository)).toBe(false);
 }finally{await stopFsmonitorV1(repository);rmSync(repository,{recursive:true,force:true});}
},60_000);

test("a daemon whose socket is named by its bare name is attributed to the directory it holds only when that holds a .git",async()=>{
 const repository=realpathSync(mkdtempSync(join(tmpdir(),"fsm-bare-")));
 const ports=systemFsmonitorPortsV1("darwin",async(command,args)=>command==="ps"?"7 git fsmonitor--daemon run --detach":args.includes("-U")?"p7\nf3\nnfsmonitor--daemon.ipc\n":`p7\nf4\ntDIR\nn${repository}\n`,async()=>1);
 try{
  expect(await ports.daemons(repository)).toEqual([{pid:7,worktree:undefined}]);
  mkdirSync(join(repository,".git"));
  expect(await ports.daemons(repository)).toEqual([{pid:7,worktree:repository}]);
 }finally{rmSync(repository,{recursive:true,force:true});}
});
