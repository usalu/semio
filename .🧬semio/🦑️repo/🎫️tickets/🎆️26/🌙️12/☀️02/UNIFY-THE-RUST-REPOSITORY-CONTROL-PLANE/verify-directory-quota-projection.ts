/** 🧪️ Replays directory quota vectors through the production TypeScript watermark projection. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {readFile,mkdir,mkdtemp,writeFile,lstat,link,symlink,open,rename,rm} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=resolve(process.argv[2]!);
const require=createRequire(resolve(process.argv[3]!,"package.json"));
const Ajv=require("ajv/dist/2020").default;
const host=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity");
const directory=join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory");
const read=async(path:string)=>JSON.parse(await readFile(path,"utf8"));
const fixtures=await read(join(host,"💽️disk/🧪️tests/directory-quota.json"));
const authored=await read(join(directory,"🧬️schema/🔣️.json"));
const valid=new Ajv({strict:false}).compile({definitions:authored.definitions,$ref:"#/definitions/Anchor"});
const {measureDiskImageFactsV1}=await import(pathToFileURL(join(host,"🧹️disk-watermark/🔌️real/🟦️.ts")).href);
assert.equal(fixtures.blockBytes,authored.definitions.Protocol.const.usage.blockBytes);
for(const sample of fixtures.allocationCases){
 const slots=Math.floor(sample.filesystemBytes/fixtures.blockBytes);
 const usedSlots=Math.ceil(sample.allocatedBytes/fixtures.blockBytes);
 assert.equal(slots*fixtures.blockBytes,sample.capacityBytes,sample.name);
 assert.equal(Math.max(0,slots-usedSlots)*fixtures.blockBytes,sample.availableBytes,sample.name);
}
for(const row of fixtures.imageCases){
 const path="/fixture/rust";
 assert(valid({version:1,kind:"directory-partition",filesystemBytes:row.filesystemBytes,
  maximumPhysicalBytes:row.maximumPhysicalBytes,underlying:{dev:"1",ino:"2",mode:16877}}));
 const actual=measureDiskImageFactsV1("/fixture",["rust"],{
  directoryOf:()=>({directory:path,capacityBytes:row.maximumPhysicalBytes}),
  partitionOf:()=>({directory:path,attached:row.attached,filesystemBytes:row.filesystemBytes}),
  mountedFreeBytes:()=>row.availableBytes,
  sizeBytes:()=>row.anchorBytes,allocatedBytes:()=>null,shards:()=>undefined,
 });
 assert.deepEqual(actual,row.expected?[row.expected]:[],row.name);
}
const native=await import(pathToFileURL(join(directory,"🟦️.ts")).href);
const physical=await mkdtemp(join(resolve(process.argv[4]!), "directory-quota-"));
try {
 const mount=join(physical,"m"),volume=join(physical,"v"),child=join(mount,"nested");
 await mkdir(child,{recursive:true});
 await mkdir(volume);
 const identity=native.observeNativeDirectoryIdentityV1(volume);
 const declared={filesystemBytes:33554432,maximumPhysicalBytes:34603008,underlying:identity};
 const anchorBytes=native.nativeDirectoryAnchorBytesV1(declared);
 await writeFile(join(physical,"fixed.dir"),anchorBytes);
 const data=join(child,"data"),sparse=join(mount,"sparse"),linkPath=join(mount,"symlink");
 await writeFile(data,new Uint8Array(65536));
 await link(data,join(mount,"hard"));
 const fd=await open(sparse,"wx");
 try{await fd.truncate(262144);}finally{await fd.close();}
 await symlink("nested/data",linkPath);
 const unique=[mount,child,data,sparse,linkPath];
 const allocated=(await Promise.all(unique.map(path=>lstat(path,{bigint:true}))))
  .reduce((sum,facts)=>sum+Number(facts.blocks)*512,0);
 const free=declared.filesystemBytes-Math.ceil(allocated/fixtures.blockBytes)*fixtures.blockBytes;
 const options={directoryOf:()=>({directory:physical,capacityBytes:declared.maximumPhysicalBytes}),
  allocatedBytes:()=>null,shards:()=>undefined};
 const attached=measureDiskImageFactsV1(physical,["rust"],options);
 assert.deepEqual(attached,[{id:"rust",capacityBytes:declared.filesystemBytes,freeBytes:free}]);
 const pending=join(physical,"temporary");
 await rename(mount,pending);
 await rename(volume,mount);
 await rename(pending,volume);
 assert.deepEqual(measureDiskImageFactsV1(physical,["rust"],options),[]);
 console.log(JSON.stringify({arithmetic:fixtures.allocationCases.length,retainedImage:fixtures.imageCases.length,
  ajv:fixtures.imageCases.length,physical:{anchorBytes:anchorBytes.length,allocated,free,capacity:declared.filesystemBytes,inactive:true}}));
}finally{await rm(physical,{recursive:true,force:true});}

