import {strict as assert} from "node:assert";
import {spawnSync} from "node:child_process";
import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
import corpus from "./graph-mounted-receipt-corpus.json";
const storage=resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage"),load=(path:string)=>import(pathToFileURL(path).href);
const schema=(await load(join(storage,"🧬️schema/🔣️.json"))).default,mount=(await load(join(storage,"🌐️platform/📋️contract/📂️mount/🧬️schema/🔣️.json"))).default;
const {validateJsonSchemaSubset}=await load(resolve("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts"));
const {bindPublishedNativeImageMountDirectoryV1}=await load(join(storage,"🌐️platform/📋️contract/📂️mount/🟦️.ts"));
const {nativeImageBackingAllocatedBytesV1}=await load(join(storage,"🪶️extent/🟦️.ts"));
const {requireNativeImageAncestryBindingV1}=await load(join(storage,"🌐️platform/🥾️boot/🟦️.ts"));
const run=spawnSync("repo",["tools","exec","--light","python","--",join(import.meta.dir,"verify-graph-mounted-receipt-oracle.py"),join(import.meta.dir,"graph-mounted-receipt-corpus.json")],{encoding:"utf8"});assert.equal(run.status,0,run.stderr);const oracle=JSON.parse(run.stdout);
for(const [index,c] of corpus.cases.entries()){const r=c.receipt,p=c.physical,q=c.request;let accept=false;try{
 if(p.cancelled||!p.receiptSingleLink||p.receiptBytes>4096||p.receiptStampBefore!==p.receiptStampAfter||validateJsonSchemaSubset(schema.definitions.ImageReceipt,r,schema,[mount]).length)throw Error("receipt");
 const bound=bindPublishedNativeImageMountDirectoryV1({published:r.mountDirectory,publishedBackingDevice:String(r.dev),currentBackingDevice:String(p.backingDev)});assert.equal(bound.dev,String(p.backingDev));assert.equal(bound.ino,r.mountDirectory.ino);
 requireNativeImageAncestryBindingV1({published:r.ancestry,current:p.ancestors});
 if(!p.folderDirectory||!p.backingRegular||p.backingLinks!==1||p.backingDev!==p.folderDev||p.backingIno!==r.ino||p.backingSize!==r.size||nativeImageBackingAllocatedBytesV1({size:p.backingSize})>r.maximumPhysicalBytes||r.filesystemBytes!==q.filesystemBytes||r.maximumPhysicalBytes>q.maximumPhysicalBytes||!p.mountDirectory||p.mountDev===p.backingDev||p.filesystemBytes>q.filesystemBytes)throw Error("physical");accept=true;
 }catch{}assert.equal(accept,c.accept,c.id);assert.deepEqual({id:c.id,accept},oracle[index]);}
console.log(JSON.stringify({version:1,cases:corpus.cases.length,accepted:corpus.cases.filter(c=>c.accept).length,independentPython:true,originalSchemaAndBinding:true}));
