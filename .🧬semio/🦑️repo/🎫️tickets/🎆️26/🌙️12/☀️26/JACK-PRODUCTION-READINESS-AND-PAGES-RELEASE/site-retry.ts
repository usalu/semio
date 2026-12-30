import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFile} from "node:fs/promises";
import {cli,outerRun,parseLog,truncatedCommand,observerStartLine} from "./browser-site-observer.mjs";

const sha=(data:Uint8Array|string)=>createHash("sha256").update(data).digest("hex");
type Run=Readonly<{id:string;command:string;state:string;exitCode:number;startedAtMs:number;finishedAtMs:number}>;
/** 🔏 Requires a fully observed unsuccessful native site attempt before another build may be considered. */
export function proveFailedSiteV1(input:Readonly<{terminal:any;request:Uint8Array;log:string;records:readonly Run[];root:string;site:string;expectedDigest:string;requestPath:string;logPath:string}>){
 const t=input.terminal,r=JSON.parse(new TextDecoder().decode(input.request));
 assert.equal(t.schema,"semio.jack.browser-site-observer-terminal/v1");
 assert.deepEqual(Object.keys(r).sort(),["version","siteName","memoryMiB","reason","sourceSnapshotDigest"].sort());assert.equal(r.version,1);assert.match(r.siteName,/^[a-z][a-z0-9-]{0,15}$/u);assert(Number.isSafeInteger(r.memoryMiB)&&r.memoryMiB>0&&r.memoryMiB<=65536);assert(typeof r.reason==="string"&&r.reason.trim().length>=20);
 assert.equal(r.sourceSnapshotDigest,input.expectedDigest);assert.match(input.expectedDigest,/^[a-f0-9]{64}$/u);
 const expected=cli(input.site,r.memoryMiB,r.sourceSnapshotDigest);
 assert.equal(t.cwd,input.root);assert.equal(t.site,input.site);assert.equal(t.request,input.requestPath);assert.equal(t.requestSha256,sha(input.request));assert.equal(t.log,input.logPath);assert.equal(t.logSha256,sha(input.log));
 assert.equal(t.memoryMiB,r.memoryMiB);assert.equal(t.reason,r.reason);assert.equal(t.sourceSnapshotDigest,input.expectedDigest);
 assert.deepEqual(t.innerArgv,expected.inner);assert.deepEqual(t.outerArgv,["repo",...expected.outer]);
 assert(Number.isSafeInteger(t.exitCode)&&t.exitCode>0);assert.equal(t.signal,null);assert.equal(t.interrupted,false);assert.equal(t.streamError,null);
 assert(Number.isSafeInteger(t.launchedAt)&&Number.isSafeInteger(t.observedAt)&&t.launchedAt<=t.observedAt);
 const parsed=parseLog(input.log);assert.deepEqual(t.starts,parsed.starts);assert.deepEqual(t.ends,parsed.ends);assert.deepEqual(t.publications,parsed.publications);
 const outer=outerRun(t.starts,t.ends);assert.equal(outer.end.code,t.exitCode);
 const records=new Map(input.records.map(row=>[row.id,row]));assert.equal(records.size,input.records.length);assert.equal(records.size,t.starts.length);
 for(const end of t.ends){const row=records.get(end.id);assert(row,"Missing terminal child");assert(["finished","failed","cancelled"].includes(row.state));assert.equal(row.exitCode,end.code);assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs);assert(row.startedAtMs>=t.launchedAt-1000&&row.finishedAtMs<=t.observedAt)}
 assert.equal(records.get(outer.id)!.command,truncatedCommand(expected.outer));
 return Object.freeze({runId:outer.id,sourceSnapshotDigest:input.expectedDigest,requestSha256:t.requestSha256,logSha256:t.logSha256});
}
/** 🔎 Binds a completed observer supervisor and its native child to one failed watcher. */
export function proveObservedSupervisorV1(input:Readonly<{watcher:Run;watcherLog:string;records:readonly Run[];observerLog:string;native:Run;observerCommand:string;receiptPath:string;requestPath:string;requestSha256:string;site:string;siteId:string}>){
 const {watcher,watcherLog,records,observerLog,native,observerCommand,receiptPath,requestPath,requestSha256,site,siteId}=input;
 assert(["failed","cancelled"].includes(watcher.state)&&Number.isSafeInteger(watcher.exitCode)&&watcher.exitCode!==0);
 assert(Number.isSafeInteger(watcher.startedAtMs)&&Number.isSafeInteger(watcher.finishedAtMs)&&watcher.startedAtMs<=watcher.finishedAtMs);
 const parsed=parseLog(watcherLog),byId=new Map(records.map(row=>[row.id,row]));assert.equal(byId.size,records.length);assert.equal(new Set(parsed.starts).size,parsed.starts.length);assert.equal(byId.size,parsed.starts.length);for(const id of parsed.starts)assert(byId.has(id));
 const matches=records.filter(row=>row.command===observerCommand);assert.equal(matches.length,1,"Expected one observer supervisor");const supervisor=matches[0]!;
 for(const row of [supervisor,native]){assert.equal(row.state,"finished");assert.equal(row.exitCode,0);assert(Number.isSafeInteger(row.startedAtMs)&&Number.isSafeInteger(row.finishedAtMs)&&row.startedAtMs<=row.finishedAtMs)}
 assert.notEqual(supervisor.id,native.id);assert.deepEqual(byId.get(native.id),native);assert(supervisor.startedAtMs>=watcher.startedAtMs&&supervisor.finishedAtMs<=watcher.finishedAtMs);assert(native.startedAtMs>=supervisor.startedAtMs&&native.finishedAtMs<=supervisor.finishedAtMs);
 const lines=watcherLog.split(/\r?\n/u);const index=(prefix:string)=>lines.map((line,i)=>line.startsWith(prefix)?i:-1).filter(i=>i>=0);const a=index("Run "+supervisor.id+": output and log "),b=index("Run "+supervisor.id+" ended with exit code 0:"),c=index("Run "+native.id+": output and log "),d=index("Run "+native.id+" ended with exit code 0:");for(const list of [a,b,c,d])assert.equal(list.length,1);assert(a[0]!<c[0]!&&c[0]!<d[0]!&&d[0]!<b[0]!);
 const marker=observerStartLine(requestPath,requestSha256,site);for(const text of [watcherLog,observerLog])assert.deepEqual(text.split(/\r?\n/u).filter(line=>line.startsWith("[jack-site-observer-start] ")),[marker]);const mark=lines.indexOf(marker);assert(a[0]!<mark&&mark<c[0]!);const ownLines=observerLog.split(/\r?\n/u);assert(ownLines.indexOf(marker)<ownLines.findIndex(line=>line.startsWith("Run "+native.id+": output and log ")));
 const own=parseLog(observerLog);assert.equal(own.starts.filter((id:string)=>id===native.id).length,1);assert.deepEqual(own.ends.filter((row:{id:string})=>row.id===native.id),[{id:native.id,code:0}]);assert.deepEqual(observerLog.split(/\r?\n/u).filter(line=>line.startsWith("{\"receipt\":")),[JSON.stringify({receipt:receiptPath,runId:native.id,siteId})]);
 return supervisor;
}
type Ports=Readonly<{verifyComplete:()=>Promise<void>;verifyFailed:()=>Promise<void>;reserveFresh:()=>Promise<void>;fresh:()=>Promise<void>;promotionReady:()=>Promise<void>;promote:()=>Promise<void>;verifyPages:()=>Promise<void>}>;
/** 🚦 Reuses a verified handoff or builds only after the previous attempt is proved terminal. */
export async function resumeSiteDeliveryV1(state:"complete"|"failed",ports:Ports){
 if(state==="complete")await ports.verifyComplete();else{await ports.verifyFailed();await ports.reserveFresh();await ports.verifyFailed();await ports.fresh()}
 await ports.promotionReady();await ports.promote();await ports.verifyPages();
}

/** 🪪 Reserves one retry generation without replacing any previous owner. */
export async function reserveSiteRetryV1(path:string,value:Readonly<Record<string,unknown>>,signal?:AbortSignal){assert(path.length<=256);signal?.throwIfAborted();await writeFile(path,JSON.stringify(value)+"\n",{flag:"wx",mode:0o600,...signal?{signal}:{}})}
