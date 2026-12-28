/** ♻️ Contract: the image-slack collector returns blocks in place first (UNMAP reclaim, nothing recreated), retires an elastic image only when the reclaim could not, never retires an image it just reclaimed, reclaims inelastic images too, names every outcome in both languages and stops at the target; on a real synthetic image the blocks come back and the unit cache content is intact. */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{createHash}from"node:crypto";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,truncateSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{basename,join,parse}from"node:path";
import fixture from "./🔣️receipts.json" with{type:"json"};
import diskRecoverySchema from "../../../🧬️schema/🔣️.json" with{type:"json"};
import{readImageReclaimReceiptV1}from"../../../🔌️real/🟦️.ts";
import{IMAGE_SLACK_V1,type ImageRowV1}from"../../🟦️.ts";
import{createNativeImageDarwinReclaimPortV1,nativeImageReclaimMechanismV1,reclaimNativeImageV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";

import {Database} from "bun:sqlite";
import {nativeImageVolumeUsedBytesSyncV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/⚖️availability/🟦️.ts";
import {ResourceLeaseTimeoutErrorV1} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {imageRecoverySkipReasonV1} from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧭️volume/🟦️.ts";
import {repositoryPartitionReclaimRuleV1} from "../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/♻️reclaim/🟦️.ts";
import { loadProductFunctionsSyncV1 } from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";

const GIB=1024**3,MIB=1024**2,roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("mounted APFS occupancy is independent of host-limited statfs availability",async()=>{
 const measure=(machinePathV1:unknown,lstatSync:unknown,statfsSync:unknown,nativeImageVolumeUsedBytesSyncV1:unknown,join:unknown)=>loadProductFunctionsSyncV1(new URL("../../🟦️.ts",import.meta.url),["measureImagesV1"],{machinePathV1,lstatSync,statfsSync,nativeImageVolumeUsedBytesSyncV1,join}).measureImagesV1 as (...args:any[])=>any;
 const data=fixture.apfsOccupancy,root="/cache/r/m",directory="/cache/r";
 const statfs={bsize:GIB,blocks:data.volumeGiB,bfree:data.hostFreeGiB,bavail:data.hostFreeGiB};
 expect(nativeImageVolumeUsedBytesSyncV1(root,statfs,"linux",()=>{throw Error("non-Darwin must use native statfs");})).toBe((data.volumeGiB-data.hostFreeGiB)*GIB);
 using oracle=new Database(":memory:");
 const expected=oracle.query("select coalesce(?1=?2 and ?3='apfs' and ?4 between 1 and ?5 and ?6-?4-0.0625>=max(1,?6/10.0),0) accepted");
 for(const sample of data.cases){
  const plist=sample.reportedMount===null?undefined:'<?xml version="1.0"?><plist version="1.0"><dict>'
   +'<key>MountPoint</key><string>'+sample.reportedMount+'</string><key>FilesystemType</key><string>'+sample.filesystem+'</string>'
   +'<key>CapacityInUse</key><integer>'+String(sample.usedGiB*GIB)+'</integer></dict></plist>';
  const occupied=(path:string,volume:typeof statfs)=>nativeImageVolumeUsedBytesSyncV1(path,volume,"darwin",(program,args)=>{
   expect(program).toBe("/usr/sbin/diskutil");expect(args).toEqual(["info","-plist",root]);return plist;
  });
  const observations=measure((_workspace:string,path:string)=>path,(path:string)=>({
   dev:path===root?9:4,nlink:1,size:data.volumeGiB*GIB,blocks:data.allocatedGiB*GIB/512,isDirectory:()=>!path.endsWith("fixed.dmg"),isFile:()=>path.endsWith("fixed.dmg"),isSymbolicLink:()=>false,
  }),()=>statfs,occupied,join)("/repo",IMAGE_SLACK_V1,{rust:{directory}}) as ImageRowV1[];
  const sql=expected.get(sample.reportedMount,root,sample.filesystem,sample.usedGiB,data.volumeGiB,data.allocatedGiB) as {accepted:number};
  expect(Boolean(sql.accepted)).toBe(sample.expected);
  expect(observations[0]?.mounted).toBe(true);
  const observed=observations[0];
  expect(Boolean(observed?.usedBytes!==undefined&&observed.slackBytes>=Math.max(IMAGE_SLACK_V1.minimumSlackBytes,Math.ceil(observed.allocatedBytes*IMAGE_SLACK_V1.minimumSlackPercent/100)))).toBe(Boolean(sql.accepted));
 }
});

test("a mounted image that can return its blocks in place is reclaimed by the kick without any exclusive lease or detach",async()=>{
 const directory="/cache/r",stop=new AbortController();
 let exclusive=0,detached=0,kicks=0;
 const ports={
  process:{platform:"darwin"},join,nativeImageReclaimMechanismV1,imageRecoverySkipReasonV1,ResourceLeaseTimeoutErrorV1,imageSlack:IMAGE_SLACK_V1,
  requireIssuedResourceControlInvocationV1:()=>undefined,checkResourceLeaseControl:()=>stop.signal.throwIfAborted(),callerOriginalRootV1:()=>"/repo",requireNativeStorageRootCapabilityV1:(root:string)=>({root}),
  repositoryCacheBudgetV1:()=>({partitions:{rust:{directory}}}),repositoryLeaseDirectoryV1:()=>"/leases",nativeRecomputableRetirementPendingV1:()=>false,
  repositoryPartitionReclaimDueV1:()=>true,acquireResourceLease:async()=>{exclusive++;return{release(){}};},nativeImageRootV1:()=>directory+"/m",
  existsSync:()=>true,createNativeImageReclaimPortV1:()=>{detached++;return{};},reclaimNativeImageV1:async()=>{detached++;return{beforeBytes:0,afterBytes:0,settled:false};},
  kickRepositoryImageOnlineV1:async(given:{image:string;resource:string})=>{kicks++;expect(given).toMatchObject({image:directory+"/fixed.dmg",resource:"native-fixed-image:"+directory});return{beforeBytes:50*GIB,afterBytes:27*GIB,settled:true};},
 };
 const run=loadProductFunctionsSyncV1(new URL("../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts",import.meta.url),["reclaimImageIfQuiescentV1"],ports).reclaimImageIfQuiescentV1;
 expect(readImageReclaimReceiptV1(await run({},{signal:stop.signal},"rust"),"rust")).toEqual({kind:"reclaimed"});
 expect([kicks,exclusive,detached]).toEqual([1,0,0]);
});
test("an unconfigured recovery profile stops before any image operation",async()=>{
 const stop=new AbortController();let touched=0;
 const ports={
  process:{platform:"darwin"},nativeImageReclaimMechanismV1:()=>({imageName:"fixed.dmg"}),imageSlack:IMAGE_SLACK_V1,
  requireIssuedResourceControlInvocationV1:()=>undefined,checkResourceLeaseControl:()=>stop.signal.throwIfAborted(),callerOriginalRootV1:()=>"/repo",requireNativeStorageRootCapabilityV1:(root:string)=>({root}),
  repositoryCacheBudgetV1:()=>({partitions:{rust:{directory:"/cache/r"}}}),nativeRecomputableRetirementPendingV1:()=>false,
  repositoryLeaseDirectoryV1:()=>{touched++;throw Error("unexpected image operation");},
 };
 const run=loadProductFunctionsSyncV1(new URL("../../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts",import.meta.url),["reclaimImageIfQuiescentV1"],ports).reclaimImageIfQuiescentV1;
 const result=await run({capabilities:{}},{signal:stop.signal},"rust",undefined,{});
 expect(result).toMatchObject({outcome:"skipped",reason:"recovery-profile",beforeBytes:0,afterBytes:0});
 expect(touched).toBe(0);
});

test("the warden declares graph serving copies as bounded manual storage",()=>{
 const writer=diskRecoverySchema.definitions.Writers.const.find(row=>row.id==="graph-serving-copy");
 expect(writer).toMatchObject({class:"derivable",relief:"none",collector:"manual",root:"{workspace}/.cache/b/g/serving"});
 expect(writer!.bound.en).toContain("512 MiB");
 expect(writer!.bound.de).toContain("512 MiB");
});

test("the image measurement and collector child agree on the machine state directory",()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rm-"));roots.push(base);
 const workspace=join(base,"w"),state=join(parse(base).root,"semio-state-"+basename(base)),relative=".cache/b/r",directory=join(workspace,relative),backing=join(directory,"fixed.dmg");
 expect(existsSync(state)).toBe(false);
 mkdirSync(directory,{recursive:true});
 writeFileSync(backing,Buffer.alloc(4096,5));truncateSync(backing,16*MIB);
 const result=spawnSync(process.execPath,["--eval",`
 import {measureImagesV1} from ${JSON.stringify(new URL("../../🟦️.ts",import.meta.url).href)};
 import {graphCollectorEnvironmentV1} from ${JSON.stringify(new URL("../../../../../🧹️cache-gc/🚀️launch/🟦️.ts",import.meta.url).href)};
 const env=graphCollectorEnvironmentV1(process.env);
 const rows=measureImagesV1(${JSON.stringify(workspace)},undefined,{rust:{directory:${JSON.stringify(relative)}}});
 delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 const local=measureImagesV1(${JSON.stringify(workspace)},undefined,{rust:{directory:${JSON.stringify(relative)}}});
 console.log(JSON.stringify({state:env.SEMIO_MACHINE_STATE_DIRECTORY,rows,local}));
 `],{env:{...process.env,SEMIO_MACHINE_STATE_DIRECTORY:state},encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.status).toBe(0);
 const output=JSON.parse(result.stdout);expect(output.state).toBe(state);
 expect(output.rows).toEqual([]);
 const oracle=spawnSync("repo",["tools","exec","--light","python","--","-c","import json, os, sys; s=os.stat(sys.argv[1]); print(json.dumps([getattr(s,'st_blocks',0)*512,s.st_size]))",backing],{encoding:"utf8"});
 expect(oracle.status).toBe(0);
 const [allocated,size]=JSON.parse(oracle.stdout);
 expect(output.local).toEqual([{id:"rust",directory,device:lstatSync(backing).dev,mounted:false,allocatedBytes:allocated,usedBytes:0,slackBytes:0}]);
 expect(size).toBe(16*MIB);
 if(process.platform!=="win32")expect(allocated).toBeLessThan(size);
});

const hdiutil=(...args:string[])=>spawnSync("/usr/bin/hdiutil",args,{encoding:"utf8"});
const sha=(path:string)=>createHash("sha256").update(readFileSync(path)).digest("hex");
test.skipIf(process.platform!=="darwin")("a real synthetic image returns blocks through native reclaim while preserving identity and unit content",async()=>{
 const base=realpathSync(mkdtempSync(join(tmpdir(),"reclaim-law-")));roots.push(base);
 const directory=join(base,".cache","b","r"),mount=join(directory,"m"),image=join(directory,"fixed.dmg");mkdirSync(mount,{recursive:true});
 expect(hdiutil("create","-size","64m","-type","UDIF","-fs","Case-sensitive APFS","-volname","t","-quiet",image).status).toBe(0);
 expect(hdiutil("resize","-size","384m",image).status).toBe(0);
 const attach=()=>expect(hdiutil("attach",image,"-nobrowse","-noautoopen","-owners","on","-mountpoint",mount,"-quiet").status).toBe(0);
 attach();
 mkdirSync(join(mount,"u"));const keep:Record<string,string>={};
 for(let index=0;index<6;index++){const file=join(mount,"u","unit"+index+".rlib");writeFileSync(file,Buffer.from(("unit "+index+" ").repeat(150_000)));keep[file]=sha(file);}
 for(let index=0;index<4;index++)expect(spawnSync("/bin/dd",["if=/dev/urandom","of="+join(mount,"f"+index),"bs=1m","count=40"],{stdio:"ignore"}).status).toBe(0);
 spawnSync("/bin/sync");for(let index=0;index<4;index++)rmSync(join(mount,"f"+index));spawnSync("/bin/sync");await new Promise(done=>setTimeout(done,2500));
 const before=lstatSync(image);const stale=before.blocks*512;expect(stale).toBeGreaterThan(140*MIB);
 expect(hdiutil("detach",mount,"-quiet").status).toBe(0);
 const run=async(program:string,args:readonly string[])=>{const result=spawnSync(program,[...args],{encoding:"utf8"});if(result.status!==0)throw Error(program+": "+result.stderr);return result.stdout;};
 let reclaimedBytes=0;
 const outcome=await reclaimNativeImageV1(createNativeImageDarwinReclaimPortV1({image,cwd:directory,run}),{check:()=>{}});
 reclaimedBytes=outcome.beforeBytes-outcome.afterBytes;
 expect(outcome.settled).toBe(true);
 const after=lstatSync(image);expect(after.blocks*512).toBeLessThan(stale-100*MIB);expect(reclaimedBytes).toBeGreaterThan(100*MIB);
 expect(after.size).toBe(before.size);expect(after.ino).toBe(before.ino);
 expect(hdiutil("info").stdout).not.toContain(image);
 attach();
 try{for(const [file,digest] of Object.entries(keep))expect(sha(file)).toBe(digest);}finally{hdiutil("detach",mount,"-quiet");}
},240_000);
