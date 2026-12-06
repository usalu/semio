/** 🧹 Releases disposable ticket Stage overlays through the normal Stage writer. */
import {strict as assert} from "node:assert";
import {spawnSync} from "node:child_process";
import {lstatSync,readFileSync,realpathSync,statfsSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

type Proof = {stage: string; overlay?: string; log?: string};
const root=realpathSync(process.cwd());
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const load=(path:string)=>import(pathToFileURL(join(build,path)).href);
const {landOverlayBaseV1}=await load("🚉️land/🟦️.ts");
const {landCheckoutIdentityV1,readLandCheckoutRecordV1}=await load("🚉️land/🏷️checkout/🟦️.ts");
const {stageOverlayPathV1,stageOverlayLockV1,STAGE_RUN_PROTOCOL_V1}=await load("🚉️land/🎭️stage-run/🟦️.ts");
const {landRemoveOverlayV1}=await load("🚉️land/🪟️overlay/🟦️.ts");
const {snapshotRetireBaseV1}=await load("📸️snapshot/🟦️.ts");
const {STAGE_SYNC_POLICY_V1,writeStageSyncManifestV1}=await load("🚉️land/🎭️stage-run/🔁️change-sync/🟦️.ts");
const roster=JSON.parse(process.argv[2]==="-"?readFileSync(0,"utf8"):readFileSync(process.argv[2]!,"utf8")) as Proof[];
assert.ok(Array.isArray(roster)&&roster.length<=64);
const environment={...process.env,SEMIO_LAND_CACHE:process.env.SEMIO_LAND_CACHE??join(root,".cache","l")};
const base=landOverlayBaseV1(root,environment);
const record=readLandCheckoutRecordV1(base),identity=landCheckoutIdentityV1(root);
assert.ok(identity);
if(record!==null)assert.deepEqual(record,{version:1,root,...identity});
const free=()=>{const row=statfsSync(root);return row.bavail*row.bsize;};
const before=free(),retired:string[]=[],skipped:string[]=[];
const contained=(path:string,prefix:string)=>path===prefix||path.startsWith(prefix+"/");
for(const row of roster){
 const stage=resolve(row.stage);
 assert.equal(stage,row.stage);
 const scoped=/^(?:sl|sc)-[A-Za-z0-9_]+$/u.test(basename(dirname(stage)))&&/^(?:en|de)$/u.test(basename(stage));
 assert.ok(scoped||/^sl-owned-[A-Za-z0-9_]+$/u.test(basename(stage)));
 assert.equal(lstatSync(stage,{throwIfNoEntry:false}),undefined,"Proof input must have closed");
 const overlay=stageOverlayPathV1(base,stage,"proof");
 if(row.overlay!==undefined)assert.equal(row.overlay,overlay);
 const paths=[overlay,overlay+".real"];
 if(paths.every(path=>lstatSync(path,{throwIfNoEntry:false})===undefined))continue;
 assert.ok(record!==null&&realpathSync(base)===base);
 let release:(()=>void)|undefined;
 try{release=stageOverlayLockV1(overlay);}catch{skipped.push(overlay);continue;}
 try{
  const live=process.platform==="darwin"?spawnSync("/usr/sbin/lsof",["-b","-nP","-Fn"],{encoding:"utf8",timeout:10000,maxBuffer:8<<20}):undefined;
  const mounts=process.platform==="darwin"?spawnSync("/sbin/mount",[],{encoding:"utf8",timeout:5000}):undefined;
  if(live!==undefined){
   assert.equal(live.status,0);
   assert.equal(mounts!.status,0);
   if(live.stdout.split("\n").some(line=>line.startsWith("n")&&paths.some(path=>contained(line.slice(1),path)))
       ||mounts!.stdout.split("\n").some(line=>paths.some(path=>line.includes(" on "+path+"/")||line.includes(" on "+path+" (")))){
    skipped.push(overlay);continue;
   }
  }
  for(const path of paths){
   const entry=lstatSync(path,{throwIfNoEntry:false});
   if(entry===undefined)continue;
   assert.ok(entry.isDirectory()&&!entry.isSymbolicLink()&&realpathSync(path)===path);
   assert.equal(entry.dev,identity.dev);
   const stuck=await landRemoveOverlayV1(path);
   if(stuck!==undefined)throw Error(path+" refused retirement: "+stuck);
  }
  await snapshotRetireBaseV1(overlay,environment);
  writeStageSyncManifestV1(overlay+STAGE_SYNC_POLICY_V1.manifestSuffix,undefined);
  retired.push(overlay);
  console.log(JSON.stringify({retired:overlay,stage,log:row.log,freeBytes:free()}));
 }finally{release();}
}
console.log(JSON.stringify({freeBefore:before,freeAfter:free(),retired,skipped,lockSuffix:STAGE_RUN_PROTOCOL_V1.writerLockSuffix}));
if(process.argv[2]==="-"&&skipped.length>0)process.exitCode=1;
