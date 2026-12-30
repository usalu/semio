import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casReserveBytesV1,type CasPartitionV1} from "../../🌡️partition/🟦️.ts";
import {CAS_POLICY_V1} from "../../🧬️schema/🟦️.ts";
import {casPinDirectoryV1,casPinnedBytesSinceV1,pinCasV1} from "../../📌️pins/🟦️.ts";
import {casObjectPathV1} from "../../🗃️store/🟦️.ts";
import {CAS_ADMISSION_V1,casWriteReserveBytesV1} from "../../⚖️budget/🟦️.ts";
import {CasCapRefusalV1,casEnforceTickV1,createCasGuardV1,resetCasGuardsV1} from "../🟦️.ts";

const GiB=2**30,directories:string[]=[];
afterAll(()=>{for(const directory of directories)rmSync(directory,{recursive:true,force:true});});
const total=926*GiB,reserve=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:total,role:"cache-host"}),partitionAt=(free:number):CasPartitionV1=>({partition:"/volume",totalBytes:total,freeBytes:free,role:"cache-host"});
const classes=(unreferenced:number)=>Object.fromEntries(["pinned","held","leased","linked","expired","young","unreferenced"].map(kind=>[kind,{objects:kind==="unreferenced"&&unreferenced>0?1:0,bytes:kind==="unreferenced"?unreferenced:0}]));
function store(unreferenced:number){
 const root=mkdtempSync(join(tmpdir(),"cas-guard-evict-"));directories.push(root);mkdirSync(join(root,"v1"),{recursive:true});
 const at=Date.now();
 writeFileSync(join(root,"v1","census.json"),JSON.stringify({version:1,atMs:at-3_600_000,objects:2,bytes:48*GiB,classes:classes(unreferenced),holders:[]}));
 writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:48*GiB,atMs:at}));
 return root;
}
const guardOf=(root:string,free:number,lines:string[])=>createCasGuardV1({root,refuseOverCap:true,partition:()=>partitionAt(free),usage:async()=>48*GiB,evicting:line=>lines.push(line)});

test("the incident: the partition sits just below its reserve, the census names 38 GiB nobody references, so the write is admitted and the collection starts instead of a 507, told once in both languages",async()=>{
 const lines:string[]=[],guard=guardOf(store(38*GiB),reserve-2**30,lines);
 const verdict=await guard.admit(2**20);
 expect(verdict.action).toBe("collect-background");
 expect(lines).toHaveLength(1);
 expect(lines[0]).toContain("this write is admitted and the 38 GiB nobody references are collected now");
 expect(verdict.reason).toBe("cap-exceeded");
 expect(lines[0]).toContain("dieses Schreiben wird zugelassen und die 38 GiB, auf die niemand verweist, werden jetzt gesammelt");
});

