/** 📏️ Contract: the bytes the taken memo keeps never pass its declared budget, whatever the number of owners: a table of steps (language-agnostic, in `🔣️.json` beside this file) gives the retained bytes, the owners kept in order and the budget evictions after every step, an independent CPython model (`collections.OrderedDict`) computes the same table from the same steps, and a read of N and of 4N synthetic owners holds the same bounded bytes.
 * @see ../../🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {TAKEN_MEMO_POLICY_V1,createTakenMemoV1} from "../../🟨️.mjs";

type Step={op:"remember"|"forget";owner:string;textBytes?:number;rows?:number};
type Row={retainedBytes:number;owners:string[];evictedBudget:number};
type Table={version:1;maximumMegabytes:number;rowBytes:number;cases:{name:string;steps:Step[];expected:Row[]}[]};
const table=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")) as Table;
const MEGABYTE=1048576,project=(bytes:number)=>({pad:"x".repeat(Math.max(0,bytes-10))}),rowsOf=(count:number)=>Array.from({length:count},(_,at)=>({kind:"file",path:"p"+at}));
const memoOf=(policy:{maximumMegabytes:number;rowBytes:number})=>createTakenMemoV1({holds:()=>true,retain:()=>{},policy});
const names=(memo:ReturnType<typeof memoOf>,universe:readonly string[])=>memo.replay(universe.map(name=>({name,key:"k"}))).then(rows=>rows.map(row=>row.name));

const MODEL=`
import json,sys
from collections import OrderedDict
doc=json.load(sys.stdin);budget=doc["maximumMegabytes"]*1048576;rb=doc["rowBytes"];out=[]
for case in doc["cases"]:
    od=OrderedDict();ret=0;ev=0;trace=[]
    for st in case["steps"]:
        o=st["owner"]
        if st["op"]=="forget":
            if o in od: ret-=od.pop(o)
        else:
            b=st["textBytes"]+st["rows"]*rb
            if o in od: ret-=od.pop(o)
            if b>budget: ev+=1
            else:
                od[o]=b;ret+=b
                while ret>budget:
                    k,v=od.popitem(last=False);ret-=v;ev+=1
        trace.append({"retainedBytes":ret,"owners":list(od.keys()),"evictedBudget":ev})
    out.append(trace)
print(json.dumps(out))
`;

test("the declared policy equals the schema file and the table equals its schema",()=>{
 expect({...TAKEN_MEMO_POLICY_V1}).toEqual(schema.definitions.Policy.const);
 expect(table.version).toBe(1);
 for(const key of schema.definitions.Cases.required)expect(key in table).toBe(true);
});

test("every step of the table gives the retained bytes, the owners in order and the evictions an independent CPython model gives",async()=>{
 const model=spawnSync("python3",["-I","-c",MODEL],{input:JSON.stringify(table),encoding:"utf8"});
 expect(model.status).toBe(0);
 const expected=JSON.parse(model.stdout) as Row[][];
 table.cases.forEach((one,at)=>expect(one.expected).toEqual(expected[at]));
 for(const one of table.cases){
  const memo=memoOf({maximumMegabytes:table.maximumMegabytes,rowBytes:table.rowBytes}),universe=[...new Set(one.steps.map(step=>step.owner))];
  one.steps.forEach((step,index)=>{
   if(step.op==="forget")memo.forget(step.owner);
   else memo.remember(step.owner,{key:"k",project:project(step.textBytes!),rows:rowsOf(step.rows!)});
   const row=one.expected[index],stats=memo.stats();
   expect([one.name,index,stats.retainedBytes,stats.evictedBudget]).toEqual([one.name,index,row.retainedBytes,row.evictedBudget]);
   expect(stats.entries).toBe(row.owners.length);
  });
  const kept=await names(memo,universe);
  expect(kept.sort()).toEqual([...one.expected.at(-1)!.owners].sort());
 }
});

test("a read of N and of 4N owners keeps the same bounded bytes: retained and peak bytes stay under the budget and do not grow with the owners",async()=>{
 const policy={maximumMegabytes:1,rowBytes:160},owners=100,measure=(count:number)=>{
  const memo=memoOf(policy);
  for(let at=0;at<count;at++)memo.remember("owner-"+at,{key:"k",project:project(20000),rows:rowsOf(100)});
  return memo.stats();
 },small=measure(owners),large=measure(4*owners);
 expect(owners*(20000+100*160)).toBeGreaterThan(2*MEGABYTE);
 for(const stats of [small,large]){expect(stats.retainedBytes).toBeLessThanOrEqual(MEGABYTE);expect(stats.peakBytes).toBeLessThanOrEqual(MEGABYTE);expect(stats.budgetBytes).toBe(MEGABYTE);}
 expect(large.retainedBytes).toBeLessThan(2*small.retainedBytes);
 expect(large.entries).toBeLessThan(2*small.entries);
 expect(large.remembered).toBe(4*owners);
 expect(large.evictedBudget).toBe(large.remembered-large.entries);
});

test("an owner the memo no longer keeps is taken again, one it keeps is answered with the project it remembered",async()=>{
 const memo=memoOf({maximumMegabytes:1,rowBytes:160});
 for(let at=0;at<100;at++)memo.remember("owner-"+at,{key:"k",project:{at},rows:rowsOf(1000)});
 const kept=await memo.replay(Array.from({length:100},(_,at)=>({name:"owner-"+at,key:"k"})));
 expect(kept.length).toBe(memo.stats().entries);
 expect(kept.length).toBeLessThan(100);
 for(const row of kept)expect(row.project).toEqual({at:Number(row.name.slice(6))});
 expect(kept.at(-1)!.name).toBe("owner-99");
 expect(memo.stats().retainedBytes).toBeLessThanOrEqual(MEGABYTE);
});

test("the default budget is the declared one and clear and eviction by path leave no bytes behind",()=>{
 const memo=createTakenMemoV1({holds:()=>true,retain:()=>{}});
 expect(memo.stats().budgetBytes).toBe(TAKEN_MEMO_POLICY_V1.maximumMegabytes*MEGABYTE);
 memo.remember("a",{key:"k",project:{},rows:[{kind:"file",path:"x/y"}]});
 memo.remember("b",{key:"k",project:{},rows:[{kind:"file",path:"z"}]});
 expect(memo.evictReferencing(["x/y"])).toBe(1);
 expect(memo.stats().retainedBytes).toBe(2+160);
 memo.clear();
 expect(memo.stats().retainedBytes).toBe(0);
});
