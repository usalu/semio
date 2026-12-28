/** 🛤️ Contract: a caller on a compiler lane compiles into the lane's directories through the unit cache chain (the focus is its crate set, a miss runs the compiler itself), a caller that keeps its own target directory switches the cache off, and the pool's byte quota is the lane share of the compiler store's quota in the machine disk budget, which an independent exact-rational computation reproduces.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {requirePinnedTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {UNIT_CACHE_POLICY_V1} from "../../../../../🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import {unitCacheShimPathV1} from "../../../../../🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import {cacheLedgerV1,cacheRootDirectoryV1} from "../../../../🧾️ledger/🟦️.ts";
import machinePolicy from "../../../../🧾️ledger/🎚️machine/🔣️policy.json" with {type:"json"};
import {compilerLaneEnvironmentV1,compilerLaneQuotaBytesV1} from "../🟦️.ts";

const GIB=1024**3,base=resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());mkdirSync(base,{recursive:true});
const python=requirePinnedTestToolV1("python");
const lane={id:"p1a2b3c",base:"/cache/u/l/p1a2b3c",target:"/cache/u/l/p1a2b3c/t",build:"/cache/u/l/p1a2b3c"};

test("a lane view names the lane's directories and the unit cache chain with the crate set as focus",()=>{
 const cacheRoot=mkdtempSync(join(base,"lv-"));
 try{
  const environment={RUSTC:"/ingress/rustc.ts",CARGO_TARGET_DIR:"/shared/t",CARGO_BUILD_BUILD_DIR:"/shared/b",RUSTC_WRAPPER:"",PATH:"/bin"},view=compilerLaneEnvironmentV1({environment,cacheRoot,lane,toolchain:"tc-digest",crates:["b","a"],unitCache:true});
  expect(view).toMatchObject({CARGO_TARGET_DIR:lane.target,CARGO_BUILD_BUILD_DIR:lane.build,RUSTC:"/ingress/rustc.ts",PATH:"/bin",SEMIO_UNIT_CACHE_ROOT:cacheRoot,SEMIO_UNIT_CACHE_LANE:lane.id,SEMIO_UNIT_CACHE_LANE_ROOT:lane.base,SEMIO_UNIT_CACHE_TOOLCHAIN:"tc-digest",SEMIO_UNIT_CACHE_FOCUS:"b,a",SEMIO_UNIT_CACHE_BUILD_SCRIPTS:"on"});
  expect(JSON.parse(view.SEMIO_UNIT_CACHE_INNER!)).toEqual(["/ingress/rustc.ts"]);
  expect(Object.isFrozen(view)).toBe(true);
  expect(environment.CARGO_TARGET_DIR).toBe("/shared/t");
 }finally{rmSync(cacheRoot,{recursive:true,force:true});}
});

test("the issued checkout and remote policy reach the compiler chain",()=>{
 const cacheRoot=mkdtempSync(join(base,"le-"));
 try{
  const issued=resolve(cacheRoot,"issued"),environment={RUSTC:"rustc",SEMIO_WORKSPACE_ROOT:issued,SEMIO_UNIT_CACHE_REMOTE:"off"};
  const view=compilerLaneEnvironmentV1({environment,cacheRoot,lane,toolchain:"t",crates:["x"],unitCache:true});
  const oracle=spawnSync(python,["-I","-c","import json,sys; print(json.load(sys.stdin)['SEMIO_WORKSPACE_ROOT'])"],{input:JSON.stringify(environment),encoding:"utf8"});
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(view.SEMIO_UNIT_CACHE_WORKSPACE_ROOT).toBe(oracle.stdout.trim());
  expect(view.SEMIO_UNIT_CACHE_REMOTE).toBe("off");
  const unitOnly=compilerLaneEnvironmentV1({environment:{RUSTC:"rustc",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:issued,SEMIO_UNIT_CACHE_REMOTE:"off"},cacheRoot,lane,toolchain:"t",crates:["x"],unitCache:true});
  expect(unitOnly.SEMIO_UNIT_CACHE_WORKSPACE_ROOT).toBe(oracle.stdout.trim());
 }finally{rmSync(cacheRoot,{recursive:true,force:true});}
});

test("a caller with a private target directory, or a switched-off cache, only gets the lane's directories",()=>{
 const environment={RUSTC:"r",RUSTC_WRAPPER:""};
 for(const input of [{environment,unitCache:false},{environment:{...environment,SEMIO_UNIT_CACHE:"off"},unitCache:true}]){
  const view=compilerLaneEnvironmentV1({...input,cacheRoot:"/cache/u",lane,toolchain:"t",crates:["x"]});
  expect(view.CARGO_TARGET_DIR).toBe(lane.target);expect(view.CARGO_BUILD_BUILD_DIR).toBe(lane.build);
  expect(view.RUSTC_WRAPPER).toBe("");expect(view.SEMIO_UNIT_CACHE_ROOT).toBeUndefined();
 }
});

const exactQuota=(totalBytes:number,capacityBytes:number):number=>{
 const code=`import json,sys\nfrom fractions import Fraction\nd=json.load(sys.stdin)\nstores=d['policy']['stores']\nrest=d['total']-sum(s['floorBytes'] for s in stores)\nweights=sum(s['weightBasisPoints'] for s in stores)\nparts={s['id']:[rest*s['weightBasisPoints']//weights,rest*s['weightBasisPoints']%weights] for s in stores}\nleft=rest-sum(p[0] for p in parts.values())\nfor i in sorted(parts,key=lambda i:(-parts[i][1],i)):\n if left<=0:break\n parts[i][0]+=1;left-=1\nrust=[s for s in stores if s['id']==d['store']][0]\nquota=rust['floorBytes']+parts[rust['id']][0]\nprint(int(Fraction(min(d['capacity'],quota))*Fraction(d['numerator'],d['denominator'])//1))`;
 const run=spawnSync(python,["-I","-c",code],{input:JSON.stringify({policy:machinePolicy,store:UNIT_CACHE_POLICY_V1.pool.machineStore,total:totalBytes,capacity:capacityBytes,numerator:UNIT_CACHE_POLICY_V1.gc.laneShare*64,denominator:64}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);return Number(run.stdout.trim());
};

const hostCap=(path:string):number=>{
 const run=spawnSync(python,["-I","-c","import os,sys\ns=os.statvfs(sys.argv[1])\nvolume=s.f_blocks*s.f_frsize\nalign=int(sys.argv[3])\nprint(max(align,volume*int(sys.argv[2])//100//align*align))",path,String(machinePolicy.hostSharePercent),String(machinePolicy.alignBytes)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);return Number(run.stdout.trim());
};

test("the pool quota is the lane share of the store's quota of the machine budget (bounded by the host share of the volume), from the environment, the machine file and the default",async()=>{
 const host=mkdtempSync(join(base,"lq-"));
 try{
  expect(UNIT_CACHE_POLICY_V1.gc.laneShare).toBeGreaterThan(0);expect(UNIT_CACHE_POLICY_V1.gc.laneShare).toBeLessThan(0.25);
  const capacity=40*GIB;
  expect(await compilerLaneQuotaBytesV1(host,{},capacity)).toBe(exactQuota(Math.min(machinePolicy.defaultTotalBytes,hostCap(host)),capacity));
  expect(await compilerLaneQuotaBytesV1(host,{SEMIO_CACHE_BUDGET_BYTES:String(20*GIB)},capacity)).toBe(exactQuota(Math.min(20*GIB,hostCap(host)),capacity));
  expect(await compilerLaneQuotaBytesV1(host,{SEMIO_CACHE_BUDGET_BYTES:"100GiB"},30*GIB)).toBe(exactQuota(Math.min(100*GIB,hostCap(host)),30*GIB));
  const directory=cacheRootDirectoryV1(host,cacheLedgerV1(),"repository");mkdirSync(directory,{recursive:true});
  writeFileSync(join(directory,machinePolicy.file),JSON.stringify({version:1,totalBytes:"60GiB"}));
  expect(await compilerLaneQuotaBytesV1(host,{},capacity)).toBe(exactQuota(Math.min(60*GIB,hostCap(host)),capacity));
  expect(await compilerLaneQuotaBytesV1(host,{SEMIO_CACHE_BUDGET_BYTES:String(20*GIB)},capacity)).toBe(exactQuota(Math.min(20*GIB,hostCap(host)),capacity));
  expect(await compilerLaneQuotaBytesV1(host,{SEMIO_CACHE_BUDGET_BYTES:"1KiB"},capacity)).toBe(Math.floor(capacity*UNIT_CACHE_POLICY_V1.gc.laneShare));
 }finally{rmSync(host,{recursive:true,force:true});}
});
