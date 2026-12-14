import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {summarizeNativeFrameTrace} from "./native-frame-trace.mjs";

const fixture=JSON.parse(readFileSync(new URL("./native-frame-trace-fixture.json",import.meta.url),"utf8"));
test("a GPU completion and an unrelated commit do not qualify a frame",()=>{
 const python=`import json,sys
x=json.load(sys.stdin)
g={}
for line in x["lines"]:
 if "[TRACE] renderer frame-link " not in line: continue
 row=dict(word.split("=",1) for word in line.split()[3:])
 k=(row["frame"],row["scene"],row["preview"])
 entry=g.setdefault(k,{})
 entry[row["stage"]]=float(row["time_ms"])
 if row["stage"]=="committed" and "operation" in row: entry["operation"]=row["operation"]
done=[]
for (frame,scene,preview), row in g.items():
 if not {"start","packet","gpu_complete","committed"}<=row.keys(): continue
 delivery=[row[k] for k in ("start","packet","gpu_complete","committed")]
 if delivery!=sorted(delivery): continue
 a,b,c,d=delivery
 done.append(dict(frame=frame,scene=scene,preview=preview,preparationMilliseconds=b-a,gpuMilliseconds=c-b,acknowledgementMilliseconds=d-c,totalMilliseconds=d-a))
 if "operation" in row: done[-1]["rasterOperation"]=row["operation"]
print(json.dumps(dict(committed=done,gpuWithoutCommit=sum("gpu_complete" in row and "committed" not in row for row in g.values()),commitWithoutCompleteChain=sum("committed" in row for row in g.values())-len(done))))`;
 const cmd=spawnSync("repo",["tools","exec","--light","python","--","-c",python],{input:JSON.stringify(fixture),encoding:"utf8"});
 assert.equal(cmd.status,0,cmd.stderr);
 const json=cmd.stdout.split("\n").find(line=>line.startsWith("{"));
 assert.deepEqual(JSON.parse(json),fixture.expected);
 assert.deepEqual(summarizeNativeFrameTrace(fixture.lines),fixture.expected);
});
