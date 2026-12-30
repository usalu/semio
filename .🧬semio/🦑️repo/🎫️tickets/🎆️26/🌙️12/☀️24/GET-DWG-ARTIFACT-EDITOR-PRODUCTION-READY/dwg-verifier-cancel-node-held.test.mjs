import test from "node:test";
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {mkdir,mkdtemp,readFile,rm,stat} from "node:fs/promises";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
import {parsePatch,applyPatch,reversePatch} from "diff";
function heldVersion(source,entry){const next=applyPatch(source,entry);if(next!==false)return next;assert.notEqual(applyPatch(source,reversePatch(entry)),false,"unrecognized source drift");return source;}
function priorVersion(source,entry){if(applyPatch(source,entry)!==false)return source;const previous=applyPatch(source,reversePatch(entry));assert.notEqual(previous,false,"unrecognized source drift");return previous;}

test("held verifier cancellation joins actual repo child before rejection",async()=>{
 const ticket=dirname(fileURLToPath(import.meta.url)),patches=parsePatch(await readFile(join(ticket,"dwg-verifier-cancel-held.patch"),"utf8"));
 const entry=patches.find(p=>p.oldFileName.endsWith("/verify-dwg-origin.mjs"));
 assert.ok(entry);
 const original=await readFile(join(ticket,"verify-dwg-origin.mjs"),"utf8"),patched=heldVersion(original,entry);
 assert.notEqual(patched,false);
 const start=patched.indexOf("  const runRepo = args =>"),end=patched.indexOf("  await verifyDwgFixtures",start);
 assert.ok(start>=0&&end>start);
 const fragment=patched.slice(start,end).replace("  const runRepo = ","return ");
 let child,closed=false;
 const tracked=(...args)=>{child=spawn(...args);child.once("close",()=>{closed=true});return child;};
 const stop=new AbortController(),runRepo=new Function("spawn","env","stop",fragment)(tracked,process.env,stop);
 const generated=join(ticket,"🗑️generated");await mkdir(generated,{recursive:true});
 const dir=await mkdtemp(join(generated,"cancel-held-")),marker=join(dir,"ready");
 const program="require('node:fs').writeFileSync("+JSON.stringify(marker)+",'ready');setInterval(()=>{},1000)";
 try {
  const running=runRepo(["tools","exec","--light","node","--","-e",program]);running.catch(()=>{});
  const deadline=Date.now()+5000;
  while(!await stat(marker).then(()=>true,()=>false)){if(Date.now()>deadline)throw Error("child did not start");await delay(20);}
  stop.abort();
  let error;try{await running}catch(e){error=e}
  assert.equal(error?.name,"AbortError");assert.equal(closed,true);
 } finally {if(child&&!closed)child.kill("SIGKILL");await rm(dir,{recursive:true,force:true});}
},{timeout:12000});

test("held verifier preserves successful and failed exit semantics",async()=>{
 const ticket=dirname(fileURLToPath(import.meta.url)),entry=parsePatch(await readFile(join(ticket,"dwg-verifier-cancel-held.patch"),"utf8")).find(p=>p.oldFileName.endsWith("/verify-dwg-origin.mjs"));
 const original=await readFile(join(ticket,"verify-dwg-origin.mjs"),"utf8"),patched=heldVersion(original,entry),start=patched.indexOf("  const runRepo = args =>"),end=patched.indexOf("  await verifyDwgFixtures",start);
 const runRepo=new Function("spawn","env","stop",patched.slice(start,end).replace("  const runRepo = ","return "))(spawn,process.env,new AbortController());
 await runRepo(["tools","exec","--light","node","--","-e","process.exitCode=0"]);
 await assert.rejects(runRepo(["tools","exec","--light","node","--","-e","process.exitCode=7"]),/repo ended with/);
},{timeout:12000});

