import {strict as assert} from "node:assert";
import {spawnSync} from "node:child_process";
import {lstatSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import schema from "./graph-macos-inventory-schema.json";
import corpus from "./graph-macos-inventory-corpus.json";
assert(new Ajv({strict:true}).validate(schema,corpus));
const {nativeImageInventoryV1}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️information/🟦️.ts")).href);
const {nativeStorageBackendsV1}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection/🟦️.ts")).href);
const declaration=nativeStorageBackendsV1.find((row:any)=>row.id===corpus.backend);assert.equal(declaration.backingFilename,"fixed.dmg");assert.equal(declaration.dispatch.darwin,"darwin");
function project(images:any[],root:string,image:string,device:string){
 if(!Array.isArray(images)||images.length>4096)throw Error("images");let matched=0;const rows:any[]=[];
 for(const row of images){if(!row||!Array.isArray(row["system-entities"])||row["system-entities"].length>16384)throw Error("entities");for(const entity of row["system-entities"]){const path=entity?.["mount-point"];if(typeof path!=="string"||path!==root&&!path.startsWith(root+"/"))continue;const file=row["image-path"],dev=entity["dev-entry"];if(typeof file!=="string"||typeof dev!=="string"||!/^\/dev\/disk[0-9]+(?:s[0-9]+)*$/u.test(dev)||resolve(path)!==path||resolve(file)!==file||path.length>256||file.length>256)throw Error("association");if(path===root){if(file!==image||dev!==device)throw Error("parent");matched++;}else rows.push({root:path,image:file,device:dev});}}
 if(images.filter(row=>row["image-path"]===image).length!==1||matched!==1||rows.length>64||new Set(rows.map(row=>row.root)).size!==rows.length)throw Error("roster");return rows.sort((a,b)=>a.root.length-b.root.length||a.root.localeCompare(b.root));
}
const output=spawnSync("repo",["tools","exec","--light","python","--",join(import.meta.dir,"verify-graph-macos-inventory-oracle.py"),join(import.meta.dir,"graph-macos-inventory-corpus.json")],{encoding:"utf8"});assert.equal(output.status,0,output.stderr);const oracle=JSON.parse(output.stdout);
for(const [i,row] of corpus.cases.entries()){let descendants:any=null;try{descendants=project(row.images,corpus.root,corpus.image,corpus.device);}catch{}assert.equal(descendants!==null,row.accept,row.id);if(row.accept)assert.deepEqual(descendants,row.descendants,row.id);assert.deepEqual({id:row.id,accept:descendants!==null,descendants},oracle[i]);}
const root=resolve(".cache/b/g/m"),image=resolve(".cache/b/g/fixed.dmg");
function observe(){const command=spawnSync("repo",["tools","exec","--light","hdiutil","--","info","-plist"],{encoding:"utf8",maxBuffer:1048576});assert.equal(command.status,0,command.stderr);const document=nativeImageInventoryV1(command.stdout),images=document.images as any[];const entities=images.flatMap(row=>row["system-entities"].filter((entity:any)=>entity["mount-point"]===root).map((entity:any)=>({image:row["image-path"],device:entity["dev-entry"]})));assert.equal(entities.length,1);assert.equal(entities[0].image,image);return {device:entities[0].device,descendants:project(images,root,image,entities[0].device)};}
const first=observe(),second=observe();assert.deepEqual(first,second);const disk=spawnSync("repo",["tools","exec","--light","diskutil","--","info","-plist",root],{encoding:"utf8",maxBuffer:1048576});assert.equal(disk.status,0,disk.stderr);const plist=nativeImageInventoryV1(disk.stdout);assert.equal(plist.DeviceNode,first.device);assert.equal(plist.MountPoint,root);assert.equal(plist.FilesystemType,"apfs");const a=lstatSync(image),r=lstatSync(root);console.log(JSON.stringify({version:1,backend:corpus.backend,image,root,device:first.device,descendants:first.descendants,backing:{dev:a.dev,ino:a.ino,size:a.size},mount:{dev:r.dev,ino:r.ino},portableCases:corpus.cases.length,settled:true,independentDiskutil:true}));
