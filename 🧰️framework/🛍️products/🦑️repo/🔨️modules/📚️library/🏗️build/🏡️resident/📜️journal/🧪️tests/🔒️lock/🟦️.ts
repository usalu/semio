import {afterAll,beforeAll,expect,test} from "bun:test";
import {spawn,spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {processRecordAliveV1,readProcessStartV1} from "../../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {CHANGE_JOURNAL_FILES_V1,CHANGE_JOURNAL_POLICY_V1} from "../../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
import * as journal from "../../🟦️.ts";
import type {ChangeWatchFactoryV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const here=dirname(fileURLToPath(import.meta.url)),oracle=join(here,"🐍️oracle","🐍️.py"),python=process.platform==="win32"?"python":"python3",policy=CHANGE_JOURNAL_POLICY_V1;
let sandbox="",counter=0;
beforeAll(()=>{sandbox=realpathSync(mkdtempSync(join(tmpdir(),"journal-lock-")));});
afterAll(()=>rmSync(sandbox,{recursive:true,force:true}));
const {ChangeJournalRunningErrorV1,runChangeJournalServiceV1}=journal;
const factory:ChangeWatchFactoryV1=()=>({async start(){return{backend:"fsevents",trust:"exact"};},async stop(){}});
const workspace=()=>{const root=join(sandbox,"w"+counter),directory=join(sandbox,"j"+counter++);mkdirSync(root,{recursive:true});mkdirSync(directory,{recursive:true});return{root,directory,lock:join(directory,CHANGE_JOURNAL_FILES_V1.lock)};};
const start=(root:string,directory:string)=>runChangeJournalServiceV1({root,directory,fence:".fence",exclude:{rooted:[],names:[]},watcherPolicy:{},createSupervisor:factory,residentBytes:()=>0});

test("the lock decision equals an independent Python reading on every vector, and no process id that is not a positive integer ever holds a lock by being alive",()=>{
 const run=spawnSync(python,["-I",oracle],{input:JSON.stringify({vectors:fixture.vectors,heartbeatStaleMilliseconds:policy.heartbeatStaleMilliseconds,startTimeoutMilliseconds:policy.startTimeoutMilliseconds}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout).held as boolean[];
 fixture.vectors.forEach((vector,index)=>{
  const actual=(journal as unknown as {changeLockHeldV1:(facts:unknown,policy:unknown)=>boolean}).changeLockHeldV1({pid:vector.pid,alive:vector.alive,heartbeatAgeMilliseconds:vector.heartbeatAgeMilliseconds,ageMilliseconds:vector.ageMilliseconds},policy);
  expect(actual,vector.name).toBe(expected[index]!);
  expect(actual,vector.name+" (fixture)").toBe(vector.held);
 });
});

test("a lock directory whose owner file is not written yet is a service that is starting: a second start is refused, and the same lock after the start timeout is reclaimed",async()=>{
 const{root,directory,lock}=workspace();
 mkdirSync(lock,{mode:0o700});
 await expect(start(root,directory)).rejects.toBeInstanceOf(ChangeJournalRunningErrorV1);
 const past=new Date(Date.now()-policy.startTimeoutMilliseconds*4);
 utimesSync(lock,past,past);
 const service=await start(root,directory);
 await service.stop("test");
});

test("an owner file that names process id 0 never keeps a lock beyond the start timeout",async()=>{
 const{root,directory,lock}=workspace();
 mkdirSync(lock,{mode:0o700});
 writeFileSync(join(lock,"owner.json"),JSON.stringify({pid:0,at:Date.now()-policy.startTimeoutMilliseconds*4}));
 const service=await start(root,directory);
 await service.stop("test");
});

const foreign=()=>{const child=spawn("sleep",["60"],{stdio:"ignore"});const read=readProcessStartV1(child.pid!);return{child,pid:child.pid!,startMs:typeof read==="number"?read:0};};
const gone=async(pid:number,startMs:number)=>{for(let attempt=0;attempt<150;attempt++){if(!processRecordAliveV1(pid,startMs))return true;await new Promise(resolve=>setTimeout(resolve,50));}return false;};
const quick={...policy,heartbeatMilliseconds:20};

test("a host that loses its lock to another owner closes at once with lock-lost and leaves the other owner's lock and heartbeat alone",async()=>{
 const{directory,lock}=workspace(),other=foreign();
 const host=await journal.runChangeJournalHostV1({directory,fence:".fence",exclude:{rooted:[],names:[]},watcherPolicy:{},createSupervisor:factory,pollMilliseconds:20,policy:quick});
 writeFileSync(join(lock,"owner.json"),JSON.stringify({pid:other.pid,startMs:other.startMs,at:Date.now()}));
 expect(await Promise.race([host.closed,new Promise<string>(resolve=>setTimeout(()=>resolve("still-running"),2000))])).toBe("lock-lost");
 expect(JSON.parse(readFileSync(join(lock,"owner.json"),"utf8")).pid).toBe(other.pid);
 other.child.kill();
});

test("a service that loses its lock to another owner closes at once with lock-lost and does not publish over the other owner's state",async()=>{
 const{root,directory,lock}=workspace(),other=foreign();
 const service=await journal.runChangeJournalServiceV1({root,directory,fence:".fence",exclude:{rooted:[],names:[]},watcherPolicy:{},createSupervisor:factory,residentBytes:()=>0,policy:quick});
 writeFileSync(join(lock,"owner.json"),JSON.stringify({pid:other.pid,startMs:other.startMs,at:Date.now()}));
 const state=readFileSync(join(directory,CHANGE_JOURNAL_FILES_V1.state),"utf8");
 expect(await Promise.race([service.closed,new Promise<string>(resolve=>setTimeout(()=>resolve("still-running"),2000))])).toBe("lock-lost");
 expect(readFileSync(join(directory,CHANGE_JOURNAL_FILES_V1.state),"utf8")).toBe(state);
 expect(JSON.parse(readFileSync(join(lock,"owner.json"),"utf8")).pid).toBe(other.pid);
 other.child.kill();
});

test("a takeover in progress by another process refuses every second taker even when the lock looks stale",()=>{
 const{directory,lock}=workspace();
 mkdirSync(lock,{mode:0o700});
 writeFileSync(join(lock,"owner.json"),JSON.stringify({pid:0,at:Date.now()-policy.startTimeoutMilliseconds*4}));
 mkdirSync(lock+".takeover",{mode:0o700});
 expect(()=>journal.takeChangeLockV1(directory,policy,Date.now())).toThrow(ChangeJournalRunningErrorV1);
 const past=new Date(Date.now()-policy.startTimeoutMilliseconds*4);
 utimesSync(lock+".takeover",past,past);
 journal.takeChangeLockV1(directory,policy,Date.now());
 expect(JSON.parse(readFileSync(join(lock,"owner.json"),"utf8")).pid).toBe(process.pid);
 expect(existsSync(lock+".takeover")).toBe(false);
});

test("taking over the lock of a live owner whose heartbeat is stale ends that owner, so two live owners never coexist",async()=>{
 const{directory,lock}=workspace(),stale=foreign();
 expect(stale.startMs).toBeGreaterThan(0);
 mkdirSync(lock,{mode:0o700});
 writeFileSync(join(lock,"owner.json"),JSON.stringify({pid:stale.pid,startMs:stale.startMs,at:Date.now()-policy.startTimeoutMilliseconds*4}));
 journal.takeChangeLockV1(directory,policy,Date.now());
 expect(await gone(stale.pid,stale.startMs)).toBe(true);
 expect(JSON.parse(readFileSync(join(lock,"owner.json"),"utf8")).pid).toBe(process.pid);
});

test("only the owner of a lock releases it",()=>{
 const{directory,lock}=workspace();
 mkdirSync(lock,{mode:0o700});
 writeFileSync(join(lock,"owner.json"),JSON.stringify({pid:process.pid+1,startMs:1,at:Date.now()}));
 expect(journal.changeLockOwnedV1(directory)).toBe(false);
 journal.releaseChangeLockV1(directory);
 expect(existsSync(lock)).toBe(true);
 rmSync(lock,{recursive:true});
 journal.takeChangeLockV1(directory,policy,Date.now());
 expect(journal.changeLockOwnedV1(directory)).toBe(true);
 journal.releaseChangeLockV1(directory);
 expect(existsSync(lock)).toBe(false);
});
