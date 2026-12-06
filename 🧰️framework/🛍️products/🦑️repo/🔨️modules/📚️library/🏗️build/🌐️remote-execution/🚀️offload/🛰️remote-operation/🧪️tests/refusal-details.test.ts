import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {runFleetRunCliV1} from "../⌨️command/🟦️.ts";
import {remoteFaultLineV1,remoteFaultV1} from "../📐️policy/🟦️.ts";
import fixture from "./refusal-details.json" with {type:"json"};

test("every worker decline reports safe typed outcome without private transport text",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"refusal-")),progress:string[]=[],output:string[]=[];
 let at=0;const db=new Database(":memory:"),safe=new Ajv().compile(schema.definitions.SafeSchedulerRefusal);
 expect(safe(fixture.rows[1]!.detail)).toBe(true);expect(safe(fixture.rows[2]!.detail)).toBe(false);
 try{
  const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>fixture.rows.map(row=>({origin:row.worker})),openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async()=>({digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}}),execute:async()=>{const row=fixture.rows[at++]!;return {kind:"declined",reason:row.reason,detail:row.typed?remoteFaultLineV1(remoteFaultV1(row.typed,{detail:"secret-token"})):row.detail};}}};
  expect(await runFleetRunCliV1(root,["run","leases","status","--on=any"],{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),ports as never)).toBe(2);
  expect(at).toBe(fixture.rows.length);
  for(const [index,row] of fixture.rows.entries()){
   const oracle=db.query("select ?1 || ': declined (' || ?2 || '; ' || ?3 || ')' text").get(row.worker,row.category,row.expected) as {text:string};
   expect(progress[index]).toBe(oracle.text);
  }
  expect(progress.join(" ")).not.toContain("secret-token");expect(output).toHaveLength(1);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
