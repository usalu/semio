/** 💥️ Interrupts the actual Pages transaction owner on isolated synthetic sites. */
import {strict as assert} from "node:assert";
import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {sha256} from "@noble/hashes/sha2.js";
import law from "./pages-transaction-crash.fixture.json" with {type:"json"};
const generated=resolve(import.meta.dir,"../🗑️generated");mkdirSync(generated,{recursive:true});
const work=mkdtempSync(join(generated,"pages-crash-"));
const transactionRoot=resolve(import.meta.dir,"../../../../🌙️12/☀️29/BEM/🗑️generated/p");
const write=(base:string,name:string,value:string)=>{const p=join(base,name);mkdirSync(dirname(p),{recursive:true});writeFileSync(p,value);};
const digest=(base:string):Record<string,string>=>{const walk=(dir:string):string[]=>readdirSync(dir,{withFileTypes:true}).flatMap(e=>e.isDirectory()?walk(join(dir,e.name)):[join(dir,e.name)]);return Object.fromEntries(walk(base).sort().map(p=>[relative(base,p),Buffer.from(sha256(readFileSync(p))).toString("hex")]));};
const child=(...args:string[])=>spawn(process.execPath,[join(import.meta.dir,"pages-transaction-crash-child.ts"),...args],{stdio:["ignore","pipe","pipe"]});
const output=(p:ReturnType<typeof child>,marker:string)=>new Promise<void>((done,fail)=>{let text="",errors="";const timer=setTimeout(()=>fail(Error("timeout "+marker+" "+text+errors)),15000);p.stdout!.on("data",b=>{text+=String(b);if(text.includes(marker)){clearTimeout(timer);done();}});p.stderr!.on("data",b=>errors+=String(b));p.on("exit",code=>{if(!text.includes(marker)){clearTimeout(timer);fail(Error("early exit "+code+" "+errors));}});});
const exit=(p:ReturnType<typeof child>)=>new Promise<{code:number|null;signal:NodeJS.Signals|null;err:string}>(done=>{let err="";p.stderr!.on("data",b=>err+=String(b));p.on("exit",(code,signal)=>done({code,signal,err}));});
const create=(name:string)=>{const dir=join(work,name),site=join(dir,"site"),candidate=join(dir,"candidate"),other=join(dir,"other");for(const f of law.files){write(site,f,"old-"+f);write(candidate,f,"new-"+f);write(other,f,"other-"+f);}for(const t of law.trees){write(candidate,t+"/asset.txt","new-"+t);write(other,t+"/asset.txt","other-"+t);}write(site,"old-tree/asset.txt","retained");write(site,".git/config","private history");return {site,candidate,other};};
try {
 for(const point of [...law.points.flatMap(p=>law.edges.map(e=>e+":"+p)),"before:commit","after:commit"]){
  const {site,candidate,other}=create(point.replaceAll(":","-")),before=digest(site),candidateBefore=digest(candidate),otherBefore=digest(other);
  const p=child("install",site,candidate,point),stopped=exit(p);await output(p,"CHECKPOINT "+point);p.kill("SIGKILL");assert.equal((await stopped).signal,"SIGKILL",point);
  const recovery=await exit(child("recover",site,other));assert.equal(recovery.code,0,point+" "+recovery.err);
  if(point==="after:commit"){for(const f of law.files)assert.equal(readFileSync(join(site,f),"utf8"),"new-"+f);for(const t of law.trees)assert.equal(readFileSync(join(site,t,"asset.txt"),"utf8"),"new-"+t);}else assert.deepEqual(digest(site),before,point);
  assert.deepEqual(digest(candidate),candidateBefore);assert.deepEqual(digest(other),otherBefore);assert.equal(readFileSync(join(site,".git/config"),"utf8"),"private history");
 }
 for(const point of [...law.points.slice().reverse().flatMap(p=>law.edges.map(e=>e+":restore:"+p)),"before:retire","after:retire"]){
  const {site,candidate,other}=create("recovery-"+point.replaceAll(":","-")),before=digest(site),first=child("install",site,candidate,"after:index.html"),one=exit(first);await output(first,"CHECKPOINT after:index.html");first.kill("SIGKILL");await one;
  const recovery=child("recover-hold",site,other,point),two=exit(recovery);await output(recovery,"CHECKPOINT "+point);recovery.kill("SIGKILL");assert.equal((await two).signal,"SIGKILL");const retry=await exit(child("recover",site,other));assert.equal(retry.code,0,point+" "+retry.err);assert.deepEqual(digest(site),before,point);
  const prefix="done-t-"+createHash("sha256").update(site).digest("base64url").slice(0,16)+"-";for(const entry of readdirSync(transactionRoot))if(entry.startsWith(prefix))rmSync(join(transactionRoot,entry),{recursive:true});
 }
 {
  const {site,candidate,other}=create("repeat-rollback-copy"),before=digest(site),file=law.rollbackCopy.file;
  const first=child("install",site,candidate,"after:"+file),stopped=exit(first);
  await output(first,"CHECKPOINT after:"+file);first.kill("SIGKILL");await stopped;
  const journal=join(transactionRoot,"t-"+createHash("sha256").update(site).digest("base64url").slice(0,16));
  for(let attempt=0;attempt<law.rollbackCopy.attempts;attempt++){
   const point="after:prepare-restore:"+file,recovery=child("recover-hold",site,other,point),exited=exit(recovery);
   await output(recovery,"CHECKPOINT "+point);recovery.kill("SIGKILL");await exited;
   const copies=readdirSync(journal).filter(entry=>entry.startsWith("restore-"));
   assert.equal(copies.length,1,"interrupted rollback keeps a single copy");
   assert.equal(readFileSync(join(journal,copies[0]!),"utf8"),"old-"+file);
   if(attempt===1)write(journal,copies[0]!,"interrupted copy");
  }
  const done=await exit(child("recover",site,other));assert.equal(done.code,0,done.err);assert.deepEqual(digest(site),before);
 }
 {
  const {site,candidate,other}=create("stale-preparation"),before=digest(site),first=child("install",site,candidate,"after:prepare-owner"),stopped=exit(first);await output(first,"CHECKPOINT after:prepare-owner");first.kill("SIGKILL");await stopped;const retry=await exit(child("recover",site,other));assert.equal(retry.code,0,retry.err);assert.deepEqual(digest(site),before);
  const prep=join(transactionRoot,"p-"+createHash("sha256").update(site).digest("base64url").slice(0,16));mkdirSync(prep);writeFileSync(join(prep,"foreign"),"leave me");const refused=await exit(child("recover",site,other));assert.notEqual(refused.code,0);assert.equal(readFileSync(join(prep,"foreign"),"utf8"),"leave me");assert.deepEqual(digest(site),before);rmSync(prep,{recursive:true});
 }
 {
  const {site,candidate,other}=create("second-candidate"),first=child("install",site,candidate,"after:release.json"),stopped=exit(first);await output(first,"CHECKPOINT after:release.json");first.kill("SIGKILL");await stopped;
  const next=await exit(child("install",site,other,"never"));assert.equal(next.code,0,next.err);for(const f of law.files)assert.equal(readFileSync(join(site,f),"utf8"),"other-"+f);for(const t of law.trees)assert.equal(readFileSync(join(site,t,"asset.txt"),"utf8"),"other-"+t);assert.equal(readFileSync(join(site,".git/config"),"utf8"),"private history");
 }
 for(const change of ["backup","foreign"]){
  const {site,candidate,other}=create("tamper-"+change),p=child("install",site,candidate,"after:storage-worker.js"),stopped=exit(p);await output(p,"CHECKPOINT after:storage-worker.js");p.kill("SIGKILL");await stopped;
  const journal=join(transactionRoot,"t-"+createHash("sha256").update(site).digest("base64url").slice(0,16));
  if(change==="backup")write(journal,"old/f0","changed backup");else write(site,"storage-worker.js","foreign bytes");
  const before=digest(site),res=await exit(child("recover",site,other));assert.notEqual(res.code,0,change);assert.deepEqual(digest(site),before,change);assert.ok(readFileSync(join(journal,"journal.json")),change);rmSync(journal,{recursive:true});
 }
 {
  const site=join(work,"deep-"+"s".repeat(55)),candidate=join(work,"c"),longName="n".repeat(70);
  for(const f of law.files){write(site,f,"old-"+f);write(candidate,f,"new-"+f);}for(const t of law.trees)write(candidate,t+"/"+longName,"deep");write(site,".git/config","private history");
  assert.ok(join(candidate,"tree-a",longName).length<=256);assert.ok(join(site,"tree-a",longName).length>256);
  const before=digest(site),res=await exit(child("install",site,candidate,"never"));assert.notEqual(res.code,0);assert.match(res.err,/path exceeds 256 characters/u);assert.deepEqual(digest(site),before);
 }
 const {site,candidate}=create("contention");const holder=child("hold",site,candidate),ended=exit(holder);await output(holder,"HELD");const contender=child("hold",site,candidate);let seen=false;contender.stdout!.on("data",b=>{if(String(b).includes("HELD"))seen=true;});await new Promise(done=>setTimeout(done,500));assert.equal(seen,false,"same canonical site must not enter concurrently");holder.kill("SIGKILL");await ended;await output(contender,"HELD");const done=exit(contender);contender.kill("SIGKILL");await done;
 console.log("PASS isolated crash recovery and destination lease");
} finally {rmSync(work,{recursive:true,force:true});}
