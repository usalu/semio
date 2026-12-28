import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {runFleetRunCliV1} from "../⌨️command/🟦️.ts";
import {remoteFaultLineV1,remoteFaultV1} from "../📐️policy/🟦️.ts";
import fixture from "./refusal-details.json" with {type:"json"};

test("worker declines and fleet infrastructure use distinct progress without private transport text",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"refusal-")),progress:string[]=[],output:string[]=[];
 let at=0,pinned=true;const db=new Database(":memory:");
 try{
  const ports={registry:join(root,"registry"),scratch:root,progress:(line:string)=>progress.push(line),ports:{replica:{origin:"requester",cut:async()=>({}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>undefined},candidates:async()=>[{origin:fixture.rows[at]!.worker}],openSession:async()=>({endpoint:"http://example.test",content:{},instance:"test",executionToken:undefined,workspace:undefined}),ship:async(input:unknown)=>{pinned=JSON.stringify(input).includes("semio-pin");return{digest:{hash:"a",size_bytes:1},repair:async()=>{},release:async()=>{}};},execute:async()=>{if(!pinned)return{kind:"declined",reason:"queue-timeout",detail:"queue"};const row=fixture.rows[at++]!;return {kind:"declined",reason:row.reason,..."refusal" in row?{refusal:row.refusal}:{},detail:row.typed?remoteFaultLineV1(remoteFaultV1(row.typed,{detail:"secret-token"})):row.detail};}}};
  for(const [language,labels] of Object.entries(fixture.languages)){
   for(const [index,row] of fixture.rows.entries()){
    at=index;progress.length=0;output.length=0;
    expect(await runFleetRunCliV1(root,["run","leases","status","--on=any"],{SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1"},line=>output.push(line),ports as never)).toBe(2);
    expect(at).toBe(index+1);
    const oracle=db.query("select case when ?2 is null then ?4 else ?1 || ': ' || ?5 || ' (' || ?2 || '; ' || replace(replace(?3, 'execution:', ?6 || ':'), 'fault:', ?7 || ':') || ')' end text").get(row.worker,row.category,row.expected.replace("{stated}",labels.stated),labels.infrastructure,labels.declined,labels.phase,labels.fault) as {text:string};
    expect(progress[0]).toBe(oracle.text);
   }
   expect(progress.join(" ")).not.toContain("secret-token");expect(output).toHaveLength(1);
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
