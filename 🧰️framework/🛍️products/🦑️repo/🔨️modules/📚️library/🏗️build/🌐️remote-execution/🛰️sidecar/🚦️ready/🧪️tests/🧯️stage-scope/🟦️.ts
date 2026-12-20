/** 🧯️ Contract: a ready machine whose stage failed does not retry it in a loop because peers edit other files: the failure holds its back-off while the digest of its own stage inputs is the one it failed on, a changed stage input retries after the floor and never later than the back-off, and the verdicts equal an independent Python judgment; the decision of the loop follows (`backoff` while held, `run` once it may).
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {READY_POLICY_V1 as P,readyDecideV1,readyStageRetryV1,type ReadyFailureV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

test("when a failed stage may run again equals the independent judgment and the hand-written expectation",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8",input:JSON.stringify(vectors)});
 expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as (number|null)[];
 for(const [index,row] of vectors.cases.entries()){
  const got=readyStageRetryV1(row.failure as never,row.input as never);
  expect(got,row.id).toBe(row.retry);
  expect(got,row.id).toBe(expected[index]!);
 }
});

const failure=(over:Partial<ReadyFailureV1>={}):ReadyFailureV1=>({digest:"plan-1",stage:"repo-mcp",attempts:9,exit:1,code:"stage-failed",nextAttemptMs:10_000_000+P.backoffMaximumMilliseconds,atMs:10_000_000,tail:[],stageDigest:"s-1",tree:"t-1",...over});
const decide=(input:{digest:string;stageDigest:string;now:number;tree:{stamp:string;changedMs:number}|null;failure:ReadyFailureV1})=>readyDecideV1({server:false,digest:input.digest,stages:[{name:"native",digest:"s-n"},{name:"repo-mcp",digest:input.stageDigest}],done:{native:"s-n"},marker:true,repo:true,human:false,lease:"free",inflight:null,memoryOk:true,failure:input.failure,tree:input.tree,now:input.now});

test("a peer edit that leaves the stage inputs alone never restarts the failing stage before its back-off, however often the tree changes",()=>{
 for(const step of [1,2,3,60,119,121,299,301,600]){
  const decision=decide({digest:`plan-${step}`,stageDigest:"s-1",now:10_000_000+step*1000,tree:{stamp:`t-${step}`,changedMs:10_000_000+step*1000-1000},failure:failure()});
  expect(decision.action,`${step} s`).toBe("backoff");expect(decision.stageIndex).toBe(1);
 }
});

test("a change of the stage's own inputs retries after the floor, not at once",()=>{
 const floor=P.stageChangeRetryFloorMilliseconds;
 expect(decide({digest:"plan-2",stageDigest:"s-2",now:10_000_000+1000,tree:null,failure:failure()}).action).toBe("backoff");
 expect(decide({digest:"plan-2",stageDigest:"s-2",now:10_000_000+floor-1,tree:null,failure:failure()}).action).toBe("backoff");
 expect(decide({digest:"plan-2",stageDigest:"s-2",now:10_000_000+floor,tree:null,failure:failure()}).action).toBe("run");
});

test("the back-off of the failures in a row doubles up to its bound",()=>{
 expect(P.stageChangeRetryFloorMilliseconds).toBeLessThan(P.backoffMaximumMilliseconds);
 const waits=[1,2,3,4,5,6,7,8,12,27].map(attempts=>{const wait=Math.min(P.backoffMaximumMilliseconds,P.backoffInitialMilliseconds*2**(attempts-1));return wait;});
 expect(waits.every((wait,index)=>index===0||wait>=waits[index-1]!)).toBe(true);
 expect(waits.at(-1)).toBe(P.backoffMaximumMilliseconds);
});
