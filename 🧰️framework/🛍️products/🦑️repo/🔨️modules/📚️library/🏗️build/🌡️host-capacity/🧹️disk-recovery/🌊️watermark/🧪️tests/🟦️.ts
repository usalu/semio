/** 🌊️ Contract: the watermark frees space before it runs out, by the registry order and the single disk budget, never twice in a row for nothing, one run at a time.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{casPartitionBudgetV1}from"../../../../🗄️cas/🌡️partition/🟦️.ts";
import{DISK_RECOVERY_POLICY_V1,type DiskFactsV1,type DiskWriterRowV1,type DiskWriterV1}from"../../🟦️.ts";
import{createDiskWatermarkV1}from"../🟦️.ts";

const GIB=1024**3,total=2000*GIB,reserve=casPartitionBudgetV1(total).reserveBytes;
const row=(id:string,priority:number):DiskWriterRowV1=>({id,priority,class:"derivable",relief:"host",root:"/"+id,collector:"age-prune",command:"repo cache gc",bound:{en:"b",de:"b"}});
const world=(free:number,holds:readonly number[],frees=true)=>{
 const state={free,log:[] as string[],left:[...holds]};
 const writers:DiskWriterV1[]=holds.map((_,index)=>({row:row("w"+index,10+index),root:"/w"+index,measure:()=>state.left[index]!,collect:async()=>{state.log.push("w"+index);const freed=frees?state.left[index]!:0;state.left[index]=0;state.free+=freed;return freed;}}));
 return{state,facts:():DiskFactsV1=>({partition:"/",totalBytes:total,freeBytes:state.free}),writers:()=>writers};
};

test("a volume above its reserve is left alone, one below it is freed in registry order until the reserve is back",async()=>{
 const calm=world(reserve+GIB,[GIB]),clock={at:0},lines:string[]=[];
 expect(await createDiskWatermarkV1({facts:calm.facts,writers:calm.writers,now:()=>clock.at}).tick()).toBe("idle");expect(calm.state.log).toEqual([]);
 const low=world(reserve-GIB/2,[GIB/4,GIB,GIB]),mark=createDiskWatermarkV1({facts:low.facts,writers:low.writers,now:()=>clock.at,report:line=>lines.push(line)});
 expect(await mark.tick()).toBe("recovered");expect(low.state.log).toEqual(["w0","w1"]);expect(low.state.free).toBeGreaterThanOrEqual(reserve);
 expect(lines[0]).toContain(" / ");expect(lines.at(-1)).toContain("Partition");
});

test("a volume nothing can relieve stays short, is not scanned again before the cooldown and is tried again after it",async()=>{
 const stuck=world(reserve-GIB,[GIB],false),clock={at:1000},mark=createDiskWatermarkV1({facts:stuck.facts,writers:stuck.writers,now:()=>clock.at}),policy=DISK_RECOVERY_POLICY_V1.watermark;
 expect(await mark.tick()).toBe("short");expect(stuck.state.log).toEqual(["w0"]);
 clock.at+=policy.intervalMilliseconds;expect(await mark.tick()).toBe("waiting");expect(stuck.state.log).toEqual(["w0"]);
 clock.at+=policy.cooldownMilliseconds;expect(await mark.tick()).toBe("short");expect(stuck.state.log).toEqual(["w0","w0"]);
});

test("one recovery runs at a time, a run that hangs past twice its deadline is abandoned and a failing recovery is reported without stopping the next tick",async()=>{
 const hung=world(reserve-GIB,[GIB]),clock={at:0},lines:string[]=[],policy=DISK_RECOVERY_POLICY_V1.watermark;
 let signal:AbortSignal|undefined;const releases:(()=>void)[]=[];
 const mark=createDiskWatermarkV1({facts:hung.facts,writers:hung.writers,now:()=>clock.at,report:line=>lines.push(line),recover:async request=>{signal??=request.signal;await new Promise<void>(done=>{releases.push(done);});return{verdict:"refuse",facts:undefined,needBytes:0,mustFreeBytes:0,targetFreeBytes:0,steps:[],consumers:[]};}});
 const first=mark.tick();await new Promise(done=>setTimeout(done,5));
 expect(await mark.tick()).toBe("running");
 clock.at=policy.deadlineMilliseconds*2+1;
 const second=mark.tick();await new Promise(done=>setTimeout(done,5));
 expect(signal?.aborted).toBe(true);expect(lines.some(line=>line.includes("abandoned")&&line.includes("abgebrochen"))).toBe(true);
 for(const release of releases)release();await first;await second;
 const broken=createDiskWatermarkV1({facts:hung.facts,writers:hung.writers,now:()=>clock.at,report:line=>lines.push(line),recover:async()=>{throw Error("boom");}});
 expect(await broken.tick()).toBe("failed");expect(lines.some(line=>line.includes("boom"))).toBe(true);
});

test("an unmeasurable volume and the fixed shares of a small volume are idle",async()=>{
 const small=createDiskWatermarkV1({facts:()=>({partition:"/",totalBytes:GIB,freeBytes:1}),writers:()=>[]}),unknown=createDiskWatermarkV1({facts:()=>undefined,writers:()=>[]});
 expect(await small.tick()).toBe("idle");expect(await unknown.tick()).toBe("idle");
});
