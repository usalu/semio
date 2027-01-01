/** 🔍 Authenticates an R372 recovery journal without changing live state. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,readFileSync,readdirSync,realpathSync} from "node:fs";
import {join,resolve} from "node:path";
import {captureR372Predecessor,type SourceReader} from "./ifc-r372-source-cut.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const prior="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a",next="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6",planPin="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
type Entry={file:string;before:string;after:string;bytes:number};
type Run={id:string;state:string;command:string};
type Inputs={journal:string;checkout:string;pin:string;qualification:string;registry:string;readSource:SourceReader;readRun:(id:string)=>Promise<Run>;readLog:(id:string)=>Promise<string>;allowMixed:boolean};
const regular=(path:string)=>{const stat=lstatSync(path);assert.ok(path.length<=256&&stat.isFile()&&!stat.isSymbolicLink());return readFileSync(path);};
const maybe=(path:string)=>{const stat=lstatSync(path,{throwIfNoEntry:false});if(!stat)return;assert.ok(stat.isFile()&&!stat.isSymbolicLink()&&path.length<=256);return readFileSync(path);};
const same=(a:Buffer|undefined,b:Buffer|undefined)=>a===undefined?b===undefined:b!==undefined&&a.equals(b);
const prefix=(file:Buffer,known:Buffer|undefined)=>known!==undefined&&file.length<=known.length&&file.equals(known.subarray(0,file.length));

/** 🧾 Verifies metadata, saved exact bytes, predecessor ownership and every live publication file. */
export async function inspectR372Recovery(input:Inputs){
 assert.match(input.pin,/^[a-f0-9]{64}$/u);assert.match(input.registry,/^[a-f0-9]{64}$/u);
 const journal=resolve(input.journal),checkout=resolve(input.checkout);assert.equal(realpathSync(journal),journal);assert.equal(realpathSync(checkout),checkout);
 const ready=regular(join(journal,"ready.json"));assert.equal(digest(ready),input.pin);
 const meta=JSON.parse(ready.toString("utf8")) as {version:number;checkout:string;priorPin:string;nextPin:string;planPin:string;qualification:string;registry:string;publisher:string;pagesPin:string;files:Entry[]};
 assert.deepEqual(Object.keys(meta).sort(),["checkout","files","nextPin","pagesPin","planPin","priorPin","publisher","qualification","registry","version"]);
 assert.equal(meta.version,1);assert.equal(meta.checkout,checkout);assert.equal(meta.priorPin,prior);assert.equal(meta.nextPin,next);assert.equal(meta.planPin,planPin);
 assert.equal(meta.qualification,input.qualification);assert.equal(meta.registry,input.registry);assert.match(meta.publisher,/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);assert.match(meta.pagesPin,/^[a-f0-9]{64}$/u);
 const oldRun=await input.readRun(meta.publisher);assert.equal(oldRun.id,meta.publisher);assert.ok(["finished","failed","cancelled"].includes(oldRun.state));assert.ok(oldRun.command.includes("ifc-r372-qualify-publish")&&oldRun.command.includes("--apply"));
 const oldLog=await input.readLog(meta.publisher);
 assert.ok(!oldLog.split("\n").some(line=>line.startsWith('{"journalPrepared":true,')),"Original owner recorded a marker; use the original recovery path");
 const expected={version:1,scope:"ifc-standalone-pn-and-quarter-turn",files:meta.files};
 assert.equal(digest(JSON.stringify(expected,null,2)+"\n"),planPin);assert.equal(meta.files.length,2);
 const saved=meta.files.map((entry,i)=>{
  const before=regular(join(journal,i+"-before")),after=regular(join(journal,i+"-after")),target=resolve(entry.file),live=input.readSource(target);
  assert.equal(digest(before),entry.before);assert.equal(digest(after),entry.after);assert.equal(after.length,entry.bytes);
  assert.ok(live!==undefined&&(digest(live)===entry.before||input.allowMixed&&digest(live)===entry.after));
  return {entry,before,after,target};
 });
 const old=new Map(saved.map(row=>[row.target,row.before.toString("utf8")]));
 assert.ok(captureR372Predecessor(path=>old.get(path)??input.readSource(path)));
 const pages=join(journal,"pages"),pageReady=regular(join(pages,"ready.json"));assert.equal(realpathSync(pages),pages);assert.equal(digest(pageReady),meta.pagesPin);
 assert.deepEqual(JSON.parse(pageReady.toString("utf8")),{version:1,checkout,priorPin:prior,nextPin:next});
 const snapshot=async(dir:string,pin:string)=>{const files=await readPinnedStandaloneIfcSite(dir,pin);files.set(".ifc-poc.json",regular(join(dir,".ifc-poc.json")));return files;};
 const oldPages=await snapshot(join(pages,"prior"),prior),newPages=await snapshot(join(pages,"next"),next);
 assert.equal(oldPages.size,11);assert.equal(newPages.size,11);
 const names=[...new Set([...oldPages.keys(),...newPages.keys()])].sort();
 for(const [index,name] of names.entries()){
  const live=maybe(join(checkout,name)),scratch=maybe(join(checkout,".ifc-pub-"+meta.pagesPin.slice(0,12)+"-"+index));
  assert.ok(input.allowMixed?(same(live,oldPages.get(name))||same(live,newPages.get(name))):same(live,oldPages.get(name)),"Unowned or changed live Pages bytes");
  assert.ok(input.allowMixed?!scratch||prefix(scratch,oldPages.get(name))||prefix(scratch,newPages.get(name)):!scratch,"Unowned or premature Pages scratch");
 }
 if(!input.allowMixed)await readPinnedStandaloneIfcSite(checkout,prior);
 const epochs=join(journal,"epochs");const stat=lstatSync(epochs,{throwIfNoEntry:false});if(stat){assert.ok(stat.isDirectory()&&!stat.isSymbolicLink());assert.equal(realpathSync(epochs),epochs);}
 return {meta,saved,pages:{checkout,journal:pages,pin:meta.pagesPin},hasEpoch:!!stat&&readdirSync(epochs).some(name=>/^epoch-\d+$/u.test(name))};
}
