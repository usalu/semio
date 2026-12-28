/** 🌤️ Contract: a turn that passes by itself (a replica still catching up, no headroom, one infrastructure failure) never ends `repo fleet run --on any` early: after every named worker was asked, any worker is asked once more, unpinned, in the scheduler queue. A permanent fault still ends the run. It equals an independent Python oracle.
 * @see ./🐍️.py, ../../🔌️client/🟦️.ts */
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{expect,test}from"bun:test";
import{runFleetRunCliV1}from"../../⌨️command/🟦️.ts";
import{remoteFaultLineV1,remoteFaultV1}from"../../📐️policy/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};

const oracle=():readonly boolean[]=>{
 const done=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url)),fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(done.status,done.stderr).toBe(0);
 return JSON.parse(done.stdout);
};
const refusal=(worker:string,predicate:string)=>({stage:"refused",predicate,momentary:(schema.policy.waiting.refused as readonly string[]).includes(predicate),worker});
const answered=(answer:string,worker:string)=>{
 if(answer==="infrastructure")return{kind:"declined",reason:"infrastructure",detail:"14 the worker lost its store"};
 if(answer==="unstated")return{kind:"declined",reason:"no-idle-machine",detail:"No compatible worker can accept this action"};
 if(answer.startsWith("refused-"))return{kind:"declined",reason:"no-idle-machine",detail:"refused",refusal:refusal(worker,answer.slice(8))};
 return{kind:"declined",reason:"no-idle-machine",detail:remoteFaultLineV1(remoteFaultV1(answer,{detail:worker,capability:"run"})),refusal:refusal(worker,(fixture.causes as Readonly<Record<string,string>>)[answer]!)};
};

for(const[at,row]of fixture.scenarios.entries())test(`any worker is asked once more only after turns that pass by themselves: ${row.name}`,async()=>{
 expect(row.queued).toBe(oracle()[at]!);
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"momentary-turn-")),shipped:string[]=[],workers=row.answers.map((_,index)=>"g1-w"+index);
 let asked=0;
 try{
  const ports={registry:join(root,"registry"),scratch:root,progress:()=>{},ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>workers.map(origin=>({origin})),openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{shipped.push(JSON.stringify(input));return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>{const at=asked++;return at<row.answers.length?answered(row.answers[at]!,workers[at]!):{kind:"declined",reason:"queue-timeout",detail:"queue"};}}};
  expect(await runFleetRunCliV1(root,["run","leases","status","--on=any","--seconds="+fixture.budgetSeconds],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},()=>{},ports as never)).toBe(2);
  expect(asked).toBe(row.answers.length+(row.queued?1:0));
  if(row.queued){expect(shipped.at(-1)).toContain('"semio-offload","value":"queue"');expect(shipped.at(-1)).not.toContain("semio-pin");}
 }finally{rmSync(root,{recursive:true,force:true});}
});