test("when nothing collectable covers the shortfall the write is still refused with the typed refusal",async()=>{
 const guard=guardOf(store(0),reserve-2**30,[]);
 await expect(guard.admit(2**20)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

test("the incident of the fan-out: a store pinned over its cap with nothing collectable still takes control data (request, action, command, directory) at once, while a content write is refused as before",async()=>{
 const guard=guardOf(store(0),reserve-2**30,[]),began=Date.now();
 for(const size of [0,4096,262144]){const verdict=await guard.admit(size);expect(verdict.action).toBe("collect-background");}
 expect(Date.now()-began).toBeLessThan(2000);
 await expect(guard.admit(262145)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

test("the sources of a running check may use the last 512 MiB of the reserve, all of them together, and a result never does: 100 MiB under the floor a leased write passes and a result does not, 513 MiB under it neither, whatever the store holds",async()=>{
 const MiB=2**20,model="import json,sys\nr,h,a,rows=json.load(sys.stdin)\nprint(json.dumps([f-i>=(max(int(r*h),r-a) if t else r) for f,i,t in rows]))",rows:[number,number,boolean][]=[];
 for(const under of [-1,0,100,500,511,512,513,2048])for(const incoming of [1,40])for(const transient of [true,false])rows.push([reserve-under*MiB,incoming*MiB,transient]);
 const admitted=async(under:number,transient:boolean,incoming=MiB)=>{resetCasGuardsV1();return guardOf(store(0),reserve-under*MiB,[]).admit(incoming,undefined,transient).then(()=>true,error=>{expect(error).toBeInstanceOf(CasCapRefusalV1);return false;});};
 expect([await admitted(100,true),await admitted(100,false),await admitted(513,true),await admitted(513,false)]).toEqual([true,false,false,false]);
 let under=0;
 for(let pack=0;pack<20;pack++)if(await admitted(under,true,40*MiB))under+=40;
 expect(under,"twenty writes of 40 MiB: together no more than the allowance").toBe(480);
 const ours=rows.map(([free,incoming,transient])=>free-incoming>=casWriteReserveBytesV1(reserve,transient));
 const python=Bun.spawnSync(["python3","-I","-c",model],{stdin:Buffer.from(JSON.stringify([reserve,CAS_ADMISSION_V1.hardFloorShare,CAS_ADMISSION_V1.transientReserveBytes,rows]))});
 expect(JSON.parse(python.stdout.toString())).toEqual(ours);
 expect(casWriteReserveBytesV1(600*MiB,true),"a small reserve keeps its hard floor").toBe(300*MiB);
},60000);

test("the lowered line holds for a leased write also while the store holds less than its cap: 100 MiB under the floor it passes, 513 MiB under it does not",async()=>{
 const admitted=async(under:number)=>{const root=mkdtempSync(join(tmpdir(),"cas-guard-small-"));directories.push(root);mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:2**29,atMs:Date.now()}));resetCasGuardsV1();
  return createCasGuardV1({root,refuseOverCap:true,partition:()=>partitionAt(reserve-under*2**20),usage:async()=>2**29}).admit(2**20,undefined,true).then(()=>true,error=>{expect(error).toBeInstanceOf(CasCapRefusalV1);return false;});};
 expect([await admitted(100),await admitted(513)]).toEqual([true,false]);
});

test("control data is refused below half the reserve like everything else: the hard floor holds",async()=>{
 await expect(guardOf(store(0),Math.floor(reserve*0.4),[]).admit(4096)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

test("below half the reserve the write is refused whatever the census says: the hard floor holds",async()=>{
 const guard=guardOf(store(38*GiB),Math.floor(reserve*0.4),[]);
 await expect(guard.admit(2**20)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

test("a census older than the believed age promises nothing: the write is refused as before",async()=>{
 const root=store(38*GiB);writeFileSync(join(root,"v1","census.json"),JSON.stringify({version:1,atMs:Date.now()-7*3_600_000,objects:2,bytes:48*GiB,classes:classes(38*GiB),holders:[]}));
 await expect(guardOf(root,reserve-2**30,[]).admit(2**20)).rejects.toBeInstanceOf(CasCapRefusalV1);
});

const overCap=()=>{const root=mkdtempSync(join(tmpdir(),"cas-guard-flight-"));directories.push(root);mkdirSync(join(root,"v1"),{recursive:true});writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:60*GiB,atMs:Date.now()}));return root;};

test("every guard of one root shares one watermark cycle: a thousand writes through a thousand short-lived guards (one per synchronous put) start one debounced cycle, not a thousand concurrent sweeps",async()=>{
 resetCasGuardsV1();
 const root=overCap(),policy={...CAS_POLICY_V1,capBytes:50*GiB,watermarkDebounceMs:5},guards=Array.from({length:1000},()=>createCasGuardV1({root,policy,partition:()=>partitionAt(400*GiB),usage:async()=>60*GiB}));
 const first=guards[0]!.watermark.tick();
 for(const guard of guards)expect(guard.watermark.tick()).toBe(first);
 for(const guard of guards)guard.account(4096);
 await first;await guards[999]!.watermark.settle();
 expect(guards[1]!.watermark.tick()).not.toBe(first);
 await guards[0]!.watermark.settle();
});

test("one sweep and one walk of the store at a time per root: concurrent sweeps join the one in flight and ticks whose walk outlives the stall bound never start a second walk",async()=>{
 resetCasGuardsV1();
 const root=overCap();let walks=0,inFlight=0,most=0,finish=():void=>{};
 const gate=new Promise<void>(done=>{finish=done;}),usage=async():Promise<number>=>{walks++;inFlight++;most=Math.max(most,inFlight);await gate;inFlight--;return 60*GiB;};
 const left=createCasGuardV1({root,usage}),right=createCasGuardV1({root,usage});
 expect(left.sweep()).toBe(right.sweep());
 const measures=[left.remeasure(),right.remeasure(),left.remeasure()];
 const policy={...CAS_POLICY_V1,watermarkStallMs:1,sweepEveryMs:1};writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:1,atMs:1}));
 const ticks=Array.from({length:5},()=>casEnforceTickV1({root,policy,usage,partition:()=>partitionAt(400*GiB),sweep:false}));
 await new Promise(done=>setTimeout(done,50));
 expect(most).toBe(1);expect(walks).toBe(1);
 finish();await Promise.all([...measures,...ticks]);expect(walks).toBe(1);
});

test("an over-cap write with refuseOverCap is refused while a shared sweep is in flight when a holder pinned, after the census, the objects the census counted as unreferenced: they promise no room",async()=>{
 const MiB=2**20,policy={...CAS_POLICY_V1,capBytes:4*MiB,minimumCapBytes:1,admissionBudgetMs:200};
 const storeOf=(known=false)=>{
  const root=mkdtempSync(join(tmpdir(),"cas-guard-pinned-"));directories.push(root);mkdirSync(join(root,"v1"),{recursive:true});
  const digests=Array.from({length:5},(_,index)=>{const bytes=Buffer.alloc(MiB,index),digest=createHash("sha256").update(bytes).digest("hex"),fan=policy.fanOutHexLength;mkdirSync(join(root,"v1","o",digest.slice(0,fan)),{recursive:true});writeFileSync(join(root,"v1","o",digest.slice(0,fan),digest.slice(fan)),bytes);return digest;});
  writeFileSync(join(root,"v1","census.json"),JSON.stringify({version:1,atMs:Date.now()-1000,objects:5,bytes:5*MiB,classes:classes(5*MiB),holders:known?[{kind:"pin",holder:"late-holder",label:"late-holder",entries:0,objects:1,bytes:MiB}]:[]}));
  writeFileSync(join(root,"v1","usage.json"),JSON.stringify({version:1,bytes:5*MiB,atMs:Date.now()}));
  return {root,digests};
 };
 const admit=(root:string)=>{resetCasGuardsV1();const guard=createCasGuardV1({root,policy,refuseOverCap:true,partition:()=>partitionAt(400*GiB)}),sweeping=createCasGuardV1({root,policy}).sweep();return {verdict:guard.admit(MiB),sweeping};};
 const pinned=storeOf();await pinCasV1(pinned.root,policy,"late-holder",pinned.digests,600000,Date.now());
 const refused=admit(pinned.root);await expect(refused.verdict).rejects.toBeInstanceOf(CasCapRefusalV1);await refused.sweeping;
 const renewed=storeOf(true);await pinCasV1(renewed.root,policy,"late-holder",renewed.digests,600000,Date.now());
 const refusedRenewal=admit(renewed.root);await expect(refusedRenewal.verdict).rejects.toBeInstanceOf(CasCapRefusalV1);await refusedRenewal.sweeping;
 const free=storeOf(),admitted=admit(free.root);expect((await admitted.verdict).action).toBe("collect-background");await admitted.sweeping;
});

 test("pin changes since a census are counted once and bounded",async()=>{
 const root=mkdtempSync(join(tmpdir(),"cas-guard-pin-bound-"));directories.push(root);
 const digests=["a".repeat(64),"b".repeat(64)];
 for(const [index,digest] of digests.entries()){const path=casObjectPathV1(root,digest,CAS_POLICY_V1.fanOutHexLength);mkdirSync(join(path,".."),{recursive:true});writeFileSync(path,Buffer.alloc(index===0?4096:8192,1));}
 const now=Date.now(),known=new Set(["known"]);
 await pinCasV1(root,CAS_POLICY_V1,"known",[digests[0]!],600000,now);
 const path=join(casPinDirectoryV1(root),"known.json");utimesSync(path,(now-10000)/1000,(now-10000)/1000);
 expect(await casPinnedBytesSinceV1(root,CAS_POLICY_V1,now-5000,known,now,100)).toBe(0);
 await pinCasV1(root,CAS_POLICY_V1,"known",digests,600000,now);
 await pinCasV1(root,CAS_POLICY_V1,"new",[digests[0]!],600000,now);
 expect(await casPinnedBytesSinceV1(root,CAS_POLICY_V1,now-5000,known,now,100000)).toBe(12288);
 expect(await casPinnedBytesSinceV1(root,CAS_POLICY_V1,now-5000,known,now,6000)).toBe(6000);
 });
