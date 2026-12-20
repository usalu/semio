import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,readdirSync,rmSync,statSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runFleetRunCliV1} from "../🟦️.ts";
import {remoteFaultLineV1,remoteFaultV1,type RemoteRunningV1} from "../../📐️policy/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,encodeCheckoutTestChunkV1} from "../../../🔬️checkout-test/📐️policy/🟦️.ts";
import {encodeProtobufV1,REAPI_V1} from "../../../../📡️wire/📦️protobuf/🟦️.ts";
import fixture from "./progress-presentation.json" with {type:"json"};

test("remote progress suppresses repeated presentation while preserving every registry heartbeat",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fleet-progress-")),db=new Database(":memory:");
 const oracle=db.query(`WITH rendered AS (
  SELECT key, json_extract(value,'$.attempt') AS attempt,
   'leases status ' || (CASE ?1 WHEN 'en' THEN 'on ' ELSE 'auf ' END) || json_extract(value,'$.worker') ||
   ': ' || json_extract(value,'$.done') || (CASE ?1 WHEN 'en' THEN ' of ' ELSE ' von ' END) || json_extract(value,'$.total') AS frame
  FROM json_each(?2)
 ), with_previous AS (
  SELECT *, lag(frame) OVER (PARTITION BY attempt ORDER BY key) AS previous FROM rendered
 )
 SELECT frame, frame IS NOT previous AS display FROM with_previous ORDER BY key`);
 const frames=fixture.flatMap((row,attempt)=>row.frames.map(frame=>({...frame,attempt,worker:row.worker})));
 const registry=join(root,"registry");
 try{
  for(const language of ["en","de"] as const)for(const wire of [true,false]){
   const display:string[]=[],diagnostics:string[]=[],heartbeats:{worker:string;done:number;total:number|null;inode:bigint}[]=[];
   const expected=oracle.all(language,JSON.stringify(frames)) as {frame:string;display:number}[];
   expect(expected.map(row=>Boolean(row.display))).toEqual(frames.map(row=>row.display));
   let attempt=-1,index=0,offset=0,nonce="",finished=Promise.withResolvers<void>(),observedEnd=false;
   const code=await runFleetRunCliV1(root,["run","--on=any","leases","status"],{SEMIO_LANGUAGE:language,...wire?{SEMIO_FLEET_RUN_WIRE:"1"}:{},SEMIO_FLEET_RUN_FALLBACK:"off"},line=>display.push(line),{scratch:root,registry,deadline:{milliseconds:3000},progress:line=>diagnostics.push(line),ports:{
    now:()=>0,
    replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
    candidates:async()=>fixture.map(({worker})=>({origin:worker})),
    openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
    ship:async({spec})=>{
     attempt++;index=0;offset=0;finished=Promise.withResolvers<void>();observedEnd=false;
     nonce=JSON.parse(readFileSync(spec.files.get(CHECKOUT_TEST_POLICY_V1.request.path)!,"utf8")).nonce;
     return {digest:{hash:"a",size_bytes:1},files:1,bytes:1,uploaded:1,repair:async()=>undefined,release:async()=>{}};
    },
    execute:async({onStage})=>{
     onStage?.("EXECUTING");
     await finished.promise;
     if(attempt===0)return {kind:"declined",reason:"infrastructure",detail:remoteFaultLineV1(remoteFaultV1("no-headroom",{available:1024,needed:1536}))};
     return {kind:"done",actionResult:{},cached:false,origin:fixture[attempt]!.worker};
    },
    readChunk:async()=>{
     const {worker,frames:pieces}=fixture[attempt]!;
     if(index>0&&!observedEnd){
      const name=readdirSync(registry).find(file=>file.endsWith(".json"))!;
      const path=join(registry,name),state=JSON.parse(readFileSync(path,"utf8")) as RemoteRunningV1;
      if(state.progress!==null)heartbeats.push({worker:state.worker,done:state.progress.done,total:state.progress.total,inode:statSync(path,{bigint:true}).ino});
     }
     if(index===pieces.length){observedEnd=true;finished.resolve();return;}
     const data=Buffer.from(pieces[index]!.text);
     const encoded=encodeCheckoutTestChunkV1({version:1,nonce,index,offset,origin:worker,data:data.toString("base64"),last:false});
     index++;offset+=data.length;
     return encodeProtobufV1(REAPI_V1.actionResult,{stderr_raw:encoded});
    },
    read:async()=>({directory:new Map(),files:new Map(),exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({version:1,kind:"operation",origin:fixture[attempt]!.worker,operation:"leases status",status:"done",exitCode:0,seconds:1,tail:{stdout:"",stderr:""}}))}),
   }});
   expect(code,language+(wire?" wire":" human")).toBe(0);
   expect(heartbeats.map(({worker,done,total})=>({worker,done,total}))).toEqual(frames.map(({worker,done,total})=>({worker,done,total})));
   expect(heartbeats.every((row,index)=>index===0||row.inode!==heartbeats[index-1]!.inode)).toBe(true);
   const displayed=(wire?diagnostics:display).filter(line=>/\d+ (?:of|von) \d+$/u.test(line));
   expect(displayed).toEqual(expected.filter(row=>row.display).map(row=>row.frame));
   if(wire){
    expect(display).toHaveLength(1);
    expect(JSON.parse(display[0]!)).toMatchObject({kind:"done",worker:fixture[1]!.worker,result:{exitCode:0}});
   }
   expect(readdirSync(registry)).toEqual([]);
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
