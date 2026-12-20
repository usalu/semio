/** 🔎️ Every generation that still holds the dependencies image is named with the first reason that keeps it and who holds it: the classification equals an independent Python model, so a full image always says what to release. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import fixture from "./retention.json" with {type:"json"};
import {concurrentRetentionSummaryV1,concurrentRetentionV1} from "../🟦️.ts";

const oracle=`import json,sys
d=json.loads(sys.argv[1])
cur=set(d["current"]);bound=set(d["bound"]);live=set(d["live"]);out=[]
for name in sorted(d["names"]):
    owners=sorted(c["id"] for c in d["consumers"] if name in c["keys"]);readers=sorted(d["readers"].get(name,[]))
    if name in cur: r,h="current",[]
    elif owners: r,h="consumer",owners
    elif name in bound: r,h="provider",[]
    elif name in live or ".x"+name in live: r,h="binding",[]
    elif readers: r,h="reader",readers
    else: r,h="unreferenced",[]
    out.append({"name":name,"reason":r,"holders":h})
print(json.dumps(out))`;

test("the retention classification equals an independent Python model and names consumers and readers",()=>{
 const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify(fixture.input)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const rows=concurrentRetentionV1(fixture.input as never);
 expect(rows).toEqual(fixture.expected as never);expect(JSON.parse(run.stdout)).toEqual(fixture.expected);
 expect(concurrentRetentionSummaryV1(rows)).toBe(fixture.summary);
});

test("the summary lists at most the declared number of held generations and leaves the unreferenced ones out",()=>{
 const names=Array.from({length:40},(_,index)=>String(index).padStart(2,"0").repeat(10));
 const rows=concurrentRetentionV1({names,current:[],consumers:[{id:"1".repeat(20),keys:names}],bound:names,live:[],readers:{}});
 expect(concurrentRetentionSummaryV1(rows,3)).toBe("consumer 40; "+names.slice(0,3).map(name=>name+"=consumer[11111111111111111111]").join(" "));
});
