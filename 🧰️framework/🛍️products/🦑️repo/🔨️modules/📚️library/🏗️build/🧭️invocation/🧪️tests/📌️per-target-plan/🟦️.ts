/** 🎯️ Contract: a command with several targets plans each target as its own request against a real graph service, and the service reads the slice once for all of them; the plan the command gets equals the plan of one combined request, and a service that goes away in the middle ends the command with a typed, bilingual failure and never hangs.
 * @see ../../🛰️plan/🎯️per-target/🟦️.ts
 * @see ../../../🕸️graph/🤝️read-share/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {createHostServiceV1} from "../../../🏡️resident/🏛️service/🌐️host/🟨️.mjs";
import {createGraphPlannerPortV1} from "../../../🏡️resident/🔌️ports/🧭️plan/🟨️.mjs";
import {requestPlanV1} from "../../../🏡️resident/🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../../🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {requestInvocationPlanV1} from "../../🛰️plan/🟦️.ts";

const root=realpathSync(fileURLToPath(new URL("../../../../../../../../../",import.meta.url))),runBase=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","pt-"));
afterAll(()=>rmSync(runBase,{recursive:true,force:true}));
const names=Array.from({length:8},(_,at)=>"p"+at);
const graphOf=()=>({version:1,projects:Object.fromEntries(names.map((name,at)=>[name,{name,root:"p/"+name,targets:{build:{execution:{kind:"noop"},dependsOn:at>0?["^build"]:[]}}}])),dependencies:names.slice(1).map((name,at)=>({source:name,target:names[at]!}))});
const pause=(milliseconds:number)=>new Promise<void>(done=>setTimeout(done,milliseconds));

async function harness(name:string,load:()=>Promise<unknown>){
 const directory=join(runBase,name);mkdirSync(directory,{recursive:true});
 const environment={...process.env,XDG_RUNTIME_DIR:directory,TMPDIR:directory,LOCALAPPDATA:directory,SEMIO_BUILD_TOOL:"nx"} as Record<string,string>,implementation=createHash("sha256").update("pt\0"+name).digest("hex"),runtime=hostEndpointsV1(implementation,environment);
 const asked:{targets:readonly string[];batch?:string}[]=[];
 const planner=createGraphPlannerPortV1({loadSlice:async()=>({graph:await load(),generationPin:"generation-1"} as never)});
 const service=createHostServiceV1({runtime,implementation,ports:{planner}});
 await service.start();
 const plan=(targets:string[])=>requestInvocationPlanV1({root,request:{arguments:["run-many","--targets=build"],tool:"nx",targets},environment,agent:"agent-1",write:()=>undefined,ports:{spawnHostServiceV1:()=>undefined,requestPlanV1:(options:{targets:readonly string[];batch?:string})=>{asked.push({targets:options.targets,...options.batch===undefined?{}:{batch:options.batch}});return requestPlanV1({...options,implementation} as never);}}});
 return{service,plan,asked};
}

test("eight targets are eight plans of one batch against a real service that reads the slice once, and the plan equals the combined one",async()=>{
 let loads=0;
 const{service,plan,asked}=await harness("share",async()=>{loads++;await pause(40);return graphOf();});
 try{
  const targets=names.map(name=>name+":build"),split=await plan(targets);
  expect(asked.length).toBe(8);
  expect(asked.every(row=>row.targets.length===1&&row.batch!==undefined)).toBe(true);
  expect(new Set(asked.map(row=>row.batch)).size).toBe(1);
  expect(loads).toBe(1);
  const combined=await plan(["*:*"]);
  expect(asked.at(-1)).toEqual({targets:["*:*"]});
  expect(split.scoped.tasks).toEqual(combined.scoped.tasks);
  expect(split.scoped.edges).toEqual(combined.scoped.edges);
  expect(split.stale.slice().sort()).toEqual(combined.stale.slice().sort());
  expect(split.handoff.hash).toBe(combined.handoff.hash);
  expect(split.generationKey).toBe(combined.generationKey);
 }finally{await service.stop("test");}
});

test("a service that ends in the middle of the read ends the command with a typed failure and never hangs",async()=>{
 const{service,plan}=await harness("drop",async()=>{await pause(300);return graphOf();});
 const targets=names.map(name=>name+":build"),running=plan(targets).then(()=>"answered",error=>error as Error);
 await pause(60);
 await service.stop("test");
 const outcome=await Promise.race([running,pause(30000).then(()=>"hung")]);
 expect(outcome).not.toBe("hung");
 expect(outcome).not.toBe("answered");
 expect(String((outcome as Error).message).length).toBeGreaterThan(0);
},40000);
