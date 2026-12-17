import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {Worker,isMainThread,workerData} from "node:worker_threads";
import {readFileSync,readdirSync,writeFileSync,mkdirSync,rmSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {cargoTargetEvidenceKeyV1 as select,writeCargoTargetPeakV1 as write,readCargoTargetPeakV1 as read} from "./🗑️generated/cargo-target-evidence/target.ts";
const here=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/cargo-target-evidence");
if(!isMainThread){for(let i=0;i<20;i++)write(workerData.dir,workerData.key,workerData.peak);process.exit(0);}
const metadata=JSON.parse(readFileSync(join(here,"../latest-xlsx-metadata.json")));
const pkg=metadata.packages.find(p=>p.name==="semio-s-artifact-stdio-xlsx-base");
const target=pkg.targets.find(t=>t.name==="mounted_store"&&t.kind.includes("test"));
const unit={package:pkg.name,version:pkg.version,crate:"mounted_store",source:target.src_path,manifestDir:dirname(pkg.manifest_path),primary:true,testMode:true,target:"host"};
const config="c".repeat(64), key=select(metadata,unit,"test",config);assert(key);assert.equal(key[0],pkg.id);assert.equal(key[2],"mounted_store");assert.equal(key[3],"host");
for(const change of [{testMode:false},{testMode:undefined},{primary:false},{source:unit.source+"bad"},{manifestDir:unit.manifestDir+"bad"},{crate:"other"},{version:"bad"}])assert.equal(select(metadata,{...unit,...change},"test",config),undefined);
assert.equal(select(metadata,unit,"test","bad"),undefined);
const dir=join(here,"check");rmSync(dir,{recursive:true,force:true});mkdirSync(dir,{recursive:true});
await Promise.all(Array.from({length:12},(_,i)=>new Promise((resolve,reject)=>{let w=new Worker(new URL(import.meta.url),{workerData:{dir,key,peak:i+1}});w.on("error",reject);w.on("exit",code=>code===0?resolve():reject(Error(String(code))));})));
assert.equal(read(dir,key),12);
const key2=select(metadata,{...unit,target:"wasm32-wasip2"},"test",config);assert.equal(read(dir,key2),undefined);
const folder=join(dir,"cargo-target-peaks-v1",readdirSync(join(dir,"cargo-target-peaks-v1"))[0]);const names=readdirSync(folder);assert.equal(names.length,240);
const schema=JSON.parse(readFileSync(join(here,"schema.json")));const require=createRequire(import.meta.url),Ajv=require("ajv"),validate=new Ajv({strict:false}).compile(schema);
for(const name of names){const row=JSON.parse(readFileSync(join(folder,name)));assert(validate(row),JSON.stringify(validate.errors));}
writeFileSync(join(folder,"ffffffff-ffff-4fff-8fff-ffffffffffff.json"),'{"version":1,"identity":[],"megabytes":999999}');
writeFileSync(join(folder,"eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee.json"),"{");
assert.equal(read(dir,key),12);rmSync(dir,{recursive:true,force:true});
console.log("Cargo evidence ownership, concurrent maxima, isolation and Ajv schema passed");
