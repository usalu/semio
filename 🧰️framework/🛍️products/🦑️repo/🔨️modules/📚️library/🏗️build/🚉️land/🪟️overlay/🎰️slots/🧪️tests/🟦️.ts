import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {landOverlayMarkerV1} from "../../🟦️.ts";
import {landAwaitOverlaySlotV1,landOverlaySlotNamesV1,landOverlaySlotSizeV1,landPickOverlaySlotV1,landQueueLiveV1,landTakeOverlaySlotV1,landTryOverlaySlotV1,readLandOverlaySlotPolicyV1} from "../🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const scratch=(body:(directory:string)=>void)=>()=>{const directory=mkdtempSync(join(tmpdir(),"land-slots-"));try{body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const limits=readLandOverlaySlotPolicyV1(),big={totalMegabytes:1e9,freeDiskMegabytes:1e12,reserveDiskMegabytes:0};

test("the slot a run takes equals the independent python brute force over all 64 free, busy, warm and cold combinations",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",join(import.meta.dir,"🐍️slot-pick.py")],{encoding:"utf8"}),cases=JSON.parse(run.stdout) as {states:{name:string;busy:boolean;warm:boolean}[];pick:string|null}[];
 expect(cases.length).toBe(64);
 for(const row of cases)expect(landPickOverlaySlotV1(row.states)??null).toBe(row.pick);
});

test("the policy is valid, a bad count or prefix is refused and the names follow the count",()=>{
 expect(landOverlaySlotNamesV1({...limits,count:3})).toEqual(["warm-0","warm-1","warm-2"]);
 expect(()=>readLandOverlaySlotPolicyV1({...limits,count:0})).toThrow();
 expect(()=>readLandOverlaySlotPolicyV1({...limits,prefix:"../x"})).toThrow();
 expect(limits.minimum).toBeGreaterThanOrEqual(2);expect(limits.count).toBeGreaterThan(limits.minimum);expect(()=>readLandOverlaySlotPolicyV1({...limits,minimum:limits.count+1})).toThrow();
});

test("two runs hold two different slots, a third finds the pool full, and a release gives the slot back",scratch(base=>{
 const live=new Set([1001,1002]),ports=(pid:number)=>({alive:(other:number)=>live.has(other),pid,host:big}),pool={...limits,count:2,minimum:2};
 const first=landTakeOverlaySlotV1(base,ports(1001),pool),second=landTakeOverlaySlotV1(base,ports(1002),pool);
 expect(first.overlay).not.toBe(second.overlay);
 expect(()=>landTakeOverlaySlotV1(base,ports(1003),pool)).toThrow();
 first.release();
 expect(landTakeOverlaySlotV1(base,ports(1003),pool).overlay).toBe(first.overlay);
}));

test("a slot whose lock names a dead process is taken over, and a warm slot is preferred to a cold one",scratch(base=>{
 const pool={...limits,count:2,minimum:2};
 mkdirSync(join(base,"warm-0.lock"));writeFileSync(join(base,"warm-0.lock","pid"),"4242");
 mkdirSync(join(base,"warm-1"));writeFileSync(join(base,"warm-1",landOverlayMarkerV1),"1\n");
 const taken=landTakeOverlaySlotV1(base,{alive:()=>false,pid:1,host:big},pool);
 expect(taken.overlay).toBe(join(base,"warm-1"));
 taken.release();
 expect(readdirSync(base).filter(name=>name.endsWith(".lock"))).toEqual([]);
 const again=landTakeOverlaySlotV1(base,{alive:()=>false,pid:1,host:big},pool);
 expect(existsSync(join(base,"warm-0.lock"))).toBe(false);
 expect(again.overlay).toBe(join(base,"warm-1"));
}));

