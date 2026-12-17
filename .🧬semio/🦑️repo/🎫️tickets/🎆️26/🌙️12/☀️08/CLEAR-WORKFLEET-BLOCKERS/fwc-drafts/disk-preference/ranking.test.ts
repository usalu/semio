import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import cases from "../🧪️cases.json" with {type:"json"};
import schema from "../🔣️.json" with {type:"json"};
import {nativeRemoteRankingV1} from "../🟦️.ts";
import {runRemoteOperationV1,selectRemoteWorkersV1,type RemoteOperationPortsV1} from "../../../🔌️client/🟦️.ts";
import {runFleetRunCliV1} from "../../../⌨️command/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../../📐️policy/🟦️.ts";
import {profileCurrentPhaseV1} from "../../../../../../⏱️profile/🟨️.mjs";

const worker=process.env.SEMIO_TEST_FLEET_PLACEMENT;
const decision=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Request"});

test("any-worker ordering matches the neutral cases and retained scheduling law",async()=>{
 for(const row of cases as readonly {id:string;ready:any[];capability:string;headroomMegabytes:number;expected:string[];diskHeavy?:boolean}[]){
  const {id,ready,capability,headroomMegabytes,expected}=row,diskHeavy=row.diskHeavy===true;
  expect(decision({version:1,ready,capability,headroomMegabytes,...diskHeavy?{diskHeavy}:{}}),id).toBe(true);
  const target={kind:"any" as const,capability,headroomMegabytes},claim=new Set<string>(ready.flatMap(candidate=>"claimed" in candidate&&candidate.claimed?[candidate.origin]:[]));
  expect<unknown>(selectRemoteWorkersV1(target,ready,claim,diskHeavy),id).toEqual(expected);
  if(worker)expect<unknown>(await nativeRemoteRankingV1(worker,target,ready,claim,new AbortController().signal,diskHeavy),id).toEqual(expected);
 }
});

const create=()=>mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fleet-ranking-"));

test.skipIf(!worker)("the public command follows native ranking through a checked terminal response",async()=>{
 const root=create(),tried:string[]=[];
 try{
  for(const language of ["en","de"] as const){
   const output:string[]=[];
   const ready=[{origin:"older",headroomMegabytes:2048},{origin:"preferred",headroomMegabytes:1024},{origin:"no-go",capabilities:["other"],headroomMegabytes:9512}];
   let selected="";
   const ports={
    replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}})},candidates:async()=>ready,
    load:async()=>({expireSeconds:4,machines:[{origin:"preferred",headroom:true,ageSeconds:1,worker:{state:"idle"}}]}),
    openSession:async()=>{
     expect(profileCurrentPhaseV1()).toBe("tool.fleet.ranking.native.served");
     return {endpoint:"http://fixture",content:{},instance:"test"};
    },
    ship:async({platform}: {platform:readonly {name:string;value:string}[]})=>{
     selected=platform.find(row=>row.name===OFFLOAD_POLICY_V1.property.pin)?.value??"";
     tried.push(selected);
     return {digest:{hash:"a",size_bytes:1},release:async()=>{}};
    },
    execute:async()=>({kind:"done",actionResult:{}}),
    read:async()=>({exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({
     version:1,kind:"operation",origin:selected,operation:"leases status",status:"done",exitCode:0,seconds:0.1,tail:{stdout:"",stderr:""},result:{observed:"issued"}
    }))}),
   };
   const environment={SEMIO_LANGUAGE:language,SEMIO_FLEET_RUN_WIRE:"1",SEMIO_FLEET_NATIVE_READER:worker!,SEMIO_TOOL_REPO:worker!};
   const code=await runFleetRunCliV1(root,["run","leases","status","--on=any"],environment,line=>output.push(line),
    {registry:join(root,"registry"),scratch:root,progress:()=>{},ports:ports as unknown as RemoteOperationPortsV1});
   expect(code).toBe(0);
   expect(output).toHaveLength(1);
   expect(JSON.parse(output[0]!)).toMatchObject({kind:"done",worker:"preferred",result:{result:{observed:"issued"}}});
  }
  expect(tried).toEqual(["preferred","preferred"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test.skipIf(!worker)("the issued operation skips a newly claimed candidate and cannot accept a result from another worker",async()=>{
 const root=create(),claim=new Set<string>(),controller=new AbortController(),tried:string[]=[];
 try{
  const args={root,memoRoot:root,id:"leases status",arguments:{},target:{kind:"any" as const,capability:"tools",headroomMegabytes:0},
   environment:{SEMIO_FLEET_NATIVE_READER:worker!,SEMIO_TOOL_REPO:worker!},claim,
   signal:controller.signal,budget:{seconds:30,memoryMegabytes:64},language:"en" as const};
  const ports={
   replica:{origin:"requester",cut:async()=>({})},candidates:async()=>[{origin:"busy",headroomMegabytes:1000},{origin:"next",headroomMegabytes:999}],
   openSession:async()=>{claim.add("busy");return {endpoint:"http://fixture",content:{},instance:"test"};},
   ship:async({platform}:{platform:readonly {name:string;value:string}[]})=>{
    tried.push(platform.find(row=>row.name===OFFLOAD_POLICY_V1.property.pin)?.value??"");
    return {digest:{hash:"a",size_bytes:1},release:async()=>{}};
   },
   execute:async()=>({kind:"done",actionResult:{}}),
   read:async()=>({exitCode:0,stderr:Buffer.alloc(0),stdout:Buffer.from(JSON.stringify({
    version:1,kind:"operation",origin:"busy",operation:"leases status",status:"done",exitCode:0,seconds:0.1,tail:{stdout:"",stderr:""}
   }))}),
  } as unknown as RemoteOperationPortsV1;
  expect(await runRemoteOperationV1({...args,ports})).toMatchObject({kind:"fault",fault:{code:"result-identity"}});
  expect(tried).toEqual(["next"]);
  expect([...claim]).toEqual(["busy"]);
  controller.abort();
  expect(await runRemoteOperationV1({...args,ports})).toMatchObject({kind:"fault",fault:{code:"cancelled"}});
  expect(tried).toEqual(["next"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
