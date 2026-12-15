/** 🔓️ Contract: a `show` query under the explicit graph policy `current` only reads a sealed store, so it asks the machine-wide capacity gate for nothing and never queues behind a busy host; every other `show` and every other policy still asks, and an independent Python reading of the same argument vectors agrees. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {requirePinnedTestToolV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {buildCapacityAskV1,sealedCurrentReadV1,withBuildCapacityV1} from "../../🟦️.ts";

import vectors from "./🔣️.json" with {type:"json"};
const python=requirePinnedTestToolV1("python"),script=`
import json,sys
for row in json.load(sys.stdin):
    args,env=row["args"],row["environment"]
    head=args[:args.index("--")] if "--" in args else args
    operation=head[0]
    subject=head[1] if len(head)>1 else ""
    if env.get("SEMIO_BUILD_REUSE_GRAPH")=="true" or "SEMIO_BUILD_GENERATION_PIN" in env or operation=="graph" and env.get("SEMIO_BUILD_GRAPH_VERIFY")=="1":
        print("false");continue
    graph=operation=="graph"
    names=operation=="show" and subject in ("projects","targets")
    one=operation=="show" and subject=="project" and len(head)>2 and not head[2].startswith("-")
    policy=env.get("SEMIO_BUILD_GRAPH_POLICY")
    position=1
    while position<len(head):
        word=head[position]
        if word=="--graph-policy":
            position+=1
            policy=head[position] if position<len(head) else ""
        elif word.startswith("--graph-policy="):
            policy=word.split("=",1)[1]
        position+=1
    print(json.dumps((graph or names or one) and (policy=="current" or policy is None and (graph or names))))
`;
test("current reads defer capacity according to the same neutral inputs as Python",()=>{
 const run=spawnSync(python,["-I","-c",script],{input:JSON.stringify(vectors),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as boolean);
 expect(vectors.map(({args,environment})=>sealedCurrentReadV1(args.slice(0,args.indexOf("--")<0?undefined:args.indexOf("--")),environment))).toEqual(expected);
 expect(expected).toEqual(vectors.map(row=>row.sealed));
 expect(vectors.map(({args,environment})=>buildCapacityAskV1(args,environment)===undefined)).toEqual(expected);
 expect(buildCapacityAskV1(["graph","--graph-policy=current"],{},undefined,undefined,true)?.operation).toBe("graph");
});

test("current graph and catalogue discovery pass the capacity door untouched: no grant, no disk admission, the body runs with the original arguments",async()=>{
 for(const args of [["graph","--graph-policy=current"],["graph"],["show","projects"],["show","project","p","--graph-policy=current"],["show","projects","--graph-policy","current"],["show","project","p","--tool=nx","--graph-policy=current"]]){
  const written:string[]=[],granted=await withBuildCapacityV1(args,{},async (value:{args:readonly string[];handle?:unknown})=>value,{write:line=>written.push(line),disk:{partition:()=>{throw new Error("disk admission must not run");}}});
  expect((granted as {handle?:unknown}).handle).toBeUndefined();
  expect((granted as {args:unknown}).args).toEqual(args);
  expect(written).toEqual([]);
 }
});
