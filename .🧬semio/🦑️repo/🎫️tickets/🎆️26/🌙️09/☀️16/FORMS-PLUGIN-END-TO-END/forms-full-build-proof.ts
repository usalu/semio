/** 🔐️ Binds a completed full Forms build to the bytes consumed by publication. */
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { copyFile, lstat, mkdir, open, opendir, readFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import bounds from "./../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/📥️sources/🧬️schema/🔣️.json" with { type: "json" };

const idPattern = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const commandPrefix = "repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/current-forms-release.ts ";
const witnessPrefix = "FORMS_FULL_BUILD_V1 ";
const owner = "os-dev:forms:react";
type Run = Readonly<{ id?: unknown; command?: unknown; state?: unknown; exitCode?: unknown }>;

/** 🧾️ Accepts only a successful coordinator with one full build and its output witness. */
export function fullBuildWitnessV1(id:string, row:Run, output:string):string {
 const fail=():never=>{throw Error("Exact completed full Forms build required");};
 if (!idPattern.test(id) || row.id !== id || row.state !== "finished" || row.exitCode !== 0 || typeof row.command !== "string" || !row.command.startsWith(commandPrefix)) return fail();
 const tail=row.command.slice(commandPrefix.length);
 if (!/^\d{8}T\d{9}Z-\d+-[a-z0-9]+ \d{8}T\d{1,9}(?:[-a-zA-Z0-9 @._]*)?$/u.test(tail)) return fail();
 const lines=output.split(/\r?\n/u), stages=lines.flatMap((line,index)=>line === "Starting Forms static React build" ? [index] : []), bundles=lines.flatMap((line,index)=>line === "Bundling os-dev:forms:react" ? [index] : []), witnesses=lines.flatMap((line,index)=>line.startsWith(witnessPrefix)?[{index,value:line.slice(witnessPrefix.length)}]:[]);
 if(stages.length!==1||bundles.length!==1||witnesses.length!==1||stages[0]!>=bundles[0]!||bundles[0]!>=witnesses[0]!.index||!/^[a-f0-9]{64}$/u.test(witnesses[0]!.value)||lines.includes("Starting Forms static React preview")||lines.includes("Starting packed Forms Chromium acceptance and Pages staging"))return fail();
 return witnesses[0]!.value;
}

/** 🧮️ Hashes one stable physical file in bounded chunks. */
async function fileDigest(path:string,signal:AbortSignal):Promise<{size:number;digest:string}>{
 signal.throwIfAborted(); const before=await lstat(path,{bigint:true});
 if(!before.isFile()||before.isSymbolicLink()||before.nlink!==1n||before.size>BigInt(Number.MAX_SAFE_INTEGER))throw Error("Regular artifact file required");
 const file=await open(path,constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
 try {
  const same=(v:typeof before)=>v.dev===before.dev&&v.ino===before.ino&&v.size===before.size&&v.mtimeNs===before.mtimeNs&&v.ctimeNs===before.ctimeNs;
  if(!same(await file.stat({bigint:true})))throw Error("Artifact file changed");
  const hash=createHash("sha256"),buffer=Buffer.alloc(1024*1024);let offset=0;
  while(true){signal.throwIfAborted();const part=await file.read(buffer,0,buffer.length,offset);if(!part.bytesRead)break;hash.update(buffer.subarray(0,part.bytesRead));offset+=part.bytesRead;}
  if(BigInt(offset)!==before.size||!same(await file.stat({bigint:true}))||!same(await lstat(path,{bigint:true})))throw Error("Artifact file changed");
  return {size:offset,digest:hash.digest("hex")};
 } finally {await file.close();}
}

/** 🗂️ Enumerates the bounded artifact including its reserved owner manifest. */
async function artifactFiles(root:string,signal:AbortSignal):Promise<Map<string,string>>{
 const base=resolve(root),policy=bounds.properties,valid=new RegExp(bounds.definitions.SourceName.pattern,"u"),pending=[{path:base,depth:0}],files=new Map<string,string>();let entries=0,bytes=0;
 if(base.length>256)throw Error("Canonical artifact path required");
 while(pending.length){
  signal.throwIfAborted();const item=pending.pop()!,before=await lstat(item.path,{bigint:true});if(!before.isDirectory()||before.isSymbolicLink())throw Error("Regular artifact directory required");
  const dir=await opendir(item.path,{bufferSize:1});for await(const entry of dir){
   signal.throwIfAborted();if(++entries>policy.maximumEntries.const)throw Error("Artifact entry bound exceeded");
   const path=join(item.path,entry.name),name=relative(base,path).split(sep).join("/");
   if(path.length>256||name!==".semio-artifact.json"&&!valid.test(name))throw Error("Canonical artifact name required");
   const stat=await lstat(path,{bigint:true});
   if(stat.isDirectory()&&!stat.isSymbolicLink()){if(item.depth>=policy.maximumDepth.const)throw Error("Artifact depth bound exceeded");pending.push({path,depth:item.depth+1});}
   else{if(!stat.isFile()||stat.isSymbolicLink()||stat.nlink!==1n||files.size>=policy.maximumFiles.const||stat.size>BigInt(policy.maximumBytes.const-bytes))throw Error("Finite regular artifact required");bytes+=Number(stat.size);files.set(name,path);}
  }
  const after=await lstat(item.path,{bigint:true});if(!after.isDirectory()||after.isSymbolicLink()||after.dev!==before.dev||after.ino!==before.ino)throw Error("Artifact directory changed");
 }
 return new Map([...files].sort(([a],[b])=>a<b?-1:a>b?1:0));
}

/** 📦️ Measures the canonical owner manifest and all its actual files. */
export async function formsFullBuildDigestV1(root:string,signal:AbortSignal):Promise<string>{
 const files=await artifactFiles(resolve(root),signal),manifestPath=files.get(".semio-artifact.json");
 if(!manifestPath)throw Error("Full Forms artifact manifest required");
 const manifestBytes=await readFile(manifestPath,{signal});
 if(manifestBytes.length>bounds.properties.maximumManifestBytes.const)throw Error("Artifact manifest too large");
 const manifest=JSON.parse(manifestBytes.toString("utf8")) as {version?:unknown;owner?:unknown;files?:unknown};
 const expected=[...files.keys()].filter(name=>name!==".semio-artifact.json");
 if(manifest.version!==1||manifest.owner!==owner||!Array.isArray(manifest.files)||JSON.stringify([...manifest.files].sort())!==JSON.stringify(expected))throw Error("Exact full Forms artifact owner required");
 const hash=createHash("sha256");let count=0;
 for(const [name,path] of files){signal.throwIfAborted();const row=await fileDigest(path,signal);if(name===".semio-artifact.json"&&row.digest!==createHash("sha256").update(manifestBytes).digest("hex"))throw Error("Artifact manifest changed");hash.update(JSON.stringify([name,row.size,row.digest])+"\n");if(++count%100===0)console.log(`Verifying Forms build files ${count}/${files.size}`);}
 return hash.digest("hex");
}

/** 📥️ Copies and verifies the exact witnessed bytes before they are packed. */
export async function copyVerifiedFullBuildV1(source:string,target:string,expected:string,signal:AbortSignal):Promise<void>{
 if(!/^[a-f0-9]{64}$/u.test(expected))throw Error("Exact Forms build witness required");
 const from=resolve(source),to=resolve(target),apart=(a:string,b:string)=>{const r=relative(a,b);return r!==""&&(isAbsolute(r)||r===".."||r.startsWith(".."+sep));};
 if(!apart(from,to)||!apart(to,from))throw Error("Separate Forms build snapshot required");
 const files=await artifactFiles(from,signal);await mkdir(to);let count=0;
 for(const [name,path] of files){signal.throwIfAborted();const destination=join(to,name);await mkdir(dirname(destination),{recursive:true});await copyFile(path,destination,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE);if(++count%100===0)console.log(`Copying Forms build files ${count}/${files.size}`);}
 if(await formsFullBuildDigestV1(to,signal)!==expected)throw Error("Forms build snapshot differs from its receipt");
}
