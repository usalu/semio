/** 🪴️ A build that a full dependencies image refused is recognised anywhere in its error chain, and only that refusal: the finder equals an independent Python model on every case. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};
import {concurrentProtocolV1} from "../../🚦️concurrent/🟦️.ts";
import {javascriptDependencyAdmissionRefusalV1} from "../🟦️.ts";

const oracle=`import json,sqlite3,sys
d=json.loads(sys.argv[1])
connection=sqlite3.connect(":memory:")
def find(e,depth=0):
    if depth>8 or not isinstance(e,dict): return None
    if e.get("name")=="NativeDirectoryCapacityExceeded" and isinstance(e.get("partition"),str) and all(type(e.get(k)) is int for k in ("capacityBytes","measuredBytes","requestBytes")):
        free,needed=connection.execute("""SELECT max(0,:capacity-:measured),
            max(0,:capacity-:measured)+max(1,:measured+:request-:capacity)+iif(:request=0,:step,0)
        """,dict(capacity=e["capacityBytes"],measured=e["measuredBytes"],request=e["requestBytes"],step=d["growthStepBytes"])).fetchone()
        return {"scope":".","neededBytes":needed,"freeBytes":free,"partition":e["partition"]}
    if e.get("purpose")=="dependency-admission-refusal" and isinstance(e.get("scope"),str) and type(e.get("neededBytes")) is int and type(e.get("freeBytes")) is int:
        return {"scope":e["scope"],"neededBytes":e["neededBytes"],"freeBytes":e["freeBytes"]}
    for n in [e.get("cause")]+(e["errors"] if isinstance(e.get("errors"),list) else []):
        f=find(n,depth+1)
        if f: return f
    return None
print(json.dumps({c["id"]:find(c["error"]) for c in d["cases"]}))`;

test("the admission refusal is found in every error chain shape and equals the independent Python model",()=>{
 expect(fixture.growthStepBytes).toBe(concurrentProtocolV1.admission.growth.stepBytes);
 const run=spawnSync("python3",["-I","-c",oracle,JSON.stringify(fixture)],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const independent=JSON.parse(run.stdout);
 for(const row of fixture.cases){expect(javascriptDependencyAdmissionRefusalV1(row.error)??null,row.id).toEqual(row.expected);expect(independent[row.id],row.id).toEqual(row.expected);}
});

test("the refusal a real thrown error carries (its cause record) is found through the message-only error that wraps it",()=>{
 const cause={version:1,purpose:"dependency-admission-refusal",scope:".",neededBytes:2200642356,freeBytes:1464520704};
 expect(javascriptDependencyAdmissionRefusalV1(new Error("The dependencies image cannot hold one more generation",{cause:new AggregateError([new Error("x"),Error("y",{cause})])}))).toEqual({scope:".",neededBytes:2200642356,freeBytes:1464520704});
 expect(javascriptDependencyAdmissionRefusalV1(new Error("The dependencies image cannot hold one more generation"))).toBeUndefined();
});

test("every caller that synchronizes dependency generations goes through the growable storage, so a full image grows instead of refusing",()=>{
 for(const path of ["🏗️build/📜️script.ts","🏗️build/🚀️bootstrap/🟦️.ts","⚡️caching/🚀️bootstrap/📦️dependencies/⌨️commands/🟦️.ts"]){
  const source=readFileSync(join(import.meta.dir,"../../../../../",path),"utf8");
  expect(source,path).toContain("🪴️image-growth/🌿️storage/🟦️.ts");
  expect(source,path).not.toMatch(/await withJavascriptDependencyStorageV1\([^)]*\(store,actual\)=>prepareJavascriptDependencies\("sync"/u);
 }
});
