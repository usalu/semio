import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import Ajv from"ajv";
import fleetSchema from"../../🧬️schema/🔣️.json";
import{createFileEventBudgetV1,createFileEventGateV1}from"../🟦️.ts";
const policy=fleetSchema.definitions.Policy.const.fileEvents;
test("the file-event budget follows a sliding window and agrees with an independent Python model on random write sequences",()=>{
 let seed=12345;const next=(limit:number)=>{seed=(seed*1103515245+12345)&0x7fffffff;return seed%limit;};
 const steps=Array.from({length:400},()=>({advance:next(3000),cost:1+next(4),force:next(5)===0})),small={maximumPerMinute:30,windowMilliseconds:60000,costs:policy.costs};
 let at=0;const budget=createFileEventBudgetV1(small,()=>at),actual:[boolean,number,number][]=[];
 for(const step of steps){at+=step.advance;const accepted=step.force?(budget.force(step.cost),true):budget.spend(step.cost);actual.push([accepted,budget.used(),budget.waitMilliseconds()]);}
 const oracle=JSON.parse(spawnSync("python3",["-I","-c",`import json,sys
steps=json.loads(sys.argv[1]);limit,window=30,60000
events=[];at=0;out=[]
for s in steps:
    at+=s['advance'];events=[e for e in events if at-e[0]<window]
    used=sum(e[1] for e in events)
    if s['force']:events.append((at,s['cost']));ok=True
    elif used+s['cost']<=limit:events.append((at,s['cost']));ok=True
    else:ok=False
    used=sum(e[1] for e in events)
    wait=0
    if used>=limit and events:wait=max(0,events[0][0]+window-at)
    out.append([ok,used,wait])
print(json.dumps(out))`,JSON.stringify(steps)],{encoding:"utf8"}).stdout) as [boolean,number,number][];
 expect(actual).toEqual(oracle);
 expect(actual.some(row=>row[0]===false)&&actual.some(row=>row[0]===true)).toBe(true);
});
test("the declared budget is a closed schema row and every cost is a positive count of events",()=>{
 const validate=new Ajv({strict:false}).compile({type:"object",additionalProperties:false,required:["maximumPerMinute","windowMilliseconds","costs","description"],properties:{description:{type:"string"},maximumPerMinute:{type:"integer",minimum:1},windowMilliseconds:{type:"integer",minimum:1000},costs:{type:"object",additionalProperties:false,required:["rewrite","remove","marker"],properties:{rewrite:{type:"integer",minimum:1},remove:{type:"integer",minimum:1},marker:{type:"integer",minimum:1}}}}});
 expect(validate(policy),JSON.stringify(validate.errors)).toBe(true);
});

test("a liveness writer gated by the budget skips writes over the budget but is never silent for longer than its floor, and agrees with a Python model",()=>{
 const gate=(maximum:number,floor:number)=>{let at=0;const budget=createFileEventBudgetV1({maximumPerMinute:maximum,windowMilliseconds:60000},()=>at);return{move:(ms:number)=>{at+=ms;},gate:createFileEventGateV1(budget,{floorMilliseconds:floor},()=>at)};};
 const steps=Array.from({length:300},(_,index)=>({advance:1000+(index%7)*100,cost:3})),run=gate(12,10000),actual:boolean[]=[];
 for(const step of steps){run.move(step.advance);actual.push(run.gate.allow(step.cost));}
 const oracle=JSON.parse(spawnSync("python3",["-I","-c",`import json,sys
steps=json.loads(sys.argv[1]);limit,window,floor=12,60000,10000
events=[];at=0;last=None;out=[]
for s in steps:
    at+=s['advance'];events=[e for e in events if at-e[0]<window]
    used=sum(e[1] for e in events)
    if used+s['cost']<=limit:events.append((at,s['cost']));last=at;ok=True
    elif last is None or at-last>=floor:events.append((at,s['cost']));last=at;ok=True
    else:ok=False
    out.append(ok)
print(json.dumps(out))`,JSON.stringify(steps)],{encoding:"utf8"}).stdout) as boolean[];
 expect(actual).toEqual(oracle);
 expect(actual.filter(Boolean).length).toBeLessThan(steps.length);
 let silent=0,longest=0;for(const [index,ok] of actual.entries()){if(ok)silent=0;else silent+=steps[index]!.advance;longest=Math.max(longest,silent);}
 expect(longest,"never silent beyond the floor").toBeLessThan(10000+1700);
});
