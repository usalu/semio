import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream, openSync, closeSync, writeSync } from "node:fs";
import { lstat, mkdir, readFile, readdir, realpath, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { spawn } from "node:child_process";
import { StringDecoder } from "node:string_decoder";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
async function hashFile(path) {const hash=createHash("sha256");for await(const chunk of createReadStream(path))hash.update(chunk);return hash.digest("hex");}
const idPattern = "[0-9]{8}T[0-9]{9}Z-[1-9][0-9]{0,9}-[a-z0-9]{6}";
const startPattern = new RegExp("^Run ("+idPattern+"): output and log are kept on this machine in ");
const endPattern = new RegExp("^Run ("+idPattern+") ended with exit code ([0-9]+):");
const publishedPattern = /^Static site ([0-9a-f]{16}): ([0-9]+) files, ([0-9]+) bytes in (.+)$/u;
const inside = (parent, child) => {const r=relative(parent,child);return r!==""&&r!==".."&&!r.startsWith(".."+(process.platform==="win32"?"\\":"/"))&&!isAbsolute(r);};
export const observerStartLine = (request,requestSha256,site) => "[jack-site-observer-start] "+JSON.stringify({request,requestSha256,site});
export function observeLine(line,starts,ends,publications) {
  const a=startPattern.exec(line),b=endPattern.exec(line),c=publishedPattern.exec(line);
  if(a)starts.push(a[1]);if(b)ends.push({id:b[1],code:Number(b[2])});
  if(c)publications.push({site:c[1],files:Number(c[2]),bytes:Number(c[3]),out:c[4]});
}
export function parseLog(text) {
  const starts=[],ends=[],publications=[];
  for(const line of text.split("\n"))observeLine(line.replace(/\r$/,""),starts,ends,publications);
  return {starts,ends,publications};
}
export const cli = (site,memory,snapshot) => {
  assert.match(snapshot,/^[a-f0-9]{64}$/u,"full checkout snapshot digest required");
  const inner=["repo","dev","browser-site","trinity-jack","release","--component-source="+snapshot,"--site-output="+site];
  return {inner,outer:["capacity","run","--memory="+memory,"--cpu=1","--language=en","--",...inner]};
};
export function truncatedCommand(args) {
  let bytes=Buffer.from("repo "+args.join(" ")).subarray(0,200);
  while (true) {try{return new TextDecoder("utf-8",{fatal:true}).decode(bytes);}catch{bytes=bytes.subarray(0,-1);}}
}
export function outerRun(starts,ends) {
  assert(starts.length>0,"outer Repo run start missing");
  assert.equal(new Set(starts).size,starts.length,"duplicate Repo run start");
  assert.equal(ends.length,starts.length,"unpaired Repo run reference");
  assert.equal(new Set(ends.map(row=>row.id)).size,ends.length,"duplicate Repo run finish");
  assert(ends.every(row=>starts.includes(row.id)),"unpaired Repo run finish");
  const id=starts[0],end=ends.find(row=>row.id===id);
  assert(end,"outer Repo run finish missing");
  return {id,end};
}
export function checkEvidence(e) {
  const expected=cli(e.site,e.memoryMiB,e.sourceSnapshotDigest);
  assert.match(e.sourceSnapshotDigest,/^[a-f0-9]{64}$/u,"full checkout snapshot digest required");
  assert.equal(e.sourceSnapshotDigest,e.expectedSourceSnapshotDigest,"observed checkout snapshot differs");
  assert.deepEqual(e.innerArgv,expected.inner,"inner argv differs");
  assert.deepEqual(e.outerArgv,["repo",...expected.outer],"outer argv differs");
  assert.equal(e.cwd,e.expectedRoot,"cwd differs");
  assert.equal(e.terminalWritten,true,"terminal record is missing");
  assert.equal(e.exitCode,0,"producer failed");
  assert.equal(e.signal,null,"producer was signalled");
  assert.equal(e.interrupted,false,"observer interrupted");
  const outer=outerRun(e.starts,e.ends);
  assert.equal(outer.end.code,0,"outer run finish reported failure");
  assert.equal(e.record.id,outer.id,"run record differs");
  assert.equal(e.record.state,"finished","run record is not terminal success");
  assert.equal(e.record.exitCode,0,"run record failed");
  assert(Number.isSafeInteger(e.record.startedAtMs)&&Number.isSafeInteger(e.record.finishedAtMs)&&e.record.finishedAtMs>=e.record.startedAtMs,"run times invalid");
  assert(Number.isSafeInteger(e.launchedAt)&&Number.isSafeInteger(e.observedAt)&&e.record.startedAtMs>=e.launchedAt-1000&&e.record.finishedAtMs<=e.observedAt,"run timing differs");
  assert.equal(e.record.command,truncatedCommand(expected.outer),"run command differs");
  assert.equal(e.publications.length,1,"expected one publication");
  const p=e.publications[0],m=e.manifest;
  assert.equal(p.site,m.site,"site identity differs");
  assert.equal(p.files,m.files.length,"site file count differs");
  assert.equal(p.bytes,m.bytes,"site bytes differ");
  assert.equal(resolve(e.expectedRoot,p.out),e.site,"publication destination differs");
  assert.equal(e.manifestBefore,e.manifestAfter,"manifest changed during verification");
  assert.equal(e.inventoryVerified,true,"site inventory not verified");
  return {runId:outer.id,siteId:m.site};
}
async function capture(command,args,options={}) {
  const child=spawn(command,args,{cwd:options.cwd??root,env:options.env??process.env,stdio:["ignore","pipe","pipe"]});
  let out="",err="",interrupted=false;
  const stop=()=>{interrupted=true;child.kill();};process.once("SIGINT",stop);process.once("SIGTERM",stop);
  for(const [stream,name] of [[child.stdout,"out"],[child.stderr,"err"]]) stream.on("data",chunk=>{
    if(name==="out")out+=chunk.toString();else err+=chunk.toString();
    if(out.length+err.length>1024*1024)child.kill();
  });
  let result;try{result=await new Promise((ok,bad)=>{child.once("error",bad);child.once("close",(code,signal)=>ok({code,signal}));});}
  finally{process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);}
  assert.equal(interrupted,false,"verification interrupted");
  assert.equal(result.code,0,command+" failed: "+err.slice(-2000));assert.equal(result.signal,null);
  assert(out.length+err.length<=1024*1024,"verification output too large");
  return out;
}
export async function verifyInventory(site) {
  const info=await lstat(site);assert(info.isDirectory()&&!info.isSymbolicLink(),"site root is not a physical directory");assert.equal(await realpath(site),site,"site root changed");
  const name="semio-site.json",manifestBytes=await readFile(join(site,name)),manifest=JSON.parse(manifestBytes);
  assert.equal(manifest.version,1);assert.match(manifest.site,/^[a-f0-9]{16}$/);
  assert(Array.isArray(manifest.files)&&Number.isSafeInteger(manifest.bytes)&&manifest.bytes>=0);
  const expected=new Map();
  for(const row of manifest.files){
    assert(typeof row.path==="string"&&row.path.length>0&&row.path.split("/").every(p=>p&&p!=="."&&p!==".."&&!p.includes("\\")&&!p.includes(":")));
    assert(!expected.has(row.path)&&row.path!==name);assert(Number.isSafeInteger(row.bytes)&&row.bytes>=0);assert.match(row.sha256,/^[a-f0-9]{64}$/);
    assert(join(site,row.path).length<=256,"site path too long");expected.set(row.path,row);
  }
  assert.equal([...expected.values()].reduce((n,r)=>n+r.bytes,0),manifest.bytes);
  const seen=new Set();
  async function visit(dir,prefix="") {
    for(const entry of await readdir(dir,{withFileTypes:true})){
      const path=prefix?prefix+"/"+entry.name:entry.name,full=join(dir,entry.name);
      if(!prefix&&entry.name===name){assert(entry.isFile());continue;}
      if(entry.isDirectory())await visit(full,path);
      else {
        assert(entry.isFile()&&expected.has(path),"unexpected site file: "+path);
        const row=expected.get(path),h=createHash("sha256");let bytes=0;
        for await(const chunk of createReadStream(full)){h.update(chunk);bytes+=chunk.length;}
        assert.equal(bytes,row.bytes,path);assert.equal(h.digest("hex"),row.sha256,path);seen.add(path);
        if(seen.size===1||seen.size%25===0||seen.size===expected.size)console.log("Verified site files",seen.size,"/",expected.size);
      }
    }
  }
  await visit(site);assert.equal(seen.size,expected.size,"site inventory incomplete");
  return {manifest,sha:digest(manifestBytes)};
}
async function run(requestPath) {
  assert.equal(await realpath(process.cwd()),await realpath(root),"launch from repository root");
  assert.notEqual(process.env.SEMIO_HOST_CAPACITY?.toLowerCase(),"off","capacity admission must remain enabled");
  const requestReal=await realpath(requestPath),ticketReal=await realpath(ticket);
  assert(inside(ticketReal,requestReal)&&requestReal.endsWith(".json"),"request must be a ticket JSON file");
  const requestBytes=await readFile(requestReal), requestHash=digest(requestBytes), request=JSON.parse(requestBytes);
  assert.deepEqual(Object.keys(request).sort(),["memoryMiB","reason","siteName","sourceSnapshotDigest","version"]);
  assert.equal(request.version,1);assert(Number.isSafeInteger(request.memoryMiB)&&request.memoryMiB>0&&request.memoryMiB<=65536);
  assert(typeof request.reason==="string"&&request.reason.trim().length>=20,"document the reservation decision");
  assert.match(request.siteName,/^[a-z][a-z0-9-]{0,15}$/);
  assert.match(request.sourceSnapshotDigest,/^[a-f0-9]{64}$/u);
  const generatedReal=await realpath(generated),site=join(generatedReal,request.siteName);
  assert(inside(generatedReal,site));assert.equal((await lstat(site).catch(e=>{if(e.code==="ENOENT")return null;throw e;})),null,"site destination already exists");
  console.log(observerStartLine(requestReal,requestHash,site));
  const paths={log:join(generatedReal,request.siteName+"-observer.log"),terminal:join(generatedReal,request.siteName+"-terminal.json"),receipt:join(generatedReal,request.siteName+"-observer.json")};
  for(const p of [site,...Object.values(paths)])assert(p.length<=256,"observer path too long");
  for(const p of [paths.terminal,paths.receipt])assert.equal(await lstat(p).catch(e=>{if(e.code==="ENOENT")return null;throw e;}),null,"observer output exists");
  const fd=openSync(paths.log,"wx",0o600),{inner,outer}=cli(site,request.memoryMiB,request.sourceSnapshotDigest);
  try { await mkdir(site); } catch(error) { closeSync(fd); throw error; }
  const env={...process.env,SEMIO_LANGUAGE:"en"};delete env.SEMIO_LOCAL_SITE_SOURCE_SNAPSHOT;delete env.SEMIO_RUN_ID;delete env.SEMIO_RUN_DIRECTORY;let interrupted=false,bytes=0,streamError=null;
  const starts=[],ends=[],publications=[];
  const launchedAt=Date.now();
  const child=spawn("repo",outer,{cwd:root,env,stdio:["ignore","pipe","pipe"]});
  const stop=()=>{interrupted=true;child.kill();};process.once("SIGINT",stop);process.once("SIGTERM",stop);
  function listen(stream,forward){
    const decoder=new StringDecoder("utf8");let pending="";
    const accept=line=>{
      observeLine(line,starts,ends,publications);
    };
    stream.on("data",chunk=>{
      try{
        bytes+=chunk.length;if(bytes>256*1024*1024){streamError="observer log limit exceeded";child.kill();return;}
        for(let offset=0;offset<chunk.length;){const n=writeSync(fd,chunk,offset,chunk.length-offset);if(n<=0)throw Error("log write stalled");offset+=n;}forward.write(chunk);pending+=decoder.write(chunk);
        if(pending.length>1024*1024){streamError="observer line limit exceeded";child.kill();return;}
        let i;while((i=pending.indexOf("\n"))>=0){accept(pending.slice(0,i).replace(/\r$/,""));pending=pending.slice(i+1);}
      }catch(e){streamError=String(e);child.kill();}
    });
    stream.on("end",()=>{pending+=decoder.end();if(pending)accept(pending.replace(/\r$/,""));});
    stream.on("error",e=>{streamError=String(e);child.kill();});
  }
  listen(child.stdout,process.stdout);listen(child.stderr,process.stderr);
  let terminal;
  try {terminal=await new Promise((ok,bad)=>{child.once("error",bad);child.once("close",(exitCode,signal)=>ok({exitCode,signal}));});}
  finally {process.removeListener("SIGINT",stop);process.removeListener("SIGTERM",stop);closeSync(fd);}
  const observedAt=Date.now(),logSha256=await hashFile(paths.log);
  const terminalRecord={schema:"semio.jack.browser-site-observer-terminal/v1",cwd:root,innerArgv:inner,outerArgv:["repo",...outer],request:requestReal,requestSha256:requestHash,memoryMiB:request.memoryMiB,reason:request.reason,sourceSnapshotDigest:request.sourceSnapshotDigest,site,launchedAt,observedAt,...terminal,interrupted,streamError,starts,ends,publications,log:paths.log,logSha256};
  const terminalText=JSON.stringify(terminalRecord,null,2)+"\n";
  await writeFile(paths.terminal,terminalText,{flag:"wx",mode:0o600});
  assert.equal(digest(await readFile(requestReal)),requestHash,"reservation request changed");
  assert.equal(streamError,null,"output capture failed");assert.equal(terminal.exitCode,0,"producer failed");assert.equal(terminal.signal,null);assert(!interrupted);
  const outerRunReference=outerRun(starts,ends);
  const record=JSON.parse(await capture("repo",["run-record","show",outerRunReference.id,"--json"]));
  const before=await verifyInventory(site);
  const proved=await capture("repo",[join(ticket,"stage-pages.ts"),site,"--verify"]);
  assert(proved.includes("Proved site "+before.manifest.site+": "+before.manifest.files.length+" files, "+before.manifest.bytes+" bytes."),"independent verifier did not confirm site");
  const after=await verifyInventory(site);
  const evidence={...terminalRecord,expectedRoot:root,expectedSourceSnapshotDigest:request.sourceSnapshotDigest,terminalWritten:true,record,manifest:after.manifest,manifestBefore:before.sha,manifestAfter:after.sha,inventoryVerified:true};
  const verified=checkEvidence(evidence);
  const terminalBytes=await readFile(paths.terminal);assert.equal(digest(terminalBytes),digest(terminalText),"terminal record changed");
  assert.equal(digest(await readFile(requestReal)),requestHash,"reservation request changed");
  assert.equal(await hashFile(paths.log),logSha256,"log changed");
  const receipt={schema:"semio.jack.browser-site-observer/v1",...verified,cwd:root,innerArgv:inner,outerArgv:["repo",...outer],site,memoryMiB:request.memoryMiB,reason:request.reason,sourceSnapshotDigest:terminalRecord.sourceSnapshotDigest,request:requestReal,requestSha256:terminalRecord.requestSha256,terminal:paths.terminal,terminalSha256:digest(terminalBytes),log:paths.log,logSha256,manifestSha256:after.sha,repoRecord:record,verification:"stage-pages and full inventory",observedAt};
  await writeFile(paths.receipt,JSON.stringify(receipt,null,2)+"\n",{flag:"wx",mode:0o600});
  console.log(JSON.stringify({receipt:paths.receipt,...verified}));
}
if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
  assert.deepEqual(process.argv.slice(2,3),["--run"],"usage: repo tools exec node -- <observer.mjs> --run <request.json>");
  assert.equal(process.argv.length,4);await run(resolve(process.argv[3]));
}
