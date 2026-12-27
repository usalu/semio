import{detachTestMountV1}from"../../../../../../💿️image-detach/🧪️tests/🧰️helper/🟦️.ts";
/** 🧩️ Tests for the sharded images of a cache partition: selection against an independent oracle, aggregation, the ledger, per-image reclaim with lease isolation, the path budget and, on macOS, two real scratch shards whose freed blocks return one by one. */
import{test,expect}from"bun:test";
import{spawnSync}from"node:child_process";
import{closeSync,existsSync,lstatSync,mkdirSync,mkdtempSync,openSync,readFileSync,readdirSync,realpathSync,rmSync,statfsSync,writeFileSync,writeSync}from"node:fs";
import{join,posix,win32}from"node:path";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{testPythonV1}from"../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{acquireResourceLease}from"../../../../../../🔒️leases/🟦️.ts";
import{createNativeImageDarwinKickPortV1,nativeImageKickBackoffUntilV1,type NativeImageKickPortV1}from"../../👟️kick/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import{appendNativeImageShardEventV1,nativeImageHostFloorBytesV1,createNativeImageShardDarwinLifecycleV1,dismantleNativeImageShardsV1,ensureNativeImageShardV1,measureNativeImageShardFreeV1,measureNativeImageShardRootV1,measureNativeImageShardV1,nativeImageShardPartitionOfV1,nativeImageShardPathV1,nativeImageShardVolumeFactsV1,nativeImageShardAdmissionV1,nativeImageShardAggregateV1,nativeImageShardBirthEventV1,nativeImageShardCapBytesV1,nativeImageShardCapacityV1,nativeImageShardCommittedBytesV1,nativeImageShardWantBytesV1,nativeImageShardSizedBytesV1,nativeImageShardGrowTargetV1,growNativeImageShardV1,nativeImageShardOvercommittedTextV1,nativeImageShardFoldV1,nativeImageShardHomeLayoutV1,nativeImageShardIdV1,nativeImageShardKeyV1,nativeImageShardLayoutV1,nativeImageShardLayoutsV1,nativeImageShardMountedV1,nativeImageShardMountPointV1,nativeImageShardRowV1,nativeImageShardPathBudgetV1,nativeImageShardPartialTextV1,nativeImageShardReclaimDueV1,nativeImageShardRefusedTextV1,nativeImageShardSelectV1,reclaimLeakedNativeImageShardsV1,nativeImageShardSupportedV1,readNativeImageShardLedgerV1,reclaimNativeImageShardsV1,repairNativeImageShardsV1,requireNativeImageShardRuleV1,retireNativeImageShardV1,NATIVE_IMAGE_SHARD_V1,type NativeImageShardBornEventV1,type NativeImageShardEventV1,type NativeImageShardLayoutV1,type NativeImageShardLifecycleV1,type NativeImageShardRuleV1,type NativeImageShardStateV1}from"../🟦️.ts";
const MiB=1048576,GiB=1073741824,env={PATH:"/usr/bin:/bin:/usr/sbin:/sbin",LANG:"C",LC_ALL:"C"};
const rule=corpus.rule as NativeImageShardRuleV1;
const same=(actual:unknown,expected:unknown)=>expect(actual).toEqual(expected);
const oracle=(...args:string[])=>{
 const python=testPythonV1();if(python===null)throw Error("Python required by the shard oracle");
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),...args],{encoding:"utf8"});
 if(result.status!==0)throw result.error??Error(result.stderr);return result.stdout.trim();
};
const answers=JSON.parse(oracle("answers",join(import.meta.dir,"🔣️.json")));
const stateOf=(rows:readonly{id:string;key:string;root:number;path?:string;capacityBytes:number}[]):NativeImageShardStateV1=>new Map(rows.map(row=>[row.id,{...row,path:row.path??rule.roots[row.root]!.prefix+"/"+row.key}]));
test("the corpus is schema-valid and the declared rule is closed",()=>{
 expect(validateJsonSchemaSubset(schema.definitions.Corpus,corpus,schema)).toEqual([]);expect(requireNativeImageShardRuleV1(corpus.rule)).toEqual(corpus.rule);
});
test("the shard key and id of every corpus path equal the independent oracle and a few hand-checked answers",()=>{
 const ours=corpus.keys.map(row=>{const found=nativeImageShardKeyV1(rule,row.path);return{path:row.path,root:found?.root??null,key:found?.key??null,id:found?.id??null};});
 expect(ours).toEqual(answers.keys);expect(ours).toEqual(corpus.keys);
 const by=(path:string)=>ours.find(row=>row.path===path)!;
 expect(by("u/l/pcab777/t/x")).toEqual({path:"u/l/pcab777/t/x",root:0,key:"pcab777",id:"pcab777"});
 expect(by("u/l").key).toBeNull();expect(by("u/l/UPPER").key).toBeNull();expect(by("u/l/abcdefghijklm").key).toBeNull();expect(by("cargo/home").key).toBeNull();expect(by("../u/l/abc").key).toBeNull();
 expect(by("j/0123456789abcdef0123/node_modules").id).toBe(oracle("id","0123456789abcdef0123"));expect(by("j/0123456789abcdef0123/node_modules").id).toMatch(/^x[0-9a-f]{11}$/u);
 expect(nativeImageShardIdV1("0123456789abcdef0123")).toBe("x1bd8fd47297");
});
test("the capacity at birth equals the oracle: the cap and the host share bound it, the working set with headroom floors it",()=>{
 const ours=corpus.capacity.map(row=>{const made=nativeImageShardCapacityV1(row.platform,rule,{needBytes:row.need,hostFreeBytes:row.hostFreeBytes});return"capacityBytes"in made?made.capacityBytes:null;});
 expect(ours).toEqual(answers.capacity);expect(ours).toEqual(corpus.capacity.map(row=>row.capacityBytes));
 expect(nativeImageShardCapBytesV1("darwin")).toBe(2**35);for(const platform of["linux","win32","freebsd"])expect(nativeImageShardCapBytesV1(platform)).toBe(0);
 expect(nativeImageShardCapBytesV1("darwin",{maximumImageBytes:8*GiB})).toBe(8*GiB);expect(nativeImageShardCapBytesV1("darwin",{maximumImageBytes:99*GiB})).toBe(2**35);
 expect(nativeImageShardCapacityV1("darwin",rule,{needBytes:8*GiB,hostFreeBytes:nativeImageHostFloorBytesV1(rule.volumeBytes)+13*GiB})).toEqual({capacityBytes:13*GiB});expect(nativeImageShardCapacityV1("darwin",rule,{needBytes:8*GiB,hostFreeBytes:20*GiB})).toMatchObject({refused:"host-free"});
 expect(nativeImageShardCapacityV1("darwin",rule,{needBytes:40*GiB,hostFreeBytes:900*GiB})).toEqual({refused:"cap"});expect(nativeImageShardCapacityV1("darwin",rule,{needBytes:8*GiB,hostFreeBytes:10*GiB})).toMatchObject({refused:"host-free"});
});
test("the capacity a shard is born with follows the measured need and the growth target of a filling image equals the oracle, bounded by cap, host and commitment room",()=>{
 expect(corpus.sizing.map(row=>nativeImageShardSizedBytesV1(row.platform,rule,{needBytes:row.need,...row.measuredBytes===null?{}:{measuredBytes:row.measuredBytes}}))).toEqual(answers.sizing);expect(answers.sizing).toEqual(corpus.sizing.map(row=>row.sizedBytes));
 const ours=corpus.growth.map(row=>nativeImageShardGrowTargetV1(row.platform,rule,{capacityBytes:row.capacityBytes,usedBytes:row.usedBytes,hostFreeBytes:row.hostFreeBytes,...row.measuredBytes===null?{}:{measuredBytes:row.measuredBytes},...row.budgetRoomBytes===null?{}:{budgetRoomBytes:row.budgetRoomBytes}}));
 expect(ours).toEqual(answers.growth);expect(answers.growth).toEqual(corpus.growth.map(row=>row.targetBytes));
 expect(ours.filter(row=>row!==null).length).toBe(4);expect(ours.every(row=>row===null||row%GiB===0)).toBe(true);
 for(const[index,row]of corpus.growth.entries())if(ours[index]!==null&&row.platform==="darwin")expect(ours[index]).toBeLessThanOrEqual(nativeImageShardCapBytesV1("darwin"));
});
test("a shard is born at its measured need, grows once its need outgrows it, logs the growth and is mounted again whatever the grow does",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"grow-")),log:string[]=[],lock=serial();
 let failGrow=false;
 const lifecycle={create:async(layout:NativeImageShardLayoutV1,bytes:number)=>{log.push("create "+layout.id+" "+bytes/GiB);},attach:async(layout:NativeImageShardLayoutV1)=>{log.push("attach "+layout.id);},detach:async()=>{},retire:async()=>{},resize:async(layout:NativeImageShardLayoutV1,bytes:number)=>{log.push("grow "+layout.id+" "+bytes/GiB);if(failGrow)throw Error("busy");}}as unknown as NativeImageShardLifecycleV1;
 try{
  const born=await ensureNativeImageShardV1({directory,rule,platform:"darwin",path:"u/l/lanexx",hostFreeBytes:()=>400*GiB,measuredNeedBytes:()=>3*GiB,now:()=>1,lifecycle,lock});
  expect(born).toMatchObject({kind:"birth",capacityBytes:10*GiB});
  const wide=await ensureNativeImageShardV1({directory,rule,platform:"darwin",path:"u/l/laneyy",hostFreeBytes:()=>400*GiB,measuredNeedBytes:()=>20*GiB,now:()=>2,lifecycle,lock});
  expect(wide).toMatchObject({kind:"birth",capacityBytes:25*GiB});
  const base={directory,rule,platform:"darwin",now:()=>3,lifecycle,lock};
  const idle=await growNativeImageShardV1({...base,id:"lanexx",measure:()=>({usedBytes:GiB,hostFreeBytes:400*GiB}),measuredNeedBytes:()=>3*GiB});expect(idle).toBeNull();
  failGrow=true;await expect(growNativeImageShardV1({...base,id:"lanexx",measure:()=>({usedBytes:9*GiB,hostFreeBytes:400*GiB})})).rejects.toThrow("busy");
  expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).get("lanexx")?.capacityBytes).toBe(10*GiB);
  failGrow=false;const grown=await growNativeImageShardV1({...base,id:"lanexx",measure:()=>({usedBytes:9*GiB,hostFreeBytes:400*GiB})});
  expect(grown).toBe(12*GiB);expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).get("lanexx")?.capacityBytes).toBe(12*GiB);
  expect(await growNativeImageShardV1({...base,id:"lanexx",measure:()=>({usedBytes:9*GiB,hostFreeBytes:400*GiB})})).toBeNull();
  expect(await growNativeImageShardV1({...base,id:"nobody",measure:()=>({usedBytes:9*GiB,hostFreeBytes:400*GiB})})).toBeNull();
  expect(log).toEqual(["create lanexx 10","attach lanexx","create laneyy 25","attach laneyy","grow lanexx 12","grow lanexx 12"]);
  const events=readNativeImageShardLedgerV1(directory);expect(events.map(row=>row.type)).toEqual(["born","born","grown"]);
  expect(()=>nativeImageShardFoldV1([{type:"grown",id:"zz",capacityBytes:2*GiB,atMs:1}])).toThrow("live-image-shard-required-to-grow");
  expect(()=>nativeImageShardFoldV1([{type:"grown",id:"zz",capacityBytes:GiB-1,atMs:1}as NativeImageShardEventV1])).toThrow("closed-image-shard-event-required");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the host-wide commitment room bounds every birth and growth over all roots: a birth above it is refused, one within it is cut to it, a growth stops at it",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"host-room-")),log:string[]=[],lock=serial();
 const lifecycle={create:async(layout:NativeImageShardLayoutV1,bytes:number)=>{log.push("create "+layout.id+" "+bytes/GiB);},attach:async()=>{},detach:async()=>{},retire:async()=>{},resize:async(layout:NativeImageShardLayoutV1,bytes:number)=>{log.push("grow "+layout.id+" "+bytes/GiB);}}as unknown as NativeImageShardLifecycleV1;
 try{
  const live=stateOf([]);
  expect(nativeImageShardSelectV1({rule,platform:"darwin",live,path:"u/l/lanexx",hostFreeBytes:400*GiB,hostRoomBytes:4*GiB})).toMatchObject({kind:"refused",reason:"commitment"});
  expect(nativeImageShardSelectV1({rule,platform:"darwin",live,path:"u/l/lanexx",hostFreeBytes:400*GiB,hostRoomBytes:40*GiB})).toMatchObject({kind:"birth",capacityBytes:32*GiB});
  expect(nativeImageShardSelectV1({rule,platform:"darwin",live,path:"u/l/lanexx",hostFreeBytes:400*GiB,hostRoomBytes:20*GiB})).toMatchObject({kind:"birth",capacityBytes:20*GiB});
  expect(()=>nativeImageShardBirthEventV1({rule,platform:"darwin",live,key:"lanexx",root:0,capacityBytes:20*GiB,atMs:1,hostRoomBytes:19*GiB})).toThrow("image-shard-capacity-within-the-host-commitment");
  const refused=await ensureNativeImageShardV1({directory,rule,platform:"darwin",path:"u/l/lanexx",hostFreeBytes:()=>400*GiB,hostRoomBytes:()=>4*GiB,now:()=>1,lifecycle,lock});
  expect(refused).toMatchObject({kind:"refused",reason:"commitment"});expect(log).toEqual([]);
  const born=await ensureNativeImageShardV1({directory,rule,platform:"darwin",path:"u/l/lanexx",hostFreeBytes:()=>400*GiB,hostRoomBytes:()=>14*GiB,measuredNeedBytes:()=>3*GiB,now:()=>2,lifecycle,lock});
  expect(born).toMatchObject({kind:"birth",capacityBytes:10*GiB});
  const base={directory,rule,platform:"darwin",now:()=>3,lifecycle,lock,measure:()=>({usedBytes:9*GiB,hostFreeBytes:400*GiB})};
  expect(await growNativeImageShardV1({...base,id:"lanexx",hostRoomBytes:()=>0})).toBeNull();
  expect(await growNativeImageShardV1({...base,id:"lanexx",hostRoomBytes:()=>GiB})).toBe(11*GiB);
  expect(await growNativeImageShardV1({...base,id:"lanexx",hostRoomBytes:()=>64*GiB,measure:()=>({usedBytes:30*GiB,hostFreeBytes:400*GiB})})).toBe(32*GiB);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("retiring a shard whose files are gone and whose mount point now holds home-volume content finishes and keeps that content (2026-11-29: the stale cargo shard at the Cargo home blocked every dismantle)",async()=>{
 const {mkdtempSync,mkdirSync,writeFileSync,existsSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path");
 const directory=mkdtempSync(join(tmpdir(),"shard-retire-")),layout=nativeImageShardLayoutV1(directory,{id:"cargo",key:"cargo",path:"cargo"});
 mkdirSync(join(layout.mountPoint,"home"),{recursive:true});writeFileSync(join(layout.mountPoint,"home","config.toml"),"x");
 const lifecycle=createNativeImageShardDarwinLifecycleV1({run:async()=>{throw Error("no command may run for an unmounted shard");}});
 await lifecycle.retire(layout);
 expect(existsSync(layout.directory)).toBe(false);
 expect(existsSync(join(layout.mountPoint,"home","config.toml"))).toBe(true);
 const empty=nativeImageShardLayoutV1(directory,{id:"pz",key:"pz",path:"u/l/pz"});mkdirSync(empty.mountPoint,{recursive:true});
 await lifecycle.retire(empty);
 expect(existsSync(empty.mountPoint),"an empty mount point of the shard goes with it").toBe(false);
});

test("dismantling retires every idle shard whole, stops at a busy one without forcing it, and leaves a capsule without shard entries once all are gone",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"dismantle-")),log:string[]=[],lock=serial();
 let busy="pb";
 const lifecycle={retire:async(layout:NativeImageShardLayoutV1)=>{if(layout.id===busy)throw Error("busy");log.push("retire "+layout.id);}}as unknown as NativeImageShardLifecycleV1;
 try{
  mkdirSync(join(directory,"s"));
  for(const id of["pc","pa","pb"])appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path:"u/l/"+id,capacityBytes:GiB,atMs:1});
  const first=await dismantleNativeImageShardsV1({directory,now:()=>2,lifecycle,lock});
  expect(first).toEqual({retired:["pa"],clean:false});expect([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).keys()].sort()).toEqual(["pb","pc"]);expect(existsSync(join(directory,"s"))).toBe(true);
  busy="";const second=await dismantleNativeImageShardsV1({directory,now:()=>3,lifecycle,lock});
  expect(second).toEqual({retired:["pb","pc"],clean:true});expect(log).toEqual(["retire pa","retire pb","retire pc"]);
  expect(existsSync(join(directory,"s"))).toBe(false);expect(existsSync(join(directory,NATIVE_IMAGE_SHARD_V1.ledgerFile))).toBe(false);
  expect(await dismantleNativeImageShardsV1({directory,now:()=>4,lifecycle,lock})).toEqual({retired:[],clean:true});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
