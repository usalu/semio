import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {randomUUID} from "node:crypto";
import {openHostSchedulerStoreV1} from "../../../../🗓️scheduler/📈️learn/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../../🌡️host-capacity/🟦️.ts";
import {readLiveHostGrantV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {runScheduledInvocationV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const base=mkdtempSync(join(tmpdir(),"semio-scheduled-grant-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));

for(const row of vectors.cases)test("a scheduled job "+row.name+": its children "+(row.grantInside?"borrow":"carry no")+" capacity grant beside the job token",async()=>{
 const environment:NodeJS.ProcessEnv={...process.env,SEMIO_SCHEDULER_DIRECTORY:join(base,row.name+"-scheduler"),SEMIO_HOST_CAPACITY_DIRECTORY:join(base,row.name+"-capacity"),SEMIO_LANGUAGE:"en"};
 for(const name of [...vectors.grantVariables,vectors.jobVariable,"SEMIO_HOST_CAPACITY"])delete environment[name];
 let inside:{job?:string;grant?:string;reserved?:number}|undefined;
 const outcome=await runScheduledInvocationV1({args:["test-rust","crate::check"],fingerprint:randomUUID(),workspace:base,environment,write:()=>undefined,store:openHostSchedulerStoreV1(environment),estimate:vectors.estimate,...row.grant?{grant:true as const}:{},work:async()=>{
  const grant=environment[vectors.grantVariables[0]!];
  inside={job:environment[vectors.jobVariable],grant,reserved:grant===undefined?undefined:readLiveHostGrantV1(environment,grant,BUILD_HOST_CAPACITY_POLICY_V1)?.reservedMegabytes};
 }});
 expect(outcome.exit).toBe("ok");
 expect(inside?.job).toBeDefined();
 expect(inside?.grant!==undefined,"grant inside").toBe(row.grantInside);
 if(row.grantInside)expect(inside?.reserved).toBeGreaterThan(0);
 for(const name of vectors.grantVariables)expect(environment[name],name+" after").toBeUndefined();
 expect(environment[vectors.jobVariable]).toBeUndefined();
},60000);
