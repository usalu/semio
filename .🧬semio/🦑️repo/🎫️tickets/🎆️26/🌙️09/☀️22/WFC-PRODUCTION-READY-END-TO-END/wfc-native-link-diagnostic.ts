import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,open,realpath} from "node:fs/promises";
import {basename,isAbsolute,join,relative,resolve,sep} from "node:path";
import {decodeCargoProvenanceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import {checkLinkEvidenceV1} from "./wfc-native-link-check.ts";

const [generationArg,pass,cutArg,profile]=process.argv.slice(2);
assert.ok(generationArg&&pass&&cutArg&&profile,"Usage: generation pass managed-source-root exact-cargo-profile");
assert.match(pass,/^[a-z0-9-]+$/u);assert.match(profile,/^[a-z0-9-]+$/u);
const generation=await realpath(resolve(generationArg)),cut=await realpath(resolve(cutArg)),provenance=join(generation,"r/provenance");
const inside=(root:string,path:string)=>{const part=relative(root,resolve(path));return !!part&&part!==".."&&!part.startsWith(".."+sep)&&!isAbsolute(part)};
async function readStable(path:string,maximum:number,retain:boolean){
 const beforePath=await lstat(path,{bigint:true});assert.ok(beforePath.isFile()&&!beforePath.isSymbolicLink(),"Regular non-link file required: "+path);assert.ok(beforePath.size<=BigInt(maximum),"File exceeds diagnostic bound");
 const file=await open(path,"r");try{const before=await file.stat({bigint:true});assert.equal(before.dev,beforePath.dev);assert.equal(before.ino,beforePath.ino);let offset=0;const hash=createHash("sha256"),chunks:Buffer[]=[];const block=Buffer.alloc(1024*1024);let header=Buffer.alloc(0);
 while(true){const {bytesRead}=await file.read(block,0,block.length,offset);if(!bytesRead)break;const chunk=block.subarray(0,bytesRead);if(offset===0)header=Buffer.from(chunk.subarray(0,8));hash.update(chunk);if(retain)chunks.push(Buffer.from(chunk));offset+=bytesRead;assert.ok(offset<=maximum,"File grew beyond diagnostic bound");}
 const after=await file.stat({bigint:true}),last=await lstat(path,{bigint:true});for(const key of ["dev","ino","size","mtimeNs","ctimeNs"] as const){assert.equal(before[key],after[key],"Open file changed: "+key);assert.equal(after[key],last[key],"Path changed: "+key);}assert.equal(BigInt(offset),after.size,"Read full file");return {sha256:hash.digest("hex"),bytes:offset,header,data:retain?Buffer.concat(chunks).toString("utf8"):undefined};
 }finally{await file.close()}
}
const parse=async(path:string)=>{const row=await readStable(path,128*1024*1024,true);return {value:JSON.parse(row.data!),sha256:row.sha256}};
const leafFile=await parse(join(provenance,"leaves.json")),readsFile=await parse(join(provenance,"reads.json"));
const row=leafFile.value[pass];assert.ok(row&&typeof row==="object","Requested pass absent");assert.match(row.receipt,/^cargo-unit-provenance-release-[a-f0-9]{32}\.json$/u);
const record=await readStable(join(provenance,row.receipt),128*1024*1024,true),receipt=decodeCargoProvenanceV1(record.data!);
assert.ok(inside(cut,receipt.manifest),"Receipt manifest must be inside supplied source root");
const flag=(name:string,value:string)=>receipt.args.some((part,index)=>part===name&&receipt.args[index+1]===value||part===name+"="+value);
assert.ok(flag("--target","wasm32-wasip2"),"WASI target required");assert.ok(flag("--profile",profile),"Exact profile required");assert.ok(flag("-p","semio-hub-wfc-component")||flag("--package","semio-hub-wfc-component"),"WFC package selection required");
const artifact=checkLinkEvidenceV1(receipt,readsFile.value,join(cut,"🌎️hub/🧩️compositions/🀄️wfc/🧩️component/📦️packages/🦀️rust/Cargo.toml")),component=row.components?.["semio-hub-wfc-component"];assert.ok(component&&Number.isSafeInteger(component.units)&&component.units>0,"Component closure required");for(const key of ["root","sourceTreeDigest"])assert.match(component[key],/^[a-f0-9]{64}$/u);
const staged=resolve(artifact.stagedPath!);assert.ok(inside(join(generation,"w"),staged)&&basename(staged)==="component.wasm","Generation-owned staged path required");const observed=await readStable(staged,1073741824,false);assert.equal(observed.sha256,artifact.stagedSha256);assert.deepEqual([...observed.header],[0,97,115,109,13,0,1,0]);
for(const [path,expected] of [[join(provenance,"leaves.json"),leafFile.sha256],[join(provenance,"reads.json"),readsFile.sha256],[join(provenance,row.receipt),record.sha256]] as const)assert.equal((await readStable(path,128*1024*1024,false)).sha256,expected,"Report changed during diagnostic");
console.log(JSON.stringify({kind:"diagnostic-only",generation,pass,sourceRoot:cut,profile,receipt:row.receipt,receiptSha256:record.sha256,leavesSha256:leafFile.sha256,readsSha256:readsFile.sha256,readCustodyClosed:true,componentPath:staged,componentSha256:observed.sha256,componentBytes:observed.bytes,reportedClosureRoot:component.root,reportedSourceTreeDigest:component.sourceTreeDigest,reportedUnits:component.units}));