const ledgerRows=(directory:string)=>{
 const python=testPythonV1();if(python===null)throw Error("Python required by the shard oracle");
 const row=spawnSync(python,["-I","-c","import json,sys\nprint(json.dumps([[r['type'],r['id']] for r in map(json.loads,filter(str.strip,open(sys.argv[1])))]))",join(directory,NATIVE_IMAGE_SHARD_V1.ledgerFile)],{encoding:"utf8"});
 if(row.status!==0)throw Error(row.stderr);return JSON.parse(row.stdout)as string[][];
};
test("a birth is logged before its image exists, and a failed or cancelled birth retires itself, so no image is left without a ledger line",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"birth-")),log:string[]=[],lock=serial();
 let fail:"create"|"attach"|"none"="create",seen:string[][]=[];
 const lifecycle={
  create:async(layout:NativeImageShardLayoutV1)=>{seen=ledgerRows(directory);log.push("create "+layout.id);if(fail==="create")throw Error("killed");},
  attach:async(layout:NativeImageShardLayoutV1)=>{log.push("attach "+layout.id);if(fail==="attach")throw Error("cancelled");},
  detach:async()=>{},retire:async(layout:NativeImageShardLayoutV1)=>{log.push("retire "+layout.id);},resize:async()=>{}
 }as unknown as NativeImageShardLifecycleV1;
 const ensure=(path:string)=>ensureNativeImageShardV1({directory,rule,platform:"darwin",path,hostFreeBytes:()=>400*GiB,now:()=>1,lifecycle,lock});
 try{
  await expect(ensure("u/l/lanexx")).rejects.toThrow("killed");
  expect(seen).toEqual([["born","lanexx"]]);expect(log).toEqual(["create lanexx","retire lanexx"]);expect(ledgerRows(directory)).toEqual([["born","lanexx"],["retired","lanexx"]]);
  fail="attach";await expect(ensure("u/l/laneyy")).rejects.toThrow("cancelled");
  expect(ledgerRows(directory)).toEqual([["born","lanexx"],["retired","lanexx"],["born","laneyy"],["retired","laneyy"]]);expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).size).toBe(0);
  fail="none";expect(await ensure("u/l/lanexx")).toMatchObject({kind:"birth"});expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).has("lanexx")).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a macOS shard is seeded for silent first mount, grown sparsely, and releases its seed",async()=>{
 const calls:string[][]=[],directory=mkdtempSync(join(testScratchRootV1("shard"),"sparse-"));
 let seed="";
 try{
  const lifecycle=createNativeImageShardDarwinLifecycleV1({run:async(program,args)=>{
   calls.push([program,...args]);
   if(args[0]==="create"){
    seed=args[args.indexOf("-srcfolder")+1]!;
    expect(JSON.parse(oracle("markers",seed))).toEqual([true,true]);
   }
   return"";
  },backingHeld:async()=>false});
  const layout=nativeImageShardLayoutV1(directory,{id:"lanexx",key:"lanexx",path:"u/l/lanexx"});
  await lifecycle.create(layout,16*GiB);
  expect(calls.map(call=>call[0])).toEqual(["/usr/bin/hdiutil","/usr/bin/hdiutil"]);
  expect(calls.map(call=>[call[1],call[call.indexOf("-size")+1]])).toEqual([["create","64m"],["resize","16384m"]]);
  expect(calls[1]!.at(-1)).toBe(layout.image);
  expect(existsSync(seed)).toBe(false);
  const failed=createNativeImageShardDarwinLifecycleV1({run:async(_program,args)=>{
   seed=args[args.indexOf("-srcfolder")+1]!;
   expect(JSON.parse(oracle("markers",seed))).toEqual([true,true]);
   throw Error("cancelled");
  },backingHeld:async()=>false});
  await expect(failed.create(layout,16*GiB)).rejects.toThrow("cancelled");
  expect(existsSync(seed)).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a shard is stretched only once its backing is free: held twice, then free, on an injected probe and clock",async()=>{
 const log:string[]=[],directory=mkdtempSync(join(testScratchRootV1("shard"),"held-")),states=[true,true,false];
 try{
  const lifecycle=createNativeImageShardDarwinLifecycleV1({run:async(_program,args)=>{log.push(args[0]!);return"";},sleep:async milliseconds=>{log.push("sleep "+milliseconds);},backingHeld:async()=>{log.push("probe");return states.shift()??false;}});
  await lifecycle.create(nativeImageShardLayoutV1(directory,{id:"lanexx",key:"lanexx",path:"u/l/lanexx"}),16*GiB);
  expect(log).toEqual(["create","probe","sleep 250","probe","sleep 250","probe","resize"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("leaked shards are reclaimed: an unmounted unheld shard is retired and logged, a directory without a live ledger line is removed, a held one stays",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"reclaim-")),log:string[]=[],lock=serial(),held=new Set(["pheld00","pgone00"]);
 const lifecycle={retire:async(layout:NativeImageShardLayoutV1)=>{log.push("retire "+layout.id);rmSync(layout.directory,{recursive:true,force:true});}}as unknown as NativeImageShardLifecycleV1;
 try{
  for(const id of["pdead00","pheld00","pold000"]){appendNativeImageShardEventV1(directory,{type:"born",id,key:id,root:0,path:"u/l/"+id,capacityBytes:GiB,atMs:1});mkdirSync(join(directory,"s",id),{recursive:true});}
  appendNativeImageShardEventV1(directory,{type:"retired",id:"pold000",atMs:2});
  for(const id of["pnolog0","pgone00","pold000"])mkdirSync(join(directory,"s",id),{recursive:true});
  mkdirSync(join(directory,"s","NOT-AN-ID"),{recursive:true});
  const out=await reclaimLeakedNativeImageShardsV1({directory,now:()=>9,lifecycle,lock,pathOf:id=>"u/l/"+id,guard:layout=>held.has(layout.id)?undefined:()=>{log.push("release "+layout.id);}});
  expect(out).toEqual({retired:["pdead00"],removed:["pnolog0","pold000"]});
  expect(log).toEqual(["retire pdead00","release pdead00","retire pnolog0","release pnolog0","retire pold000","release pold000"]);
  expect(readdirSync(join(directory,"s")).sort()).toEqual(["NOT-AN-ID","pgone00","pheld00"]);
  expect(ledgerRows(directory).slice(-1)).toEqual([["retired","pdead00"]]);expect([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).keys()]).toEqual(["pheld00"]);
  expect(await reclaimLeakedNativeImageShardsV1({directory,now:()=>10,lifecycle,lock,pathOf:id=>"u/l/"+id,guard:()=>()=>{}})).toEqual({retired:["pheld00"],removed:["pgone00"]});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the macOS cap is the measured limit of the trim: no image of any declared platform and rule exceeds what its platform can return",()=>{
 const limit=NATIVE_IMAGE_SHARD_V1.maximumImageBytes;expect(limit.darwin).toBe(34359738368);
 for(const row of corpus.capacity){const made=nativeImageShardCapacityV1(row.platform,rule,{needBytes:row.need,hostFreeBytes:row.hostFreeBytes});if("capacityBytes"in made)expect(made.capacityBytes).toBeLessThanOrEqual(nativeImageShardCapBytesV1(row.platform));}
 const total=96*GiB,shards=Math.ceil(total/limit.darwin);expect(shards).toBe(3);expect(Math.ceil(36*GiB/limit.darwin)).toBe(2);
});
test("shard selection equals the oracle on every case: disabled rules and unsupported platforms stay home, a live key is reused, a new key is born, collisions and host shortage are refused",()=>{
 const ours=corpus.selection.map(row=>nativeImageShardSelectV1({rule:{...rule,enabled:row.enabled},platform:row.platform,live:stateOf(row.live),path:row.path,hostFreeBytes:row.hostFreeBytes}));
 expect(ours).toEqual(answers.selection);same(ours,corpus.selection.map(row=>row.decision));
 expect(ours.map(row=>row.kind)).toEqual(["existing","birth","refused","home","home","home","refused","home","birth"]);
 expect(nativeImageShardSupportedV1("darwin")).toBe(true);expect(nativeImageShardSupportedV1("linux")).toBe(false);expect(nativeImageShardSupportedV1("win32")).toBe(false);
 const full=stateOf(Array.from({length:256},(_,index)=>({id:"a"+index.toString(36).padStart(3,"0"),key:"a"+index.toString(36).padStart(3,"0"),root:0,capacityBytes:GiB})));
 expect(nativeImageShardSelectV1({rule,platform:"darwin",live:full,path:"u/l/zzzz",hostFreeBytes:900*GiB})).toMatchObject({kind:"refused",reason:"shard-limit"});
 expect(nativeImageShardSelectV1({rule,platform:"darwin",live:full,path:"u/l/a001/x",hostFreeBytes:900*GiB})).toMatchObject({kind:"existing"});
});
test("the commitment budget of a root equals the oracle: births shrink to the room the budget leaves, a root never declares more than its budget, other roots do not count",()=>{
 const ours=corpus.commitment.map(row=>nativeImageShardSelectV1({rule,platform:"darwin",live:stateOf(row.live),path:row.path,hostFreeBytes:row.hostFreeBytes,budgetBytes:row.budgetBytes}));
 expect(ours).toEqual(answers.commitment);same(ours,corpus.commitment.map(row=>row.decision));
 expect(ours.map(row=>row.kind)).toEqual(["birth","birth","refused","birth","refused","existing"]);
 for(const[index,row]of corpus.commitment.entries()){const decision=ours[index]!;if(decision.kind==="birth")expect(nativeImageShardCommittedBytesV1(stateOf(row.live),0)+decision.capacityBytes,row.name).toBeLessThanOrEqual(row.budgetBytes);}
 const live=stateOf(corpus.commitment[0]!.live);
 expect(nativeImageShardCommittedBytesV1(live)).toBe(20*GiB);expect(nativeImageShardCommittedBytesV1(live,1)).toBe(0);
 expect(nativeImageShardWantBytesV1(rule,8*GiB)).toBe(10*GiB);expect(nativeImageShardWantBytesV1(rule,1)).toBe(GiB);
 expect(nativeImageShardSelectV1({rule,platform:"darwin",live,path:"u/l/pnew1",hostFreeBytes:100*GiB})).toMatchObject({kind:"birth",capacityBytes:32*GiB});
 expect(nativeImageShardCapacityV1("darwin",rule,{needBytes:8*GiB,hostFreeBytes:100*GiB,budgetRoomBytes:-5})).toEqual({refused:"budget"});
 expect(()=>nativeImageShardBirthEventV1({rule,platform:"darwin",live,key:"pnew1",root:0,capacityBytes:32*GiB,atMs:1,budgetBytes:40*GiB})).toThrow("image-shard-capacity-within-the-commitment-budget");
 expect(nativeImageShardBirthEventV1({rule,platform:"darwin",live,key:"pnew1",root:0,capacityBytes:20*GiB,atMs:1,budgetBytes:40*GiB})).toMatchObject({type:"born",id:"pnew1",capacityBytes:20*GiB});
 for(const language of["en","de"]as const)expect(nativeImageShardOvercommittedTextV1(language,{key:"pnew1",partition:"rust",committed:"30 GiB",budget:"40 GiB",need:"10 GiB"})).toContain("30 GiB");
});
test("selection is stable: the same key always selects the same image whatever its path below, and different keys select different images",()=>{
 const keys=["pcab777","pec11e9","abc","a0b1c2d3e4f5"],ids=new Set<string>();
 for(const key of keys){const found=new Set(["","/t","/t/x86_64/debug","/lane.json"].map(tail=>nativeImageShardKeyV1(rule,"u/l/"+key+tail)?.id));expect(found.size).toBe(1);ids.add([...found][0]!);}
 expect(ids.size).toBe(keys.length);
 for(let n=0;n<500;n++){const key=(n*2654435761>>>0).toString(36).slice(0,12);expect(nativeImageShardKeyV1(rule,"u/l/"+key+"/x")?.id).toBe(key);}
 const hashed=Array.from({length:500},(_,n)=>(n*40503>>>0).toString(16).padStart(20,"0"));expect(hashed.map(key=>nativeImageShardKeyV1(rule,"j/"+key)?.id)).toEqual(JSON.parse(oracle("ids",...hashed)));
});
test("a rule with overlapping roots or an unanchored pattern is refused",()=>{
 const root=(prefix:string,pattern="^[a-z]+$")=>({prefix,pattern,needBytes:GiB});
 const make=(roots:ReturnType<typeof root>[])=>({enabled:true,headroomPercent:0,roots});
 expect(()=>requireNativeImageShardRuleV1(make([root("u/l"),root("u")]))).toThrow("disjoint-shard-roots-required-and");
 expect(()=>requireNativeImageShardRuleV1(make([root(""),root("j")]))).toThrow("disjoint-shard-roots-required-and");
 expect(()=>requireNativeImageShardRuleV1(make([root("u/l","[a-z]+")]))).toThrow("anchored-shard-key-pattern-required");
 expect(requireNativeImageShardRuleV1(make([root("u/l"),root("u","^(sealed|w)$"),root("","^(cargo|components)$")])).roots.length).toBe(3);
 expect(()=>requireNativeImageShardRuleV1({...make([root("u/l")]),extra:1})).toThrow("closed-image-shard-rule-required");
 expect(requireNativeImageShardRuleV1(make([root("u/l"),root("j")])).roots.length).toBe(2);
});
test("the layout mounts every shard at the logical path of its key, so no path below it changes or grows, and every image has its own lease",()=>{
 const directory="/ws/store/b/r",layouts=nativeImageShardLayoutsV1(directory,stateOf([{id:"pcab777",key:"pcab777",root:0,capacityBytes:GiB},{id:"x1bd8fd47297",key:"0123456789abcdef0123",root:1,capacityBytes:GiB}]),"posix");
 expect(layouts.map(row=>row.id)).toEqual(["home","pcab777","x1bd8fd47297"]);
 const logical=(path:string)=>posix.join(directory,"m",path);
 expect(layouts[1]!.mountPoint).toBe(logical("u/l/pcab777"));expect(layouts[2]!.mountPoint).toBe(logical("j/0123456789abcdef0123"));expect(layouts[0]!.mountPoint).toBe(logical(""));
 const file="u/l/pcab777/t/x86_64-unknown-linux-gnu/debug/deps/libx.rlib";expect(posix.join(layouts[1]!.mountPoint,file.split("/").slice(3).join("/")).length).toBe(logical(file).length);
 expect(new Set(layouts.map(row=>row.leaseResource)).size).toBe(3);expect(layouts[0]!.leaseResource).toBe("native-fixed-image:"+directory);
 expect(layouts[1]!.leaseResource).toBe("native-fixed-image:"+directory+"/s/pcab777");expect(layouts[1]!.image).toBe(directory+"/s/pcab777/fixed.dmg");
 expect(nativeImageShardLayoutV1("C:\\ws\\.cache\\b\\r",{id:"pcab777",key:"pcab777",path:"u/l/pcab777"},"win32").mountPoint).toBe("C:\\ws\\.cache\\b\\r\\m\\u\\l\\pcab777");
});
test("the path budget of the files a shard adds equals the oracle and every fitting directory keeps every owned path within 256 characters",()=>{
 const ours=corpus.paths.map(row=>{const budget=nativeImageShardPathBudgetV1(row.directory,row.id,row.flavor as"posix"|"win32");return{flavor:row.flavor,directory:row.directory,id:row.id,longest:budget.longest,maximumDirectoryCharacters:budget.maximumDirectoryCharacters,fits:budget.fits};});
 expect(ours).toEqual(corpus.paths);expect(ours.map(({longest,maximumDirectoryCharacters,fits})=>({longest,maximumDirectoryCharacters,fits}))).toEqual(answers.paths);
 for(const row of ours)expect(row.fits).toBe(row.directory.length<=row.maximumDirectoryCharacters);
 for(const flavor of["posix","win32"]as const){
  const path=flavor==="win32"?win32:posix,max=nativeImageShardPathBudgetV1(path.join(path.sep,"x"),"pcab777",flavor).maximumDirectoryCharacters;
  for(const id of["a","pcab777","x1bd8fd47297"]){const edge=path.join(path.sep,"a".repeat(nativeImageShardPathBudgetV1(path.sep+"x",id,flavor).maximumDirectoryCharacters-1));expect(nativeImageShardPathBudgetV1(edge,id,flavor).fits).toBe(true);expect(nativeImageShardPathBudgetV1(edge,id,flavor).longest).toBeLessThanOrEqual(256);expect(nativeImageShardPathBudgetV1(edge+"a",id,flavor).fits).toBe(false);expect(nativeImageShardPathBudgetV1(edge+"a",id,flavor).longest).toBe(257);}
  expect(max).toBeGreaterThan(200);
 }
 expect(NATIVE_IMAGE_SHARD_V1.pathBudgetCharacters).toBe(256);
});
test("aggregation adds the images up and counts the free bytes of one host volume once, equal to the oracle",()=>{
 const ours=corpus.aggregate.map(row=>nativeImageShardAggregateV1(row.rows));expect(ours).toEqual(answers.aggregate);expect(ours).toEqual(corpus.aggregate.map(row=>row.total));
 const shared=corpus.aggregate[1]!.total;expect(shared.freeBytes).toBe(30*GiB);expect(shared.capacityBytes).toBe(64*GiB);expect(shared.slackBytes).toBe(23*GiB);
 expect(corpus.aggregate[3]!.total.freeBytes).toBe(15*GiB+20*GiB);expect(corpus.aggregate[4]!.total.slackBytes).toBe(0);expect(corpus.aggregate[5]!.total.shards).toBe(0);
});
test("the upfront admission over all images equals the oracle: slack is credited, a new shard adds its birth allocation, volumes are judged separately",()=>{
 const ours=corpus.admission.map(row=>{const made=nativeImageShardAdmissionV1(row.rows,row.reserveBytes,row.slackCreditBasisPoints);return{volumes:made.volumes,shortfallBytes:made.shortfallBytes};});
 expect(ours).toEqual(answers.admission);same(ours,corpus.admission.map(row=>({volumes:row.volumes,shortfallBytes:row.shortfallBytes})));
 expect(corpus.admission[0]!.shortfallBytes).toBe(0);expect(corpus.admission[2]!.shortfallBytes).toBe(NATIVE_IMAGE_SHARD_V1.birthAllocationBytes);expect(corpus.admission[3]!.shortfallBytes).toBe(9*GiB);expect(corpus.admission[4]!.shortfallBytes).toBe(0);
});
test("the due decision of a reclaim pass equals the oracle for every image",()=>{
 const ours=corpus.reclaim.map(row=>nativeImageShardReclaimDueV1(row.rule,row.facts));expect(ours).toEqual(answers.reclaim);expect(ours).toEqual(corpus.reclaim.map(row=>row.due));
});
const born=(key:string,at=1,root=0,capacityBytes=GiB):NativeImageShardBornEventV1=>({type:"born",id:nativeImageShardIdV1(key),key,root,path:"u/l/"+key,capacityBytes,atMs:at});
test("the event log folds into the live shards: births are idempotent, a foreign key under a live id and the retirement of an unknown shard are errors",()=>{
 expect([...nativeImageShardFoldV1([born("abc"),born("def"),{type:"retired",id:"abc",atMs:3}]).keys()]).toEqual(["def"]);
 expect(nativeImageShardFoldV1([born("abc"),born("abc",2)]).size).toBe(1);
 expect(()=>nativeImageShardFoldV1([born("abc"),{...born("zzz"),id:"abc"}])).toThrow("image-shard-id-belongs-to");expect(()=>nativeImageShardFoldV1([{type:"retired",id:"abc",atMs:1}])).toThrow("live-image-shard-required-to-retire");
 expect(()=>nativeImageShardFoldV1([{type:"born",id:"A",key:"k",root:0,path:"u/l/k",capacityBytes:GiB,atMs:1}]as never)).toThrow("closed-image-shard-event-required");expect(nativeImageShardFoldV1([born("abc"),{type:"retired",id:"abc",atMs:3},born("abc",4)]).size).toBe(1);
});
test("a birth event is validated against the rule, the cap and the limits, and the ledger file survives a torn last line",()=>{
 const live=nativeImageShardFoldV1([born("abc")]),input={rule,platform:"darwin",live,key:"def",root:0,capacityBytes:32*GiB,atMs:7};
 expect(nativeImageShardBirthEventV1(input)).toEqual({type:"born",id:"def",key:"def",root:0,path:"u/l/def",capacityBytes:32*GiB,atMs:7});
 expect(()=>nativeImageShardBirthEventV1({...input,key:"abc"})).toThrow("image-shard-is-live-already");expect(()=>nativeImageShardBirthEventV1({...input,capacityBytes:33*GiB})).toThrow("image-shard-capacity-within-the-cap-required");expect(()=>nativeImageShardBirthEventV1({...input,capacityBytes:GiB+1})).toThrow("image-shard-capacity-within-the-cap-required");
 expect(()=>nativeImageShardBirthEventV1({...input,capacityBytes:GiB/2})).toThrow("image-shard-capacity-within-the-cap-required");expect(()=>nativeImageShardBirthEventV1({...input,key:"UPPER"})).toThrow("shard-key-of-a-declared-root-required");expect(()=>nativeImageShardBirthEventV1({...input,root:1})).toThrow("shard-key-of-a-declared-root-required");
 expect(()=>nativeImageShardBirthEventV1({...input,platform:"linux"})).toThrow("image-shard-capacity-within-the-cap-required");
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"ledger-"));
 try{
  expect(readNativeImageShardLedgerV1(directory)).toEqual([]);appendNativeImageShardEventV1(directory,born("abc"));appendNativeImageShardEventV1(directory,born("def",2));
  writeFileSync(join(directory,"shards.jsonl"),readFileSync(join(directory,"shards.jsonl"),"utf8")+"{\"type\":\"born\",\"id\":\"gh");
  expect(readNativeImageShardLedgerV1(directory).map(row=>row.type==="born"?row.key:"")).toEqual(["abc","def"]);
  expect(()=>appendNativeImageShardEventV1(directory,{...born("abc"),key:"k".repeat(2000)})).toThrow("image-shard-event-exceeds-its-line-bound");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the volume the collector sees for a sharded partition is the budget, the used bytes of all images and the honest free bytes, and a path outside a sharded partition is not measured",()=>{
 expect(nativeImageShardVolumeFactsV1({capacityBytes:100*GiB,usedBytes:20*GiB,freeBytes:70*GiB},96*GiB)).toEqual({volumeBytes:96*GiB,freeBytes:70*GiB});
 expect(nativeImageShardVolumeFactsV1({capacityBytes:100*GiB,usedBytes:20*GiB,freeBytes:90*GiB},96*GiB)).toEqual({volumeBytes:96*GiB,freeBytes:76*GiB});
 expect(nativeImageShardVolumeFactsV1({capacityBytes:100*GiB,usedBytes:20*GiB,freeBytes:80*GiB},1)).toEqual({volumeBytes:100*GiB,freeBytes:80*GiB});
 expect(nativeImageShardVolumeFactsV1({capacityBytes:33*GiB,usedBytes:40*GiB,freeBytes:0},96*GiB)).toEqual({volumeBytes:33*GiB,freeBytes:0});
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"root-"));
 try{
  mkdirSync(join(directory,"m/u"),{recursive:true});expect(measureNativeImageShardRootV1(join(directory,"m/u"))).toBeUndefined();
  appendNativeImageShardEventV1(directory,born("abc"));expect(nativeImageShardPartitionOfV1(join(directory,"m/u"))).toBe(directory);expect(measureNativeImageShardRootV1(join(directory,"m/u"))).toBeUndefined();
  expect(measureNativeImageShardFreeV1(nativeImageShardLayoutsV1(directory,nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)))[1]!)).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the refusal and the partial-failure lines exist in both languages",()=>{
 const values={key:"pcab777",partition:"rust",free:"3 GiB",need:"9 GiB"};
 expect(nativeImageShardRefusedTextV1("en",values)).toBe("No image can be born for pcab777: the host volume of rust has 3 GiB free, a shard needs 9 GiB.");
 expect(nativeImageShardRefusedTextV1("de",values)).toBe("Für pcab777 kann kein Image angelegt werden: das Hostvolume von rust hat 3 GiB frei, ein Shard braucht 9 GiB.");
 expect(nativeImageShardPartialTextV1("en",{failed:"1",total:"3",partition:"rust",ids:"abc"})).toContain("1 of 3 shards of rust failed (abc)");expect(nativeImageShardPartialTextV1("de",{failed:"1",total:"3",partition:"rust",ids:"abc"})).toContain("1 von 3 Shards von rust");
});
const reclaimRule={reclaimFloorBytes:GiB,reclaimRatioPercent:150,reclaimTightHostFreeBytes:0};
const leaseTable=()=>{const exclusive=new Set<string>(),shared=new Map<string,number>();return{exclusive,shared,lease:async(layout:NativeImageShardLayoutV1)=>{if(exclusive.has(layout.leaseResource))return undefined;shared.set(layout.leaseResource,(shared.get(layout.leaseResource)??0)+1);return()=>shared.set(layout.leaseResource,shared.get(layout.leaseResource)!-1);}};};
const fakePort=(log:string[],id:string,before:number,after:number,effective=true):NativeImageKickPortV1=>{let size=before;return{async ensure(){log.push("ensure "+id);},async kick(){log.push("kick "+id);size=after;},allocatedBytes:()=>size,async dispose(){log.push("dispose "+id);},canary:()=>effective?{bytes:256*MiB,allocatedAfterWrite:before+256*MiB}:undefined};};
const dueFacts={allocatedBytes:10*GiB,usedBytes:2*GiB,hostFreeBytes:50*GiB,sinceLastKickMilliseconds:10**9};
const layouts=nativeImageShardLayoutsV1("/ws/store/b/r",stateOf([{id:"aaa",key:"aaa",root:0,capacityBytes:GiB},{id:"bbb",key:"bbb",root:0,capacityBytes:GiB},{id:"ccc",key:"ccc",root:0,capacityBytes:GiB}]),"posix");
test("a pass kicks each due image under its own lease: a held lease, a failure and an undue image never stop the others, and the totals add up over the kicked ones",async()=>{
 const log:string[]=[],table=leaseTable();table.exclusive.add(layouts[2]!.leaseResource);
 const facts:Record<string,typeof dueFacts|undefined>={home:{...dueFacts,allocatedBytes:GiB,usedBytes:GiB},aaa:dueFacts,bbb:dueFacts,ccc:dueFacts};
 const sizes:Record<string,[number,number]>={aaa:[10*GiB,4*GiB],bbb:[10*GiB,1*GiB],ccc:[7*GiB,7*GiB]};
 const steps:number[]=[];
 const outcome=await reclaimNativeImageShardsV1({layouts,rule:reclaimRule,hooks:{check:()=>{},sleep:async()=>{},progress:done=>steps.push(done)},ports:{measure:layout=>facts[layout.id],lease:table.lease,port:layout=>layout.id==="home"?null:fakePort(log,layout.id,...sizes[layout.id]!,layout.id==="aaa"),kicked:layout=>log.push("kicked "+layout.id)}});
 expect(outcome.rows.map(row=>[row.id,row.status])).toEqual([["home","not-due"],["aaa","kicked"],["bbb","lease-held"],["ccc","kicked"]]);
 expect(log).toEqual(["ensure aaa","kick aaa","dispose aaa","kicked aaa","ensure ccc","kick ccc","dispose ccc","kicked ccc"]);
 expect(outcome.beforeBytes).toBe(10*GiB);expect(outcome.afterBytes).toBe(4*GiB);expect(outcome.effective).toBe(true);expect(outcome.settled).toBe(true);
 expect([...table.shared.values()].every(count=>count===0)).toBe(true);expect(steps.at(-1)).toBe(100);expect(steps).toEqual([...steps].sort((a,b)=>a-b));
});
test("an image that gave nothing back is neither counted as reclaimed nor kicked again while it is backed off",async()=>{
 const log:string[]=[],table=leaseTable(),until=new Map<string,number>();
 const run=()=>reclaimNativeImageShardsV1({layouts:layouts.slice(1,3),rule:reclaimRule,hooks:{check:()=>{},sleep:async()=>{}},ports:{measure:()=>dueFacts,lease:table.lease,port:layout=>fakePort(log,layout.id,10*GiB,layout.id==="aaa"?4*GiB:12*GiB,layout.id==="aaa"),backedOff:layout=>(until.get(layout.id)??0)>1,kicked:(layout,outcome)=>{if(!outcome.effective)until.set(layout.id,nativeImageKickBackoffUntilV1(0,2));}}});
 const first=await run();
 expect(first.rows.map(row=>row.status)).toEqual(["kicked","kicked"]);expect(first.beforeBytes).toBe(10*GiB);expect(first.afterBytes).toBe(4*GiB);expect(first.effective).toBe(true);
 const second=await run();
 expect(second.rows.map(row=>row.status)).toEqual(["kicked","backed-off"]);expect(log.filter(line=>line==="kick bbb")).toHaveLength(1);
});
test("one image failing its kick is reported and kept apart: the others are served and cancellation still propagates at once",async()=>{
 const table=leaseTable(),broken:NativeImageKickPortV1={...fakePort([],"bbb",GiB,GiB),async kick(){throw Error("busy");}};
 const outcome=await reclaimNativeImageShardsV1({layouts:layouts.slice(1),rule:reclaimRule,hooks:{check:()=>{},sleep:async()=>{}},ports:{measure:()=>dueFacts,lease:table.lease,port:layout=>layout.id==="bbb"?broken:fakePort([],layout.id,10*GiB,2*GiB)}});
 expect(outcome.rows.map(row=>row.status)).toEqual(["kicked","failed","kicked"]);expect((outcome.rows[1]!.error as Error).message).toBe("busy");expect(outcome.effective).toBe(true);expect([...table.shared.values()].every(count=>count===0)).toBe(true);
 let seen=0;await expect(reclaimNativeImageShardsV1({layouts,rule:reclaimRule,hooks:{check:()=>{if(++seen>3)throw Error("cancelled");},sleep:async()=>{}},ports:{measure:()=>dueFacts,lease:table.lease,port:layout=>fakePort([],layout.id,10*GiB,2*GiB)}})).rejects.toThrow("cancelled");
 expect([...table.shared.values()].every(count=>count===0)).toBe(true);
 const none=await reclaimNativeImageShardsV1({layouts:layouts.slice(1),rule:reclaimRule,hooks:{check:()=>{}},ports:{measure:()=>undefined,lease:table.lease,port:()=>null}});expect(none.rows.map(row=>row.status)).toEqual(["unmeasured","unmeasured","unmeasured"]);expect(none.effective).toBe(false);
});
test("the leases of different images are independent: an exclusive cycle of one image never blocks the kick of another, equal to the real lease table",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"lease-")),signal=new AbortController().signal;
 try{
  const hold=await acquireResourceLease({directory,resource:layouts[1]!.leaseResource,mode:"exclusive",signal,timeoutMs:0});
  try{
   const other=await acquireResourceLease({directory,resource:layouts[2]!.leaseResource,mode:"shared",signal,timeoutMs:0});other.release();
   const home=await acquireResourceLease({directory,resource:layouts[0]!.leaseResource,mode:"shared",signal,timeoutMs:0});home.release();
   await expect(acquireResourceLease({directory,resource:layouts[1]!.leaseResource,mode:"shared",signal,timeoutMs:0})).rejects.toThrow();
  }finally{hold.release();}
  const again=await acquireResourceLease({directory,resource:layouts[1]!.leaseResource,mode:"shared",signal,timeoutMs:0});again.release();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a live shard is recognised by its logical mount point and its own backing alone, a retired, foreign or misplaced image never is, equal to an independent path replay",()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"rows-"));
 try{
  const born=(id:string,path:string):NativeImageShardBornEventV1=>({type:"born",id,key:id,root:0,path,capacityBytes:GiB,atMs:1});
  appendNativeImageShardEventV1(directory,born("cargo","cargo"));appendNativeImageShardEventV1(directory,born("w","u/w"));
  const mount=(...parts:string[])=>[directory,"m",...parts].join("/"),image=(id:string)=>[directory,"s",id,"fixed.dmg"].join("/");
  const rows=[{root:mount("cargo"),image:image("cargo"),live:true},{root:mount("u","w"),image:image("w"),live:true},{root:mount("u","w"),image:image("cargo"),live:false},{root:mount("u"),image:image("w"),live:false},{root:mount("cargo","x"),image:image("cargo"),live:false},{root:mount("other"),image:[directory,"fixed.dmg"].join("/"),live:false}];
  for(const row of rows){expect(nativeImageShardRowV1(directory,row),row.root).toBe(row.live);expect(nativeImageShardMountPointV1(directory,row.root),row.root).toBe(row.live||row.root===mount("u","w")||row.root===mount("cargo"));}
  appendNativeImageShardEventV1(directory,{type:"retired",id:"w",atMs:2});
  expect(nativeImageShardRowV1(directory,rows[1]!)).toBe(false);expect(nativeImageShardMountPointV1(directory,mount("u","w"))).toBe(false);expect(nativeImageShardRowV1(directory,rows[0]!)).toBe(true);
  expect(nativeImageShardRowV1(mkdtempSync(join(directory,"none-")),rows[0]!)).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
const run=(program:string,args:readonly string[])=>{const row=spawnSync(program,[...args],{encoding:"utf8",env});if(row.status!==0)throw Error(program+" "+args.join(" ")+" exited with status "+row.status+" signal null\n"+row.stderr+row.stdout);return row.stdout;};
const serial=()=>{let tail=Promise.resolve();return<T>(body:()=>Promise<T>):Promise<T>=>{const next=tail.then(body);tail=next.then(()=>undefined,()=>undefined);return next;};};
const mountTable=()=>run("/sbin/mount",[]);
const backing=(layout:NativeImageShardLayoutV1)=>lstatSync(layout.image).blocks*512;
test.skipIf(process.platform!=="darwin")("two real shards are born lazily at their logical paths and each one gives its own deleted blocks back while all stay mounted; retiring a shard returns everything, and a repair mounts or retires after a restart",async()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("shard"),"shards-"))),home=nativeImageShardHomeLayoutV1(directory),lifecycle=createNativeImageShardDarwinLifecycleV1({run:async(program,args)=>run(program,args)}),lock=serial();
 const small:NativeImageShardRuleV1={enabled:true,maximumImageBytes:GiB,headroomPercent:0,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:256*MiB}]};
 const ensure=(path:string)=>ensureNativeImageShardV1({directory,rule:small,platform:"darwin",path,hostFreeBytes:()=>64*GiB,now:()=>Date.now(),lifecycle,lock});
 const kickLog:string[]=[];
 try{
  mkdirSync(home.mountPoint,{recursive:true});
  const seed=join(directory,"seed");mkdirSync(seed);run("/usr/bin/hdiutil",["create","-size","1280m","-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder",seed,home.image]);rmSync(seed,{recursive:true});
  run("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",home.mountPoint,home.image]);
  expect(nativeImageShardMountedV1(home.mountPoint)).toBe(true);
  expect(await ensure("cargo/home/x")).toEqual({kind:"home"});expect(await ensure("u/l")).toEqual({kind:"home"});
  const a=await ensure("u/l/laneaaa/t/x"),b=await ensure("u/l/lanebbb"),again=await ensure("u/l/laneaaa/other");
  expect([a.kind,b.kind,again.kind]).toEqual(["birth","birth","existing"]);
  if(a.kind==="home"||a.kind==="refused"||b.kind==="home"||b.kind==="refused")throw Error("Shards required");
  expect(a.capacityBytes).toBe(GiB);expect(a.layout.mountPoint).toBe(join(home.mountPoint,"u/l/laneaaa"));expect(b.layout.mountPoint).toBe(join(home.mountPoint,"u/l/lanebbb"));
  expect(nativeImageShardMountedV1(a.layout.mountPoint)&&nativeImageShardMountedV1(b.layout.mountPoint)).toBe(true);
  for(const layout of[a.layout,b.layout])expect(JSON.parse(oracle("markers",layout.mountPoint))).toEqual([true,true]);
  const devices=[home.mountPoint,a.layout.mountPoint,b.layout.mountPoint].map(path=>lstatSync(path).dev);expect(new Set(devices).size).toBe(3);
  expect(readNativeImageShardLedgerV1(directory).map(row=>row.type==="born"?row.id:"-")).toEqual(["laneaaa","lanebbb"]);
  expect(nativeImageShardPathBudgetV1(directory,"laneaaa").fits).toBe(true);
  const whole=measureNativeImageShardRootV1(join(home.mountPoint,"u/l/laneaaa/t"));expect(whole?.shards).toBe(3);expect(whole!.capacityBytes).toBe(1342136320+2*GiB);expect(nativeImageShardPartitionOfV1(join(home.mountPoint,"x/y"))).toBe(directory);expect(nativeImageShardPartitionOfV1(directory)).toBeUndefined();
  expect(nativeImageShardPathV1(small,0,"laneaaa")).toBe("u/l/laneaaa");
  writeFileSync(join(home.mountPoint,"keep"),Buffer.alloc(2*MiB,5));
  const open=openSync(join(a.layout.mountPoint,"open"),"w");
  try{
   for(const layout of[a.layout,b.layout]){writeFileSync(join(layout.mountPoint,"payload"),Buffer.alloc(128*MiB,7));writeFileSync(join(layout.mountPoint,"stay"),Buffer.alloc(MiB,9));}
   run("/bin/sync",[]);for(const layout of[a.layout,b.layout])rmSync(join(layout.mountPoint,"payload"));run("/bin/sync",[]);
   const stale=[a.layout,b.layout].map(backing);for(const value of stale)expect(value).toBeGreaterThan(100*MiB);
   const layouts=nativeImageShardLayoutsV1(directory,nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)));
   const measured=layouts.map(measureNativeImageShardV1);expect(measured.every(row=>row!==undefined)).toBe(true);
   const aggregate=nativeImageShardAggregateV1(measured as never);expect(aggregate.shards).toBe(3);expect(aggregate.allocatedBytes).toBe(layouts.map(backing).reduce((sum,value)=>sum+value,0));
   expect(layouts.map(row=>Number(oracle("allocated",row.image)))).toEqual(layouts.map(backing));expect(new Set(measured.map(row=>row!.volume)).size).toBe(1);expect(aggregate.freeBytes).toBeLessThanOrEqual(aggregate.hostFreeBytes);
   const lastRead=new Map<string,{mine:number;theirs:number}>();
   const outcome=await reclaimNativeImageShardsV1({layouts,rule:{reclaimFloorBytes:64*MiB,reclaimRatioPercent:101,reclaimTightHostFreeBytes:0},hooks:{check:()=>{}},ports:{
    measure:layout=>{const row=measureNativeImageShardV1(layout);return row&&{allocatedBytes:row.allocatedBytes,usedBytes:row.usedBytes,hostFreeBytes:row.hostFreeBytes,sinceLastKickMilliseconds:Infinity};},
    lease:async layout=>{kickLog.push("lease "+layout.id);return()=>{kickLog.push("release "+layout.id);};},
    port:layout=>createNativeImageDarwinKickPortV1({image:layout.image,mountPoint:layout.mountPoint,run:async(program,args)=>run(program,args),allocated:image=>{const mine=lstatSync(image).blocks*512;lastRead.set(image,{mine,theirs:Number(oracle("allocated",image))});return mine;}})
   }});
   const row=(id:string)=>outcome.rows.find(item=>item.id===id)!;
   for(const[index,layout]of[a.layout,b.layout].entries()){const after=backing(layout);expect(row(layout.id).status).toBe("kicked");expect(row(layout.id).outcome?.effective).toBe(true);expect(after).toBeLessThan(stale[index]!-100*MiB);const read=lastRead.get(layout.image)!;expect(read.mine).toBe(read.theirs);expect(row(layout.id).outcome?.afterBytes).toBe(read.mine);}
   expect(outcome.effective).toBe(true);expect(outcome.beforeBytes-outcome.afterBytes).toBeGreaterThan(200*MiB);expect(kickLog.filter(line=>line.startsWith("lease")).length).toBe(outcome.rows.filter(item=>item.status!=="unmeasured"&&item.status!=="not-due").length);
   writeSync(open,"still writable");expect(readFileSync(join(home.mountPoint,"keep")).equals(Buffer.alloc(2*MiB,5))).toBe(true);expect(readFileSync(join(a.layout.mountPoint,"stay")).equals(Buffer.alloc(MiB,9))).toBe(true);
   expect(mountTable()).not.toContain("semio-kick-");expect(mountTable()).toContain(" on "+a.layout.mountPoint+" ");
  }finally{closeSync(open);}
  const beforeRetire=backing(b.layout);expect(await retireNativeImageShardV1({directory,id:"lanebbb",now:()=>Date.now(),lifecycle,lock})).toBe(true);
  expect(existsSync(b.layout.directory)).toBe(false);expect(mountTable()).not.toContain(" on "+b.layout.mountPoint+" ");expect(existsSync(b.layout.mountPoint)).toBe(false);expect(beforeRetire).toBeGreaterThan(0);
  expect([...nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).keys()]).toEqual(["laneaaa"]);expect(await retireNativeImageShardV1({directory,id:"lanebbb",now:()=>Date.now(),lifecycle,lock})).toBe(false);
  run("/usr/bin/hdiutil",["detach",a.layout.mountPoint]);expect(nativeImageShardMountedV1(a.layout.mountPoint)).toBe(false);
  expect(await repairNativeImageShardsV1({directory,now:()=>Date.now(),lifecycle,lock})).toEqual({laneaaa:"mounted"});expect(nativeImageShardMountedV1(a.layout.mountPoint)).toBe(true);expect(readFileSync(join(a.layout.mountPoint,"stay")).length).toBe(MiB);
  run("/usr/bin/hdiutil",["detach",a.layout.mountPoint]);rmSync(a.layout.image);
  expect(await repairNativeImageShardsV1({directory,now:()=>Date.now(),lifecycle,lock})).toEqual({laneaaa:"retired"});expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).size).toBe(0);expect(readdirSync(join(directory,"s"))).toEqual([]);
  const refused=await ensureNativeImageShardV1({directory,rule:{...small,volumeBytes:100*GiB},platform:"darwin",path:"u/l/lanecc/x",hostFreeBytes:()=>GiB,now:()=>1,lifecycle,lock});expect(refused).toMatchObject({kind:"refused",reason:"host-free",key:"lanecc"});
 }finally{for(const path of[join(home.mountPoint,"u/l/lanebbb"),join(home.mountPoint,"u/l/laneaaa"),home.mountPoint])detachTestMountV1(path);rmSync(directory,{recursive:true,force:true});}
},600000);
test.skipIf(process.platform!=="darwin")("a real shard grows in place: its volume takes the larger size, its files and its mount survive, and the growth is logged",async()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("shard"),"grow-real-"))),home=nativeImageShardHomeLayoutV1(directory),lifecycle=createNativeImageShardDarwinLifecycleV1({run:async(program,args)=>run(program,args)}),lock=serial();
 const small:NativeImageShardRuleV1={enabled:true,maximumImageBytes:4*GiB,headroomPercent:100,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:256*MiB}]};
 try{
  mkdirSync(home.mountPoint,{recursive:true});
  const seed=join(directory,"seed");mkdirSync(seed);run("/usr/bin/hdiutil",["create","-size","1280m","-format","UDRW","-nospotlight","-fs","Case-sensitive APFS","-volname","semio","-srcfolder",seed,home.image]);rmSync(seed,{recursive:true});
  run("/usr/sbin/diskutil",["image","attach","--nobrowse","--mountOptions","owners","--mountPoint",home.mountPoint,home.image]);
  const born=await ensureNativeImageShardV1({directory,rule:small,platform:"darwin",path:"u/l/lanegg",hostFreeBytes:()=>64*GiB,now:()=>1,lifecycle,lock});
  if(born.kind!=="birth")throw Error("Birth required");
  expect(born.capacityBytes).toBe(GiB);writeFileSync(join(born.layout.mountPoint,"stay"),Buffer.alloc(MiB,3));
  const before=statfsSync(born.layout.mountPoint).blocks*statfsSync(born.layout.mountPoint).bsize;
  const target=await growNativeImageShardV1({directory,rule:small,platform:"darwin",id:"lanegg",measure:layout=>{const row=measureNativeImageShardV1(layout);return row&&{usedBytes:row.usedBytes,hostFreeBytes:row.hostFreeBytes};},measuredNeedBytes:()=>GiB,now:()=>2,lifecycle,lock});
  expect(target).toBe(2*GiB);expect(nativeImageShardMountedV1(born.layout.mountPoint)).toBe(true);
  const after=statfsSync(born.layout.mountPoint).blocks*statfsSync(born.layout.mountPoint).bsize;expect(after).toBeGreaterThan(before+512*MiB);
  expect(readFileSync(join(born.layout.mountPoint,"stay")).equals(Buffer.alloc(MiB,3))).toBe(true);
  expect(JSON.parse(readFileSync(born.layout.receipt,"utf8")).capacityBytes).toBe(2*GiB);expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(directory)).get("lanegg")?.capacityBytes).toBe(2*GiB);
 }finally{for(const path of[join(home.mountPoint,"u/l/lanegg"),home.mountPoint])detachTestMountV1(path);rmSync(directory,{recursive:true,force:true});}
},300000);

