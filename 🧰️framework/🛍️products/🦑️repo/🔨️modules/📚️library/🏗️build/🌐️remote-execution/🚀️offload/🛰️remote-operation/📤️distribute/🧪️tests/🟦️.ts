import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {distributeTaskGraphV1,taskWavesV1,type DistributionPlanV1} from "../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const planOf=(dependencies:Record<string,string[]>):DistributionPlanV1=>({tasks:{tasks:Object.fromEntries(Object.keys(dependencies).map(id=>[id,{id}])),dependencies}});
const playShaped=(prepares:number):Record<string,string[]>=>({gate:[],...Object.fromEntries(Array.from({length:prepares},(_,index)=>[`p${index}`,[]])),build:["gate",...Array.from({length:prepares},(_,index)=>`p${index}`)]});

test("the waves of a plan equal the vectors and an independent python model; a cycle is refused by both",()=>{
 const oracle=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const model=JSON.parse(oracle.stdout) as {waves:unknown[];cycle:boolean};
 vectors.graphs.forEach((row,index)=>{
  if("dependencies" in row){expect(taskWavesV1(planOf(row.dependencies as never)),row.name).toEqual(row.waves as never);expect(model.waves[index],row.name+" python").toEqual(row.waves);}
  else{expect(taskWavesV1(planOf(Object.fromEntries(Array.from({length:row.prepares!},(_,i)=>[`p${i}`,[]] as [string,string[]]))as never)).map(wave=>wave.length)).toEqual([row.prepares!]);}
 });
 expect(()=>taskWavesV1(planOf(vectors.cycle as never))).toThrow("cycle");expect(model.cycle).toBe(true);
});

test("independent tasks start together up to the concurrency, a task never starts before its dependencies are done, every task runs once and remotable ones are offered to the fleet",async()=>{
 const plan=planOf(playShaped(44)),order:string[]=[],finished=new Set<string>();let running=0,peak=0;
 const records=await distributeTaskGraphV1({plan,concurrency:10,remotable:id=>id.startsWith("p"),run:async(id,remote)=>{
  for(const need of plan.tasks.dependencies[id]!)expect(finished.has(need),`${id} after ${need}`).toBe(true);
  running++;peak=Math.max(peak,running);order.push(id);
  await new Promise(done=>setTimeout(done,2));
  running--;finished.add(id);return remote?{where:"remote" as const,worker:`w${order.length%10}`}:{where:"local" as const};
 }});
 expect(records.length).toBe(46);expect(new Set(order).size).toBe(46);expect(peak).toBe(10);
 expect(records.filter(row=>row.where==="remote").length).toBe(44);
 expect(new Set(records.filter(row=>row.where==="remote").map(row=>row.worker)).size).toBeGreaterThan(1);
 expect(records.at(-1)!.id).toBe("build");
});

test("the first failure stops starting tasks, lets the running ones settle and is thrown; a cancelled signal reaches the runners",async()=>{
 const plan=planOf({a:[],b:[],c:["a","b"]}),seen:string[]=[];
 await expect(distributeTaskGraphV1({plan,concurrency:2,remotable:()=>true,run:async(id,_remote,signal)=>{seen.push(id);if(id==="a")throw Error("boom");await new Promise(done=>setTimeout(done,5));expect(signal.aborted).toBe(true);return{where:"local" as const};}})).rejects.toThrow("boom");
 expect(seen).toEqual(["a","b"]);
});
