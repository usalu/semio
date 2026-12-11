import {test,expect} from "bun:test";
import {EventEmitter} from "node:events";
import {PassThrough} from "node:stream";
import type {ChildProcess} from "node:child_process";
import cases from "./grouped-norm-verdict-cases.json";
import {normBatchVerdictV1,normFullBatchesV1} from "./grouped-norm-verdict.ts";
import {groupedNormReplayV1} from "./grouped-norm-replay.ts";

const row=(status:string,id:string)=>`(${status}) ${id==="remedy"?"the EN 1992 remedy applies and undoes with exact utilization, status and geometry revisions":`the ${id} route loads, draws, round-trips its fixture picker, runs fault free, mounts its pane and shows no missing translation in en and de`} [1.00ms]\n`;
for(const fixture of cases)test(`batch verdict ${fixture.name}`,()=>{
 const verdict=normBatchVerdictV1(fixture.ids),output=fixture.rows.map(([status,id])=>row(status!,id!)).join("");
 verdict.push(1,output.slice(0,17));verdict.push(1,output.slice(17));expect(verdict.finish().ok).toBe(fixture.ok);
});

for(const scenario of ["success","retry","exhausted","cleanup-error"] as const)test(`full gate ${scenario}`,async()=>{
 let starts=0,servers=0,attempt=0,output="";const batches:string[]=[];
 const run=groupedNormReplayV1({root:"/work",source:"/cut",cohort:"full",routes:[],fullGate:true,port:1234,server:"/server.ts",suite:"/suite.ts",browserPath:"/browsers",environment:{},signal:new AbortController().signal,readyMs:1000,cleanupMs:20},{
  start:(_args,env)=>{
   starts++;const c=Object.assign(new EventEmitter(),{stdin:new PassThrough(),stdout:new PassThrough(),stderr:new PassThrough(),exitCode:null,signalCode:null,pid:123});
   if(starts===1){servers++;c.stdin.on("end",()=>c.emit("close",scenario==="cleanup-error"?1:0,null));c.stdin.resume();setImmediate(()=>c.stdout.write(`Standards replay listening on http://127.0.0.1:${env.SEMIO_TECH_PLAY_PORT}/\n`));}
   else{attempt++;const ids=env.NORM_ROUTE_IDS!.split(",");batches.push(ids.join(","));setImmediate(()=>{for(const id of ids)c.stderr.write(row("pass",id));if(ids.includes("en1992"))c.stderr.write(row("pass","remedy"));c.emit("close",scenario==="exhausted"||scenario==="retry"&&attempt===1?7:0,null);});}
   return c as unknown as ChildProcess;
  },stop:async child=>{child.emit("close",null,"SIGTERM");},probe:async()=>true,write:text=>{output+=text;},
 });
 if(scenario==="cleanup-error")await expect(run).rejects.toThrow("cleanup failed");else expect(await run).toBe(scenario==="exhausted"?7:0);
 expect(servers).toBe(1);expect(batches[0]).toBe(normFullBatchesV1[0].join(","));
 if(scenario==="retry"){expect(batches).toHaveLength(4);expect(batches[1]).toBe(batches[0]);expect(output).toContain("attempt 1: FAIL");}
 if(scenario==="success")expect(batches).toEqual(normFullBatchesV1.map(batch=>batch.join(",")));
 if(scenario==="exhausted"){expect(batches).toHaveLength(3);expect(new Set(batches).size).toBe(1);}
});