test("the pool size follows the declared count, the memory share and the disk above the reserve, never below the minimum (Python oracle)",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️pool-size.py"),JSON.stringify(limits)],{encoding:"utf8"}),rows=JSON.parse(run.stdout) as {host:{totalMegabytes:number;freeDiskMegabytes:number;reserveDiskMegabytes:number};warm:number;size:number}[];
 expect(rows.length).toBeGreaterThan(50);
 for(const row of rows)expect([row,landOverlaySlotSizeV1(row.host,row.warm,limits)]).toEqual([row,row.size]);
 expect(landOverlaySlotSizeV1(big,0,limits)).toBe(limits.count);
 expect(landOverlaySlotSizeV1({totalMegabytes:1,freeDiskMegabytes:0,reserveDiskMegabytes:5},9,limits)).toBe(limits.minimum);
});

test("a pool wider than two lets four runs check side by side and the fifth waits; the queue lists live tickets in draw order and drops dead ones",scratch(base=>{
 const pool={...limits,count:4,minimum:2},ports=(pid:number)=>({alive:()=>true,pid,host:big}),taken=[1,2,3,4].map(pid=>landTryOverlaySlotV1(base,ports(pid),pool)!);
 expect(new Set(taken.map(row=>row.overlay)).size).toBe(4);
 expect(landTryOverlaySlotV1(base,ports(5),pool)).toBeUndefined();
 expect(landQueueLiveV1([{name:"b",pid:2},{name:"a",pid:1},{name:"c",pid:3}],pid=>pid!==2)).toEqual(["a","c"]);
}));

test("runs that find the pool held wait in a fair queue with progress, take freed slots in arrival order, and a cancelled one gives its ticket back",scratch(async base=>{
 const pool={...limits,count:2,minimum:2,queue:{...limits.queue,pollMilliseconds:1,reportMilliseconds:1}},ports=(pid:number)=>({alive:()=>true,pid,host:big}),held=[1,2].map(pid=>landTryOverlaySlotV1(base,ports(pid),pool)!);
 const order:number[]=[],rows:Record<number,{place:number;waiting:number;size:number}[]>={3:[],4:[],5:[]},work=(pid:number,control?:AbortController)=>landAwaitOverlaySlotV1(base,{...ports(pid),...control?{signal:control.signal}:{},report:row=>rows[pid]!.push(row),now:(()=>{let at=pid*1000;return()=>(at+=pid===3?1:pid===4?1000:2000);})()},pool).then(slot=>{order.push(pid);return slot;});
 const first=work(3);await new Promise(done=>setTimeout(done,15));const control=new AbortController(),second=work(4),third=work(5,control);
 await new Promise(done=>setTimeout(done,15));
 expect(rows[3]![0]).toEqual({place:1,waiting:3,size:2});expect(rows[4]![0]!.place).toBeGreaterThan(1);expect(order).toEqual([]);
 control.abort();await expect(third).rejects.toThrow();
 held[0]!.release();const slot3=await first;expect(order).toEqual([3]);
 held[1]!.release();const slot4=await second;expect(order).toEqual([3,4]);
 expect(slot3.overlay).not.toBe(slot4.overlay);
 expect(existsSync(base+"."+pool.queue.directory)).toBe(false);
}));

test("a queue folder that is missing or removed by another run's cleanup is created on demand, never a scandir crash",scratch(async base=>{
 const pool={...limits,count:2,minimum:2,queue:{...limits.queue,pollMilliseconds:1,reportMilliseconds:1}},ports=(pid:number)=>({alive:()=>true,pid,host:big}),queue=base+"."+pool.queue.directory;
 expect(existsSync(queue)).toBe(false);
 const fresh=await landAwaitOverlaySlotV1(base,ports(1),pool);fresh.release();
 const held=[1,2].map(pid=>landTryOverlaySlotV1(base,ports(pid),pool)!);
 let removed=0;
 const waiting=landAwaitOverlaySlotV1(base,{...ports(3),sleep:async()=>{if(removed++<3)rmSync(queue,{recursive:true,force:true});if(removed===3)held[0]!.release();await new Promise(done=>setTimeout(done,1));}},pool);
 const slot=await waiting;
 expect(removed).toBeGreaterThanOrEqual(3);expect(slot.overlay).toBe(held[0]!.overlay);
 slot.release();held[1]!.release();
}));