test("prior verifier rejects before its actual repo child closes",async()=>{
 const ticket=dirname(fileURLToPath(import.meta.url)),entry=parsePatch(await readFile(join(ticket,"dwg-verifier-cancel-held.patch"),"utf8")).find(p=>p.oldFileName.endsWith("/verify-dwg-origin.mjs")),source=priorVersion(await readFile(join(ticket,"verify-dwg-origin.mjs"),"utf8"),entry),start=source.indexOf("  const runRepo = args =>"),end=source.indexOf("  await verifyDwgFixtures",start);
 let child,closed=false,joined;const tracked=(...args)=>{child=spawn(...args);joined=new Promise(resolve=>child.once("close",()=>{closed=true;resolve()}));return child;};
 const stop=new AbortController(),runRepo=new Function("spawn","env","stop",source.slice(start,end).replace("  const runRepo = ","return "))(tracked,process.env,stop),generated=join(ticket,"🗑️generated");await mkdir(generated,{recursive:true});const dir=await mkdtemp(join(generated,"cancel-live-")),marker=join(dir,"ready");
 try{const running=runRepo(["tools","exec","--light","node","--","-e","require('node:fs').writeFileSync("+JSON.stringify(marker)+",'ready');setInterval(()=>{},1000)"]);running.catch(()=>{});const deadline=Date.now()+5000;while(!await stat(marker).then(()=>true,()=>false)){if(Date.now()>deadline)throw Error("child did not start");await delay(20);}stop.abort();let failure;try{await running}catch(error){failure=error;}assert.equal(failure?.name,"AbortError");assert.equal(closed,false);await joined;
 }finally{if(child&&!closed)child.kill("SIGKILL");if(joined)await joined;await rm(dir,{recursive:true,force:true});}
},{timeout:12000});

test("held verifier joins a real ENOENT and preserves its exact spawn error",async()=>{
 const ticket=dirname(fileURLToPath(import.meta.url)),entry=parsePatch(await readFile(join(ticket,"dwg-verifier-cancel-held.patch"),"utf8")).find(p=>p.oldFileName.endsWith("/verify-dwg-origin.mjs"));
 const original=await readFile(join(ticket,"verify-dwg-origin.mjs"),"utf8"),patched=heldVersion(original,entry),start=patched.indexOf("  const runRepo = args =>"),end=patched.indexOf("  await verifyDwgFixtures",start);
 let closed=false,emitted;const tracked=(_command,args,options)=>{const child=spawn("semio-nonexistent-executable-72c108",args,options);child.once("error",error=>{emitted=error});child.once("close",()=>{closed=true});return child;};
 const runRepo=new Function("spawn","env","stop",patched.slice(start,end).replace("  const runRepo = ","return "))(tracked,process.env,new AbortController());
 let caught;try{await runRepo([])}catch(error){caught=error;}assert.equal(caught,emitted);assert.equal(caught?.code,"ENOENT");assert.equal(closed,true);
},{timeout:12000});

test("held verifier joins pre-aborted spawn and preserves its exact AbortError",async()=>{
 const ticket=dirname(fileURLToPath(import.meta.url)),entry=parsePatch(await readFile(join(ticket,"dwg-verifier-cancel-held.patch"),"utf8")).find(p=>p.oldFileName.endsWith("/verify-dwg-origin.mjs"));
 const original=await readFile(join(ticket,"verify-dwg-origin.mjs"),"utf8"),patched=heldVersion(original,entry),start=patched.indexOf("  const runRepo = args =>"),end=patched.indexOf("  await verifyDwgFixtures",start);
 let closed=false,emitted;const tracked=(...args)=>{const child=spawn(...args);child.once("error",error=>{emitted=error});child.once("close",()=>{closed=true});return child;};
 const stop=new AbortController();stop.abort(Error("pre-aborted"));const runRepo=new Function("spawn","env","stop",patched.slice(start,end).replace("  const runRepo = ","return "))(tracked,process.env,stop);
 let caught;try{await runRepo(["tools","exec","--light","node","--","-e","process.exitCode=0"])}catch(error){caught=error;}assert.equal(caught,emitted);assert.equal(caught?.name,"AbortError");assert.equal(closed,true);
},{timeout:12000});