test("the final under-lock refusal reports its own sampled host capacity",async()=>{
 const directory=mkdtempSync(join(testScratchRootV1("shard"),"facts-"));let reads=0,created=0;
 const lifecycle={create:async()=>{created++;},attach:async()=>{},detach:async()=>{},retire:async()=>{}} as unknown as NativeImageShardLifecycleV1;
 try{const result=await ensureNativeImageShardV1({directory,rule,platform:"darwin",path:"u/l/pfacts",hostFreeBytes:()=>++reads===1?100*GiB:5*GiB,now:()=>1,lifecycle,lock:async body=>body()});expect(result).toEqual({kind:"refused",reason:"host-free",key:"pfacts",hostFree:{hostFreeBytes:5*GiB,reserveBytes:64*GiB,requiredBytes:10*GiB,desiredBytes:10*GiB,fittedBytes:0}});expect(reads).toBe(2);expect(created).toBe(0);}finally{rmSync(directory,{recursive:true,force:true});}
});

test.skipIf(process.platform!=="darwin")("retiring a shard whose image is attached but unmounted detaches it before the image is deleted",async()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("shard"),"retire-"))),layout=nativeImageShardLayoutV1(directory,{id:"pcut000",key:"pcut000",path:"u/l/pcut000"}),lifecycle=createNativeImageShardDarwinLifecycleV1({run:async(program,args)=>run(program,args)});
 const attached=()=>run("/usr/bin/hdiutil",["info","-plist"]).includes(layout.image);
 try{
  mkdirSync(layout.directory,{recursive:true});
  run("/usr/bin/hdiutil",["create","-size","600m","-type","UDIF","-layout","GPTSPUD","-fs","Case-sensitive APFS","-volname","semio",layout.image]);
  run("/usr/sbin/diskutil",["image","attach","--noMount","--nobrowse",layout.image]);
  expect(attached()).toBe(true);
  await lifecycle.retire(layout);
  expect(existsSync(layout.image)).toBe(false);expect(attached()).toBe(false);
 }finally{
  const info=run("/usr/bin/hdiutil",["info"]),at=info.indexOf(layout.image),device=at<0?undefined:/^(\/dev\/disk\d+)\s/mu.exec(info.slice(at))?.[1];
  if(device!==undefined)spawnSync("/usr/bin/hdiutil",["detach","-force",device]);
  rmSync(directory,{recursive:true,force:true});
 }
},240000);
