/** 📦 Replays a captured solid source cut against its exact R379 predecessor. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,readFile,realpath} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

type Entry={file:string;before:string|null;after:string;bytes:number};
type Plan={version:1;scope:string;files:Entry[]};
const work=resolve("."),root=resolve(import.meta.dirname,"🗑️generated");
const profiles={
 r385:{capturedPin:"e1ee03d119b8fa040a6492278b23dd6378fb98b06a5c18e0e9fcf0b6e1e7f68d",
  capturedReceipt:"7d381bd3851b2705684a1b8f6167867efdff1875d8d5dcf7ba51112cd9b4e8cb",
  rebasePin:"23200267a540e4a50e94af00356b69b0f61f502782497a2c26cb4b56405ce621",
  site:"d2d441db97c97f5901ddbd699e97ce4739241c8902ac688748ee71896f54d2c1",siteDirectory:"subd-solid-auth",
  capturedFiles:13,releaseFiles:6},
 r386:{capturedPin:"f02af84274421dcc947ea237a6202201d2069c856cffc9167eadebcbae0150a8",
  capturedReceipt:"5ec5846bd34ca05d887096495636df676891fc6a621362c26ed33100afb0cbc4",
  rebasePin:"a5c358b996adf67cc33a3b89bc43ff18c168d0bfa0061e19a5940d3e3617c10d",
  site:"8442bc0350044034376d64d9b3bd8e56a134845915f4e10302e7162225a57da6",siteDirectory:"face-solid-auth",capturedFiles:14,releaseFiles:8},
 r387:{capturedPin:"4424a1224c79a41880bdc30e005667b71abd888dc1cf57a2aa088de6cf3605a4",
  capturedReceipt:"13c92d19fb63776ebcc060d6b85368eb47670a99dc989898d6039e69763012b7",
  rebasePin:"8c217535cee686f1d69026b40c8dd358792532b6f6b4155b933f356fe790ec80",
  site:"5779bac266746a3afa544128662346917a5983f76c2c77f51404e247624ba185",siteDirectory:"batch-solid-auth",capturedFiles:14,releaseFiles:8},
} as const;
const predecessor="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";
const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function exact(path:string){
 assert.ok(Buffer.byteLength(path)<=256&&path===await realpath(path)&&(await lstat(path)).isFile(),path);
 return readFile(path);
}
const planBytes=(plan:Plan)=>JSON.stringify(plan,null,2)+"\n";
const entryPath=(file:string)=>{
 const parts=file.split(/[/\\]/u);
 assert.ok(parts.every(part=>part.length>0&&part!=="."&&part!==".."&&!part.includes(":")&&!part.includes("\0")));
 return resolve(work,...parts);
};

/** 🧾 Verifies the independently retained package and its immutable source postimages. */
export async function readCapturedSolidSources(version:keyof typeof profiles){
 const {capturedPin,capturedReceipt,rebasePin,site,siteDirectory,capturedFiles,releaseFiles}=profiles[version];
 const capture=join(root,version+"-inputs");
 const receipt=await exact(join(capture,"source.json"));
 assert.equal(hash(receipt),capturedReceipt);
 const saved=JSON.parse(receipt.toString("utf8")) as {plan:Plan};
 assert.deepEqual(saved,{version:1,root:work,journal:capture,pin:capturedPin,plan:saved.plan});
 assert.equal(hash(planBytes(saved.plan)),capturedPin);
 assert.equal(saved.plan.files.length,capturedFiles);
 const rebased=await exact(join(root,version+"-after-r379-plan.json"));
 assert.equal(hash(rebased),rebasePin);
 const successor=JSON.parse(rebased.toString("utf8")) as Plan;
 assert.equal(successor.version,1);assert.equal(successor.scope,saved.plan.scope);
 assert.equal(successor.files.length,releaseFiles);
 const next=new Map<string,Buffer>();
 for(const [index,entry] of saved.plan.files.entries()){
  const data=await exact(join(capture,index+"-next"));
  assert.equal(hash(data),entry.after);
  assert.equal(data.length,entry.bytes);
  const target=entryPath(entry.file);
  assert.ok(!next.has(target));
  next.set(target,data);
 }
 const updates=new Map<string,string>();
 for(const row of successor.files){
  const target=entryPath(row.file),data=next.get(target);
  assert.ok(data&&data.length===row.bytes&&hash(data)===row.after&&!updates.has(target),row.file);
  updates.set(target,data.toString("utf8"));
 }
 assert.equal((await readPinnedStandaloneIfcSite(join(root,siteDirectory),site)).size,10);
 return {successor,updates,capturedReceipt,rebasePin,site};
}

if(import.meta.main){
 const version=Bun.argv[3]??"r386";
 assert.ok(version==="r385"||version==="r386"||version==="r387");
 const {successor,updates,capturedReceipt,rebasePin,site}=await readCapturedSolidSources(version);
 if(Bun.argv[2]==="--verify-capture"){
  console.log(JSON.stringify({capture:capturedReceipt,plan:rebasePin,package:site,files:updates.size}));
 }else{
  await readPinnedStandaloneIfcSite(resolve("../ifc.semio-tech.com"),predecessor);
  for(const entry of successor.files){
   const path=entryPath(entry.file);
   const live=await exact(path).catch(error=>{if(error.code!=="ENOENT")throw error;});
   assert.equal(live?hash(live):null,entry.before,entry.file);
  }
  const directory=dirname(appPath);
  await standaloneReleaseCommand({
   app:appPath,html:join(directory,"index.html"),build:join(directory,"build.ts"),scope:successor.scope,
   updates,plan:successor.files,planFile:"ifc-standalone-"+version+"-plan.json",
  });
  if(!Bun.argv[2]?.startsWith("--"))assert.equal((await inspectStandaloneIfcPages(resolve(Bun.argv[2]!))).sha256,site);
 }
}
