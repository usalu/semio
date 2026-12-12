/** 🪫️ Contract: what the graph keeps of memory is a declared share of the physical memory of the host: an idle resident process keeps at most a tenth of it (within a minimum and a maximum), a slice worker recycles above the same share of live heap, and a reservation that the worker tree stays under half of for a minute gives back everything above the highest observation of that minute plus half, at most twice per load, never below the floor, and only when that gives back the declared minimum. An independent Python oracle computes the same answers from the declared numbers.
 * @see ./🐍️oracle/🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {RETENTION_POLICY_V1 as policy,idleBudgetMegabytesV1,reservationWatchV1,coldLoadWithinTargetV1} from "../🟨️.mjs";
import {SLICE_RECYCLE_POLICY_V1 as recycle,sliceRecycleHeapMegabytesV1} from "../../♻️recycle/🟨️.mjs";

const hosts=[1024,4096,8192,16384,32768,65536,131072,Number.NaN,0];
const second=1000;
const quiet=(granted:number,observed:number,count:number,step=10*second)=>Array.from({length:count},(_,index)=>({granted,observed,now:index*step}));
const sequences=[
 quiet(5905,2400,8),
 quiet(5905,2400,6),
 quiet(5905,3000,8),
 quiet(1800,300,10),
 [...quiet(5905,2400,5),{granted:5905,observed:3600,now:50*second},...quiet(5905,2400,8).map(look=>({...look,now:60*second+look.now}))],
 [{granted:5905,observed:900,now:0},{granted:5905,observed:1200,now:30*second},{granted:5905,observed:800,now:61*second}],
];
const run=(looks:readonly {granted:number;observed:number;now:number}[])=>{
 let state:ReturnType<typeof reservationWatchV1>["state"],shrinks=0;
 return looks.map(look=>{const answer=reservationWatchV1(state,{grantedMegabytes:look.granted,observedMegabytes:look.observed,nowMs:look.now,shrinks},policy);state=answer.state;if(answer.keepMegabytes!==undefined)shrinks++;return answer.keepMegabytes??null;});
};

test("an idle resident process keeps at most a tenth of the physical memory within the declared bounds, and 5 to 6 GB are never kept on a 16 GB host",()=>{
 expect(idleBudgetMegabytesV1(16384)).toBe(1638);
 expect(idleBudgetMegabytesV1(1024)).toBe(policy.idleMinimumMegabytes);
 expect(idleBudgetMegabytesV1(131072)).toBe(policy.idleMaximumMegabytes);
 expect(idleBudgetMegabytesV1(Number.NaN)).toBe(policy.idleMaximumMegabytes);
 for(const host of hosts.filter(Number.isFinite).filter(value=>value>=8192))expect(idleBudgetMegabytesV1(host)).toBeLessThanOrEqual(Math.max(policy.idleMinimumMegabytes,host*policy.idleShareBasisPoints/10000));
});

test("a slice worker recycles above the declared share of the host and never above the declared maximum",()=>{
 expect(sliceRecycleHeapMegabytesV1(16384)).toBe(1638);
 expect(sliceRecycleHeapMegabytesV1(65536)).toBe(recycle.heapMegabytes);
 expect(sliceRecycleHeapMegabytesV1(2048)).toBe(recycle.minimumHeapMegabytes);
 expect(sliceRecycleHeapMegabytesV1(undefined)).toBe(recycle.heapMegabytes);
});

test("a reservation the tree stays under half of for a minute is cut to the highest observation plus half, and a higher observation starts the minute again",()=>{
 const cuts=run(sequences[0]!);
 expect(cuts.filter(cut=>cut!==null)).toEqual([3600]);
 expect(cuts.indexOf(3600)).toBe(6);
 expect(run(sequences[1]!).every(cut=>cut===null)).toBe(true);
 expect(run(sequences[2]!).every(cut=>cut===null)).toBe(true);
 const interrupted=run(sequences[4]!);
 expect(interrupted.slice(0,6).every(cut=>cut===null)).toBe(true);
 expect(interrupted.filter(cut=>cut!==null).length).toBeGreaterThan(0);
});

test("the declared cold load target is 1,536 MB charged: the 4.4 GB of the live cold load misses it, an unmeasured peak never meets it",()=>{
 expect(policy.coldLoadPeakTargetMegabytes).toBe(1536);
 expect(policy.preludeMilliseconds).toBe(600000);
 expect([coldLoadWithinTargetV1(1536),coldLoadWithinTargetV1(1537),coldLoadWithinTargetV1(4431),coldLoadWithinTargetV1(Number.NaN)]).toEqual([true,false,false,false]);
});

test("a cut never goes below the floor, gives back at least the declared minimum and happens at most the declared number of times",()=>{
 expect(run(sequences[3]!).filter(cut=>cut!==null)).toEqual([]);
 const small=reservationWatchV1({sinceMs:0,peakMegabytes:100},{grantedMegabytes:4000,observedMegabytes:100,nowMs:policy.afterMilliseconds,shrinks:0},policy);
 expect(small.keepMegabytes).toBe(policy.floorMegabytes);
 const spent=reservationWatchV1({sinceMs:0,peakMegabytes:100},{grantedMegabytes:4000,observedMegabytes:100,nowMs:policy.afterMilliseconds,shrinks:policy.maximumShrinks},policy);
 expect(spent.keepMegabytes).toBeUndefined();expect(spent.state).toBeUndefined();
 const tiny=reservationWatchV1({sinceMs:0,peakMegabytes:900},{grantedMegabytes:policy.floorMegabytes+policy.minimumGivenMegabytes-1,observedMegabytes:900,nowMs:policy.afterMilliseconds,shrinks:0},policy);
 expect(tiny.keepMegabytes).toBeUndefined();
});

test("the idle budget, the recycle heap and the cut of a reservation equal the answers of the independent Python oracle",()=>{
 const input={retention:policy,recycle,hosts:hosts.map(host=>Number.isNaN(host)?null:host),sequences};
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url))],{input:JSON.stringify(input),encoding:"utf8"});
 expect(python.status).toBe(0);
 const oracle=JSON.parse(python.stdout) as {idle:number[];heap:number[];watch:(number|null)[][]};
 expect(hosts.map(host=>idleBudgetMegabytesV1(host))).toEqual(oracle.idle);
 expect(hosts.map(host=>sliceRecycleHeapMegabytesV1(host))).toEqual(oracle.heap);
 expect(sequences.map(run)).toEqual(oracle.watch);
});
