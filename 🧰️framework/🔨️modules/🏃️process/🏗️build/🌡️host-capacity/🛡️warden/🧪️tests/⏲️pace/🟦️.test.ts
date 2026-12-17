import {TEST_WARDEN_INPUT_V1} from "../🎛️policy/🟦️.ts";
/** ⏲️ Contract: the loop of the warden waits as long as its tick costs (`paceHostWardenV1`): the authored interval, stretched so the tick uses at most its duty share of a core and never longer than the cap, the same numbers an independent Python oracle computes from the fixture; and the loop applies it, with a fake host and an injected clock, in calm, quiet and guarded host states.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {HOST_WARDEN_POLICY_V1,paceHostWardenV1,type HostWardenHostV1,type HostWardenRowV1} from "../../🟦️.ts";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import sample from "./🔣️.json";

const asPolicy=(over:Partial<typeof HOST_WARDEN_POLICY_V1>)=>({...HOST_WARDEN_POLICY_V1,...over});

test("the pace of a tick equals the independent oracle and the fixture rows",()=>{
 const done=Bun.spawnSync([testPythonV1()??Bun.which("python3")??"python3","-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{stdin:new TextEncoder().encode(JSON.stringify(sample))});
 expect(done.exitCode).toBe(0);
 const expected=JSON.parse(done.stdout.toString()) as number[],policy=asPolicy(sample.policy);
 expect(expected).toHaveLength(sample.cases.length);
 sample.cases.forEach((item,index)=>{
  expect(paceHostWardenV1(policy,{baseMilliseconds:item.baseMilliseconds,costMilliseconds:item.costMilliseconds,tight:item.tight, urgent:"urgent" in item&&item.urgent}),item.name).toBe(item.expect);
  expect(expected[index],item.name).toBe(item.expect);
 });
});

test("the shipped duty shares are shares of one core and the cap keeps a slow warden alive",()=>{
 const policy=HOST_WARDEN_POLICY_V1;
 expect(policy.dutyCalmBasisPoints).toBeGreaterThan(0);
 expect(policy.dutyCalmBasisPoints).toBeLessThan(policy.dutyTightBasisPoints);
 expect(policy.dutyTightBasisPoints).toBeLessThanOrEqual(1000);
 expect(policy.dutyCalmBasisPoints).toBeLessThanOrEqual(500);
 expect(policy.paceMaximumMilliseconds).toBeGreaterThanOrEqual(policy.calmMilliseconds);
 expect(policy.urgentPaceMaximumMilliseconds).toBeGreaterThanOrEqual(policy.tightMilliseconds);
 expect(policy.urgentPaceMaximumMilliseconds).toBeLessThan(policy.paceMaximumMilliseconds);
 expect(policy.quietMilliseconds).toBeGreaterThanOrEqual(policy.calmMilliseconds);
 expect(policy.paceWindow).toBeGreaterThanOrEqual(1);
});

const host=(available:number,over:Partial<HostWardenHostV1>={}):HostWardenHostV1=>({totalMegabytes:16384,availableMegabytes:available,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"normal",swapFreeMegabytes:null,swapVolumeFreeMegabytes:null,...over});
const row=(pid:number,parent:number,command:string,memoryKilobytes:number):HostWardenRowV1=>({pid,parent,group:parent,memoryKilobytes,stopped:false,elapsedSeconds:600,start:`s${pid}`,command});

/** 🏁️ Runs `ticks` ticks against a fake host whose every sample costs `cost` milliseconds of the injected clock and returns the waits the loop asked for. */
const waits=async(options:{available:number;rows:readonly HostWardenRowV1[];cost:number;ticks:number;host?:Partial<HostWardenHostV1>;policy?:Partial<typeof HOST_WARDEN_POLICY_V1>}):Promise<number[]>=>{
 const base=mkdtempSync(join(tmpdir(),"warden-pace-")),directory=join(base,"warden"),asked:number[]=[];let clock=1_800_000_000_000;
 mkdirSync(directory,{recursive:true});
 try{
  await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,maxTicks:options.ticks,code:"pace",workspaces:["/work/semio"],grants:()=>[],waiters:()=>[],policy:asPolicy({idleMilliseconds:3_600_000,...options.policy}),
   ports:{directory,now:()=>clock,write:()=>undefined,mode:()=>"observe",signal:()=>undefined,table:async()=>options.rows,
    sample:async()=>{clock+=options.cost;return host(options.available,options.host);},sleep:async milliseconds=>{asked.push(milliseconds);clock+=milliseconds;}}});
  return asked;
 }finally{rmSync(base,{recursive:true,force:true});}
};

const idle=[row(1,0,"/sbin/init",9000),row(2,1,"/usr/sbin/cfprefsd",4000)];
const busy=[...idle,row(10,1,"/work/semio/.cache/b/t/m/bun/h0/bun test a.test.ts",300000)];

test("a quiet calm host with nothing to guard is sampled at the quiet interval",async()=>{
 const asked=await waits({available:9000,rows:idle,cost:1,ticks:4});
 expect(asked.length).toBe(4);
 expect(asked.slice(1)).toEqual(Array(3).fill(HOST_WARDEN_POLICY_V1.quietMilliseconds));
});

test("a calm host with a subject to guard is sampled at the calm interval",async()=>{
 const asked=await waits({available:9000,rows:busy,cost:1,ticks:4});
 expect(asked.slice(1)).toEqual(Array(3).fill(HOST_WARDEN_POLICY_V1.calmMilliseconds));
});

test("a guarded host is sampled at the tight interval while the tick is cheap and at its duty share when the tick is dear",async()=>{
 const cheap=await waits({available:1200,rows:busy,cost:5,ticks:4});
 expect(cheap.slice(1)).toEqual(Array(3).fill(HOST_WARDEN_POLICY_V1.tightMilliseconds));
 const dear=await waits({available:1200,rows:busy,cost:400,ticks:5});
 const expected=paceHostWardenV1(HOST_WARDEN_POLICY_V1,{baseMilliseconds:HOST_WARDEN_POLICY_V1.tightMilliseconds,costMilliseconds:400,tight:true});
 expect(expected).toBeGreaterThan(HOST_WARDEN_POLICY_V1.tightMilliseconds);
 expect(dear.slice(2)).toEqual(Array(3).fill(expected));
});

test("a critically pressured swapping host cannot be duty-throttled to the calm cap",async()=>{
 const asked=await waits({available:500,rows:busy,cost:900,ticks:5,host:{pressure:"critical",swapOutMegabytesPerSecond:180}});
 expect(asked.slice(2)).toEqual(Array(3).fill(1250));
});

test("a dear tick on a calm host is stretched to the calm duty share and never beyond the cap",async()=>{
 const asked=await waits({available:9000,rows:busy,cost:150,ticks:5});
 expect(asked.slice(2)).toEqual(Array(3).fill(paceHostWardenV1(HOST_WARDEN_POLICY_V1,{baseMilliseconds:HOST_WARDEN_POLICY_V1.calmMilliseconds,costMilliseconds:150,tight:false})));
 const slow=await waits({available:9000,rows:busy,cost:4000,ticks:5});
 expect(Math.max(...slow)).toBe(HOST_WARDEN_POLICY_V1.paceMaximumMilliseconds);
});
