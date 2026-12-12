/** 🧪️ Contract: a new lane is born in its own image cut to the host room or waits (never enters the home image), an interrupted move of a lane into its image is completed or restored and never rebuilt from scratch, an idle lane of the home image is relocated when quiet and the host has room, and the disk ledger keys a command to the image of its lane.
 * @see ../🧬️schema/🔣️.json
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import Ajv from"ajv";
import{requirePinnedTestToolV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{requireNativeStoragePathV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import{moveRelayoutTreeV1,RepositoryRelayoutSpaceErrorV1}from"../../../../../../💾️storage/🔒️enforcement/📦️budget/🧩️images/🚚️move/🟦️.ts";
import{nativeImageShardFoldV1,readNativeImageShardLedgerV1,type NativeImageShardLifecycleV1,type NativeImageShardRuleV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../🔏️key/🟦️.ts";
import{enterLaneV1,lanePathsV1,recordLaneSizeV1}from"../../../🟦️.ts";
import{laneImagePortsV1,ensureLaneImageV1,laneAsidePathV1,relocateIdleHomeLanesV1,resumeLaneRelayoutV1,type LaneImagePortsV1,type LaneImageWorldV1}from"../../🧩️image/🟦️.ts";
import schema from"../🧬️schema/🔣️.json";
import cases from"./🧫️fixtures/🔣️.json";
import{LANE_PLACEMENT_POLICY_V1,laneAsideActionV1,laneBirthCapacityV1,laneFitVerdictV1,laneBirthVerdictV1,laneDiskImageV1,laneHomeShortV1,laneHostAheadV1,lanePlacementTextV1,laneProjectedMinimumBytesV1,laneRelocationPickV1}from"../🟦️.ts";

const GiB=1073741824,scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const rule:NativeImageShardRuleV1={enabled:true,headroomPercent:100,hostFreeReservePercent:66,roots:[{prefix:"u/l",pattern:"^[a-z0-9]{1,12}$",needBytes:8*GiB}]};
function world(hostFreeGiB:number){
 const base=mkdtempSync(join(tmpdir(),"lane-placement-"));scratch.push(base);
 const directory=join(base,".cache","b","r"),root=join(directory,"m","u"),calls:string[]=[];
 mkdirSync(join(root,"l"),{recursive:true});mkdirSync(join(root,UNIT_CACHE_POLICY_V1.layout.locks),{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"");
 const mounted=new Set<string>([join(directory,"m")]);
 const lifecycle:NativeImageShardLifecycleV1={async create(layout){calls.push("create:"+layout.id);},async attach(layout){calls.push("attach:"+layout.id);mounted.add(layout.mountPoint);},async detach(layout){mounted.delete(layout.mountPoint);},async retire(layout){mounted.delete(layout.mountPoint);},async resize(){}};
 let nowMs=1_000;
 const ports:LaneImagePortsV1={directory,rule,platform:"darwin",hostFreeBytes:()=>hostFreeGiB*GiB,now:()=>++nowMs,lifecycle,lock:async body=>body()};
 const fake:LaneImageWorldV1={exists:existsSync,entries:path=>{try{return readdirSync(path);}catch{return[];}},mounted:path=>mounted.has(path)};
 return{directory,root,calls,ports,fake,mounted};
}
const put=(path:string,text:string)=>{mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,text);};

test("the policy and the cases are valid against the schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({definitions:schema.definitions,$ref:"#/definitions/Policy"},LANE_PLACEMENT_POLICY_V1),JSON.stringify(ajv.errors)).toBe(true);
 expect(ajv.validate({definitions:schema.definitions,$ref:"#/definitions/Cases"},cases),JSON.stringify(ajv.errors)).toBe(true);
 expect(lanePlacementTextV1("birthWaiting","both",{lane:"p1",reason:"host-free",seconds:3})).toContain(" / ");
});

test("capacity, verdict, aside action, relocation pick and ledger image equal the fixtures and an independent Python implementation",()=>{
 const run=spawnSync(requirePinnedTestToolV1("python"),["-I",join(import.meta.dir,"./🐍️oracle/🐍️.py")],{input:JSON.stringify({policy:LANE_PLACEMENT_POLICY_V1,cases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as Record<string,unknown[]>;
 const check=(key:keyof typeof cases,fn:(input:never)=>unknown)=>(cases[key] as {name:string;input:unknown;expected:unknown}[]).forEach((row,at)=>{expect(fn(row.input as never),key+": "+row.name).toEqual(row.expected);expect(oracle[key]![at],key+": "+row.name).toEqual(row.expected);});
 check("capacity",input=>laneBirthCapacityV1(input));check("verdict",input=>laneBirthVerdictV1(input));check("aside",input=>laneAsideActionV1(input));check("pick",input=>laneRelocationPickV1(input));check("image",input=>laneDiskImageV1(input));check("home",input=>laneHomeShortV1(input));check("projected",input=>laneProjectedMinimumBytesV1(input)??null);check("hostAhead",input=>laneHostAheadV1(input));check("fit",input=>laneFitVerdictV1(input));
});

test("the move is atomic per file and resumable: a cancelled run leaves the rest in place, the rerun finishes, a finished target is not copied again",()=>{
 const base=mkdtempSync(join(tmpdir(),"lane-move-"));scratch.push(base);
 const from=join(base,"aside"),to=join(base,"lane");
 put(join(from,"a.bin"),"aaaa");put(join(from,"d","b.bin"),"bbbb");put(join(from,"d","c.bin"),"cccc");
 let seen=0;
 expect(()=>moveRelayoutTreeV1(from,to,{check:()=>{if(++seen===3)throw Error("cancelled");},free:()=>10**12,reserveBytes:0})).toThrow("cancelled");
 expect(existsSync(from)).toBe(true);
 put(join(to,"d","c.bin"),"cccc");
 const moved=moveRelayoutTreeV1(from,to,{check:()=>{},free:()=>10**12,reserveBytes:0});
 expect(moved).toBeGreaterThan(0);expect(existsSync(from)).toBe(false);
 expect(readFileSync(join(to,"a.bin"),"utf8")).toBe("aaaa");expect(readFileSync(join(to,"d","b.bin"),"utf8")).toBe("bbbb");expect(readFileSync(join(to,"d","c.bin"),"utf8")).toBe("cccc");
 const leftover:string[]=[];const walk=(d:string)=>{for(const e of readdirSync(d,{withFileTypes:true}))e.isDirectory()?walk(join(d,e.name)):e.name.endsWith(".relayout-part")&&leftover.push(e.name);};walk(to);expect(leftover).toEqual([]);
 put(join(base,"x","f.bin"),"0123456789");
 expect(()=>moveRelayoutTreeV1(join(base,"x"),join(base,"y"),{check:()=>{},free:()=>5,reserveBytes:0})).toThrow(RepositoryRelayoutSpaceErrorV1);
 expect(readFileSync(join(base,"x","f.bin"),"utf8")).toBe("0123456789");
});

test("an interrupted move is completed into the lane's image when it is next taken, never rebuilt from scratch",async()=>{
 const w=world(100),aside=laneAsidePathV1(w.root,"p0a1b2c"),base=lanePathsV1(w.root,"p0a1b2c").base;
 put(join(aside,"t","a.bin"),"warm-a");put(join(aside,"b.bin"),"warm-b");
 const made=await ensureLaneImageV1(w.root,"p0a1b2c",w.ports,w.fake);
 expect(made.kind).toBe("existing");
 expect(existsSync(aside)).toBe(false);
 expect(readFileSync(join(base,"t","a.bin"),"utf8")).toBe("warm-a");expect(readFileSync(join(base,"b.bin"),"utf8")).toBe("warm-b");
 expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(w.directory)).has("p0a1b2c")).toBe(true);
 expect((await resumeLaneRelayoutV1(w.root,"p0a1b2c",w.ports,w.fake)).kind).toBe("none");
});

test("an interrupted move whose image cannot be made is moved back into the lane directory",async()=>{
 const w=world(1),aside=laneAsidePathV1(w.root,"p0a1b2d"),base=lanePathsV1(w.root,"p0a1b2d").base;
 put(join(aside,"keep.bin"),"warm");
 const lines:string[]=[],done=await resumeLaneRelayoutV1(w.root,"p0a1b2d",w.ports,w.fake,{report:line=>lines.push(line),language:"both"});
 expect(done.kind).toBe("restored");expect(existsSync(aside)).toBe(false);expect(readFileSync(join(base,"keep.bin"),"utf8")).toBe("warm");expect(lines[0]).toContain(" / ");
});

test("a move that finds no room stays pending with its aside whole, and the lane is not entered",async()=>{
 const w=world(100),aside=laneAsidePathV1(w.root,"p0a1b2e");
 put(join(aside,"f.bin"),"warm");
 const done=await resumeLaneRelayoutV1(w.root,"p0a1b2e",w.ports,w.fake,{move:()=>{throw new RepositoryRelayoutSpaceErrorV1(1,2);}});
 expect(done).toMatchObject({kind:"pending",detail:"relayout-space"});expect(readFileSync(join(aside,"f.bin"),"utf8")).toBe("warm");
});

test("a new lane is born cut to the host room instead of falling back to the home image, and a host without the smallest birth refuses it",async()=>{
 const tight=world(10),made=await ensureLaneImageV1(tight.root,"pnew0001",tight.ports,tight.fake);
 expect(made.kind).toBe("birth");
 const record=nativeImageShardFoldV1(readNativeImageShardLedgerV1(tight.directory)).get("pnew0001")!;
 expect(record.capacityBytes).toBeLessThanOrEqual(10*GiB);expect(record.capacityBytes).toBeGreaterThanOrEqual(4*GiB);
 const poor=world(3);
 expect(await ensureLaneImageV1(poor.root,"pnew0002",poor.ports,poor.fake)).toMatchObject({kind:"refused"});
 expect(laneBirthVerdictV1({outcome:"refused",fresh:true,waitedMilliseconds:0})).toBe("wait");expect(laneBirthVerdictV1({outcome:"refused",fresh:true,waitedMilliseconds:10*3_600_000}),"a refused birth never fails after hours of waiting").toBe("wait");
});

test("a refused birth keeps waiting however long and is born as soon as the room returns",async()=>{
 const w=world(3);let free=3;const ports={...w.ports,hostFreeBytes:()=>free*GiB};
 let waited=0;
 for(const hours of[0.5,3,10]){
  const refused=await ensureLaneImageV1(w.root,"pwait001",ports,w.fake);expect(refused.kind).toBe("refused");
  waited=hours*3_600_000;expect(laneBirthVerdictV1({outcome:refused.kind as "refused",fresh:true,waitedMilliseconds:waited}),hours+" h").toBe("wait");
 }
 free=40;
 const born=await ensureLaneImageV1(w.root,"pwait001",ports,w.fake);
 expect(born.kind).toBe("birth");expect(laneBirthVerdictV1({outcome:"birth",fresh:true,waitedMilliseconds:waited})).toBe("enter");
});

test("an idle lane of the home image is relocated into its own image when quiet, never while live, queued or too young",async()=>{
 const w=world(100),later=Date.now()+3_600_000;
 const idle=(id:string,workspace:string)=>{const entered=enterLaneV1(w.root,id,{session:"s",agent:"a"},["c"],undefined,workspace);entered.release();put(join(lanePathsV1(w.root,id).base,"unit.bin"),"unit-"+id);recordLaneSizeV1(w.root,id,2*GiB,0,Date.now());};
 idle("pa0000a","/w/a");idle("pb0000b","/w/b");idle("pc0000c","/w/c");
 const live=enterLaneV1(w.root,"pc0000c",{session:"s",agent:"a"},["c"],undefined,"/w/c");
 const queued=new Set<string>([JSON.parse(readFileSync(lanePathsV1(w.root,"pb0000b").metadata,"utf8")).workspace as string]);
 const lines:string[]=[];
 expect(await relocateIdleHomeLanesV1(w.root,w.ports,Date.now(),{world:w.fake,queuedWorkspaces:()=>queued})).toEqual([]);
 const moved=await relocateIdleHomeLanesV1(w.root,w.ports,later,{world:w.fake,queuedWorkspaces:()=>queued,report:line=>lines.push(line),language:"en"});
 expect(moved).toEqual(["pa0000a"]);
 expect(readFileSync(join(lanePathsV1(w.root,"pa0000a").base,"unit.bin"),"utf8")).toBe("unit-pa0000a");
 expect(existsSync(laneAsidePathV1(w.root,"pa0000a"))).toBe(false);
 expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(w.directory)).has("pa0000a")).toBe(true);
 expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(w.directory)).has("pb0000b")).toBe(false);
 expect(nativeImageShardFoldV1(readNativeImageShardLedgerV1(w.directory)).has("pc0000c")).toBe(false);
 expect(lines.some(line=>line.includes("pa0000a"))).toBe(true);
 live.release();
});

test("a command never waits on the home image for room its own lane occupies: its queued, young lane is relocated at once, other queued lanes only under pressure",async()=>{
 const w=world(100),idle=(id:string,workspace:string)=>{const entered=enterLaneV1(w.root,id,{session:"s",agent:"a"},["c"],undefined,workspace);entered.release();put(join(lanePathsV1(w.root,id).base,"unit.bin"),"unit-"+id);recordLaneSizeV1(w.root,id,2*GiB,0,Date.now());};
 idle("po0000a","/w/own");idle("pq0000b","/w/other");
 const key=(id:string)=>JSON.parse(readFileSync(lanePathsV1(w.root,id).metadata,"utf8")).workspace as string,queued=new Set([key("po0000a"),key("pq0000b")]);
 const later=Date.now()+3_600_000,ledger=()=>nativeImageShardFoldV1(readNativeImageShardLedgerV1(w.directory));
 expect(await relocateIdleHomeLanesV1(w.root,w.ports,later,{world:w.fake,queuedWorkspaces:()=>queued})).toEqual([]);
 expect(await relocateIdleHomeLanesV1(w.root,w.ports,Date.now(),{world:w.fake,queuedWorkspaces:()=>queued,own:"po0000a",pressure:true})).toEqual(["po0000a"]);
 expect(readFileSync(join(lanePathsV1(w.root,"po0000a").base,"unit.bin"),"utf8")).toBe("unit-po0000a");
 expect(ledger().has("po0000a")).toBe(true);expect(ledger().has("pq0000b")).toBe(false);
 expect(await relocateIdleHomeLanesV1(w.root,w.ports,later,{world:w.fake,queuedWorkspaces:()=>queued,pressure:true})).toEqual(["pq0000b"]);
 expect(laneHomeShortV1({freeBytes:3.55*GiB,aheadBytes:0,hardBytes:6.25*GiB,needBytes:4*GiB}).short).toBe(true);
});

test("the lanes' build paths stay inside the storage boundary of the home image, whether the lane lives in the home image or in its own shard image mounted below it",async()=>{
 const w=world(100),storageRoot=join(w.directory,"m");
 const home=lanePathsV1(w.root,"ph0000a");mkdirSync(home.target,{recursive:true});
 expect(requireNativeStoragePathV1(storageRoot,home.target)).toBe(home.target);expect(requireNativeStoragePathV1(storageRoot,home.build)).toBe(home.build);
 expect((await ensureLaneImageV1(w.root,"ps0000b",w.ports,w.fake)).kind).toBe("birth");
 const shard=lanePathsV1(w.root,"ps0000b");mkdirSync(shard.target,{recursive:true});
 expect(requireNativeStoragePathV1(storageRoot,shard.target)).toBe(shard.target);expect(requireNativeStoragePathV1(storageRoot,shard.build)).toBe(shard.build);
 expect(()=>requireNativeStoragePathV1(storageRoot,join(w.directory,"elsewhere","u","l","ps0000b"))).toThrow("escapes enforcing boundary");
});

test.skipIf(process.platform!=="darwin")("a machine that keeps its state outside the checkout still shards its home image: the ports exist and a command is keyed to its home lane, never left on a silent home image",async()=>{
 const state=mkdtempSync(join(tmpdir(),"lane-state-")),checkout=mkdtempSync(join(tmpdir(),"lane-checkout-")),before=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
  const{repositoryCacheBudgetV1}=await import("../../../../../../💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),{predictLaneDiskImageV1}=await import("../🔌️real/🟦️.ts");
  const home=repositoryCacheBudgetV1(checkout).partitions.rust.directory;
  mkdirSync(join(home,"m","u"),{recursive:true});writeFileSync(join(home,"fixed.dmg"),"");
  expect(home.startsWith(state),"the home image lives in the declared state directory, not below .cache").toBe(true);
  const ports=await laneImagePortsV1(join(home,"m","u"));
  expect(ports?.rule.enabled,"the shard rule is found without a .cache path").toBe(true);
  expect(predictLaneDiskImageV1(checkout),"no lane yet: the command is keyed to the host volume, since its lane is born in an image of its own").toBe("host");
 }finally{
  if(before===undefined)delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;else process.env.SEMIO_MACHINE_STATE_DIRECTORY=before;
  rmSync(state,{recursive:true,force:true});rmSync(checkout,{recursive:true,force:true});
 }
});
